using System.Text;
using System.Text.Json;
using System.Diagnostics;

namespace Andromeda.FfxivApiGen;

public sealed class EmissionResult
{
    public required string RustRoot { get; init; }
    public required CoverageDocument Coverage { get; init; }
    public int EmittedTypes { get; init; }
    public int RejectedTypes { get; init; }
    public int EmittedMembers { get; init; }
}

internal static class CandidateChatSelection
{
    internal const string Purpose = "chat-selection-v1";
    internal const string PrintMessageId = "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureLogModule.PrintMessage(FFXIVClientStructs.FFXIV.Client.UI.Misc.LogInfo,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.Int32,System.Boolean)~System.UInt32";
    internal const string LogInfoTypeId = "T:FFXIVClientStructs.FFXIV.Client.UI.Misc.LogInfo";
    internal const string LogInfoSignature = "global::FFXIVClientStructs.FFXIV.Client.UI.Misc.LogInfo";
    internal const string PinnedSourceHash = "92e28e9a826e513b336246235e065182d91f4b0c22fb903b8ddea01eaaa0bd20";
}

internal sealed class GeneratorDiagnostics
{
    private sealed class StageRecord
    {
        public string Name { get; init; } = "";
        public double StartElapsedMs { get; set; }
        public double DurationMs { get; set; }
        public double ElapsedMs { get; set; }
        public long AllocatedBytes { get; set; }
        public long PeakWorkingSetBytes { get; set; }
        public object? Details { get; set; }
    }

    private readonly Stopwatch _clock = Stopwatch.StartNew();
    private readonly string _output;
    private readonly List<StageRecord> _stages = [];
    private readonly Dictionary<string, long> _counters = new(StringComparer.Ordinal);
    private StageRecord? _current;
    private string _currentStage = "";
    private string _currentOwner = "";
    private int _ownerCompleted;
    private int _ownerTotal;
    private double _ownerStartElapsedMs;

    public int? OwnerLimit { get; }

    public GeneratorDiagnostics(string output, int? ownerLimit)
    {
        _output = output;
        OwnerLimit = ownerLimit;
        Console.Error.WriteLine($"DIAGNOSTIC_BEGIN ownerLimit={(ownerLimit?.ToString(System.Globalization.CultureInfo.InvariantCulture) ?? "all")}");
        Console.Error.Flush();
    }

    public void Start(string name)
    {
        if (_current is not null) throw new InvalidOperationException("diagnostic stage already active: " + _currentStage);
        _currentStage = name;
        _currentOwner = "";
        _ownerCompleted = 0;
        _ownerTotal = 0;
        _ownerStartElapsedMs = 0;
        _current = new StageRecord { Name = name, StartElapsedMs = _clock.Elapsed.TotalMilliseconds };
        Console.Error.WriteLine($"DIAGNOSTIC_STAGE_START name={name} elapsedMs={_clock.Elapsed.TotalMilliseconds:F3}");
        Console.Error.Flush();
    }

    public void End(string name, object? details = null)
    {
        if (_current is null || !string.Equals(_current.Name, name, StringComparison.Ordinal)) throw new InvalidOperationException("diagnostic stage mismatch: " + name);
        _current.ElapsedMs = _clock.Elapsed.TotalMilliseconds;
        _current.DurationMs = _current.ElapsedMs - _current.StartElapsedMs;
        _current.AllocatedBytes = GC.GetTotalAllocatedBytes(true);
        _current.PeakWorkingSetBytes = Process.GetCurrentProcess().PeakWorkingSet64;
        _current.Details = details;
        _stages.Add(_current);
        Console.Error.WriteLine($"DIAGNOSTIC_STAGE_END name={name} startElapsedMs={_current.StartElapsedMs:F3} durationMs={_current.DurationMs:F3} endElapsedMs={_current.ElapsedMs:F3} allocatedBytes={_current.AllocatedBytes} peakWorkingSetBytes={_current.PeakWorkingSetBytes} lastOwner={(_currentOwner.Length == 0 ? "-" : _currentOwner)}");
        Console.Error.Flush();
        _current = null;
        _currentStage = "";
        _currentOwner = "";
    }

    public void OwnerBegin(string stage, string owner, int completed, int total, int members)
    {
        if (_current is null || !string.Equals(_current.Name, stage, StringComparison.Ordinal)) throw new InvalidOperationException("diagnostic owner stage mismatch: " + stage);
        _currentStage = stage;
        _currentOwner = owner;
        _ownerCompleted = completed;
        _ownerTotal = total;
        _ownerStartElapsedMs = _clock.Elapsed.TotalMilliseconds;
        Console.Error.WriteLine($"DIAGNOSTIC_OWNER_BEGIN stage={stage} completed={completed} total={total} members={members} owner={owner} elapsedMs={_ownerStartElapsedMs:F3}");
        Console.Error.Flush();
    }

    public void OwnerEnd(string stage, string owner, int completed, int total, int members)
    {
        if (_current is null || !string.Equals(_current.Name, stage, StringComparison.Ordinal)) throw new InvalidOperationException("diagnostic owner stage mismatch: " + stage);
        double elapsedMs = _clock.Elapsed.TotalMilliseconds;
        _currentStage = stage;
        _currentOwner = owner;
        _ownerCompleted = completed;
        _ownerTotal = total;
        Console.Error.WriteLine($"DIAGNOSTIC_OWNER_END stage={stage} completed={completed} total={total} members={members} owner={owner} durationMs={elapsedMs - _ownerStartElapsedMs:F3} elapsedMs={elapsedMs:F3}");
        Console.Error.Flush();
    }

    public void OwnerProgress(string stage, string owner, int completed, int total, int members)
    {
        _currentStage = stage;
        _currentOwner = owner;
        _ownerCompleted = completed;
        _ownerTotal = total;
        AddCounter("ownersVisited");
        AddCounter("membersInVisitedOwners", members);
        if (completed == 1 || completed == total || completed % 64 == 0)
        {
            Console.Error.WriteLine($"DIAGNOSTIC_OWNER stage={stage} completed={completed} total={total} members={members} owner={owner}");
            Console.Error.Flush();
        }
    }

    public void AddCounter(string name, long value = 1)
        => _counters[name] = _counters.TryGetValue(name, out long current) ? current + value : value;

    public void Complete(bool incomplete, object? details = null)
    {
        if (_current is not null)
        {
            Console.Error.WriteLine($"DIAGNOSTIC_STAGE_UNCLOSED name={_currentStage} lastOwner={(_currentOwner.Length == 0 ? "-" : _currentOwner)}");
            Console.Error.Flush();
        }
        Directory.CreateDirectory(_output);
        var document = new
        {
            schemaVersion = 1,
            incomplete,
            elapsedMs = _clock.Elapsed.TotalMilliseconds,
            ownerLimit = OwnerLimit,
            lastStage = _currentStage,
            lastOwner = _currentOwner,
            ownerCompleted = _ownerCompleted,
            ownerTotal = _ownerTotal,
            stages = _stages,
            counters = _counters,
            details
        };
        File.WriteAllText(Path.Combine(_output, "diagnostic-measurement.json"), JsonSerializer.Serialize(document, new JsonSerializerOptions { WriteIndented = true }) + "\n");
    }
}

internal sealed class RustTypeInfo
{
    public required TypeRecord Record { get; init; }
    public required string Domain { get; init; }
    public required string ModulePath { get; init; }
    public required string Name { get; init; }
    public required string RustPath { get; init; }
    public required string Classification { get; init; }
    public bool Emitted { get; set; }
    public bool Carrier { get; set; }
    public bool AddressCopy { get; set; }
    public bool SourceLayoutView { get; set; }
    public int? SourceExtent { get; set; }
    public string? Rejection { get; set; }
}

internal sealed class NamespaceNode
{
    public string Name { get; }
    public SortedDictionary<string, NamespaceNode> Children { get; } = new(StringComparer.Ordinal);
    public List<DefinitionEntry> Definitions { get; } = [];
    public NamespaceNode(string name) => Name = name;
}

internal sealed record DefinitionEntry(string FileName, string Text);

public static class RustEmitter
{
    private static readonly string[] Domains = ["client", "common", "component", "havok", "std", "interop", "sqex", "application", "shader"];

    public static EmissionResult Emit(IrDocument ir, string output, string? helperMapPath = null, string? supportPath = null)
        => Emit(ir, output, helperMapPath, supportPath, null, null);

    internal static EmissionResult EmitCandidate(IrDocument ir, string output, IReadOnlySet<string> selectedCallableIds, string? helperMapPath = null, string? supportPath = null, string? bindingModule = null)
        => Emit(ir, output, helperMapPath, supportPath, null, selectedCallableIds, bindingModule);

    internal static EmissionResult Emit(IrDocument ir, string output, string? helperMapPath, string? supportPath, GeneratorDiagnostics? diagnostics)
        => Emit(ir, output, helperMapPath, supportPath, diagnostics, null);

