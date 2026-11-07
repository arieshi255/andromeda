using System.Buffers.Binary;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using System.Text.RegularExpressions;

namespace Andromeda.FfxivApiGen;

/// Emits an isolated, additive metadata supplement.  This path is deliberately
/// not shared with the frozen profile writer: candidate facts must be complete
/// in the current IR and coverage, rather than being filled from persisted
/// compatibility overrides.
internal static partial class CandidateBindingMetadataEmitter
{
    private const string Discriminator = "andromeda.candidate-binding-metadata.v1";
    private const string AddonTableId = "P:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.StaticVirtualTablePointer";
    private static readonly JsonSerializerOptions JsonOptions = new() { WriteIndented = true, PropertyNamingPolicy = JsonNamingPolicy.CamelCase };

    internal static CandidateEmissionResult Emit(
        IrDocument ir,
        CoverageDocument coverage,
        string output,
        string irPath,
        string coveragePath,
        string selectionPath,
        string baselineRoutingPath,
        string baselineSemanticPath,
        string baselineMetadataRoot,
        string rustRoot,
        string? bindingModule = null)
    {
        string absoluteOutput = Path.GetFullPath(output);
        ValidateDestination(absoluteOutput, rustRoot);
        if (!File.Exists(selectionPath) || !File.Exists(baselineRoutingPath) || !File.Exists(baselineSemanticPath))
            throw new FileNotFoundException("candidate metadata provenance input is missing");

        CandidateSelection selection = JsonSerializer.Deserialize<CandidateSelection>(File.ReadAllText(selectionPath), JsonOptions)
            ?? throw new InvalidOperationException("candidate selection is invalid");
        if (selection.SchemaVersion != 1 || selection.Discriminator != Discriminator)
            throw new InvalidOperationException("candidate selection discriminator/schema mismatch");
        string[] selectedIds = selection.SelectedIds.Distinct(StringComparer.Ordinal).OrderBy(static id => id, StringComparer.Ordinal).ToArray();
        if (selection.SelectedIds.Count != selectedIds.Length)
            throw new InvalidOperationException("candidate selection contains duplicate IDs");
        if (selection.Purpose == "lifecycle-events-v1")
        {
            string[] lifecycleIds = [
                "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface.OnGameEvent(FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentGameEvent)",
                "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkEventListener.ReceiveEvent(FFXIVClientStructs.FFXIV.Component.GUI.AtkEventType,System.Int32,FFXIVClientStructs.FFXIV.Component.GUI.AtkEvent*,FFXIVClientStructs.FFXIV.Component.GUI.AtkEventData*)"
            ];
            if (!selectedIds.SequenceEqual(lifecycleIds.OrderBy(static id => id, StringComparer.Ordinal)))
                throw new InvalidOperationException("lifecycle candidate selection must contain the exact two approved enum-bearing IDs");
        }
        else if (selection.Purpose == "addon-initialization-v1")
        {
            if (selectedIds.Length != 1 || selectedIds[0] != AddonTableId)
                throw new InvalidOperationException("addon initialization selection must contain only the approved static table");
        }
        else if (selection.Purpose == CandidateChatSelection.Purpose)
        {
            if (selectedIds.Length != 1 || selectedIds[0] != CandidateChatSelection.PrintMessageId)
                throw new InvalidOperationException("chat selection must contain only the exact PrintMessage ID");
        }
        else if (selection.Purpose == "presence-state-v1")
        {
            string[] presenceIds = [
                "M:FFXIVClientStructs.FFXIV.Client.Game.Group.GroupManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.Group.GroupManager*",
                "M:FFXIVClientStructs.FFXIV.Client.Game.UI.UIState.Instance~FFXIVClientStructs.FFXIV.Client.Game.UI.UIState*"
            ];
            if (!selectedIds.SequenceEqual(presenceIds.OrderBy(static id => id, StringComparer.Ordinal)))
                throw new InvalidOperationException("presence selection must contain only GroupManager.Instance and UIState.Instance");
        }
        else if (selection.Purpose.Length != 0 || selectedIds.Length != 3)
            throw new InvalidOperationException("legacy candidate selection must contain exactly three unique IDs");

        Dictionary<string, MemberRecord> members = ir.Members.ToDictionary(static member => member.Id, StringComparer.Ordinal);
        Dictionary<string, TypeRecord> types = ir.Types.ToDictionary(static type => type.Id, StringComparer.Ordinal);
        Dictionary<string, CoverageRecord> coverageMembers = coverage.Members.ToDictionary(static member => member.Id, StringComparer.Ordinal);
        HashSet<string> frozenIds = ReadFrozenIds(baselineRoutingPath);
        List<CandidateBindingRecord> records = [];
        foreach (string id in selectedIds)
        {
            if (frozenIds.Contains(id)) throw new InvalidOperationException("candidate ID is already in frozen metadata: " + id);
            if (!members.TryGetValue(id, out MemberRecord? member)) throw new InvalidOperationException("candidate ID is absent from IR: " + id);
            if (selection.Purpose == "addon-initialization-v1")
            {
                if (!coverageMembers.TryGetValue(id, out CoverageRecord? dataRow) || dataRow.Status != "rejected" || dataRow.Reason != "helper-body-map-missing")
                    throw new InvalidOperationException("static-table coverage changed; inspect rather than guessing");
                records.Add(BuildAddonTable(member, types, ir.Members));
                continue;
            }
            if (!coverageMembers.TryGetValue(id, out CoverageRecord? row) || row.Status != "callable-emitted")
                throw new InvalidOperationException("candidate ID is not callable-emitted in actual coverage: " + id);
            if (member.BindingKind is not ("member" or "virtual" or "static-address"))
                throw new InvalidOperationException("unsupported candidate binding kind: " + member.BindingKind);
            if (!types.TryGetValue(member.ContainingTypeId, out TypeRecord? owner))
                throw new InvalidOperationException("candidate owner is absent from IR: " + member.ContainingTypeId);
            records.Add(BuildRecord(member, owner, types, ir.Members, row, selection.Purpose == CandidateChatSelection.Purpose, selection.Purpose == "presence-state-v1"));
        }

        string irSha = Sha256(irPath);
        string coverageSha = Sha256(coveragePath);
        var manifest = new CandidateManifest
        {
            SchemaVersion = 1,
            Discriminator = Discriminator,
            IrSha256 = irSha,
            CoverageSha256 = coverageSha,
            SelectionSha256 = Sha256(selectionPath),
            BaselineRoutingSha256 = Sha256(baselineRoutingPath),
            BaselineSemanticSha256 = Sha256(baselineSemanticPath),
            BaselineMetadataSha256 = HashDirectory(baselineMetadataRoot),
            SelectedIds = selectedIds,
            ExcludedIncidentalCallableCount = Math.Max(0, coverage.Members.Count(member => member.Status == "callable-emitted") - selectedIds.Count(id => coverageMembers[id].Status == "callable-emitted") - frozenIds.Count),
            Records = records
        };

        Directory.CreateDirectory(absoluteOutput);
        File.WriteAllText(Path.Combine(absoluteOutput, "candidate-manifest.json"), JsonSerializer.Serialize(manifest, JsonOptions) + "\n");
        File.WriteAllText(Path.Combine(absoluteOutput, "candidate-specs.json"), JsonSerializer.Serialize(records.Select(static record => record.Spec), JsonOptions) + "\n");
        File.WriteAllText(Path.Combine(absoluteOutput, "candidate-layouts.json"), JsonSerializer.Serialize(records.Select(static record => record.Layout), JsonOptions) + "\n");
        File.WriteAllText(Path.Combine(absoluteOutput, "candidate-routes.json"), JsonSerializer.Serialize(records.Select(static record => record.Route), JsonOptions) + "\n");
        string rustMetadata = EmitRustMetadata(records);
        string rustHooks = HookBindingEmitter.EmitCandidateOnly(records);
        File.WriteAllText(Path.Combine(absoluteOutput, "candidate-metadata.rs"), rustMetadata);
        File.WriteAllText(Path.Combine(absoluteOutput, "candidate-hooks.rs"), rustHooks);
        WriteRustIntegration(rustRoot, rustMetadata, rustHooks, bindingModule);
        File.WriteAllText(Path.Combine(absoluteOutput, "candidate-coverage.json"), JsonSerializer.Serialize(new
        {
            schemaVersion = 1,
            selectedIds,
            selected = records.Select(record => new { record.Id, status = record.CoverageStatus, record.Marker }),
            excludedIncidentalCallableCount = manifest.ExcludedIncidentalCallableCount,
            actualCoverageSha256 = coverageSha
        }, JsonOptions) + "\n");
        return new CandidateEmissionResult(absoluteOutput, records, manifest);
    }

