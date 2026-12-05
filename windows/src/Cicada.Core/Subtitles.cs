namespace Cicada;

public static class SubtitleMode
{
    public const string Both = "both", Translation = "translation", Original = "original";

    public static (string Top, string Main) Displayed(string src, string? dst, string mode)
    {
        if (mode == Original) return ("", src);
        var translated = !string.IsNullOrEmpty(dst) && dst != src;
        if (mode == Translation) return ("", translated ? dst! : src);
        return translated ? (src, dst!) : ("", src);
    }
}
