use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use tinyasr::{Event, Models, Options, Session, Transcription, Word, lid};

use crate::json;
use crate::packs::{self, LID_FILE, VAD_FILE};
use crate::resample::Resampler;
use crate::ring::SpscRing;

const TARGET_SR: u32 = 16_000;
const RING_CAPACITY: usize = 1 << 19; // 524,288 samples (~32s @ 16kHz, ~10.9s @ 48kHz)
const LID_MIN_SAMPLES: usize = (TARGET_SR as usize) * 2;
const LID_MAX_BUFFER: usize = (TARGET_SR as usize) * 30;
const LID_WINDOW_SAMPLES: usize = (TARGET_SR as usize) * 6;

#[derive(Clone, Default)]
pub struct ContextBias {
    pub title: String,
    pub description: String,
    pub caption: String,
    pub score: f32,
}

impl ContextBias {
    fn is_empty(&self) -> bool {
        self.title.trim().is_empty()
            && self.description.trim().is_empty()
            && self.caption.trim().is_empty()
    }

    fn apply_to_session(&self, s: &mut Session<'_>) {
        if self.is_empty() {
            s.set_context(&[], 0.0);
            return;
        }
        let sources = [
            (self.title.as_str(), 2.0f32),
            (self.caption.as_str(), 1.3f32),
            (self.description.as_str(), 1.0f32),
        ];
        s.set_context(&sources, self.score);
    }

    fn apply_to_file(&self, tx: &mut Transcription<'_>) {
        if self.is_empty() {
            tx.set_context(&[], 0.0);
            return;
        }
        let sources = [
            (self.title.as_str(), 2.0f32),
            (self.caption.as_str(), 1.3f32),
            (self.description.as_str(), 1.0f32),
        ];
        tx.set_context(&sources, self.score);
    }
}

pub struct EngineConfig {
    pub models_dir: PathBuf,
    pub lang: String,
    pub candidates_csv: String,
    pub threads: usize,
    pub beam: usize,
    pub low_cpu: bool,
    pub phrases: bool,
    pub sample_rate: u32,
}

struct Shared {
    ring: SpscRing,
    in_rate: AtomicU32,
    chunk_ms: AtomicU32,
    finish_req: AtomicBool,
    finalize_req: AtomicBool,
    cancel_req: AtomicBool,
    context_dirty: AtomicBool,
    context: Mutex<ContextBias>,
    events: Mutex<VecDeque<String>>,
    events_cv: Condvar,
}

impl Shared {
    fn emit(&self, json: String) {
        let mut q = self.events.lock().unwrap();
        q.push_back(json);
        self.events_cv.notify_one();
    }

    fn next_event(&self, timeout_ms: u32) -> Option<String> {
        let mut q = self.events.lock().unwrap();
        if let Some(ev) = q.pop_front() {
            return Some(ev);
        }
        if timeout_ms == 0 {
            return None;
        }
        let dur = Duration::from_millis(timeout_ms as u64);
        let (mut q, _) = self.events_cv.wait_timeout(q, dur).unwrap();
        q.pop_front()
    }
}

pub struct Engine {
    shared: Arc<Shared>,
    worker: Option<JoinHandle<()>>,
}

impl Engine {
    pub fn start(cfg: EngineConfig) -> Result<Self, String> {
        if !cfg.models_dir.is_dir() {
            return Err(format!("models dir missing: {}", cfg.models_dir.display()));
        }
        let vad_path = cfg.models_dir.join(VAD_FILE);
        if !vad_path.is_file() {
            return Err(format!("missing {}", vad_path.display()));
        }
        let requested_lang = cfg.lang.trim().to_ascii_lowercase();
        let is_auto = requested_lang.is_empty() || requested_lang == "auto";
        if is_auto {
            let lid_path = cfg.models_dir.join(LID_FILE);
            if !lid_path.is_file() {
                return Err(format!("missing {} for auto language detection", lid_path.display()));
            }
            if packs::installed_candidates(&cfg.models_dir, &cfg.candidates_csv).is_empty() {
                return Err("no compatible TinyASR language pack installed".to_string());
            }
        } else {
            let Some((_canon, pack)) = packs::pack_for_lang(&requested_lang) else {
                return Err(format!("unsupported TinyASR language: {}", cfg.lang));
            };
            let pack_path = cfg.models_dir.join(pack);
            if !pack_path.is_file() {
                return Err(format!("missing model pack: {}", pack_path.display()));
            }
        }

        let shared = Arc::new(Shared {
            ring: SpscRing::with_capacity_pow2(RING_CAPACITY),
            in_rate: AtomicU32::new(cfg.sample_rate.max(1)),
            chunk_ms: AtomicU32::new(320),
            finish_req: AtomicBool::new(false),
            finalize_req: AtomicBool::new(false),
            cancel_req: AtomicBool::new(false),
            context_dirty: AtomicBool::new(false),
            context: Mutex::new(ContextBias::default()),
            events: Mutex::new(VecDeque::with_capacity(64)),
            events_cv: Condvar::new(),
        });

        let worker_shared = Arc::clone(&shared);
        let worker = thread::Builder::new()
            .name("cicada-tinyasr".to_string())
            .spawn(move || worker_main(cfg, worker_shared))
            .map_err(|e| format!("failed to spawn worker thread: {e}"))?;

        Ok(Self {
            shared,
            worker: Some(worker),
        })
    }