    internal static EmissionResult Emit(IrDocument ir, string output, string? helperMapPath, string? supportPath, GeneratorDiagnostics? diagnostics, IReadOnlySet<string>? selectedCallableIds, string? bindingModule = null)
    {
        string root = Path.Combine(output, "rust");
        Directory.CreateDirectory(root);
        Directory.CreateDirectory(Path.Combine(root, "src", "native"));
        HashSet<string> existingSignatures = ir.Types.Select(type => type.Signature).ToHashSet(StringComparer.Ordinal);
        diagnostics?.Start("framework-discovery");
        var frameworkTypes = FrameworkLayouts.ReachableTypes(ir).Where(type => !existingSignatures.Contains(type.Signature)).ToList();
        diagnostics?.End("framework-discovery", new { types = frameworkTypes.Count });
        diagnostics?.Start("indexing");
        var nativeTypes = ir.Types.Where(IsNativeDeclaration).Concat(frameworkTypes).OrderBy(static x => x.Id, StringComparer.Ordinal).ToList();
        var infos = CreateTypeInfos(nativeTypes);
        var bySignature = infos.Values.ToDictionary(static x => x.Record.Signature, static x => x, StringComparer.Ordinal);
        var typeIndex = new EmissionTypeIndex(bySignature);
        var frameworkMembers = FrameworkLayouts.MembersFor(frameworkTypes).ToList();
        var emissionMembers = ir.Members.Concat(frameworkMembers).ToList();
        var membersByOwner = emissionMembers.GroupBy(static x => x.ContainingTypeId).ToDictionary(static x => x.Key, static x => x.ToList(), StringComparer.Ordinal);
        var allTypesById = ir.Types.Concat(frameworkTypes).ToDictionary(static x => x.Id, StringComparer.Ordinal);
        bool candidatePrintMessage = selectedCallableIds?.Contains(CandidateChatSelection.PrintMessageId) == true;
        bool narrowSourceViews = selectedCallableIds is not null && bindingModule is not null;
        if (candidatePrintMessage)
        {
            string witnessReason = "type missing";
            bool witnessed = infos.TryGetValue(CandidateChatSelection.LogInfoTypeId, out RustTypeInfo? logInfo) &&
                WitnessedLogInfoValue(logInfo.Record, membersByOwner, out witnessReason);
            if (!witnessed)
                throw new InvalidOperationException("candidate PrintMessage requires witnessed LogInfo value: " + witnessReason);
        }
        diagnostics?.End("indexing", new { types = infos.Count, members = emissionMembers.Count, owners = membersByOwner.Count });
        IReadOnlyList<RustTypeInfo> plannedInfos = diagnostics?.OwnerLimit is int ownerLimit
            ? infos.Values.OrderBy(static x => x.RustPath, StringComparer.Ordinal).Take(ownerLimit).ToList()
            : infos.Values.OrderBy(static x => x.RustPath, StringComparer.Ordinal).ToList();
        HashSet<string>? plannedOwnerIds = diagnostics is null ? null : plannedInfos.Select(static x => x.Record.Id).ToHashSet(StringComparer.Ordinal);
        diagnostics?.AddCounter("plannedOwners", plannedInfos.Count);
        diagnostics?.Start("source-planning");
        int plannedIndex = 0;
        foreach (RustTypeInfo info in plannedInfos)
        {
            plannedIndex++;
            int ownerMembers = membersByOwner.TryGetValue(info.Record.Id, out List<MemberRecord>? sourceOwnerMembers) ? sourceOwnerMembers.Count : 0;
            diagnostics?.OwnerBegin("source-planning", info.RustPath, plannedIndex, plannedInfos.Count, ownerMembers);
            // The normal source-view refusal remains global.  The one selected
            // PrintMessage lane is allowed to use LogInfo as a value only after
            // the retained IR witness has passed the exact structural checks
            // above; every other source explicit type remains a view.
            if (candidatePrintMessage && info.Record.Id == CandidateChatSelection.LogInfoTypeId)
            {
                info.SourceLayoutView = false;
                info.SourceExtent = null;
            }
            else if (SourceLayoutViews.TryCreate(info.Record, typeIndex, membersByOwner, allTypesById, narrowSourceViews, out SourceLayoutViews.Plan sourcePlan, out _))
            {
                info.SourceLayoutView = true;
                info.SourceExtent = sourcePlan.Extent;
            }
            diagnostics?.OwnerProgress("source-planning", info.RustPath, plannedIndex, plannedInfos.Count, ownerMembers);
            diagnostics?.OwnerEnd("source-planning", info.RustPath, plannedIndex, plannedInfos.Count, ownerMembers);
        }
        diagnostics?.End("source-planning", new { plannedOwners = plannedInfos.Count });
        var coverageTypes = new List<CoverageRecord>();
        var coverageMembers = new List<CoverageRecord>();
        var domainRoots = Domains.ToDictionary(static x => x, static x => new NamespaceNode(x), StringComparer.Ordinal);
        var emittedFields = new Dictionary<string, HashSet<string>>(StringComparer.Ordinal);
        int emittedTypes = 0;
        diagnostics?.Start("readiness");
        Dictionary<string, string?> readiness = ComputeReadiness(infos, typeIndex, membersByOwner, allTypesById, narrowSourceViews, plannedOwnerIds, diagnostics);
        diagnostics?.End("readiness", new { entries = readiness.Count });
        diagnostics?.Start("type-emission");
        int emissionIndex = 0;
        foreach (RustTypeInfo info in plannedInfos)
        {
            emissionIndex++;
            int ownerMembers = membersByOwner.TryGetValue(info.Record.Id, out List<MemberRecord>? typeOwnerMembers) ? typeOwnerMembers.Count : 0;
            diagnostics?.OwnerBegin("type-emission", info.RustPath, emissionIndex, plannedInfos.Count, ownerMembers);
            if (!domainRoots.TryGetValue(info.Domain, out NamespaceNode? domain))
            {
                info.Rejection = "unclassified-native-domain";
                coverageTypes.Add(TypeCoverage(info, "rejected", info.Rejection));
            }
            else
            {
                string? readinessReason = readiness.TryGetValue(info.Record.Id, out string? knownReason) ? knownReason : null;
                string? rejection = null;
                string text = readinessReason is null ? EmitType(ir, info, typeIndex, emittedFields, membersByOwner, allTypesById, narrowSourceViews, out rejection) : "";
                string? finalReason = readinessReason ?? rejection;
                if (finalReason is null)
                {
                    info.Emitted = true;
                    AddDefinition(domain, info.ModulePath, SourceFileName(info.Record), text);
                    string evidence;
                    string status = "emitted";
                    if (info.SourceLayoutView && SourceLayoutViews.TryCreate(info.Record, typeIndex, membersByOwner, allTypesById, narrowSourceViews, out SourceLayoutViews.Plan sourcePlan, out _))
                    {
                        evidence = SourceLayoutViews.CoverageReason(info.Record, sourcePlan);
                        if (sourcePlan.Fields.Any(field => !field.Typed)) status = "partial";
                    }
                    else
                        evidence = info.Carrier ? "overlap-carrier-with-complete-typed-accessors" : membersByOwner.TryGetValue(info.Record.Id, out List<MemberRecord>? evidenceOwnerMembers) && evidenceOwnerMembers.Any(static x => x.FixedLength is > 0) ? "sequential-fixed-array" : membersByOwner.TryGetValue(info.Record.Id, out List<MemberRecord>? allOwnerMembers) && !allOwnerMembers.Any(member => member.Kind == "Field" && !member.IsStatic && member.ConstantValue is null) ? "source-opaque-extent" : "closed-layout";
                    if (status == "emitted") emittedTypes++;
                    coverageTypes.Add(TypeCoverage(info, status, evidence));
                }
                else
                {
                    info.Rejection = finalReason;
                    AddDefinition(domain, info.ModulePath, SourceFileName(info.Record), $"// rejected {Escape(info.Record.Id)}: {Escape(finalReason)}\n{UnwitnessedDeclaration(info, membersByOwner, typeIndex)}");
                    coverageTypes.Add(TypeCoverage(info, "rejected", finalReason));
                }
            }
            diagnostics?.OwnerProgress("type-emission", info.RustPath, emissionIndex, plannedInfos.Count, ownerMembers);
            diagnostics?.OwnerEnd("type-emission", info.RustPath, emissionIndex, plannedInfos.Count, ownerMembers);
        }
        diagnostics?.End("type-emission", new { plannedOwners = plannedInfos.Count, emittedTypes });
        foreach (TypeRecord generated in ir.Types.Where(type => !infos.ContainsKey(type.Id) && (plannedOwnerIds is null || plannedOwnerIds.Contains(type.Id))).OrderBy(static x => x.Id, StringComparer.Ordinal))
        {
            string status = IsDelegateConvenience(generated) ? "delegate-convenience" : generated.Origin == "source" && IsManagedHelper(generated) ? "managed-helper" : "generated-infrastructure";
            coverageTypes.Add(new CoverageRecord { Id = generated.Id, SourcePath = generated.SourcePath, Namespace = generated.Namespace, Classification = CoverageClassification(generated), Status = status, Reason = GeneratedHelperReason(generated) });
        }

        diagnostics?.Start("member-emission");
        int emittedMembers = EmitBindingsAndCoverage(ir, infos, typeIndex, allTypesById, membersByOwner, emittedFields, readiness, domainRoots, coverageMembers, helperMapPath, plannedOwnerIds, selectedCallableIds, bindingModule, diagnostics);
        diagnostics?.End("member-emission", new { emittedMembers, coverageMembers = coverageMembers.Count });
        diagnostics?.Start("writing");
        WriteNativeFiles(root, domainRoots, supportPath);
        WriteLayoutAssertions(root, ir, infos, emittedFields, membersByOwner, allTypesById);
        diagnostics?.End("writing");
        diagnostics?.Start("formatting");
        RustFormatting.FormatAndSplit(root);
        diagnostics?.End("formatting");

        diagnostics?.Start("coverage-partitions");
        CoveragePartition sourceRequired = BuildPartition(ir, coverageTypes, coverageMembers, source: true);
        CoveragePartition generatedScaffolding = BuildPartition(ir, coverageTypes, coverageMembers, source: false);
        diagnostics?.End("coverage-partitions", new { sourceTypes = sourceRequired.Types, generatedTypes = generatedScaffolding.Types });

        diagnostics?.Start("coverage-assembly");
        var coverage = new CoverageDocument
        {
            Types = coverageTypes.OrderBy(static x => x.Id, StringComparer.Ordinal).ToList(),
            Members = coverageMembers.OrderBy(static x => x.Id, StringComparer.Ordinal).ToList(),
            EmittedTypes = emittedTypes,
            RejectedTypes = coverageTypes.Count(x => x.Status == "rejected"),
            EmittedMembers = emittedMembers,
            UnsupportedMembers = coverageMembers.Count(x => x.Status is "rejected" or "generated-infrastructure"),
            ClosedGenericLayouts = ir.ClosedGenericLayouts,
            DelegateMappings = DelegateMappings(ir),
            GeneratedHelperMappings = GeneratedHelperMappings(ir),
            SourceRequired = sourceRequired,
            GeneratedScaffolding = generatedScaffolding
        };
        diagnostics?.End("coverage-assembly", new { types = coverage.Types.Count, members = coverage.Members.Count });

        diagnostics?.Start("coverage-json-writing");
        WriteJson(Path.Combine(output, "coverage.json"), coverage);
        diagnostics?.End("coverage-json-writing");
        WriteHarness(root);
        return new EmissionResult { RustRoot = root, Coverage = coverage, EmittedTypes = emittedTypes, RejectedTypes = coverage.RejectedTypes, EmittedMembers = emittedMembers };
    }

    private static Dictionary<string, RustTypeInfo> CreateTypeInfos(IEnumerable<TypeRecord> types)
    {
        var result = new Dictionary<string, RustTypeInfo>(StringComparer.Ordinal);
        foreach (IGrouping<string, TypeRecord> group in types.GroupBy(Domain, StringComparer.Ordinal))
        {
            var byModuleName = group.GroupBy(type => (NamespacePath(type, group.Key), TypeRustName(type)));
            foreach (IGrouping<(string Module, string Name), TypeRecord> collision in byModuleName)
            {
                foreach (TypeRecord type in collision.OrderBy(static x => x.Id, StringComparer.Ordinal))
                {
                    string name = collision.Count() == 1 ? collision.Key.Item2 : collision.Key.Item2 + "_" + Repository.Sha(type.Id)[..8];
                    string module = collision.Key.Item1;
                    string path = "crate::native::" + group.Key + (module.Length == 0 ? "" : "::" + module) + "::" + name;
                    result[type.Id] = new RustTypeInfo { Record = type, Domain = group.Key, ModulePath = module, Name = name, RustPath = path, Classification = EffectiveClassification(type), AddressCopy = type.Kind == "struct" && type.EffectiveSize is int size && type.Alignment is > 0 && size % type.Alignment.Value != 0 };
                }
            }
        }
        return result;
    }

