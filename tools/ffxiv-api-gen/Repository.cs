using System.Diagnostics;
using System.Security.Cryptography;
using System.Text;

namespace Andromeda.FfxivApiGen;

public static class Repository
{
    public const string PinnedCommit = "cbc865fb8a24b434db4437daa565e024e4285f7b";

    public static string Git(string clone, params string[] args)
    {
        var psi = new ProcessStartInfo("git") { WorkingDirectory = clone, RedirectStandardOutput = true, RedirectStandardError = true, UseShellExecute = false };
        foreach (var arg in args) psi.ArgumentList.Add(arg);
        using var process = Process.Start(psi) ?? throw new InvalidOperationException("failed to start git");
        string stdout = process.StandardOutput.ReadToEnd();
        string stderr = process.StandardError.ReadToEnd();
        process.WaitForExit();
        if (process.ExitCode != 0) throw new InvalidOperationException($"git {string.Join(' ', args)} failed: {stderr.Trim()}");
        return stdout.Trim();
    }

    public static List<SourceInventory> Verify(string clone)
    {
        string commit = Git(clone, "rev-parse", "HEAD");
        if (!string.Equals(commit, PinnedCommit, StringComparison.OrdinalIgnoreCase))
            throw new InvalidOperationException($"clone commit {commit} is not pinned {PinnedCommit}");
        string status = Git(clone, "status", "--porcelain");
        if (status.Length != 0) throw new InvalidOperationException("pinned clone is not clean: " + status);

        var files = Git(clone, "ls-files", "-z", "--", "*.cs").Split('\0', StringSplitOptions.RemoveEmptyEntries)
            .OrderBy(static x => x, StringComparer.Ordinal).ToList();
        var result = new List<SourceInventory>(files.Count);
        foreach (string relative in files)
        {
            string full = Path.Combine(clone, relative.Replace('/', Path.DirectorySeparatorChar));
            byte[] bytes = File.ReadAllBytes(full);
            string origin = relative.StartsWith("FFXIVClientStructs/", StringComparison.Ordinal) ? "api" :
                relative.StartsWith("InteropGenerator.Runtime/", StringComparison.Ordinal) ? "runtime" :
                relative.StartsWith("FFXIVClientStructs.Generators/", StringComparison.Ordinal) || relative.StartsWith("InteropGenerator/", StringComparison.Ordinal) ? "generator" : "tooling";
            string disposition = origin == "api" ? "compiled-api-input" : origin == "runtime" ? "compiled-runtime-input" : "inventory-only";
            result.Add(new SourceInventory { Path = relative, Sha256 = Sha(bytes), Origin = origin, Disposition = disposition, Bytes = bytes.Length });
        }
        return result;
    }

    public static string Sha(ReadOnlySpan<byte> bytes) => Convert.ToHexString(SHA256.HashData(bytes)).ToLowerInvariant();
    public static string Sha(string text) => Sha(Encoding.UTF8.GetBytes(text));
}
