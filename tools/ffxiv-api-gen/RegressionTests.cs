using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using System.Text.Json;

namespace Andromeda.FfxivApiGen;

internal static class RegressionTests
{
    public static void Run(bool includeCachedIntegration = false)
    {
        RustCheckConfiguration();
        SourceDefaultConstructorRegressionTests.Run();
        var globalCompilation = CSharpCompilation.Create("global-layout-name",
            syntaxTrees: [CSharpSyntaxTree.ParseText("struct GlobalLayoutFixture { public int Value; }")]);
        var globalType = globalCompilation.Assembly.GlobalNamespace.GetTypeMembers("GlobalLayoutFixture").Single();
        Check(LayoutOracle.MetadataName(globalType) == "GlobalLayoutFixture", "global namespace metadata identity");
        var owner = new TypeRecord { Id = "T:Owner", Name = "Owner", Namespace = "FFXIVClientStructs.FFXIV.Client.Test", Signature = "global::Owner", Kind = "struct", Classification = "native-source", LayoutKind = "explicit", EffectiveSize = 8, Alignment = 8 };
        var types = new Dictionary<string, RustTypeInfo>(StringComparer.Ordinal)
        {
            [owner.Signature] = new RustTypeInfo { Record = owner, Domain = "client", ModulePath = "test", Name = "Owner", RustPath = "crate::native::client::test::Owner", Classification = "native-source" }
        };
        var functionPointer = new MemberRecord { Id = "F:Owner.Callback", ContainingTypeId = owner.Id, Name = "Callback", Kind = "Field", Type = "delegate* unmanaged<void>", TypeShape = "function-pointer(Unmanaged;)->void", FieldOffset = 0, FieldOffsetVerified = true };
        Check(RustLowering.TryField(functionPointer, types, owner, out string lowered, out _), "function-pointer field lowering");
        Check(lowered == "u64", "function-pointer field storage is u64");
        Check(RustLowering.TryQualifiedType("delegate* unmanaged<global::Owner*, void>", "function-pointer(Unmanaged;None:pointer(global::Owner))->void", types, owner, true, out string functionAbi, out string functionAbiReason), "function-pointer ABI lowering: " + functionAbiReason);
        Check(functionAbi.Contains("extern \"win64\"", StringComparison.Ordinal) && functionAbi.Contains("*mut crate::native::client::test::Owner", StringComparison.Ordinal), "typed Win64 callback projection");
        Check(RustLowering.Primitive("ushort") == "u16", "ushort lowering");
        Check(RustLowering.TryQualifiedType("global::System.Void*", "pointer(global::System.Void)", types, owner, false, out string voidPointer, out _), "void pointer lowering");
        Check(voidPointer == "*mut core::ffi::c_void", "void pointer shape");

        TypeRecord left = SyntheticType("T:Left", "Left", "global::Left", "struct");
        TypeRecord right = SyntheticType("T:Right", "Right", "global::Right", "struct");
        left.DependencyEdges = [new DependencyEdgeRecord { Kind = "by-value", TargetId = right.Id, TypeDisplay = right.Signature }];
        right.DependencyEdges = [new DependencyEdgeRecord { Kind = "by-value", TargetId = left.Id, TypeDisplay = left.Signature }];
        var cycleIr = new IrDocument { Types = [left, right], Members = [] };
        string cycleOutput = Path.Combine(Path.GetTempPath(), "andromeda-ffxiv-api-regression-cycle");
        if (Directory.Exists(cycleOutput)) Directory.Delete(cycleOutput, recursive: true);
        CoverageDocument cycleCoverage = RustEmitter.Emit(cycleIr, cycleOutput).Coverage;
        Check(cycleCoverage.Types.Count(record => record.Reason.Contains("by-value-dependency-cycle", StringComparison.Ordinal)) == 2, "by-value cycle rejection");

        TypeRecord enumType = new() { Id = "T:Mode", Name = "Mode", Namespace = owner.Namespace, Signature = "global::Mode", Kind = "enum", Classification = "native-source", EnumUnderlyingType = "ushort" };
        MemberRecord enumConstant = new() { Id = "F:Mode.Value", ContainingTypeId = enumType.Id, Name = "Value", Kind = "Field", Type = "ushort", TypeShape = "ushort", ConstantValue = "7", IsStatic = true };
        string enumOutput = Path.Combine(Path.GetTempPath(), "andromeda-ffxiv-api-regression-enum");
        if (Directory.Exists(enumOutput)) Directory.Delete(enumOutput, recursive: true);
        CoverageDocument enumCoverage = RustEmitter.Emit(new IrDocument { Types = [enumType], Members = [enumConstant] }, enumOutput).Coverage;
        Check(enumCoverage.Members.Single().Status == "emitted-constant", "enum constant coverage");
        Check(Directory.GetFiles(enumOutput, "*.rs", SearchOption.AllDirectories).Any(file => File.ReadAllText(file).Contains("pub const VALUE", StringComparison.Ordinal) && File.ReadAllText(file).Contains("source-name: Value", StringComparison.Ordinal)), "enum constant impl emission");

        TypeRecord outer = new() { Id = "T:Outer", Name = "Outer", Namespace = owner.Namespace, Signature = "global::Outer", Kind = "struct", Classification = "native-source", LayoutKind = "explicit", EffectiveSize = 8, Alignment = 8, SourcePath = "FFXIVClientStructs/FFXIV/Client/Test/Outer.cs" };
        TypeRecord nested = new() { Id = "T:Outer.Inner", Name = "Inner", Namespace = owner.Namespace, ContainingType = "Outer", Signature = "global::Outer.Inner", Kind = "struct", Classification = "native-source", LayoutKind = "explicit", EffectiveSize = 8, Alignment = 8, SourcePath = outer.SourcePath };
        MemberRecord nativeConstant = new() { Id = "F:Outer.NativeConstant", ContainingTypeId = outer.Id, Name = "NativeConstant", Kind = "Field", Type = "int", TypeShape = "int", ConstantValue = "9", IsStatic = true };
        MemberRecord nativeStatic = new() { Id = "F:Outer.NativeStatic", ContainingTypeId = outer.Id, Name = "NativeStatic", Kind = "Field", Type = "int", TypeShape = "int", IsStatic = true };
        string nestedOutput = Path.Combine(Path.GetTempPath(), "andromeda-ffxiv-api-regression-nested");
        if (Directory.Exists(nestedOutput)) Directory.Delete(nestedOutput, recursive: true);
        CoverageDocument nestedCoverage = RustEmitter.Emit(new IrDocument { Types = [outer, nested], Members = [nativeConstant, nativeStatic] }, nestedOutput).Coverage;
        Check(nestedCoverage.Members.Single(member => member.Id == nativeConstant.Id).Status == "native-constant", "native constant coverage");
        Check(nestedCoverage.Members.Single(member => member.Id == nativeStatic.Id).Status == "native-static", "native static coverage");
        Check(Directory.GetFiles(nestedOutput, "*.rs", SearchOption.AllDirectories).Any(file => file.Contains("outer_members", StringComparison.Ordinal)), "nested type module path");

        TypeRecord generic = new() { Id = "T:Box`1", Name = "Box", Namespace = owner.Namespace, Signature = "global::Box<T>", GenericArity = 1, Kind = "struct", Classification = "native-source", LayoutKind = "sequential" };
        var genericIr = new IrDocument
        {
            Types = [generic],
            Members = [],
            ClosedGenericLayouts = [new ClosedGenericLayoutRecord { TypeDisplay = "global::Box<long>", Size = 8, Stride = 8, Alignment = 8, LayoutKind = "sequential", Evidence = "regression-witness" }]
        };
        string genericOutput = Path.Combine(Path.GetTempPath(), "andromeda-ffxiv-api-regression-generic");
        if (Directory.Exists(genericOutput)) Directory.Delete(genericOutput, recursive: true);
        CoverageDocument genericCoverage = RustEmitter.Emit(genericIr, genericOutput).Coverage;
        Check(genericCoverage.ClosedGenericLayouts.Count == 1, "closed generic witness preservation");
        Check(genericCoverage.Types.Single().Reason == "generic-layout-not-observed", "open generic layout blocker");

        GenericWitnessExtraction();
        GenericEmission();
        FrameworkAndLayoutRepresentations();
        RequiredRouteEmission();
        SourceAliasNamingFixture();
        AddressProjectionFixture();
        LegacyDescriptorClassification();
        ExternalSupportFormattingIsolation();
        DescriptorArrayTransportFixture();
        SourceExplicitLayoutViewFixture();
        CandidatePrintMessageLogInfoFixture();
        CandidatePrintMessageWitnessNegativeFixture();
        if (includeCachedIntegration) LegacySelectionCliFixture();
        SourcePlanningIndexFixture();
        DelegateMappingIndexFixture();
        InheritedBaseStorageFixture();
        PinnedCallbackCompatibilityFixture();
        SourceAliasRegressionTests.Run();
        SourceConstantRegressionTests.Run();
        SourceValueMathRegressionTests.Run();
        CandidateBindingMetadataEmitter.RunRegressionTests();
        CApiEmitter.RunRegressionTests();
        ReadableBindings.RunRegressionTests();
        HookBindingEmitter.RunRegressionTests();
    }

    private static void RustCheckConfiguration()
    {
        string root = Path.GetFullPath(Path.Combine(Path.GetTempPath(), "candidate check with spaces"));
        var psi = Program.CreateRustCheckStartInfo(root);
        Check(psi.FileName == "cargo" && psi.WorkingDirectory == root, "Rust check command and absolute working directory");
        Check(psi.ArgumentList.SequenceEqual(new[] { "check", "--tests", "--manifest-path", Path.Combine(root, "Cargo.toml"), "--target", "x86_64-pc-windows-gnu", "--offline" }), "Rust check retains Windows test-target layout assertions and a single manifest argument offline");
        Check(psi.Environment["CARGO_INCREMENTAL"] == "0", "generated candidate check disables incremental bookkeeping");
        Check(psi.RedirectStandardOutput && psi.RedirectStandardError && !psi.UseShellExecute, "Rust check captures diagnostics without a shell");
    }

    private static void SourcePlanningIndexFixture()
    {
        RustTypeInfo target = IndexType("T:index-target", "Payload", "crate::index::Payload");
        RustTypeInfo viewCollision = IndexType("T:index-view-collision", "PayloadView", "crate::index::PayloadView");
        RustTypeInfo bytesCollision = IndexType("T:index-bytes-collision", "PayloadBytes", "crate::index::PayloadBytes");
        RustTypeInfo unconditionalLater = IndexType("T:index-unconditional-later", "Later", "crate::index::PayloadSourceLayout");
        RustTypeInfo duplicatePathFirst = IndexType("T:index-path-first", "PathFirst", "crate::index::Duplicate");
        RustTypeInfo duplicatePathLast = IndexType("T:index-path-last", "PathLast", "crate::index::Duplicate");
        var types = new Dictionary<string, RustTypeInfo>(StringComparer.Ordinal)
        {
            [target.Record.Signature] = target,
            [viewCollision.Record.Signature] = viewCollision,
            [bytesCollision.Record.Signature] = bytesCollision,
            [unconditionalLater.Record.Signature] = unconditionalLater,
            [duplicatePathFirst.Record.Signature] = duplicatePathFirst,
            [duplicatePathLast.Record.Signature] = duplicatePathLast
        };
        var index = new EmissionTypeIndex(types);
        Check(ReferenceEquals(index.FindRustPath(duplicatePathFirst.RustPath), duplicatePathFirst), "source index preserves first Rust path candidate");
        Check(index.FindRustPath("crate::index::Missing") is null, "source index missing Rust path fallback");
        Check(index.ViewTypeName(target) == ReferenceViewTypeName(target, types), "source index preserves source-view name collision");
        Check(index.TransportTypeName(target) == ReferenceTransportTypeName(target, types), "source index preserves transport-name collision");
        Check(index.TransportRustPath(target) == ReferenceTransportRustPath(target, types), "source index preserves transport path");
        Check(index.FindTransport("crate::index::Missing") is null, "source index missing transport fallback");
        Check(ReferenceEquals(index.FindTransport(index.TransportRustPath(target)), unconditionalLater), "source index preserves later unconditional winner while conditional is disabled");

        target.SourceLayoutView = true;
        target.Emitted = true;
        Check(ReferenceEquals(index.FindTransport(index.TransportRustPath(target)), target), "source index phase mutation promotes earlier conditional candidate");
        Check(index.TransportRustPath(target) == ReferenceTransportRustPath(target, types), "source index does not cache transport winner");
        target.SourceExtent = null;
        MemberRecord descriptorField = new() { Id = "F:index.Owner.Payload", ContainingTypeId = "T:index-owner", Name = "Payload", Kind = "Field", Type = target.RustPath, TypeShape = target.RustPath, Origin = "source" };
        Check(!DescriptorTransport.TryMapField(descriptorField, target.RustPath, index, out _, out _), "source index preserves unavailable extent rejection");
        target.SourceExtent = 8;
        Check(DescriptorTransport.TryMapField(descriptorField, target.RustPath, index, out string mapped, out int size) && mapped == index.TransportRustPath(target) && size == 8, "source index observes live extent mutation");

        MemberRecord overflowingArray = new() { Id = "F:index.Owner.Overflow", ContainingTypeId = "T:index-owner", Name = "Overflow", Kind = "Field", Type = "[" + target.RustPath + "; 2147483647]", TypeShape = "[" + target.RustPath + "; 2147483647]", Origin = "source" };
        Check(!DescriptorTransport.TryMapField(overflowingArray, overflowingArray.TypeShape, index, out _, out _), "source index preserves transport overflow rejection");
        var ordinary = new Dictionary<string, RustTypeInfo>(types, StringComparer.Ordinal);
        Check(SourceLayoutViews.ViewTypeName(target, ordinary) == SourceLayoutViews.ViewTypeName(target, index), "ordinary dictionary source-view fallback parity");
        Check(SourceLayoutViews.TransportRustPath(target, ordinary) == SourceLayoutViews.TransportRustPath(target, index), "ordinary dictionary transport fallback parity");
        Check(!ReferenceEquals(index.FindTransport(index.TransportRustPath(target)), unconditionalLater), "unconditional-first negative control rejects wrong winner");

        RustTypeInfo isolated = IndexType("T:index-isolated", "Payload", "crate::isolated::Payload");
        var isolatedTypes = new Dictionary<string, RustTypeInfo>(StringComparer.Ordinal) { [isolated.Record.Signature] = isolated };
        var isolatedIndex = new EmissionTypeIndex(isolatedTypes);
        Check(isolatedIndex.TransportTypeName(isolated) == "PayloadBytes" && index.TransportTypeName(target) == "PayloadSourceLayoutBytes", "separate emission name universes do not contaminate one another");
    }