    private static bool IsNativeDeclaration(TypeRecord type) => IsLegacyGlobalCastBarEnemy(type) || !IsManagedHelper(type) && !IsGeneratedRuntimeHelper(type) && (type.Classification is "native-source" or "native-generated" or "runtime-support" || type.Namespace.StartsWith("FFXIVClientStructs.", StringComparison.Ordinal) || type.Namespace.StartsWith("InteropGenerator.Runtime", StringComparison.Ordinal));
    private static string EffectiveClassification(TypeRecord type) => IsLegacyGlobalCastBarEnemy(type) ? "native-source-legacy" : type.Classification != "compiler-infrastructure" ? type.Classification : type.Namespace.StartsWith("FFXIVClientStructs.", StringComparison.Ordinal) ? (type.Origin == "source" ? "native-source" : "native-generated") : type.Namespace.StartsWith("InteropGenerator.Runtime", StringComparison.Ordinal) ? "runtime-support" : type.Classification;
    private static bool IsLegacyGlobalCastBarEnemy(TypeRecord type) => type.Origin == "source" && type.Classification == "compiler-infrastructure" && type.SourcePath.Replace('\\', '/').EndsWith("FFXIVClientStructs/FFXIV/Client/UI/AddonCastBarEnemy-NoNamespace.cs", StringComparison.Ordinal) && (type.Signature is "global::AddonCastBarEnemy" or "global::AddonCastBarEnemy.CastBarInfoStruct" or "global::AddonCastBarEnemy.CastBarNodeStruct" or "global::AddonCastBarEnemy.CastBarPositionStruct");
    // Only declarations proven to be managed/compiler helpers are excluded from
    // native storage.  Source classes/interfaces remain explicit native-kind
    // rejections instead of being hidden as a broad "managed helper" class.
    private static bool IsManagedHelper(TypeRecord type) => false;
    private static bool IsDelegateConvenience(TypeRecord type) => type.Kind == "delegate";
    private static bool IsGeneratedRuntimeHelper(TypeRecord type) => type.Origin == "generated" && (type.Name is "Delegates" or "Addresses" or "MemberFunctionPointers" || type.ContainingType.EndsWith(".Delegates", StringComparison.Ordinal) || type.ContainingType.EndsWith(".Addresses", StringComparison.Ordinal) || type.ContainingType.EndsWith(".MemberFunctionPointers", StringComparison.Ordinal));
    private static string CoverageClassification(TypeRecord type) => IsDelegateConvenience(type) || IsGeneratedRuntimeHelper(type) ? "generated-runtime-helper" : type.Classification;
    private static string GeneratedHelperReason(TypeRecord type) => IsDelegateConvenience(type) ? "delegate convenience mapped to canonical native function-pointer signature" : IsGeneratedRuntimeHelper(type) ? "generated binding helper mapped to shared native runtime" : IsManagedHelper(type) ? "managed helper has no native object storage" : "compiler/build/CLR-only declaration is accounted for but not a native public declaration";

    private static List<DelegateMappingRecord> DelegateMappings(IrDocument ir)
    {
        var ownerIdsBySignature = new Dictionary<string, string>(StringComparer.Ordinal);
        foreach (TypeRecord owner in ir.Types)
            ownerIdsBySignature.TryAdd(owner.Signature, owner.Id);

        var invokeByOwner = new Dictionary<string, MemberRecord>(StringComparer.Ordinal);
        foreach (MemberRecord member in ir.Members.Where(static member => member.Name == "Invoke"))
            invokeByOwner.TryAdd(member.ContainingTypeId, member);

        return ir.Types.Where(IsDelegateConvenience).Select(type => new DelegateMappingRecord
        {
            Id = type.Id,
            NativeOwnerId = ownerIdsBySignature.TryGetValue(type.ContainingType, out string? ownerId) ? ownerId : type.ContainingType,
            Name = type.Name,
            CanonicalSignature = CanonicalDelegateSignature(type, invokeByOwner)
        }).OrderBy(static mapping => mapping.Id, StringComparer.Ordinal).ToList();
    }

    internal static List<DelegateMappingRecord> DelegateMappingsForRegression(IrDocument ir) => DelegateMappings(ir);

    private static List<GeneratedHelperMappingRecord> GeneratedHelperMappings(IrDocument ir) => ir.Types.Where(IsGeneratedRuntimeHelper).Select(type => new GeneratedHelperMappingRecord
    {
        Id = type.Id,
        OwnerId = type.ContainingType,
        Name = type.Name,
        Kind = type.Kind
    }).OrderBy(static mapping => mapping.Id, StringComparer.Ordinal).ToList();

    private static string CanonicalDelegateSignature(TypeRecord type, IReadOnlyDictionary<string, MemberRecord> invokeByOwner)
    {
        if (!invokeByOwner.TryGetValue(type.Id, out MemberRecord? invoke)) return "unavailable";
        return $"({string.Join(", ", invoke.Parameters.Select(parameter => parameter.Type))}) -> {invoke.ReturnType}";
    }

    private static CoveragePartition BuildPartition(IrDocument ir, IEnumerable<CoverageRecord> typeCoverage, IEnumerable<CoverageRecord> memberCoverage, bool source)
    {
        HashSet<string> typeIds = ir.Types.Where(type => (type.Origin == "source") == source).Select(static type => type.Id).ToHashSet(StringComparer.Ordinal);
        HashSet<string> memberIds = ir.Members.Where(member => (member.Origin == "source") == source).Select(static member => member.Id).ToHashSet(StringComparer.Ordinal);
        List<CoverageRecord> types = typeCoverage.Where(type => typeIds.Contains(type.Id)).ToList();
        List<CoverageRecord> members = memberCoverage.Where(member => memberIds.Contains(member.Id)).ToList();
        return new CoveragePartition
        {
            Types = typeIds.Count,
            EmittedTypes = types.Count(record => record.Status == "emitted"),
            RejectedTypes = types.Count(record => record.Status == "rejected"),
            Members = memberIds.Count,
            EmittedMembers = members.Count(record => record.Status is "emitted" or "callable-emitted" or "emitted-constant"),
            RejectedMembers = members.Count(record => record.Status == "rejected"),
            Constants = members.Count(record => record.Status is "native-constant" or "emitted-constant"),
            Statics = members.Count(record => record.Status == "native-static")
        };
    }

    private static Dictionary<string, string?> ComputeReadiness(IReadOnlyDictionary<string, RustTypeInfo> infos, IReadOnlyDictionary<string, RustTypeInfo> bySignature, IReadOnlyDictionary<string, List<MemberRecord>> membersByOwner, IReadOnlyDictionary<string, TypeRecord> allTypesById, bool narrowSourceViews, IReadOnlySet<string>? plannedOwnerIds, GeneratorDiagnostics? diagnostics)
    {
        var result = new Dictionary<string, string?>(StringComparer.Ordinal);
        var active = new HashSet<string>(StringComparer.Ordinal);
        string? Visit(RustTypeInfo info)
        {
            if (result.TryGetValue(info.Record.Id, out string? cached)) return cached;
            if (!active.Add(info.Record.Id)) return "by-value-dependency-cycle";
            string? reason = null;
            if (info.Record.IsGenericInstance && info.Record.GenericArguments.Count == 0) reason = "generic-arguments-missing";
            else if (info.Record.GenericArity > 0 && info.Record.EffectiveSize is null) reason = "generic-layout-not-observed";
            else if (info.Record.Kind is "struct" && info.Record.EffectiveSize is null && !info.SourceLayoutView) reason = "missing-layout-oracle";
            if (info.Record.Kind is "struct" && info.Record.Alignment is not > 0 && !info.SourceLayoutView) reason ??= "alignment-not-observed";
            if (info.Record.Kind == "enum" && RustLowering.Primitive(info.Record.EnumUnderlyingType) is not ("u8" or "i8" or "u16" or "i16" or "u32" or "i32" or "u64" or "i64")) reason ??= "unsupported-enum-underlying";
            IEnumerable<DependencyEdgeRecord> storageEdges = info.Record.DependencyEdges.Where(static edge => edge.Kind == "by-value").Concat(info.Record.Inheritance.Select(edge => new DependencyEdgeRecord { Kind = "by-value", TargetId = edge.BaseTypeId, TypeDisplay = edge.BaseTypeId, Shape = "base" }));
            SourceLayoutViews.Plan? viewPlan = null;
            if (info.SourceLayoutView && SourceLayoutViews.TryCreate(info.Record, bySignature, membersByOwner, allTypesById, narrowSourceViews, out SourceLayoutViews.Plan plan, out _))
                viewPlan = plan;
            foreach (DependencyEdgeRecord edge in storageEdges)
            {
                // A direct by-value self edge cannot be a valid CLR/native field
                // (recursive storage is rejected by the source compiler). It is
                // emitted by static enum/constant helper members and is not
                // object storage evidence.
                if (edge.TargetId == info.Record.Id) continue;
                if (!infos.TryGetValue(edge.TargetId, out RustTypeInfo? target)) continue;
                // A bounded source view has no by-value Rust storage. A raw
                // slice accessor does not require the unknown nested type to
                // compile. Retain dependencies for every typed projection that
                // actually names the nested Rust type or its byte transport.
                if (viewPlan is not null && !viewPlan.Fields.Any(field => field.Typed && field.RustType is string rust && rust.Contains(target.RustPath, StringComparison.Ordinal))) continue;
                if (target.Record.Kind is not ("struct" or "enum")) { reason ??= "by-value-target-not-native-storage"; continue; }
                if (target.Record.Kind == "struct" && !target.SourceLayoutView && (target.Record.EffectiveSize is null || target.Record.Alignment is not > 0)) { reason ??= "by-value-target-layout-evidence-missing"; continue; }
                string? targetReason = Visit(target);
                if (targetReason is not null) reason ??= "by-value-dependency:" + targetReason;
            }
            if (reason is null && info.Record.Kind == "struct" && !info.SourceLayoutView && membersByOwner.TryGetValue(info.Record.Id, out List<MemberRecord>? fields))
            {
                foreach (MemberRecord field in fields.Where(field => field.Kind == "Field" && !field.IsStatic && field.ConstantValue is null))
                {
                    if (!TryStorageField(field, bySignature, info.Record, out string rustType, out int fieldSize, out string fieldReason)) { reason ??= fieldReason + ":" + field.Id; continue; }
                    if (fieldSize <= 0) { reason ??= "field-size-unresolved:" + field.Id; continue; }
                    if (RustLowering.IsPointerLike(field.TypeShape) || RustLowering.IsPointerLike(field.Type)) continue;
                    if (bySignature.Values.FirstOrDefault(target => target.RustPath == rustType) is RustTypeInfo targetInfo)
                    {
                        string? targetReason = Visit(targetInfo);
                        if (targetReason is not null) reason ??= "by-value-dependency:" + targetReason;
                    }
                }
            }
            active.Remove(info.Record.Id);
            result[info.Record.Id] = reason;
            return reason;
        }
        IEnumerable<RustTypeInfo> readinessInfos = infos.Values.Where(info => plannedOwnerIds is null || plannedOwnerIds.Contains(info.Record.Id));
        int readinessTotal = diagnostics is null ? 0 : readinessInfos.Count();
        int readinessIndex = 0;
        foreach (RustTypeInfo info in readinessInfos)
        {
            readinessIndex++;
            if (diagnostics is not null)
            {
                int members = membersByOwner.TryGetValue(info.Record.Id, out List<MemberRecord>? ownerMembers) ? ownerMembers.Count : 0;
                diagnostics.OwnerBegin("readiness", info.RustPath, readinessIndex, readinessTotal, members);
                Visit(info);
                diagnostics.OwnerEnd("readiness", info.RustPath, readinessIndex, readinessTotal, members);
            }
            else
                Visit(info);
        }
        return result;
    }

