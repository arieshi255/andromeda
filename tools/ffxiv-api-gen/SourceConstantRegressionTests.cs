namespace Andromeda.FfxivApiGen;

internal static class SourceConstantRegressionTests
{
    private const string SourceHash = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    internal static void Run()
    {
        TypeRecord owner = new()
        {
            Id = "T:SourceConstant.Owner", Name = "Owner", Namespace = "FFXIVClientStructs.FFXIV.Client.Test",
            Signature = "global::FFXIVClientStructs.FFXIV.Client.Test.Owner", Kind = "struct", Classification = "native-source",
            Origin = "source", LayoutKind = "explicit", EffectiveSize = 8, DeclaredSize = 8, Alignment = 8,
            SourcePath = "Owner.cs", SourceSha256 = SourceHash, SourceLine = 10
        };
        MemberRecord storage = Field(owner, "Value", "int", 0);
        MemberRecord enabled = Constant(owner, "Enabled", "bool", "true");
        MemberRecord ratio = Constant(owner, "Ratio", "float", "1.5258789E-05");
        MemberRecord count = Constant(owner, "Count", "int", "7");
        MemberRecord duplicateCount = Constant(owner, "Count", "int", "8", "F:SourceConstant.Owner.CountDuplicate");
        MemberRecord offsetCollision = Constant(owner, "Value_Offset", "int", "2");
        var members = new Dictionary<string, MemberRecord>(StringComparer.Ordinal)
        {
            [storage.Id] = storage, [enabled.Id] = enabled, [ratio.Id] = ratio, [count.Id] = count,
            [duplicateCount.Id] = duplicateCount, [offsetCollision.Id] = offsetCollision
        };
        RustTypeInfo info = Info(owner, true);
        Check(SourceConstantEmitter.TryEmit(enabled, owner, info, members, out string boolCode, out string reason), "bool source constant: " + reason);
        Check(boolCode.Contains("pub const ENABLED: bool = true", StringComparison.Ordinal) && boolCode.Contains("source-name: Enabled", StringComparison.Ordinal), "bool associated const");
        Check(SourceConstantEmitter.TryEmit(ratio, owner, info, members, out string floatCode, out reason), "float source constant: " + reason);
        Check(floatCode.Contains("pub const RATIO: f32 = 1.5258789E-05_f32", StringComparison.Ordinal), "f32 round-trip literal");
        Check(SourceConstantEmitter.TryEmit(offsetCollision, owner, info, members, out string collisionCode, out reason), "field constant collision: " + reason);
        Check(collisionCode.Contains("VALUE_OFFSET_", StringComparison.Ordinal), "field offset collision suffix");

        ExpectReject(Constant(owner, "Bad", "int", "1+2"), owner, info, members, "expression literal");
        ExpectReject(Constant(owner, "TooBig", "byte", "256"), owner, info, members, "integer range");
        ExpectReject(Constant(owner, "NotFinite", "float", "NaN"), owner, info, members, "NaN");
        ExpectReject(Constant(owner, "Infinite", "double", "Infinity"), owner, info, members, "infinity");
        ExpectReject(Constant(owner, "Text", "string", "\"value\""), owner, info, members, "string type");
        ExpectReject(Constant(owner, "MissingSource", "int", "1", sourcePath: "", sourceHash: ""), owner, info, members, "source provenance");
        ExpectReject(Constant(owner, "Generated", "int", "1", origin: "generated"), owner, info, members, "generated constant");
        ExpectReject(Constant(owner, "Bound", "int", "1", bindingKind: "static-address"), owner, info, members, "bound constant");
        ExpectReject(Constant(owner, "Generic", "int", "1"), GenericOwner(owner), info, members, "generic owner");
        ExpectReject(Constant(owner, "NotEmitted", "int", "1"), owner, Info(owner, false), members, "non-emitted owner");

        string output = Path.Combine(Path.GetTempPath(), "andromeda-ffxiv-api-regression-source-constants");
        if (Directory.Exists(output)) Directory.Delete(output, recursive: true);
        IrDocument ir = new() { Types = [owner], Members = [storage, enabled, ratio, count, duplicateCount, offsetCollision] };
        EmissionResult result = RustEmitter.Emit(ir, output);
        foreach (MemberRecord constant in new[] { enabled, ratio, count, duplicateCount, offsetCollision })
        {
            CoverageRecord coverage = result.Coverage.Members.Single(record => record.Id == constant.Id);
            Check(coverage.Status == "emitted-constant" && coverage.Reason == "source-associated-constant", "production source constant coverage: " + constant.Name);
        }
        string generated = string.Join("\n", Directory.GetFiles(output, "*.rs", SearchOption.AllDirectories).Select(File.ReadAllText));
        Check(generated.Contains("pub const ENABLED: bool = true", StringComparison.Ordinal), "production bool constant");
        Check(generated.Contains("pub const RATIO: f32 = 1.5258789E-05_f32", StringComparison.Ordinal), "production float constant");
        Check(generated.Split("pub const COUNT_", StringSplitOptions.None).Length == 3, "production constant name collision");
        Check(generated.Contains("pub const VALUE_OFFSET_", StringComparison.Ordinal), "production field offset collision");
    }

    private static MemberRecord Constant(TypeRecord owner, string name, string type, string value, string? id = null, string? sourcePath = null, string? sourceHash = null, string? origin = null, string? bindingKind = null)
        => new() { Id = id ?? "F:" + owner.Name + "." + name, ContainingTypeId = owner.Id, Name = name, Kind = "Field", Type = type, TypeShape = type, IsStatic = true, ConstantValue = value, Origin = origin ?? "source", BindingKind = bindingKind ?? "none", SourcePath = sourcePath ?? owner.SourcePath, SourceSha256 = sourceHash ?? SourceHash, SourceLine = 12 };

    private static MemberRecord Field(TypeRecord owner, string name, string type, int offset)
        => new() { Id = "F:" + owner.Name + "." + name, ContainingTypeId = owner.Id, Name = name, Kind = "Field", Type = type, TypeShape = type, Origin = "source", SourcePath = owner.SourcePath, SourceSha256 = SourceHash, SourceLine = 11, FieldOffset = offset, FieldOffsetVerified = true };

    private static TypeRecord GenericOwner(TypeRecord owner)
        => new() { Id = owner.Id, Name = owner.Name, Namespace = owner.Namespace, Signature = owner.Signature, Kind = owner.Kind, Classification = owner.Classification, Origin = owner.Origin, LayoutKind = owner.LayoutKind, EffectiveSize = owner.EffectiveSize, DeclaredSize = owner.DeclaredSize, Alignment = owner.Alignment, GenericArity = 1, SourcePath = owner.SourcePath, SourceSha256 = owner.SourceSha256, SourceLine = owner.SourceLine };

    private static RustTypeInfo Info(TypeRecord owner, bool emitted)
        => new() { Record = owner, Domain = "client", ModulePath = "test", Name = owner.Name, RustPath = "crate::native::client::test::" + owner.Name, Classification = "native-source", Emitted = emitted };

    private static void ExpectReject(MemberRecord member, TypeRecord owner, RustTypeInfo info, IReadOnlyDictionary<string, MemberRecord> members, string label)
        => Check(!SourceConstantEmitter.TryEmit(member, owner, info, members, out _, out string reason) && reason.Length != 0, "source constant rejects " + label);

    private static void Check(bool condition, string name)
    {
        if (!condition) throw new InvalidOperationException("regression failed: " + name);
    }
}