    pub fn push_audio(&self, pcm: &[f32], sample_rate: u32) -> usize {
        if sample_rate > 0 {
            self.shared.in_rate.store(sample_rate, Ordering::Relaxed);
        }
        self.shared.ring.push(pcm)
    }

    pub fn set_context(&self, bias: ContextBias) {
        *self.shared.context.lock().unwrap() = bias;
        self.shared.context_dirty.store(true, Ordering::Release);
    }

    pub fn finalize(&self) {
        self.shared.finalize_req.store(true, Ordering::Release);
    }

    pub fn finish(&self) {
        self.shared.finish_req.store(true, Ordering::Release);
    }

    pub fn cancel(&self) {
        self.shared.cancel_req.store(true, Ordering::Release);
    }

    pub fn next_event(&self, timeout_ms: u32) -> Option<String> {
        self.shared.next_event(timeout_ms)
    }

    pub fn chunk_ms(&self) -> u32 {
        self.shared.chunk_ms.load(Ordering::Relaxed)
    }

    pub fn dropped_samples(&self) -> u64 {
        self.shared.ring.dropped()
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        self.shared.cancel_req.store(true, Ordering::Release);
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

fn words_to_text(words: &[Word]) -> (String, f64, f64) {
    let mut out = String::new();
    let mut start = f64::INFINITY;
    let mut end = 0.0f64;
    for w in words {
        if !out.is_empty() && !w.join {
            out.push(' ');
        }
        out.push_str(&w.text);
        if (w.start as f64) < start {
            start = w.start as f64;
        }
        if (w.end as f64) > end {
            end = w.end as f64;
        }
    }
    if !start.is_finite() {
        start = 0.0;
    }
    (out.trim().to_string(), start, end.max(start))
}

fn emit_events(events: Vec<Event>, lang: &str, last_partial: &mut String, time_offset: f64, shared: &Shared) {
    for ev in events {
        match ev {
            Event::Replace(_) => {}
            Event::Commit(ws) => {
                let (text, s, e) = words_to_text(&ws);
                if !text.is_empty() {
                    last_partial.clear();
                    shared.emit(json::event_final(&text, s + time_offset, e + time_offset, lang));
                }
            }
            Event::Partial { open, tail } => {
                let mut merged = open;
                merged.extend(tail);
                let (text, s, e) = words_to_text(&merged);
                if text != *last_partial {
                    *last_partial = text.clone();
                    shared.emit(json::event_partial(&text, s + time_offset, e + time_offset));
                }
            }
            Event::Eou { .. } => {}
        }
    }
}

fn drain_ring(shared: &Shared, resampler: &mut Resampler, scratch: &mut Vec<f32>, out: &mut Vec<f32>) -> usize {
    let rate = shared.in_rate.load(Ordering::Relaxed);
    resampler.set_in_rate(rate);
    scratch.resize(8192, 0.0);
    let mut total = 0;
    loop {
        let n = shared.ring.pop_into(scratch);
        if n == 0 {
            break;
        }
        resampler.process(&scratch[..n], out);
        total += n;
    }
    total
}

fn worker_main(cfg: EngineConfig, shared: Arc<Shared>) {
    let mut resampler = Resampler::new(cfg.sample_rate.max(1), TARGET_SR);
    let mut scratch = vec![0.0f32; 8192];
    let mut pcm16: Vec<f32> = Vec::with_capacity(TARGET_SR as usize * 4);

    let req = cfg.lang.trim().to_ascii_lowercase();
    let mut chosen_lang = if req.is_empty() || req == "auto" {
        match detect_initial_lang(&cfg, &shared, &mut resampler, &mut scratch, &mut pcm16) {
            Some(lang) => lang,
            None => {
                shared.emit(json::event_eof());
                return;
            }
        }
    } else {
        match packs::pack_for_lang(&req) {
            Some((canon, _)) => canon.to_string(),
            None => {
                shared.emit(json::event_error(&format!("unsupported language: {}", cfg.lang)));
                shared.emit(json::event_eof());
                return;
            }
        }
    };

    let Some((_, pack_name)) = packs::pack_for_lang(&chosen_lang) else {
        shared.emit(json::event_error(&format!("no pack for language: {chosen_lang}")));
        shared.emit(json::event_eof());
        return;
    };
    let asr_path = cfg.models_dir.join(pack_name);
    let vad_path = cfg.models_dir.join(VAD_FILE);
    let mut models = match Models::load_file(&asr_path, &vad_path) {
        Ok(m) => m,
        Err(e) => {
            shared.emit(json::event_error(&format!("load {pack_name}: {e}")));
            shared.emit(json::event_eof());
            return;
        }
    };
    let threads = cfg.threads.max(1);
    models.set_threads(threads);
    let chunk_ms = models.chunk_ms().max(160);
    shared.chunk_ms.store(chunk_ms, Ordering::Relaxed);
    let chunk_samples = (TARGET_SR as usize * chunk_ms as usize) / 1000;
    shared.emit(json::event_ready(&chosen_lang, pack_name, chunk_ms));

    run_live_loop(
        &models,
        &mut chosen_lang,
        chunk_samples,
        &cfg,
        &shared,
        &mut resampler,
        &mut scratch,
        &mut pcm16,
    );
    shared.emit(json::event_eof());
}

fn detect_initial_lang(
    cfg: &EngineConfig,
    shared: &Shared,
    resampler: &mut Resampler,
    scratch: &mut Vec<f32>,
    pcm16: &mut Vec<f32>,
) -> Option<String> {
    let lid_path = cfg.models_dir.join(LID_FILE);
    let vad_path = cfg.models_dir.join(VAD_FILE);
    let lid_bytes = match fs::read(&lid_path) {
        Ok(b) => b,
        Err(e) => {
            shared.emit(json::event_error(&format!("read tinylid: {e}")));
            return None;
        }
    };
    let vad_bytes = match fs::read(&vad_path) {
        Ok(b) => b,
        Err(e) => {
            shared.emit(json::event_error(&format!("read vad: {e}")));
            return None;
        }
    };
    let mut lid_model = match lid::Model::from_bytes(&lid_bytes) {
        Ok(m) => m,
        Err(e) => {
            shared.emit(json::event_error(&format!("load tinylid: {e}")));
            return None;
        }
    };
    if let Err(e) = lid_model.set_vad(&vad_bytes) {
        shared.emit(json::event_error(&format!("tinylid set_vad: {e}")));
        return None;
    }
    lid_model.set_threads(cfg.threads.max(1));
    let candidates = packs::installed_candidates(&cfg.models_dir, &cfg.candidates_csv);
    if candidates.is_empty() {
        shared.emit(json::event_error("no installed language packs for LID"));
        return None;
    }
    let mut last_check = 0usize;
    loop {
        if shared.cancel_req.load(Ordering::Acquire) {
            return None;
        }
        drain_ring(shared, resampler, scratch, pcm16);
        if pcm16.len() > LID_MAX_BUFFER {
            let excess = pcm16.len() - LID_MAX_BUFFER;
            pcm16.drain(..excess);
            last_check = last_check.saturating_sub(excess);
        }
        let finishing = shared.finish_req.load(Ordering::Acquire);
        let ready = (pcm16.len() >= LID_MIN_SAMPLES && pcm16.len().saturating_sub(last_check) >= TARGET_SR as usize)
            || (finishing && !pcm16.is_empty());
        if ready {
            last_check = pcm16.len();
            let window = &pcm16[..pcm16.len().min(LID_WINDOW_SAMPLES)];
            if let Some((lang, prob)) = lid_model.detect(window, &candidates) {
                if prob >= 0.45 || pcm16.len() >= TARGET_SR as usize * 5 || finishing {
                    shared.emit(json::event_lang(&lang, prob));
                    return Some(lang);
                }
            } else if finishing {
                return Some(candidates[0].to_string());
            }
        }
        if finishing && shared.ring.is_empty() {
            return None;
        }
        thread::sleep(Duration::from_millis(20));
    }
}

fn phrase_cut(audio: &[f32], flush: bool) -> Option<usize> {
    const FRAME: usize = 320;
    let frames = (audio.len() / FRAME).min(360);
    if frames < 190 {
        return (flush && !audio.is_empty()).then_some(audio.len());
    }
    let energy: Vec<f32> = audio[..frames * FRAME].chunks_exact(FRAME)
        .map(|f| f.iter().map(|v| v * v).sum::<f32>() / FRAME as f32).collect();
    let mean = energy.iter().sum::<f32>() / frames as f32;
    let threshold = (mean * 0.018).clamp(0.000001, 0.0001);
    if let Some(i) = energy[180..].windows(10).position(|w| w.iter().all(|&e| e <= threshold)) {
        return Some((185 + i) * FRAME);
    }
    if frames < 360 {
        return flush.then_some(audio.len());
    }
    let i = energy[260..].windows(4).enumerate()
        .min_by(|(_, a), (_, b)| a.iter().sum::<f32>().total_cmp(&b.iter().sum::<f32>()))
        .map_or(0, |(i, _)| i);
    Some((262 + i) * FRAME)
}

fn ends_in_number(text: &str) -> bool {
    text.trim_end_matches([':', ',', '.', '?', '!']).ends_with(|c: char| c.is_ascii_digit())
}

fn incomplete(text: &str, lang: &str) -> bool {
    if lang != "de" || text.ends_with(['.', '?', '!']) { return false; }
    text.split_whitespace().rev().take(4).any(|word| {
        matches!(word.to_lowercase().as_str(), "werden" | "wird" | "würde" | "würden" | "kann" | "können" | "darf" | "dürfen" | "muss" | "müssen")
    })
}

fn extended_cut(pcm: &[f32], n: usize) -> usize {
    let tail = &pcm[n..];
    if tail.len() < 38400 { return pcm.len(); }
    let quiet = tail[24000..38400].chunks_exact(800).enumerate()
        .min_by(|(_, a), (_, b)| {
            let energy = |samples: &[f32]| samples.iter().map(|v| v * v).sum::<f32>();
            energy(a).total_cmp(&energy(b))
        });
    n + 24400 + quiet.map_or(0, |(i, _)| i * 800)
}

fn decode_phrases(models: &Models, lang: &str, cfg: &EngineConfig, shared: &Shared,
                  resampler: &mut Resampler, scratch: &mut Vec<f32>, pcm: &mut Vec<f32>) -> Result<(), String> {
    let mut offset = 0usize;
    let mut checked = 0usize;
    let mut extend_at = None;
    let mut held: Option<(String, f64, f64)> = None;
    loop {
        if shared.cancel_req.load(Ordering::Acquire) { return Ok(()); }
        drain_ring(shared, resampler, scratch, pcm);
        let done = shared.finish_req.load(Ordering::Acquire) && shared.ring.is_empty();
        let flush = done || shared.finalize_req.swap(false, Ordering::AcqRel);
        if flush || pcm.len() >= checked + 1600 {
            checked = pcm.len();
            let retry = extend_at.take();
            let cut = retry.map(|n| extended_cut(pcm, n)).or_else(|| phrase_cut(pcm, flush));
            if let Some(n) = cut {
                if held.is_none() && pcm[..n].iter().all(|v| *v == 0.0) {
                    pcm.drain(..n);
                    offset += n;
                    checked = 0;
                    continue;
                }
                let mut tx = Transcription::new(models, lang, if pcm.len() > n + 32000 { 1 } else { cfg.beam })?;
                shared.context.lock().unwrap().apply_to_file(&mut tx);
                tx.push(&pcm[..n]);
                tx.finish();
                let base = offset as f64 / TARGET_SR as f64;
                let pieces: Vec<_> = tx.map(|ws| words_to_text(&ws)).collect();
                if !flush && retry.is_none() && pieces.last().is_some_and(|(s, _, _)| ends_in_number(s)) {
                    extend_at = Some(n);
                    checked = n + 38400 - 1600;
                    continue;
                }
                let last = pieces.len().saturating_sub(1);
                if pieces.is_empty() {
                    if let Some((text, s, e)) = held.take() {
                        shared.emit(json::event_final(&text, s, e, lang));
                    }
                }
                for (i, (text, s, e)) in pieces.into_iter().enumerate() {
                    let (mut text, mut start) = (text, base + s);
                    let mut joined = false;
                    if let Some((head, from, until)) = held.take() {
                        if start - until <= 1.5 {
                            text = format!("{head} {text}");
                            start = from;
                            joined = true;
                        } else {
                            shared.emit(json::event_final(&head, from, until, lang));
                        }
                    }
                    if !flush && !joined && i == last && incomplete(&text, lang) {
                        held = Some((text, start, base + e));
                    } else if !text.is_empty() {
                        shared.emit(json::event_final(&text, start, base + e, lang));
                    }
                }
                pcm.drain(..n);
                offset += n;
                checked = 0;
                continue;
            }
        }
        if flush {
            if let Some((text, s, e)) = held.take() {
                shared.emit(json::event_final(&text, s, e, lang));
            }
        }
        if done { return Ok(()); }
        thread::sleep(Duration::from_millis(20));
    }
}

#[cfg(test)]
mod phrase_tests {
    use super::{ends_in_number, extended_cut, incomplete, phrase_cut};

    #[test]
    fn incomplete_predicate() {
        assert!(incomplete("Die Karten werden am Eingang", "de"));
        assert!(ends_in_number("Die Nummer 10:"));
        assert!(!incomplete("Das kann ich.", "de"));
        assert!(!incomplete("A can", "en"));
    }

    #[test]
    fn numeric_tail_is_bounded() {
        let mut pcm = vec![0.2; 120000];
        pcm[92000..92800].fill(0.0);
        assert_eq!(extended_cut(&pcm, 64000), 92400);
        assert_eq!(extended_cut(&pcm[..67000], 64000), 67000);
    }

    #[test]
    fn pause_or_bounded_window() {
        let mut pcm = vec![0.2; 16000 * 5];
        assert_eq!(phrase_cut(&pcm, false), None);
        assert_eq!(phrase_cut(&pcm, true), Some(pcm.len()));
        pcm[64000..68000].fill(0.0);
        assert_eq!(phrase_cut(&pcm, false), Some(65600));
        assert!(matches!(phrase_cut(&vec![0.2; 128000], false), Some(83200..=115200)));
        assert_eq!(phrase_cut(&[], true), None);
    }
}

fn new_session<'m>(models: &'m Models, lang: &str, cfg: &EngineConfig, shared: &Shared) -> Result<Session<'m>, String> {
    let t0 = Instant::now();
    let opt = Options {
        clock: Some(Box::new(move || t0.elapsed().as_secs_f64())),
        decode_rtf: 0.1,
        beam: cfg.beam.max(1),
        low_cpu: cfg.low_cpu,
    };
    let mut session = Session::new(models, lang, opt)?;
    let bias = shared.context.lock().unwrap().clone();
    bias.apply_to_session(&mut session);
    shared.context_dirty.store(false, Ordering::Release);
    Ok(session)
}