    private static string EmitType(IrDocument ir, RustTypeInfo info, IReadOnlyDictionary<string, RustTypeInfo> types, Dictionary<string, HashSet<string>> emittedFields, IReadOnlyDictionary<string, List<MemberRecord>> membersByOwner, IReadOnlyDictionary<string, TypeRecord> allTypesById, bool narrowSourceViews, out string? rejection)
    {
        TypeRecord type = info.Record;
        if (type.IsGenericInstance && type.GenericArguments.Count == 0) return Reject("generic-arguments-missing", out rejection);
        if (type.GenericArity > 0 && type.EffectiveSize is null) return Reject("generic-layout-not-observed", out rejection);
        if (type.Kind == "enum") return EmitEnum(ir, info, out rejection);
        if (type.Kind != "struct") return Reject("unsupported-native-kind-" + type.Kind, out rejection);
        if (info.SourceLayoutView)
        {
            if (!SourceLayoutViews.TryCreate(type, types, membersByOwner, allTypesById, narrowSourceViews, out SourceLayoutViews.Plan sourcePlan, out string sourceReason))
                return Reject(sourceReason, out rejection);
            emittedFields[type.Id] = sourcePlan.Fields.Where(field => field.Typed).Select(field => field.Field.Name).ToHashSet(StringComparer.Ordinal);
            rejection = null;
            return SourceLayoutViews.Emit(sourcePlan, info, types, membersByOwner, allTypesById);
        }
        if (type.LayoutKind == "auto") return Reject("auto-layout-not-native-closed", out rejection);
        if (type.EffectiveSize is null) return Reject("missing-layout-oracle", out rejection);
        if (type.Alignment is not > 0) return Reject("alignment-not-observed", out rejection);
        if (type.EffectiveSize.Value % type.Alignment.Value != 0)
        {
            List<MemberRecord> byteFields = FieldsFor(type, membersByOwner, allTypesById);
            string byteText = EmitByteView(type, info, byteFields, types, membersByOwner, allTypesById, out rejection);
            if (rejection is null) { info.Carrier = true; emittedFields[type.Id] = byteFields.Select(field => field.Name).ToHashSet(StringComparer.Ordinal); return byteText; }
            return "";
        }
        List<MemberRecord> fields = FieldsFor(type, membersByOwner, allTypesById);
        var lowered = new List<(MemberRecord Field, string Type)>();
        foreach (MemberRecord field in fields)
        {
            if (!field.FieldOffsetVerified || field.FieldOffset is null) return Reject("field-offset-not-oracle-verified:" + field.Id, out rejection);
            if (!TryStorageField(field, types, type, out string rustType, out _, out string reason)) return Reject(reason + ":" + field.Id, out rejection);
            if (!RustLowering.TrySizeOf(rustType, field, types, out _)) return Reject("field-size-unresolved:" + field.Id, out rejection);
            lowered.Add((field, rustType));
        }
        if (type.Packing is > 0 && type.Packing is not (1 or 2 or 4 or 8 or 16)) return Reject("unsupported-pack-value", out rejection);
        var known = lowered.Select(static x => x.Field.Name).ToHashSet(StringComparer.Ordinal);
        emittedFields[type.Id] = known;
        bool overlap = false;
        foreach ((MemberRecord field, string fieldType) in lowered)
        {
            if (!RustLowering.TrySizeOf(fieldType, field, types, out int fieldSize)) return Reject("field-size-unresolved:" + field.Id, out rejection);
            int end = field.FieldOffset!.Value + fieldSize;
            if (lowered.Any(other => other.Field != field && other.Field.FieldOffset!.Value >= field.FieldOffset.Value && other.Field.FieldOffset.Value < end)) overlap = true;
        }
        info.Carrier = overlap || RequiresUnalignedCarrier(type, lowered, types);
        rejection = null;
        return info.Carrier ? EmitCarrier(type, info, lowered, membersByOwner, allTypesById, types) : EmitStruct(type, info, lowered, types, membersByOwner, allTypesById);
    }

    private static string EmitStruct(TypeRecord type, RustTypeInfo info, List<(MemberRecord Field, string Type)> fields, IReadOnlyDictionary<string, RustTypeInfo> types, IReadOnlyDictionary<string, List<MemberRecord>> membersByOwner, IReadOnlyDictionary<string, TypeRecord> allTypesById)
    {
        string repr = Representation(type, fields, types); var b = new StringBuilder(); b.AppendLine($"#[repr({repr})]"); b.AppendLine($"pub struct {info.Name} {{");
        int cursor = 0; int pad = 0;
        foreach ((MemberRecord field, string rustType) in fields.OrderBy(static x => x.Field.FieldOffset))
        {
            int offset = field.FieldOffset!.Value; if (offset > cursor) { b.AppendLine($"    pub __pad_{pad++}: [u8; {offset - cursor}],"); cursor = offset; }
            b.AppendLine($"    {RustFormatting.SourceNameAttribute(field.Name)}");
            b.AppendLine($"    pub {RustFormatting.SnakeCase(field.Name)}: {rustType},");
            if (!RustLowering.TrySizeOf(rustType, field, types, out int fieldSize)) throw new InvalidOperationException("unresolved emitted field size: " + field.Id);
            cursor = offset + fieldSize;
        }
        if (type.EffectiveSize!.Value > cursor) b.AppendLine($"    pub __tail: [u8; {type.EffectiveSize.Value - cursor}],"); b.AppendLine("}");
        AppendInheritedAliases(b, type, info, types, membersByOwner, allTypesById);
        AppendFunctionPointerMetadata(b, info, fields);
        AppendFrameworkMethods(b, type, info);
        return b.ToString();
    }

    private static string Representation(TypeRecord type, List<(MemberRecord Field, string Type)> fields, IReadOnlyDictionary<string, RustTypeInfo> types)
    {
        int alignment = type.Alignment ?? 1;
        bool needsPacking = fields.Any(field => NaturalAlignment(field.Type, types) > alignment);
        if (alignment == 1) return needsPacking ? "C, packed(1)" : "C";
        return needsPacking ? $"C, packed({alignment})" : $"C, align({alignment})";
    }

    private static bool RequiresUnalignedCarrier(TypeRecord type, List<(MemberRecord Field, string Type)> fields, IReadOnlyDictionary<string, RustTypeInfo> types)
    {
        int alignment = type.Alignment ?? 1;
        bool needsPacking = fields.Any(field => NaturalAlignment(field.Type, types) > alignment);
        return fields.Any(field =>
        {
            int natural = NaturalAlignment(field.Type, types);
            return (field.Field.FieldOffset is int offset && natural > 1 && offset % natural != 0)
                || (needsPacking && NestedAlignedType(field.Type, types, alignment));
        });
    }

    private static bool NestedAlignedType(string rustType, IReadOnlyDictionary<string, RustTypeInfo> types, int containingAlignment)
    {
        rustType = rustType.Trim();
        if (rustType.StartsWith("*", StringComparison.Ordinal)) return false;
        if (rustType.StartsWith("[", StringComparison.Ordinal) && rustType.LastIndexOf(';') is int separator)
            return NestedAlignedType(rustType[1..separator].Trim(), types, containingAlignment);
        RustTypeInfo? info = types.Values.FirstOrDefault(candidate => candidate.RustPath == rustType);
        int? nestedAlignment = info is null ? null : NaturalAlignment(info.RustPath, types);
        return (info?.Record.Kind == "struct" && info.Record.Alignment is > 1) || nestedAlignment is > 0 && nestedAlignment.Value > containingAlignment;
    }

    private static int NaturalAlignment(string rustType, IReadOnlyDictionary<string, RustTypeInfo> types)
    {
        rustType = rustType.Trim();
        if (rustType.StartsWith("*", StringComparison.Ordinal)) return 8;
        if (rustType.StartsWith("[", StringComparison.Ordinal) && rustType.LastIndexOf(';') is int separator)
            return NaturalAlignment(rustType[1..separator].Trim(), types);
        int primitive = RustLowering.PrimitiveSizeOf(rustType);
        if (primitive != 0) return Math.Min(primitive, 8);
        if (types.Values.FirstOrDefault(candidate => candidate.RustPath == rustType) is RustTypeInfo info)
            return info.Record.Kind == "enum" ? Math.Min(RustLowering.PrimitiveSizeOf(RustLowering.Primitive(info.Record.EnumUnderlyingType) ?? ""), 8) : info.Record.Alignment ?? 1;
        return 1;
    }

    private static string EmitCarrier(TypeRecord type, RustTypeInfo info, List<(MemberRecord Field, string Type)> fields, IReadOnlyDictionary<string, List<MemberRecord>> membersByOwner, IReadOnlyDictionary<string, TypeRecord> allTypesById, IReadOnlyDictionary<string, RustTypeInfo> types)
    {
        string repr = type.Alignment == 1 ? "C" : $"C, align({type.Alignment})";
        var b = new StringBuilder(); b.AppendLine($"#[repr({repr})]"); b.AppendLine($"pub struct {info.Name} {{ pub __storage: [u8; {type.EffectiveSize!.Value}] }}");
        foreach ((MemberRecord field, string rustType) in fields.OrderBy(static x => x.Field.Id, StringComparer.Ordinal))
        {
            string name = RustFormatting.SnakeCase(field.Name); int offset = field.FieldOffset!.Value;
            b.AppendLine(RustFormatting.BoundaryMarker);
            b.AppendLine($"impl {info.Name} {{");
            b.AppendLine($"    {RustFormatting.SourceNameAttribute(field.Name)}");
            b.AppendLine($"    pub const {RustFormatting.UpperSnakeCase(field.Name)}_OFFSET: usize = {offset};");
            b.AppendLine($"    {RustFormatting.SourceNameAttribute(field.Name)}");
            b.AppendLine($"    pub unsafe fn {name}(&self) -> {rustType} {{ core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::{RustFormatting.UpperSnakeCase(field.Name)}_OFFSET).cast()) }}");
            b.AppendLine($"    {RustFormatting.SourceNameAttribute(field.Name)}");
            b.AppendLine($"    pub unsafe fn set_{name}(&mut self, value: {rustType}) {{ core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::{RustFormatting.UpperSnakeCase(field.Name)}_OFFSET).cast(), value); }}");
            b.AppendLine("}");
        }
        AppendInheritedAliases(b, type, info, types, membersByOwner, allTypesById);
        AppendFunctionPointerMetadata(b, info, fields);
        return b.ToString();
    }

    private static bool TryStorageField(MemberRecord field, IReadOnlyDictionary<string, RustTypeInfo> types, TypeRecord owner, out string rustType, out int size, out string reason)
    {
        rustType = "";
        size = 0;
        if (!RustLowering.TryField(field, types, owner, out string lowered, out reason)) return false;
        try
        {
            if (!RustLowering.IsPointerLike(field.TypeShape) && TrySourceValueStorage(lowered, types, out rustType, out size))
            {
                reason = "";
                return true;
            }
            if (DescriptorTransport.TryMapField(field, lowered, types, out rustType, out size))
            {
                reason = "";
                return true;
            }
            rustType = lowered;
            if (!RustLowering.TrySizeOf(rustType, field, types, out size))
            {
                reason = "field-size-unresolved";
                return false;
            }
            reason = "";
            return true;
        }
        catch (OverflowException)
        {
            rustType = "";
            size = 0;
            reason = "field-size-overflow";
            return false;
        }
    }

    private static bool TrySourceValueStorage(string lowered, IReadOnlyDictionary<string, RustTypeInfo> types, out string rustType, out int size)
    {
        rustType = "";
        size = 0;
        RustTypeInfo? target = types.Values.FirstOrDefault(info => info.RustPath == lowered && info.SourceLayoutView);
        if (target is null || target.SourceExtent is not int extent || extent <= 0 || !SourceLayoutViews.HasOwnedTransport(target)) return false;
        rustType = SourceLayoutViews.TransportRustPath(target, types);
        size = extent;
        return true;
    }

    private static string MapByteTransportType(string rustType, IReadOnlyDictionary<string, RustTypeInfo> types)
    {
        rustType = rustType.Trim();
        if (rustType.StartsWith("[", StringComparison.Ordinal) && rustType.LastIndexOf(';') is int separator)
            return "[" + MapByteTransportType(rustType[1..separator].Trim(), types) + rustType[separator..];
        RustTypeInfo? target = types.Values.FirstOrDefault(info => info.RustPath == rustType && info.AddressCopy && info.Emitted);
        return target is null ? rustType : target.RustPath + "Bytes";
    }

