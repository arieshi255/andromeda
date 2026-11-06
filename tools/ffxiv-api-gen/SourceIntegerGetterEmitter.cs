using System.Globalization;
using System.Numerics;

namespace Andromeda.FfxivApiGen;

/// Pure copied-byte scalar getters and methods with at most one primitive
/// argument. Checked operations, floats, enums, pointer traversal, calls and
/// mutation require separate lowerings.
internal static class SourceIntegerGetterEmitter
{
    internal sealed record Integer(string Rust, int Bytes, bool Signed);
    internal static readonly IReadOnlyDictionary<string, Integer> Integers = new Dictionary<string, Integer>(StringComparer.Ordinal)
    {
        ["byte"] = new("u8", 1, false), ["sbyte"] = new("i8", 1, true),
        ["ushort"] = new("u16", 2, false), ["short"] = new("i16", 2, true),
        ["uint"] = new("u32", 4, false), ["int"] = new("i32", 4, true),
        ["ulong"] = new("u64", 8, false), ["long"] = new("i64", 8, true)
    };

    internal static bool TryEmit(MemberRecord member, NativeHelperBody body, RustTypeInfo owner,
        IReadOnlyDictionary<string, MemberRecord> members, out string code)
    {
        code = "";
        if (!TryValue(member, body, owner, members, out Value value)) return false;
        string sourceName = member.Kind == "Accessor" ? member.Name[4..] : member.Name;
        string name = RustFormatting.SnakeCase(sourceName) + "_" + Repository.Sha(member.Id)[..10] + "_from_bytes";
        string result = RustType(member.Type)!;
        string argument = member.Parameters.Count == 0 ? "" : $", value: {RustType(member.Parameters[0].Type)}";
        code = $"{RustFormatting.BoundaryMarker}\nimpl {owner.RustPath} {{\n" +
            $"    {RustFormatting.SourceNameAttribute(member.Name)}\n" +
            $"    pub fn {name}(bytes: &[u8]{argument}) -> core::option::Option<{result}> {{\n" +
            $"        Some({value.Code})\n    }}\n}}\n";
        return true;
    }

    private static string? RustType(string type) => type == "bool" ? "bool" : Integers.GetValueOrDefault(type)?.Rust;

    private static bool TryValue(MemberRecord member, NativeHelperBody body, RustTypeInfo owner,
        IReadOnlyDictionary<string, MemberRecord> members, out Value value)
    {
        value = null!;
        TypeRecord type = owner.Record;
        if (!owner.Emitted || type.Origin != "source" || type.GenericArity != 0 || type.IsGenericInstance ||
            member.ContainingTypeId != type.Id || member.Origin != "source" ||
            !(member.Kind == "Accessor" && member.MethodKind == "PropertyGet" && member.Parameters.Count == 0 &&
                member.Name.StartsWith("get_", StringComparison.Ordinal) && member.Name.Length > 4 ||
              member.Kind == "Method" && member.MethodKind == "Ordinary" && member.Parameters.Count <= 1) ||
            member.Parameters.Any(p => p.RefKind != "None" || p.TypeShape != p.Type || RustType(p.Type) is null) ||
            member.BindingKind != "none" ||
            member.Type != member.ReturnType || member.TypeShape != member.Type ||
            (member.Type != "bool" && !Integers.ContainsKey(member.Type)) ||
            !Provenance(member, type) || !Hash(member.BodySha256) || body.BodySha256 != member.BodySha256 ||
            body.MemberId != member.Id || body.Origin != member.Origin || body.SourcePath != member.SourcePath ||
            body.SourceLine != member.SourceLine || body.Status != "supported" || body.Nodes.Count is < 1 or > 32)
            return false;
        var nodes = new Dictionary<string, NativeHelperNode>(StringComparer.Ordinal);
        foreach (NativeHelperNode node in body.Nodes)
            if (!nodes.TryAdd(node.NodeId, node)) return false;
        var renderer = new Renderer(nodes, members, owner, member.Parameters.SingleOrDefault());
        return renderer.TryRender("0", out value) && value.Type == member.Type && renderer.Visited == nodes.Count &&
            (!member.IsStatic || renderer.Fields == 0);
    }

