namespace Andromeda.FfxivApiGen;

internal static class SourceAliasRegressionTests
{
    private const string SourceHash = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    private const string BodyHash = "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789";

    internal static void Run()
    {
        TypeRecord owner = Owner("Owner", "T:SourceAlias.Owner", 8);
        MemberRecord field = Field(owner, "Flag", "bool", 4);
        MemberRecord getter = Accessor(owner, "get_Flag", "bool");
        NativeHelperBody body = Body(getter, field.Id);
        var members = new Dictionary<string, MemberRecord>(StringComparer.Ordinal) { [field.Id] = field, [getter.Id] = getter };
        RustTypeInfo info = Info(owner, emitted: true);
        Check(SourceAliasEmitter.TryEmit(getter, body, owner, info, members, out string alias, out string reason), "direct source alias: " + reason);
        Check(alias.Contains("pub fn flag_from_bytes(", StringComparison.Ordinal) && alias.Contains("!= 0", StringComparison.Ordinal), "boolean lowering");
        Check(alias.Contains("bytes.get(4..5)", StringComparison.Ordinal), "bounds check");
        MemberRecord collidingGetter = AccessorCopy(getter, id: "M:SourceAlias.Owner.get_FlagAlias");
        var collidingMembers = new Dictionary<string, MemberRecord>(members, StringComparer.Ordinal) { [collidingGetter.Id] = collidingGetter };
        Check(SourceAliasEmitter.TryEmit(getter, body, owner, info, collidingMembers, out string collisionAlias, out _), "collision-safe source alias");
        Check(collisionAlias.Contains("pub fn flag_" + Repository.Sha(getter.Id)[..8] + "_from_bytes(", StringComparison.Ordinal), "source alias ID collision suffix");

        ExpectReject(getter, BodyCopy(body, memberId: "M:SourceAlias.Owner.get_Other~System.Boolean"), owner, info, members, "member identity");
        ExpectReject(getter, BodyCopy(body, bodyHash: "changed"), owner, info, members, "body hash");
        ExpectReject(getter, BodyCopy(body, sourcePath: "Other.cs"), owner, info, members, "body provenance");
        ExpectReject(getter, BodyCopy(body, nodes: [Node(field.Id, "bool", ["nested"])]), owner, info, members, "body children");
        ExpectReject(getter, BodyCopy(body, nodes: [Node(field.Id, "bool"), new NativeHelperNode { NodeId = "1", Kind = "literal", Type = "bool" }]), owner, info, members, "extra nodes");
        ExpectReject(getter, BodyCopy(body, nodes: [new NativeHelperNode { NodeId = "0", Kind = "binary-Add", Type = "bool", Children = [field.Id] }]), owner, info, members, "unsupported node");
        ExpectReject(getter, body, owner, info, Replace(members, field, FieldCopy(field, offsetVerified: false)), "unverified offset");
        ExpectReject(getter, body, owner, info, Replace(members, field, FieldCopy(field, offset: -1)), "negative offset");
        ExpectReject(getter, body, owner, info, Replace(members, field, FieldCopy(field, offset: 8)), "out of bounds");
        ExpectReject(getter, body, owner, info, Replace(members, field, FieldCopy(field, isStatic: true)), "static field");
        ExpectReject(getter, body, owner, info, Replace(members, field, FieldCopy(field, containingTypeId: "T:Foreign")), "foreign owner");
        ExpectReject(getter, body, owner, info, Replace(members, field, FieldCopy(field, type: "int")), "field type");
        MemberRecord charField = FieldCopy(field, type: "char");
        MemberRecord ushortGetter = AccessorCopy(getter, type: "ushort", returnType: "ushort", typeShape: "ushort");
        ExpectReject(ushortGetter, Body(ushortGetter, charField.Id, "char"), owner, info, Replace(members, field, charField, ushortGetter), "char versus ushort canonical type");
        ExpectReject(AccessorCopy(getter, parameters: [new ParameterRecord { Name = "value", Type = "int", TypeShape = "int" }]), body, owner, info, members, "getter parameters");
        ExpectReject(AccessorCopy(getter, name: "Flag"), body, owner, info, members, "invalid getter name");
        ExpectReject(AccessorCopy(getter, bindingKind: "MemberFunction"), body, owner, info, members, "bound getter");
        ExpectReject(AccessorCopy(getter, origin: "generated"), BodyCopy(body, origin: "generated"), owner, info, members, "generated provenance");
        ExpectReject(getter, body, owner, Info(owner, emitted: false), members, "non-emitted owner");
        ExpectReject(getter, body, OwnerGeneric(owner), info, members, "generic owner");
        ExpectReject(getter, body, owner, info, new Dictionary<string, MemberRecord>(StringComparer.Ordinal) { [getter.Id] = getter }, "unresolved field");

        TypeRecord intOwner = Owner("IntOwner", "T:SourceAlias.IntOwner", 16);
        MemberRecord intField = Field(intOwner, "Count", "int", 4);
        MemberRecord intGetter = Accessor(intOwner, "get_Count", "int");
        NativeHelperBody intBody = Body(intGetter, intField.Id);
        TypeRecord floatOwner = Owner("FloatOwner", "T:SourceAlias.FloatOwner", 16);
        MemberRecord floatField = Field(floatOwner, "Ratio", "float", 8);
        MemberRecord floatGetter = Accessor(floatOwner, "get_Ratio", "float");
        NativeHelperBody floatBody = Body(floatGetter, floatField.Id);
        string output = Path.Combine(Path.GetTempPath(), "andromeda-ffxiv-api-regression-source-alias");
        if (Directory.Exists(output)) Directory.Delete(output, recursive: true);
        MemberRecord property = new() { Id = "P:SourceAlias.Owner.Flag", ContainingTypeId = owner.Id, Name = "Flag", Kind = "Property", Type = "bool", TypeShape = "bool", Origin = "source", SourcePath = owner.SourcePath, SourceSha256 = SourceHash, SourceLine = getter.SourceLine, BodySha256 = getter.BodySha256 };
        EmissionResult result = RustEmitter.Emit(new IrDocument
        {
            Types = [owner, intOwner, floatOwner], Members = [field, getter, property, intField, intGetter, floatField, floatGetter], NativeHelperBodies = [body, intBody, floatBody]
        }, output);
        Check(result.Coverage.Members.Single(record => record.Id == getter.Id).Status == "emitted", "production bool source alias coverage");
        Check(result.Coverage.Members.Single(record => record.Id == getter.Id).Reason == "exact-source-field-alias", "production alias reason");
        Check(result.Coverage.Members.Single(record => record.Id == property.Id).Status == "emitted" && result.Coverage.Members.Single(record => record.Id == property.Id).Reason == "source-property-projection", "read-only companion property forwards to verified getter");
        string generated = string.Join("\n", Directory.GetFiles(output, "*.rs", SearchOption.AllDirectories).Select(File.ReadAllText));
        Check(generated.Contains("count_from_bytes", StringComparison.Ordinal) && generated.Contains("i32>::from_ne_bytes", StringComparison.Ordinal), "production integer source alias");
        Check(generated.Contains("ratio_from_bytes", StringComparison.Ordinal) && generated.Contains("f32>::from_ne_bytes", StringComparison.Ordinal), "production float source alias");
    }

