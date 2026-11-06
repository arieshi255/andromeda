using System.Globalization;

namespace Andromeda.FfxivApiGen;

/// Binary32 copied-byte calculations. Preserve the typed expression tree without
/// reassociation or fused operations; NaN payload identity is not a contract.
internal static class SourceFloatGetterEmitter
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
            member.Type != "float" || member.ReturnType != "float" || member.TypeShape != "float" ||
            !Provenance(member, type) || !Hash(member.BodySha256) || body.BodySha256 != member.BodySha256 ||
            body.MemberId != member.Id || body.Origin != member.Origin || body.SourcePath != member.SourcePath ||
            body.SourceLine != member.SourceLine || body.Status != "supported" || body.Nodes.Count is < 2 or > 32)
            return false;
        var nodes = new Dictionary<string, NativeHelperNode>(StringComparer.Ordinal);
        foreach (NativeHelperNode node in body.Nodes)
            if (!nodes.TryAdd(node.NodeId, node)) return false;
        var renderer = new Renderer(nodes, members, owner);
        if (!renderer.Render("0", out Value value) || value.Type != "float" || renderer.Visited != nodes.Count || renderer.Fields == 0)
            return false;
        string name = RustFormatting.SnakeCase(member.Name[4..]) + "_" + Repository.Sha(member.Id)[..10] + "_from_bytes";
        code = $"{RustFormatting.BoundaryMarker}\nimpl {owner.RustPath} {{\n" +
            $"    {RustFormatting.SourceNameAttribute(member.Name)}\n" +
            $"    pub fn {name}(bytes: &[u8]) -> core::option::Option<f32> {{\n" +
            $"        Some({value.Code})\n    }}\n}}\n";
        return true;
    }

    private static bool Hash(string value) => value.Length == 64 && value.All(char.IsAsciiHexDigit);
    private static bool Provenance(MemberRecord member, TypeRecord owner)
        => member.SourcePath.Length != 0 && member.SourcePath == owner.SourcePath && member.SourceLine > 0 && owner.SourceLine > 0 &&
           Hash(owner.SourceSha256) && member.SourceSha256 == owner.SourceSha256;
    private sealed record Value(string Type, string Code);

    private sealed class Renderer(Dictionary<string, NativeHelperNode> nodes, IReadOnlyDictionary<string, MemberRecord> members, RustTypeInfo owner)
    {
        private readonly HashSet<string> visited = new(StringComparer.Ordinal);
        public int Visited => visited.Count;
        public int Fields { get; private set; }

        public bool Render(string id, out Value value)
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
                    field.Type is not ("float" or "uint") || field.TypeShape != field.Type || node.Type != field.Type ||
                    field.FieldOffset is not int offset || offset < 0)
                    return false;
                int? extent = owner.SourceExtent ?? owner.Record.EffectiveSize;
                if (extent is null || offset > extent || 4 > extent - offset) return false;
                value = new(field.Type, $"{(field.Type == "float" ? "f32" : "u32")}::from_le_bytes(bytes.get({offset}..{offset + 4})?.try_into().ok()?)");
                Fields++;
                return true;
            }
            if (node.FieldId.Length != 0) return false;
            if (node.Kind == "literal")
            {
                if (node.Children.Count != 0 || node.Type != "int" ||
                    !int.TryParse(node.ConstantValue, NumberStyles.AllowLeadingSign, CultureInfo.InvariantCulture, out int literal)) return false;
                value = new("int", $"({literal.ToString(CultureInfo.InvariantCulture)}i32)");
                return true;
            }
            if (node.ConstantValue.Length != 0 || node.Type != "float" || node.WrappingIntent != "native-default-wrapping") return false;
            if (node.Kind == "conversion")
            {
                if (node.Children.Count != 1 || !Render(node.Children[0], out Value child) || child.Type is not ("int" or "uint")) return false;
                value = new("float", $"({child.Code} as f32)");
                return true;
            }
            string? op = node.Kind switch { "binary-Add" => "+", "binary-Multiply" => "*", "binary-Divide" => "/", _ => null };
            if (op is null || node.Children.Count != 2 || !Render(node.Children[0], out Value left) ||
                !Render(node.Children[1], out Value right) || left.Type != "float" || right.Type != "float") return false;
            value = new("float", $"({left.Code} {op} {right.Code})");
            return true;
        }
    }
}