    private static string ReferenceViewTypeName(RustTypeInfo info, IReadOnlyDictionary<string, RustTypeInfo> types)
        => types.Values.Any(candidate => candidate != info && candidate.Name == info.Name + "View") ? info.Name + "SourceLayoutView" : info.Name + "View";

    private static string ReferenceTransportTypeName(RustTypeInfo info, IReadOnlyDictionary<string, RustTypeInfo> types)
        => types.Values.Any(candidate => candidate != info && candidate.Name == info.Name + "Bytes") ? info.Name + "SourceLayoutBytes" : info.Name + "Bytes";

    private static string ReferenceTransportRustPath(RustTypeInfo info, IReadOnlyDictionary<string, RustTypeInfo> types)
    {
        int separator = info.RustPath.LastIndexOf("::", StringComparison.Ordinal);
        return separator < 0 ? ReferenceTransportTypeName(info, types) : info.RustPath[..(separator + 2)] + ReferenceTransportTypeName(info, types);
    }

    private static RustTypeInfo IndexType(string id, string name, string rustPath)
    {
        TypeRecord record = new() { Id = id, Name = name, Namespace = "FFXIVClientStructs.FFXIV.Client.Index", Signature = "global::Index." + id, Kind = "struct", Classification = "native-source", Origin = "source", LayoutKind = "explicit", EffectiveSize = 8, Alignment = 8 };
        return new RustTypeInfo { Record = record, Domain = "client", ModulePath = "index", Name = name, RustPath = rustPath, Classification = "native-source" };
    }

    private static void InheritedBaseStorageFixture()
    {
        const string ns = "FFXIVClientStructs.FFXIV.Client.Test.InheritedBaseStorage";
        const string baseSignature = "global::" + ns + ".Base";
        const string closedSignature = "global::" + ns + ".Closed<Element>";
        TypeRecord baseType = new()
        {
            Id = "T:inherited-base",
            Name = "Base",
            Namespace = ns,
            Signature = baseSignature,
            Kind = "struct",
            Classification = "native-source",
            Origin = "source",
            LayoutKind = "explicit",
            DeclaredSize = 8,
            EffectiveSize = 8,
            EffectiveStride = 8,
            Alignment = 8,
            SourcePath = "FFXIVClientStructs/FFXIV/Client/Test/InheritedBaseStorage.cs"
        };
        TypeRecord elementType = new()
        {
            Id = "T:inherited-element",
            Name = "Element",
            Namespace = ns,
            Signature = "global::" + ns + ".Element",
            Kind = "struct",
            Classification = "native-source",
            Origin = "source",
            LayoutKind = "explicit",
            DeclaredSize = 8,
            EffectiveSize = 8,
            EffectiveStride = 8,
            Alignment = 8,
            SourcePath = "FFXIVClientStructs/FFXIV/Client/Test/InheritedBaseStorage.cs"
        };
        TypeRecord closedType = new()
        {
            Id = "T:generic-instance:inherited-closed",
            Name = "Closed",
            Namespace = ns,
            Signature = closedSignature,
            Kind = "struct",
            Classification = "native-source",
            Origin = "generic-instance",
            IsGenericInstance = true,
            GenericDefinitionId = "T:inherited-open",
            GenericArguments = [elementType.Signature],
            LayoutKind = "explicit",
            DeclaredSize = 24,
            EffectiveSize = 24,
            EffectiveStride = 24,
            Alignment = 8,
            SourcePath = "FFXIVClientStructs/FFXIV/Client/Test/InheritedBaseStorage.cs"
        };
        MemberRecord BaseField(TypeRecord owner, string id, string name, string type, string shape, int offset) => new()
        {
            Id = id, ContainingTypeId = owner.Id, Name = name, Kind = "Field", Type = type, TypeShape = shape,
            FieldOffset = offset, FieldOffsetVerified = true, Origin = owner.Origin
        };
        var members = new List<MemberRecord>
        {
            BaseField(baseType, "F:inherited-base.VirtualTable", "VirtualTable", "void*", "pointer(void)", 0),
            BaseField(closedType, "F:inherited-closed.Base", "Base", baseSignature, baseSignature, 0),
            BaseField(closedType, "F:inherited-closed.Previous", "Previous", elementType.Signature + "*", "pointer(" + elementType.Signature + ")", 8),
            BaseField(closedType, "F:inherited-closed.Next", "Next", elementType.Signature + "*", "pointer(" + elementType.Signature + ")", 16)
        };
        string output = Path.Combine(Path.GetTempPath(), "andromeda-ffxiv-api-regression-inherited-base-storage");
        if (Directory.Exists(output)) Directory.Delete(output, recursive: true);
        EmissionResult result = RustEmitter.Emit(new IrDocument { Types = [baseType, elementType, closedType], Members = members }, output);
        string generated = string.Join("\n", Directory.GetFiles(result.RustRoot, "*.rs", SearchOption.AllDirectories).Select(File.ReadAllText));
        Check(generated.Contains("pub struct BaseBytes", StringComparison.Ordinal), "inherited base emits owned storage transport");
        Check(generated.Contains("pub base: crate::native::client::test::inherited_base_storage::BaseBytes", StringComparison.Ordinal), "inherited base field uses storage representation");
        Check(generated.Contains("pub struct Closed__ffxivclientstructs_ffxiv_client_test_inheritedbasestorage_element", StringComparison.Ordinal), "closed inherited representation emitted");
        Check(generated.Contains("assert!(size_of::<crate::native::client::test::inherited_base_storage::Closed__ffxivclientstructs_ffxiv_client_test_inheritedbasestorage_element>() == 24);", StringComparison.Ordinal), "size24 layout assertion retained");
        Check(generated.Contains("assert!(align_of::<crate::native::client::test::inherited_base_storage::Closed__ffxivclientstructs_ffxiv_client_test_inheritedbasestorage_element>() == 8);", StringComparison.Ordinal), "inherited layout alignment assertion retained");
        Check(result.Coverage.Types.Single(record => record.Id == closedType.Id).Status == "emitted", "closed inherited storage coverage emitted");

        TypeRecord missingBase = new()
        {
            Id = "T:generic-instance:inherited-missing-base",
            Name = "ClosedMissingBase",
            Namespace = ns,
            Signature = "global::" + ns + ".ClosedMissingBase<Element>",
            Kind = "struct",
            Classification = "native-source",
            Origin = "generic-instance",
            IsGenericInstance = true,
            GenericDefinitionId = "T:inherited-open",
            GenericArguments = [elementType.Signature],
            LayoutKind = "explicit",
            DeclaredSize = 24,
            EffectiveSize = 24,
            EffectiveStride = 24,
            Alignment = 8,
            SourcePath = "FFXIVClientStructs/FFXIV/Client/Test/InheritedBaseStorage.cs"
        };
        var missingMembers = members.Where(member => member.ContainingTypeId != closedType.Id).Concat([
            BaseField(missingBase, "F:inherited-missing-base.Previous", "Previous", elementType.Signature + "*", "pointer(" + elementType.Signature + ")", 8),
            BaseField(missingBase, "F:inherited-missing-base.Next", "Next", elementType.Signature + "*", "pointer(" + elementType.Signature + ")", 16)
        ]).ToList();
        string missingOutput = Path.Combine(Path.GetTempPath(), "andromeda-ffxiv-api-regression-inherited-base-storage-negative");
        if (Directory.Exists(missingOutput)) Directory.Delete(missingOutput, recursive: true);
        EmissionResult missingResult = RustEmitter.Emit(new IrDocument { Types = [baseType, elementType, missingBase], Members = missingMembers }, missingOutput);
        string missingGenerated = string.Join("\n", Directory.GetFiles(missingResult.RustRoot, "*.rs", SearchOption.AllDirectories).Select(File.ReadAllText));
        bool negativeFailed = false;
        try { Check(missingGenerated.Contains("pub base:", StringComparison.Ordinal), "missing-base negative control unexpectedly passed"); }
        catch (InvalidOperationException) { negativeFailed = true; }
        Check(negativeFailed, "missing-base negative control fails without storage");
    }

