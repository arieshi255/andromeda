using System.Globalization;
using System.Text.RegularExpressions;

namespace Andromeda.FfxivApiGen;

/// Copied storage operations corresponding to the pinned BitField/BitOps generator.
internal static class SourceBitfieldAccessorEmitter
{
    internal static string AccessorName(MemberRecord member, bool setter) =>
        (setter ? "set_" : "get_") + RustFormatting.SnakeCase(member.Name[4..]) + "_" + Repository.Sha(member.Id)[..10] +
        (setter ? "_in_bytes" : "_from_bytes");
    private static readonly Regex Attribute = new("^InteropGenerator\\.Runtime\\.Attributes\\.BitFieldAttribute<System\\.(Boolean|Byte|UInt16|UInt32|UInt64)>\\(\"([A-Za-z_][A-Za-z0-9_]*)\", ([0-9]+), ([0-9]+)\\)$", RegexOptions.CultureInvariant);
    private static string Primitive(string type) => type switch { "Boolean" => "bool", "Byte" => "byte", "UInt16" => "ushort", "UInt32" => "uint", "UInt64" => "ulong", _ => "" };
    private static string Rust(string type) => type switch { "bool" => "bool", "byte" => "u8", "ushort" => "u16", "uint" => "u32", "ulong" => "u64", _ => "" };
    private static int Size(string type) => type switch { "byte" => 1, "ushort" => 2, "uint" => 4, "ulong" => 8, _ => 0 };

    internal static bool TryEmit(MemberRecord member, RustTypeInfo owner, IReadOnlyDictionary<string, MemberRecord> members, out string code)
    {
        code = "";
        if (!owner.Emitted || owner.Record.Origin != "source" || owner.Record.GenericArity != 0 || owner.Record.IsGenericInstance ||
            member.Origin != "source" || member.ContainingTypeId != owner.Record.Id || member.IsStatic || member.BindingKind != "none" ||
            member.BodySha256.Length != 0 || !Provenance(member, owner.Record)) return false;
        bool property = member.Kind == "Property";
        bool setter = member.MethodKind == "PropertySet";
        if (!property && (member.Kind != "Accessor" || member.MethodKind is not ("PropertyGet" or "PropertySet"))) return false;
        if (!property && !member.Name.StartsWith(setter ? "set_" : "get_", StringComparison.Ordinal)) return false;
        string name = property ? member.Name : member.Name.Length > 4 ? member.Name[4..] : "";
        string type = setter ? member.Parameters.Count == 1 ? member.Parameters[0].Type : "" : member.Type;
        if (Rust(type).Length == 0 || (!setter && member.Parameters.Count != 0) ||
            setter && (member.ReturnType != "void" || member.Parameters[0].RefKind != "None")) return false;
        var matches = (from field in members.Values
                       where field.ContainingTypeId == owner.Record.Id && field.Kind == "Field"
                       from attribute in field.Attributes
                       let match = Attribute.Match(attribute)
                       where match.Success && match.Groups[2].Value == name && Primitive(match.Groups[1].Value) == type
                       select (field, match)).ToList();
        if (matches.Count != 1) return false;
        var (backing, attr) = matches[0];
        int size = Size(backing.Type);
        if (size == 0 || backing.IsStatic || backing.ConstantValue is not null || backing.Origin != "source" ||
            backing.TypeShape != backing.Type || !Provenance(backing, owner.Record) || !backing.FieldOffsetVerified ||
            backing.FieldOffset is not int offset || offset < 0) return false;
        int? extent = owner.SourceExtent ?? owner.Record.EffectiveSize;
        if (extent is null || offset > extent || size > extent - offset ||
            !int.TryParse(attr.Groups[3].Value, out int shift) || !int.TryParse(attr.Groups[4].Value, out int length) ||
            shift < 0 || shift >= size * 8 || length <= 0 || length > size * 8 - shift || type == "bool" && length != 1) return false;
        ulong mask = length == 64 ? ulong.MaxValue : (1UL << length) - 1;
        string get = Render(member.Id, name, type, backing.Type, offset, size, shift, mask, false);
        string set = Render(member.Id, name, type, backing.Type, offset, size, shift, mask, true);
        if (property)
        {
            // A property row is covered only when its source getter AND setter
            // declarations have the corresponding shape. No invented accessor.
            var accessors = members.Values.Where(m => m.ContainingTypeId == owner.Record.Id && m.Origin == "source" &&
                m.Kind == "Accessor" && m.BodySha256.Length == 0 && !m.IsStatic && m.BindingKind == "none" && Provenance(m, owner.Record)).ToList();
            if (!accessors.Any(m => m.Name == "get_" + name && m.MethodKind == "PropertyGet" && m.Type == type && m.Parameters.Count == 0) ||
                !accessors.Any(m => m.Name == "set_" + name && m.MethodKind == "PropertySet" && m.ReturnType == "void" && m.Parameters.Count == 1 && m.Parameters[0].Type == type && m.Parameters[0].RefKind == "None")) return false;
        }
        code = $"{RustFormatting.BoundaryMarker}\nimpl {owner.RustPath} {{\n{(property ? get + set : setter ? set : get)}}}\n";
        return true;
    }

    private static bool Provenance(MemberRecord m, TypeRecord t) => m.SourcePath == t.SourcePath && m.SourcePath.Length > 0 &&
        m.SourceLine > 0 && t.SourceLine > 0 && m.SourceSha256.Length == 64 && m.SourceSha256.All(char.IsAsciiHexDigit) && m.SourceSha256 == t.SourceSha256;

    private static string Render(string id, string name, string type, string backing, int offset, int size, int shift, ulong mask, bool setter)
    {
        string suffix = RustFormatting.SnakeCase(name) + "_" + Repository.Sha(id)[..10];
        string maskText = mask.ToString(CultureInfo.InvariantCulture) + "u64";
        string read = $"{Rust(backing)}::from_le_bytes(bytes.get({offset}..{offset + size})?.try_into().ok()?) as u64";
        if (!setter)
        {
            string result = type == "bool" ? $"((value >> {shift}) & {maskText}) != 0" : $"(((value >> {shift}) & {maskText}) as {Rust(type)})";
            return $"    pub fn get_{suffix}_from_bytes(bytes: &[u8]) -> Option<{Rust(type)}> {{\n        let value = {read};\n        Some({result})\n    }}\n";
        }
        return $"    pub fn set_{suffix}_in_bytes(bytes: &mut [u8], value: {Rust(type)}) -> Option<()> {{\n" +
            $"        let old = {read};\n        let next = (old & !({maskText} << {shift})) | (((value as u64) & {maskText}) << {shift});\n" +
            $"        bytes.get_mut({offset}..{offset + size})?.copy_from_slice(&(next as {Rust(backing)}).to_le_bytes());\n        Some(())\n    }}\n";
    }
}
