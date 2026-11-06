using System.Globalization;
using System.Text;

namespace Andromeda.FfxivApiGen;

/// <summary>
/// Emits only source-owned, non-enum primitive constants whose value was
/// already evaluated by Roslyn and retained in the IR.  This is intentionally
/// separate from enum constants and from native storage members.
/// </summary>
internal static class SourceConstantEmitter
{
    private sealed record Primitive(string CanonicalType, string RustType);

    internal static bool TryEmit(
        MemberRecord member,
        TypeRecord owner,
        RustTypeInfo ownerInfo,
        IReadOnlyDictionary<string, MemberRecord> members,
        out string code,
        out string reason)
    {
        code = "";
        reason = "";
        if (member is null || owner is null || ownerInfo is null) return Reject("source constant metadata is required", out reason);
        if (member.Kind != "Field" || !member.IsStatic || member.ConstantValue is null)
            return Reject("source associated constant requires a static field value", out reason);
        if (owner.Id != member.ContainingTypeId || ownerInfo.Record.Id != owner.Id)
            return Reject("source constant owner does not exactly match the field owner", out reason);
        if (owner.Kind == "enum") return Reject("enum constants use the existing enum emitter", out reason);
        if (owner.Origin != "source" || owner.IsGenericInstance || owner.GenericArity != 0 || ownerInfo.Record.Origin != "source" || ownerInfo.Record.IsGenericInstance || ownerInfo.Record.GenericArity != 0)
            return Reject("source associated constant requires a nongeneric source owner", out reason);
        if (!ownerInfo.Emitted) return Reject("source constant owner was not emitted", out reason);
        if (!HasSourceProvenance(owner.SourcePath, owner.SourceSha256, owner.SourceLine)) return Reject("source constant owner provenance is incomplete", out reason);
        if (!HasSourceProvenance(ownerInfo.Record.SourcePath, ownerInfo.Record.SourceSha256, ownerInfo.Record.SourceLine) || ownerInfo.Record.SourcePath != owner.SourcePath || ownerInfo.Record.SourceSha256 != owner.SourceSha256)
            return Reject("source constant emitted owner provenance is not coherent", out reason);
        if (!HasSourceProvenance(member.SourcePath, member.SourceSha256, member.SourceLine) || member.SourcePath != owner.SourcePath || member.SourceSha256 != owner.SourceSha256)
            return Reject("source constant field provenance is not coherent with its owner", out reason);
        if (member.BindingKind != "none" || member.Origin != "source") return Reject("source associated constant is not an unbound source member", out reason);
        if (!TryPrimitive(member.Type, member.TypeShape, out Primitive primitive)) return Reject("source associated constant type is unsupported", out reason);
        if (!TryLiteral(primitive, member.ConstantValue, out string literal)) return Reject("source associated constant literal is invalid or out of range", out reason);

        string constantName = ConstantName(member, members);
        var output = new StringBuilder();
        output.AppendLine(RustFormatting.BoundaryMarker);
        output.AppendLine($"impl {ownerInfo.RustPath} {{");
        output.AppendLine($"    {RustFormatting.SourceNameAttribute(member.Name)}");
        output.AppendLine($"    pub const {constantName}: {primitive.RustType} = {literal};");
        output.AppendLine("}");
        code = output.ToString();
        return true;
    }

    private static bool TryPrimitive(string type, string shape, out Primitive primitive)
    {
        primitive = null!;
        string canonical = Canonical(type);
        if (!string.Equals(Canonical(shape), canonical, StringComparison.Ordinal)) return false;
        Primitive? result = canonical switch
        {
            "bool" => new Primitive("bool", "bool"),
            "byte" => new Primitive("byte", "u8"),
            "sbyte" => new Primitive("sbyte", "i8"),
            "short" => new Primitive("short", "i16"),
            "ushort" => new Primitive("ushort", "u16"),
            "int" => new Primitive("int", "i32"),
            "uint" => new Primitive("uint", "u32"),
            "long" => new Primitive("long", "i64"),
            "ulong" => new Primitive("ulong", "u64"),
            "float" => new Primitive("float", "f32"),
            "double" => new Primitive("double", "f64"),
            _ => null
        };
        if (result is null) return false;
        primitive = result;
        return true;
    }

