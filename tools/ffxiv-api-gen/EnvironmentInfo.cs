using System.Reflection;

namespace Andromeda.FfxivApiGen;

public sealed class EnvironmentInfo
{
    public required string SdkPath { get; init; }
    public required string SdkVersion { get; init; }
    public required string ReferencePackPath { get; init; }
    public required string ReferencePackVersion { get; init; }
    public required string TargetFramework { get; init; }
    public required string RoslynPath { get; init; }
    public required string RoslynCSharpPath { get; init; }

    public static EnvironmentInfo Discover()
    {
        string dotnetRoot = Environment.GetEnvironmentVariable("DOTNET_ROOT") ?? "/usr/share/dotnet";
        string sdkRoot = Directory.EnumerateDirectories(Path.Combine(dotnetRoot, "sdk"))
            .OrderByDescending(static x => VersionKey(Path.GetFileName(x))).First();
        string sdkVersion = Path.GetFileName(sdkRoot);
        string packsRoot = Path.Combine(dotnetRoot, "packs", "Microsoft.NETCore.App.Ref");
        string pack = Directory.EnumerateDirectories(packsRoot)
            .OrderByDescending(static x => VersionKey(Path.GetFileName(x))).First();
        string referencePath = Directory.EnumerateDirectories(Path.Combine(pack, "ref"))
            .OrderByDescending(static x => x, StringComparer.Ordinal).First();
        return new EnvironmentInfo
        {
            SdkPath = sdkRoot,
            SdkVersion = sdkVersion,
            ReferencePackPath = referencePath,
            ReferencePackVersion = Path.GetFileName(pack),
            TargetFramework = Path.GetFileName(referencePath),
            RoslynPath = Path.Combine(sdkRoot, "Roslyn", "bincore", "Microsoft.CodeAnalysis.dll"),
            RoslynCSharpPath = Path.Combine(sdkRoot, "Roslyn", "bincore", "Microsoft.CodeAnalysis.CSharp.dll")
        };
    }

    public IEnumerable<string> ReferenceAssemblies() => Directory.EnumerateFiles(ReferencePackPath, "*.dll").OrderBy(static x => x, StringComparer.Ordinal);

    private static Version VersionKey(string value) => Version.TryParse(value, out Version? version) ? version : new Version(0, 0);
}
