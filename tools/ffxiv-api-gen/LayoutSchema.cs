using System.Security.Cryptography;
using System.Text.Encodings.Web;
using System.Text.Json;

namespace Andromeda.FfxivApiGen;

/// Canonical layout/projection inputs, separate from executable route addresses
/// and public method spellings. Unknown measurements stay explicit nulls.
internal static class LayoutSchema
{
    internal static byte[] Encode(IrDocument ir, IEnumerable<FrozenBinding> bindings)
    {
        var framework = FrameworkLayouts.ReachableTypes(ir).Where(type => !ir.Types.Any(existing => existing.Id == type.Id)).ToArray();
        var fields = ir.Members.Concat(FrameworkLayouts.MembersFor(framework)).Where(member => member.Kind == "Field" && !member.IsStatic && member.ConstantValue is null)
            .GroupBy(member => member.ContainingTypeId).ToDictionary(group => group.Key, group => group.OrderBy(member => member.Id, StringComparer.Ordinal).ToArray());
        var manifest = new
        {
            schemaVersion = 2,
            discriminator = "andromeda.ffxiv.layout-projections.v2",
            types = ir.Types.Concat(framework).OrderBy(type => type.Id, StringComparer.Ordinal).Select(type => new
            {
                type.Id, type.Kind, type.LayoutKind, type.EffectiveSize, type.Alignment, type.EffectiveStride,
                type.Packing, type.EnumUnderlyingType, type.GenericDefinitionId, type.GenericArguments,
                inheritance = type.Inheritance.OrderBy(item => item.Order).ThenBy(item => item.Path, StringComparer.Ordinal)
                    .Select(item => new { item.BaseTypeId, item.Path, item.Order, item.ParentOffset, item.EffectiveOffset }),
                fields = (fields.GetValueOrDefault(type.Id) ?? []).Select(field => new
                {
                    field.Id, field.Name, field.Type, field.TypeShape, field.FieldOffset, field.FieldOffsetVerified,
                    field.FixedLength, field.ElementType, field.IsPointer, field.FunctionPointerCallingConvention
                })
            }),
            closedGenericLayouts = ir.ClosedGenericLayouts.OrderBy(type => type.TypeId, StringComparer.Ordinal)
                .ThenBy(type => type.TypeDisplay, StringComparer.Ordinal).Select(type => new
                {
                    type.TypeId, type.GenericDefinitionId, type.GenericArguments, type.TypeDisplay,
                    type.Size, type.Stride, type.Alignment, type.Pack, type.LayoutKind,
                    fields = type.FieldOffsets.Keys.Union(type.FieldTypes.Keys).OrderBy(name => name, StringComparer.Ordinal)
                        .Select(name => new { name, offset = type.FieldOffsets.TryGetValue(name, out int offset) ? (int?)offset : null,
                            type = type.FieldTypes.GetValueOrDefault(name) })
                }),
            bindings = bindings.OrderBy(binding => binding.LogicalId, StringComparer.Ordinal)
                .Select(binding => new { binding.LogicalId, layout = binding.Layout is JsonElement layout ? Canonical(layout) : null })
        };
        return JsonSerializer.SerializeToUtf8Bytes(manifest, Options);
    }

    internal static byte[] Hash(IrDocument ir, IEnumerable<FrozenBinding> bindings) => SHA256.HashData(Encode(ir, bindings));

    private static object? Canonical(JsonElement value) => value.ValueKind switch
    {
        JsonValueKind.Object => value.EnumerateObject().OrderBy(property => property.Name, StringComparer.Ordinal)
            .ToDictionary(property => property.Name, property => Canonical(property.Value)),
        JsonValueKind.Array => value.EnumerateArray().Select(Canonical).ToArray(),
        JsonValueKind.Null => null,
        _ => value
    };

    internal static void Write(IrDocument ir, IEnumerable<FrozenBinding> bindings, string path)
    {
        byte[] bytes = Encode(ir, bindings);
        File.WriteAllBytes(path, bytes);
        Console.WriteLine($"LAYOUT_MANIFEST_BODY_DONE types={ir.Types.Count} sha256={Convert.ToHexString(SHA256.HashData(bytes)).ToLowerInvariant()}");
    }

    private static readonly JsonSerializerOptions Options = new()
    {
        PropertyNamingPolicy = JsonNamingPolicy.CamelCase,
        Encoder = JavaScriptEncoder.UnsafeRelaxedJsonEscaping
    };

    internal static void RunRegressionTests()
    {
        static IrDocument Input(int offset, string shape = "uint", int? length = null) => new()
        {
            Types = [new TypeRecord { Id = "T:Receiver", Kind = "struct", EffectiveSize = 16, Alignment = 8, EffectiveStride = 16 }],
            Members = [new MemberRecord { Id = "F:Receiver.Value", ContainingTypeId = "T:Receiver", Name = "Value", Kind = "Field", Type = "uint", TypeShape = shape, FieldOffset = offset, FieldOffsetVerified = true, FixedLength = length }]
        };
        byte[] baseline = Hash(Input(0), []);
        foreach (IrDocument changed in new[] { Input(8), Input(0, "float"), Input(0, length: 2) })
            if (baseline.SequenceEqual(Hash(changed, []))) throw new InvalidOperationException("layout schema missed same-size projection mutation");
        var left = new FrozenBinding { LogicalId = "M:Receiver.Call", Layout = JsonSerializer.SerializeToElement(new { fields = new[] { new { offset = 0, width = 4 } } }) };
        var right = new FrozenBinding { LogicalId = left.LogicalId, Layout = JsonSerializer.SerializeToElement(new { fields = new[] { new { offset = 8, width = 4 } } }) };
        if (Hash(Input(0), [left]).SequenceEqual(Hash(Input(0), [right]))) throw new InvalidOperationException("layout schema missed compiled binding projection mutation");
        Console.WriteLine("LAYOUT_SCHEMA_MUTATIONS_BODY_DONE equal-size-offset=changed shape=changed array=changed binding-projection=changed");
    }
}
