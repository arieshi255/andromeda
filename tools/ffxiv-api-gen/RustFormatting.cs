using System.Diagnostics;
using System.Text;

namespace Andromeda.FfxivApiGen;

internal static class RustFormatting
{
    private const string Boundary = "// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__";

    public static string SnakeCase(string value)
    {
        var builder = new StringBuilder();
        for (int index = 0; index < value.Length; index++)
        {
            char current = value[index];
            if (!char.IsLetterOrDigit(current) && current != '_') { builder.Append('_'); continue; }
            bool boundary = index > 0 && char.IsUpper(current) && (char.IsLower(value[index - 1]) || index + 1 < value.Length && char.IsLower(value[index + 1]));
            if (boundary && builder.Length != 0 && builder[^1] != '_') builder.Append('_');
            builder.Append(char.ToLowerInvariant(current));
        }
        string result = builder.ToString();
        while (result.Contains("__", StringComparison.Ordinal)) result = result.Replace("__", "_", StringComparison.Ordinal);
        if (result.Length == 0) result = "_";
        if (char.IsDigit(result[0])) result = "_" + result;
        return RustKeyword(result);
    }

    public static string UpperSnakeCase(string value) => SnakeCase(value).ToUpperInvariant();
    public static string SourceNameAttribute(string sourceName) => $"#[doc = \"source-name: {Escape(sourceName)}\"]";
    public static string BoundaryMarker => Boundary;

    public static void FormatAndSplit(string rustRoot)
    {
        string sourceRoot = Path.Combine(rustRoot, "src");
        string[] files = Directory.GetFiles(sourceRoot, "*.rs", SearchOption.AllDirectories);
        if (files.Length == 0) return;
        string? config = FindRustfmtConfig();
        FormatFiles(rustRoot, files, config);
        if (config is not null)
        {
            string candidateConfig = Path.Combine(rustRoot, ".rustfmt.toml");
            File.WriteAllLines(candidateConfig, File.ReadLines(config).Where(line => !line.TrimStart().StartsWith("ignore =", StringComparison.Ordinal)));
        }
        foreach (string file in files) SplitIfNeeded(file, sourceRoot);
        FormatFiles(rustRoot, Directory.GetFiles(sourceRoot, "*.rs", SearchOption.AllDirectories), config);
        EnsureLineLimit(sourceRoot);
    }

    private static void FormatFiles(string rustRoot, IEnumerable<string> files, string? config)
    {
        var processInfo = new ProcessStartInfo("rustfmt") { WorkingDirectory = rustRoot, RedirectStandardOutput = true, RedirectStandardError = true, UseShellExecute = false };
        processInfo.ArgumentList.Add("--edition"); processInfo.ArgumentList.Add("2024");
        processInfo.ArgumentList.Add("--config"); processInfo.ArgumentList.Add("skip_children=true");
        if (config is not null) { processInfo.ArgumentList.Add("--config-path"); processInfo.ArgumentList.Add(config); }
        foreach (string file in files) processInfo.ArgumentList.Add(Path.GetRelativePath(rustRoot, file));
        ProcessOutputResult result = ProcessOutput.Run(processInfo, TimeSpan.FromMinutes(5));
        if (result.ExitCode != 0) throw new InvalidOperationException($"rustfmt failed ({result.ExitCode}): {result.StandardOutput}{result.StandardError}");
    }

    private static void SplitIfNeeded(string file, string sourceRoot)
    {
        string[] lines = File.ReadAllLines(file);
        if (lines.Length <= 2000) return;
        List<int> boundaries = lines.Select((line, index) => (line, index)).Where(item => item.line.Contains(Boundary, StringComparison.Ordinal)).Select(item => item.index).ToList();
        if (boundaries.Count == 0) throw new InvalidOperationException($"generated Rust item exceeds 2000 lines: {file}");
        int prefixLength = boundaries[0]; string[] prefix = lines[..prefixLength]; var parts = new List<string[]>();
        for (int index = 0; index < boundaries.Count; index++)
        {
            int start = boundaries[index]; int end = index + 1 < boundaries.Count ? boundaries[index + 1] : lines.Length; parts.Add(lines[start..end]);
        }
        string directory = Path.GetDirectoryName(file) ?? sourceRoot; string baseName = Path.GetFileNameWithoutExtension(file); string extension = Path.GetExtension(file);
        var outputNames = new List<string>(); var current = new List<string>(prefix); int part = 0;
        foreach (string[] item in parts)
        {
            if (current.Count > prefix.Length && current.Count + item.Length > 1900) { outputNames.Add(WritePart(directory, baseName, extension, part++, current)); current = new List<string>(prefix); }
            if (item.Length > 2000 - prefix.Length) throw new InvalidOperationException($"generated Rust item exceeds 2000 lines: {file}");
            current.AddRange(item);
        }
        if (current.Count > prefix.Length) outputNames.Add(WritePart(directory, baseName, extension, part, current));
        File.Delete(file); ReplaceReferences(file, outputNames);
    }

