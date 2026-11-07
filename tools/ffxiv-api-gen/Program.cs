using System.Text.Json;
using System.Text.Json.Serialization;
using System.Text.Json.Nodes;
using System.Security.Cryptography;

namespace Andromeda.FfxivApiGen;

public static class Program
{
    public static int Main(string[] args)
    {
        try
        {
            string? recoveredManifest = Value(args, "--recovered-source-manifest");
            if (args.Contains("--recovered-source-manifest", StringComparer.Ordinal))
            {
                if (string.IsNullOrWhiteSpace(recoveredManifest) || recoveredManifest.StartsWith("--", StringComparison.Ordinal))
                    throw new ArgumentException("--recovered-source-manifest requires a path");
                string[] incompatible = ["--ir", "--emit-c-api", "--emit-hook-bindings", "--emit-frozen-routing", "--emit-candidate-metadata", "--emit-legacy-layout-candidate", "--selected-callables", "--selected-binding-module", "--self-test", "--self-test-cached-integration", "--framework-layout-witnesses", "--emit-readable-bindings"];
                if (incompatible.Any(option => args.Contains(option, StringComparer.Ordinal)))
                    throw new ArgumentException("recovered source capture cannot be combined with replay, selection, or other emission modes");
            }
            if (args.Contains("--self-test", StringComparer.Ordinal) || args.Contains("--self-test-cached-integration", StringComparer.Ordinal))
            {
                RegressionTests.Run(args.Contains("--self-test-cached-integration", StringComparer.Ordinal));
                Console.WriteLine("ffxiv-api-gen self-tests: passed");
                return 0;
            }
            if (args.Contains("--framework-layout-witnesses", StringComparer.Ordinal))
            {
                FrameworkLayoutWitness.Emit(Value(args, "--output") ?? throw new ArgumentException("framework witness requires --output"));
                return 0;
            }
            if (args.Contains("--emit-readable-bindings", StringComparer.Ordinal))
            {
                string? selection = Value(args, "--selected-callables");
                ReadableBindings.Emit(
                    Value(args, "--readable-inventory") ?? throw new ArgumentException("--readable-inventory is required"),
                    Value(args, "--rust-source") ?? throw new ArgumentException("--rust-source is required"),
                    Value(args, "--output") ?? throw new ArgumentException("--output is required"),
                    selection is null ? null : ReadSelectedCallables(selection));
                return 0;
            }
            string clone = Value(args, "--clone") ?? Path.GetFullPath(Path.Combine(AppContext.BaseDirectory, "../../../.slim/clonedeps/repos/aers__FFXIVClientStructs"));
            string output = Value(args, "--output") ?? "/tmp/opencode/andromeda-full-ffxiv-api/run";
            bool emit = args.Contains("--emit", StringComparer.Ordinal); bool strict = args.Contains("--strict", StringComparer.Ordinal);
            string? helperMap = Value(args, "--helper-map");
            string? semanticMapping = Value(args, "--semantic-mapping");
            string? supportPath = Value(args, "--support");
             bool emitCApi = args.Contains("--emit-c-api", StringComparer.Ordinal);
             bool emitHookBindings = args.Contains("--emit-hook-bindings", StringComparer.Ordinal);
             bool emitCandidateMetadata = args.Contains("--emit-candidate-metadata", StringComparer.Ordinal);
             bool emitLegacyLayoutCandidate = args.Contains("--emit-legacy-layout-candidate", StringComparer.Ordinal);
             string? cApiRoot = Value(args, "--c-api-root");
             string? cApiInventory = Value(args, "--c-api-inventory");
             string? hookRoot = Value(args, "--hook-bindings-root");
             string? hookInventory = Value(args, "--hook-bindings-inventory");
             string? frozenRoutingPath = Value(args, "--frozen-routing");
             string? rustSourceRoot = Value(args, "--rust-source");
             string? selectedCallablesPath = Value(args, "--selected-callables");
             IReadOnlySet<string>? selectedCallableIds = selectedCallablesPath is null ? null : ReadSelectedCallables(selectedCallablesPath);
             string? selectedBindingModule = Value(args, "--selected-binding-module");
            supportPath ??= Path.Combine(Directory.GetCurrentDirectory(), "andromeda-ffxiv-api", "src", "native", "support", "mod.rs");
            if (!File.Exists(supportPath)) supportPath = null;
            bool skipRustCheck = args.Contains("--skip-rust-check", StringComparer.Ordinal);
            bool diagnostic = args.Contains("--diagnostic", StringComparer.Ordinal);
            int? diagnosticOwnerLimit = Value(args, "--diagnostic-owner-limit") is string ownerLimitText
                ? int.Parse(ownerLimitText, System.Globalization.CultureInfo.InvariantCulture)
                : null;
            if (diagnosticOwnerLimit is <= 0) throw new ArgumentException("--diagnostic-owner-limit must be positive");
            GeneratorDiagnostics? diagnostics = diagnostic ? new GeneratorDiagnostics(output, diagnosticOwnerLimit) : null;
            if (emitCandidateMetadata || emitLegacyLayoutCandidate)
                CandidateBindingMetadataEmitter.ValidateDestination(output, Value(args, "--candidate-rust-root") ?? Path.Combine(output, "rust"));
            Directory.CreateDirectory(output);
            string? irInput = Value(args, "--ir");
            bool emitNoIrCopy = args.Contains("--emit-no-ir-copy", StringComparer.Ordinal);
            bool emitFrozenRouting = args.Contains("--emit-frozen-routing", StringComparer.Ordinal);
            if (irInput is not null)
            {
                diagnostics?.Start("ir-read");
                string irText = File.ReadAllText(irInput);
                diagnostics?.End("ir-read", new { bytes = irText.Length });
                diagnostics?.Start("ir-deserialization");
                IrDocument? ir = JsonSerializer.Deserialize<IrDocument>(irText, new JsonSerializerOptions { PropertyNameCaseInsensitive = true });
                diagnostics?.End("ir-deserialization", ir is null ? null : new { types = ir.Types.Count, members = ir.Members.Count, unsupported = ir.Unsupported.Count });
                if (ir is null || ir.SchemaVersion != IrDocument.CurrentSchema) throw new InvalidOperationException("--ir must contain the current schema");
                if (!emit) throw new ArgumentException("--ir requires --emit");
                if (args.Contains("--emit-layout-manifest", StringComparer.Ordinal))
                {
                    LayoutSchema.Write(ir, [], Path.Combine(output, "layout.v2.json"));
                    return 0;
                }
                if (Value(args, "--verify-default-constructors") is string constructorSource)
                    SourceDefaultConstructorEmitter.Verify(ir, constructorSource);
                if (Value(args, "--verify-value-math") is string valueSource)
                {
                    object report = SourceValueMath.Verify(ir, valueSource, Value(args, "--value-math-reference") ?? throw new ArgumentException("--value-math-reference is required"));
                    File.WriteAllText(Path.Combine(output, "value-math.json"), JsonSerializer.Serialize(report, new JsonSerializerOptions { PropertyNamingPolicy = JsonNamingPolicy.CamelCase, WriteIndented = true }));
                }
                if (emitLegacyLayoutCandidate)
                {
                    LegacyLayoutCandidateEmitter.Emit(ir, irInput, output,
                        Value(args, "--legacy-metadata") ?? throw new ArgumentException("--legacy-metadata is required"),
                        Value(args, "--legacy-layout-plan") ?? throw new ArgumentException("--legacy-layout-plan is required"),
                        Value(args, "--legacy-framework-witness") ?? throw new ArgumentException("--legacy-framework-witness is required"));
                    return 0;
                }
                 if (emitFrozenRouting)
                {
                    string frozenCoverage = Value(args, "--frozen-coverage") ?? Path.Combine(Path.GetDirectoryName(irInput)!, "coverage.json");
                    if (!File.Exists(frozenCoverage)) throw new FileNotFoundException("--frozen-coverage is required for --emit-frozen-routing", frozenCoverage);
                    CoverageDocument? frozen = JsonSerializer.Deserialize<CoverageDocument>(File.ReadAllText(frozenCoverage), new JsonSerializerOptions { PropertyNameCaseInsensitive = true });
                    if (frozen is null) throw new InvalidOperationException("--frozen-coverage is not a coverage document");
                    BindingProfileEmitter.ValidateFrozen(ir, frozen.Members);
                    BindingProfileEmitter.EmitFrozen(ir, frozen, Path.Combine(output, "frozen-routing.v1.json"), Sha256(irInput), semanticMapping);
                     if (emitCApi)
                         EmitCApi(ir, frozenRoutingPath ?? Path.Combine(output, "frozen-routing.v1.json"), cApiRoot, cApiInventory, rustSourceRoot, Sha256(irInput));
                     if (emitHookBindings)
                         EmitHookBindings(ir, frozenRoutingPath ?? Path.Combine(output, "frozen-routing.v1.json"), hookRoot, hookInventory, rustSourceRoot, Sha256(irInput));
                      return 0;
                 }
                 if (emitCandidateMetadata)
                 {
                     string candidateCoveragePath = Value(args, "--candidate-coverage") ?? throw new ArgumentException("--candidate-coverage is required for candidate metadata");
                     string selectionPath = Value(args, "--candidate-selection") ?? throw new ArgumentException("--candidate-selection is required for candidate metadata");
                     string baselineRouting = Value(args, "--candidate-baseline-routing") ?? throw new ArgumentException("--candidate-baseline-routing is required for candidate metadata");
                     string baselineSemantic = Value(args, "--candidate-baseline-semantic") ?? throw new ArgumentException("--candidate-baseline-semantic is required for candidate metadata");
                     string baselineMetadata = Value(args, "--candidate-baseline-metadata") ?? throw new ArgumentException("--candidate-baseline-metadata is required for candidate metadata");
                     string? candidateRustRoot = Value(args, "--candidate-rust-root");
                      CoverageDocument suppliedCandidateCoverage = JsonSerializer.Deserialize<CoverageDocument>(File.ReadAllText(candidateCoveragePath), new JsonSerializerOptions { PropertyNameCaseInsensitive = true })
                          ?? throw new InvalidOperationException("--candidate-coverage is not a coverage document");
                      CandidateSelectionIds selected = ReadCandidateSelection(selectionPath);
                      EmissionResult candidateReplay;
                      CoverageDocument candidateCoverage;
                      string actualCandidateCoveragePath;
                      if (candidateRustRoot is null)
                      {
                           candidateReplay = RustEmitter.EmitCandidate(ir, output, selected.Ids.ToHashSet(StringComparer.Ordinal), helperMap, supportPath, selectedBindingModule);
                          if (selected.Purpose == CandidateChatSelection.Purpose)
                          {
                              CoverageRecord selectedCoverage = candidateReplay.Coverage.Members.SingleOrDefault(member => member.Id == CandidateChatSelection.PrintMessageId)
                                  ?? throw new InvalidOperationException("fresh chat candidate coverage is missing selected PrintMessage");
                              if (selectedCoverage.Status != "callable-emitted")
                                  throw new InvalidOperationException("fresh chat candidate coverage did not emit selected PrintMessage: " + selectedCoverage.Status);
                              candidateCoverage = candidateReplay.Coverage;
                              actualCandidateCoveragePath = Path.Combine(output, "candidate-replay-coverage.json");
                              File.WriteAllText(actualCandidateCoveragePath, JsonSerializer.Serialize(candidateCoverage, new JsonSerializerOptions { WriteIndented = true, PropertyNamingPolicy = JsonNamingPolicy.CamelCase }) + "\n");
                          }
                          else
                          {
                              candidateCoverage = suppliedCandidateCoverage;
                              actualCandidateCoveragePath = candidateCoveragePath;
                          }
                      }
                      else
                      {
                          candidateCoverage = suppliedCandidateCoverage;
                          actualCandidateCoveragePath = candidateCoveragePath;
                          candidateReplay = new EmissionResult { RustRoot = Path.GetFullPath(candidateRustRoot), Coverage = candidateCoverage, EmittedTypes = candidateCoverage.EmittedTypes, RejectedTypes = candidateCoverage.RejectedTypes, EmittedMembers = candidateCoverage.EmittedMembers };
                      }
                      CandidateEmissionResult candidate = CandidateBindingMetadataEmitter.Emit(ir, candidateCoverage, output, irInput, actualCandidateCoveragePath, selectionPath, baselineRouting, baselineSemantic, baselineMetadata, candidateReplay.RustRoot, selectedBindingModule);
                     File.WriteAllText(Path.Combine(output, "candidate-emission-summary.json"), JsonSerializer.Serialize(new { selected = candidate.Records.Count, emittedTypes = candidateReplay.EmittedTypes, emittedMembers = candidateReplay.EmittedMembers, rustRoot = candidateReplay.RustRoot }, new JsonSerializerOptions { WriteIndented = true, PropertyNamingPolicy = JsonNamingPolicy.CamelCase }) + "\n");
                     Console.WriteLine($"candidate-metadata selected={candidate.Records.Count} output={candidate.Output}");
                     return 0;
                 }
                 EmissionResult replay = RustEmitter.Emit(ir, output, helperMap, supportPath, diagnostics, selectedCallableIds, selectedBindingModule);
                string replayIr = Path.Combine(output, $"ir.v{IrDocument.CurrentSchema}.json");
                if (!emitNoIrCopy) CopyAndBindIr(irInput, replayIr);
                string provenanceIr = File.Exists(replayIr) ? replayIr : irInput;
                diagnostics?.Start("coverage-provenance");
                WriteCoverageProvenance(output, provenanceIr, ir);
                diagnostics?.End("coverage-provenance");
                bool replayRust = skipRustCheck || VerifyRust(replay.RustRoot, output);
                File.WriteAllText(Path.Combine(output, "emission-summary.json"), JsonSerializer.Serialize(new { emittedTypes = replay.EmittedTypes, rejectedTypes = replay.RejectedTypes, emittedMembers = replay.EmittedMembers, unsupportedMembers = replay.Coverage.UnsupportedMembers, rustCompile = skipRustCheck ? (bool?)null : replayRust }, new JsonSerializerOptions { WriteIndented = true, PropertyNamingPolicy = JsonNamingPolicy.CamelCase }) + "\n");
                if (diagnostics is not null)
                {
                    diagnostics.Complete(incomplete: true, new { emittedTypes = replay.EmittedTypes, emittedMembers = replay.EmittedMembers });
                    Console.Error.WriteLine("DIAGNOSTIC_INCOMPLETE: measurement output is not a candidate or profile");
                    return 4;
                }
                return skipRustCheck || replayRust ? 0 : 3;
            }
            if (emitCApi || emitHookBindings)
                throw new ArgumentException("--emit-c-api/--emit-hook-bindings require --ir and --emit");
            RecoveredSourceInput? recovered = recoveredManifest is null ? null : RecoveredSourceInput.Verify(clone, recoveredManifest);
            var inventory = recovered?.Inventory ?? Repository.Verify(clone);
            string shadow = Path.Combine(output, "shadow");
            var shadowBuild = new ShadowBuild(clone, shadow, recovered?.ApiSources); shadowBuild.BuildAll();
            ExtractionResult result = Extractor.Run(clone, shadow, inventory, shadowBuild, recovered?.ApiSources);
            recovered?.VerifyUnchanged();
            recovered?.WriteEvidence(output);
            var options = new JsonSerializerOptions { WriteIndented = true, PropertyNamingPolicy = JsonNamingPolicy.CamelCase, DefaultIgnoreCondition = JsonIgnoreCondition.Never };
            string irPath = Path.Combine(output, $"ir.v{IrDocument.CurrentSchema}.json"); File.WriteAllText(irPath, JsonSerializer.Serialize(result.Ir, options) + "\n");
            if (emit)
            {
                EmissionResult candidate = RustEmitter.Emit(result.Ir, output, helperMap, supportPath);
                if (recovered is not null) CandidateBindingMetadataEmitter.EmitRecovered(result.Ir, candidate, output, irPath);
                WriteCoverageProvenance(output, irPath, result.Ir);
                bool rustPassed = skipRustCheck || VerifyRust(candidate.RustRoot, output);
                File.WriteAllText(Path.Combine(output, "emission-summary.json"), JsonSerializer.Serialize(new { emittedTypes = candidate.EmittedTypes, rejectedTypes = candidate.RejectedTypes, emittedMembers = candidate.EmittedMembers, unsupportedMembers = candidate.Coverage.UnsupportedMembers, rustCompile = skipRustCheck ? (bool?)null : rustPassed }, options) + "\n");
                if (!skipRustCheck && !rustPassed) return 3;
            }
            Console.WriteLine($"commit={result.Ir.CloneCommit} sources={result.Ir.Sources.Count} types={result.Ir.Types.Count} members={result.Ir.Members.Count} generated={result.Ir.Capture.GeneratedSourceTrees} unsupported={result.Ir.Unsupported.Count}");
            if (result.Ir.Capture.CompilerDiagnostics.Count != 0) Console.Error.WriteLine($"compiler diagnostics: {result.Ir.Capture.CompilerDiagnostics.Count} (see {irPath})");
            if (strict && (result.Ir.Unsupported.Count != 0 || result.Ir.Capture.CompilerDiagnostics.Count != 0)) return 2;
            return 0;
        }
        catch (Exception exception)
        {
            Console.Error.WriteLine(exception.ToString()); return 1;
        }
    }

