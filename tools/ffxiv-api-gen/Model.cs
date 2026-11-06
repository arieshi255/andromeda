using System.Text.Json.Serialization;

namespace Andromeda.FfxivApiGen;

public sealed class IrDocument
{
    public const int CurrentSchema = 2;
    public int SchemaVersion { get; init; } = CurrentSchema;
    public string CloneCommit { get; init; } = "";
    public string RoslynAssemblyVersion { get; init; } = "";
    public string DotnetSdk { get; init; } = "";
    public string ReferencePack { get; init; } = "";
    public string RoslynAssemblySha256 { get; init; } = "";
    public string RoslynAssemblyPath { get; init; } = "";
    public string ReferencePackPath { get; init; } = "";
    public List<ToolchainFile> Toolchain { get; init; } = [];
    public List<SourceInventory> Sources { get; init; } = [];
    public List<TypeRecord> Types { get; init; } = [];
    public List<MemberRecord> Members { get; init; } = [];
    [JsonIgnore] public HashSet<string> VerifiedDefaultConstructors { get; } = new(StringComparer.Ordinal);
    [JsonIgnore] internal Dictionary<string, ValueMathPlan> VerifiedValueMath { get; } = new(StringComparer.Ordinal);
    public List<UnsupportedRecord> Unsupported { get; init; } = [];
    public List<ClosedGenericLayoutRecord> ClosedGenericLayouts { get; init; } = [];
    public List<NativeHelperBody> NativeHelperBodies { get; init; } = [];
    public SemanticCaptureRecord SemanticCapture { get; init; } = new();
    public CaptureRecord Capture { get; init; } = new();
}

public sealed class ClosedGenericLayoutRecord
{
    public string TypeId { get; init; } = "";
    public string GenericDefinitionId { get; init; } = "";
    public List<string> GenericArguments { get; init; } = [];
    public string TypeDisplay { get; init; } = "";
    public int? Size { get; init; }
    public int? Stride { get; init; }
    public int? Alignment { get; init; }
    public int? Pack { get; init; }
    public string LayoutKind { get; init; } = "";
    public Dictionary<string, int> FieldOffsets { get; init; } = new(StringComparer.Ordinal);
    public Dictionary<string, string> FieldTypes { get; init; } = new(StringComparer.Ordinal);
    public string Evidence { get; init; } = "";
    public string SizeEvidence { get; init; } = "";
    public string StrideEvidence { get; init; } = "";
    public string AlignmentEvidence { get; init; } = "";
    public string SizeFailure { get; init; } = "";
    public string StrideFailure { get; init; } = "";
    public string AlignmentFailure { get; init; } = "";
    public Dictionary<string, string> FieldOffsetFailures { get; init; } = new(StringComparer.Ordinal);
}

public sealed class SourceInventory
{
    public string Path { get; init; } = "";
    public string Sha256 { get; init; } = "";
    public string Origin { get; init; } = "";
    public string Disposition { get; init; } = "";
    public int Bytes { get; init; }
}

public sealed class TypeRecord
{
    public string Id { get; init; } = "";
    public string Namespace { get; init; } = "";
    public string ContainingType { get; init; } = "";
    public string Name { get; init; } = "";
    public int GenericArity { get; init; }
    public bool IsGenericInstance { get; init; }
    public string GenericDefinitionId { get; init; } = "";
    public List<string> GenericArguments { get; init; } = [];
    public string Kind { get; init; } = "";
    public string Accessibility { get; init; } = "";
    public string Signature { get; init; } = "";
    public string SourcePath { get; init; } = "";
    public int SourceLine { get; init; }
    public string SourceSha256 { get; init; } = "";
    public string Origin { get; init; } = "";
    public string Classification { get; init; } = "compiler-infrastructure";
    public string LayoutKind { get; init; } = "";
    public int? DeclaredSize { get; init; }
    public int? Packing { get; init; }
    public int? Alignment { get; init; }
    public int? EffectiveSize { get; init; }
    public int? EffectiveStride { get; init; }
    public string LayoutEvidence { get; init; } = "";
    public string StrideEvidence { get; init; } = "";
    public string LayoutSizeEvidence { get; init; } = "";
    public string LayoutStrideEvidence { get; init; } = "";
    public string LayoutAlignmentEvidence { get; init; } = "";
    public string LayoutSizeFailure { get; init; } = "";
    public string LayoutStrideFailure { get; init; } = "";
    public string LayoutAlignmentFailure { get; init; } = "";
    public Dictionary<string, string> LayoutFieldOffsetFailures { get; init; } = new(StringComparer.Ordinal);
    public List<string> BaseTypes { get; init; } = [];
    public List<InheritanceRecord> Inheritance { get; init; } = [];
    public string EnumUnderlyingType { get; init; } = "";
    public List<GenericConstraintRecord> GenericConstraints { get; init; } = [];
    public List<string> Attributes { get; init; } = [];
    public List<DependencyEdgeRecord> DependencyEdges { get; set; } = [];
    public string BindingKind { get; init; } = "none";
    public string? BindingSignature { get; init; }
    public string? BindingAddress { get; init; }
    public List<int> RelativeFollowOffsets { get; init; } = [];
    public int? VtableFunctionCount { get; init; }
}

