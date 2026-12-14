using System.Globalization;
using System.Security.Cryptography;

namespace Cicada;

public interface ISpeechSink
{
    void Begin(int rate);
    void Write(byte[] pcm);
    Task End();
    bool Ready => true;
}

public interface ISystemVoice
{
    Task<(byte[] pcm, int rate)?> Speak(string text, string language);
    bool Has(string language);
}

public sealed record VoiceOption(string Id, string Name, string Tags);

public static class VoiceCatalog
{
    public const string SystemId = "system", MingPrefix = "ming:", CloudPrefix = "cloud:";

    public static string Key(string code) { var b = code.Split('-')[0]; return b.Length == 0 ? "en" : b; }

    public static string? MingLanguage(string code) => Key(code) is "ja" or "ko" or "de" or "fr" or "es" ? Key(code) : null;

    public static IReadOnlyList<VoiceOption> Cloud(string language, AIConfig config) =>
        config.IsLing ? Ming(language) : config.Voices.Select(v => new VoiceOption(CloudPrefix + v.Id, v.Id, v.Gender)).ToList();

    public static IReadOnlyList<VoiceOption> Ming(string language) => Key(language) switch
    {
        "en" => [new("ming:US_Emma", "Emma", "女 · 美式 · 自然对话"), new("ming:UK_George", "George", "男 · 英式 · 稳重"), new("ming:UK_Charlotte", "Charlotte", "女 · 英式 · 平稳")],
        "zh" => [new("ming:灵小雅", "小雅", "女 · 清亮 · 播报"), new("ming:灵小棠", "小棠", "女 · 温和 · 沉稳"), new("ming:灵小锋", "小锋", "男 · 温暖 · 亲切"), new("ming:灵卓然", "卓然", "男 · 沉着 · 清楚")],
        "ja" or "ko" or "de" or "fr" or "es" => [new("ming:US_Emma", "Emma", "女 · Ming"), new("ming:UK_George", "George", "男 · Ming")],
        _ => [],
    };

    public const string CloneId = "clone";
    public static readonly VoiceOption Clone = new(CloneId, "我自己的声音", "你的音色");

    public static IReadOnlyList<VoiceOption> Options(string language, AIConfig config, bool windowsHasIt = true, bool clone = false) =>
        [.. Cloud(language, config), .. windowsHasIt ? [new VoiceOption(SystemId, "Windows", "本机")] : Array.Empty<VoiceOption>(), .. clone ? [Clone] : Array.Empty<VoiceOption>()];

    public static string DefaultId(string language, AIConfig config, bool speaks, bool windowsHasIt = true) =>
        (speaks || !windowsHasIt) && Cloud(language, config) is [var first, ..] ? first.Id : SystemId;

    public static string Chosen(AppSettings settings, string language, AIConfig config, bool speaks, bool windowsHasIt = true, bool clone = false) =>
        settings.SpeakVoices.TryGetValue(Key(language), out var id) && Options(language, config, windowsHasIt, clone).Any(v => v.Id == id) ? id : DefaultId(language, config, speaks, windowsHasIt);

    public static string Sample(string language) => Key(language) switch
    {
        "zh" => "谢谢大家。我们来看一下上线时间表，并确定谁负责麦克风测试。",
        "ja" => "皆さん、ありがとうございます。発売スケジュールを確認しましょう。",
        "ko" => "감사합니다. 출시 일정을 함께 확인해 보겠습니다.",
        "es" => "Gracias a todos. Revisemos el calendario de lanzamiento.",
        "fr" => "Merci à tous. Regardons ensemble le calendrier de lancement.",
        "de" => "Danke an alle. Schauen wir uns den Zeitplan für den Start an.",
        "pt" => "Obrigado a todos. Vamos ver o cronograma de lançamento.",
        _ => "Thanks everyone. Let's look at the launch timeline and decide who owns the microphone tests.",
    };
}

public sealed class SpeakEngine
{
    public enum Phase { Idle, Recording, Translating, Speaking, Failed }

