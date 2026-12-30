mod engine;
mod json;
mod packs;
mod resample;
mod ring;

use std::ffi::{CStr, CString, c_char};
use std::path::{Path, PathBuf};
use std::ptr;

use engine::{ContextBias, Engine, EngineConfig};

pub struct CicadaAsrEngine(Engine);

#[repr(C)]
pub struct CicadaAsrConfig {
    pub models_dir: *const c_char,
    pub lang: *const c_char,
    pub candidates_csv: *const c_char,
    pub threads: u32,
    pub beam: u32,
    pub low_cpu: i32,
    pub phrases: i32,
    pub sample_rate: u32,
}

unsafe fn cstr_to_string(p: *const c_char) -> String {
    if p.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
}

unsafe fn write_err(err: *mut c_char, err_len: usize, msg: &str) {
    if err.is_null() || err_len == 0 {
        return;
    }
    let bytes = msg.as_bytes();
    let n = bytes.len().min(err_len - 1);
    unsafe {
        ptr::copy_nonoverlapping(bytes.as_ptr(), err as *mut u8, n);
        *err.add(n) = 0;
    }
}

fn into_c_string(s: String) -> *mut c_char {
    match CString::new(s) {
        Ok(c) => c.into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cicada_asr_create(
    cfg: *const CicadaAsrConfig,
    err: *mut c_char,
    err_len: usize,
) -> *mut CicadaAsrEngine {
    if cfg.is_null() {
        unsafe { write_err(err, err_len, "null config") };
        return ptr::null_mut();
    }
    let c = unsafe { &*cfg };
    let models_dir = PathBuf::from(unsafe { cstr_to_string(c.models_dir) });
    let lang = unsafe { cstr_to_string(c.lang) };
    let candidates_csv = unsafe { cstr_to_string(c.candidates_csv) };
    let config = EngineConfig {
        models_dir,
        lang,
        candidates_csv,
        threads: if c.threads == 0 { 2 } else { c.threads as usize },
        beam: if c.beam == 0 { 1 } else { c.beam as usize },
        low_cpu: c.low_cpu != 0,
        phrases: c.phrases != 0,
        sample_rate: if c.sample_rate == 0 { 16_000 } else { c.sample_rate },
    };
    match Engine::start(config) {
        Ok(engine) => Box::into_raw(Box::new(CicadaAsrEngine(engine))),
        Err(msg) => {
            unsafe { write_err(err, err_len, &msg) };
            ptr::null_mut()
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cicada_asr_destroy(engine: *mut CicadaAsrEngine) {
    if !engine.is_null() {
        unsafe { drop(Box::from_raw(engine)) };
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cicada_asr_push_audio(
    engine: *mut CicadaAsrEngine,
    pcm: *const f32,
    count: usize,
    sample_rate: u32,
) -> usize {
    if engine.is_null() || pcm.is_null() || count == 0 {
        return 0;
    }
    let slice = unsafe { std::slice::from_raw_parts(pcm, count) };
    unsafe { (*engine).0.push_audio(slice, sample_rate) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cicada_asr_set_context(
    engine: *mut CicadaAsrEngine,
    title: *const c_char,
    description: *const c_char,
    caption: *const c_char,
    score: f32,
) {
    if engine.is_null() {
        return;
    }
    let bias = ContextBias {
        title: unsafe { cstr_to_string(title) },
        description: unsafe { cstr_to_string(description) },
        caption: unsafe { cstr_to_string(caption) },
        score: if score > 0.0 { score } else { 0.0 },
    };
    unsafe { (*engine).0.set_context(bias) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cicada_asr_finalize(engine: *mut CicadaAsrEngine) {
    if !engine.is_null() {
        unsafe { (*engine).0.finalize() };
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cicada_asr_finish(engine: *mut CicadaAsrEngine) {
    if !engine.is_null() {
        unsafe { (*engine).0.finish() };
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cicada_asr_cancel(engine: *mut CicadaAsrEngine) {
    if !engine.is_null() {
        unsafe { (*engine).0.cancel() };
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cicada_asr_next_event(
    engine: *mut CicadaAsrEngine,
    timeout_ms: u32,
) -> *mut c_char {
    if engine.is_null() {
        return ptr::null_mut();
    }
    match unsafe { (*engine).0.next_event(timeout_ms) } {
        Some(ev) => into_c_string(ev),
        None => ptr::null_mut(),
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cicada_asr_free_string(s: *mut c_char) {
    if !s.is_null() {
        unsafe { drop(CString::from_raw(s)) };
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cicada_asr_chunk_ms(engine: *const CicadaAsrEngine) -> u32 {
    if engine.is_null() {
        return 0;
    }
    unsafe { (*engine).0.chunk_ms() }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cicada_asr_dropped_samples(engine: *const CicadaAsrEngine) -> u64 {
    if engine.is_null() {
        return 0;
    }
    unsafe { (*engine).0.dropped_samples() }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cicada_asr_transcribe_pcm(
    models_dir: *const c_char,
    lang: *const c_char,
    pcm: *const f32,
    count: usize,
    sample_rate: u32,
    threads: u32,
    beam: u32,
    context_title: *const c_char,
    err: *mut c_char,
    err_len: usize,
) -> *mut c_char {
    if models_dir.is_null() || lang.is_null() || pcm.is_null() || count == 0 {
        unsafe { write_err(err, err_len, "invalid arguments") };
        return ptr::null_mut();
    }
    let dir = unsafe { cstr_to_string(models_dir) };
    let lang = unsafe { cstr_to_string(lang) };
    let slice = unsafe { std::slice::from_raw_parts(pcm, count) };
    let ctx = if context_title.is_null() {
        None
    } else {
        Some(unsafe { cstr_to_string(context_title) })
    };
    match engine::transcribe_pcm(
        Path::new(&dir),
        &lang,
        slice,
        if sample_rate == 0 { 16_000 } else { sample_rate },
        if threads == 0 { 2 } else { threads as usize },
        if beam == 0 { 4 } else { beam as usize },
        ctx.as_deref(),
    ) {
        Ok(json) => into_c_string(json),
        Err(msg) => {
            unsafe { write_err(err, err_len, &msg) };
            ptr::null_mut()
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cicada_asr_detect_lang(
    models_dir: *const c_char,
    pcm: *const f32,
    count: usize,
    sample_rate: u32,
    candidates_csv: *const c_char,
    threads: u32,
    out_lang: *mut c_char,
    out_len: usize,
    out_prob: *mut f32,
) -> i32 {
    if models_dir.is_null() || pcm.is_null() || out_lang.is_null() || out_len < 2 || count == 0 {
        return -1;
    }
    let dir = unsafe { cstr_to_string(models_dir) };
    let candidates = unsafe { cstr_to_string(candidates_csv) };
    let slice = unsafe { std::slice::from_raw_parts(pcm, count) };
    match engine::detect_lang(
        Path::new(&dir),
        slice,
        if sample_rate == 0 { 16_000 } else { sample_rate },
        &candidates,
        if threads == 0 { 2 } else { threads as usize },
    ) {
        Ok(Some((lang, prob))) => {
            unsafe { write_err(out_lang, out_len, &lang) };
            if !out_prob.is_null() {
                unsafe { *out_prob = prob };
            }
            1
        }
        Ok(None) => 0,
        Err(_) => -1,
    }
}