    private static void PinnedCallbackCompatibilityFixture()
    {
        const string racing = "global::FFXIVClientStructs.FFXIV.Client.Game.Event.RacingChocoboNameResolver";
        const string layout = "global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.LayoutManager";
        const string screenshot = "global::FFXIVClientStructs.FFXIV.Client.System.Photo.ScreenShot";
        const string tab = "global::FFXIVClientStructs.FFXIV.Client.UI.TabController";
        const string populator = "global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentListItemPopulator";
        const string eventListener = "global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventListener";
        const string listItemInfo = "global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentListItemPopulator.ListItemInfo";
        const string resNode = "global::FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode";
        const string renderer = "global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentListItemRenderer";
        const string unitBase = "global::FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase";
        TypeRecord Owner(string id, string name, string signature, int size, string sourcePath)
            => new() { Id = id, Name = name, Namespace = "FFXIVClientStructs.FFXIV.Client.CallbackCompatibility", Signature = signature, Kind = "struct", Classification = "native-source", Origin = "source", LayoutKind = "explicit", EffectiveSize = size, EffectiveStride = size, Alignment = 8, SourcePath = sourcePath };

        TypeRecord racingType = Owner("T:callback-racing", "RacingChocoboNameResolver", racing, 184, "FFXIVClientStructs/FFXIV/Client/Game/Event/RacingChocoboNameResolver.cs");
        TypeRecord layoutType = Owner("T:callback-layout", "LayoutManager", layout, 3168, "FFXIVClientStructs/FFXIV/Client/LayoutEngine/LayoutManager.cs");
        TypeRecord screenshotType = Owner("T:callback-screenshot", "ScreenShot", screenshot, 648, "FFXIVClientStructs/FFXIV/Client/System/Photo/ScreenShot.cs");
        TypeRecord tabType = Owner("T:callback-tab", "TabController", tab, 176, "FFXIVClientStructs/FFXIV/Client/UI/TabController.cs");
        TypeRecord populatorType = Owner("T:callback-populator", "AtkComponentListItemPopulator", populator, 24, "FFXIVClientStructs/FFXIV/Component/GUI/AtkComponentListItemPopulator.cs");
        TypeRecord eventListenerType = Owner("T:callback-event-listener", "AtkEventListener", eventListener, 8, "FFXIVClientStructs/FFXIV/Component/GUI/AtkEventListener.cs");
        TypeRecord listItemInfoType = Owner("T:callback-list-item-info", "ListItemInfo", listItemInfo, 8, "FFXIVClientStructs/FFXIV/Component/GUI/AtkComponentListItemPopulator.cs");
        TypeRecord resNodeType = Owner("T:callback-res-node", "AtkResNode", resNode, 8, "FFXIVClientStructs/FFXIV/Component/GUI/AtkResNode.cs");
        TypeRecord rendererType = Owner("T:callback-renderer", "AtkComponentListItemRenderer", renderer, 8, "FFXIVClientStructs/FFXIV/Component/GUI/AtkComponentListItemRenderer.cs");
        TypeRecord unitBaseType = Owner("T:callback-unit-base", "AtkUnitBase", unitBase, 8, "FFXIVClientStructs/FFXIV/Component/GUI/AtkUnitBase.cs");

        MemberRecord CallbackMethod(string id, TypeRecord owner, string name, string address, string returnType, string returnShape, params ParameterRecord[] parameters)
            => new()
            {
                Id = id, ContainingTypeId = owner.Id, Name = name, Kind = "Method", MethodKind = "Ordinary", Type = returnType,
                TypeShape = returnShape, ReturnType = returnType, BindingKind = "member", BindingAddress = address,
                BindingSignature = "member;symbol=" + id + ";address=" + address + ";follow=[];slot=;pointer=false;signature=" + name,
                AutoRelativeFollow = true, Parameters = parameters.ToList(), IsStatic = false, Origin = "source",
                SourcePath = owner.SourcePath, SourceLine = 1, SourceSha256 = "pinned-callback-fixture"
            };
        ParameterRecord Parameter(string name, string type, string shape, bool optional = false)
            => new() { Name = name, Type = type, TypeShape = shape, RefKind = "None", IsOptional = optional, DefaultValue = optional ? "null" : null };

        MemberRecord setCallback = CallbackMethod(
            "M:FFXIVClientStructs.FFXIV.Client.Game.Event.RacingChocoboNameResolver.SetCallback(,System.Void*,System.Void*)",
            racingType, "SetCallback", "E8 ?? ?? ?? ?? B8 ?? ?? ?? ?? 66 89 43 ?? 48 83 C4", "void", "void",
            Parameter("callback", "delegate* unmanaged<void*, void*, void>", "function-pointer(Unmanaged;None:pointer(void),None:pointer(void))->void"),
            Parameter("callbackThisArg", "void*", "pointer(void)"),
            Parameter("callbackArg", "void*", "pointer(void)", optional: true));
        MemberRecord setOutdoor = CallbackMethod(
            "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.LayoutManager.SetOutdoorPlotExterior(System.Int32,FFXIVClientStructs.FFXIV.Client.LayoutEngine.OutdoorPlotExteriorData*,)",
            layoutType, "SetOutdoorPlotExterior", "48 89 5C 24 ?? 48 89 6C 24 ?? 48 89 74 24 ?? 57 48 83 EC ?? 4C 8B 91 ?? ?? ?? ?? 49 8B F9", "void", "void",
            Parameter("plotIndex", "int", "int"),
            Parameter("data", "global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.OutdoorPlotExteriorData*", "pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.OutdoorPlotExteriorData)"),
            Parameter("loadedCallback", "delegate* unmanaged<uint, void>", "function-pointer(Unmanaged;None:uint)->void", optional: true));
        MemberRecord schedule = CallbackMethod(
            "M:FFXIVClientStructs.FFXIV.Client.System.Photo.ScreenShot.ScheduleScreenShot(,System.Void*)~System.Boolean",
            screenshotType, "ScheduleScreenShot", "E8 ?? ?? ?? ?? 84 C0 75 15 C6 05", "bool", "bool",
            Parameter("callback", "delegate* unmanaged<void*, int, void>", "function-pointer(Unmanaged;None:pointer(void),None:int)->void"),
            Parameter("callbackParam", "void*", "pointer(void)"));
        MemberRecord registerCallback = CallbackMethod(
            "M:FFXIVClientStructs.FFXIV.Client.UI.TabController.RegisterCallback(,FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase*)",
            tabType, "RegisterCallback", "E8 ?? ?? ?? ?? 8B FE 4C 8D B3", "void", "void",
            Parameter("callbackFunction", "delegate* unmanaged<int, global::FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase*, void>", "function-pointer(Unmanaged;None:int,None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase))->void"),
            Parameter("addon", unitBase + "*", "pointer(" + unitBase + ")"));
        MemberRecord ctor = CallbackMethod(
            "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentListItemPopulator.Ctor(FFXIVClientStructs.FFXIV.Component.GUI.AtkEventListener*,)~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentListItemPopulator*",
            populatorType, "Ctor", "E8 ?? ?? ?? ?? 45 0F B6 CD", populator + "*", "pointer(" + populator + ")",
            Parameter("eventListener", eventListener + "*", "pointer(" + eventListener + ")"),
            Parameter("populate", "delegate* unmanaged<global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventListener*, global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentListItemPopulator.ListItemInfo*, global::FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode**, void>", "function-pointer(Unmanaged;None:pointer(" + eventListener + "),None:pointer(" + listItemInfo + "),None:pointer(pointer(" + resNode + ")))->void"));
        MemberRecord ctorWithRenderer = CallbackMethod(
            "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentListItemPopulator.CtorWithRenderer(FFXIVClientStructs.FFXIV.Component.GUI.AtkEventListener*,)~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentListItemPopulator*",
            populatorType, "CtorWithRenderer", "E8 ?? ?? ?? ?? 45 0F B6 CE 89 74 24", populator + "*", "pointer(" + populator + ")",
            Parameter("eventListener", eventListener + "*", "pointer(" + eventListener + ")"),
            Parameter("populateWithRenderer", "delegate* unmanaged<global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventListener*, int, global::FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode**, global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentListItemRenderer*, void>", "function-pointer(Unmanaged;None:pointer(" + eventListener + "),None:int,None:pointer(pointer(" + resNode + ")),None:pointer(" + renderer + "))->void"));

        var ir = new IrDocument
        {
            Types = [racingType, layoutType, screenshotType, tabType, populatorType, eventListenerType, listItemInfoType, resNodeType, rendererType, unitBaseType],
            Members = [setCallback, setOutdoor, schedule, registerCallback, ctor, ctorWithRenderer]
        };
        string output = Path.Combine(Path.GetTempPath(), "andromeda-ffxiv-api-regression-pinned-callbacks");
        if (Directory.Exists(output)) Directory.Delete(output, recursive: true);
        EmissionResult result = RustEmitter.Emit(ir, output);
        string generated = string.Join("\n", Directory.GetFiles(result.RustRoot, "*.rs", SearchOption.AllDirectories).Select(File.ReadAllText));
        var expectations = new Dictionary<string, string>(StringComparer.Ordinal)
        {
            [setCallback.Id] = "core::option::Option<unsafe extern \"win64\" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> ()>",
            [setOutdoor.Id] = "core::option::Option<unsafe extern \"win64\" fn(u32) -> ()>",
            [schedule.Id] = "core::option::Option<unsafe extern \"win64\" fn(*mut core::ffi::c_void, i32) -> ()>",
            [registerCallback.Id] = "core::option::Option<unsafe extern \"win64\" fn(i32, *mut crate::native::client::callback_compatibility::AtkUnitBase) -> ()>",
            [ctor.Id] = "core::option::Option<unsafe extern \"win64\" fn(*mut crate::native::client::callback_compatibility::AtkEventListener, *mut crate::native::client::callback_compatibility::ListItemInfo, *mut *mut crate::native::client::callback_compatibility::AtkResNode) -> ()>",
            [ctorWithRenderer.Id] = "core::option::Option<unsafe extern \"win64\" fn(*mut crate::native::client::callback_compatibility::AtkEventListener, i32, *mut *mut crate::native::client::callback_compatibility::AtkResNode, *mut crate::native::client::callback_compatibility::AtkComponentListItemRenderer) -> ()>"
        };
        foreach ((string id, string expectedCallback) in expectations)
        {
            CoverageRecord coverage = result.Coverage.Members.Single(member => member.Id == id);
            Check(coverage.Status == "callable-emitted", "pinned callback emitted: " + id);
            Check(coverage.RustPath is not null, "pinned callback owner path retained: " + id);
            string compactGenerated = CompactRust(generated);
            string compactExpected = CompactRust(expectedCallback);
            Check(compactGenerated.Contains(compactExpected, StringComparison.Ordinal), "pinned callback remains typed Win64: " + id);
        }
        Check(setCallback.BindingAddress!.StartsWith("E8", StringComparison.Ordinal) && setCallback.AutoRelativeFollow, "pinned callback route metadata retained");
        Check(!setCallback.IsStatic && !schedule.IsStatic && !ctor.IsStatic, "pinned callback receiver remains first argument");
        Check(schedule.ReturnType == "bool" && ctor.ReturnType == populator + "*", "pinned callback returns preserve bool and pointer carriers");

        string? managedRejection;
        string? managed = FunctionPointerLowering.Lower("delegate* managed<uint, void>", "function-pointer(Managed;None:uint)->void", (display, shape) => RustLowering.Primitive(display), out managedRejection);
        Check(managed is null && managedRejection == "managed-function-pointer-convention-rejected", "managed callback convention remains rejected");
    }

    private static void DelegateMappingIndexFixture()
    {
        const string ownerSignature = "global::DelegateMapping.Owner";
        TypeRecord firstOwner = DelegateOwner("T:delegate-owner-first", "FirstOwner", ownerSignature);
        TypeRecord duplicateOwner = DelegateOwner("T:delegate-owner-duplicate", "DuplicateOwner", ownerSignature);
        TypeRecord orderedLate = DelegateType("T:delegate-z", "Zed", ownerSignature);
        TypeRecord orderedEarly = DelegateType("T:delegate-a", "Early", ownerSignature);
        TypeRecord missingInvoke = DelegateType("T:delegate-missing-invoke", "MissingInvoke", ownerSignature);
        TypeRecord missingOwner = DelegateType("T:delegate-missing-owner", "MissingOwner", "global::DelegateMapping.Absent");
        var ir = new IrDocument
        {
            Types = [orderedLate, firstOwner, missingInvoke, duplicateOwner, missingOwner, orderedEarly],
            Members = [
                DelegateInvoke("F:delegate-z.invoke-first", orderedLate.Id, "FirstReturn", ["first", "second"]),
                DelegateInvoke("F:delegate-z.invoke-duplicate", orderedLate.Id, "LastReturn", ["last"]),
                DelegateInvoke("F:delegate-a.invoke", orderedEarly.Id, "OrderedReturn", ["left", "right"])
            ]
        };
        List<DelegateMappingRecord> actual = RustEmitter.DelegateMappingsForRegression(ir);
        List<DelegateMappingRecord> expected = ReferenceDelegateMappings(ir);
        Check(DelegateMappingsEqual(actual, expected), "delegate mapping first-match reference equality");
        Check(actual.Select(mapping => mapping.Id).SequenceEqual(actual.Select(mapping => mapping.Id).OrderBy(id => id, StringComparer.Ordinal)), "delegate mapping stable id ordering");
        Check(actual.Single(mapping => mapping.Id == missingOwner.Id).NativeOwnerId == missingOwner.ContainingType, "missing owner type fallback");
        Check(actual.Single(mapping => mapping.Id == missingInvoke.Id).CanonicalSignature == "unavailable", "missing Invoke fallback");
        Check(actual.Single(mapping => mapping.Id == orderedLate.Id).CanonicalSignature == "(first, second) -> FirstReturn", "first Invoke and parameter ordering");

        List<DelegateMappingRecord> lastWins = LastWinsDelegateMappings(ir);
        Check(!DelegateMappingsEqual(actual, lastWins), "duplicate first-match negative control rejects last-wins mapping");
    }

    private static List<DelegateMappingRecord> ReferenceDelegateMappings(IrDocument ir) => ir.Types.Where(type => type.Kind == "delegate").Select(type => new DelegateMappingRecord
    {
        Id = type.Id,
        NativeOwnerId = ir.Types.FirstOrDefault(owner => owner.Signature == type.ContainingType)?.Id ?? type.ContainingType,
        Name = type.Name,
        CanonicalSignature = ReferenceCanonicalDelegateSignature(type, ir.Members)
    }).OrderBy(static mapping => mapping.Id, StringComparer.Ordinal).ToList();

    private static string ReferenceCanonicalDelegateSignature(TypeRecord type, IEnumerable<MemberRecord> members)
    {
        MemberRecord? invoke = members.FirstOrDefault(member => member.ContainingTypeId == type.Id && member.Name == "Invoke");
        return invoke is null ? "unavailable" : $"({string.Join(", ", invoke.Parameters.Select(parameter => parameter.Type))}) -> {invoke.ReturnType}";
    }

    private static List<DelegateMappingRecord> LastWinsDelegateMappings(IrDocument ir)
    {
        var ownerIdsBySignature = new Dictionary<string, string>(StringComparer.Ordinal);
        foreach (TypeRecord type in ir.Types) ownerIdsBySignature[type.Signature] = type.Id;
        var invokeByOwner = new Dictionary<string, MemberRecord>(StringComparer.Ordinal);
        foreach (MemberRecord member in ir.Members.Where(static member => member.Name == "Invoke")) invokeByOwner[member.ContainingTypeId] = member;
        return ir.Types.Where(type => type.Kind == "delegate").Select(type => new DelegateMappingRecord
        {
            Id = type.Id,
            NativeOwnerId = ownerIdsBySignature.TryGetValue(type.ContainingType, out string? ownerId) ? ownerId : type.ContainingType,
            Name = type.Name,
            CanonicalSignature = invokeByOwner.TryGetValue(type.Id, out MemberRecord? invoke) ? $"({string.Join(", ", invoke.Parameters.Select(parameter => parameter.Type))}) -> {invoke.ReturnType}" : "unavailable"
        }).OrderBy(static mapping => mapping.Id, StringComparer.Ordinal).ToList();
    }

    private static bool DelegateMappingsEqual(IReadOnlyList<DelegateMappingRecord> left, IReadOnlyList<DelegateMappingRecord> right)
        => left.Count == right.Count && left.Zip(right).All(pair => pair.First.Id == pair.Second.Id && pair.First.NativeOwnerId == pair.Second.NativeOwnerId && pair.First.Name == pair.Second.Name && pair.First.CanonicalSignature == pair.Second.CanonicalSignature);

    private static TypeRecord DelegateOwner(string id, string name, string signature) => new() { Id = id, Name = name, Namespace = "FFXIVClientStructs.FFXIV.Client.DelegateMapping", Signature = signature, Kind = "struct", Classification = "native-source", Origin = "source", LayoutKind = "explicit", EffectiveSize = 8, Alignment = 8 };

    private static TypeRecord DelegateType(string id, string name, string containingType) => new() { Id = id, Name = name, Namespace = "FFXIVClientStructs.FFXIV.Client.DelegateMapping", ContainingType = containingType, Signature = "global::DelegateMapping." + name, Kind = "delegate", Classification = "native-source", Origin = "source" };

    private static MemberRecord DelegateInvoke(string id, string ownerId, string returnType, IReadOnlyList<string> parameters) => new() { Id = id, ContainingTypeId = ownerId, Name = "Invoke", Kind = "Method", MethodKind = "not-ordinary", Type = returnType, TypeShape = returnType, ReturnType = returnType, Parameters = parameters.Select(type => new ParameterRecord { Type = type, TypeShape = type }).ToList(), Origin = "source" };

