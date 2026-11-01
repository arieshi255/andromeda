using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using System.Text.RegularExpressions;

namespace Andromeda.FfxivApiGen;

/// Derives only layout definitions in an isolated copy of the frozen data tree.
/// Binding specs, ABI/hash declarations, routes and registration files are copied
/// byte-for-byte; this candidate is never installed or selected by runtime code.
internal static class LegacyLayoutCandidateEmitter
{
    private static readonly JsonSerializerOptions JsonOptions = new() { PropertyNamingPolicy = JsonNamingPolicy.CamelCase, WriteIndented = true };

    internal static void Emit(IrDocument ir, string irPath, string output, string metadataRoot, string planPath, string witnessPath)
    {
        CandidateBindingMetadataEmitter.ValidateDestination(output, Path.Combine(output, "rust"));
        using JsonDocument plan = JsonDocument.Parse(File.ReadAllText(planPath));
        JsonElement root = plan.RootElement;
        if (root.GetProperty("discriminator").GetString() != "andromeda.legacy-layout-plan.v1" ||
            root.GetProperty("irSha256").GetString() != Hash(irPath) ||
            root.GetProperty("baselineMetadataSha256").GetString() != HashDirectory(metadataRoot) ||
            root.GetProperty("frameworkWitnessSha256").GetString() != Hash(witnessPath))
            throw new InvalidOperationException("legacy layout candidate provenance mismatch");
        using JsonDocument witnesses = JsonDocument.Parse(File.ReadAllText(witnessPath));
        JsonElement witness = witnesses.RootElement;
        if (witness.GetProperty("discriminator").GetString() != "andromeda.framework-layout-witnesses.v1" ||
            witness.GetProperty("generatorBinarySha256").GetString() != Hash(typeof(Program).Assembly.Location) ||
            witness.GetProperty("processArchitecture").GetString() != "X64")
            throw new InvalidOperationException("legacy layout framework witness identity mismatch");
        var bySignature = ir.Types.ToDictionary(type => Normalize(type.Signature), StringComparer.Ordinal);
        foreach (JsonElement row in witness.GetProperty("types").EnumerateArray())
        {
            if (Hash(row.GetProperty("assemblyPath").GetString()!) != row.GetProperty("assemblySha256").GetString())
                throw new InvalidOperationException("framework assembly changed");
            JsonElement observation = row.GetProperty("observation");
            string signature = row.GetProperty("signature").GetString()!;
            TypeRecord type = new()
            {
                Id = "T:framework:" + signature, Signature = signature, Kind = "struct", Origin = "framework",
                EffectiveSize = observation.GetProperty("size").GetInt32(),
                EffectiveStride = observation.GetProperty("stride").GetInt32(),
                Alignment = observation.GetProperty("alignment").GetInt32()
            };
            if (!bySignature.TryAdd(Normalize(signature), type))
                throw new InvalidOperationException("framework witness duplicates IR type");
        }
        var owners = ir.Types.ToDictionary(type => type.Id, StringComparer.Ordinal);
        var fieldsByOwner = ir.Members.Where(member => member.Kind == "Field" && !member.IsStatic && member.ConstantValue is null)
            .GroupBy(member => member.ContainingTypeId).ToDictionary(group => group.Key, group => group.OrderBy(field => field.FieldOffset).ThenBy(field => field.Id, StringComparer.Ordinal).ToArray(), StringComparer.Ordinal);
        var layouts = new Dictionary<string, CandidateLayout>(StringComparer.Ordinal);
        foreach (JsonElement row in root.GetProperty("layouts").EnumerateArray())
        {
            string key = row.GetProperty("reference").GetString()!;
            if (!Regex.IsMatch(key, "^super::layouts_[0-9]{3}::Layout_[0-9a-f]{12}$", RegexOptions.CultureInvariant))
                throw new InvalidOperationException("invalid legacy layout reference");
            TypeRecord owner = owners[row.GetProperty("ownerId").GetString()!];
            if (owner.EffectiveSize is not > 0 || owner.EffectiveStride is not > 0 || owner.Alignment is not > 0)
                throw new InvalidOperationException("legacy owner lacks measured layout: " + owner.Id);
            var fields = new List<CandidateField>();
            foreach (MemberRecord field in fieldsByOwner.GetValueOrDefault(owner.Id) ?? [])
            {
                if (!field.FieldOffsetVerified || field.FieldOffset is not int offset)
                    throw new InvalidOperationException("legacy field offset unverified: " + field.Id);
                (int width, int alignment, int stride, string kind) = Extent(field, bySignature);
                if (offset < 0 || width <= 0 || width > owner.EffectiveSize.Value - offset || alignment <= 0 || stride <= 0)
                    throw new InvalidOperationException("legacy source field exceeds measured owner: " + field.Id);
                fields.Add(new CandidateField { Name = field.Name, Offset = offset, Width = width, Alignment = alignment, Stride = stride, Kind = kind });
            }
            if (!layouts.TryAdd(key, new CandidateLayout { OwnerId = owner.Id, SchemaId = row.GetProperty("schemaId").GetUInt64(), PointeeSize = owner.EffectiveSize.Value, PointeeAlignment = owner.Alignment.Value, Stride = owner.EffectiveStride.Value, Fields = fields }))
                throw new InvalidOperationException("duplicate legacy layout plan");
        }
        string destination = Path.Combine(output, "metadata");
        if (Directory.Exists(destination) || File.Exists(destination) || new DirectoryInfo(destination).LinkTarget is not null)
            throw new InvalidOperationException("legacy candidate destination must be new");
        Directory.CreateDirectory(destination);
        var consumed = new HashSet<string>(StringComparer.Ordinal);
        foreach (string source in Directory.GetFiles(metadataRoot, "*.rs").OrderBy(value => value, StringComparer.Ordinal))
        {
            if ((File.GetAttributes(source) & FileAttributes.ReparsePoint) != 0) throw new InvalidOperationException("legacy source file is a symlink");
            if (!Path.GetFileName(source).StartsWith("layouts_", StringComparison.Ordinal))
            {
                File.Copy(source, Path.Combine(destination, Path.GetFileName(source)), overwrite: false);
                continue;
            }
            string text = File.ReadAllText(source);
            if (Path.GetFileName(source).StartsWith("layouts_", StringComparison.Ordinal))
                text = Regex.Replace(text, @"pub static (Layout_[0-9a-f]{12}): LayoutContract = (.*?);", match =>
                {
                    string key = "super::" + Path.GetFileNameWithoutExtension(source) + "::" + match.Groups[1].Value;
                    if (!consumed.Add(key) || !layouts.TryGetValue(key, out CandidateLayout? layout)) throw new InvalidOperationException("legacy layout plan/source mismatch");
                    return RustLayout(match.Groups[1].Value, layout);
                }, RegexOptions.Singleline | RegexOptions.CultureInvariant);
            File.WriteAllText(Path.Combine(destination, Path.GetFileName(source)), text);
        }
        if (!consumed.SetEquals(layouts.Keys)) throw new InvalidOperationException("legacy layout plan is incomplete");
        File.WriteAllText(Path.Combine(output, "derived-layouts.json"), JsonSerializer.Serialize(layouts, JsonOptions) + "\n");
        File.WriteAllText(Path.Combine(output, "candidate-manifest.json"), JsonSerializer.Serialize(new
        {
            schemaVersion = 1, discriminator = "andromeda.legacy-layout-candidate.v1",
            irSha256 = Hash(irPath), baselineMetadataSha256 = HashDirectory(metadataRoot),
            frameworkWitnessSha256 = Hash(witnessPath), planSha256 = Hash(planPath),
            generatorBinarySha256 = Hash(typeof(Program).Assembly.Location),
            outputMetadataSha256 = HashDirectory(destination), layoutCount = layouts.Count,
            authorized = false
        }, JsonOptions) + "\n");
        Console.WriteLine("derived isolated legacy layouts: " + layouts.Count);
    }