    private static void EmitCApi(IrDocument ir, string routingPath, string? cApiRoot, string? inventoryPath, string? rustSourceRoot, string irSha256)
    {
        if (!File.Exists(routingPath)) throw new FileNotFoundException("--frozen-routing is required for --emit-c-api", routingPath);
        FrozenRoutingDocument? frozen = JsonSerializer.Deserialize<FrozenRoutingDocument>(File.ReadAllText(routingPath), new JsonSerializerOptions { PropertyNameCaseInsensitive = true });
        if (frozen is null) throw new InvalidOperationException("--frozen-routing is not a routing document");
        string root = cApiRoot ?? Path.Combine(Directory.GetCurrentDirectory(), "andromeda-ffxiv-api");
        string rust = rustSourceRoot ?? Path.Combine(root, "src", "native", "generated");
        string inventory = inventoryPath ?? Path.Combine(Directory.GetCurrentDirectory(), "scripts", "ffxiv-api-coverage", "c-api-inventory.json");
        CApiEmissionResult result = CApiEmitter.Emit(ir, frozen, root, rust, inventory, irSha256, Sha256(routingPath));
        Console.WriteLine($"c-api total={result.Total} supported={result.Supported} unsupported={result.Unsupported} schema={result.Schema} inventory={result.Inventory}");
    }

