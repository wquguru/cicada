namespace Cicada;

public sealed class TalkCutter
{
    public const int Rate = 16000;
    const int Frame = 480;

    public sealed record Piece(short[] Samples, int Start)
    {
        public double Seconds => Samples.Length / (double)Rate;
    }

    readonly double pause, minVoiced, minPiece, maxPiece;
    readonly List<short> buffer = [];
    readonly List<double> levels = [];
    readonly List<double> floorWindow = [];
    short[] partial = [];
    int pieceStart;

    public event Action<Piece>? Emitted;

    public TalkCutter(double pause = 0.45, double minVoiced = 0.35, double minPiece = 0.9, double maxPiece = 6.0)
    {
        this.pause = pause; this.minVoiced = minVoiced; this.minPiece = minPiece; this.maxPiece = maxPiece;
    }

    double Line
    {
        get
        {
            if (floorWindow.Count < 3) return 0.0063;
            var floor = floorWindow.Order().ElementAt(floorWindow.Count / 10);
            return Math.Min(0.016, Math.Max(0.0063, floor * 3));
        }
    }

    public void Feed(ReadOnlySpan<short> samples)
    {
        int at = 0;
        if (partial.Length > 0)
        {
            var take = Math.Min(Frame - partial.Length, samples.Length);
            partial = [.. partial, .. samples[..take].ToArray()];
            at = take;
            if (partial.Length < Frame) return;
            Frame1(partial);
            partial = [];
        }
        for (; at + Frame <= samples.Length; at += Frame) Frame1(samples.Slice(at, Frame).ToArray());
        if (at < samples.Length) partial = samples[at..].ToArray();
    }

    public void Flush()
    {
        if (partial.Length > 0) { buffer.AddRange(partial); levels.Add(0); partial = []; }
        Emit(buffer.Count, tail: true);
    }

    void Frame1(short[] frame)
    {
        double sum = 0;
        foreach (var s in frame) { var v = s / 32768.0; sum += v * v; }
        var level = Math.Sqrt(sum / Frame);
        buffer.AddRange(frame);
        levels.Add(level);
        floorWindow.Add(level);
        if (floorWindow.Count > 300) floorWindow.RemoveAt(0);

        var line = Line;
        var seconds = buffer.Count / (double)Rate;
        var voiced = levels.Count(l => l >= line) * Frame / (double)Rate;
        if (voiced < minVoiced)
        {
            if (seconds > 1.0 && levels.Count > 0 && levels[^1] < line) Trim();
            return;
        }
        var quiet = 0;
        for (var i = levels.Count - 1; i >= 0 && levels[i] < line; i--) quiet++;
        var quietSeconds = quiet * Frame / (double)Rate;
        if (quietSeconds >= pause && seconds >= minPiece) { Emit(buffer.Count, tail: false); return; }
        if (seconds >= maxPiece) Emit(QuietestCut(), tail: false);
    }

    void Trim()
    {
        var drop = Math.Max(0, levels.Count - 8);
        if (drop == 0) return;
        buffer.RemoveRange(0, drop * Frame);
        levels.RemoveRange(0, drop);
        pieceStart += drop * Frame;
    }

    int QuietestCut()
    {
        var from = Math.Max(1, levels.Count - (int)(1.5 * Rate / Frame));
        var best = levels.Count;
        var low = double.MaxValue;
        for (var i = from; i < levels.Count; i++)
            if (levels[i] <= low) { low = levels[i]; best = i; }
        return Math.Max(1, best) * Frame;
    }

    void Emit(int count, bool tail)
    {
        if (count <= 0) return;
        var line = Line;
        var framesTaken = count / Frame + (count % Frame > 0 ? 1 : 0);
        framesTaken = Math.Min(framesTaken, levels.Count);
        var voiced = levels.Take(framesTaken).Count(l => l >= line) * Frame / (double)Rate;
        var samples = buffer.Take(count).ToArray();
        var start = pieceStart;
        buffer.RemoveRange(0, Math.Min(count, buffer.Count));
        levels.RemoveRange(0, framesTaken);
        pieceStart += count;
        if (voiced >= (tail ? 0.3 : minVoiced)) Emitted?.Invoke(new Piece(samples, start));
    }
}