    readonly LingClient ling;
    readonly Translator translator;
    readonly SessionStore store;
    readonly AppSettings settings;
    readonly Func<string?> roomLanguage;
    readonly Func<(string id, DateTimeOffset startedAt)?> openMeeting;
    readonly ISystemVoice systemVoice;
    int lineCount;
    readonly SemaphoreSlim one = new(1, 1);

    public Phase State { get; private set; }
    public string? Said { get; private set; }
    public string? Heard { get; private set; }
    public string? Problem { get; private set; }
    public string? LastVoice { get; private set; }
    public event Action? Changed;

    public SpeakEngine(LingClient ling, Translator translator, SessionStore store, AppSettings settings,
        Func<string?> roomLanguage, Func<(string id, DateTimeOffset startedAt)?> openMeeting, ISystemVoice systemVoice)
    {
        this.ling = ling; this.translator = translator; this.store = store; this.settings = settings;
        this.roomLanguage = roomLanguage; this.openMeeting = openMeeting; this.systemVoice = systemVoice;
    }

    public string MyLanguage => settings.SpeakFrom == "system" ? Languages.FromSystem(System.Globalization.CultureInfo.CurrentUICulture.Name) : settings.SpeakFrom;

    public string Target => TargetFor(settings.SpeakTo, roomLanguage(), MyLanguage);

    public static string TargetFor(string speakTo, string? room, string mine)
    {
        if (speakTo != "room") return speakTo;
        var r = room ?? "en";
        return VoiceCatalog.Key(r) == VoiceCatalog.Key(mine) ? (VoiceCatalog.Key(mine) == "en" ? "zh-CN" : "en") : r;
    }

    DateTimeOffset? pressedAt;
    double? pressedMono;
    public LoudnessLog? Echo { get; set; }
    public const double EchoShare = 0.5;

    public static bool EchoDrop(bool echoCancelled, double playedShare) => !echoCancelled && playedShare > EchoShare;

    public void BeginRecording()
    {
        pressedAt = DateTimeOffset.Now;
        pressedMono = Echo?.Now;
        State = Phase.Recording; Said = Heard = Problem = null;
        Changed?.Invoke();
    }

    public void Cancel()
    {
        if (State == Phase.Recording) { State = Phase.Idle; Changed?.Invoke(); }
    }

    public async Task<string?> Speak(byte[] wav, ISpeechSink sink, bool echoCancelled = false)
    {
        await one.WaitAsync();
        try
        {
            var released = DateTime.UtcNow;
            var measure = PressSpeech.Measure(wav);
            Log.Debug($"speak: press of {Math.Max(0, wav.Length - 44) / 32000.0:F1} s, {measure.Summary}");
            if (!measure.Spoken)
            {
                Log.Debug("speak: nothing said in the press, nothing sent");
                State = Phase.Idle; pressedAt = null;
                Changed?.Invoke();
                return null;
            }
            if (Echo is { } echo)
            {
                var share = echo.Fraction(pressedMono ?? echo.Now - wav.Length / 32000.0, echo.Now);
                if (EchoDrop(echoCancelled, share))
                {
                    Log.Debug($"speak: the computer played through {share * 100:F0}% of the press on the plain mic (echo), nothing sent");
                    return Fail(Strings.L("对方在说话时说的，没有说出去"));
                }
                if (share > EchoShare) Log.Debug($"speak: the computer played through {share * 100:F0}% of the press, heard with echo cancellation: sending");
            }
            State = Phase.Translating; Said = Heard = Problem = null;
            Changed?.Invoke();
            var (prepared, problem) = await Prepare(wav);
            if (problem is not null) return Fail(problem);
            if (prepared is null)
            {
                State = Phase.Idle; pressedAt = null;
                Changed?.Invoke();
                return null;
            }
            var (heard, text, to) = (prepared.Heard, prepared.Text, prepared.To);
            if (!sink.Ready) return Fail(Strings.L("没有虚拟麦克风 · 没有说出去"));
            var translatedAt = DateTime.UtcNow;
            Heard = text;
            State = Phase.Speaking;
            Changed?.Invoke();
            Record(heard, text, to, pressedAt ?? DateTimeOffset.Now.AddSeconds(-(wav.Length - 44) / 32000.0));
            pressedAt = null;
            var voiced = await Voice(text, to, sink);
            Log.Debug($"speak: {heard.Lang} → {to} via {LastVoice ?? "nothing"}, translated in {(translatedAt - released).TotalMilliseconds:F0} ms, voiced by {(DateTime.UtcNow - released).TotalMilliseconds:F0} ms");
            if (!voiced) return Fail(systemVoice.Has(to) ? Strings.L("没能发出声音") : Strings.L("这台电脑没有这种语言的声音，没有发出去"));
            State = Phase.Idle;
            Changed?.Invoke();
            return text;
        }
        finally { one.Release(); }
    }