    internal static void ValidateDestination(string output, string rustRoot)
    {
        string absoluteOutput = Path.TrimEndingDirectorySeparator(Path.GetFullPath(output));
        if (absoluteOutput.Contains("andromeda-ffxiv-api", StringComparison.OrdinalIgnoreCase) ||
            absoluteOutput.Contains(Path.DirectorySeparatorChar + "src" + Path.DirectorySeparatorChar + "native", StringComparison.OrdinalIgnoreCase) ||
            absoluteOutput.Contains(Path.DirectorySeparatorChar + ".slim" + Path.DirectorySeparatorChar + "clonedeps", StringComparison.OrdinalIgnoreCase))
            throw new InvalidOperationException("candidate output must not be a production Rust/API or cloned-source destination");
        string absoluteRust = Path.TrimEndingDirectorySeparator(Path.GetFullPath(rustRoot));
        StringComparison comparison = OperatingSystem.IsWindows() ? StringComparison.OrdinalIgnoreCase : StringComparison.Ordinal;
        if (!string.Equals(absoluteRust, Path.Combine(absoluteOutput, "rust"), comparison))
            throw new InvalidOperationException("candidate Rust root must belong to the isolated output directory");
        for (DirectoryInfo? directory = new(absoluteRust); directory is not null; directory = directory.Parent)
            if (directory.Exists && (directory.Attributes & FileAttributes.ReparsePoint) != 0)
                throw new InvalidOperationException("candidate output must not traverse a symlink: " + directory.FullName);
    }

    private static void WriteRustIntegration(string rustRoot, string metadata, string hooks, string? bindingModule)
    {
        string nativeRoot = Path.Combine(rustRoot, "src", "native");
        string nativeModule = Path.Combine(nativeRoot, "mod.rs");
        if (!File.Exists(nativeModule)) throw new FileNotFoundException("candidate native module is missing", nativeModule);
        string metadataModule = string.IsNullOrWhiteSpace(bindingModule) ? "candidate_metadata" : bindingModule.Split("::", StringSplitOptions.RemoveEmptyEntries).Last();
        if (!metadataModule.All(character => char.IsLetterOrDigit(character) || character == '_') || metadataModule.Length == 0)
            throw new InvalidOperationException("candidate binding module must be a simple Rust module name: " + metadataModule);
        File.WriteAllText(Path.Combine(nativeRoot, metadataModule + ".rs"), metadata);
        File.WriteAllText(Path.Combine(nativeRoot, "candidate_hooks.rs"), hooks);
        string moduleText = File.ReadAllText(nativeModule);
        string moduleDeclaration = "pub mod " + metadataModule + ";";
        if (!moduleText.Contains(moduleDeclaration, StringComparison.Ordinal)) moduleText += moduleDeclaration + "\n";
        if (!moduleText.Contains("pub mod candidate_hooks;", StringComparison.Ordinal)) moduleText += "pub mod candidate_hooks;\n";
        File.WriteAllText(nativeModule, moduleText);
    }

