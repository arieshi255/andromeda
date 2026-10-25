namespace Andromeda.FfxivApiGen;

/// <summary>
/// Small, deliberately closed registry for framework value types that can
/// cross the native boundary. This is not a framework graph walker.
/// </summary>
internal static class FrameworkLayouts
{
    private static readonly IReadOnlyList<(TypeRecord Type, List<MemberRecord> Members)> Entries = Build();

    public static IEnumerable<TypeRecord> ReachableTypes(IrDocument ir)
    {
        string haystack = string.Join("\n", ir.Types.SelectMany(type => new[] { type.Signature, type.Namespace })
            .Concat(ir.Members.SelectMany(member => new[] { member.Type, member.TypeShape, member.ReturnType, member.ElementType }
                .Concat(member.Parameters.SelectMany(parameter => new[] { parameter.Type, parameter.TypeShape })))));
        haystack = haystack.Replace("global::", "", StringComparison.Ordinal);
        return Entries.Where(entry => haystack.Contains(entry.Type.Signature.Replace("global::", "", StringComparison.Ordinal), StringComparison.Ordinal))
            .Select(entry => entry.Type);
    }

    public static IEnumerable<MemberRecord> MembersFor(IEnumerable<TypeRecord> types)
    {
        HashSet<string> ids = types.Select(type => type.Id).ToHashSet(StringComparer.Ordinal);
        return Entries.Where(entry => ids.Contains(entry.Type.Id)).SelectMany(entry => entry.Members);
    }

    public static bool IsFramework(TypeRecord type) => type.Origin == "framework";

    public static bool IsHalf(TypeRecord type) => type.Signature == "global::System.Half";

    public static string? FrameworkSource(TypeRecord type) => IsFramework(type) ? type.SourcePath : null;

    private static List<(TypeRecord Type, List<MemberRecord> Members)> Build()
    {
        var entries = new List<(TypeRecord, List<MemberRecord>)>();
        Add(entries, "System.Numerics", "Vector3", "global::System.Numerics.Vector3", 12, 4,
            ("X", "float", 0), ("Y", "float", 4), ("Z", "float", 8));
        Add(entries, "System.Numerics", "Vector4", "global::System.Numerics.Vector4", 16, 4,
            ("X", "float", 0), ("Y", "float", 4), ("Z", "float", 8), ("W", "float", 12));
        Add(entries, "System.Numerics", "Quaternion", "global::System.Numerics.Quaternion", 16, 4,
            ("X", "float", 0), ("Y", "float", 4), ("Z", "float", 8), ("W", "float", 12));
        var matrix = new List<(string Name, string Type, int Offset)>();
        for (int row = 1; row <= 4; row++)
            for (int column = 1; column <= 4; column++)
                matrix.Add(("M" + row + column, "float", ((row - 1) * 4 + column - 1) * 4));
        Add(entries, "System.Numerics", "Matrix4x4", "global::System.Numerics.Matrix4x4", 64, 4, matrix.ToArray());
        Add(entries, "System", "Half", "global::System.Half", 2, 2, ("Bits", "ushort", 0));
        Add(entries, "System", "Guid", "global::System.Guid", 16, 4,
            new (string Name, string Type, int Offset, int Length, string Element)[] { ("Data1", "uint", 0, 0, ""), ("Data2", "ushort", 4, 0, ""), ("Data3", "ushort", 6, 0, ""), ("Data4", "Array<byte>", 8, 8, "byte") });
        Add(entries, "System.Drawing", "Point", "global::System.Drawing.Point", 8, 4,
            ("X", "int", 0), ("Y", "int", 4));
        Add(entries, "System.Drawing", "PointF", "global::System.Drawing.PointF", 8, 4,
            ("X", "float", 0), ("Y", "float", 4));
        return entries;
    }

    private static void Add(List<(TypeRecord, List<MemberRecord>)> entries, string ns, string name, string signature, int size, int alignment, params (string Name, string Type, int Offset)[] fields)
    {
        string id = "T:framework:" + signature;
        TypeRecord type = new()
        {
            Id = id, Namespace = "Framework", Name = name, Signature = signature,
            Kind = "struct", Classification = "runtime-support", Origin = "framework",
            LayoutKind = "sequential", EffectiveSize = size, EffectiveStride = size, Alignment = alignment,
            LayoutEvidence = "framework-registry", StrideEvidence = "framework-registry", SourcePath = "framework://" + signature
        };
        entries.Add((type, fields.Select(field => FrameworkField(type, field.Name, field.Type, field.Offset)).ToList()));
    }

    private static void Add(List<(TypeRecord, List<MemberRecord>)> entries, string ns, string name, string signature, int size, int alignment, params (string Name, string Type, int Offset, int Length, string Element)[] fields)
    {
        string id = "T:framework:" + signature;
        TypeRecord type = new()
        {
            Id = id, Namespace = "Framework", Name = name, Signature = signature,
            Kind = "struct", Classification = "runtime-support", Origin = "framework",
            LayoutKind = "sequential", EffectiveSize = size, EffectiveStride = size, Alignment = alignment,
            LayoutEvidence = "framework-registry", StrideEvidence = "framework-registry", SourcePath = "framework://" + signature
        };
        entries.Add((type, fields.Select(field => FrameworkField(type, field.Name, field.Type, field.Offset, field.Length, field.Element)).ToList()));
    }

    private static MemberRecord FrameworkField(TypeRecord owner, string name, string type, int offset, int? length = null, string element = "")
        => new()
        {
            Id = "F:framework:" + owner.Name + "." + name, ContainingTypeId = owner.Id, Name = name,
            Kind = "Field", Type = type, TypeShape = type, ElementType = element, FixedLength = length,
            FieldOffset = offset, FieldOffsetVerified = true, Origin = "framework", SourcePath = owner.SourcePath
        };
}