    public sealed record Prepared(Heard Heard, string Text, string To);

    async Task<(Prepared? value, string? problem)> Prepare(byte[] wav)
    {
        var to = Target;
        Heard? heard = null;
        try { heard = await translator.Hear(wav, to, MyLanguage, Priority.Speak); }
        catch (LingException e)
        {
            Log.Debug($"speak: hear failed {e.Message}");
            return (null, e.Failure is LingException.Kind.Network or LingException.Kind.Timeout ? (ling.Config.IsLing ? Strings.L("连不上 Ling，没有发出去") : Strings.LF("连不上 %@，没有发出去", ling.Config.Name)) : Strings.L("这句没翻译成 · 没有说出去"));
        }
        if (heard is null) return (null, Strings.L("没听清，没有发出去"));
        if (PressSpeech.Filler(heard.Original))
        {
            Log.Debug("speak: only a filler heard, nothing sent");
            return (null, null);
        }
        Said = heard.Original;
        var text = heard.Translation;
        if (text is null && heard.Lang != to) text = await translator.Translate(heard.Original, heard.Lang, to, Translator.Kind.Sentence, Priority.Speak);
        if (string.IsNullOrWhiteSpace(text)) return (null, Strings.L("这句没翻译成 · 没有说出去"));
        return (new Prepared(heard, text, to), null);
    }

    public Live BeginLive(ISpeechSink sink, bool echoCancelled = false) => new(this, sink, echoCancelled);

    public sealed class Live
    {
        sealed record Step(Prepared? Value, string? Problem, DateTimeOffset At);

        readonly SpeakEngine engine;
        readonly SessionSink sink;
        readonly bool echoCancelled;
        readonly TalkCutter cutter = new();
        readonly System.Threading.Channels.Channel<Task<Step>> steps = System.Threading.Channels.Channel.CreateUnbounded<Task<Step>>(new() { SingleReader = true });
        readonly Task consumer;
        readonly DateTimeOffset begun = DateTimeOffset.Now;
        readonly double? begunMono;
        string? problem;
        volatile bool cancelled;
        int voiced, pieces;
        DateTime lastFed = DateTime.UtcNow;

        internal Live(SpeakEngine engine, ISpeechSink inner, bool echoCancelled)
        {
            this.engine = engine; this.echoCancelled = echoCancelled;
            sink = new SessionSink(inner);
            begunMono = engine.Echo?.Now;
            cutter.Emitted += OnPiece;
            consumer = Task.Run(Consume);
        }

        public int Pieces => pieces;

        public void Push(ReadOnlySpan<short> samples)
        {
            lastFed = DateTime.UtcNow;
            cutter.Feed(samples);
        }

        void OnPiece(TalkCutter.Piece piece)
        {
            pieces++;
            var start = piece.Start / (double)TalkCutter.Rate;
            var at = begun.AddSeconds(start);
            var wav = Wav.Bytes(piece.Samples);
            var echoStart = begunMono + start;
            var echoEnd = echoStart + piece.Seconds;
            steps.Writer.TryWrite(Task.Run(async () =>
            {
                if (engine.Echo is { } echo && echoStart is { } from)
                {
                    var share = echo.Fraction(from, echoEnd!.Value);
                    if (EchoDrop(echoCancelled, share))
                    {
                        Log.Debug($"speak: the computer played through {share * 100:F0}% of this piece on the plain mic (echo), not sent");
                        return new Step(null, Strings.L("对方在说话时说的，没有说出去"), at);
                    }
                }
                var (value, why) = await engine.Prepare(wav);
                return new Step(value, why, at);
            }));
            engine.Phase_(Phase.Translating);
        }