    private static CandidateBindingRecord BuildRecord(MemberRecord member, TypeRecord owner, IReadOnlyDictionary<string, TypeRecord> types, IReadOnlyList<MemberRecord> allMembers, CoverageRecord coverage, bool witnessedLogInfo, bool sourceLayout)
    {
        bool receiver = !member.IsStatic || member.BindingKind == "virtual";
        if (witnessedLogInfo && !IsWitnessedLogInfo(types, allMembers))
            throw new InvalidOperationException("chat candidate lacks the exact witnessed LogInfo value representation");
        AbiCarrier[] arguments = member.Parameters.Select(parameter => Carrier(parameter.Type, parameter.TypeShape, types, witnessedLogInfo)).ToArray();
        AbiCarrier result = Carrier(member.ReturnType.Length == 0 ? member.Type : member.ReturnType, member.TypeShape, types);
        if (member.BindingKind == "virtual" && member.VtableSlot is null) throw new InvalidOperationException("virtual candidate has no slot: " + member.Id);
        if (member.BindingKind == "static-address" && (!member.StaticIndirection.HasValue || member.RelativeFollowOffsets.Count == 0))
            throw new InvalidOperationException("static candidate route is incomplete: " + member.Id);
        CandidateLayout layout = sourceLayout ? BuildSourceLayout(owner, types, allMembers) : BuildLayout(owner, types, allMembers);
        CandidateRoute route = BuildRoute(member, layout);
        string marker = "Binding_" + Sha256Text(member.Id)[..12];
        string hash = ContractHash(member.Id, receiver, "none", arguments, result);
        string namespaceName = owner.Signature.Replace("global::", "", StringComparison.Ordinal);
        int lastDot = namespaceName.LastIndexOf('.');
        string typeName = lastDot < 0 ? namespaceName : namespaceName[(lastDot + 1)..];
        string ns = lastDot < 0 ? "" : namespaceName[..lastDot];
        return new CandidateBindingRecord
        {
            Id = member.Id,
            Marker = marker,
            BindingKind = member.BindingKind,
            Namespace = ns,
            TypeName = typeName,
            MemberName = member.Name,
            Overload = member.Id,
            OwnerId = owner.Id,
            OwnerRustPath = coverage.RustPath ?? throw new InvalidOperationException("candidate owner Rust path is absent: " + member.Id),
            Abi = new CandidateAbi { Convention = "win64", Receiver = receiver ? "first-argument" : "none", HiddenReturn = "none", Arguments = arguments, Result = result, CompiledContractHash = hash },
            Layout = layout,
            Route = route,
            Spec = new CandidateSpec { Id = member.Id, Marker = marker, BindingKind = member.BindingKind, Abi = new CandidateAbi { Convention = "win64", Receiver = receiver ? "first-argument" : "none", HiddenReturn = "none", Arguments = arguments, Result = result, CompiledContractHash = hash }, Layout = layout, Route = route },
            Source = new CandidateSource { Path = member.SourcePath, Line = member.SourceLine, Sha256 = member.SourceSha256 },
            CoverageStatus = coverage.Status
        };
    }

    // A generated convenience-property body is not a callable. Derive a data
    // route from the source VirtualTable declaration, leaving IR/coverage intact.
    private static CandidateBindingRecord BuildAddonTable(MemberRecord member, IReadOnlyDictionary<string, TypeRecord> types, IReadOnlyList<MemberRecord> members)
    {
        if (member.Id != AddonTableId || member.Kind != "Property" || !member.IsStatic || member.BindingKind != "none")
            throw new InvalidOperationException("unexpected addon table property");
        TypeRecord source = types[member.ContainingTypeId];
        TypeRecord table = types["T:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.AtkUnitBaseVirtualTable"];
        Match attribute = Regex.Match(source.Attributes.Single(a => a.StartsWith("InteropGenerator.Runtime.Attributes.VirtualTableAttribute(", StringComparison.Ordinal)),
            "^InteropGenerator\\.Runtime\\.Attributes\\.VirtualTableAttribute\\(\"([^\"]+)\", (\\d+), (\\d+)\\)$");
        if (!attribute.Success) throw new InvalidOperationException("unrecognized source table declaration");
        int offset = int.Parse(attribute.Groups[2].Value), count = int.Parse(attribute.Groups[3].Value);
        CandidateLayout layout = BuildLayout(table, types, members);
        if (count != 74 || offset != 3 || layout.PointeeSize != count * 8 || layout.Stride != count * 8 || layout.PointeeAlignment != 8)
            throw new InvalidOperationException("source table extent disagrees with measured table");
        string marker = "Binding_" + Sha256Text(member.Id)[..12];
        CandidateAbi abi = new() { Convention = "win64", Receiver = "none", HiddenReturn = "none", Arguments = [], Result = new("pointer", 8, null), CompiledContractHash = ContractHash(member.Id, false, "none", [], new("pointer", 8, null)) };
        CandidateRoute route = BuildRoute(new MemberRecord { Id = member.Id, BindingKind = "static-address", BindingAddress = attribute.Groups[1].Value, StaticIndirection = false, RelativeFollowOffsets = [offset] }, layout);
        return new CandidateBindingRecord {
            Id = member.Id, Marker = marker, BindingKind = "static-address", Namespace = "FFXIVClientStructs.FFXIV.Component.GUI", TypeName = "AtkUnitBase", MemberName = member.Name, Overload = member.Id,
            OwnerId = table.Id, OwnerRustPath = "crate::native::component::gui::atk_unit_base_members::AtkUnitBaseVirtualTable", Abi = abi, Layout = layout, Route = route,
            Spec = new CandidateSpec { Id = member.Id, Marker = marker, BindingKind = "static-address", Abi = abi, Layout = layout, Route = route },
            Source = new CandidateSource { Path = source.SourcePath, Line = source.SourceLine, Sha256 = source.SourceSha256 }, CoverageStatus = "static-data-emitted"
        };
    }

