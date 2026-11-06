using System.Globalization;
using System.Text.RegularExpressions;

namespace Andromeda.FfxivApiGen;

/// Reads a generated getter from its source backing-field contract, without
/// admitting or emitting the generated helper body as a source implementation.
internal static class SourceGeneratedBitfieldReader
{
    private static readonly Regex Attribute = new("^InteropGenerator\\.Runtime\\.Attributes\\.BitFieldAttribute<System\\.(Boolean|Byte|SByte|Int16|UInt16|Int32|UInt32|Int64|UInt64)>\\(\"([A-Za-z_][A-Za-z0-9_]*)\", ([0-9]+), ([0-9]+)\\)$", RegexOptions.CultureInvariant);
    private static string Primitive(string name) => name switch {
        "Boolean" => "bool", "Byte" => "byte", "SByte" => "sbyte", "Int16" => "short", "UInt16" => "ushort",
        "Int32" => "int", "UInt32" => "uint", "Int64" => "long", "UInt64" => "ulong", _ => ""
    };

    internal static bool TryRead(MemberRecord getter, RustTypeInfo owner, IReadOnlyDictionary<string, MemberRecord> members, out string expression)
    {
        expression = "";
        if (!owner.Emitted || !owner.Record.Id.StartsWith("T:", StringComparison.Ordinal) || owner.Record.Origin != "source" || owner.Record.GenericArity != 0 || owner.Record.IsGenericInstance ||
            getter.Origin != "generated" || getter.ContainingTypeId != owner.Record.Id || getter.Kind != "Accessor" ||
            getter.MethodKind != "PropertyGet" || getter.IsStatic || getter.BindingKind != "none" || getter.Parameters.Count != 0 ||
            getter.TypeShape != getter.Type || getter.ReturnType != getter.Type || !getter.Name.StartsWith("get_", StringComparison.Ordinal) ||
            getter.Id != "M:" + owner.Record.Id[2..] + "." + getter.Name + "~System." + ClrName(getter.Type)) return false;
        string name = getter.Name[4..];
        var matches = (from field in members.Values
                       where field.ContainingTypeId == owner.Record.Id && field.Kind == "Field"
                       from text in field.Attributes
                       let attribute = Attribute.Match(text)
                       where attribute.Success && attribute.Groups[2].Value == name && Primitive(attribute.Groups[1].Value) == getter.Type
                       select (field, attribute)).ToList();
        if (matches.Count != 1) return false;
        var (backing, attr) = matches[0];
        if (backing.Origin != "source" || backing.IsStatic || backing.ConstantValue is not null || backing.TypeShape != backing.Type ||
            !SourceIntegerGetterEmitter.Provenance(backing, owner.Record) || !backing.FieldOffsetVerified ||
            !SourceIntegerGetterEmitter.Integers.TryGetValue(backing.Type, out var integer) || integer.Signed ||
            backing.FieldOffset is not int offset || offset < 0) return false;
        int? extent = owner.SourceExtent ?? owner.Record.EffectiveSize;
        if (extent is null || offset > extent || integer.Bytes > extent - offset ||
            !int.TryParse(attr.Groups[3].Value, out int shift) || !int.TryParse(attr.Groups[4].Value, out int width) ||
            shift < 0 || shift >= integer.Bytes * 8 || width <= 0 || width > integer.Bytes * 8 - shift ||
            getter.Type == "bool" && width != 1) return false;
        ulong mask = width == 64 ? ulong.MaxValue : (1UL << width) - 1;
        string read = $"{integer.Rust}::from_le_bytes(bytes.get({offset}..{offset + integer.Bytes})?.try_into().ok()?) as u64";
        string bits = $"((({read}) >> {shift}) & {mask.ToString(CultureInfo.InvariantCulture)}u64)";
        expression = getter.Type == "bool" ? $"({bits} != 0)" : $"({bits} as {SourceIntegerGetterEmitter.Integers[getter.Type].Rust})";
        return true;
    }

    private static string ClrName(string type) => type switch {
        "bool" => "Boolean", "byte" => "Byte", "sbyte" => "SByte", "short" => "Int16", "ushort" => "UInt16",
        "int" => "Int32", "uint" => "UInt32", "long" => "Int64", "ulong" => "UInt64", _ => ""
    };
}