    private static void GenericWitnessExtraction()
    {
        const string source = """
            using System;
            using System.Runtime.InteropServices;
            namespace FFXIVClientStructs.FFXIV.Client.GenericWitnesses;
            [StructLayout(LayoutKind.Sequential)] public struct Leaf<T> where T : unmanaged { public T Value; }
            [StructLayout(LayoutKind.Sequential)] public struct NativePointer<T> where T : unmanaged { public nint Address; }
            [StructLayout(LayoutKind.Sequential)] public struct Box<T> where T : unmanaged { public Leaf<T> Field; public NativePointer<Leaf<T>> Pointer; }
            [StructLayout(LayoutKind.Sequential)] public struct Root { public Box<long> LongBox; public Box<short> ShortBox; public Poison<long> Create() => default; }
            [StructLayout(LayoutKind.Sequential)] public struct Poison<T> where T : unmanaged { public T Value; }
            """;
        EnvironmentInfo environment = EnvironmentInfo.Discover();
        SyntaxTree tree = CSharpSyntaxTree.ParseText(source, path: "/tmp/opencode/andromeda-full-ffxiv-api/generic-witnesses/generic-regression.cs");
        var references = environment.ReferenceAssemblies().Select(path => MetadataReference.CreateFromFile(path)).ToList();
        var compilation = CSharpCompilation.Create("GenericWitnessRegression", [tree], references, new CSharpCompilationOptions(OutputKind.DynamicallyLinkedLibrary, allowUnsafe: true));
        string root = "/tmp/opencode/andromeda-full-ffxiv-api/generic-witnesses";
        Directory.CreateDirectory(root);
        string assembly = Path.Combine(root, "generic-regression.dll");
        using (FileStream output = File.Create(assembly))
            Check(compilation.Emit(output).Success, "generic witness regression compilation");

        IrDocument ir = Extractor.BuildRegressionIr(compilation, assembly);
        TypeRecord Find(string suffix) => ir.Types.SingleOrDefault(type => type.Signature.EndsWith(suffix, StringComparison.Ordinal)) ?? throw new InvalidOperationException("missing witness " + suffix + ": " + string.Join(", ", ir.Types.Where(type => type.IsGenericInstance).Select(type => type.Signature)));
        TypeRecord leafLong = Find("Leaf<long>");
        TypeRecord leafShort = Find("Leaf<short>");
        TypeRecord boxLong = Find("Box<long>");
        TypeRecord boxShort = Find("Box<short>");
        TypeRecord pointerLong = ir.Types.Single(type => type.Name == "NativePointer" && type.Signature.Contains("Leaf<long>", StringComparison.Ordinal));
        TypeRecord pointerShort = ir.Types.Single(type => type.Name == "NativePointer" && type.Signature.Contains("Leaf<short>", StringComparison.Ordinal));
        TypeRecord rootType = Find("Root");
        Check(leafLong.IsGenericInstance && leafShort.IsGenericInstance, "closed leaf instances recorded");
        Check(leafLong.GenericDefinitionId == Find("Leaf<T>").Id && leafShort.GenericDefinitionId == leafLong.GenericDefinitionId, "generic definition origin link");
        Check(leafLong.Id != leafShort.Id && boxLong.Id != boxShort.Id, "constructed generic ids are unique");
        Check((leafLong.EffectiveSize, leafLong.EffectiveStride, leafLong.Alignment) == (8, 8, 8), "long leaf layout");
        Check((leafShort.EffectiveSize, leafShort.EffectiveStride, leafShort.Alignment) == (2, 2, 2), "short leaf layout");
        Check((boxLong.EffectiveSize, boxLong.EffectiveStride, boxLong.Alignment) == (16, 16, 8), "long box layout");
        Check((boxShort.EffectiveSize, boxShort.EffectiveStride, boxShort.Alignment) == (16, 16, 8), "short box layout");
        Check((pointerLong.EffectiveSize, pointerLong.EffectiveStride, pointerLong.Alignment) == (8, 8, 8) && (pointerShort.EffectiveSize, pointerShort.EffectiveStride, pointerShort.Alignment) == (8, 8, 8), "nested pointer generic layouts");
        Check((rootType.EffectiveSize, rootType.EffectiveStride, rootType.Alignment) == (32, 32, 8), "by-value root layout");
        Check(boxLong.GenericArguments.Single().Contains("Int64", StringComparison.Ordinal) || boxLong.GenericArguments.Single().Equals("long", StringComparison.Ordinal), "long generic argument preserved");
        Check(boxShort.GenericArguments.Single().Contains("Int16", StringComparison.Ordinal) || boxShort.GenericArguments.Single().Equals("short", StringComparison.Ordinal), "short generic argument preserved");

        MemberRecord longField = ir.Members.Single(member => member.ContainingTypeId == boxLong.Id && member.Name == "Field");
        MemberRecord shortField = ir.Members.Single(member => member.ContainingTypeId == boxShort.Id && member.Name == "Field");
        Check(longField.Type.EndsWith("Leaf<long>", StringComparison.Ordinal) && shortField.Type.EndsWith("Leaf<short>", StringComparison.Ordinal), "constructed field types preserved");
        Check(longField.GenericDefinitionMemberId.Length != 0 && shortField.GenericDefinitionMemberId == longField.GenericDefinitionMemberId, "constructed field origin links");
        Check(longField.FieldOffset == 0 && shortField.FieldOffset == 0 && longField.FieldOffsetVerified && shortField.FieldOffsetVerified, "constructed field offsets recorded");
        Check(rootType.DependencyEdges.Any(edge => edge.TargetId == boxLong.Id && edge.Kind == "by-value") && rootType.DependencyEdges.Any(edge => edge.TargetId == boxShort.Id && edge.Kind == "by-value"), "root by-value generic edges");
        Check(!rootType.DependencyEdges.Any(edge => edge.TypeDisplay.Contains("Poison", StringComparison.Ordinal)), "method return does not poison root storage");
        MemberRecord method = ir.Members.Single(member => member.ContainingTypeId == rootType.Id && member.Name == "Create");
        Check(method.DependencyEdges.Any(edge => edge.Kind == "signature" && edge.TypeDisplay.Contains("Poison<long>", StringComparison.Ordinal)), "method signature edge retained separately");
        Check(!ir.Types.Any(type => type.IsGenericInstance && type.Signature.Contains("Poison<long>", StringComparison.Ordinal)), "signature-only generic is not a layout witness");
        Check(ir.ClosedGenericLayouts.Any(layout => layout.TypeId == boxLong.Id && layout.FieldTypes.Values.Any(value => value.EndsWith("Leaf<long>", StringComparison.Ordinal))), "closed witness linked to type and fields");
    }

    private static void GenericEmission()
    {
        const string ns = "FFXIVClientStructs.FFXIV.Client.GenericEmission";
        TypeRecord leaf = EmissionType("T:Leaf`1", "Leaf", $"global::{ns}.Leaf<T>", 1, null, null, "source");
        TypeRecord box = EmissionType("T:Box`1", "Box", $"global::{ns}.Box<T>", 1, null, null, "source");
        TypeRecord leafLong = EmissionType("T:generic-instance:leaf-long", "Leaf", $"global::{ns}.Leaf<long>", 1, 8, 8, "generic-instance", ["long"], leaf.Id);
        TypeRecord leafShort = EmissionType("T:generic-instance:leaf-short", "Leaf", $"global::{ns}.Leaf<short>", 1, 2, 2, "generic-instance", ["short"], leaf.Id);
        TypeRecord boxLong = EmissionType("T:generic-instance:box-long", "Box", $"global::{ns}.Box<long>", 1, 16, 8, "generic-instance", ["long"], box.Id);
        TypeRecord boxShort = EmissionType("T:generic-instance:box-short", "Box", $"global::{ns}.Box<short>", 1, 16, 8, "generic-instance", ["short"], box.Id);
        TypeRecord root = EmissionType("T:Root", "Root", $"global::{ns}.Root", 0, 40, 8, "source");
        MemberRecord leafLongField = EmissionField("F:leaf-long.Value", leafLong, "Value", "long", 0, true);
        MemberRecord leafShortField = EmissionField("F:leaf-short.Value", leafShort, "Value", "short", 0, true);
        MemberRecord boxLongField = EmissionField("F:box-long.Field", boxLong, "Field", leafLong.Signature, 0, true);
        MemberRecord boxLongPointer = EmissionField("F:box-long.Pointer", boxLong, "Pointer", "global::InteropGenerator.Runtime.Pointer<" + leafLong.Signature + ">", 8, true);
        MemberRecord boxShortField = EmissionField("F:box-short.Field", boxShort, "Field", leafShort.Signature, 0, true);
        MemberRecord boxShortPointer = EmissionField("F:box-short.Pointer", boxShort, "Pointer", "global::InteropGenerator.Runtime.Pointer<" + leafShort.Signature + ">", 8, true);
        MemberRecord rootLong = EmissionField("F:root.LongBox", root, "LongBox", boxLong.Signature, 0, true);
        MemberRecord rootShort = EmissionField("F:root.ShortBox", root, "ShortBox", boxShort.Signature, 16, true);
        MemberRecord callback = new() { Id = "F:root.Callback", ContainingTypeId = root.Id, Name = "Callback", Kind = "Field", Type = "delegate* unmanaged<void>", TypeShape = "function-pointer(Unmanaged;)->void", FunctionPointerCallingConvention = "Unmanaged", FieldOffset = 32, FieldOffsetVerified = true };
        boxLong.DependencyEdges = [new DependencyEdgeRecord { Kind = "by-value", TargetId = leafLong.Id, TypeDisplay = leafLong.Signature, Shape = "named" }];
        boxShort.DependencyEdges = [new DependencyEdgeRecord { Kind = "by-value", TargetId = leafShort.Id, TypeDisplay = leafShort.Signature, Shape = "named" }];
        root.DependencyEdges = [new DependencyEdgeRecord { Kind = "by-value", TargetId = boxLong.Id, TypeDisplay = boxLong.Signature, Shape = "generic" }, new DependencyEdgeRecord { Kind = "by-value", TargetId = boxShort.Id, TypeDisplay = boxShort.Signature, Shape = "generic" }];
        var ir = new IrDocument
        {
            Types = [leaf, box, leafLong, leafShort, boxLong, boxShort, root],
            Members = [leafLongField, leafShortField, boxLongField, boxLongPointer, boxShortField, boxShortPointer, rootLong, rootShort, callback],
            ClosedGenericLayouts = [
                new ClosedGenericLayoutRecord { TypeId = leafLong.Id, GenericDefinitionId = leaf.Id, TypeDisplay = leafLong.Signature, Size = 8, Stride = 8, Alignment = 8, LayoutKind = "sequential", FieldOffsets = new() { ["Value"] = 0 }, FieldTypes = new() { ["Value"] = "long" }, Evidence = "regression-witness" },
                new ClosedGenericLayoutRecord { TypeId = leafShort.Id, GenericDefinitionId = leaf.Id, TypeDisplay = leafShort.Signature, Size = 2, Stride = 2, Alignment = 2, LayoutKind = "sequential", FieldOffsets = new() { ["Value"] = 0 }, FieldTypes = new() { ["Value"] = "short" }, Evidence = "regression-witness" },
                new ClosedGenericLayoutRecord { TypeId = boxLong.Id, GenericDefinitionId = box.Id, TypeDisplay = boxLong.Signature, Size = 16, Stride = 16, Alignment = 8, LayoutKind = "sequential", FieldOffsets = new() { ["Field"] = 0, ["Pointer"] = 8 }, Evidence = "regression-witness" },
                new ClosedGenericLayoutRecord { TypeId = boxShort.Id, GenericDefinitionId = box.Id, TypeDisplay = boxShort.Signature, Size = 16, Stride = 16, Alignment = 8, LayoutKind = "sequential", FieldOffsets = new() { ["Field"] = 0, ["Pointer"] = 8 }, Evidence = "regression-witness" }
            ]
        };
        string output = "/tmp/opencode/andromeda-full-ffxiv-api/generic-emission/regression";
        if (Directory.Exists(output)) Directory.Delete(output, recursive: true);
        EmissionResult result = RustEmitter.Emit(ir, output);
        Check(result.Coverage.SourceRequired.Types == 3, "generic instances excluded from source-required baseline");
        Check(result.Coverage.Types.Any(record => record.Id == leafLong.Id && record.Status == "emitted"), "long generic emitted");
        Check(result.Coverage.Types.Any(record => record.Id == boxShort.Id && record.Status == "emitted"), "short generic emitted");
        string generated = string.Join("\n", Directory.GetFiles(result.RustRoot, "*.rs", SearchOption.AllDirectories).Select(File.ReadAllText));
        Check(generated.Contains("pub struct Leaf__long", StringComparison.Ordinal) && generated.Contains("pub struct Box__short", StringComparison.Ordinal), "semantic generic Rust names");
        Check(generated.Contains("*mut crate::native::client::generic_emission::Leaf__long", StringComparison.Ordinal), "constructed pointer lowering");
        Check(generated.Contains("FUNCTION_POINTER_SIGNATURE", StringComparison.Ordinal), "function-pointer signature metadata");
        var cargo = new System.Diagnostics.ProcessStartInfo("cargo") { WorkingDirectory = result.RustRoot, RedirectStandardOutput = true, RedirectStandardError = true, UseShellExecute = false };
        cargo.ArgumentList.Add("check"); cargo.ArgumentList.Add("--tests"); cargo.ArgumentList.Add("--manifest-path"); cargo.ArgumentList.Add(Path.Combine(result.RustRoot, "Cargo.toml"));
        using System.Diagnostics.Process process = System.Diagnostics.Process.Start(cargo) ?? throw new InvalidOperationException("failed to start cargo generic emission check");
        string log = process.StandardOutput.ReadToEnd() + process.StandardError.ReadToEnd(); process.WaitForExit();
        File.WriteAllText(Path.Combine(output, "cargo-check.log"), log);
        Check(process.ExitCode == 0, "generic emitted Rust compiles");

        TypeRecord droppedArguments = EmissionType(boxLong.Id, boxLong.Name, boxLong.Signature, boxLong.GenericArity, boxLong.EffectiveSize, boxLong.Alignment, "generic-instance", [], box.Id);
        var droppedIr = new IrDocument { Types = ir.Types.Select(type => type.Id == boxLong.Id ? droppedArguments : type).ToList(), Members = ir.Members, ClosedGenericLayouts = ir.ClosedGenericLayouts };
        CoverageDocument droppedCoverage = RustEmitter.Emit(droppedIr, output + "-dropped-arguments").Coverage;
        Check(droppedCoverage.Types.Single(record => record.Id == boxLong.Id).Reason == "generic-arguments-missing", "dropped generic arguments rejected");

        MemberRecord mappedToDefinition = EmissionField("F:box-long.Field", boxLong, "Field", leaf.Signature, 0, true);
        var mappedIr = new IrDocument { Types = ir.Types, Members = ir.Members.Select(member => member.Id == boxLongField.Id ? mappedToDefinition : member).ToList(), ClosedGenericLayouts = ir.ClosedGenericLayouts };
        CoverageDocument mappedCoverage = RustEmitter.Emit(mappedIr, output + "-mapped-definition").Coverage;
        Check(mappedCoverage.Types.Single(record => record.Id == boxLong.Id).Reason.Contains("field-size-unresolved", StringComparison.Ordinal), "generic field mapped to open definition rejected");

        TypeRecord pointerA = EmissionType("T:PointerA", "PointerA", $"global::{ns}.PointerA", 0, 8, 8, "source");
        TypeRecord pointerB = EmissionType("T:PointerB", "PointerB", $"global::{ns}.PointerB", 0, 8, 8, "source");
        MemberRecord pointerAField = EmissionField("F:pointer-a.B", pointerA, "B", pointerB.Signature + "*", 0, true);
        pointerAField = new MemberRecord { Id = pointerAField.Id, ContainingTypeId = pointerA.Id, Name = pointerAField.Name, Kind = pointerAField.Kind, Type = pointerAField.Type, TypeShape = "pointer(" + pointerB.Signature + ")", FieldOffset = 0, FieldOffsetVerified = true, Origin = "source" };
        MemberRecord pointerBField = new MemberRecord { Id = "F:pointer-b.A", ContainingTypeId = pointerB.Id, Name = "A", Kind = "Field", Type = pointerA.Signature + "*", TypeShape = "pointer(" + pointerA.Signature + ")", FieldOffset = 0, FieldOffsetVerified = true, Origin = "source" };
        pointerA.DependencyEdges = [new DependencyEdgeRecord { Kind = "indirection", TargetId = pointerB.Id, TypeDisplay = pointerB.Signature, Shape = "pointer" }];
        pointerB.DependencyEdges = [new DependencyEdgeRecord { Kind = "indirection", TargetId = pointerA.Id, TypeDisplay = pointerA.Signature, Shape = "pointer" }];
        CoverageDocument pointerCoverage = RustEmitter.Emit(new IrDocument { Types = [pointerA, pointerB], Members = [pointerAField, pointerBField] }, output + "-pointer-cycle").Coverage;
        Check(pointerCoverage.Types.All(record => record.Status == "emitted"), "pointer cycle does not reject storage");
    }