    private static CandidateLayout BuildLayout(TypeRecord owner, IReadOnlyDictionary<string, TypeRecord> types, IReadOnlyList<MemberRecord> allMembers)
    {
        if (owner.EffectiveSize is not int size || owner.EffectiveStride is not int stride || owner.Alignment is not int alignment || size <= 0 || stride <= 0 || alignment <= 0)
            throw new InvalidOperationException("candidate owner lacks measured layout: " + owner.Id);
        List<CandidateField> fields = [];
        foreach (MemberRecord field in allMembers.Where(field => field.ContainingTypeId == owner.Id && field.Kind == "Field" && !field.IsStatic && field.ConstantValue is null).OrderBy(field => field.FieldOffset).ThenBy(field => field.Id, StringComparer.Ordinal))
        {
            if (field.FieldOffset is not int offset || !field.FieldOffsetVerified) throw new InvalidOperationException("candidate field offset is unverified: " + field.Id);
            (int width, int fieldAlignment, int fieldStride, string kind) = FieldExtent(field, types);
            if (offset < 0 || width <= 0 || width > size - offset || fieldAlignment <= 0 || fieldStride <= 0)
                throw new InvalidOperationException("candidate field exceeds measured owner layout: " + field.Id);
            fields.Add(new CandidateField { Name = field.Name, Offset = offset, Width = width, Alignment = fieldAlignment, Stride = fieldStride, Kind = kind });
        }
        if (fields.Count == 0) throw new InvalidOperationException("candidate layout has no verified fields: " + owner.Id);
        byte[] digest = SHA256.HashData(Encoding.UTF8.GetBytes(owner.Id + "|" + size + "|" + alignment + "|" + stride));
        ulong schema = BinaryPrimitives.ReadUInt64LittleEndian(digest);
        return new CandidateLayout { OwnerId = owner.Id, SchemaId = schema, PointeeSize = size, PointeeAlignment = alignment, Stride = stride, Fields = fields };
    }

    private static CandidateLayout BuildSourceLayout(TypeRecord owner, IReadOnlyDictionary<string, TypeRecord> types, IReadOnlyList<MemberRecord> allMembers)
    {
        if (owner.DeclaredSize is not int size || size <= 0 || owner.LayoutKind != "explicit")
            throw new InvalidOperationException("presence candidate lacks source explicit extent: " + owner.Id);
        List<MemberRecord> sourceFields = allMembers
            .Where(field => field.ContainingTypeId == owner.Id && field.Kind == "Field" && !field.IsStatic && field.ConstantValue is null)
            .OrderBy(field => field.FieldOffset)
            .ThenBy(field => field.Id, StringComparer.Ordinal)
            .ToList();
        if (sourceFields.Count == 0) throw new InvalidOperationException("presence source layout has no fields: " + owner.Id);
        List<CandidateField> fields = [];
        for (int index = 0; index < sourceFields.Count; index++)
        {
            MemberRecord field = sourceFields[index];
            if (field.FieldOffset is not int offset || !field.FieldOffsetVerified || offset < 0 || offset >= size)
                throw new InvalidOperationException("presence source field offset is unverified: " + field.Id);
            int nextOffset = sourceFields
                .Skip(index + 1)
                .Select(candidate => candidate.FieldOffset)
                .Where(candidateOffset => candidateOffset is int value && value > offset)
                .Select(candidateOffset => candidateOffset!.Value)
                .DefaultIfEmpty(size)
                .First();
            if (nextOffset <= offset || nextOffset > size) throw new InvalidOperationException("presence source field span is invalid: " + field.Id);
            fields.Add(new CandidateField { Name = field.Name, Offset = offset, Width = nextOffset - offset, Alignment = 1, Stride = 1, Kind = "bytes" });
        }
        byte[] digest = SHA256.HashData(Encoding.UTF8.GetBytes(owner.Id + "|source|" + size));
        ulong schema = BinaryPrimitives.ReadUInt64LittleEndian(digest);
        return new CandidateLayout { OwnerId = owner.Id, SchemaId = schema, PointeeSize = size, PointeeAlignment = 1, Stride = size, Fields = fields };
    }

    private static (int Width, int Alignment, int Stride, string Kind) FieldExtent(MemberRecord field, IReadOnlyDictionary<string, TypeRecord> types)
    {
        if (field.TypeShape.StartsWith("pointer(", StringComparison.Ordinal) || field.TypeShape.StartsWith("function-pointer(", StringComparison.Ordinal) || field.IsPointer) return (8, 8, 8, "pointer");
        string primitive = Primitive(field.Type, types);
        int width = primitive switch { "bool" or "byte" or "sbyte" => 1, "short" or "ushort" => 2, "int" or "uint" or "float" => 4, "long" or "ulong" or "double" or "nint" or "nuint" or "IntPtr" => 8, _ => 0 };
        string kind = primitive is "float" or "double" ? "float" : width > 0 ? "integer" : "aggregate";
        if (width == 0)
        {
            TypeRecord nested = types.Values.FirstOrDefault(type => Normalize(type.Signature) == Normalize(field.Type)) ?? throw new InvalidOperationException("candidate field type is unresolved: " + field.Id);
            width = nested.EffectiveSize ?? throw new InvalidOperationException("candidate field aggregate size is unavailable: " + field.Id);
            int nestedAlignment = nested.Alignment ?? throw new InvalidOperationException("candidate field aggregate alignment is unavailable: " + field.Id);
            int nestedStride = nested.EffectiveStride ?? throw new InvalidOperationException("candidate field aggregate stride is unavailable: " + field.Id);
            if (field.FixedLength is int length && (length <= 0 || !nested.Attributes.Contains($"System.Runtime.CompilerServices.InlineArrayAttribute({length})", StringComparer.Ordinal)))
                throw new InvalidOperationException("candidate fixed-array field lacks matching inline-array evidence: " + field.Id);
            // The measured closed InlineArray type already contains every
            // element. FixedLength describes that storage; it does not repeat it.
            return (width, nestedAlignment, nestedStride, field.FixedLength is not null ? "bytes" : kind);
        }
        int elementWidth = width;
        if (field.FixedLength is <= 0) throw new InvalidOperationException("candidate fixed-array length is invalid: " + field.Id);
        if (field.FixedLength is int fixedLength) width = checked(width * fixedLength);
        return (width, Math.Min(elementWidth, 8), elementWidth, kind);
    }