        async Task Consume()
        {
            await foreach (var task in steps.Reader.ReadAllAsync())
            {
                var step = await task;
                if (cancelled) continue;
                if (step.Problem is not null) { problem = step.Problem; continue; }
                if (step.Value is null) continue;
                if (await engine.Utter(step.Value, step.At, sink)) voiced++;
                else problem = engine.systemVoice.Has(step.Value.To) ? Strings.L("没能发出声音") : Strings.L("这台电脑没有这种语言的声音，没有发出去");
            }
            await sink.Close();
        }

        public void Cancel()
        {
            cancelled = true;
            steps.Writer.TryComplete();
            _ = consumer.ContinueWith(_ => engine.Finished(), TaskScheduler.Default);
        }

        public async Task<string?> Finish()
        {
            cutter.Flush();
            steps.Writer.Complete();
            await consumer;
            Log.Debug($"speak: live press cut into {pieces} piece(s), {voiced} spoken");
            if (voiced == 0 && problem is not null) return engine.Fail(problem);
            engine.Finished();
            return engine.Heard;
        }
    }

    void Phase_(Phase phase) { if (State != Phase.Speaking) { State = phase; Changed?.Invoke(); } }

    void Finished()
    {
        State = Phase.Idle; pressedAt = null;
        Changed?.Invoke();
    }

    async Task<bool> Utter(Prepared p, DateTimeOffset at, ISpeechSink sink)
    {
        await one.WaitAsync();
        try
        {
            Heard = p.Text; Said = p.Heard.Original;
            State = Phase.Speaking;
            Changed?.Invoke();
            Record(p.Heard, p.Text, p.To, at);
            return await Voice(p.Text, p.To, sink);
        }
        finally { one.Release(); }
    }

    public void Report(string why) => Fail(why);

    string? Fail(string why)
    {
        State = Phase.Failed; Problem = why; pressedAt = null;
        Log.Debug($"speak: nothing sent ({why})");
        Changed?.Invoke();
        return null;
    }

    void Record(Heard heard, string text, string to, DateTimeOffset spokeAt)
    {
        if (openMeeting() is not { } m) return;
        var line = new TranscriptLine
        {
            Id = $"m{++lineCount}", T = Math.Max(0, (spokeAt - m.startedAt).TotalSeconds), Speaker = "me",
            Src = heard.Original, Dst = text, SrcLang = heard.Lang, DstLang = to,
        };
        store.Append(m.id, line);
    }

    public VoiceReference? Reference { get; set; }

    public bool CloneReady => ling.Clones && Reference?.Exists == true;

    public string ChosenVoice(string language) =>
        VoiceCatalog.Chosen(settings, language, ling.Config, ling.Speaks, systemVoice.Has(language), CloneReady);

    public bool Busy => State is Phase.Recording or Phase.Translating or Phase.Speaking;

    public async Task<bool> Voice(string text, string language, ISpeechSink sink, bool allowClone = true)
    {
        var config = ling.Config;
        var id = ChosenVoice(language);
        if (!allowClone && id == VoiceCatalog.CloneId) id = VoiceCatalog.DefaultId(language, config, ling.Speaks, systemVoice.Has(language));
        var prefix = config.IsLing ? VoiceCatalog.MingPrefix : VoiceCatalog.CloudPrefix;
        var reference = id == VoiceCatalog.CloneId ? Reference?.Reference() : null;
        if ((id.StartsWith(prefix) || reference is not null) && ling.Speaks)
        {
            int chunks = 0;
            var voice = reference is null ? id[prefix.Length..] : null;
            for (int attempt = 1; attempt <= 2 && chunks == 0; attempt++)
            {
                try
                {
                    await foreach (var pcm in ling.Speech(text, voice, config.IsLing ? VoiceCatalog.MingLanguage(language) : null, reference))
                    {
                        if (chunks++ == 0) sink.Begin(24000);
                        sink.Write(pcm);
                    }
                }
                catch (LingException e)
                {
                    Log.Debug($"speak: {config.Provider.Id} {(reference is null ? "voice" : "cloned voice")} failed {e.Message} (try {attempt})");
                    if (chunks > 0 || e.Failure is LingException.Kind.InvalidKey or LingException.Kind.NoKey or LingException.Kind.RateLimited or LingException.Kind.Timeout) break;
                }
            }
            ling.VoiceSpoke(chunks > 0);
            if (chunks > 0) { await sink.End(); LastVoice = reference is not null ? "clone" : config.IsLing ? "ming" : "cloud"; return true; }
        }
        var own = await systemVoice.Speak(text, language);
        if (own is not { } v || v.pcm.Length == 0) { LastVoice = null; return false; }
        sink.Begin(v.rate);
        sink.Write(v.pcm);
        await sink.End();
        LastVoice = "system";
        return true;
    }
}