    private static (int Width, int Alignment, int Stride, string Kind) Extent(MemberRecord field, IReadOnlyDictionary<string, TypeRecord> types)
    {
        if (field.IsPointer || field.TypeShape.StartsWith("pointer(", StringComparison.Ordinal) || field.TypeShape.StartsWith("function-pointer(", StringComparison.Ordinal)) return (8, 8, 8, "pointer");
        string? primitive = AbiProjectionPrimitives.Primitive(field.Type);
        int primitiveSize = AbiProjectionPrimitives.PrimitiveSizeOf(primitive ?? "");
        if (primitiveSize > 0)
            return (checked(primitiveSize * (field.FixedLength ?? 1)), Math.Min(primitiveSize, 8), primitiveSize, primitive is "f32" or "f64" ? "float" : "integer");
        if (!types.TryGetValue(Normalize(field.Type), out TypeRecord? nested))
        {
            if (field.FixedLength is not > 0 || field.ElementType.Length == 0) throw new InvalidOperationException("legacy field type unresolved: " + field.Id);
            var element = Extent(new MemberRecord { Id = field.Id, Type = field.ElementType, TypeShape = field.ElementType }, types);
            return (checked(element.Stride * field.FixedLength.Value), element.Alignment, element.Stride, "bytes");
        }
        if (nested.Kind == "enum")
        {
            int size = AbiProjectionPrimitives.PrimitiveSizeOf(AbiProjectionPrimitives.Primitive(nested.EnumUnderlyingType) ?? "");
            if (size <= 0) throw new InvalidOperationException("legacy enum underlying layout unresolved: " + field.Id);
            // Keep the frozen nominal-kind convention for named enum fields;
            // function ABI enum carriers are validated independently.
            return (size, size, size, "aggregate");
        }
        if (nested.EffectiveSize is not > 0 || nested.EffectiveStride is not > 0 || nested.Alignment is not > 0)
            throw new InvalidOperationException("legacy nested layout unmeasured: " + field.Id);
        if (field.FixedLength is int count && (count <= 0 || !nested.Attributes.Contains($"System.Runtime.CompilerServices.InlineArrayAttribute({count})", StringComparer.Ordinal)))
            throw new InvalidOperationException("legacy inline-array evidence missing: " + field.Id);
        return (nested.EffectiveSize.Value, nested.Alignment.Value, nested.EffectiveStride.Value, field.FixedLength is null ? "aggregate" : "bytes");
    }