    private static void FrameworkAndLayoutRepresentations()
    {
        const string ns = "FFXIVClientStructs.FFXIV.Client.LayoutRepresentations";
        TypeRecord nativeVector = EmissionType("T:NativeVector3", "Vector3", $"global::{ns}.Vector3", 0, 16, 4, "source");
        TypeRecord odd = EmissionType("T:Odd33", "Odd33", $"global::{ns}.Odd33", 0, 33, 8, "source");
        TypeRecord guidOwner = EmissionType("T:GuidOwner", "GuidOwner", $"global::{ns}.GuidOwner", 0, 16, 4, "source");
        TypeRecord pending = EmissionType("T:Pending", "Pending", $"global::{ns}.Pending", 0, null, null, "source");
        MemberRecord nativeX = EmissionField("F:native-vector.X", nativeVector, "X", "float", 0, true);
        MemberRecord nativeY = EmissionField("F:native-vector.Y", nativeVector, "Y", "float", 4, true);
        MemberRecord nativeZ = EmissionField("F:native-vector.Z", nativeVector, "Z", "float", 8, true);
        MemberRecord frameworkVector = EmissionField("F:odd.Vector", odd, "Vector", "global::System.Numerics.Vector3", 16, true);
        MemberRecord oddArray = new() { Id = "F:odd.Bytes", ContainingTypeId = odd.Id, Name = "Bytes", Kind = "Field", Type = "Array<byte>", TypeShape = "array(byte,3)", ElementType = "byte", FixedLength = 3, FieldOffset = 28, FieldOffsetVerified = true, Origin = "source" };
        MemberRecord oddValue = EmissionField("F:odd.Value", odd, "Value", "int", 8, true);
        MemberRecord guid = EmissionField("F:guid.Value", guidOwner, "Value", "global::System.Guid", 0, true);
        MemberRecord half = EmissionField("F:odd.Half", odd, "Half", "global::System.Half", 0, true);
        MemberRecord pendingField = EmissionField("F:pending.Value", pending, "Value", "int", 4, true);
        string output = "/tmp/opencode/andromeda-full-ffxiv-api/layout-representations/regression";
        if (Directory.Exists(output)) Directory.Delete(output, recursive: true);
        var ir = new IrDocument { Types = [nativeVector, odd, guidOwner, pending], Members = [nativeX, nativeY, nativeZ, frameworkVector, oddArray, oddValue, guid, half, pendingField] };
        EmissionResult result = RustEmitter.Emit(ir, output);
        string generated = string.Join("\n", Directory.GetFiles(result.RustRoot, "*.rs", SearchOption.AllDirectories).Select(File.ReadAllText));
        // source layout plans are exercised through the emitter below
        Check(result.Coverage.Types.Single(record => record.Id == odd.Id).Status == "emitted", "odd extent emits byte representation");
        Check(generated.Contains("pub struct Odd33Bytes", StringComparison.Ordinal) && generated.Contains("SOURCE_STRIDE: usize = 33", StringComparison.Ordinal), "odd extent descriptor and source stride");
        string oddText = Directory.GetFiles(result.RustRoot, "*.rs", SearchOption.AllDirectories).Single(file => File.ReadAllText(file).Contains("pub struct Odd33Bytes", StringComparison.Ordinal));
        Check(!File.ReadAllText(oddText).Contains(".add(", StringComparison.Ordinal), "odd descriptor does not use pointer add");
        Check(generated.Contains("pub struct Vector3", StringComparison.Ordinal) && generated.Contains("pub struct Vector3 {", StringComparison.Ordinal), "framework vector registry emitted");
        Check(generated.Contains("pub x: f32", StringComparison.Ordinal) && generated.Contains("source-name: X", StringComparison.Ordinal), "source-to-Rust field name map");
        Check(generated.Contains("pub struct Half", StringComparison.Ordinal) && generated.Contains("from_bits(bits: u16)", StringComparison.Ordinal), "half bit conversion emitted");
        Check(generated.Contains("from_le_components", StringComparison.Ordinal) && generated.Contains("Data4", StringComparison.Ordinal), "guid endian contract emitted");
        Check(generated.Contains("pub struct PendingView<'a>", StringComparison.Ordinal), "missing witness keeps explicit source view");
        Check(result.Coverage.Types.Single(record => record.Id == pending.Id).Reason == "missing-layout-oracle", "missing witness remains unresolved");
        Check(nativeVector.EffectiveSize != 12, "native vector fixture remains independent from numerics vector");
    }

    private static void LegacyDescriptorClassification()
    {
        const string legacyPath = "FFXIVClientStructs/FFXIV/Client/UI/AddonCastBarEnemy-NoNamespace.cs";
        var types = new[] { "", ".CastBarInfoStruct", ".CastBarNodeStruct", ".CastBarPositionStruct" }.Select((suffix, index) => new TypeRecord
        {
            Id = "T:legacy" + index,
            Name = index == 0 ? "AddonCastBarEnemy" : suffix[1..],
            Signature = "global::AddonCastBarEnemy" + suffix,
            SourcePath = legacyPath,
            Classification = "compiler-infrastructure",
            Origin = "source",
            Namespace = "<global namespace>",
            Kind = "struct",
            DeclaredSize = index == 0 ? 0x530 : null
        }).ToList();
        string output = Path.Combine(Path.GetTempPath(), "andromeda-ffxiv-api-regression-legacy");
        if (Directory.Exists(output)) Directory.Delete(output, recursive: true);
        var legacyField = new MemberRecord { Id = "F:legacy.StructSize", ContainingTypeId = types[0].Id, Name = "StructSize", Kind = "Field", Type = "int", TypeShape = "int", FieldOffset = 0 };
        CoverageDocument coverage = RustEmitter.Emit(new IrDocument { Types = types, Members = [legacyField] }, output).Coverage;
        Check(coverage.Types.Count(record => record.Classification == "native-source-legacy") == 4, "legacy descriptors classified as native");
        Check(coverage.Types.All(record => record.Reason.StartsWith("required-legacy-descriptor:", StringComparison.Ordinal)), "legacy descriptor coverage reason");
        Check(coverage.Types.All(record => record.EmittedPath?.Contains("client/legacy", StringComparison.Ordinal) == true), "legacy descriptors use distinct namespace");
        Check(Directory.GetFiles(output, "*.rs", SearchOption.AllDirectories).Any(file => File.ReadAllText(file).Contains("ADDON_CAST_BAR_ENEMY_DECLARED_SOURCE_EXTENT: usize = 1328", StringComparison.Ordinal)), "legacy declared extent preserved");
    }

    private static void ExternalSupportFormattingIsolation()
    {
        string supportRoot = Path.Combine(Path.GetTempPath(), "andromeda-ffxiv-api-regression-external-support");
        string output = Path.Combine(Path.GetTempPath(), "andromeda-ffxiv-api-regression-support-output");
        if (Directory.Exists(supportRoot)) Directory.Delete(supportRoot, recursive: true);
        if (Directory.Exists(output)) Directory.Delete(output, recursive: true);
        Directory.CreateDirectory(supportRoot);
        File.WriteAllText(Path.Combine(supportRoot, "mod.rs"), "pub mod sentinel;\n");
        string sentinel = Path.Combine(supportRoot, "sentinel.rs");
        File.WriteAllText(sentinel, "pub fn sentinel(){let value=1;let _=value;}\n");
        byte[] before = File.ReadAllBytes(sentinel);
        TypeRecord owner = SyntheticType("T:SupportOwner", "SupportOwner", "global::SupportOwner", "struct");
        RustEmitter.Emit(new IrDocument { Types = [owner], Members = [] }, output, supportPath: Path.Combine(supportRoot, "mod.rs"));
        Check(before.AsSpan().SequenceEqual(File.ReadAllBytes(sentinel)), "external support source remains unchanged");
        string copied = Path.Combine(output, "rust", "src", "native", "support", "sentinel.rs");
        Check(File.Exists(copied) && File.ReadAllText(copied).Contains("pub fn sentinel()", StringComparison.Ordinal), "support copied and formatted locally");
        string nativeModule = File.ReadAllText(Path.Combine(output, "rust", "src", "native", "mod.rs"));
        Check(nativeModule.Contains("pub mod support;", StringComparison.Ordinal) && !nativeModule.Contains(supportRoot, StringComparison.Ordinal), "support registration is candidate-local");
    }

    private static void DescriptorArrayTransportFixture()
    {
        const string ns = "FFXIVClientStructs.FFXIV.Client.DescriptorFixture";
        TypeRecord descriptor = new() { Id = "T:DescriptorFixture.Foo", Name = "Foo", Namespace = ns, Signature = "global::DescriptorFixture.Foo", Kind = "struct", Classification = "native-source", LayoutKind = "explicit", EffectiveSize = 3, EffectiveStride = 3, Alignment = 2, Origin = "source" };
        TypeRecord owner = new() { Id = "T:DescriptorFixture.Owner", Name = "Owner", Namespace = ns, Signature = "global::DescriptorFixture.Owner", Kind = "struct", Classification = "native-source", LayoutKind = "explicit", Origin = "source", SourcePath = "DescriptorFixture.cs" };
        MemberRecord descriptorField = new() { Id = "F:DescriptorFixture.Foo.Value", ContainingTypeId = descriptor.Id, Name = "Value", Kind = "Field", Type = "ushort", TypeShape = "ushort", FieldOffset = 0, FieldOffsetVerified = true, Origin = "source" };
        MemberRecord descriptorArray = new() { Id = "F:DescriptorFixture.Owner.Positions", ContainingTypeId = owner.Id, Name = "Positions", Kind = "Field", Type = "Array<global::DescriptorFixture.Foo>", TypeShape = "array(global::DescriptorFixture.Foo,2)", ElementType = descriptor.Signature, FixedLength = 2, FieldOffset = 0, Origin = "source" };
        string output = Path.Combine(Path.GetTempPath(), "andromeda-ffxiv-api-regression-descriptor-array");
        if (Directory.Exists(output)) Directory.Delete(output, recursive: true);
        RustEmitter.Emit(new IrDocument { Types = [descriptor, owner], Members = [descriptorField, descriptorArray] }, output);
        string generated = string.Join("\n", Directory.GetFiles(output, "*.rs", SearchOption.AllDirectories).Select(File.ReadAllText));
        Check(generated.Contains("core::option::Option<[crate::native::client::descriptor_fixture::FooBytes; 2]>", StringComparison.Ordinal), "descriptor array maps to byte transport recursively");
        Check(!generated.Contains("core::option::Option<[crate::native::client::descriptor_fixture::Foo; 2]>", StringComparison.Ordinal), "descriptor marker is not returned as data");
        string lib = Path.Combine(output, "rust", "src", "lib.rs");
        File.AppendAllText(lib, "\n#[cfg(test)] mod descriptor_array_fixture {\n  use crate::native::client::descriptor_fixture::{FooBytes, OwnerView};\n  #[test]\n  fn distinct_elements_preserve_stride_and_bounds() {\n    let source = [1u8, 2, 3, 4, 5, 6];\n    let first = FooBytes::element_at(&source, 0).unwrap();\n    let mut second = FooBytes::element_at(&source, 1).unwrap();\n    assert_eq!(first.as_bytes(), &[1, 2, 3]);\n    assert_eq!(second.as_bytes(), &[4, 5, 6]);\n    assert_eq!(first.value(), Some(u16::from_ne_bytes([1, 2])));\n    assert!(FooBytes::from_slice(&source[..2]).is_none());\n    assert!(FooBytes::element_at(&source, usize::MAX).is_none());\n    assert!(second.set_value(0x1234));\n    assert_eq!(second.value(), Some(0x1234));\n    let owner = [1u8, 2, 3, 4, 5, 6, 0, 0];\n    let values = OwnerView::new(&owner).positions().unwrap();\n    assert_eq!(values[0].as_bytes(), &[1, 2, 3]);\n    assert_eq!(values[1].as_bytes(), &[4, 5, 6]);\n  }\n}\n");
        var processInfo = new System.Diagnostics.ProcessStartInfo("cargo") { WorkingDirectory = Path.Combine(output, "rust"), RedirectStandardOutput = true, RedirectStandardError = true, UseShellExecute = false };
        processInfo.ArgumentList.Add("test"); processInfo.ArgumentList.Add("--manifest-path"); processInfo.ArgumentList.Add(Path.Combine(output, "rust", "Cargo.toml"));
        using System.Diagnostics.Process process = System.Diagnostics.Process.Start(processInfo) ?? throw new InvalidOperationException("failed to start descriptor transport fixture");
        string log = process.StandardOutput.ReadToEnd() + process.StandardError.ReadToEnd(); process.WaitForExit();
        File.WriteAllText(Path.Combine(output, "descriptor-array-fixture.log"), log);
        Check(process.ExitCode == 0, "descriptor transport fixture executes");
    }