public sealed class DependencyEdgeRecord
{
    public string Kind { get; init; } = "";
    public string TargetId { get; init; } = "";
    public string TypeDisplay { get; init; } = "";
    public string Shape { get; init; } = "";
}

public sealed class GenericConstraintRecord
{
    public string Parameter { get; init; } = "";
    public List<string> Constraints { get; init; } = [];
}

public sealed class InheritanceRecord
{
    public string BaseTypeId { get; init; } = "";
    public string Path { get; init; } = "";
    public int Order { get; init; }
    public bool Declared { get; init; }
    public int ParentOffset { get; init; }
    public int? EffectiveOffset { get; init; }
}

public sealed class ToolchainFile
{
    public string Kind { get; init; } = "";
    public string Path { get; init; } = "";
    public string Sha256 { get; init; } = "";
}

public sealed class MemberRecord
{
    public string Id { get; init; } = "";
    public string ContainingTypeId { get; init; } = "";
    public string GenericDefinitionMemberId { get; init; } = "";
    public string Name { get; init; } = "";
    public string Kind { get; init; } = "";
    public string MethodKind { get; init; } = "";
    public string Accessibility { get; init; } = "";
    public string Signature { get; init; } = "";
    public string Type { get; init; } = "";
    public string TypeShape { get; init; } = "";
    public string SourcePath { get; init; } = "";
    public int SourceLine { get; init; }
    public string SourceSha256 { get; init; } = "";
    public string Origin { get; init; } = "";
    public string BodySha256 { get; init; } = "";
    public string BindingKind { get; init; } = "none";
    public string? RelativeFollow { get; init; }
    public int? VtableSlot { get; init; }
    public bool? StaticIndirection { get; init; }
    public bool IsPointer { get; init; }
    public string ElementType { get; init; } = "";
    public string FunctionPointerCallingConvention { get; init; } = "";
    public int? FieldOffset { get; init; }
    public bool FieldOffsetVerified { get; init; }
    public int? FixedLength { get; init; }
    public string Translation { get; init; } = "unsupported";
    public List<string> Attributes { get; init; } = [];
    public List<string> Dependencies { get; init; } = [];
    [JsonIgnore]
    public List<DependencyEdgeRecord> DependencyEdges { get; init; } = [];
    public List<ParameterRecord> Parameters { get; init; } = [];
    public string ReturnType { get; init; } = "";
    public string CallingConvention { get; init; } = "";
    public bool IsStatic { get; init; }
    public string? ConstantValue { get; init; }
    public string? BindingSignature { get; init; }
    public string? BindingAddress { get; init; }
    public List<int> RelativeFollowOffsets { get; init; } = [];
    public bool AutoRelativeFollow { get; init; }
}

public sealed class ParameterRecord
{
    public string Name { get; init; } = "";
    public string Type { get; init; } = "";
    public string TypeShape { get; init; } = "";
    public string RefKind { get; init; } = "none";
    public bool IsOptional { get; init; }
    public string? DefaultValue { get; init; }
}

public sealed class UnsupportedRecord
{
    public string SymbolId { get; init; } = "";
    public string Category { get; init; } = "";
    public string Reason { get; init; } = "";
    public string SourcePath { get; init; } = "";
    public int SourceLine { get; init; }
}