    private static TypeRecord Owner(string name, string id, int size)
        => new() { Id = id, Name = name, Namespace = "FFXIVClientStructs.FFXIV.Client.Test", Signature = "global::FFXIVClientStructs.FFXIV.Client.Test." + name, Kind = "struct", Classification = "native-source", Origin = "source", LayoutKind = "explicit", EffectiveSize = size, DeclaredSize = size, Alignment = 8, SourcePath = "Owner.cs", SourceLine = 10, SourceSha256 = SourceHash };

    private static MemberRecord Field(TypeRecord owner, string name, string type, int offset)
        => new() { Id = "F:" + owner.Name + "." + name, ContainingTypeId = owner.Id, Name = name, Kind = "Field", Type = type, TypeShape = type, Origin = "source", SourcePath = owner.SourcePath, SourceSha256 = SourceHash, SourceLine = 12, FieldOffset = offset, FieldOffsetVerified = true };

    private static MemberRecord Accessor(TypeRecord owner, string name, string type)
        => new() { Id = "M:" + owner.Name + "." + name, ContainingTypeId = owner.Id, Name = name, Kind = "Accessor", MethodKind = "PropertyGet", Type = type, TypeShape = type, ReturnType = type, Origin = "source", SourcePath = owner.SourcePath, SourceSha256 = SourceHash, SourceLine = 12, BodySha256 = BodyHash };