    internal static void RunRegressionTests()
    {
        string destination = Path.Combine(Path.GetTempPath(), "candidate-destination-" + Guid.NewGuid().ToString("N"));
        ValidateDestination(destination, Path.Combine(destination, "rust"));
        void RejectDestination(string output, string rust)
        {
            try { ValidateDestination(output, rust); }
            catch (InvalidOperationException) { return; }
            throw new InvalidOperationException("candidate destination isolation regression was not rejected");
        }
        RejectDestination(destination, Path.Combine(destination, "outside"));
        RejectDestination(Path.Combine(destination, "andromeda-ffxiv-api"), Path.Combine(destination, "andromeda-ffxiv-api", "rust"));
        RejectDestination(Path.Combine(destination, ".slim", "clonedeps", "source"), Path.Combine(destination, ".slim", "clonedeps", "source", "rust"));
        if (!OperatingSystem.IsWindows())
        {
            Directory.CreateDirectory(destination);
            try
            {
                Directory.CreateSymbolicLink(Path.Combine(destination, "linked"), destination);
                RejectDestination(Path.Combine(destination, "linked"), Path.Combine(destination, "linked", "rust"));
            }
            finally { Directory.Delete(destination, recursive: true); }
        }
        TypeRecord owner = new() { Id = "T:candidate-array-owner", Signature = "global::CandidateArrayOwner", EffectiveSize = 528, EffectiveStride = 528, Alignment = 8 };
        TypeRecord array = new() { Id = "T:candidate-array", Signature = "global::FixedSizeArray260<char>", Kind = "struct", IsGenericInstance = true, EffectiveSize = 520, EffectiveStride = 520, Alignment = 1, Attributes = ["System.Runtime.CompilerServices.InlineArrayAttribute(260)"] };
        MemberRecord field = new() { Id = "F:candidate-array-owner.Path", Name = "Path", Kind = "Field", ContainingTypeId = owner.Id, Type = array.Signature, TypeShape = array.Signature, FieldOffset = 8, FieldOffsetVerified = true, FixedLength = 260 };
        var types = new Dictionary<string, TypeRecord>(StringComparer.Ordinal) { [owner.Id] = owner, [array.Id] = array };
        CandidateLayout actual = BuildLayout(owner, types, [field]);
        CandidateRoute staticRoute = BuildRoute(new MemberRecord { Id = "M:candidate-array-owner.Instance", BindingKind = "static-address", BindingAddress = "48 ??", StaticIndirection = true }, actual);
        if (staticRoute.StaticLength != 528 || !RustRoute(staticRoute).Contains("length: 528u64", StringComparison.Ordinal))
            throw new InvalidOperationException("candidate static span regression: validate the returned object, not only its pointer slot");
        CandidateField path = actual.Fields.Single();
        if (path.Offset != 8 || path.Width != 520 || path.Alignment != 1 || path.Stride != 520 || path.Kind != "bytes")
            throw new InvalidOperationException("candidate inline-array regression: complete measured storage must be counted once");
        TypeRecord tooSmall = new() { Id = owner.Id, Signature = owner.Signature, EffectiveSize = 527, EffectiveStride = 527, Alignment = 8 };
        bool rejected = false;
        try { BuildLayout(tooSmall, types, [field]); }
        catch (InvalidOperationException error) when (error.Message.StartsWith("candidate field exceeds measured owner layout:", StringComparison.Ordinal)) { rejected = true; }
        if (!rejected) throw new InvalidOperationException("candidate out-of-bounds field regression was not rejected");
        array.Attributes.Clear();
        rejected = false;
        try { BuildLayout(owner, types, [field]); }
        catch (InvalidOperationException error) when (error.Message.StartsWith("candidate fixed-array field lacks matching inline-array evidence:", StringComparison.Ordinal)) { rejected = true; }
        if (!rejected) throw new InvalidOperationException("candidate missing inline-array evidence regression was not rejected");

        TypeRecord sourceOwner = new()
        {
            Id = "T:candidate-source-owner",
            Signature = "global::CandidateSourceOwner",
            LayoutKind = "explicit",
            DeclaredSize = 65536
        };
        MemberRecord mainGroup = new()
        {
            Id = "F:candidate-source-owner.MainGroup",
            Name = "MainGroup",
            Kind = "Field",
            ContainingTypeId = sourceOwner.Id,
            FieldOffset = 32,
            FieldOffsetVerified = true
        };
        MemberRecord replayGroup = new()
        {
            Id = "F:candidate-source-owner.ReplayGroup",
            Name = "ReplayGroup",
            Kind = "Field",
            ContainingTypeId = sourceOwner.Id,
            FieldOffset = 32784,
            FieldOffsetVerified = true
        };
        CandidateLayout source = BuildSourceLayout(sourceOwner, new Dictionary<string, TypeRecord>(), [mainGroup, replayGroup]);
        CandidateField sourceMainGroup = source.Fields.Single(candidate => candidate.Name == "MainGroup");
        CandidateField sourceReplayGroup = source.Fields.Single(candidate => candidate.Name == "ReplayGroup");
        if (sourceMainGroup.Offset != 32 || sourceMainGroup.Width != 32752 || sourceReplayGroup.Offset != 32784 || sourceReplayGroup.Width != 32752)
            throw new InvalidOperationException("candidate source-layout next-offset mutation regression: MainGroup must end at ReplayGroup");
    }