    private static void SourceExplicitLayoutViewFixture()
    {
        const string ns = "FFXIVClientStructs.FFXIV.Client.SourceLayoutViews";
        TypeRecord nested = new()
        {
            Id = "T:source-nested-33",
            Name = "Nested33",
            Namespace = ns,
            Signature = "global::SourceLayoutViews.Nested33",
            Kind = "struct",
            Classification = "native-source",
            Origin = "source",
            LayoutKind = "explicit",
            DeclaredSize = 33,
            SourcePath = "FFXIVClientStructs/FFXIV/Client/SourceLayoutViews/Nested33.cs"
        };
        TypeRecord uiState = new()
        {
            Id = "T:UIState",
            Name = "UIState",
            Namespace = ns,
            Signature = "global::SourceLayoutViews.UIState",
            Kind = "struct",
            Classification = "native-source",
            Origin = "source",
            LayoutKind = "explicit",
            DeclaredSize = 0x1A400,
            SourcePath = "FFXIVClientStructs/FFXIV/Client/Game/UI/UIState.cs"
        };
        TypeRecord uiModule = new()
        {
            Id = "T:UIModule",
            Name = "UIModule",
            Namespace = ns,
            Signature = "global::SourceLayoutViews.UIModule",
            Kind = "struct",
            Classification = "native-source",
            Origin = "source",
            LayoutKind = "explicit",
            DeclaredSize = 0xFEC90,
            SourcePath = "FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs"
        };
        TypeRecord unknownGeneratedOwner = new()
        {
            Id = "T:UnknownGeneratedStorage",
            Name = "UnknownGeneratedStorage",
            Namespace = ns,
            Signature = "global::SourceLayoutViews.UnknownGeneratedStorage",
            Kind = "struct",
            Classification = "native-source",
            Origin = "source",
            LayoutKind = "explicit",
            DeclaredSize = 8,
            SourcePath = "FFXIVClientStructs/FFXIV/Client/UI/UnknownGeneratedStorage.cs"
        };
        MemberRecord nestedValue = SourceField("F:source-nested-33.Value", nested, "Value", "byte", "byte", 0, 0);
        MemberRecord nestedBytes = SourceField("F:source-nested-33.Bytes", nested, "Bytes", "Array<byte>", "array(byte,30)", 3, 30);
        MemberRecord unsupported = SourceField("F:source-nested-33.Unsupported", nested, "Unsupported", "global::Missing", "global::Missing", 0, 3);
        MemberRecord statePointer = SourceField("F:UIState.Unk4378", uiState, "Unk4378", "void*", "pointer(void)", 0x4378, 0);
        MemberRecord stateNested = SourceField("F:UIState.Nested", uiState, "Nested", nested.Signature, nested.Signature, 0x4380, 33);
        MemberRecord modulePointer = SourceField("F:UIModule.UIModuleHelpers", uiModule, "UIModuleHelpers", "void*", "pointer(void)", 0xFEC88, 8);
        MemberRecord generatedBookkeeping = new() { Id = "F:UIModule.StructSize", ContainingTypeId = uiModule.Id, Name = "StructSize", Kind = "Field", Type = "int", TypeShape = "int", SourcePath = "UIModule.InteropGenerator.g.cs", Origin = "generated" };
        MemberRecord unknownGeneratedStorage = new() { Id = "F:UnknownGeneratedStorage.Unknown", ContainingTypeId = unknownGeneratedOwner.Id, Name = "Unknown", Kind = "Field", Type = "int", TypeShape = "int", Origin = "generated" };
        MemberRecord nativeCall = new()
        {
            Id = "M:UIModule.Update",
            ContainingTypeId = uiModule.Id,
            Name = "Update",
            Kind = "Method",
            Type = "void",
            TypeShape = "void",
            ReturnType = "void",
            Signature = "global::SourceLayoutViews.UIModule.Update()",
            BindingKind = "member",
            BindingAddress = "48 8B C4 C3",
            BindingSignature = "member Update",
            IsStatic = false,
            Origin = "source"
        };
        var ir = new IrDocument { Types = [nested, uiState, uiModule, unknownGeneratedOwner], Members = [nestedValue, nestedBytes, unsupported, statePointer, stateNested, modulePointer, generatedBookkeeping, unknownGeneratedStorage, nativeCall] };
        string output = Path.Combine(Path.GetTempPath(), "andromeda-ffxiv-api-regression-source-layout-views");
        if (Directory.Exists(output)) Directory.Delete(output, recursive: true);
        EmissionResult result = RustEmitter.Emit(ir, output);
        string generated = string.Join("\n", Directory.GetFiles(result.RustRoot, "*.rs", SearchOption.AllDirectories).Select(File.ReadAllText));
        Check(result.Coverage.Types.Where(record => record.Id is "T:UIState" or "T:UIModule").All(record => record.Status == "emitted") && result.Coverage.Types.Single(record => record.Id == nested.Id).Status == "partial", "source explicit views distinguish pending fields");
        Check(generated.Contains("pub struct UIStateView<'a>", StringComparison.Ordinal) && generated.Contains("SOURCE_DECLARED_EXTENT: usize = 107520", StringComparison.Ordinal), "UIState source view extent");
        Check(generated.Contains("UNK4378_SOURCE_OFFSET: usize = 17272", StringComparison.Ordinal) && generated.Contains("from_address_range", StringComparison.Ordinal), "source offset constants and bounded address range");
        Check(generated.Contains("pub struct UIModuleView<'a>", StringComparison.Ordinal) && generated.Contains("pub struct UIStateView<'a>", StringComparison.Ordinal) && !generated.Contains("pub struct UIModuleBytes", StringComparison.Ordinal) && !generated.Contains("pub struct UIStateBytes", StringComparison.Ordinal) && !generated.Contains("[u8; 1043600]", StringComparison.Ordinal) && !generated.Contains("[u8; 107520]", StringComparison.Ordinal), "large UI records avoid stack transport");
        Check(generated.Contains("pub fn nested(&self) -> core::option::Option<crate::native::client::source_layout_views::Nested33Bytes>", StringComparison.Ordinal), "nested source descriptor uses owned typed transport");
        Check(generated.Contains("pub fn unsupported_bytes(&self) -> core::option::Option<&'a [u8]>", StringComparison.Ordinal), "unsupported source field remains bounded raw view");
        Check(generated.Contains("not the field extent", StringComparison.Ordinal) && generated.Contains("bounded-source-bytes-not-field-extent", StringComparison.Ordinal), "raw span is not labeled as field extent");
        Check(result.Coverage.Members.Single(record => record.Id == unsupported.Id).Reason == "source-field-raw-byte-pending", "unsupported source field remains pending");
        Check(result.Coverage.Members.Single(record => record.Id == nativeCall.Id).Status == "callable-emitted", "source descriptor pointer receiver callable closure");
        Check(result.Coverage.Members.Single(record => record.Id == generatedBookkeeping.Id).Status == "rejected", "generated bookkeeping without source offset remains non-storage");
        Check(result.Coverage.Types.Single(record => record.Id == unknownGeneratedOwner.Id).Status == "rejected", "unknown generated no-offset storage fails closed");
        Check(result.Coverage.Types.Single(record => record.Id == uiState.Id).Reason.Contains("no-measured-native-alignment-or-stride", StringComparison.Ordinal), "source view does not claim measured alignment");
        Check(result.Coverage.Types.Single(record => record.Id == uiState.Id).Reason.Contains("declared-extent", StringComparison.Ordinal), "source declared extent retained");
    }

    private static void CandidatePrintMessageLogInfoFixture()
    {
        const string ownerSignature = "global::FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureLogModule";
        TypeRecord owner = new()
        {
            Id = "T:candidate-rapture-log", Name = "RaptureLogModule", Namespace = "FFXIVClientStructs.FFXIV.Client.UI.Misc",
            Signature = ownerSignature, Kind = "struct", Classification = "native-source", Origin = "source", LayoutKind = "sequential",
            EffectiveSize = 8, EffectiveStride = 8, Alignment = 8
        };
        TypeRecord logInfo = new()
        {
            Id = CandidateChatSelection.LogInfoTypeId, Name = "LogInfo", Namespace = "FFXIVClientStructs.FFXIV.Client.UI.Misc",
            Signature = CandidateChatSelection.LogInfoSignature, Kind = "struct", Classification = "native-source", Origin = "source", LayoutKind = "explicit",
            DeclaredSize = 2, EffectiveSize = 2, EffectiveStride = 2, Alignment = 2,
            SourceSha256 = CandidateChatSelection.PinnedSourceHash,
            LayoutSizeEvidence = "il-sizeof", LayoutStrideEvidence = "array-index-stride-pinned", LayoutAlignmentEvidence = "embedding-offset-pack128"
        };
        MemberRecord value = new() { Id = "F:candidate-log-info.Value", ContainingTypeId = logInfo.Id, Name = "Value", Kind = "Field", Type = "ushort", TypeShape = "ushort", Origin = "source", FieldOffset = 0, FieldOffsetVerified = true };
        ParameterRecord Parameter(string name, string type, string shape) => new() { Name = name, Type = type, TypeShape = shape, RefKind = "None" };
        MemberRecord print = new()
        {
            Id = CandidateChatSelection.PrintMessageId, ContainingTypeId = owner.Id, Name = "PrintMessage", Kind = "Method", MethodKind = "Ordinary",
            Type = "uint", TypeShape = "uint", ReturnType = "uint", BindingKind = "member", BindingAddress = "E8 ?? ?? ?? ?? 44 39 AE ?? ?? ?? ?? 7E",
            AutoRelativeFollow = true, IsStatic = false, Origin = "source", Parameters = [
                Parameter("logInfo", logInfo.Signature, logInfo.Signature), Parameter("senderName", "void*", "pointer(void)"),
                Parameter("message", "void*", "pointer(void)"), Parameter("timestamp", "int", "int"), Parameter("silent", "bool", "bool")
            ]
        };
        string output = Path.Combine(Path.GetTempPath(), "andromeda-ffxiv-api-regression-candidate-print-message");
        if (Directory.Exists(output)) Directory.Delete(output, recursive: true);
        MemberRecord unselected = new() { Id = "M:candidate-unselected", ContainingTypeId = owner.Id, Name = "Other", Kind = "Method", Type = "void", TypeShape = "void", ReturnType = "void", BindingKind = "member", BindingAddress = "C3", IsStatic = false, Origin = "source" };
        EmissionResult result = RustEmitter.EmitCandidate(new IrDocument { Types = [owner, logInfo], Members = [value, print, unselected] }, output, new[] { print.Id }.ToHashSet(StringComparer.Ordinal));
        string generated = string.Join("\n", Directory.GetFiles(result.RustRoot, "*.rs", SearchOption.AllDirectories).Select(File.ReadAllText));
        Check(result.Coverage.Members.Single(record => record.Id == print.Id).Status == "callable-emitted", "candidate PrintMessage selected coverage");
        Check(result.Coverage.Members.Single(record => record.Id == unselected.Id).Status == "candidate-excluded", "candidate selection excludes incidental callable");
        Check(generated.Contains("pub struct LogInfo", StringComparison.Ordinal) && generated.Contains("pub value: u16", StringComparison.Ordinal), "candidate LogInfo emits witnessed native value");
        Check(CompactRust(generated).Contains(CompactRust("unsafe extern \"win64\" fn(*mut Self, u16, *mut core::ffi::c_void, *mut core::ffi::c_void, i32, u8,) -> u32"), StringComparison.Ordinal), "candidate PrintMessage receiver-first ABI");
    }

    private static void CandidatePrintMessageWitnessNegativeFixture()
    {
        TypeRecord logInfo = new()
        {
            Id = CandidateChatSelection.LogInfoTypeId, Name = "LogInfo", Namespace = "FFXIVClientStructs.FFXIV.Client.UI.Misc",
            Signature = CandidateChatSelection.LogInfoSignature, Kind = "struct", Classification = "native-source", Origin = "source", LayoutKind = "explicit",
            DeclaredSize = 2, EffectiveSize = 2, EffectiveStride = 2, Alignment = 2, SourceSha256 = "0" + CandidateChatSelection.PinnedSourceHash[1..],
            LayoutSizeEvidence = "il-sizeof", LayoutStrideEvidence = "array-index-stride-pinned", LayoutAlignmentEvidence = "embedding-offset-pack128"
        };
        TypeRecord owner = new() { Id = "T:candidate-negative-owner", Name = "RaptureLogModule", Namespace = "FFXIVClientStructs.FFXIV.Client.UI.Misc", Signature = "global::FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureLogModule", Kind = "struct", Classification = "native-source", Origin = "source", LayoutKind = "sequential", EffectiveSize = 8, EffectiveStride = 8, Alignment = 8 };
        MemberRecord value = new() { Id = "F:candidate-negative-log-info.Value", ContainingTypeId = logInfo.Id, Name = "Value", Kind = "Field", Type = "ushort", TypeShape = "ushort", Origin = "source", FieldOffset = 0, FieldOffsetVerified = true };
        MemberRecord print = new() { Id = CandidateChatSelection.PrintMessageId, ContainingTypeId = owner.Id, Name = "PrintMessage", Kind = "Method", Type = "uint", TypeShape = "uint", ReturnType = "uint", BindingKind = "member", BindingAddress = "C3", IsStatic = false, Origin = "source", Parameters = [new ParameterRecord { Name = "logInfo", Type = logInfo.Signature, TypeShape = logInfo.Signature }] };
        string output = Path.Combine(Path.GetTempPath(), "andromeda-ffxiv-api-regression-candidate-print-message-negative");
        if (Directory.Exists(output)) Directory.Delete(output, recursive: true);
        bool rejected = false;
        try { RustEmitter.EmitCandidate(new IrDocument { Types = [owner, logInfo], Members = [value, print] }, output, new[] { print.Id }.ToHashSet(StringComparer.Ordinal)); }
        catch (InvalidOperationException error) when (error.Message.Contains("pinned source hash", StringComparison.Ordinal)) { rejected = true; }
        Check(rejected, "candidate PrintMessage rejects stale LogInfo source witness");
    }