    private static string RustLayout(string name, CandidateLayout layout)
    {
        string fields = string.Join(", ", layout.Fields.Select(field => $"FieldContract::new({field.Offset}u32, {field.Width}u32, {field.Alignment}u32, {field.Stride}u32, FieldKind::{field.Kind switch { "integer" => "Integer", "float" => "Float", "pointer" => "Pointer", "bytes" => "Bytes", _ => "Aggregate" }})"));
        return $"pub static {name}: LayoutContract = LayoutContract::new({layout.SchemaId}u64, {layout.PointeeSize}u32, {layout.PointeeAlignment}u32, {layout.Stride}u32).with_fields(&[{fields}]);";
    }

    private static string Normalize(string value) => value.Replace("global::", "", StringComparison.Ordinal);
    private static string Hash(string path) { using FileStream stream = File.OpenRead(path); return Convert.ToHexString(SHA256.HashData(stream)).ToLowerInvariant(); }
    private static string HashDirectory(string path)
    {
        StringBuilder text = new();
        foreach (string file in Directory.GetFiles(path, "*.rs", SearchOption.AllDirectories).OrderBy(value => value, StringComparer.Ordinal))
            text.Append(Path.GetRelativePath(path, file)).Append(':').Append(Hash(file)).Append('\n');
        return Convert.ToHexString(SHA256.HashData(Encoding.UTF8.GetBytes(text.ToString()))).ToLowerInvariant();
    }
}
