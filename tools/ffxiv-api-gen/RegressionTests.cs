using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;

namespace Andromeda.FfxivApiGen;

internal static class RegressionTests
{
    public static void Run()
    {
        RustCheckConfiguration();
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
        LegacyDescriptorClassification();
        ExternalSupportFormattingIsolation();
        DescriptorArrayTransportFixture();
        SourceExplicitLayoutViewFixture();
        CApiEmitter.RunRegressionTests();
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
        Check(generated.Contains("Option<[crate::native::client::descriptor_fixture::FooBytes; 2]>", StringComparison.Ordinal), "descriptor array maps to byte transport recursively");
        Check(!generated.Contains("Option<[crate::native::client::descriptor_fixture::Foo; 2]>", StringComparison.Ordinal), "descriptor marker is not returned as data");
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
        MemberRecord nestedValue = SourceField("F:source-nested-33.Value", nested, "Value", "byte", "byte", 0, 0);
        MemberRecord nestedBytes = SourceField("F:source-nested-33.Bytes", nested, "Bytes", "Array<byte>", "array(byte,30)", 3, 30);
        MemberRecord unsupported = SourceField("F:source-nested-33.Unsupported", nested, "Unsupported", "global::Missing", "global::Missing", 0, 3);
        MemberRecord statePointer = SourceField("F:UIState.Unk4378", uiState, "Unk4378", "void*", "pointer(void)", 0x4378, 0);
        MemberRecord stateNested = SourceField("F:UIState.Nested", uiState, "Nested", nested.Signature, nested.Signature, 0x4380, 33);
        MemberRecord modulePointer = SourceField("F:UIModule.UIModuleHelpers", uiModule, "UIModuleHelpers", "void*", "pointer(void)", 0xFEC88, 8);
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
        var ir = new IrDocument { Types = [nested, uiState, uiModule], Members = [nestedValue, nestedBytes, unsupported, statePointer, stateNested, modulePointer, nativeCall] };
        string output = Path.Combine(Path.GetTempPath(), "andromeda-ffxiv-api-regression-source-layout-views");
        if (Directory.Exists(output)) Directory.Delete(output, recursive: true);
        EmissionResult result = RustEmitter.Emit(ir, output);
        string generated = string.Join("\n", Directory.GetFiles(result.RustRoot, "*.rs", SearchOption.AllDirectories).Select(File.ReadAllText));
        Check(result.Coverage.Types.Where(record => record.Id is "T:UIState" or "T:UIModule").All(record => record.Status == "emitted") && result.Coverage.Types.Single(record => record.Id == nested.Id).Status == "partial", "source explicit views distinguish pending fields");
        Check(generated.Contains("pub struct UIStateView<'a>", StringComparison.Ordinal) && generated.Contains("SOURCE_DECLARED_EXTENT: usize = 107520", StringComparison.Ordinal), "UIState source view extent");
        Check(generated.Contains("pub struct UIModuleView<'a>", StringComparison.Ordinal) && generated.Contains("pub struct UIStateView<'a>", StringComparison.Ordinal) && !generated.Contains("pub struct UIModuleBytes", StringComparison.Ordinal) && !generated.Contains("pub struct UIStateBytes", StringComparison.Ordinal) && !generated.Contains("[u8; 1043600]", StringComparison.Ordinal) && !generated.Contains("[u8; 107520]", StringComparison.Ordinal), "large UI records avoid stack transport");
        Check(generated.Contains("pub fn nested(&self) -> Option<crate::native::client::source_layout_views::Nested33Bytes>", StringComparison.Ordinal), "nested source descriptor uses owned typed transport");
        Check(generated.Contains("pub fn unsupported_bytes(&self) -> Option<&'a [u8]>", StringComparison.Ordinal), "unsupported source field remains bounded raw view");
        Check(generated.Contains("not the field extent", StringComparison.Ordinal) && generated.Contains("bounded-source-bytes-not-field-extent", StringComparison.Ordinal), "raw span is not labeled as field extent");
        Check(result.Coverage.Members.Single(record => record.Id == unsupported.Id).Reason == "source-field-raw-byte-pending", "unsupported source field remains pending");
        Check(result.Coverage.Members.Single(record => record.Id == nativeCall.Id).Status == "callable-emitted", "source descriptor pointer receiver callable closure");
        Check(result.Coverage.Types.Single(record => record.Id == uiState.Id).Reason.Contains("no-measured-native-alignment-or-stride", StringComparison.Ordinal), "source view does not claim measured alignment");
        Check(result.Coverage.Types.Single(record => record.Id == uiState.Id).Reason.Contains("declared-extent", StringComparison.Ordinal), "source declared extent retained");
    }

    private static MemberRecord SourceField(string id, TypeRecord owner, string name, string type, string shape, int offset, int span)
        => new() { Id = id, ContainingTypeId = owner.Id, Name = name, Kind = "Field", Type = type, TypeShape = shape, FieldOffset = offset, FieldOffsetVerified = false, Attributes = [$"FieldOffset({offset})"], Origin = "source", FixedLength = shape.StartsWith("array(", StringComparison.Ordinal) ? span : null, ElementType = shape.StartsWith("array(", StringComparison.Ordinal) ? "byte" : "" };

    private static TypeRecord EmissionType(string id, string name, string signature, int arity, int? size, int? alignment, string origin, List<string>? arguments = null, string definition = "") => new() { Id = id, Name = name, Namespace = "FFXIVClientStructs.FFXIV.Client.GenericEmission", Signature = signature, GenericArity = arity, IsGenericInstance = origin == "generic-instance", GenericDefinitionId = definition, GenericArguments = arguments ?? [], Kind = "struct", Classification = "native-source", Origin = origin, LayoutKind = "sequential", EffectiveSize = size, EffectiveStride = size, Alignment = alignment, LayoutEvidence = size is null ? "pending" : "regression-witness", StrideEvidence = size is null ? "pending" : "regression-witness" };
    private static MemberRecord EmissionField(string id, TypeRecord owner, string name, string type, int offset, bool verified) => new() { Id = id, ContainingTypeId = owner.Id, GenericDefinitionMemberId = owner.IsGenericInstance ? "F:" + owner.GenericDefinitionId + "." + name : "", Name = name, Kind = "Field", Type = type, TypeShape = type, FieldOffset = offset, FieldOffsetVerified = verified, Origin = owner.Origin };

    private static void Check(bool condition, string name)
    {
        if (!condition) throw new InvalidOperationException("regression failed: " + name);
    }

    private static TypeRecord SyntheticType(string id, string name, string signature, string kind) => new() { Id = id, Name = name, Namespace = "FFXIVClientStructs.FFXIV.Client.Test", Signature = signature, Kind = kind, Classification = "native-source", LayoutKind = "explicit", EffectiveSize = 8, Alignment = 8 };
}