#[allow(clippy::too_many_arguments)]
fn run_live_loop(
    models: &Models,
    lang: &mut String,
    chunk_samples: usize,
    cfg: &EngineConfig,
    shared: &Shared,
    resampler: &mut Resampler,
    scratch: &mut Vec<f32>,
    pcm16: &mut Vec<f32>,
) {
    if cfg.phrases {
        if let Err(e) = decode_phrases(models, lang, cfg, shared, resampler, scratch, pcm16) {
            shared.emit(json::event_error(&e));
        }
        return;
    }
    let mut session = match new_session(models, lang, cfg, shared) {
        Ok(s) => s,
        Err(e) => {
            shared.emit(json::event_error(&e));
            return;
        }
    };
    let mut last_partial = String::new();
    let mut time_offset = 0.0f64;
    let mut fed_samples = 0usize;

    loop {
        if shared.cancel_req.load(Ordering::Acquire) {
            return;
        }
        drain_ring(shared, resampler, scratch, pcm16);

        if shared.context_dirty.swap(false, Ordering::AcqRel) {
            let bias = shared.context.lock().unwrap().clone();
            bias.apply_to_session(&mut session);
        }

        while pcm16.len() >= chunk_samples {
            let chunk: Vec<f32> = pcm16.drain(..chunk_samples).collect();
            fed_samples += chunk.len();
            let evs = session.push(&chunk);
            emit_events(evs, lang, &mut last_partial, time_offset, shared);
        }

        if shared.finalize_req.swap(false, Ordering::AcqRel) {
            if !pcm16.is_empty() {
                let tail: Vec<f32> = pcm16.drain(..).collect();
                fed_samples += tail.len();
                let evs = session.push(&tail);
                emit_events(evs, lang, &mut last_partial, time_offset, shared);
            }
            let evs = session.finish();
            emit_events(evs, lang, &mut last_partial, time_offset, shared);
            time_offset += fed_samples as f64 / TARGET_SR as f64;
            fed_samples = 0;
            last_partial.clear();
            match new_session(models, lang, cfg, shared) {
                Ok(s) => session = s,
                Err(e) => {
                    shared.emit(json::event_error(&e));
                    return;
                }
            }
        }

        if shared.finish_req.load(Ordering::Acquire) && shared.ring.is_empty() {
            if !pcm16.is_empty() {
                let tail: Vec<f32> = pcm16.drain(..).collect();
                let evs = session.push(&tail);
                emit_events(evs, lang, &mut last_partial, time_offset, shared);
            }
            let evs = session.finish();
            emit_events(evs, lang, &mut last_partial, time_offset, shared);
            return;
        }

        thread::sleep(Duration::from_millis(12));
    }
}