    private static bool TryByteField(MemberRecord field, IReadOnlyDictionary<string, RustTypeInfo> types, TypeRecord owner, out string rustType, out int size, out string reason)
    {
        if (!RustLowering.TryField(field, types, owner, out string lowered, out reason)) { rustType = ""; size = 0; return false; }
        rustType = MapByteTransportType(lowered, types);
        if (!TryByteSizeOf(rustType, field, types, out size)) { reason = "field-size-unresolved"; return false; }
        reason = "";
        return true;
    }

    private static bool TryByteSizeOf(string rustType, MemberRecord field, IReadOnlyDictionary<string, RustTypeInfo> types, out int size)
    {
        if (rustType.StartsWith("[", StringComparison.Ordinal) && rustType.LastIndexOf(';') is int separator && int.TryParse(rustType[(separator + 1)..^1].Trim(), out int count))
        {
            if (!TryByteSizeOf(rustType[1..separator].Trim(), field, types, out int elementSize)) { size = 0; return false; }
            size = checked(elementSize * count); return true;
        }
        RustTypeInfo? target = types.Values.FirstOrDefault(info => info.RustPath + "Bytes" == rustType);
        if (target?.Record.EffectiveSize is int byteSize) { size = byteSize; return true; }
        return RustLowering.TrySizeOf(rustType, field, types, out size);
    }

    private static string EmitByteView(TypeRecord type, RustTypeInfo info, List<MemberRecord> fields, IReadOnlyDictionary<string, RustTypeInfo> types, IReadOnlyDictionary<string, List<MemberRecord>> membersByOwner, IReadOnlyDictionary<string, TypeRecord> allTypesById, out string? rejection)
    {
        var lowered = new List<(MemberRecord Field, string Type, int Size, int Offset)>();
        foreach (MemberRecord field in fields)
        {
            if (!field.FieldOffsetVerified || field.FieldOffset is null) return Reject("field-offset-not-oracle-verified:" + field.Id, out rejection);
            if (!TryByteField(field, types, type, out string rustType, out int size, out string reason)) return Reject(reason + ":" + field.Id, out rejection);
            lowered.Add((field, rustType, size, field.FieldOffset.Value));
        }
        var b = new StringBuilder();
        b.AppendLine("#[repr(C)]");
        b.AppendLine($"pub struct {info.Name} {{ _descriptor: [u8; 0] }}");
        b.AppendLine(RustFormatting.BoundaryMarker);
        b.AppendLine($"impl {info.Name} {{ pub unsafe fn from_address(address: *mut u8) -> *mut Self {{ address.cast() }} }}");
        b.AppendLine("#[repr(C)]");
        b.AppendLine("#[derive(Copy, Clone)]");
        b.AppendLine($"pub struct {info.Name}Bytes {{ pub __storage: [u8; {type.EffectiveSize!.Value}] }}");
        b.AppendLine(RustFormatting.BoundaryMarker);
        b.AppendLine($"impl {info.Name}Bytes {{");
        b.AppendLine($"    pub const SOURCE_EXTENT: usize = {type.EffectiveSize.Value};");
        b.AppendLine($"    pub const SOURCE_STRIDE: usize = {type.EffectiveStride ?? type.EffectiveSize.Value};");
        b.AppendLine("    pub fn from_slice(bytes: &[u8]) -> core::option::Option<Self> { let source = bytes.get(..Self::SOURCE_EXTENT)?; let mut value = Self { __storage: [0; Self::SOURCE_EXTENT] }; value.__storage.copy_from_slice(source); Some(value) }");
        b.AppendLine("    pub fn as_bytes(&self) -> &[u8] { &self.__storage }");
        b.AppendLine("    pub fn as_bytes_mut(&mut self) -> &mut [u8] { &mut self.__storage }");
        b.AppendLine("    pub fn element_at(bytes: &[u8], index: usize) -> Option<Self> { let start = index.checked_mul(Self::SOURCE_STRIDE)?; Self::from_slice(bytes.get(start..)?) }");
        b.AppendLine("}");
        foreach ((MemberRecord field, string rustType, int size, int offset) in lowered.OrderBy(value => value.Field.Id, StringComparer.Ordinal))
            AppendCheckedAccessor(b, info.Name + "Bytes", field.Name, rustType, size, offset);
        AppendByteBaseAccessors(b, type, info, types, membersByOwner, allTypesById);
        AppendFunctionPointerMetadata(b, info, lowered.Select(value => (value.Field, value.Type)));
        rejection = null;
        return b.ToString();
    }

    private static void AppendCheckedAccessor(StringBuilder b, string ownerName, string fieldName, string rustType, int size, int offset)
    {
        string name = RustFormatting.SnakeCase(fieldName);
        b.AppendLine(RustFormatting.BoundaryMarker);
        b.AppendLine($"impl {ownerName} {{");
        b.AppendLine($"    {RustFormatting.SourceNameAttribute(fieldName)}");
        b.AppendLine($"    pub const {RustFormatting.UpperSnakeCase(fieldName)}_OFFSET: usize = {offset};");
        b.AppendLine($"    {RustFormatting.SourceNameAttribute(fieldName)}");
        b.AppendLine($"    pub fn {name}(&self) -> core::option::Option<{rustType}> {{ let bytes = self.__storage.get(Self::{RustFormatting.UpperSnakeCase(fieldName)}_OFFSET..Self::{RustFormatting.UpperSnakeCase(fieldName)}_OFFSET + {size})?; Some(unsafe {{ core::ptr::read_unaligned(bytes.as_ptr().cast()) }}) }}");
        b.AppendLine($"    {RustFormatting.SourceNameAttribute(fieldName)}");
        b.AppendLine($"    pub fn set_{name}(&mut self, value: {rustType}) -> bool {{ let Some(bytes) = self.__storage.get_mut(Self::{RustFormatting.UpperSnakeCase(fieldName)}_OFFSET..Self::{RustFormatting.UpperSnakeCase(fieldName)}_OFFSET + {size}) else {{ return false; }}; unsafe {{ core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value); }} true }}");
        b.AppendLine("}");
    }

    private static void AppendByteBaseAccessors(StringBuilder b, TypeRecord type, RustTypeInfo info, IReadOnlyDictionary<string, RustTypeInfo> types, IReadOnlyDictionary<string, List<MemberRecord>> membersByOwner, IReadOnlyDictionary<string, TypeRecord> allTypesById)
    {
        foreach (InheritanceRecord edge in type.Inheritance.Where(value => value.Declared && value.EffectiveOffset is not null))
        {
            if (!allTypesById.TryGetValue(edge.BaseTypeId, out TypeRecord? parent) || !membersByOwner.TryGetValue(parent.Id, out List<MemberRecord>? parentMembers)) continue;
            foreach (MemberRecord field in parentMembers.Where(value => value.Kind == "Field" && !value.IsStatic && value.ConstantValue is null && value.FieldOffset is not null))
            {
                if (!RustLowering.TryField(field, types, type, out string lowered, out _)) continue;
                string rustType = MapByteTransportType(lowered, types);
                if (!TryByteSizeOf(rustType, field, types, out int size)) continue;
                string name = "base_" + SnakeName(parent.Name) + "_" + RustFormatting.SnakeCase(field.Name);
                AppendCheckedAccessor(b, info.Name, name, rustType, size, edge.EffectiveOffset!.Value + field.FieldOffset!.Value);
            }
        }
    }

    private static void AppendFunctionPointerMetadata(StringBuilder b, RustTypeInfo info, IEnumerable<(MemberRecord Field, string Type)> fields)
    {
        var functionFields = fields.Where(field => field.Field.TypeShape.StartsWith("function-pointer(", StringComparison.Ordinal)).ToList();
        if (functionFields.Count == 0) return;
        b.AppendLine(RustFormatting.BoundaryMarker);
        b.AppendLine($"impl {info.Name} {{");
        foreach ((MemberRecord field, _) in functionFields.OrderBy(field => field.Field.Id, StringComparer.Ordinal))
        {
            string name = RustFormatting.UpperSnakeCase(field.Name);
            b.AppendLine($"    pub const {name}_FUNCTION_POINTER_SIGNATURE: &'static str = \"{Escape(field.TypeShape)}\";");
            b.AppendLine($"    pub const {name}_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = \"{Escape(field.FunctionPointerCallingConvention)}\";");
        }
        b.AppendLine("}");
    }

    private static void AppendFrameworkMethods(StringBuilder b, TypeRecord type, RustTypeInfo info)
    {
        if (FrameworkLayouts.IsHalf(type))
        {
            b.AppendLine(RustFormatting.BoundaryMarker);
            b.AppendLine($"impl {info.Name} {{ pub const fn from_bits(bits: u16) -> Self {{ Self {{ bits: bits }} }} pub const fn to_bits(self) -> u16 {{ self.bits }} pub const fn from_le_bytes(bytes: [u8; 2]) -> Self {{ Self::from_bits(u16::from_le_bytes(bytes)) }} pub const fn to_le_bytes(self) -> [u8; 2] {{ self.bits.to_le_bytes() }} }}");
        }
        else if (type.Signature == "global::System.Guid")
        {
            b.AppendLine(RustFormatting.BoundaryMarker);
            b.AppendLine($"impl {info.Name} {{ pub const fn from_le_components(data1: u32, data2: u16, data3: u16, data4: [u8; 8]) -> Self {{ Self {{ data1: u32::from_le(data1), data2: u16::from_le(data2), data3: u16::from_le(data3), data4: data4 }} }} pub const fn to_le_components(self) -> (u32, u16, u16, [u8; 8]) {{ (self.data1.to_le(), self.data2.to_le(), self.data3.to_le(), self.data4) }} }}");
        }
    }

    private static void AppendInheritedAliases(StringBuilder b, TypeRecord type, RustTypeInfo info, IReadOnlyDictionary<string, RustTypeInfo> types, IReadOnlyDictionary<string, List<MemberRecord>> membersByOwner, IReadOnlyDictionary<string, TypeRecord> allTypesById)
    {
        var aliases = new HashSet<string>(StringComparer.Ordinal);
        foreach (InheritanceRecord edge in type.Inheritance.Where(static edge => edge.Declared && edge.EffectiveOffset is not null))
        {
            if (!allTypesById.TryGetValue(edge.BaseTypeId, out TypeRecord? parent) || !membersByOwner.TryGetValue(parent.Id, out List<MemberRecord>? parentMembers)) continue;
            foreach (MemberRecord field in parentMembers.Where(field => field.Kind == "Field" && !field.IsStatic && field.ConstantValue is null && field.FieldOffset is not null))
            {
                if (!RustLowering.TryField(field, types, type, out string rustType, out _) || !RustLowering.TrySizeOf(rustType, field, types, out _)) continue;
                string alias = $"base_{SnakeName(parent.Name)}_{RustFormatting.SnakeCase(field.Name)}";
                if (!aliases.Add(alias)) continue;
                int offset = edge.EffectiveOffset!.Value + field.FieldOffset!.Value;
                string sourceName = parent.Name + "." + field.Name;
                b.AppendLine(RustFormatting.BoundaryMarker);
                b.AppendLine($"impl {info.Name} {{ {RustFormatting.SourceNameAttribute(sourceName)} pub const {alias.ToUpperInvariant()}_OFFSET: usize = {offset}; {RustFormatting.SourceNameAttribute(sourceName)} pub unsafe fn {alias}_ptr(&self) -> *const {rustType} {{ (self as *const Self as *const u8).add(Self::{alias.ToUpperInvariant()}_OFFSET).cast() }} }}");
            }
        }
    }