    private static void EmitHookBindings(IrDocument ir, string routingPath, string? apiRoot, string? inventoryPath, string? rustSourceRoot, string irSha256)
    {
        if (!File.Exists(routingPath)) throw new FileNotFoundException("--frozen-routing is required for --emit-hook-bindings", routingPath);
        string root = apiRoot ?? Path.Combine(Directory.GetCurrentDirectory(), "andromeda-ffxiv-api");
        string rust = rustSourceRoot ?? Path.Combine(root, "src", "native", "generated");
        string inventory = inventoryPath ?? Path.Combine(Directory.GetCurrentDirectory(), "scripts", "ffxiv-api-coverage", "hook-bindings.json");
        HookBindingEmissionResult result = HookBindingEmitter.Emit(ir, routingPath, root, rust, inventory, irSha256, Sha256(routingPath));
        Console.WriteLine($"hook-bindings total={result.Total} typed={result.Typed} static-data={result.StaticData} inventory={result.Inventory}");
    }

    private static string? Value(string[] args, string name)
    {
        int index = Array.IndexOf(args, name); return index >= 0 && index + 1 < args.Length ? args[index + 1] : null;
    }

    private static IReadOnlySet<string> ReadSelectedCallables(string path)
    {
        if (!File.Exists(path)) throw new FileNotFoundException("selected callable list is missing", path);
        string text = File.ReadAllText(path);
        string[] ids = text.TrimStart().StartsWith('{')
            ? ReadCandidateSelection(path).Ids.Distinct(StringComparer.Ordinal).ToArray()
            : text.Split('\n')
                .Select(line => line.Trim())
                .Where(line => line.Length != 0 && !line.StartsWith('#'))
                .Distinct(StringComparer.Ordinal)
                .ToArray();
        if (ids.Length == 0) throw new InvalidOperationException("selected callable list is empty");
        return ids.ToHashSet(StringComparer.Ordinal);
    }

