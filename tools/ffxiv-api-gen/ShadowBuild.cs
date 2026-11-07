using System.Diagnostics;
using System.Text;

namespace Andromeda.FfxivApiGen;

public sealed class ShadowBuild
{
    private readonly string clone;
    private readonly string root;
    private readonly EnvironmentInfo environment;
    private readonly IReadOnlyList<string>? apiSources;
    public string RuntimeAssembly => Path.Combine(root, "bin", "Runtime", environment.TargetFramework, "Runtime.dll");
    public string GeneratorsAssembly => Path.Combine(root, "bin", "Generators", environment.TargetFramework, "Generators.dll");
    public string InteropAssembly => Path.Combine(root, "bin", "Interop", environment.TargetFramework, "Interop.dll");
    public string ApiAssembly => Path.Combine(root, "bin", "Api", "Api.dll");
    public EnvironmentInfo Environment => environment;

    public ShadowBuild(string clone, string root, IReadOnlyList<string>? apiSources = null)
    {
        this.clone = clone;
        this.root = Path.GetFullPath(root);
        this.apiSources = apiSources;
        environment = EnvironmentInfo.Discover();
    }

    public string BuildAll()
    {
        Directory.CreateDirectory(root);
        WriteProject("Runtime", RuntimeSources(), "Runtime");
        WriteProject("Generators", GeneratorSources("FFXIVClientStructs.Generators"), "Generators");
        WriteProject("Interop", GeneratorSources("InteropGenerator"), "Interop");
        var log = new StringBuilder();
        foreach (string project in new[] { "Runtime", "Generators", "Interop" })
        {
            Run("restore", project, log);
            Run("build", project, log);
        }
        WriteApiProject();
        Run("restore", "Api", log);
        Run("build", "Api", log);
        File.Copy(RuntimeAssembly, Path.Combine(root, "bin", "Api", "Runtime.dll"), true);
        PersistLog(log);
        return log.ToString();
    }

    private void WriteApiProject()
    {
        var xml = new StringBuilder();
        xml.AppendLine("<Project Sdk=\"Microsoft.NET.Sdk\">");
        xml.AppendLine($"<PropertyGroup><TargetFramework>{environment.TargetFramework}</TargetFramework><AssemblyName>Api</AssemblyName><LangVersion>latest</LangVersion><Nullable>enable</Nullable><AllowUnsafeBlocks>true</AllowUnsafeBlocks><EnableDefaultCompileItems>false</EnableDefaultCompileItems><NoCompilerStandardLib>false</NoCompilerStandardLib><EmitCompilerGeneratedFiles>true</EmitCompilerGeneratedFiles><CompilerGeneratedFilesOutputPath>Generated</CompilerGeneratedFilesOutputPath><InteropGenerator_InteropNamespace>FFXIVClientStructs.Interop.Generated</InteropGenerator_InteropNamespace><AppendTargetFrameworkToOutputPath>false</AppendTargetFrameworkToOutputPath><RestoreIgnoreFailedSources>true</RestoreIgnoreFailedSources><RestoreSources></RestoreSources><BaseIntermediateOutputPath>obj/Api/</BaseIntermediateOutputPath><OutputPath>bin/Api/</OutputPath></PropertyGroup>");
        xml.AppendLine("<ItemGroup><Using Include=\"System\" /><Using Include=\"System.Collections.Generic\" /><Using Include=\"System.IO\" /><Using Include=\"System.Linq\" /><Using Include=\"System.Threading\" /><Using Include=\"System.Threading.Tasks\" />");
        foreach (string source in (apiSources ?? Directory.EnumerateFiles(Path.Combine(clone, "FFXIVClientStructs"), "*.cs", SearchOption.AllDirectories).ToList()).OrderBy(static x => x, StringComparer.Ordinal)) xml.AppendLine($"<Compile Include=\"{Escape(source)}\" Link=\"{Escape(Path.GetFileName(source))}\" />");
        xml.AppendLine("<CompilerVisibleProperty Include=\"InteropGenerator_InteropNamespace\" />");
        xml.AppendLine($"<Reference Include=\"Runtime\" HintPath=\"{Escape(RuntimeAssembly)}\" />");
        xml.AppendLine($"<Analyzer Include=\"{Escape(GeneratorsAssembly)}\" /><Analyzer Include=\"{Escape(InteropAssembly)}\" />");
        xml.AppendLine("</ItemGroup></Project>");
        File.WriteAllText(Path.Combine(root, "Api.csproj"), xml.ToString());
    }

