using System.Globalization;

namespace Andromeda.FfxivApiGen;

/// Copied-byte predicates only: a byte/ulong field, integer promotion, masks,
/// constant right shifts and equality. No calls, receivers or native ABI values.
internal static class SourceBitmaskEmitter
{
    internal static bool TryEmit(MemberRecord member, NativeHelperBody body, RustTypeInfo owner,
        IReadOnlyDictionary<string, MemberRecord> members, out string code)
    {
        code = "";
        TypeRecord type = owner.Record;
        if (!owner.Emitted || type.Origin != "source" || type.GenericArity != 0 || type.IsGenericInstance ||
            member.ContainingTypeId != type.Id || member.Origin != "source" || member.IsStatic ||
            member.Kind != "Accessor" || member.MethodKind != "PropertyGet" || member.Parameters.Count != 0 ||
            member.BindingKind != "none" || !member.Name.StartsWith("get_", StringComparison.Ordinal) || member.Name.Length <= 4 ||
            member.Type != "bool" || member.ReturnType != "bool" || member.TypeShape != "bool" ||
            !Provenance(member, type) || !Hash(member.BodySha256) || body.BodySha256 != member.BodySha256 ||
            body.MemberId != member.Id || body.Origin != member.Origin || body.SourcePath != member.SourcePath ||
            body.SourceLine != member.SourceLine || body.Status != "supported" || body.Nodes.Count is < 4 or > 16)
            return false;

        var nodes = new Dictionary<string, NativeHelperNode>(StringComparer.Ordinal);
        foreach (NativeHelperNode node in body.Nodes)
            if (!nodes.TryAdd(node.NodeId, node)) return false;
        if (!nodes.TryGetValue("0", out NativeHelperNode? root) || root.Kind is not ("binary-Equals" or "binary-NotEquals")) return false;
        var renderer = new Renderer(nodes, members, owner);
        if (!renderer.TryRender("0", out Value value) || value.Type != "bool" || renderer.Visited != nodes.Count || renderer.Fields != 1 || !renderer.HasMask)
            return false;
        // Always suffix: independent source spelling/case cannot collide with
        // field helpers or with another property on this owner.
        string name = RustFormatting.SnakeCase(member.Name[4..]) + "_" + Repository.Sha(member.Id)[..10] + "_from_bytes";
        code = $"{RustFormatting.BoundaryMarker}\nimpl {owner.RustPath} {{\n" +
            $"    {RustFormatting.SourceNameAttribute(member.Name)}\n" +
            $"    pub fn {name}(bytes: &[u8]) -> core::option::Option<bool> {{\n" +
            $"        Some({value.Code})\n    }}\n}}\n";
        return true;
    }

    private static bool Hash(string value) => value.Length == 64 && value.All(char.IsAsciiHexDigit);
    private static bool Provenance(MemberRecord member, TypeRecord owner)
        => member.SourcePath.Length != 0 && member.SourcePath == owner.SourcePath && member.SourceLine > 0 && owner.SourceLine > 0 &&
           Hash(owner.SourceSha256) && member.SourceSha256 == owner.SourceSha256;

    private sealed record Value(string Type, string Code, ulong? Constant = null);

    private sealed class Renderer(Dictionary<string, NativeHelperNode> nodes, IReadOnlyDictionary<string, MemberRecord> members, RustTypeInfo owner)
    {
        private readonly HashSet<string> visited = new(StringComparer.Ordinal);
        public int Visited => visited.Count;
        public int Fields { get; private set; }
        public bool HasMask { get; private set; }

        public bool TryRender(string id, out Value value)
        {
            value = null!;
            if (!visited.Add(id) || !nodes.TryGetValue(id, out NativeHelperNode? node) || node.Checked ||
                node.MethodId.Length != 0 || node.DefaultArguments.Count != 0 || node.FixedArrayLength is not null || node.FixedArrayIndex is not null)
                return false;
            if (node.Kind == "field-read")
            {
                if (node.Children.Count != 0 || node.ConstantValue.Length != 0 ||
                    !members.TryGetValue(node.FieldId, out MemberRecord? field) || field.Id != node.FieldId ||
                    field.ContainingTypeId != owner.Record.Id || field.Kind != "Field" || field.IsStatic || field.ConstantValue is not null ||
                    field.Origin != "source" || !Provenance(field, owner.Record) || !field.FieldOffsetVerified ||
                    field.Type is not ("byte" or "ulong") || field.TypeShape != field.Type || node.Type != field.Type ||
                    field.FieldOffset is not int offset || offset < 0)
                    return false;
                int size = field.Type == "byte" ? 1 : 8;
                int? extent = owner.SourceExtent ?? owner.Record.EffectiveSize;
                if (extent is null || offset > extent || size > extent - offset) return false;
                string rust = field.Type == "byte" ? "u8" : "u64";
                value = new(field.Type, $"{rust}::from_le_bytes(bytes.get({offset}..{offset + size})?.try_into().ok()?)");
                Fields++;
                return true;
            }
            if (node.FieldId.Length != 0) return false;
            if (node.Kind == "literal")
            {
                if (node.Children.Count != 0 || node.Type != "int" ||
                    !int.TryParse(node.ConstantValue, NumberStyles.None, CultureInfo.InvariantCulture, out int literal) || literal < 0)
                    return false;
                value = new("int", literal.ToString(CultureInfo.InvariantCulture) + "i32", (ulong)literal);
                return true;
            }
            if (node.ConstantValue.Length != 0) return false;
            if (node.Kind == "conversion")
            {
                if (node.Children.Count != 1 || !TryRender(node.Children[0], out Value child)) return false;
                // Exactly the C# implicit promotions needed here. Narrowing,
                // signed field casts and checked conversions are not admitted.
                if (child.Type == "byte" && node.Type == "int") value = new("int", $"({child.Code} as i32)");
                else if (child.Type == "int" && child.Constant is not null && node.Type == "ulong") value = new("ulong", $"({child.Code} as u64)", child.Constant);
                else return false;
                return true;
            }
            if (node.Children.Count != 2 || !TryRender(node.Children[0], out Value left) || !TryRender(node.Children[1], out Value right)) return false;
            if (node.Kind == "binary-RightShift")
            {
                if (node.Type != "int" || left.Type != "int" || right.Type != "int" || right.Constant is not < 32) return false;
                value = new("int", $"({left.Code} >> {right.Code})");
                return true;
            }
            if (left.Type != right.Type || left.Type is not ("int" or "ulong")) return false;
            if (node.Kind == "binary-And")
            {
                if (node.Type != left.Type || right.Constant is null) return false;
                HasMask = true;
                value = new(node.Type, $"({left.Code} & {right.Code})");
                return true;
            }
            if (id != "0" || node.Type != "bool" || right.Constant is null || node.Kind is not ("binary-Equals" or "binary-NotEquals")) return false;
            value = new("bool", $"({left.Code} {(node.Kind == "binary-Equals" ? "==" : "!=")} {right.Code})");
            return true;
        }
    }
}