public sealed class IncomingVoice
{
    public const int MaxWaiting = 3;
    public const double MaxAge = 12;

    readonly SpeakEngine engine;
    readonly Func<ISpeechSink> sink;
    readonly Func<bool> enabled;
    readonly Func<DateTime> clock;
    readonly Queue<(string text, string language, DateTime at)> queue = new();
    bool running;
    public int Dropped { get; private set; }
    public int Spoken { get; private set; }

    public IncomingVoice(SpeakEngine engine, Func<ISpeechSink> sink, Func<bool> enabled, Func<DateTime>? clock = null)
    {
        this.engine = engine; this.sink = sink; this.enabled = enabled; this.clock = clock ?? (() => DateTime.UtcNow);
    }

    public int Waiting { get { lock (queue) return queue.Count; } }

    public void Add(string text, string language)
    {
        if (!enabled() || string.IsNullOrWhiteSpace(text)) return;
        lock (queue)
        {
            queue.Enqueue((text.Trim(), language, clock()));
            Trim();
            if (running) return;
            running = true;
        }
        _ = Task.Run(Loop);
    }

    void Trim()
    {
        var now = clock();
        while (queue.Count > 0 && (queue.Count > MaxWaiting || (now - queue.Peek().at).TotalSeconds > MaxAge)) { queue.Dequeue(); Dropped++; }
    }

    async Task Loop()
    {
        while (true)
        {
            (string text, string language, DateTime at) item;
            lock (queue)
            {
                Trim();
                if (queue.Count == 0 || !enabled()) { queue.Clear(); running = false; return; }
                item = queue.Peek();
            }
            if (engine.Busy) { await Task.Delay(150); continue; }
            lock (queue) queue.Dequeue();
            try { if (await engine.Voice(item.text, item.language, sink(), allowClone: false)) Spoken++; }
            catch (Exception e) { Log.Debug($"incoming voice: failed {e.GetType().Name}"); }
        }
    }
}

public sealed class SessionSink(ISpeechSink inner) : ISpeechSink
{
    int rate;
    bool open;
    public bool Ready => inner.Ready;

    public void Begin(int rate)
    {
        if (open && rate == this.rate) return;
        if (open) inner.End().GetAwaiter().GetResult();
        inner.Begin(rate);
        this.rate = rate; open = true;
    }

    public void Write(byte[] pcm) => inner.Write(pcm);

    public Task End() => Task.CompletedTask;

    public async Task Close()
    {
        if (!open) return;
        open = false;
        await inner.End();
    }
}

public static class VirtualCable
{
    public const string PackageUrl = "https://download.vb-audio.com/Download_CABLE/VBCABLE_Driver_Pack45.zip";
    public const string PackageSha256 = "b950e39f01af1d04ea623c8f6d8eb9b6ea5c477c637295fabf20631c85116bfb";
    public const string InputName = "CABLE Input", OutputName = "CABLE Output";

    public static bool Verify(byte[] package) => Convert.ToHexString(SHA256.HashData(package)).Equals(PackageSha256, StringComparison.OrdinalIgnoreCase);
}