    private static CandidateSelectionIds ReadCandidateSelection(string path)
    {
        using JsonDocument document = JsonDocument.Parse(File.ReadAllText(path));
        JsonElement root = document.RootElement;
        if (root.GetProperty("schemaVersion").GetInt32() != 1 || root.GetProperty("discriminator").GetString() != "andromeda.candidate-binding-metadata.v1")
            throw new InvalidOperationException("candidate selection discriminator/schema mismatch");
        List<string> ids = root.GetProperty("selectedIds").EnumerateArray().Select(element => element.GetString() ?? "").ToList();
        string purpose = "";
        if (root.TryGetProperty("purpose", out JsonElement purposeElement))
        {
            if (purposeElement.ValueKind != JsonValueKind.String)
                throw new InvalidOperationException("candidate selection purpose must be a string");
            purpose = purposeElement.GetString() ?? "";
        }
        return new CandidateSelectionIds(purpose, ids);
    }

    private sealed record CandidateSelectionIds(string Purpose, IReadOnlyList<string> Ids);

    private static bool VerifyRust(string rustRoot, string output)
    {
        var psi = CreateRustCheckStartInfo(rustRoot);
        using var process = System.Diagnostics.Process.Start(psi); if (process is null) return false;
        Task<string> stdout = process.StandardOutput.ReadToEndAsync();
        Task<string> stderr = process.StandardError.ReadToEndAsync();
        process.WaitForExit();
        Task.WaitAll(stdout, stderr);
        File.WriteAllText(Path.Combine(output, "rust-harness.log"), stdout.Result + stderr.Result);
        return process.ExitCode == 0;
    }

