using System.Globalization;

namespace Andromeda.FfxivApiGen;

/// <summary>
/// Emits the deliberately smaller source-helper family which is safe to use
/// before the general semantic helper language is admitted by the root writer.
/// A source alias is only a getter whose bound body is one direct field read.
/// </summary>
internal static class SourceAliasEmitter
{
    private sealed record Primitive(string CanonicalType, string RustType, int Size, bool Boolean);

    internal static bool TryEmit(
        MemberRecord member,
        NativeHelperBody body,
        TypeRecord owner,
        RustTypeInfo ownerInfo,
        IReadOnlyDictionary<string, MemberRecord> members,
        out string code,
        out string reason)
    {
        code = "";
        reason = "";
        if (member is null || body is null) return Reject("member and semantic body are required", out reason);
        if (owner is null || ownerInfo is null) return Reject("source alias owner metadata is required", out reason);
        if (member.Kind != "Accessor" || member.MethodKind != "PropertyGet" || !member.Name.StartsWith("get_", StringComparison.Ordinal) || member.Name.Length <= 4)
            return Reject("source alias requires a valid instance PropertyGet accessor name", out reason);
        if (member.IsStatic) return Reject("source alias requires a nonstatic accessor", out reason);
        if (member.Parameters.Count != 0) return Reject("source alias requires a parameterless getter", out reason);
        if (member.BindingKind != "none") return Reject("source alias requires an unbound source helper", out reason);
        if (member.Origin != "source") return Reject("source alias requires a source-origin accessor", out reason);
        if (ownerInfo.Record.Id != member.ContainingTypeId || owner.Id != member.ContainingTypeId)
            return Reject("source alias owner does not exactly match the accessor owner", out reason);
        if (owner.Origin != "source" || owner.IsGenericInstance || owner.GenericArity != 0 || ownerInfo.Record.Origin != "source" || ownerInfo.Record.IsGenericInstance || ownerInfo.Record.GenericArity != 0)
            return Reject("source alias requires a nongeneric source owner", out reason);
        if (!HasSourceProvenance(owner.SourcePath, owner.SourceSha256, owner.SourceLine)) return Reject("source alias owner source provenance is incomplete", out reason);
        if (!HasSourceProvenance(ownerInfo.Record.SourcePath, ownerInfo.Record.SourceSha256, ownerInfo.Record.SourceLine) || ownerInfo.Record.SourcePath != owner.SourcePath || ownerInfo.Record.SourceSha256 != owner.SourceSha256)
            return Reject("source alias emitted owner provenance is not coherent", out reason);
        if (!HasSourceProvenance(member.SourcePath, member.SourceSha256, member.SourceLine) || member.SourcePath != owner.SourcePath || member.SourceSha256 != owner.SourceSha256)
            return Reject("source alias accessor source provenance is not coherent with its owner", out reason);
        if (!ownerInfo.Emitted) return Reject("source alias owner was not emitted", out reason);
        if (!string.Equals(member.Id, body.MemberId, StringComparison.Ordinal))
            return Reject("semantic body member id does not match the exact accessor", out reason);
        if (!IsSha256(member.BodySha256)) return Reject("source alias requires a nonempty member semantic body hash", out reason);
        if (!IsSha256(body.BodySha256) || !string.Equals(member.BodySha256, body.BodySha256, StringComparison.Ordinal))
            return Reject("semantic body hash does not match the exact member body hash", out reason);
        if (!string.Equals(body.SourcePath, member.SourcePath, StringComparison.Ordinal) || body.SourceLine != member.SourceLine || !string.Equals(body.Origin, member.Origin, StringComparison.Ordinal))
            return Reject("semantic body provenance does not match the member source record", out reason);
        if (!string.Equals(body.Status, "supported", StringComparison.Ordinal))
            return Reject("semantic body is not supported: " + (body.UnsupportedReason.Length == 0 ? "unsupported body" : body.UnsupportedReason), out reason);
        if (body.Nodes.Count != 1) return Reject("source alias body must contain exactly one semantic node", out reason);
        NativeHelperNode node = body.Nodes[0];
        if (node.NodeId != "0" || node.Kind != "field-read" || node.Children.Count != 0)
            return Reject("source alias body must be an exact root field-read with no children", out reason);
        if (!members.TryGetValue(node.FieldId, out MemberRecord? field)) return Reject("source alias field identity is unresolved", out reason);
        if (field.ContainingTypeId != owner.Id || field.Kind != "Field" || field.IsStatic || field.ConstantValue is not null || field.Origin != "source")
            return Reject("source alias field must be an exact same-owner instance field", out reason);
        if (!HasSourceProvenance(field.SourcePath, field.SourceSha256, field.SourceLine) || field.SourcePath != owner.SourcePath || field.SourceSha256 != owner.SourceSha256)
            return Reject("source alias field source provenance is not coherent with its owner", out reason);
        if (!field.FieldOffsetVerified || field.FieldOffset is not int offset || offset < 0)
            return Reject("source alias field offset is not verified", out reason);
        if (!string.Equals(Canonical(member.Type), Canonical(member.ReturnType), StringComparison.Ordinal) || !TryPrimitive(field.Type, field.TypeShape, out Primitive primitive) || !TryPrimitive(member.ReturnType, member.TypeShape, out Primitive returnPrimitive) || primitive.CanonicalType != returnPrimitive.CanonicalType)
            return Reject("source alias field and accessor types are not the exact same supported primitive", out reason);
        if (!TryPrimitive(node.Type, node.Type, out Primitive nodePrimitive) || nodePrimitive.CanonicalType != primitive.CanonicalType)
            return Reject("source alias field-read type is not the exact field type", out reason);
        int? extent = ownerInfo.SourceExtent ?? owner.EffectiveSize;
        if (extent is not int sourceExtent || sourceExtent <= 0) return Reject("source alias owner extent is unresolved", out reason);
        if (offset > sourceExtent || primitive.Size > sourceExtent - offset)
            return Reject("source alias field span is outside the verified owner extent", out reason);

        string name = HelperName(member, members);
        string end = (offset + primitive.Size).ToString(CultureInfo.InvariantCulture);
        string start = offset.ToString(CultureInfo.InvariantCulture);
        string resultType = primitive.Boolean ? "bool" : primitive.RustType;
        var output = new System.Text.StringBuilder();
        output.AppendLine(RustFormatting.BoundaryMarker);
        output.AppendLine($"impl {ownerInfo.RustPath} {{");
        output.AppendLine($"    {RustFormatting.SourceNameAttribute(member.Name)}");
        output.AppendLine($"    #[inline] pub fn {name}_from_bytes(bytes: &[u8]) -> core::option::Option<{resultType}> {{");
        output.AppendLine(primitive.Boolean
            ? $"        Some(bytes.get({start}..{end})?.first().copied()? != 0)"
            : $"        Some(<{primitive.RustType}>::from_ne_bytes(bytes.get({start}..{end})?.try_into().ok()?))");
        output.AppendLine("    }");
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
            "bool" => new Primitive("bool", "bool", 1, true),
            "byte" => new Primitive("byte", "u8", 1, false),
            "sbyte" => new Primitive("sbyte", "i8", 1, false),
            "short" => new Primitive("short", "i16", 2, false),
            "ushort" => new Primitive("ushort", "u16", 2, false),
            "int" => new Primitive("int", "i32", 4, false),
            "uint" => new Primitive("uint", "u32", 4, false),
            "long" => new Primitive("long", "i64", 8, false),
            "ulong" => new Primitive("ulong", "u64", 8, false),
            "float" => new Primitive("float", "f32", 4, false),
            "double" => new Primitive("double", "f64", 8, false),
            "char" => new Primitive("char", "u16", 2, false),
            _ => null
        };
        if (result is null) return false;
        primitive = result;
        return true;
    }

    private static string Canonical(string value)
    {
        string normalized = value.Replace("global::", "", StringComparison.Ordinal).Trim();
        return normalized switch
        {
            "System.Boolean" => "bool", "System.Byte" => "byte", "System.SByte" => "sbyte",
            "System.Int16" => "short", "System.UInt16" => "ushort", "System.Int32" => "int", "System.UInt32" => "uint",
            "System.Int64" => "long", "System.UInt64" => "ulong", "System.Single" => "float", "System.Double" => "double",
            "System.Char" => "char", "System.IntPtr" => "nint", "System.UIntPtr" => "nuint", _ => normalized
        };
    }

    private static string HelperName(MemberRecord member, IReadOnlyDictionary<string, MemberRecord> members)
    {
        string baseName = RustFormatting.SnakeCase(member.Name[4..]);
        string candidate = baseName + "_from_bytes";
        bool collision = members.Values.Any(other => other.ContainingTypeId == member.ContainingTypeId && other.Id != member.Id &&
            (RustFormatting.SnakeCase(other.Name) == candidate || (other.Name.StartsWith("get_", StringComparison.Ordinal) && RustFormatting.SnakeCase(other.Name[4..]) + "_from_bytes" == candidate)));
        return collision ? baseName + "_" + Repository.Sha(member.Id)[..8] : baseName;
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