    private static CandidateRoute BuildRoute(MemberRecord member, CandidateLayout layout)
    {
        string? address = member.BindingAddress;
        if (member.BindingKind != "virtual" && string.IsNullOrWhiteSpace(address)) throw new InvalidOperationException("candidate route signature is missing: " + member.Id);
        (byte[] bytes, byte[] mask) = address is null ? ([], []) : ParseSignature(address);
        return new CandidateRoute
        {
            BindingKind = member.BindingKind,
            BindingAddress = address,
            Bytes = bytes,
            Mask = mask,
            VtableSlot = member.VtableSlot,
            StaticIndirection = member.StaticIndirection,
            RelativeFollowOffsets = member.RelativeFollowOffsets.ToArray(),
            AutoRelativeFollow = member.AutoRelativeFollow,
            StaticLength = member.BindingKind == "static-address" ? checked((ulong)layout.PointeeSize) : 0,
            Domain = "MainExecutable",
            ReceiverAdjustment = 0
        };
    }

    private static (byte[] Bytes, byte[] Mask) ParseSignature(string signature)
    {
        string[] tokens = signature.Split(' ', StringSplitOptions.RemoveEmptyEntries);
        if (tokens.Length == 0) throw new InvalidOperationException("empty candidate signature");
        byte[] bytes = new byte[tokens.Length]; byte[] mask = new byte[tokens.Length];
        for (int index = 0; index < tokens.Length; index++)
        {
            if (tokens[index] == "??") { mask[index] = 0; continue; }
            if (!byte.TryParse(tokens[index], System.Globalization.NumberStyles.HexNumber, null, out bytes[index])) throw new InvalidOperationException("malformed candidate signature token: " + tokens[index]);
            mask[index] = 0xff;
        }
        return (bytes, mask);
    }

    private static AbiCarrier Carrier(string display, string shape, IReadOnlyDictionary<string, TypeRecord> types, bool witnessedLogInfo = false)
    {
        if (shape.StartsWith("pointer(", StringComparison.Ordinal) || shape.StartsWith("function-pointer(", StringComparison.Ordinal) || display.EndsWith('*')) return new("pointer", 8, null);
        if (display is "void" or "System.Void") return new("void", null, null);
        if (witnessedLogInfo && Normalize(display) == CandidateChatSelection.LogInfoSignature.Replace("global::", "", StringComparison.Ordinal)) return new("integer", 16, null);
        if (display is "bool" or "System.Boolean" or "byte" or "System.Byte" or "sbyte" or "System.SByte") return new("integer", 8, null);
        if (display is "short" or "System.Int16" or "ushort" or "System.UInt16") return new("integer", 16, null);
        if (display is "int" or "System.Int32" or "uint" or "System.UInt32") return new("integer", 32, null);
        if (display is "long" or "System.Int64" or "ulong" or "System.UInt64" or "nint" or "nuint") return new("integer", 64, null);
        if (types.Values.FirstOrDefault(type => Normalize(type.Signature) == Normalize(display)) is TypeRecord enumType && enumType.Kind == "enum") return Carrier(enumType.EnumUnderlyingType, enumType.EnumUnderlyingType, types);
        throw new InvalidOperationException("candidate ABI carrier is not independently known: " + display + " / " + shape);
    }

    private static bool IsWitnessedLogInfo(IReadOnlyDictionary<string, TypeRecord> types, IReadOnlyList<MemberRecord> members)
    {
        if (!types.TryGetValue(CandidateChatSelection.LogInfoTypeId, out TypeRecord? type) || type.Signature != CandidateChatSelection.LogInfoSignature || type.Origin != "source" || type.Kind != "struct" || type.LayoutKind != "explicit" || type.SourceSha256 != CandidateChatSelection.PinnedSourceHash)
            return false;
        if (type.DeclaredSize != 2 || type.EffectiveSize != 2 || type.EffectiveStride != 2 || type.Alignment != 2 ||
            string.IsNullOrWhiteSpace(type.LayoutSizeEvidence) || string.IsNullOrWhiteSpace(type.LayoutStrideEvidence) || string.IsNullOrWhiteSpace(type.LayoutAlignmentEvidence) ||
            type.LayoutSizeFailure.Length != 0 || type.LayoutStrideFailure.Length != 0 || type.LayoutAlignmentFailure.Length != 0 || type.LayoutFieldOffsetFailures.Count != 0 || type.BaseTypes.Count != 0 || type.Inheritance.Count != 0)
            return false;
        List<MemberRecord> storage = members.Where(member => member.ContainingTypeId == type.Id && member.Kind == "Field" && !member.IsStatic && member.ConstantValue is null).ToList();
        return storage.Count == 1 && storage[0].Name == "Value" && storage[0].Type == "ushort" && storage[0].TypeShape == "ushort" && storage[0].FieldOffset == 0 && storage[0].FieldOffsetVerified;
    }

    private static string Primitive(string display, IReadOnlyDictionary<string, TypeRecord> types)
    {
        if (display is "bool" or "System.Boolean" or "byte" or "System.Byte" or "sbyte" or "System.SByte") return "bool";
        if (display is "short" or "System.Int16" or "ushort" or "System.UInt16") return "short";
        if (display is "int" or "System.Int32" or "uint" or "System.UInt32") return "int";
        if (display is "long" or "System.Int64" or "ulong" or "System.UInt64" or "nint" or "nuint") return "long";
        if (display is "float" or "System.Single") return "float";
        if (display is "double" or "System.Double") return "double";
        if (types.Values.FirstOrDefault(type => Normalize(type.Signature) == Normalize(display)) is TypeRecord enumType && enumType.Kind == "enum") return enumType.EnumUnderlyingType;
        return "";
    }

