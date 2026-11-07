using System.Text.Json;

namespace Andromeda.FfxivApiGen;

/// <summary>
/// Explicit, hashed recovered declarations in a mutable FCS copy. The upstream
/// runtime/generators remain pinned; this is input provenance, not authorization.
/// </summary>
public sealed class RecoveredSourceInput
{
    private static readonly string[] ToolDirectories = ["InteropGenerator.Runtime", "InteropGenerator", "FFXIVClientStructs.Generators"];
    private readonly string clone;
    private readonly string manifestPath;
    private readonly byte[] manifestBytes;
    public List<SourceInventory> Inventory { get; }
    public IReadOnlyList<string> ApiSources { get; }

    private RecoveredSourceInput(string clone, string manifestPath, byte[] manifestBytes, List<SourceInventory> inventory, List<string> sources)
    {
        this.clone = clone;
        this.manifestPath = manifestPath;
        this.manifestBytes = manifestBytes;
        Inventory = inventory;
        ApiSources = sources;
    }

    public static RecoveredSourceInput Verify(string clone, string manifestPath)
    {
        clone = Path.GetFullPath(clone);
        manifestPath = Path.GetFullPath(manifestPath);
        byte[] bytes = File.ReadAllBytes(manifestPath);
        using JsonDocument document = JsonDocument.Parse(bytes);
        JsonElement root = document.RootElement;
        if (root.GetProperty("schemaVersion").GetInt32() != 1 ||
            root.GetProperty("discriminator").GetString() != "andromeda.recovered-native-input.v1" ||
            root.GetProperty("upstreamCommit").GetString() != Repository.PinnedCommit ||
            Repository.Git(clone, "rev-parse", "HEAD") != Repository.PinnedCommit)
            throw new InvalidOperationException("recovered input schema or upstream toolchain commit mismatch");
        string target = root.GetProperty("executableSha256").GetString() ?? "";
        if (target.Length != 64 || !target.All(Uri.IsHexDigit) || target.All(character => character == '0'))
            throw new InvalidOperationException("recovered input requires an exact executable SHA-256");

        VerifyTooling(clone);

        var inventory = new List<SourceInventory>();
        // Preserve the excluded upstream API inventory so the bounded input is
        // explicit rather than appearing to recover the complete modern family.
        foreach (string relative in Repository.Git(clone, "ls-files", "-z", "--", "*.cs").Split('\0', StringSplitOptions.RemoveEmptyEntries).Order(StringComparer.Ordinal))
        {
            bool runtime = relative.StartsWith("InteropGenerator.Runtime/", StringComparison.Ordinal);
            bool generator = ToolDirectories.Skip(1).Any(directory => relative.StartsWith(directory + "/", StringComparison.Ordinal));
            byte[] content = File.ReadAllBytes(Path.Combine(clone, relative));
            inventory.Add(new SourceInventory {
                Path = relative, Sha256 = Repository.Sha(content), Bytes = content.Length,
                Origin = runtime ? "runtime" : generator ? "generator" : "excluded-upstream",
                Disposition = runtime ? "compiled-runtime-input" : "inventory-only"
            });
        }

        var sources = new List<string>();
        var seen = new HashSet<string>(StringComparer.Ordinal);
        foreach (JsonElement entry in root.GetProperty("apiSources").EnumerateArray())
        {
            string relative = entry.GetProperty("path").GetString() ?? "";
            if (!relative.StartsWith("research/", StringComparison.Ordinal) || !relative.EndsWith(".cs", StringComparison.Ordinal) ||
                relative.Contains('\\') || relative.Split('/').Any(part => part is "" or "." or "..") || !seen.Add(relative))
                throw new InvalidOperationException("invalid or duplicate recovered API path: " + relative);
            string full = Path.Combine(clone, relative);
            byte[] content = File.ReadAllBytes(full);
            string hash = Repository.Sha(content);
            if (hash != entry.GetProperty("sha256").GetString())
                throw new InvalidOperationException("recovered API source hash mismatch: " + relative);
            sources.Add(full);
            inventory.RemoveAll(source => source.Path == relative);
            inventory.Add(new SourceInventory { Path = relative, Sha256 = hash, Bytes = content.Length, Origin = "api", Disposition = "compiled-api-input" });
        }
        if (sources.Count == 0) throw new InvalidOperationException("recovered API source selection is empty");
        return new RecoveredSourceInput(clone, manifestPath, bytes, inventory, sources);
    }

    public void VerifyUnchanged()
    {
        if (Repository.Git(clone, "rev-parse", "HEAD") != Repository.PinnedCommit)
            throw new InvalidOperationException("upstream toolchain commit changed during recovered capture");
        VerifyTooling(clone);
        if (!File.ReadAllBytes(manifestPath).AsSpan().SequenceEqual(manifestBytes))
            throw new InvalidOperationException("recovered source manifest changed during capture");
        foreach (SourceInventory source in Inventory)
            if (Repository.Sha(File.ReadAllBytes(Path.Combine(clone, source.Path))) != source.Sha256)
                throw new InvalidOperationException("source changed during recovered capture: " + source.Path);
    }

    private static void VerifyTooling(string clone)
    {
        foreach (string directory in ToolDirectories)
            if (Repository.Git(clone, "status", "--porcelain", "--untracked-files=all", "--ignored", "--", directory).Length != 0)
                throw new InvalidOperationException("recovered input must use unchanged pinned tooling: " + directory);
    }

    public void WriteEvidence(string output)
    {
        File.WriteAllBytes(Path.Combine(output, "recovered-source-input.json"), manifestBytes);
        File.WriteAllText(Path.Combine(output, "recovered-source-input.sha256"), Repository.Sha(manifestBytes) + "\n");
    }
}