    internal static System.Diagnostics.ProcessStartInfo CreateRustCheckStartInfo(string rustRoot)
    {
        string absoluteRoot = Path.GetFullPath(rustRoot);
        var psi = new System.Diagnostics.ProcessStartInfo("cargo") { WorkingDirectory = absoluteRoot, RedirectStandardOutput = true, RedirectStandardError = true, UseShellExecute = false };
        psi.ArgumentList.Add("check"); psi.ArgumentList.Add("--tests"); psi.ArgumentList.Add("--manifest-path"); psi.ArgumentList.Add(Path.Combine(absoluteRoot, "Cargo.toml"));
        // One-shot generated crates spend more on incremental bookkeeping than
        // they can reuse. Keep every declaration and layout assertion enabled.
        psi.Environment["CARGO_INCREMENTAL"] = "0";
        psi.ArgumentList.Add("--target"); psi.ArgumentList.Add("x86_64-pc-windows-gnu");
        psi.ArgumentList.Add("--offline");
        return psi;
    }

    private static void CopyAndBindIr(string input, string output)
    {
        if (Path.GetFullPath(input).Equals(Path.GetFullPath(output), StringComparison.OrdinalIgnoreCase)) return;
        if (File.Exists(output) && FilesEqual(input, output)) return;
        string temporary = output + ".tmp-" + Guid.NewGuid().ToString("N");
        try
        {
            File.Copy(input, temporary, overwrite: false);
            File.Move(temporary, output, overwrite: true);
        }
        finally
        {
            if (File.Exists(temporary)) File.Delete(temporary);
        }
    }