    private static NativeHelperNode Node(string fieldId, string type, List<string>? children = null)
        => new() { NodeId = "0", Kind = "field-read", Type = type, FieldId = fieldId, Children = children ?? [] };

    private static NativeHelperBody Body(MemberRecord member, string fieldId, string? nodeType = null)
        => new() { MemberId = member.Id, BodySha256 = member.BodySha256, SourcePath = member.SourcePath, SourceLine = member.SourceLine, Origin = member.Origin, Status = "supported", Nodes = [Node(fieldId, nodeType ?? member.Type)] };

    private static NativeHelperBody BodyCopy(NativeHelperBody body, string? memberId = null, string? bodyHash = null, string? sourcePath = null, string? origin = null, List<NativeHelperNode>? nodes = null)
        => new() { MemberId = memberId ?? body.MemberId, BodySha256 = bodyHash ?? body.BodySha256, SourcePath = sourcePath ?? body.SourcePath, SourceLine = body.SourceLine, Origin = origin ?? body.Origin, Status = body.Status, UnsupportedReason = body.UnsupportedReason, Nodes = nodes ?? body.Nodes };

    private static MemberRecord FieldCopy(MemberRecord field, bool? offsetVerified = null, bool? isStatic = null, string? type = null, int? offset = null, string? containingTypeId = null)
        => new() { Id = field.Id, ContainingTypeId = containingTypeId ?? field.ContainingTypeId, Name = field.Name, Kind = field.Kind, Type = type ?? field.Type, TypeShape = type ?? field.TypeShape, Origin = field.Origin, SourcePath = field.SourcePath, SourceSha256 = field.SourceSha256, SourceLine = field.SourceLine, FieldOffset = offset ?? field.FieldOffset, FieldOffsetVerified = offsetVerified ?? field.FieldOffsetVerified, IsStatic = isStatic ?? field.IsStatic };

    private static MemberRecord AccessorCopy(MemberRecord member, string? id = null, string? name = null, string? type = null, string? returnType = null, string? typeShape = null, string? bindingKind = null, string? origin = null, List<ParameterRecord>? parameters = null)
        => new() { Id = id ?? member.Id, ContainingTypeId = member.ContainingTypeId, Name = name ?? member.Name, Kind = member.Kind, MethodKind = member.MethodKind, Type = type ?? member.Type, TypeShape = typeShape ?? member.TypeShape, ReturnType = returnType ?? member.ReturnType, Origin = origin ?? member.Origin, SourcePath = member.SourcePath, SourceSha256 = member.SourceSha256, SourceLine = member.SourceLine, BodySha256 = member.BodySha256, BindingKind = bindingKind ?? member.BindingKind, Parameters = parameters ?? member.Parameters };

    private static TypeRecord OwnerGeneric(TypeRecord owner)
        => new() { Id = owner.Id, Name = owner.Name, Namespace = owner.Namespace, Signature = owner.Signature, Kind = owner.Kind, Classification = owner.Classification, Origin = owner.Origin, LayoutKind = owner.LayoutKind, EffectiveSize = owner.EffectiveSize, DeclaredSize = owner.DeclaredSize, Alignment = owner.Alignment, GenericArity = 1, SourcePath = owner.SourcePath, SourceLine = owner.SourceLine, SourceSha256 = owner.SourceSha256 };

    private static RustTypeInfo Info(TypeRecord owner, bool emitted)
        => new() { Record = owner, Domain = "client", ModulePath = "test", Name = owner.Name, RustPath = "crate::native::client::test::" + owner.Name, Classification = "native-source", Emitted = emitted };

    private static Dictionary<string, MemberRecord> Replace(IReadOnlyDictionary<string, MemberRecord> members, MemberRecord field, MemberRecord replacement, MemberRecord? accessor = null)
    {
        var result = new Dictionary<string, MemberRecord>(members, StringComparer.Ordinal) { [field.Id] = replacement };
        if (accessor is not null) result[accessor.Id] = accessor;
        return result;
    }

    private static void ExpectReject(MemberRecord member, NativeHelperBody body, TypeRecord owner, RustTypeInfo info, IReadOnlyDictionary<string, MemberRecord> members, string label)
        => Check(!SourceAliasEmitter.TryEmit(member, body, owner, info, members, out _, out string reason) && reason.Length != 0, "source alias rejects " + label);

    private static void Check(bool condition, string name)
    {
        if (!condition) throw new InvalidOperationException("regression failed: " + name);
    }
}