    private static string Normalize(string value) => value.Replace("global::", "", StringComparison.Ordinal);
    private static string ContractHash(string id, bool receiver, string hiddenReturn, IReadOnlyList<AbiCarrier> arguments, AbiCarrier result)
    {
        StringBuilder canonical = new("win64|"); canonical.Append(id).Append('|').Append(receiver ? "receiver" : "static").Append('|').Append(hiddenReturn);
        foreach (AbiCarrier argument in arguments) canonical.Append("|arg:").Append(argument.Kind).Append(':').Append(argument.Width).Append(':').Append(argument.Alignment);
        canonical.Append("|result:").Append(result.Kind).Append(':').Append(result.Width).Append(':').Append(result.Alignment);
        return Sha256Text(canonical.ToString());
    }

    private static HashSet<string> ReadFrozenIds(string path)
    {
        using JsonDocument document = JsonDocument.Parse(File.ReadAllText(path));
        return document.RootElement.GetProperty("entries").EnumerateArray().Select(entry => entry.GetProperty("logicalId").GetString() ?? "").ToHashSet(StringComparer.Ordinal);
    }

    private static string EmitRustMetadata(IReadOnlyList<CandidateBindingRecord> records)
    {
        StringBuilder b = new("//! Isolated additive candidate metadata; never registered by the frozen profile.\n#![allow(non_camel_case_types, non_upper_case_globals, dead_code)]\n\n");
        b.AppendLine("use crate::native::support::{AbiContract, Binding, BindingEntry, BindingId, BindingKind, BindingRoute, BindingSpec, CallingConvention, DirectRoute, FieldContract, FieldKind, HiddenReturn, LayoutContract, ReceiverPlacement, RelativeFollow, Signature, StaticIndirection, StaticRoute, TargetDomain, ValueCarrier, VirtualRoute};\n");
        foreach (CandidateBindingRecord record in records)
        {
            string suffix = record.Marker["Binding_".Length..];
            b.AppendLine($"pub struct {record.Marker};");
            b.AppendLine($"pub const ID_{suffix}: BindingId = BindingId::new(\"{RustEscape(record.Namespace)}\", \"{RustEscape(record.TypeName)}\", \"{RustEscape(record.MemberName)}\", \"{RustEscape(record.Overload)}\");");
            b.AppendLine($"pub const ABI_{suffix}: AbiContract = AbiContract::new(CallingConvention::Win64, ReceiverPlacement::{RustReceiver(record.Abi.Receiver)}, HiddenReturn::{RustHidden(record.Abi.HiddenReturn)}, &{RustCarriers(record.Abi.Arguments)}, {RustCarrier(record.Abi.Result)}).with_callbacks(&[]).with_compiled_contract_hash({RustHash(record.Abi.CompiledContractHash)});");
            b.AppendLine($"pub static LAYOUT_{suffix}: LayoutContract = LayoutContract::new({record.Layout.SchemaId}u64, {record.Layout.PointeeSize}u32, {record.Layout.PointeeAlignment}u32, {record.Layout.Stride}u32).with_fields(&{RustFields(record.Layout.Fields)});");
            b.AppendLine($"pub const SPEC_{suffix}: BindingSpec = BindingSpec::new(ID_{suffix}, BindingKind::{RustBindingKind(record.BindingKind)}, ABI_{suffix}, LAYOUT_{suffix});");
            b.AppendLine($"impl Binding for {record.Marker} {{ const SPEC: BindingSpec = SPEC_{suffix}; }}");
            b.AppendLine($"pub static ENTRY_{suffix}: BindingEntry = BindingEntry::new(ID_{suffix}, ABI_{suffix}, LAYOUT_{suffix}, {RustRoute(record.Route)});\n");
        }
        b.Append("pub static CANDIDATE_ENTRIES: &[BindingEntry] = &[");
        b.Append(string.Join(", ", records.Select(record => "ENTRY_" + record.Marker["Binding_".Length..]))); b.AppendLine("];\n");
        return b.ToString();
    }

    private static string RustRoute(CandidateRoute route)
    {
        if (route.BindingKind == "virtual") return $"BindingRoute::Virtual(VirtualRoute {{ module_id: 0x4646_585f_4d41_494e, slot: {route.VtableSlot}u32, receiver_adjustment: {route.ReceiverAdjustment}i64, domain: TargetDomain::MainExecutable }})";
        string signature = $"Signature::new(&{RustBytes(route.Bytes)}, &{RustBytes(route.Mask)})";
        if (route.AutoRelativeFollow) signature += ".with_follow(RelativeFollow::Auto)";
        else if (route.RelativeFollowOffsets.Count != 0) signature += ".with_follow(RelativeFollow::Explicit { offsets: &[" + string.Join(", ", route.RelativeFollowOffsets.Select(value => value + "u16")) + "] })";
        if (route.BindingKind == "static-address") return $"BindingRoute::Static(StaticRoute {{ module_id: 0x4646_585f_4d41_494e, signature: {signature}, indirection: StaticIndirection::{(route.StaticIndirection == true ? "Pointer" : "Address")}, length: {route.StaticLength}u64 }})";
        return $"BindingRoute::Direct(DirectRoute {{ module_id: 0x4646_585f_4d41_494e, signature: {signature}, domain: TargetDomain::MainExecutable }})";
    }