    internal static bool Hash(string value) => value.Length == 64 && value.All(char.IsAsciiHexDigit);
    internal static bool Provenance(MemberRecord member, TypeRecord owner)
        => member.SourcePath.Length != 0 && member.SourcePath == owner.SourcePath && member.SourceLine > 0 && owner.SourceLine > 0 &&
           Hash(owner.SourceSha256) && member.SourceSha256 == owner.SourceSha256;
    internal sealed record Value(string Type, string Code, BigInteger? Constant = null);

    internal sealed class Renderer(Dictionary<string, NativeHelperNode> nodes, IReadOnlyDictionary<string, MemberRecord> members,
        RustTypeInfo owner, ParameterRecord? parameter = null)
    {
        private readonly HashSet<string> visited = new(StringComparer.Ordinal);
        public int Visited => visited.Count;
        public int Fields { get; private set; }

        public bool TryRender(string id, out Value value)
        {
            value = null!;
            if (!visited.Add(id) || !nodes.TryGetValue(id, out NativeHelperNode? node) || node.Checked ||
                node.DefaultArguments.Count != 0 || node.FixedArrayLength is not null || node.FixedArrayIndex is not null)
                return false;
            if (node.Kind == "property-read")
            {
                if (node.Children.Count != 0 || node.FieldId.Length != 0 || node.ConstantValue.Length != 0 ||
                    !members.TryGetValue(node.MethodId, out MemberRecord? getter) || getter.MethodKind != "PropertyGet" ||
                    getter.Type != node.Type || getter.IsStatic || getter.Parameters.Count != 0) return false;
                if (SourceBitfieldAccessorEmitter.TryEmit(getter, owner, members, out _))
                    value = new(node.Type, $"Self::{SourceBitfieldAccessorEmitter.AccessorName(getter, false)}(bytes)?");
                else if (SourceGeneratedBitfieldReader.TryRead(getter, owner, members, out string expression))
                    value = new(node.Type, expression);
                else return false;
                Fields++;
                return true;
            }
            if (node.MethodId.Length != 0) return false;
            if (node.Kind == "parameter")
            {
                if (parameter is null || parameter.TypeShape != parameter.Type || node.Children.Count != 0 || node.FieldId != parameter.Name || node.Type != parameter.Type ||
                    node.ConstantValue.Length != 0 || parameter.RefKind != "None" || (node.Type != "bool" && !Integers.ContainsKey(node.Type))) return false;
                value = new(node.Type, "value");
                return true;
            }
            if (node.Kind == "field-read")
            {
                if (node.Children.Count != 0 || node.ConstantValue.Length != 0 ||
                    !members.TryGetValue(node.FieldId, out MemberRecord? field) || field.Id != node.FieldId ||
                    field.ContainingTypeId != owner.Record.Id || field.Kind != "Field" || field.IsStatic || field.ConstantValue is not null ||
                    field.Origin != "source" || !Provenance(field, owner.Record) || !field.FieldOffsetVerified ||
                    !Integers.TryGetValue(field.Type, out Integer? integer) || field.TypeShape != field.Type || node.Type != field.Type ||
                    field.FieldOffset is not int offset || offset < 0)
                    return false;
                int? extent = owner.SourceExtent ?? owner.Record.EffectiveSize;
                if (extent is null || offset > extent || integer.Bytes > extent - offset) return false;
                value = new(field.Type, $"{integer.Rust}::from_le_bytes(bytes.get({offset}..{offset + integer.Bytes})?.try_into().ok()?)");
                Fields++;
                return true;
            }
            if (node.FieldId.Length != 0) return false;
            if (node.Kind == "literal")
            {
                if (node.Type == "bool")
                {
                    if (node.Children.Count != 0 || node.ConstantValue is not ("true" or "false")) return false;
                    value = new("bool", node.ConstantValue);
                    return true;
                }
                if (node.Children.Count != 0 || !Integers.TryGetValue(node.Type, out Integer? integer) ||
                    !BigInteger.TryParse(node.ConstantValue, NumberStyles.AllowLeadingSign, CultureInfo.InvariantCulture, out BigInteger literal)) return false;
                int bits = integer.Bytes * 8;
                BigInteger min = integer.Signed ? -(BigInteger.One << (bits - 1)) : BigInteger.Zero;
                BigInteger max = (BigInteger.One << (integer.Signed ? bits - 1 : bits)) - 1;
                if (literal < min || literal > max) return false;
                value = new(node.Type, $"({literal.ToString(CultureInfo.InvariantCulture)}{integer.Rust})", literal);
                return true;
            }
            if (node.ConstantValue.Length != 0) return false;
            if (node.Kind == "unary-Not")
            {
                if (node.Type != "bool" || node.Children.Count != 1 || !TryRender(node.Children[0], out Value child) || child.Type != "bool") return false;
                value = new("bool", $"!({child.Code})");
                return true;
            }
            if (node.Kind == "conditional")
            {
                if (node.Children.Count != 3 || !TryRender(node.Children[0], out Value condition) || condition.Type != "bool" ||
                    !TryRender(node.Children[1], out Value yes) || !TryRender(node.Children[2], out Value no) ||
                    yes.Type != node.Type || no.Type != node.Type) return false;
                value = new(node.Type, $"(if {condition.Code} {{ {yes.Code} }} else {{ {no.Code} }})");
                return true;
            }
            if (node.Kind is "conversion" or "unary-Minus")
            {
                if (node.Children.Count != 1 || !TryRender(node.Children[0], out Value child) ||
                    !Integers.ContainsKey(child.Type) || !Integers.TryGetValue(node.Type, out Integer? integer)) return false;
                if (node.Kind == "conversion")
                {
                    // Rust integer `as` exactly preserves unchecked C# truncation
                    // and sign/zero extension; checked conversions are rejected.
                    value = new(node.Type, $"({child.Code} as {integer.Rust})");
                }
                else
                {
                    if (child.Type != node.Type || !integer.Signed || node.WrappingIntent != "native-default-wrapping") return false;
                    value = new(node.Type, $"({child.Code}).wrapping_neg()");
                }
                return true;
            }
            if (node.Children.Count != 2 || !TryRender(node.Children[0], out Value left) || !TryRender(node.Children[1], out Value right) ||
                !Integers.TryGetValue(left.Type, out Integer? operand)) return false;
            if (node.Kind == "binary-RightShift")
            {
                // Variable/negative/out-of-width shifts need C# count masking;
                // this family admits only literal counts already in range.
                if (node.Type != left.Type || right.Type != "int" || right.Constant is not BigInteger count || count < 0 || count >= operand.Bytes * 8) return false;
                value = new(node.Type, $"({left.Code} >> {right.Code})");
                return true;
            }
            if (node.Kind == "binary-LeftShift")
            {
                if (node.Type != left.Type || left.Type is not ("int" or "uint" or "long" or "ulong") || right.Type != "int" ||
                    node.WrappingIntent != "native-default-wrapping") return false;
                value = new(node.Type, $"({left.Code}).wrapping_shl(({right.Code}) as u32)");
                return true;
            }
            if (left.Type != right.Type) return false;
            string? comparison = node.Kind switch
            {
                "binary-Equals" => "==", "binary-NotEquals" => "!=", "binary-GreaterThan" => ">",
                "binary-LessThan" => "<", "binary-GreaterThanOrEqual" => ">=", "binary-LessThanOrEqual" => "<=", _ => null
            };
            if (comparison is not null)
            {
                if (node.Type != "bool") return false;
                value = new("bool", $"({left.Code} {comparison} {right.Code})");
                return true;
            }
            if (node.Type != left.Type) return false;
            string? arithmetic = node.Kind switch { "binary-Add" => "wrapping_add", "binary-Subtract" => "wrapping_sub", "binary-Multiply" => "wrapping_mul", _ => null };
            if (arithmetic is not null)
            {
                if (node.WrappingIntent != "native-default-wrapping") return false;
                value = new(node.Type, $"({left.Code}).{arithmetic}({right.Code})");
                return true;
            }
            if (node.Kind is not ("binary-And" or "binary-Or")) return false;
            value = new(node.Type, $"({left.Code} {(node.Kind == "binary-And" ? "&" : "|")} {right.Code})");
            return true;
        }
    }
}