pub fn transcribe_pcm(
    models_dir: &Path,
    lang: &str,
    pcm: &[f32],
    sample_rate: u32,
    threads: usize,
    beam: usize,
    context_title: Option<&str>,
) -> Result<String, String> {
    let (canon, pack_name) =
        packs::pack_for_lang(lang).ok_or_else(|| format!("unsupported language: {lang}"))?;
    let asr_path = models_dir.join(pack_name);
    let vad_path = models_dir.join(VAD_FILE);
    let mut models = Models::load_file(&asr_path, &vad_path).map_err(|e| format!("load {pack_name}: {e}"))?;
    models.set_threads(threads.max(1));

    let audio_16k: Vec<f32> = if sample_rate == TARGET_SR {
        pcm.to_vec()
    } else {
        let mut r = Resampler::new(sample_rate.max(1), TARGET_SR);
        let mut out = Vec::with_capacity((pcm.len() as u64 * TARGET_SR as u64 / sample_rate.max(1) as u64) as usize + 8);
        r.process(pcm, &mut out);
        out
    };

    let mut tx = Transcription::new(&models, canon, beam.max(1))?;
    if let Some(title) = context_title {
        let bias = ContextBias {
            title: title.to_string(),
            ..Default::default()
        };
        bias.apply_to_file(&mut tx);
    }
    tx.push(&audio_16k);
    tx.finish();
    let mut pieces = Vec::new();
    for ws in tx {
        let (text, s, e) = words_to_text(&ws);
        if !text.is_empty() {
            pieces.push((text, s, e));
        }
    }
    Ok(json::pieces_array(&pieces))
}

pub fn detect_lang(
    models_dir: &Path,
    pcm: &[f32],
    sample_rate: u32,
    candidates_csv: &str,
    threads: usize,
) -> Result<Option<(String, f32)>, String> {
    let lid_bytes = fs::read(models_dir.join(LID_FILE)).map_err(|e| format!("read tinylid: {e}"))?;
    let vad_bytes = fs::read(models_dir.join(VAD_FILE)).map_err(|e| format!("read vad: {e}"))?;
    let mut model = lid::Model::from_bytes(&lid_bytes).map_err(|e| format!("load tinylid: {e}"))?;
    model.set_vad(&vad_bytes).map_err(|e| format!("tinylid set_vad: {e}"))?;
    model.set_threads(threads.max(1));

    let audio_16k: Vec<f32> = if sample_rate == TARGET_SR {
        pcm.to_vec()
    } else {
        let mut r = Resampler::new(sample_rate.max(1), TARGET_SR);
        let mut out = Vec::new();
        r.process(pcm, &mut out);
        out
    };
    let candidates = packs::installed_candidates(models_dir, candidates_csv);
    if candidates.is_empty() {
        return Ok(None);
    }
    Ok(model.detect(&audio_16k, &candidates))
}