    private static string RustFields(IReadOnlyList<CandidateField> fields) => "[" + string.Join(", ", fields.Select(field => $"FieldContract::new({field.Offset}u32, {field.Width}u32, {field.Alignment}u32, {field.Stride}u32, FieldKind::{field.Kind switch { "pointer" => "Pointer", "float" => "Float", "integer" => "Integer", "bytes" => "Bytes", _ => "Aggregate" }} )")) + "]";
    private static string RustCarriers(IReadOnlyList<AbiCarrier> carriers) => "[" + string.Join(", ", carriers.Select(RustCarrier)) + "]";
    private static string RustCarrier(AbiCarrier carrier) => carrier.Kind switch { "void" => "ValueCarrier::Void", "pointer" => "ValueCarrier::Pointer", "integer" => $"ValueCarrier::Integer({carrier.Width})", "float" => $"ValueCarrier::Float({carrier.Width})", _ => $"ValueCarrier::Aggregate {{ size: {carrier.Width}, align: {carrier.Alignment} }}" };
    private static string RustHash(string hash) => "[" + string.Join(", ", Enumerable.Range(0, 32).Select(index => "0x" + hash.Substring(index * 2, 2))) + "]";
    private static string RustBytes(IReadOnlyList<byte> bytes) => "[" + string.Join(", ", bytes.Select(value => "0x" + value.ToString("x2"))) + "]";
    private static string RustReceiver(string value) => value == "none" ? "None" : "FirstArgument";
    private static string RustHidden(string value) => value == "sret-second" ? "SretSecond" : value == "member-this-first" ? "MemberThisFirst" : "None";
    private static string RustBindingKind(string value) => value switch { "virtual" => "Virtual", "static-address" => "Static", _ => "Direct" };
    private static string RustEscape(string value) => value.Replace("\\", "\\\\", StringComparison.Ordinal).Replace("\"", "\\\"", StringComparison.Ordinal);
    private static string Sha256(string path) { using FileStream stream = File.OpenRead(path); return Convert.ToHexString(SHA256.HashData(stream)).ToLowerInvariant(); }
    private static string Sha256Text(string value) => Convert.ToHexString(SHA256.HashData(Encoding.UTF8.GetBytes(value))).ToLowerInvariant();
    private static string HashDirectory(string path) { if (!Directory.Exists(path)) throw new DirectoryNotFoundException(path); StringBuilder value = new(); foreach (string file in Directory.GetFiles(path, "*.rs", SearchOption.AllDirectories).OrderBy(static file => file, StringComparer.Ordinal)) value.Append(Path.GetRelativePath(path, file)).Append(':').Append(Sha256(file)).Append('\n'); return Sha256Text(value.ToString()); }

    private sealed class CandidateSelection { public int SchemaVersion { get; init; } public string Discriminator { get; init; } = ""; public string Purpose { get; init; } = ""; public List<string> SelectedIds { get; init; } = []; }
}

internal sealed class CandidateEmissionResult
{
    public CandidateEmissionResult(string output, IReadOnlyList<CandidateBindingRecord> records, CandidateManifest manifest) { Output = output; Records = records; Manifest = manifest; }
    public string Output { get; }
    public IReadOnlyList<CandidateBindingRecord> Records { get; }
    public CandidateManifest Manifest { get; }
}

internal sealed class CandidateBindingRecord
{
    public string Id { get; init; } = ""; public string Marker { get; init; } = ""; public string BindingKind { get; init; } = ""; public string Namespace { get; init; } = ""; public string TypeName { get; init; } = ""; public string MemberName { get; init; } = ""; public string Overload { get; init; } = ""; public string OwnerId { get; init; } = ""; public string OwnerRustPath { get; init; } = ""; public CandidateAbi Abi { get; init; } = new(); public CandidateLayout Layout { get; init; } = new(); public CandidateRoute Route { get; init; } = new(); public CandidateSpec Spec { get; init; } = new(); public CandidateSource Source { get; init; } = new(); public string CoverageStatus { get; init; } = "";
}
internal sealed class CandidateManifest { public int SchemaVersion { get; init; } public string Discriminator { get; init; } = ""; public string IrSha256 { get; init; } = ""; public string CoverageSha256 { get; init; } = ""; public string SelectionSha256 { get; init; } = ""; public string BaselineRoutingSha256 { get; init; } = ""; public string BaselineSemanticSha256 { get; init; } = ""; public string BaselineMetadataSha256 { get; init; } = ""; public string[] SelectedIds { get; init; } = []; public int ExcludedIncidentalCallableCount { get; init; } public IReadOnlyList<CandidateBindingRecord> Records { get; init; } = []; }
internal sealed class CandidateSpec { public string Id { get; init; } = ""; public string Marker { get; init; } = ""; public string BindingKind { get; init; } = ""; public CandidateAbi Abi { get; init; } = new(); public CandidateLayout Layout { get; init; } = new(); public CandidateRoute Route { get; init; } = new(); }
internal sealed class CandidateAbi { public string Convention { get; init; } = ""; public string Receiver { get; init; } = ""; public string HiddenReturn { get; init; } = ""; public IReadOnlyList<AbiCarrier> Arguments { get; init; } = []; public AbiCarrier Result { get; init; } = new(); public string CompiledContractHash { get; init; } = ""; }
internal sealed class AbiCarrier { public AbiCarrier() { } public AbiCarrier(string kind, int? width, int? alignment) { Kind = kind; Width = width; Alignment = alignment; } public string Kind { get; init; } = ""; public int? Width { get; init; } public int? Alignment { get; init; } }
internal sealed class CandidateLayout { public string OwnerId { get; init; } = ""; public ulong SchemaId { get; init; } public int PointeeSize { get; init; } public int PointeeAlignment { get; init; } public int Stride { get; init; } public IReadOnlyList<CandidateField> Fields { get; init; } = []; }
internal sealed class CandidateField { public string Name { get; init; } = ""; public int Offset { get; init; } public int Width { get; init; } public int Alignment { get; init; } public int Stride { get; init; } public string Kind { get; init; } = ""; }
internal sealed class CandidateRoute { public string BindingKind { get; init; } = ""; public string? BindingAddress { get; init; } public byte[] Bytes { get; init; } = []; public byte[] Mask { get; init; } = []; public int? VtableSlot { get; init; } public bool? StaticIndirection { get; init; } public IReadOnlyList<int> RelativeFollowOffsets { get; init; } = []; public bool AutoRelativeFollow { get; init; } public ulong StaticLength { get; init; } public string Domain { get; init; } = ""; public int ReceiverAdjustment { get; init; } }
internal sealed class CandidateSource { public string Path { get; init; } = ""; public int Line { get; init; } public string Sha256 { get; init; } = ""; }