/// <summary>
/// A bounded, Roslyn-bound representation of one native helper body.  This is
/// deliberately an expression record, rather than source text or a Rust
/// snippet: a later consumer must choose the Rust lowering for each node.
/// </summary>
public sealed class NativeHelperBody
{
    public string MemberId { get; init; } = "";
    public string BodySha256 { get; init; } = "";
    public string SourcePath { get; init; } = "";
    public int SourceLine { get; init; }
    public string Origin { get; init; } = "";
    public string Status { get; init; } = "unsupported";
    public string UnsupportedReason { get; init; } = "";
    public List<NativeHelperNode> Nodes { get; init; } = [];
}

public sealed class NativeHelperNode
{
    public string NodeId { get; init; } = "";
    public string Kind { get; init; } = "";
    public string Type { get; init; } = "";
    public string FieldId { get; init; } = "";
    public string MethodId { get; init; } = "";
    public bool Checked { get; init; }
    public string WrappingIntent { get; init; } = "none";
    public List<string> Children { get; init; } = [];
    public string ConstantValue { get; init; } = "";
    public int? FixedArrayLength { get; init; }
    public int? FixedArrayIndex { get; init; }
    public List<string> DefaultArguments { get; init; } = [];
}

public sealed class SemanticCaptureRecord
{
    public int EligibleHelpers { get; init; }
    public int UnsupportedHelpers { get; init; }
    public string SemanticIrSha256 { get; init; } = "";
    public List<SemanticCaptureClassCount> Classes { get; init; } = [];
}

public sealed class SemanticCaptureClassCount
{
    public string SourceClass { get; init; } = "";
    public string Origin { get; init; } = "";
    public int Eligible { get; init; }
    public int Unsupported { get; init; }
}

public sealed class CaptureRecord
{
    public int InputSourceTrees { get; init; }
    public int GeneratedSourceTrees { get; init; }
    public List<string> GeneratedFiles { get; init; } = [];
    public List<string> CompilerDiagnostics { get; init; } = [];
    public List<string> GeneratorDiagnostics { get; init; } = [];
    public int Types { get; init; }
    public int Members { get; init; }
    public int GenericInstanceTypes { get; init; }
    public int GenericInstanceMembers { get; init; }
    public int GeneratedTypes { get; init; }
    public int GeneratedMembers { get; init; }
    public int Unsupported { get; init; }
}

public sealed class CoverageDocument
{
    public int SchemaVersion { get; init; } = IrDocument.CurrentSchema;
    public List<CoverageRecord> Types { get; init; } = [];
    public List<CoverageRecord> Members { get; init; } = [];
    public int EmittedTypes { get; init; }
    public int RejectedTypes { get; init; }
    public int EmittedMembers { get; init; }
    public int UnsupportedMembers { get; init; }
    public List<ClosedGenericLayoutRecord> ClosedGenericLayouts { get; init; } = [];
    public List<DelegateMappingRecord> DelegateMappings { get; init; } = [];
    public List<GeneratedHelperMappingRecord> GeneratedHelperMappings { get; init; } = [];
    public CoveragePartition SourceRequired { get; init; } = new();
    public CoveragePartition GeneratedScaffolding { get; init; } = new();
}

public sealed class CoveragePartition
{
    public int Types { get; init; }
    public int EmittedTypes { get; init; }
    public int RejectedTypes { get; init; }
    public int Members { get; init; }
    public int EmittedMembers { get; init; }
    public int RejectedMembers { get; init; }
    public int Constants { get; init; }
    public int Statics { get; init; }
}

public sealed class DelegateMappingRecord
{
    public string Id { get; init; } = "";
    public string NativeOwnerId { get; init; } = "";
    public string Name { get; init; } = "";
    public string CanonicalSignature { get; init; } = "";
    public string Representation { get; init; } = "function-pointer-slot-u64";
}

public sealed class GeneratedHelperMappingRecord
{
    public string Id { get; init; } = "";
    public string OwnerId { get; init; } = "";
    public string Name { get; init; } = "";
    public string Kind { get; init; } = "";
    public string Mapping { get; init; } = "shared-native-runtime-helper";
}

public sealed class CoverageRecord
{
    public string Id { get; init; } = "";
    public string SourcePath { get; init; } = "";
    public string Namespace { get; init; } = "";
    public string Classification { get; init; } = "";
    public string? EmittedPath { get; init; }
    public string? RustPath { get; init; }
    public string Status { get; init; } = "rejected";
    public string Reason { get; init; } = "";
}