    private static void LegacySelectionCliFixture()
    {
        string repository = FindRepositoryRoot();
        string phase3 = Path.Combine(repository, "target", "plugin-lifecycle", "phase3-generator");
        string selection = Path.Combine(phase3, "metadata-supplement", "selection.v1.json");
        string output = Path.Combine(repository, "target", "discordbridge-generator", "legacy-purpose-" + Guid.NewGuid().ToString("N"));
        Check(File.Exists(selection), "legacy purpose-less selection fixture is present");
        Directory.CreateDirectory(output);

        string ir = Path.Combine(phase3, "baseline", "ir.v2.json");
        string coverage = Path.Combine(phase3, "callback-compatibility", "coverage.json");
        string routing = Path.Combine(phase3, "remediation-final", "contract", "frozen-routing.v1.json");
        string semantic = Path.Combine(phase3, "proof", "frozen-semantic-baseline.jsonl");
        string metadata = Path.Combine(repository, "andromeda-ffxiv-api", "src", "native", "binding_metadata");
        string support = Path.Combine(repository, "andromeda-ffxiv-api", "src", "native", "support", "mod.rs");
        string[] args = [
            "--ir", ir, "--emit", "--skip-rust-check", "--emit-candidate-metadata",
            "--candidate-coverage", coverage, "--candidate-selection", selection,
            "--candidate-baseline-routing", routing, "--candidate-baseline-semantic", semantic,
            "--candidate-baseline-metadata", metadata, "--output", output, "--support", support
        ];
        int exit = Program.Main(args);
        Check(exit == 0, "legacy purpose-less candidate CLI succeeds");
        string manifestPath = Path.Combine(output, "candidate-manifest.json");
        string metadataPath = Path.Combine(output, "candidate-metadata.rs");
        Check(File.Exists(manifestPath) && File.Exists(metadataPath), "legacy candidate CLI writes observable metadata");
        using (JsonDocument manifest = JsonDocument.Parse(File.ReadAllText(manifestPath)))
        {
            JsonElement root = manifest.RootElement;
            Check(root.GetProperty("selectedIds").GetArrayLength() == 3, "legacy selection keeps its three selected IDs");
            Check(root.GetProperty("excludedIncidentalCallableCount").GetInt32() == 540, "legacy selection keeps historical exclusion count");
            Check(root.GetProperty("coverageSha256").GetString() == Sha256File(coverage), "legacy selection uses supplied historical coverage");
        }
        Check(!File.Exists(Path.Combine(output, "candidate-replay-coverage.json")), "legacy selection does not switch to fresh replay coverage");
        File.WriteAllText(Path.Combine(output, "legacy-cli-evidence.json"), System.Text.Json.JsonSerializer.Serialize(new
        {
            cwd = Directory.GetCurrentDirectory(), process = Environment.ProcessPath, exit,
            dotnetCliHome = Environment.GetEnvironmentVariable("DOTNET_CLI_HOME"), nugetPackages = Environment.GetEnvironmentVariable("NUGET_PACKAGES"),
            args
        }, new System.Text.Json.JsonSerializerOptions { WriteIndented = true }) + "\n");

        string malformedSelection = Path.Combine(output, "malformed-selection.json");
        File.WriteAllText(malformedSelection, "{\n  \"schemaVersion\": 1,\n  \"discriminator\": \"andromeda.candidate-binding-metadata.v1\",\n  \"purpose\": 7,\n  \"selectedIds\": []\n}\n");
        string[] malformedArgs = args.ToArray();
        malformedArgs[Array.IndexOf(malformedArgs, "--candidate-selection") + 1] = malformedSelection;
        malformedArgs[Array.IndexOf(malformedArgs, "--output") + 1] = Path.Combine(output, "malformed-output");
        Check(Program.Main(malformedArgs) == 1, "malformed explicit candidate purpose fails closed");
    }

    private static string FindRepositoryRoot()
    {
        for (DirectoryInfo? directory = new(Directory.GetCurrentDirectory()); directory is not null; directory = directory.Parent)
            if (File.Exists(Path.Combine(directory.FullName, ".git", "HEAD")) || Directory.Exists(Path.Combine(directory.FullName, ".git"))) return directory.FullName;
        throw new InvalidOperationException("repository root not found for legacy CLI fixture");
    }

    private static string Sha256File(string path)
    {
        using FileStream stream = File.OpenRead(path);
        return Convert.ToHexString(System.Security.Cryptography.SHA256.HashData(stream)).ToLowerInvariant();
    }

    private static void RequiredRouteEmission()
    {
        const string framework = "global::FFXIVClientStructs.FFXIV.Client.System.Framework.Framework";
        const string taskManager = "global::FFXIVClientStructs.FFXIV.Client.System.Framework.TaskManager";
        const string jobPool = "global::FFXIVClientStructs.FFXIV.Client.System.Framework.TaskManager.JobPool";
        const string uiModule = "global::FFXIVClientStructs.FFXIV.Client.UI.UIModule";
        const string uiInterface = "global::FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface";
        const string agentModule = "global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentModule";
        const string agentLobby = "global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentLobby";
        const string agentInterface = "global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface";
        const string agentId = "global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentId";
        TypeRecord Framework(string id, string name, string signature, int size, int alignment, string origin = "generated")
            => new() { Id = id, Name = name, Namespace = "FFXIVClientStructs.FFXIV.Client.Test", Signature = signature, Kind = "struct", Classification = "native-generated", Origin = origin, LayoutKind = "explicit", EffectiveSize = size, EffectiveStride = size, Alignment = alignment };
        TypeRecord source(string id, string name, string signature, int extent)
            => new() { Id = id, Name = name, Namespace = "FFXIVClientStructs.FFXIV.Client.Test", Signature = signature, Kind = "struct", Classification = "native-source", Origin = "source", LayoutKind = "explicit", DeclaredSize = extent, SourcePath = "FFXIVClientStructs/FFXIV/Client/Test/Route.cs" };
        TypeRecord frameworkType = Framework("T:route-framework", "Framework", framework, 13784, 8);
        TypeRecord taskType = Framework("T:route-task", "TaskManager", taskManager, 16, 8);
        TypeRecord poolType = Framework("T:route-pool", "JobPool", jobPool, 76, 8, "source");
        TypeRecord uiType = source("T:route-ui", "UIModule", uiModule, 32);
        TypeRecord uiInterfaceType = source("T:route-ui-interface", "UIModuleInterface", uiInterface, 8);
        TypeRecord agentModuleType = source("T:route-agent-module", "AgentModule", agentModule, 16);
        TypeRecord lobbyType = source("T:route-agent-lobby", "AgentLobby", agentLobby, 0x23D8);
        TypeRecord agentInterfaceType = source("T:route-agent-interface", "AgentInterface", agentInterface, 8);
        TypeRecord agentIdType = new() { Id = "T:route-agent-id", Name = "AgentId", Namespace = "FFXIVClientStructs.FFXIV.Client.Test", Signature = agentId, Kind = "enum", Classification = "native-source", Origin = "source", EnumUnderlyingType = "uint" };
        MemberRecord pool = RouteField("F:route-pool.Handle", poolType, "Handle", "nint", 64);
        MemberRecord poolInitialized = RouteField("F:route-pool.Initialized", poolType, "Initialized", "bool", 0);
        MemberRecord poolThreadCount = RouteField("F:route-pool.ThreadCount", poolType, "ThreadCount", "int", 16);
        MemberRecord poolThreads = RouteField("F:route-pool.Threads", poolType, "Threads", "void*", 8);
        MemberRecord poolUnk38 = RouteField("F:route-pool.Unk38", poolType, "Unk38", "int", 56);
        MemberRecord poolUnk48 = RouteField("F:route-pool.Unk48", poolType, "Unk48", "int", 72);
        MemberRecord taskPool = RouteField("F:route-task.Pool", taskType, "Pool", jobPool, 0);
        MemberRecord frameworkTask = RouteField("F:route-framework.TaskManager", frameworkType, "TaskManager", taskManager, 5888);
        MemberRecord instance = RouteBinding("M:route-framework.Instance", frameworkType, "Instance", "static-address", "48 8B 1D ?? ?? ?? ??", framework + "*", "pointer(" + framework + ")");
        MemberRecord tick = RouteBinding("M:route-framework.Tick", frameworkType, "Tick", "virtual", null, "bool", "bool", 4);
        MemberRecord getAgentModule = RouteBinding("M:route-ui-interface.GetAgentModule", uiInterfaceType, "GetAgentModule", "virtual", null, agentModule + "*", "pointer(" + agentModule + ")", 37);
        MemberRecord getAgent = RouteBinding("M:route-agent-module.GetAgentByInternalId", agentModuleType, "GetAgentByInternalId", "member", "E8 ?? ?? ?? ?? 83 7B 48 00", agentInterface + "*", "pointer(" + agentInterface + ")", parameters: [new ParameterRecord { Name = "agentId", Type = agentId, TypeShape = agentId }]);
        MemberRecord lobbyLoggedIn = RouteField("F:route-agent-lobby.IsLoggedIn", lobbyType, "IsLoggedIn", "bool", 0x12D8);
        frameworkType.DependencyEdges = [new DependencyEdgeRecord { Kind = "by-value", TargetId = taskType.Id, TypeDisplay = taskManager }];
        taskType.DependencyEdges = [new DependencyEdgeRecord { Kind = "by-value", TargetId = poolType.Id, TypeDisplay = jobPool }];
        string output = Path.Combine(Path.GetTempPath(), "andromeda-ffxiv-api-regression-required-routes");
        if (Directory.Exists(output)) Directory.Delete(output, recursive: true);
        poolType = new TypeRecord { Id = poolType.Id, Name = poolType.Name, Namespace = poolType.Namespace, Signature = poolType.Signature, Kind = poolType.Kind, Classification = poolType.Classification, Origin = poolType.Origin, LayoutKind = poolType.LayoutKind, DeclaredSize = 76, EffectiveSize = 76, EffectiveStride = 76, Alignment = 8, SourcePath = "FFXIVClientStructs/FFXIV/Client/System/Framework/TaskManager.cs" };
        taskPool = RouteField("F:route-task.Pool", taskType, "Pool", jobPool, 8);
        taskType = new TypeRecord { Id = taskType.Id, Name = taskType.Name, Namespace = taskType.Namespace, Signature = taskType.Signature, Kind = taskType.Kind, Classification = taskType.Classification, Origin = taskType.Origin, LayoutKind = taskType.LayoutKind, EffectiveSize = 112, EffectiveStride = 112, Alignment = 8, DependencyEdges = [new DependencyEdgeRecord { Kind = "by-value", TargetId = poolType.Id, TypeDisplay = jobPool }] };
        frameworkTask = RouteField("F:route-framework.TaskManager", frameworkType, "TaskManager", taskManager, 5888);
        var ir = new IrDocument { Types = [frameworkType, taskType, poolType, uiType, uiInterfaceType, agentModuleType, lobbyType, agentInterfaceType, agentIdType], Members = [pool, poolInitialized, poolThreadCount, poolThreads, poolUnk38, poolUnk48, taskPool, frameworkTask, instance, tick, getAgentModule, getAgent, lobbyLoggedIn] };
        EmissionResult result = RustEmitter.Emit(ir, output);
        string generated = string.Join("\n", Directory.GetFiles(result.RustRoot, "*.rs", SearchOption.AllDirectories).Select(File.ReadAllText));
        foreach (string id in new[] { instance.Id, tick.Id, getAgentModule.Id, getAgent.Id })
            Check(result.Coverage.Members.Single(member => member.Id == id).Status == "callable-emitted", "required route emitted: " + id);
        Check(generated.Replace("\r\n", "\n", StringComparison.Ordinal).Contains("    prepared.revalidate(context)\n", StringComparison.Ordinal) &&
            !generated.Contains("Ok(Some(prepared.data()))", StringComparison.Ordinal),
            "static accessors return the revalidated optional pointer rather than a cached value or null panic");
        int receiverMarker = generated.IndexOf("source-name: GetAgentModule", StringComparison.Ordinal);
        Check(receiverMarker >= 0 && generated.IndexOf("__andromeda_receiver: *mut Self", receiverMarker, StringComparison.Ordinal) >= 0, "UIModule interface route is receiver-first");
        Check(receiverMarker >= 0 && generated.IndexOf("revalidate(context)", receiverMarker, StringComparison.Ordinal) >= 0 && generated.IndexOf("adjusted_receiver()", receiverMarker, StringComparison.Ordinal) >= 0, "virtual receiver route revalidates context and preserves base adjustment");
        Check(result.Coverage.Types.Single(type => type.Id == poolType.Id).Status is "emitted" or "partial", "opaque JobPool extent emitted");
        Check(generated.Contains("pub struct JobPoolBytes", StringComparison.Ordinal) && generated.Contains("pub __storage: [u8; 76]", StringComparison.Ordinal), "JobPool uses opaque storage, not a by-value structural model");
        Check(result.Coverage.Types.Single(type => type.Id == lobbyType.Id).Status == "emitted", "AgentLobby layout witness emitted");
        Check(generated.Contains("SOURCE_DECLARED_EXTENT: usize = 76", StringComparison.Ordinal) && poolType.EffectiveStride == 76, "actual JobPool extent and stride are retained");
        Check(generated.Contains("JobPoolBytes", StringComparison.Ordinal), "actual JobPool uses descriptor transport");
        Check(result.Coverage.Types.Single(type => type.Id == poolType.Id).Reason.Contains("declared-extent:76", StringComparison.Ordinal), "actual JobPool declared extent is recorded");
    }

    private static MemberRecord RouteField(string id, TypeRecord owner, string name, string type, int offset)
        => new() { Id = id, ContainingTypeId = owner.Id, Name = name, Kind = "Field", Type = type, TypeShape = type, FieldOffset = offset, FieldOffsetVerified = true, Origin = owner.Origin };