    private static string WritePart(string directory, string baseName, string extension, int part, List<string> lines)
    {
        string name = $"{baseName}__part_{part:D4}{extension}"; File.WriteAllLines(Path.Combine(directory, name), lines); return name;
    }

    private static void ReplaceReferences(string originalFile, IReadOnlyList<string> replacements)
    {
        string directory = Path.GetDirectoryName(originalFile) ?? throw new InvalidOperationException("generated Rust file has no parent directory");
        string originalName = Path.GetFileName(originalFile);
        var parentFiles = new List<string> { Path.Combine(directory, "mod.rs") };
        if (originalName.StartsWith("layout_assertions_", StringComparison.Ordinal)) parentFiles.Add(Path.Combine(directory, "layout_assertions.rs"));
        foreach (string file in parentFiles.Where(File.Exists))
        {
            if (replacements.Any(name => Path.GetFileName(file).Equals(name, StringComparison.Ordinal))) continue;
            string text = File.ReadAllText(file); string oldInclude = $"include!(\"{originalName}\");";
            if (text.Contains(oldInclude, StringComparison.Ordinal)) text = text.Replace(oldInclude, string.Join("\n", replacements.Select(name => $"include!(\"{name}\");")), StringComparison.Ordinal);
            string originalModule = Path.GetFileNameWithoutExtension(originalName);
            string replacementModules = string.Join("\n", replacements.Select((name, index) => $"#[path = \"{name}\"]\nmod {originalModule}__part_{index:D4};"));
            string oldPathDeclaration = $"#[path = \"{originalName}\"]\nmod {originalModule};";
            string oldCompactDeclaration = $"#[path=\"{originalName}\"] mod {originalModule};";
            if (text.Contains(oldPathDeclaration, StringComparison.Ordinal)) text = text.Replace(oldPathDeclaration, replacementModules, StringComparison.Ordinal);
            if (text.Contains(oldCompactDeclaration, StringComparison.Ordinal)) text = text.Replace(oldCompactDeclaration, replacementModules, StringComparison.Ordinal);
            File.WriteAllText(file, text);
        }
    }

    private static void EnsureLineLimit(string sourceRoot)
    {
        foreach (string file in Directory.GetFiles(sourceRoot, "*.rs", SearchOption.AllDirectories)) if (File.ReadLines(file).Count() > 2000) throw new InvalidOperationException($"generated Rust file exceeds 2000 lines after formatting: {file}");
    }

    private static string? FindRustfmtConfig()
    {
        for (DirectoryInfo? directory = new DirectoryInfo(Directory.GetCurrentDirectory()); directory is not null; directory = directory.Parent)
        {
            string config = Path.Combine(directory.FullName, "rustfmt.toml"); if (File.Exists(config)) return config;
        }
        return null;
    }

    private static string RustKeyword(string value) => value switch
    {
        "self" or "super" or "crate" or "Self" or "as" or "break" or "const" or "continue" or "else" or "enum" or "extern" or "false" or "fn" or "for" or "if" or "impl" or "in" or "let" or "loop" or "match" or "mod" or "move" or "mut" or "pub" or "ref" or "return" or "static" or "struct" or "trait" or "true" or "type" or "unsafe" or "use" or "where" or "while" or "async" or "await" or "dyn" or "gen" => value + "_",
        _ => value
    };

    private static string Escape(string value) => value.Replace("\\", "\\\\", StringComparison.Ordinal).Replace("\"", "\\\"", StringComparison.Ordinal).Replace("\n", "\\n", StringComparison.Ordinal);
}