    private void WriteProject(string name, IEnumerable<string> sources, string output)
    {
        string project = Path.Combine(root, name + ".csproj");
        var xml = new StringBuilder();
        xml.AppendLine("<Project Sdk=\"Microsoft.NET.Sdk\">");
        string generated = name == "Runtime" ? "<EmitCompilerGeneratedFiles>true</EmitCompilerGeneratedFiles><CompilerGeneratedFilesOutputPath>Generated/Runtime</CompilerGeneratedFilesOutputPath>" : "";
        xml.AppendLine($"<PropertyGroup><TargetFramework>{environment.TargetFramework}</TargetFramework><LangVersion>latest</LangVersion><Nullable>enable</Nullable><AllowUnsafeBlocks>true</AllowUnsafeBlocks><EnableDefaultCompileItems>false</EnableDefaultCompileItems><NoCompilerStandardLib>false</NoCompilerStandardLib>{generated}<RestoreIgnoreFailedSources>true</RestoreIgnoreFailedSources><RestoreSources></RestoreSources><BaseIntermediateOutputPath>obj/{name}/</BaseIntermediateOutputPath><OutputPath>bin/{output}/</OutputPath></PropertyGroup>");
        xml.AppendLine("<ItemGroup><Using Include=\"System\" /><Using Include=\"System.Collections.Generic\" /><Using Include=\"System.Linq\" /><Using Include=\"System.IO\" /><Using Include=\"System.Threading\" /><Using Include=\"System.Threading.Tasks\" /><Using Include=\"System.Text.Json\" /><Using Include=\"System.Text.Json.Serialization\" />");
        foreach (string source in sources.OrderBy(static x => x, StringComparer.Ordinal)) xml.AppendLine($"<Compile Include=\"{Escape(source)}\" Link=\"{Escape(Path.GetFileName(source))}\" />");
        if (name != "Runtime")
        {
            xml.AppendLine($"<Reference Include=\"Microsoft.CodeAnalysis\" HintPath=\"{Escape(environment.RoslynPath)}\" />");
            xml.AppendLine($"<Reference Include=\"Microsoft.CodeAnalysis.CSharp\" HintPath=\"{Escape(environment.RoslynCSharpPath)}\" />");
        }
        xml.AppendLine("</ItemGroup></Project>");
        File.WriteAllText(project, xml.ToString());
    }

    private IEnumerable<string> RuntimeSources() => Directory.EnumerateFiles(Path.Combine(clone, "InteropGenerator.Runtime"), "*.cs", SearchOption.AllDirectories);
    private IEnumerable<string> GeneratorSources(string directory) => Directory.EnumerateFiles(Path.Combine(clone, directory), "*.cs", SearchOption.AllDirectories);
    private static string Escape(string value) => value.Replace("&", "&amp;", StringComparison.Ordinal).Replace("\"", "&quot;", StringComparison.Ordinal);

    private void Run(string operation, string project, StringBuilder log)
    {
        string path = Path.Combine(root, project + ".csproj");
        var psi = new ProcessStartInfo("dotnet") { WorkingDirectory = root, RedirectStandardOutput = true, RedirectStandardError = true, UseShellExecute = false };
        psi.ArgumentList.Add(operation); psi.ArgumentList.Add(path); psi.ArgumentList.Add("--ignore-failed-sources"); psi.ArgumentList.Add("-v:minimal");
        psi.ArgumentList.Add("-p:BaseIntermediateOutputPath=" + Path.Combine(root, "obj", project) + Path.DirectorySeparatorChar);
        psi.ArgumentList.Add("-p:MSBuildProjectExtensionsPath=" + Path.Combine(root, "obj", project) + Path.DirectorySeparatorChar);
        string outputPath = project == "Api" ? Path.Combine(root, "bin", project) : Path.Combine(root, "bin", project, environment.TargetFramework);
        psi.ArgumentList.Add("-p:OutputPath=" + outputPath + Path.DirectorySeparatorChar);
        if (operation == "build") psi.ArgumentList.Add("--no-restore");
        psi.Environment["DOTNET_CLI_HOME"] = System.Environment.GetEnvironmentVariable("DOTNET_CLI_HOME") ?? Path.Combine(root, "home");
        psi.Environment["NUGET_PACKAGES"] = System.Environment.GetEnvironmentVariable("NUGET_PACKAGES") ?? Path.Combine(root, "nuget");
        using var process = Process.Start(psi) ?? throw new InvalidOperationException("failed to start dotnet");
        string output = process.StandardOutput.ReadToEnd() + process.StandardError.ReadToEnd(); process.WaitForExit();
        log.AppendLine($"$ dotnet {operation} {project} (exit {process.ExitCode})"); log.AppendLine(output);
        PersistLog(log);
        if (process.ExitCode != 0) throw new InvalidOperationException($"shadow {operation} failed for {project}; see {Path.Combine(root, "shadow-build.log")}");
    }
    private void PersistLog(StringBuilder log) => File.WriteAllText(Path.Combine(root, "shadow-build.log"), log.ToString());
}