    private static MemberRecord RouteBinding(string id, TypeRecord owner, string name, string kind, string? address, string returnType, string returnShape, int? slot = null, List<ParameterRecord>? parameters = null)
        => new() { Id = id, ContainingTypeId = owner.Id, Name = name, Kind = "Method", MethodKind = "Ordinary", Type = returnType, TypeShape = returnShape, ReturnType = returnType, BindingKind = kind, BindingAddress = address, BindingSignature = kind + ";" + name, VtableSlot = slot, Parameters = parameters ?? [], IsStatic = kind == "static-address", Origin = owner.Origin };

    private static void SourceAliasNamingFixture()
    {
        TypeRecord Parent(string id, string name) => new() { Id = id, Name = name, Namespace = "FFXIVClientStructs.FFXIV.Client.Test", Signature = "global::SourceAliasNaming." + name, Kind = "struct", Classification = "native-source", Origin = "source", LayoutKind = "explicit", DeclaredSize = 8, SourcePath = "FFXIVClientStructs/FFXIV/Client/Test/" + name + ".cs" };
        TypeRecord first = Parent("T:alias-first", "FirstBase");
        TypeRecord second = Parent("T:alias-second", "SecondBase");
        TypeRecord third = Parent("T:alias-third", "ThirdBase");
        TypeRecord owner = new() { Id = "T:alias-owner", Name = "AliasOwner", Namespace = "FFXIVClientStructs.FFXIV.Client.Test", Signature = "global::SourceAliasNaming.AliasOwner", Kind = "struct", Classification = "native-source", Origin = "source", LayoutKind = "explicit", DeclaredSize = 16, SourcePath = "FFXIVClientStructs/FFXIV/Client/Test/AliasOwner.cs", Inheritance = [new InheritanceRecord { BaseTypeId = first.Id, Declared = true, EffectiveOffset = 0 }, new InheritanceRecord { BaseTypeId = second.Id, Declared = true, EffectiveOffset = 0 }, new InheritanceRecord { BaseTypeId = third.Id, Declared = true, EffectiveOffset = 0 }] };
        MemberRecord Field(TypeRecord type, string id, string name, string shape) => new() { Id = id, ContainingTypeId = type.Id, Name = name, Kind = "Field", Type = shape, TypeShape = shape, FieldOffset = 0, FieldOffsetVerified = true, Attributes = ["FieldOffset(0)"], Origin = "source" };
        var members = new List<MemberRecord>
        {
            Field(first, "F:alias-first.VirtualTable", "VirtualTable", "void*"),
            Field(second, "F:alias-second.VirtualTable", "VirtualTable", "int*"),
            Field(third, "F:alias-third.VirtualTableAt_0", "VirtualTableAt_0", "byte*"),
            Field(first, "F:alias-first.FooBar", "FooBar", "int"),
            Field(second, "F:alias-second.Foo_Bar", "Foo_Bar", "short")
        };
        string output = Path.Combine(Path.GetTempPath(), "andromeda-ffxiv-api-regression-source-aliases");
        if (Directory.Exists(output)) Directory.Delete(output, recursive: true);
        EmissionResult result = RustEmitter.Emit(new IrDocument { Types = [first, second, third, owner], Members = members }, output);
        string generated = File.ReadAllText(Directory.GetFiles(result.RustRoot, "alias_owner.rs", SearchOption.AllDirectories).Single());
        int viewStart = generated.IndexOf("pub struct AliasOwnerView", StringComparison.Ordinal);
        int bytesStart = generated.IndexOf("pub struct AliasOwnerBytes", StringComparison.Ordinal);
        string viewText = generated[viewStart..bytesStart];
        string[] accessors = System.Text.RegularExpressions.Regex.Matches(viewText, @"pub fn ([a-z][a-z0-9_]*)\(")
            .Select(match => match.Groups[1].Value).ToArray();
        Check(accessors.Length == accessors.Distinct(StringComparer.Ordinal).Count(), "source-view normalized accessor names are unique");
        Check(generated.Contains("source-name: VirtualTable", StringComparison.Ordinal) && generated.Contains("source-name: VirtualTableAt_0", StringComparison.Ordinal), "conflicting inherited storage aliases are preserved");
        Check(generated.Contains("virtual_table_at_0", StringComparison.Ordinal) && generated.Contains("virtual_table_at_0_at_0", StringComparison.Ordinal), "suffix collision receives a deterministic second suffix");
        Check(result.Coverage.Types.Single(record => record.Id == owner.Id).Reason.Contains("storage-aliases:0[", StringComparison.Ordinal), "storage alias coverage records conflicting type/extent origins");
        Check(result.Coverage.Types.Single(record => record.Id == owner.Id).Status == "partial", "distinct inherited offsets remain emitted");
    }

    private static void AddressProjectionFixture()
    {
        TypeRecord Source(string id, string name, string ns, string signature, int extent, string path, List<InheritanceRecord>? inheritance = null)
            => new() { Id = id, Name = name, Namespace = ns, Signature = signature, Kind = "struct", Classification = "native-source", Origin = "source", LayoutKind = "explicit", DeclaredSize = extent, SourcePath = path, Inheritance = inheritance ?? [] };
        const string clientSystem = "FFXIVClientStructs.FFXIV.Client.System.Framework";
        const string clientUi = "FFXIVClientStructs.FFXIV.Client.UI";
        const string clientAgent = "FFXIVClientStructs.FFXIV.Client.UI.Agent";
        const string network = "FFXIVClientStructs.FFXIV.Application.Network";
        TypeRecord framework = Source("T:projection-framework", "Framework", clientSystem, "global::FFXIVClientStructs.FFXIV.Client.System.Framework.Framework", 16, "FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs");
        TypeRecord ui = Source("T:projection-ui", "UIModule", clientUi, "global::FFXIVClientStructs.FFXIV.Client.UI.UIModule", 16, "FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs", [new InheritanceRecord { BaseTypeId = "T:projection-ui-interface", Declared = true, EffectiveOffset = 0 }]);
        TypeRecord uiInterface = Source("T:projection-ui-interface", "UIModuleInterface", clientUi, "global::FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface", 8, "FFXIVClientStructs/FFXIV/Client/UI/UIModuleInterface.cs");
        TypeRecord agentModule = Source("T:projection-agent-module", "AgentModule", clientAgent, "global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentModule", 16, "FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentModule.cs");
        TypeRecord agentInterface = Source("T:projection-agent-interface", "AgentInterface", clientAgent, "global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface", 8, "FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentInterface.cs");
        TypeRecord logout = Source("T:projection-logout", "LogoutCallbackInterface", network, "global::FFXIVClientStructs.FFXIV.Application.Network.LogoutCallbackInterface", 8, "FFXIVClientStructs/FFXIV/Application/Network/LogoutCallbackInterface.cs");
        TypeRecord lobby = Source("T:projection-lobby", "AgentLobby", clientAgent, "global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentLobby", 32, "FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentLobby.cs", [new InheritanceRecord { BaseTypeId = agentInterface.Id, Declared = true, EffectiveOffset = 0 }, new InheritanceRecord { BaseTypeId = logout.Id, Declared = true, EffectiveOffset = 8 }]);
        MemberRecord PointerField(string id, TypeRecord owner, string name, string type, int offset)
            => new() { Id = id, ContainingTypeId = owner.Id, Name = name, Kind = "Field", Type = type, TypeShape = "pointer(" + type.TrimEnd('*') + ")", FieldOffset = offset, FieldOffsetVerified = true, Attributes = [$"FieldOffset({offset})"], Origin = "source" };
        var members = new List<MemberRecord>
        {
            PointerField("F:projection-framework.UIModule", framework, "UIModule", ui.Signature + "*", 8),
            PointerField("F:projection-agent-module.UIModule", agentModule, "UIModule", ui.Signature + "*", 8),
        };
        string output = Path.Combine(Path.GetTempPath(), "andromeda-ffxiv-api-regression-address-projection");
        if (Directory.Exists(output)) Directory.Delete(output, recursive: true);
        EmissionResult result = RustEmitter.Emit(new IrDocument { Types = [framework, ui, uiInterface, agentModule, agentInterface, logout, lobby], Members = members }, output);
        string rustRoot = result.RustRoot;
        string fixture = """
use crate::native::application::network::LogoutCallbackInterfaceAddressView;
use crate::native::client::system::framework::{FrameworkAddressView};
use crate::native::client::ui::{UIModuleAddressView, UIModuleInterfaceAddressView};
use crate::native::client::ui::agent::{AgentInterfaceAddressView, AgentLobbyAddressView, AgentModuleAddressView};

#[test]
fn preserves_original_addresses_and_bounds() {
    let mut storage = [0u8; 128];
    let original = storage.as_mut_ptr();
    unsafe {
        let ui = original.add(32);
        let agent_module = original.add(48);
        let lobby = original.add(64);
        core::ptr::write_unaligned(original.add(8).cast::<*mut crate::native::client::ui::UIModule>(), ui.cast());
        core::ptr::write_unaligned(agent_module.add(8).cast::<*mut crate::native::client::ui::UIModule>(), ui.cast());
        let framework = FrameworkAddressView::from_address(original, 16).unwrap();
        assert_eq!(framework.address(), original);
        assert_eq!(framework.ui_module_address(), Some(ui.cast()));
        assert!(FrameworkAddressView::from_address(core::ptr::null_mut(), 16).is_none());
        assert!(FrameworkAddressView::from_address(original, 15).is_none());
        let ui_view = UIModuleAddressView::from_address(ui, 16).unwrap();
        assert_eq!(ui_view.address(), ui);
        assert_eq!(ui_view.base_ui_module_interface(), Some(ui.cast()));
        let agent_view = AgentModuleAddressView::from_address(agent_module, 16).unwrap();
        assert_eq!(agent_view.ui_module_address(), Some(ui.cast()));
        let lobby_view = AgentLobbyAddressView::from_address(lobby, 32).unwrap();
        assert_eq!(lobby_view.base_agent_interface(), Some(lobby.cast()));
        assert_eq!(lobby_view.base_logout_callback_interface(), Some(lobby.add(8).cast()));
        assert!(AgentLobbyAddressView::from_address(lobby, 31).is_none());
        let _ = AgentInterfaceAddressView::from_address(lobby, 8).unwrap();
        let _ = LogoutCallbackInterfaceAddressView::from_address(lobby.add(8), 8).unwrap();
    }
}
""";
        File.WriteAllText(Path.Combine(rustRoot, "src", "receiver_fixture.rs"), fixture);
        string lib = Path.Combine(rustRoot, "src", "lib.rs");
        File.AppendAllText(lib, "\n#[cfg(test)] mod receiver_fixture;\n");
        string binary = Path.Combine(output, "receiver-fixture");
        var process = new System.Diagnostics.Process { StartInfo = new System.Diagnostics.ProcessStartInfo("rustc") { WorkingDirectory = rustRoot, RedirectStandardOutput = true, RedirectStandardError = true, UseShellExecute = false } };
        process.StartInfo.ArgumentList.Add("--edition=2024"); process.StartInfo.ArgumentList.Add("--test"); process.StartInfo.ArgumentList.Add("src/lib.rs"); process.StartInfo.ArgumentList.Add("-o"); process.StartInfo.ArgumentList.Add(binary);
        process.Start(); string stdout = process.StandardOutput.ReadToEnd(); string stderr = process.StandardError.ReadToEnd(); process.WaitForExit();
        if (process.ExitCode != 0) throw new InvalidOperationException("address projection fixture failed to compile: " + stdout + stderr);
        using var run = new System.Diagnostics.Process { StartInfo = new System.Diagnostics.ProcessStartInfo(binary) { RedirectStandardOutput = true, RedirectStandardError = true, UseShellExecute = false } };
        run.Start(); string runOutput = run.StandardOutput.ReadToEnd(); string runError = run.StandardError.ReadToEnd(); run.WaitForExit();
        if (run.ExitCode != 0) throw new InvalidOperationException("address projection fixture failed: " + runOutput + runError);
    }

    private static MemberRecord SourceField(string id, TypeRecord owner, string name, string type, string shape, int offset, int span)
        => new() { Id = id, ContainingTypeId = owner.Id, Name = name, Kind = "Field", Type = type, TypeShape = shape, FieldOffset = offset, FieldOffsetVerified = false, Attributes = [$"FieldOffset({offset})"], Origin = "source", FixedLength = shape.StartsWith("array(", StringComparison.Ordinal) ? span : null, ElementType = shape.StartsWith("array(", StringComparison.Ordinal) ? "byte" : "" };

    private static TypeRecord EmissionType(string id, string name, string signature, int arity, int? size, int? alignment, string origin, List<string>? arguments = null, string definition = "") => new() { Id = id, Name = name, Namespace = "FFXIVClientStructs.FFXIV.Client.GenericEmission", Signature = signature, GenericArity = arity, IsGenericInstance = origin == "generic-instance", GenericDefinitionId = definition, GenericArguments = arguments ?? [], Kind = "struct", Classification = "native-source", Origin = origin, LayoutKind = "sequential", EffectiveSize = size, EffectiveStride = size, Alignment = alignment, LayoutEvidence = size is null ? "pending" : "regression-witness", StrideEvidence = size is null ? "pending" : "regression-witness" };
    private static MemberRecord EmissionField(string id, TypeRecord owner, string name, string type, int offset, bool verified) => new() { Id = id, ContainingTypeId = owner.Id, GenericDefinitionMemberId = owner.IsGenericInstance ? "F:" + owner.GenericDefinitionId + "." + name : "", Name = name, Kind = "Field", Type = type, TypeShape = type, FieldOffset = offset, FieldOffsetVerified = verified, Origin = owner.Origin };

    private static void Check(bool condition, string name)
    {
        if (!condition) throw new InvalidOperationException("regression failed: " + name);
    }

    private static string CompactRust(string value) => string.Concat(value.Where(character => !char.IsWhiteSpace(character))).Replace(",>", ">", StringComparison.Ordinal);

    private static TypeRecord SyntheticType(string id, string name, string signature, string kind) => new() { Id = id, Name = name, Namespace = "FFXIVClientStructs.FFXIV.Client.Test", Signature = signature, Kind = kind, Classification = "native-source", LayoutKind = "explicit", EffectiveSize = 8, Alignment = 8 };
}