    private static bool FilesEqual(string left, string right)
    {
        FileInfo leftInfo = new(left); FileInfo rightInfo = new(right);
        if (leftInfo.Length != rightInfo.Length) return false;
        using FileStream leftStream = File.OpenRead(left); using FileStream rightStream = File.OpenRead(right);
        byte[] leftBuffer = new byte[1024 * 1024]; byte[] rightBuffer = new byte[leftBuffer.Length];
        int read;
        while ((read = leftStream.Read(leftBuffer, 0, leftBuffer.Length)) != 0)
        {
            int rightRead = rightStream.Read(rightBuffer, 0, read);
            if (rightRead != read || !leftBuffer.AsSpan(0, read).SequenceEqual(rightBuffer.AsSpan(0, rightRead))) return false;
        }
        return rightStream.ReadByte() == -1;
    }

    private static void WriteCoverageProvenance(string output, string irPath, IrDocument ir)
    {
        string coveragePath = Path.Combine(output, "coverage.json");
        if (!File.Exists(coveragePath)) return;
        JsonNode? node = JsonNode.Parse(File.ReadAllText(coveragePath));
        if (node is not JsonObject document) return;
        var sourceHashes = new JsonArray();
        foreach (SourceInventory source in ir.Sources.OrderBy(source => source.Path, StringComparer.Ordinal))
            sourceHashes.Add(new JsonObject { ["path"] = source.Path, ["sha256"] = source.Sha256, ["origin"] = source.Origin });
        document["provenance"] = new JsonObject
        {
            ["irPath"] = Path.GetFileName(irPath),
            ["irSha256"] = Sha256(irPath),
            ["cloneCommit"] = ir.CloneCommit,
            ["sourceHashes"] = sourceHashes,
            ["frameworkRegistry"] = "finite:System.Numerics.Vector3,Vector4,Quaternion,Matrix4x4;System.Half;System.Guid;System.Drawing.Point,PointF"
        };
        File.WriteAllText(coveragePath, document.ToJsonString(new JsonSerializerOptions { WriteIndented = true }) + "\n");
    }

    private static string Sha256(string path)
    {
        using FileStream stream = File.OpenRead(path);
        return Convert.ToHexString(SHA256.HashData(stream)).ToLowerInvariant();
    }
}