    private static bool TryLiteral(Primitive primitive, string value, out string literal)
    {
        literal = "";
        if (value.Length == 0 || value.Trim() != value || value.Any(char.IsWhiteSpace)) return false;
        if (primitive.CanonicalType == "bool")
        {
            if (value is not ("true" or "false")) return false;
            literal = value;
            return true;
        }
        if (primitive.CanonicalType is "float" or "double")
        {
            if (value.Any(character => !(char.IsDigit(character) || character is '+' or '-' or '.' or 'e' or 'E'))) return false;
            if (primitive.CanonicalType == "float")
            {
                if (!float.TryParse(value, NumberStyles.Float, CultureInfo.InvariantCulture, out float parsed) || !float.IsFinite(parsed)) return false;
                string roundTrip = parsed.ToString("R", CultureInfo.InvariantCulture);
                if (!float.TryParse(roundTrip, NumberStyles.Float, CultureInfo.InvariantCulture, out float check) || BitConverter.SingleToInt32Bits(parsed) != BitConverter.SingleToInt32Bits(check)) return false;
                literal = RustFloat(roundTrip, "f32");
            }
            else
            {
                if (!double.TryParse(value, NumberStyles.Float, CultureInfo.InvariantCulture, out double parsed) || !double.IsFinite(parsed)) return false;
                string roundTrip = parsed.ToString("R", CultureInfo.InvariantCulture);
                if (!double.TryParse(roundTrip, NumberStyles.Float, CultureInfo.InvariantCulture, out double check) || BitConverter.DoubleToInt64Bits(parsed) != BitConverter.DoubleToInt64Bits(check)) return false;
                literal = RustFloat(roundTrip, "f64");
            }
            return true;
        }
        if (!value.All(character => char.IsDigit(character) || character is '+' or '-')) return false;
        return primitive.CanonicalType switch
        {
            "byte" => TryInteger<byte>(value, byte.TryParse, out literal),
            "sbyte" => TryInteger<sbyte>(value, sbyte.TryParse, out literal),
            "short" => TryInteger<short>(value, short.TryParse, out literal),
            "ushort" => TryInteger<ushort>(value, ushort.TryParse, out literal),
            "int" => TryInteger<int>(value, int.TryParse, out literal),
            "uint" => TryInteger<uint>(value, uint.TryParse, out literal),
            "long" => TryInteger<long>(value, long.TryParse, out literal),
            "ulong" => TryInteger<ulong>(value, ulong.TryParse, out literal),
            _ => false
        };
    }

    private static bool TryInteger<T>(string value, TryParseHandler<T> parser, out string literal)
    {
        literal = "";
        if (!parser(value, NumberStyles.Integer, CultureInfo.InvariantCulture, out T parsed)) return false;
        literal = Convert.ToString(parsed, CultureInfo.InvariantCulture) ?? "";
        return literal.Length != 0;
    }

    private delegate bool TryParseHandler<T>(string value, NumberStyles style, IFormatProvider provider, out T result);

    private static string RustFloat(string value, string suffix)
    {
        if (!value.Contains('.', StringComparison.Ordinal) && !value.Contains('e', StringComparison.OrdinalIgnoreCase)) value += ".0";
        return value + "_" + suffix;
    }

    private static string ConstantName(MemberRecord member, IReadOnlyDictionary<string, MemberRecord> members)
    {
        string baseName = RustFormatting.UpperSnakeCase(member.Name);
        var used = new HashSet<string>(StringComparer.Ordinal);
        foreach (MemberRecord other in members.Values.Where(other => other.ContainingTypeId == member.ContainingTypeId && other.Id != member.Id))
        {
            if (other.ConstantValue is not null) used.Add(RustFormatting.UpperSnakeCase(other.Name));
            if (other.Kind == "Field")
            {
                string fieldName = RustFormatting.UpperSnakeCase(other.Name);
                used.Add(fieldName + "_OFFSET");
                used.Add(fieldName + "_SOURCE_OFFSET");
                used.Add(fieldName + "_FUNCTION_POINTER_SIGNATURE");
                used.Add(fieldName + "_FUNCTION_POINTER_CALLING_CONVENTION");
            }
        }
        if (!used.Contains(baseName)) return baseName;
        string hash = Repository.Sha(member.Id).ToUpperInvariant();
        string candidate = baseName + "_" + hash[..8];
        return used.Contains(candidate) ? baseName + "_" + hash : candidate;
    }

    private static string Canonical(string value)
    {
        string normalized = value.Replace("global::", "", StringComparison.Ordinal).Trim();
        return normalized switch
        {
            "System.Boolean" => "bool", "System.Byte" => "byte", "System.SByte" => "sbyte",
            "System.Int16" => "short", "System.UInt16" => "ushort", "System.Int32" => "int", "System.UInt32" => "uint",
            "System.Int64" => "long", "System.UInt64" => "ulong", "System.Single" => "float", "System.Double" => "double", _ => normalized
        };
    }

    private static bool HasSourceProvenance(string path, string hash, int line)
        => path.Length != 0 && IsSha256(hash) && line > 0;

    private static bool IsSha256(string value)
        => value.Length == 64 && value.All(static character => char.IsAsciiHexDigit(character));

    private static bool Reject(string value, out string reason)
    {
        reason = value;
        return false;
    }
}