    private static string EmitEnum(IrDocument ir, RustTypeInfo info, out string? rejection)
    {
        string underlying = RustLowering.Primitive(info.Record.EnumUnderlyingType) ?? "";
        if (underlying is not ("u8" or "i8" or "u16" or "i16" or "u32" or "i32" or "u64" or "i64")) return Reject("unsupported-enum-underlying", out rejection);
        var b = new StringBuilder(); b.AppendLine("#[repr(transparent)]"); b.AppendLine($"#[derive(Copy, Clone, Debug, PartialEq, Eq)] pub struct {info.Name}(pub {underlying});");
        var constantNames = new HashSet<string>(StringComparer.Ordinal);
        foreach (MemberRecord member in ir.Members.Where(x => x.ContainingTypeId == info.Record.Id && x.ConstantValue is not null).OrderBy(static x => x.Id, StringComparer.Ordinal))
        {
            string constantName = RustFormatting.UpperSnakeCase(member.Name);
            if (!constantNames.Add(constantName)) constantName += "_" + Repository.Sha(member.Id)[..8].ToUpperInvariant();
            constantNames.Add(constantName);
            b.AppendLine(RustFormatting.BoundaryMarker);
            b.AppendLine($"impl {info.Name} {{");
            b.AppendLine($"    {RustFormatting.SourceNameAttribute(member.Name)}");
            b.AppendLine($"    pub const {constantName}: Self = Self({member.ConstantValue});");
            b.AppendLine("}");
        }
        b.AppendLine(RustFormatting.BoundaryMarker);
        b.AppendLine($"impl {info.Name} {{");
        b.AppendLine($"    pub const fn from_raw(value: {underlying}) -> Self {{ Self(value) }}"); b.AppendLine($"    pub const fn raw(self) -> {underlying} {{ self.0 }}"); b.AppendLine("}"); rejection = null; return b.ToString();
    }

    private static int EmitBindingsAndCoverage(IrDocument ir, IReadOnlyDictionary<string, RustTypeInfo> infos, IReadOnlyDictionary<string, RustTypeInfo> types, IReadOnlyDictionary<string, TypeRecord> typeRecords, IReadOnlyDictionary<string, List<MemberRecord>> membersByOwner, IReadOnlyDictionary<string, HashSet<string>> emittedFields, IReadOnlyDictionary<string, string?> readiness, IReadOnlyDictionary<string, NamespaceNode> roots, List<CoverageRecord> coverage, string? helperMapPath, IReadOnlySet<string>? plannedOwnerIds, IReadOnlySet<string>? selectedCallableIds, string? bindingModule, GeneratorDiagnostics? diagnostics)
    {
        var helperMap = LoadHelperMap(helperMapPath);
        var semanticBodies = ir.NativeHelperBodies.ToDictionary(static body => body.MemberId, StringComparer.Ordinal);
        var memberIndex = ir.Members.ToDictionary(static item => item.Id, StringComparer.Ordinal);
        IReadOnlyDictionary<string, string> rustPaths = infos.ToDictionary(pair => pair.Key, pair => pair.Value.RustPath, StringComparer.Ordinal);
        AbiProjectionContext abiProjection = AbiProjection.For(typeRecords, rustPaths, membersByOwner);
        int emitted = 0;
        foreach (MemberRecord member in ir.Members.OrderBy(static x => x.Id, StringComparer.Ordinal))
        {
            if (plannedOwnerIds is not null && !plannedOwnerIds.Contains(member.ContainingTypeId)) continue;
            diagnostics?.AddCounter("membersVisited");
            infos.TryGetValue(member.ContainingTypeId, out RustTypeInfo? owner);
            if (owner is null)
            {
                TypeRecord? helperOwner = ir.Types.FirstOrDefault(type => type.Id == member.ContainingTypeId);
                string helperStatus = helperOwner is not null && IsDelegateConvenience(helperOwner) ? "delegate-convenience" : helperOwner is not null && helperOwner.Origin == "source" && IsManagedHelper(helperOwner) ? "managed-helper" : "generated-infrastructure";
                coverage.Add(MemberCoverage(member, helperStatus, helperOwner is not null ? GeneratedHelperReason(helperOwner) : "compiler/build/CLR-only declaration", null));
                continue;
            }
            string? reason = null; string status = "rejected";
            if (member.Kind == "Field")
            {
                if (member.ConstantValue is not null && owner.Record.Kind == "enum") { status = "emitted-constant"; reason = "emitted-in-enum-impl"; emitted++; }
                else if (member.ConstantValue is not null && owner.Emitted && SourceConstantEmitter.TryEmit(member, owner.Record, owner, memberIndex, out string constantCode, out _))
                {
                    if (roots.TryGetValue(owner.Domain, out NamespaceNode? root)) AddDefinition(root, owner.ModulePath, SourceFileName(owner.Record), constantCode);
                    status = "emitted-constant";
                    reason = "source-associated-constant";
                    emitted++;
                }
                else if (member.IsStatic || member.ConstantValue is not null) { status = member.ConstantValue is not null ? "native-constant" : "native-static"; reason = "excluded-from-object-storage"; }
                else if (owner.Emitted && owner.SourceLayoutView && emittedFields.TryGetValue(owner.Record.Id, out HashSet<string>? knownFields) && !knownFields.Contains(member.Name)) { status = "rejected"; reason = "source-field-raw-byte-pending"; }
                else if (owner.Emitted) { status = "emitted"; emitted++; }
                else { status = "rejected"; reason = owner.Rejection ?? "containing-type-rejected"; }
            }
            else if (member.BindingKind != "none")
            {
                if (selectedCallableIds is not null && !selectedCallableIds.Contains(member.Id))
                {
                    status = "candidate-excluded";
                    reason = "not-selected-candidate-callable";
                }
                else if (!owner.Emitted) { status = "rejected"; reason = owner.Rejection ?? "containing-type-rejected"; }
                else if (CallableIntegration.TryEmit(member, owner.RustPath, (display, shape) => LowerCallableType(display, shape, types, readiness, owner.Record), abiProjection, bindingModule ?? (selectedCallableIds is null ? "crate::native::binding_metadata" : "crate::native::candidate_metadata"), out string code, out reason))
                {
                    code = AddCallableSourceName(code, member.Name);
                    if (roots.TryGetValue(owner.Domain, out NamespaceNode? root)) AddDefinition(root, owner.ModulePath, SourceFileName(owner.Record), code);
                    status = "callable-emitted"; emitted++;
                }
            }
            else if (SourceBitfieldAccessorEmitter.TryEmit(member, owner, memberIndex, out string bitfieldCode))
            {
                if (roots.TryGetValue(owner.Domain, out NamespaceNode? root)) AddDefinition(root, owner.ModulePath, SourceFileName(owner.Record), bitfieldCode);
                status = "emitted"; reason = "source-bitfield-accessor"; emitted++;
            }
            else if (SourcePropertyEmitter.TryEmit(member, owner, memberIndex, semanticBodies, out string propertyCode))
            {
                if (roots.TryGetValue(owner.Domain, out NamespaceNode? root)) AddDefinition(root, owner.ModulePath, SourceFileName(owner.Record), propertyCode);
                status = "emitted"; reason = "source-property-projection"; emitted++;
            }
            else if (member.BodySha256.Length != 0)
            {
                bool aliasEmitted = false;
                if (owner.Emitted && semanticBodies.TryGetValue(member.Id, out NativeHelperBody? body))
                {
                    bool isAlias = SourceAliasEmitter.TryEmit(member, body, owner.Record, owner, memberIndex, out string aliasCode, out _);
                    bool isBitmask = !isAlias && SourceBitmaskEmitter.TryEmit(member, body, owner, memberIndex, out aliasCode);
                    bool isInteger = !isAlias && !isBitmask && SourceIntegerGetterEmitter.TryEmit(member, body, owner, memberIndex, out aliasCode);
                    bool isSetter = !isAlias && !isBitmask && !isInteger && SourceIntegerSetterEmitter.TryEmit(member, body, owner, memberIndex, out aliasCode);
                    if (isAlias || isBitmask || isInteger || isSetter || SourceFloatGetterEmitter.TryEmit(member, body, owner, memberIndex, out aliasCode))
                    {
                        if (roots.TryGetValue(owner.Domain, out NamespaceNode? root)) AddDefinition(root, owner.ModulePath, SourceFileName(owner.Record), aliasCode);
                        status = "emitted";
                        reason = isAlias ? "exact-source-field-alias" : isBitmask ? "exact-source-bitmask-predicate" :
                            isInteger ? member.Kind == "Method" ? "exact-source-integer-method" : "exact-source-integer-getter" : isSetter ? "exact-source-integer-setter" : "exact-source-float-getter";
                        emitted++;
                        aliasEmitted = true;
                    }
                }
                if (!aliasEmitted)
                {
                    if (SourceValueMath.TryEmit(member, owner, ir, out string valueCode))
                    {
                        if (roots.TryGetValue(owner.Domain, out NamespaceNode? root)) AddDefinition(root, owner.ModulePath, SourceFileName(owner.Record), valueCode);
                        status = "emitted"; reason = "source-value-math-helper"; emitted++;
                    }
                    else
                    {
                        status = "rejected";
                        reason = helperMap.TryGetValue(member.Id, out string? hash) && hash == member.BodySha256 ? "helper-body-implementation-not-emitted" : hash is null ? "helper-body-map-missing" : "helper-body-hash-mismatch";
                    }
                }
            }
            else if (ir.VerifiedDefaultConstructors.Contains(member.Id) && SourceDefaultConstructorEmitter.TryEmit(member, owner, out string constructorCode))
            {
                if (roots.TryGetValue(owner.Domain, out NamespaceNode? root)) AddDefinition(root, owner.ModulePath, SourceFileName(owner.Record), constructorCode);
                status = "emitted"; reason = "source-implicit-default-constructor"; emitted++;
            }
            else if (SourceValueMath.TryEmit(member, owner, ir, out string valueCode))
            {
                if (roots.TryGetValue(owner.Domain, out NamespaceNode? root)) AddDefinition(root, owner.ModulePath, SourceFileName(owner.Record), valueCode);
                status = "emitted"; reason = "source-value-math-helper"; emitted++;
            }
            else reason = "declaration-has-no-native-binding";
            coverage.Add(MemberCoverage(member, status, reason ?? "", status is "callable-emitted" or "emitted" or "emitted-constant" ? owner.RustPath : null));
        }
        return emitted;
    }

    private static string? LowerCallableType(string display, string shape, IReadOnlyDictionary<string, RustTypeInfo> types, IReadOnlyDictionary<string, string?> readiness, TypeRecord owner)
    {
        if (!RustLowering.TryQualifiedType(display, shape, types, owner, true, out string lowered, out _)) return null;
        if (shape.StartsWith("pointer(", StringComparison.Ordinal) || RustLowering.IsPointerLike(display)) return lowered;
        if (types.Values.FirstOrDefault(info => info.RustPath == lowered) is RustTypeInfo referenced)
        {
            // A descriptor/source view has address identity only.  It may be
            // the pointee of a native receiver, never a by-value ABI value.
            if (referenced.AddressCopy || referenced.Carrier || referenced.SourceLayoutView) return null;
            if (readiness.TryGetValue(referenced.Record.Id, out string? rejection) && rejection is not null) return null;
        }
        return lowered;
    }