public static class CableDefaults
{
    public static List<(string Key, string Id)> Restore(IReadOnlyDictionary<string, string> before, IReadOnlyDictionary<string, string> after, Func<string, bool> isCable) =>
        after.Where(a => isCable(a.Value) && before.TryGetValue(a.Key, out var b) && !isCable(b))
            .Select(a => (a.Key, before[a.Key])).OrderBy(r => r.Key, StringComparer.Ordinal).ToList();

    public static string? Speaker(IEnumerable<(string Id, bool Cable)> speakers) => speakers.FirstOrDefault(s => !s.Cable).Id;

    public static bool ShouldNotify(bool speakerIsCable, bool notified) => speakerIsCable && !notified;
}

public static class PressSpeech
{
    const int Frame = 480;
    const double Needed = 0.3;

    public readonly record struct Result(double Voiced, double Floor, double Line)
    {
        public bool Spoken => Voiced >= Needed;
        public string Summary => $"voiced {Voiced.ToString("F2", CultureInfo.InvariantCulture)} s, quiet {Db(Floor)} dBFS, line {Db(Line)} dBFS";
        static string Db(double v) => v > 0 ? (20 * Math.Log10(v)).ToString("F0", CultureInfo.InvariantCulture) : "-inf";
    }

    public static bool Spoken(byte[] wav) => Measure(wav).Spoken;

    public static Result Measure(byte[] wav)
    {
        var start = wav.Length >= 44 && wav[0] == 'R' && wav[1] == 'I' ? 44 : 0;
        var n = (wav.Length - start) / 2;
        if (n < Frame) return new(0, 0, 0);
        var levels = new List<double>();
        for (var i = 0; i + Frame <= n; i += Frame)
        {
            double sum = 0;
            for (var k = i; k < i + Frame; k++) { double v = BitConverter.ToInt16(wav, start + k * 2) / 32768.0; sum += v * v; }
            levels.Add(Math.Sqrt(sum / Frame));
        }
        var floor = levels.Order().ElementAt(levels.Count / 10);
        var line = Math.Min(0.016, Math.Max(0.0063, floor * 3));
        return new(levels.Count(l => l >= line) * Frame / 16000.0, floor, line);
    }

    static readonly HashSet<string> Fillers = ["嗯", "啊", "呃", "哦", "唔", "额", "噢", "哎", "um", "uh", "hmm", "hm", "mm", "mhm", "ah", "oh", "er", "えー", "あの", "음", "어"];

    public static bool Filler(string text)
    {
        var trimmed = text.Trim();
        if (trimmed.Length is > 0 and <= 12 && (trimmed.EndsWith(':') || trimmed.EndsWith('：'))) return true;
        var words = System.Text.RegularExpressions.Regex.Split(text.ToLowerInvariant(), @"[^\p{L}]+").Where(w => w.Length > 0).ToList();
        return words.Count == 0 || words.All(w => Fillers.Contains(w) || (w.Length > 1 && w.Distinct().Count() == 1 && Fillers.Contains(w[0].ToString())));
    }
}

public sealed class LoudnessLog(Func<double>? clock = null)
{
    readonly Func<double> clock = clock ?? (() => Environment.TickCount64 / 1000.0);
    readonly Queue<(double t, bool loud)> log = new();
    public double Now => clock();

    public void Add(bool loud)
    {
        var now = Now;
        lock (log)
        {
            log.Enqueue((now, loud));
            while (log.Count > 0 && log.Peek().t < now - 60) log.Dequeue();
        }
    }

    public double Fraction(double start, double end)
    {
        lock (log)
        {
            var span = log.Where(b => b.t >= start && b.t <= end).ToList();
            return span.Count == 0 ? 0 : span.Count(b => b.loud) / (double)span.Count;
        }
    }
}

public static class EchoCancel
{
    public static readonly Guid Effect = new("6f64adbe-8211-11e2-8c70-2c27d7f001fa");

    public readonly record struct AudioEffect(Guid Id, bool CanSetState, bool On);

    public static bool InEffect(IReadOnlyList<AudioEffect>? effects) => effects?.Any(e => e.Id == Effect && e.On) ?? false;

    public static bool CanTurnOn(IReadOnlyList<AudioEffect>? effects) => effects?.Any(e => e.Id == Effect && !e.On && e.CanSetState) ?? false;
}