    private static bool WitnessedLogInfoValue(TypeRecord type, IReadOnlyDictionary<string, List<MemberRecord>> membersByOwner, out string reason)
    {
        reason = "";
        if (type.Id != CandidateChatSelection.LogInfoTypeId || type.Signature != CandidateChatSelection.LogInfoSignature || type.Origin != "source" || type.Kind != "struct" || type.LayoutKind != "explicit")
            return Fail("type identity/layout", out reason);
        if (type.SourceSha256 != CandidateChatSelection.PinnedSourceHash)
            return Fail("pinned source hash", out reason);
        if (type.DeclaredSize != 2 || type.EffectiveSize != 2 || type.EffectiveStride != 2 || type.Alignment != 2)
            return Fail("size/stride/alignment witness", out reason);
        if (string.IsNullOrWhiteSpace(type.LayoutSizeEvidence) || string.IsNullOrWhiteSpace(type.LayoutStrideEvidence) || string.IsNullOrWhiteSpace(type.LayoutAlignmentEvidence))
            return Fail("attributed layout witness", out reason);
        if (type.LayoutSizeFailure.Length != 0 || type.LayoutStrideFailure.Length != 0 || type.LayoutAlignmentFailure.Length != 0 || type.LayoutFieldOffsetFailures.Count != 0 || type.BaseTypes.Count != 0 || type.Inheritance.Count != 0)
            return Fail("layout failure, padding, or inheritance evidence", out reason);
        if (!membersByOwner.TryGetValue(type.Id, out List<MemberRecord>? members))
            return Fail("storage member inventory", out reason);
        List<MemberRecord> storage = members.Where(member => member.Kind == "Field" && !member.IsStatic && member.ConstantValue is null).ToList();
        if (storage.Count != 1)
            return Fail("exactly one storage field", out reason);
        MemberRecord field = storage[0];
        if (field.Name != "Value" || field.Type != "ushort" || field.TypeShape != "ushort" || field.FieldOffset != 0 || !field.FieldOffsetVerified)
            return Fail("ushort Value at offset zero", out reason);
        return true;
    }

    private static bool Fail(string value, out string reason)
    {
        reason = value;
        return false;
    }

    private static string AddCallableSourceName(string code, string sourceName)
        => code.Replace("/// Generated ", $"/// source-name: {Escape(sourceName)}\n  /// Generated ", StringComparison.Ordinal);

    private static string EmitBinding(MemberRecord member, string abi)
    {
        string id = "Binding_" + Repository.Sha(member.Id)[..12]; var b = new StringBuilder();
        b.AppendLine($"#[cfg(all(target_arch=\"x86_64\", target_os=\"windows\"))] pub type {id}Abi = {abi.Replace("extern \"C\"", "extern \"win64\"", StringComparison.Ordinal)};");
        b.AppendLine($"#[cfg(not(all(target_arch=\"x86_64\", target_os=\"windows\")))] pub type {id}Abi = {abi};");
        b.AppendLine($"pub const {id}: crate::BindingDescriptor = crate::BindingDescriptor {{ kind: \"{member.BindingKind}\", signature: \"{Escape(member.BindingSignature ?? member.Signature)}\", relative_follow: &{RustArray(member.RelativeFollowOffsets)}, virtual_slot: {(member.VtableSlot is null ? "None" : $"Some({member.VtableSlot})")}, is_pointer: {member.StaticIndirection?.ToString().ToLowerInvariant() ?? "false"} }};"); return b.ToString();
    }

    private static Dictionary<string, string> LoadHelperMap(string? path) => path is null || !File.Exists(path) ? new(StringComparer.Ordinal) : JsonSerializer.Deserialize<Dictionary<string, string>>(File.ReadAllText(path)) ?? new(StringComparer.Ordinal);

    private static void WriteNativeFiles(string root, IReadOnlyDictionary<string, NamespaceNode> roots, string? supportPath)
    {
        string native = Path.Combine(root, "src", "native");
        string supportModule = supportPath is null ? "" : CopySupportIntoCandidate(root, supportPath) ? "pub mod support;\n" : "";
        File.WriteAllText(Path.Combine(native, "mod.rs"), supportModule + string.Join("\n", Domains.Select(x => $"pub mod {x};")) + "\n");
        foreach ((string name, NamespaceNode node) in roots) WriteNamespaceFile(Path.Combine(native, name), node);
        string dependencies = "";
        if (supportPath is not null)
        {
            string supportRoot = Path.GetDirectoryName(Path.GetFullPath(supportPath)) ?? throw new InvalidOperationException("support module has no parent directory");
            string nativeContract = Path.GetFullPath(Path.Combine(supportRoot, "../../../../andromeda-native"));
            if (Directory.Exists(nativeContract))
            {
                string relativeContract = Path.GetRelativePath(root, nativeContract).Replace(Path.DirectorySeparatorChar, '/');
                dependencies = $"[dependencies]\nandromeda-native = {{ path = \"{relativeContract}\" }}\n";
            }
        }
        File.WriteAllText(Path.Combine(root, "Cargo.toml"), $"[workspace]\n\n[package]\nname = \"andromeda-ffxiv-generated-candidate\"\nversion = \"0.0.0\"\nedition = \"2024\"\n[lib]\npath = \"src/lib.rs\"\n{dependencies}");
        File.WriteAllText(Path.Combine(root, "src", "lib.rs"), "#![allow(dead_code, unsafe_op_in_unsafe_fn)]\npub mod native;\n#[cfg(test)] mod layout_assertions;\n");
    }

    private static bool CopySupportIntoCandidate(string root, string supportPath)
    {
        string sourceModule = Path.GetFullPath(supportPath);
        if (!File.Exists(sourceModule)) return false;
        string sourceRoot = Path.GetDirectoryName(sourceModule) ?? throw new InvalidOperationException("support module has no parent directory");
        string destinationRoot = Path.Combine(root, "src", "native", "support");
        CopySupportDirectory(sourceRoot, destinationRoot);
        return true;
    }

    private static void CopySupportDirectory(string source, string destination)
    {
        if (File.GetAttributes(source).HasFlag(FileAttributes.ReparsePoint)) throw new InvalidOperationException("support directory must not be a symlink: " + source);
        Directory.CreateDirectory(destination);
        foreach (string file in Directory.EnumerateFiles(source, "*.rs", SearchOption.TopDirectoryOnly))
        {
            if (File.GetAttributes(file).HasFlag(FileAttributes.ReparsePoint)) throw new InvalidOperationException("support source must not be a symlink: " + file);
            File.Copy(file, Path.Combine(destination, Path.GetFileName(file)), overwrite: true);
        }
        foreach (string child in Directory.EnumerateDirectories(source, "*", SearchOption.TopDirectoryOnly))
            CopySupportDirectory(child, Path.Combine(destination, Path.GetFileName(child)));
    }

    private static void WriteNamespaceFile(string directory, NamespaceNode node)
    {
        Directory.CreateDirectory(directory);
        var module = new StringBuilder("#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, dead_code, unsafe_op_in_unsafe_fn, unused_attributes)]\n");
        foreach (string child in node.Children.Keys) module.AppendLine($"pub mod {child};");
        foreach (IGrouping<string, DefinitionEntry> group in node.Definitions.GroupBy(static entry => entry.FileName, StringComparer.Ordinal).OrderBy(static group => group.Key, StringComparer.Ordinal))
        {
            List<string> definitions = group.Select(static entry => entry.Text).ToList();
            var chunk = new StringBuilder();
            foreach (string definition in definitions)
            {
                chunk.AppendLine(RustFormatting.BoundaryMarker);
                chunk.AppendLine(definition);
            }
            if (chunk.Length != 0)
            {
                string file = group.Key + ".rs";
                File.WriteAllText(Path.Combine(directory, file), chunk.ToString()); module.AppendLine($"include!(\"{file}\");");
            }
        }
        File.WriteAllText(Path.Combine(directory, "mod.rs"), module.ToString());
        foreach ((string name, NamespaceNode child) in node.Children) WriteNamespaceFile(Path.Combine(directory, name), child);
        if (node.Children.Count == 0 && node.Definitions.Count == 0) File.AppendAllText(Path.Combine(directory, "mod.rs"), "pub const __EMPTY: () = ();\n");
    }

    private static void WriteLayoutAssertions(string root, IrDocument ir, IReadOnlyDictionary<string, RustTypeInfo> infos, IReadOnlyDictionary<string, HashSet<string>> fields, IReadOnlyDictionary<string, List<MemberRecord>> membersByOwner, IReadOnlyDictionary<string, TypeRecord> allTypesById)
    {
        var blocks = new List<string>();
        foreach (RustTypeInfo info in infos.Values.Where(x => x.Emitted && !x.SourceLayoutView && x.Record.EffectiveSize is not null && x.Record.Kind == "struct").OrderBy(x => x.RustPath, StringComparer.Ordinal))
        {
            var b = new StringBuilder();
            string type = info.AddressCopy ? info.RustPath + "Bytes" : info.RustPath; b.AppendLine("const _: () = {"); b.AppendLine($"    assert!(size_of::<{type}>() == {info.Record.EffectiveSize});");
            if (info.AddressCopy) b.AppendLine($"    assert!(align_of::<{type}>() == 1);"); else if (info.Record.Alignment is not null) b.AppendLine($"    assert!(align_of::<{type}>() == {info.Record.Alignment});");
            foreach (MemberRecord field in FieldsFor(info.Record, membersByOwner, allTypesById).Where(x => x.FieldOffsetVerified && x.FieldOffset is not null))
                if (fields.TryGetValue(info.Record.Id, out HashSet<string>? known) && known.Contains(field.Name))
                    b.AppendLine(info.Carrier
                        ? $"    assert!({type}::{RustFormatting.UpperSnakeCase(field.Name)}_OFFSET == {field.FieldOffset});"
                        : $"    assert!(core::mem::offset_of!({type}, {RustFormatting.SnakeCase(field.Name)}) == {field.FieldOffset});");
            b.AppendLine("};"); blocks.Add(b.ToString());
        }
        var chunk = new StringBuilder("use core::mem::{align_of, size_of};\n");
        foreach (string block in blocks)
        {
            chunk.AppendLine(RustFormatting.BoundaryMarker);
            chunk.Append(block);
        }
        if (chunk.Length != 0)
        {
            const string file = "layout_assertions_items.rs";
            File.WriteAllText(Path.Combine(root, "src", file), chunk.ToString());
            File.WriteAllText(Path.Combine(root, "src", "layout_assertions.rs"), $"#[path=\"{file}\"] mod layout_assertions_items;\n");
        }
    }

    private static string LayoutAssertionChunk(StringBuilder chunk)
        => "use core::mem::{align_of, size_of};\n" + chunk.ToString().Replace("use core::mem::{align_of, size_of};\n", "", StringComparison.Ordinal);

    private static void WriteHarness(string root) => File.WriteAllText(Path.Combine(root, "README.md"), "Generated external candidate only. Run `cargo test --no-run --manifest-path Cargo.toml` to compile layout assertions. Native calls require the support contract and are not enabled here.\n");
    private static void WriteJson<T>(string path, T value) => File.WriteAllText(path, JsonSerializer.Serialize(value, new JsonSerializerOptions { WriteIndented = true, PropertyNamingPolicy = JsonNamingPolicy.CamelCase }) + "\n");
    private static string Reject(string reason, out string? rejection) { rejection = reason; return ""; }
    private static string OpaquePointerDeclaration(RustTypeInfo info)
    {
        if (info.Record.EffectiveSize is int size && size > 0 && info.Record.Alignment is > 0)
        {
            string repr = info.Record.EffectiveSize.Value % info.Record.Alignment.Value != 0 ? "C, packed(1)" : info.Record.Alignment == 1 ? "C" : $"C, align({info.Record.Alignment})";
            return $"#[repr({repr})]\npub struct {info.Name} {{ pub __opaque: [u8; {size}] }}";
        }
        return "#[doc = \"Opaque pointer target; object layout is intentionally unavailable\"]\npub enum " + info.Name + " {}";
    }
    private static string UnwitnessedDeclaration(RustTypeInfo info, IReadOnlyDictionary<string, List<MemberRecord>> membersByOwner, IReadOnlyDictionary<string, RustTypeInfo> types)
    {
        if (!membersByOwner.TryGetValue(info.Record.Id, out List<MemberRecord>? fields) || !fields.Any(field => field.Kind == "Field" && field.FieldOffset is not null)) return OpaquePointerDeclaration(info);
        var b = new StringBuilder("#[doc = \"Source fields preserved; native extent/alignment witness is pending\"]\n");
        if (IsLegacyGlobalCastBarEnemy(info.Record) && info.Record.DeclaredSize is int declaredSize)
        {
            b.AppendLine($"#[doc = \"source-name: {Escape(info.Record.Name)} declared extent\"]");
            b.AppendLine($"pub const {RustFormatting.UpperSnakeCase(info.Record.Name)}_DECLARED_SOURCE_EXTENT: usize = {declaredSize};");
        }
        b.AppendLine($"pub struct {info.Name};");
        string viewName = SourceLayoutViews.ViewTypeName(info, types);
        b.AppendLine($"pub struct {viewName}<'a> {{ bytes: &'a [u8] }}");
        b.AppendLine($"impl<'a> {viewName}<'a> {{ pub fn new(bytes: &'a [u8]) -> Self {{ Self {{ bytes }} }} pub fn as_bytes(&self) -> &'a [u8] {{ self.bytes }} }}");
        foreach (MemberRecord field in fields.Where(field => field.Kind == "Field" && !field.IsStatic && field.FieldOffset is not null))
        {
            b.AppendLine($"// pending field {Escape(field.Name)} at source offset {field.FieldOffset}; provenance: {Escape(field.SourcePath)}");
            if (RustLowering.TryField(field, types, info.Record, out string rustType, out _))
            {
                string name = RustFormatting.SnakeCase(field.Name);
                int offset = field.FieldOffset!.Value;
                bool borrowedTransport = SourceLayoutViews.RequiresBorrowedTransport(rustType, types);
                if (!borrowedTransport && DescriptorTransport.TryMapField(field, rustType, types, out string transportType, out int transportSize))
                    b.AppendLine($"impl<'a> {viewName}<'a> {{ pub fn {name}(&self) -> core::option::Option<{transportType}> {{ let bytes = self.bytes.get({offset}..{offset} + {transportSize})?; Some(unsafe {{ core::ptr::read_unaligned(bytes.as_ptr().cast()) }}) }} }}");
                else if (borrowedTransport && DescriptorTransport.TryMapField(field, rustType, types, out _, out int borrowedSize))
                    b.AppendLine($"impl<'a> {viewName}<'a> {{ pub fn {name}_bytes(&self) -> core::option::Option<&'a [u8]> {{ self.bytes.get({offset}..{offset} + {borrowedSize}) }} }}");
                else if (DescriptorTransport.ContainsDescriptor(rustType, types))
                    b.AppendLine("// getter omitted: verified descriptor transport is unavailable; pending metadata is retained");
                else if (RustLowering.TrySizeOf(rustType, field, types, out int size))
                    b.AppendLine($"impl<'a> {viewName}<'a> {{ pub fn {name}(&self) -> core::option::Option<{rustType}> {{ let bytes = self.bytes.get({offset}..{offset} + {size})?; Some(unsafe {{ core::ptr::read_unaligned(bytes.as_ptr().cast()) }}) }} }}");
            }
        }
        return b.ToString();
    }
    private static void AddDefinition(NamespaceNode root, string modulePath, string fileName, string definition) { NamespaceNode node = root; foreach (string part in modulePath.Split("::", StringSplitOptions.RemoveEmptyEntries)) node = node.Children.TryGetValue(part, out NamespaceNode? child) ? child : node.Children[part] = new NamespaceNode(part); node.Definitions.Add(new DefinitionEntry(fileName, definition)); }
    private static string SourceFileName(TypeRecord type)
    {
        string file = Path.GetFileNameWithoutExtension(type.SourcePath);
        if (file.EndsWith(".g", StringComparison.OrdinalIgnoreCase)) file = file[..^2];
        if (file.Length == 0) file = "generated";
        return SnakeName(file) is "mod" ? "declarations" : SnakeName(file);
    }
    private static string Domain(TypeRecord type)
    {
        if (IsLegacyGlobalCastBarEnemy(type)) return "client";
        string ns = type.Namespace.Replace("global::", "", StringComparison.Ordinal).Replace("<global namespace>", "", StringComparison.Ordinal);
        string[] parts = ns.Split('.', StringSplitOptions.RemoveEmptyEntries);
        int rootIndex = NativeRootIndex(parts);
        string root = rootIndex >= 0 && rootIndex < parts.Length ? parts[rootIndex] : parts.FirstOrDefault() ?? "interop";
        string result = SnakeName(root);
        return Domains.Contains(result, StringComparer.Ordinal) ? result : type.Classification == "runtime-support" ? "interop" : "client";
    }

    private static string NamespacePath(TypeRecord type, string domain)
    {
        string ns = type.Namespace.Replace("global::", "", StringComparison.Ordinal).Replace("<global namespace>", "", StringComparison.Ordinal);
        string[] parts = ns.Split('.', StringSplitOptions.RemoveEmptyEntries);
        int root = NativeRootIndex(parts);
        var path = new List<string>((root >= 0 ? parts[(root + 1)..] : parts).Select(SnakeName));
        string containing = type.ContainingType.Replace("global::", "", StringComparison.Ordinal);
        if (containing.Length != 0)
        {
            string prefix = ns.Length == 0 ? "" : ns + ".";
            string nested = containing.StartsWith(prefix, StringComparison.Ordinal) ? containing[prefix.Length..] : containing;
            path.AddRange(nested.Split('.', StringSplitOptions.RemoveEmptyEntries).Select(part => SnakeName(part.Split('<')[0]) + "_members"));
        }
        if (IsLegacyGlobalCastBarEnemy(type)) path.Insert(0, "legacy");
        return string.Join("::", path.Where(static part => part.Length != 0));
    }

    private static int NativeRootIndex(string[] parts)
    {
        int owner = Array.FindIndex(parts, part => part.Equals("FFXIVClientStructs", StringComparison.OrdinalIgnoreCase));
        if (owner < 0) return -1;
        int first = owner + 1;
        return first < parts.Length && parts[first].Equals("FFXIV", StringComparison.OrdinalIgnoreCase) ? first + 1 : first;
    }
    private static string RustName(string value)
    {
        string result = new(value.Select(static c => char.IsLetterOrDigit(c) ? c : '_').ToArray());
        if (result.Length == 0) return "_";
        if (char.IsDigit(result[0])) result = "_" + result;
        return result is "Self" or "self" or "super" or "crate" or "mod" or "type" or "ref" or "move" or "match" or "loop" or "fn" or "struct" or "enum" or "const" or "static" or "pub" or "use" or "where" or "impl" or "trait" or "as" or "in" or "let" or "return" or "async" or "await" or "dyn" or "abstract" or "become" or "box" or "do" or "final" or "macro" or "override" or "priv" or "typeof" or "unsized" or "virtual" or "yield" ? result + "_" : result;
    }
    private static string TypeRustName(TypeRecord type)
    {
        string name = RustName(type.Name);
        if (!type.IsGenericInstance || type.GenericArguments.Count == 0) return name;
        string suffix = string.Join("__", type.GenericArguments.Select(SemanticTypeName));
        return name + "__" + (suffix.Length > 120 ? suffix[..120] + "_" + Repository.Sha(suffix)[..8] : suffix);
    }
    private static string SemanticTypeName(string value)
    {
        string text = value.Replace("global::", "", StringComparison.Ordinal);
        var builder = new StringBuilder();
        foreach (char character in text)
            builder.Append(char.IsLetterOrDigit(character) ? char.ToLowerInvariant(character) : '_');
        string result = builder.ToString();
        while (result.Contains("__", StringComparison.Ordinal)) result = result.Replace("__", "_", StringComparison.Ordinal);
        return result.Trim('_').Length == 0 ? "arg" : RustName(result.Trim('_'));
    }
    private static string SnakeName(string value)
    {
        return RustFormatting.SnakeCase(value);
    }
    private static string RustArray(IEnumerable<int> values) => "[" + string.Join(", ", values) + "]";
    private static string Escape(string value) => value.Replace("\\", "\\\\", StringComparison.Ordinal).Replace("\"", "\\\"", StringComparison.Ordinal).Replace("\n", "\\n", StringComparison.Ordinal);
    private static string EscapeRustPath(string value) => Escape(value.Replace('\\', '/'));
    private static CoverageRecord TypeCoverage(RustTypeInfo info, string status, string? reason) => new() { Id = info.Record.Id, SourcePath = info.Record.SourcePath, Namespace = info.Record.Namespace, Classification = info.Classification, EmittedPath = $"src/native/{info.Domain}/{(info.ModulePath.Length == 0 ? "mod" : info.ModulePath.Replace("::", "/"))}.rs", RustPath = status is "emitted" or "partial" ? info.RustPath : null, Status = status, Reason = IsLegacyGlobalCastBarEnemy(info.Record) ? "required-legacy-descriptor:" + (reason ?? "") : reason ?? "" };
    private static CoverageRecord MemberCoverage(MemberRecord member, string status, string reason, string? rustPath) => new() { Id = member.Id, SourcePath = member.SourcePath, Namespace = member.ContainingTypeId, Classification = status == "generated-infrastructure" ? "compiler-infrastructure" : member.Origin == "source" ? "native-source" : "native-generated", RustPath = rustPath, Status = status, Reason = reason };

    private static List<MemberRecord> FieldsFor(TypeRecord type, IReadOnlyDictionary<string, List<MemberRecord>> membersByOwner, IReadOnlyDictionary<string, TypeRecord> allTypesById)
    {
        var fields = membersByOwner.TryGetValue(type.Id, out List<MemberRecord>? owned) ? owned.Where(x => x.Kind == "Field" && !x.IsStatic && x.ConstantValue is null).ToList() : [];
        foreach (InheritanceRecord edge in type.Inheritance.Where(x => x.Declared && x.EffectiveOffset is not null))
        {
            if (!allTypesById.TryGetValue(edge.BaseTypeId, out TypeRecord? parent)) continue;
            var parentFields = membersByOwner.TryGetValue(parent.Id, out List<MemberRecord>? parentOwned) ? parentOwned.Where(x => x.Kind == "Field" && !x.IsStatic && x.ConstantValue is null && x.FieldOffset is not null).ToList() : [];
            fields.RemoveAll(field => parentFields.Any(parentField => field.Name == parentField.Name && field.Type == parentField.Type && field.FieldOffset == edge.EffectiveOffset + parentField.FieldOffset));
        }
        return fields.OrderBy(x => x.FieldOffset ?? int.MaxValue).ThenBy(x => x.Id, StringComparer.Ordinal).ToList();
    }
}
