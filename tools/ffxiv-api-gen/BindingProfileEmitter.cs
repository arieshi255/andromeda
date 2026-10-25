using System.Security.Cryptography;
using System.Text;
using System.Text.Json;

namespace Andromeda.FfxivApiGen;

/// Canonical, typed metadata facts consumed by the checked-in Rust profile
/// artifact.  This helper intentionally emits facts from the frozen IR rows;
/// it never invents a signature or derives identity from a Rust method hash.
internal static class BindingProfileEmitter
{
    public static string LogicalId(MemberRecord member) => member.Id;

    public static string EmitFrozen(IrDocument ir, CoverageDocument coverage, string output, string irSha256 = "", string? semanticMappingPath = null)
    {
        IReadOnlyList<MemberRecord> members = FrozenRouting.Select(ir, coverage.Members);
        var typeById = ir.Types.ToDictionary(static type => type.Id, StringComparer.Ordinal);
        var membersByOwner = ir.Members.GroupBy(static member => member.ContainingTypeId)
            .ToDictionary(static group => group.Key, static group => group.ToList(), StringComparer.Ordinal);
        var projection = AbiProjection.For(typeById, new Dictionary<string, string>(StringComparer.Ordinal), membersByOwner);
        IReadOnlyDictionary<string, CompiledLayout> compiledLayouts = LoadCompiledLayouts(semanticMappingPath);
        var records = members.Select(member => BuildRecord(member, typeById, projection, membersByOwner, compiledLayouts)).ToArray();
        var document = new FrozenRoutingDocument
        {
            SchemaVersion = 1,
            IrSha256 = irSha256,
            CallableCount = records.Length,
            CoverageIdSetSha256 = FrozenRouting.CanonicalIdSetSha256(records.Select(static record => record.LogicalId)),
            Entries = records
        };
        string json = JsonSerializer.Serialize(document, new JsonSerializerOptions { PropertyNamingPolicy = JsonNamingPolicy.CamelCase });
        Directory.CreateDirectory(Path.GetDirectoryName(Path.GetFullPath(output))!);
        File.WriteAllText(output, json + "\n");
        return output;
    }

    private static FrozenRoutingRecord BuildRecord(MemberRecord member, IReadOnlyDictionary<string, TypeRecord> types, AbiProjectionContext projection, IReadOnlyDictionary<string, List<MemberRecord>> membersByOwner, IReadOnlyDictionary<string, CompiledLayout> compiledLayouts)
    {
        bool hasReceiver = !member.IsStatic || member.BindingKind == "virtual";
        string returnDisplay = string.IsNullOrWhiteSpace(member.ReturnType) ? member.Type : member.ReturnType;
        AbiValueProjection? returnProjection = null;
        string returnRust = Lower(returnDisplay, member.TypeShape);
        if (!IsVoid(returnDisplay))
        {
            if (!projection.TryReturn(returnDisplay, member.TypeShape, returnRust, member.IsPointer, hasReceiver, out returnProjection!, out string rejection))
                throw new InvalidOperationException($"{member.Id}: {rejection}");
        }

        List<FrozenCarrier> arguments = [];
        List<FrozenCarrier> hashArguments = [];
        List<FrozenCallback> callbacks = [];
        for (int index = 0; index < member.Parameters.Count; index++)
        {
            ParameterRecord parameter = member.Parameters[index];
            bool byReference = !string.Equals(parameter.RefKind, "none", StringComparison.OrdinalIgnoreCase);
            string lowered = Lower(parameter.Type, parameter.TypeShape);
            AbiValueProjection? parameterProjection = null;
            if (byReference)
            {
                arguments.Add(new FrozenCarrier { Kind = "pointer", Width = 8 });
                hashArguments.Add(new FrozenCarrier { Kind = "pointer", Width = 8 });
            }
            else if (!projection.TryParameter(parameter.Type, parameter.TypeShape, lowered, parameter.TypeShape.StartsWith("pointer(", StringComparison.Ordinal), out parameterProjection!, out string rejection))
                throw new InvalidOperationException($"{member.Id}:{parameter.Name}: {rejection}");
            else
            {
                arguments.Add(ToCarrier(parameterProjection, parameter.Type));
                hashArguments.Add(ToHashCarrier(parameterProjection, parameter.Type));
            }

            if (parameter.TypeShape.StartsWith("function-pointer(", StringComparison.Ordinal))
                callbacks.Add(ParseCallback(index, parameter.TypeShape));
        }

        FrozenCarrier result = returnProjection is null ? new FrozenCarrier { Kind = "void" } : ToCarrier(returnProjection, returnDisplay);
        FrozenCarrier hashResult = returnProjection is null ? new FrozenCarrier { Kind = "void" } : ToHashCarrier(returnProjection, returnDisplay);
        string hiddenReturn = returnProjection?.PassKind == AbiPassKind.Indirect
            ? (hasReceiver ? "sret-second" : "sret-first")
            : "none";
        string hash = ContractHash(member, hasReceiver, hiddenReturn, hashArguments, hashResult, callbacks);
        TypeRecord? owner = types.TryGetValue(member.ContainingTypeId, out TypeRecord? found) ? found : null;
        FrozenLayout layout = Layout(owner, types, membersByOwner, compiledLayouts);
        return new FrozenRoutingRecord
        {
            LogicalId = member.Id,
            Marker = FrozenRouting.MarkerName(member.Id),
            BindingKind = member.BindingKind,
            Receiver = hasReceiver ? "first-argument" : "none",
            HiddenReturn = hiddenReturn,
            Arguments = arguments,
            Result = result,
            Callbacks = callbacks,
            CompiledContractHash = hash,
            Route = new FrozenRoute
            {
                BindingAddress = member.BindingAddress,
                VtableSlot = member.VtableSlot,
                StaticIndirection = member.StaticIndirection,
                RelativeFollow = member.RelativeFollow,
                AutoRelativeFollow = member.AutoRelativeFollow
            },
            Layout = layout
        };
    }

    private static string ContractHash(MemberRecord member, bool receiver, string hiddenReturn, IReadOnlyList<FrozenCarrier> arguments, FrozenCarrier result, IReadOnlyList<FrozenCallback> callbacks)
    {
        StringBuilder canonical = new();
        canonical.Append("win64|").Append(member.Id).Append('|').Append(receiver ? "receiver" : "static").Append('|').Append(hiddenReturn);
        foreach (FrozenCarrier argument in arguments) canonical.Append("|arg:").Append(argument);
        canonical.Append("|result:").Append(result);
        foreach (FrozenCallback callback in callbacks) canonical.Append("|callback:").Append(callback.Position).Append(':').Append(string.Join(',', callback.Arguments)).Append("->").Append(callback.Result);
        return Convert.ToHexString(SHA256.HashData(Encoding.UTF8.GetBytes(canonical.ToString()))).ToLowerInvariant();
    }

    private static FrozenCarrier ToCarrier(AbiValueProjection projection, string sourceType)
    {
        if (AbiProjectionPrimitives.Primitive(sourceType) is "isize" or "usize")
            return new FrozenCarrier { Kind = "pointer", Width = 8 };
        return projection.PassKind switch
        {
            AbiPassKind.Pointer or AbiPassKind.Callback => new FrozenCarrier { Kind = "pointer", Width = 8 },
            AbiPassKind.Indirect => new FrozenCarrier { Kind = "aggregate", Width = projection.Size, Alignment = projection.Alignment },
            AbiPassKind.IntegerCarrier => new FrozenCarrier { Kind = "integer", Width = CarrierWidth(projection.AbiType) },
            _ when projection.AbiType is "f32" or "f64" => new FrozenCarrier { Kind = "float", Width = CarrierWidth(projection.AbiType) },
            _ => new FrozenCarrier { Kind = "integer", Width = CarrierWidth(projection.AbiType) }
        };
    }

    private static FrozenCarrier ToHashCarrier(AbiValueProjection projection, string sourceType)
    {
        // The frozen hash predates the Win64 pointer spelling for IntPtr.  Its
        // source ABI digest intentionally retains the CLR integer carrier;
        // semantic verification compares the typed carrier values separately.
        FrozenCarrier carrier = ToCarrier(projection, sourceType);
        return AbiProjectionPrimitives.Primitive(sourceType) is "isize" or "usize"
            ? new FrozenCarrier { Kind = "integer", Width = 64 }
            : carrier;
    }

    private static int CarrierWidth(string abiType) => abiType switch
    {
        "u8" or "i8" => 8,
        "u16" or "i16" => 16,
        "u32" or "i32" or "f32" => 32,
        "u64" or "i64" or "f64" or "usize" or "isize" => 64,
        _ => 64
    };

    private static FrozenCallback ParseCallback(int position, string shape)
    {
        int semicolon = shape.IndexOf(';');
        int arrow = shape.LastIndexOf(")->", StringComparison.Ordinal);
        if (semicolon < 0 || arrow < 0) throw new InvalidOperationException("function-pointer shape is malformed: " + shape);
        string arguments = shape[(semicolon + 1)..arrow];
        string result = shape[(arrow + 3)..];
        return new FrozenCallback
        {
            Position = position,
            Arguments = SplitTopLevel(arguments).Select(static value => CarrierFromShape(value[(value.IndexOf(':') + 1)..])).ToArray(),
            Result = CarrierFromShape(result)
        };
    }

    private static IEnumerable<string> SplitTopLevel(string value)
    {
        int depth = 0; int start = 0;
        for (int index = 0; index < value.Length; index++)
        {
            if (value[index] == '(') depth++;
            else if (value[index] == ')') depth--;
            else if (value[index] == ',' && depth == 0) { yield return value[start..index]; start = index + 1; }
        }
        if (start < value.Length) yield return value[start..];
    }

    private static FrozenCarrier CarrierFromShape(string shape)
    {
        string value = shape.Trim();
        if (value.StartsWith("pointer(", StringComparison.Ordinal) || value.StartsWith("function-pointer(", StringComparison.Ordinal)) return new FrozenCarrier { Kind = "pointer", Width = 8 };
        return value switch
        {
            "float" or "double" => new FrozenCarrier { Kind = "float", Width = value == "float" ? 32 : 64 },
            "bool" or "byte" or "sbyte" => new FrozenCarrier { Kind = "integer", Width = 8 },
            "short" or "ushort" => new FrozenCarrier { Kind = "integer", Width = 16 },
            "int" or "uint" => new FrozenCarrier { Kind = "integer", Width = 32 },
            "long" or "ulong" => new FrozenCarrier { Kind = "integer", Width = 64 },
            "void" => new FrozenCarrier { Kind = "void" },
            _ => new FrozenCarrier { Kind = "pointer", Width = 8 }
        };
    }

    private static string Lower(string display, string shape)
        => AbiProjectionPrimitives.Primitive(display) ?? (shape.StartsWith("pointer(", StringComparison.Ordinal) ? "*mut core::ffi::c_void" : display);

    private static bool IsVoid(string value) => value is "void" or "System.Void";

    private static FrozenLayout Layout(TypeRecord? owner, IReadOnlyDictionary<string, TypeRecord> types, IReadOnlyDictionary<string, List<MemberRecord>> membersByOwner, IReadOnlyDictionary<string, CompiledLayout> compiledLayouts)
    {
        if (owner is null) return new FrozenLayout();
        TypeRecord valueOwner = owner;
        var fields = new List<FrozenField>();
        if (membersByOwner.TryGetValue(valueOwner.Id, out List<MemberRecord>? ownerMembers))
        {
            foreach (MemberRecord field in ownerMembers.Where(field => field.Kind == "Field" && !field.IsStatic && field.ConstantValue is null && field.FieldOffset is not null).OrderBy(field => field.FieldOffset).ThenBy(field => field.Id, StringComparer.Ordinal))
            {
                (int width, int alignment, int stride) = FieldExtent(field, types);
                fields.Add(new FrozenField { Name = field.Name, Offset = field.FieldOffset, Width = width, Alignment = alignment, Stride = stride, Kind = FieldKind(field) });
            }
        }
        if (compiledLayouts.TryGetValue(valueOwner.Id, out CompiledLayout? canonical) && canonical.Fields.Count == fields.Count)
        {
            fields = fields.Select((field, index) =>
            {
                CompiledField source = canonical.Fields[index];
                return new FrozenField { Name = field.Name, Offset = source.Offset, Width = source.Width, Alignment = source.Alignment, Stride = source.Stride, Kind = source.Kind };
            }).ToList();
            return new FrozenLayout { SchemaId = canonical.SchemaId, PointeeSize = canonical.PointeeSize, PointeeAlignment = canonical.PointeeAlignment, Stride = canonical.Stride, Fields = fields };
        }
        ulong schemaId = compiledLayouts.TryGetValue(valueOwner.Id, out CompiledLayout? fallback) ? fallback.SchemaId : SchemaId(valueOwner);
        return new FrozenLayout { SchemaId = schemaId, PointeeSize = valueOwner.EffectiveSize, PointeeAlignment = valueOwner.Alignment, Stride = valueOwner.EffectiveStride ?? valueOwner.EffectiveSize, Fields = fields };
    }

    private static (int Width, int Alignment, int Stride) FieldExtent(MemberRecord field, IReadOnlyDictionary<string, TypeRecord> types)
    {
        if (field.TypeShape.StartsWith("pointer(", StringComparison.Ordinal) || field.TypeShape.StartsWith("function-pointer(", StringComparison.Ordinal) || field.IsPointer) return (8, 8, 8);
        string? primitive = AbiProjectionPrimitives.Primitive(field.Type);
        int elementSize = AbiProjectionPrimitives.PrimitiveSizeOf(primitive ?? "");
        int elementAlignment = elementSize > 0 ? Math.Min(elementSize, 8) : 0;
        int elementStride = elementSize;
        if (elementSize == 0 && TryType(types, field.Type, out TypeRecord? nested) && nested is not null && nested.EffectiveSize is int nestedSize)
        {
            elementSize = nestedSize;
            elementAlignment = nested.Alignment is > 0 ? Math.Min(nested.Alignment.Value, 8) : 1;
            elementStride = nested.EffectiveStride ?? nestedSize;
        }
        if (field.FixedLength is > 0)
        {
            int width = checked(elementSize * field.FixedLength.Value);
            return (width, Math.Max(1, elementAlignment), Math.Max(1, elementStride));
        }
        return (elementSize, Math.Max(1, elementAlignment), Math.Max(0, elementStride));
    }

    private static bool TryType(IReadOnlyDictionary<string, TypeRecord> types, string display, out TypeRecord? record)
    {
        string normalized = display.Replace("global::", "", StringComparison.Ordinal);
        record = types.Values.FirstOrDefault(value => string.Equals(value.Signature.Replace("global::", "", StringComparison.Ordinal), normalized, StringComparison.Ordinal));
        return record is not null;
    }

    private static string FieldKind(MemberRecord field)
    {
        if (field.TypeShape.StartsWith("pointer(", StringComparison.Ordinal) || field.TypeShape.StartsWith("function-pointer(", StringComparison.Ordinal) || field.IsPointer) return "pointer";
        if (IsFloating(AbiProjectionPrimitives.Primitive(field.Type) ?? "")) return "float";
        if (AbiProjectionPrimitives.Primitive(field.Type) is not null) return "integer";
        return field.FixedLength is > 0 ? "bytes" : "aggregate";
    }

    private static bool IsFloating(string type) => type is "f32" or "f64";

    private static ulong SchemaId(TypeRecord owner)
    {
        byte[] hash = SHA256.HashData(Encoding.UTF8.GetBytes(owner.Id + "|" + owner.EffectiveSize + "|" + owner.Alignment + "|" + owner.EffectiveStride));
        return BitConverter.ToUInt64(hash, 0);
    }

    private static IReadOnlyDictionary<string, CompiledLayout> LoadCompiledLayouts(string? requestedPath)
    {
        string path = requestedPath ?? Path.Combine(Directory.GetCurrentDirectory(), "scripts", "ffxiv-api-coverage", "metadata-correspondence.json");
        if (!File.Exists(path)) return new Dictionary<string, CompiledLayout>(StringComparer.Ordinal);
        try
        {
            using JsonDocument document = JsonDocument.Parse(File.ReadAllText(path));
            if (!document.RootElement.TryGetProperty("typeLayouts", out JsonElement layouts) || layouts.ValueKind != JsonValueKind.Object)
                return new Dictionary<string, CompiledLayout>(StringComparer.Ordinal);
            var result = new Dictionary<string, CompiledLayout>(StringComparer.Ordinal);
            foreach (JsonProperty property in layouts.EnumerateObject())
            {
                if (!property.Value.TryGetProperty("schemaId", out JsonElement schema) || !schema.TryGetUInt64(out ulong schemaId)) continue;
                var fields = new List<CompiledField>();
                if (property.Value.TryGetProperty("fields", out JsonElement fieldArray) && fieldArray.ValueKind == JsonValueKind.Array)
                    foreach (JsonElement field in fieldArray.EnumerateArray())
                        fields.Add(new CompiledField(field.GetProperty("offset").GetInt32(), field.GetProperty("width").GetInt32(), field.GetProperty("alignment").GetInt32(), field.GetProperty("stride").GetInt32(), field.GetProperty("kind").GetString() ?? "aggregate"));
                result[property.Name] = new CompiledLayout(
                    schemaId,
                    property.Value.GetProperty("pointeeSize").GetInt32(),
                    property.Value.GetProperty("pointeeAlignment").GetInt32(),
                    property.Value.GetProperty("stride").GetInt32(),
                    fields);
            }
            return result;
        }
        catch (JsonException)
        {
            return new Dictionary<string, CompiledLayout>(StringComparer.Ordinal);
        }
    }

    private sealed record CompiledLayout(ulong SchemaId, int PointeeSize, int PointeeAlignment, int Stride, IReadOnlyList<CompiledField> Fields);
    private sealed record CompiledField(int Offset, int Width, int Alignment, int Stride, string Kind);

    public static void ValidateFrozen(IrDocument ir, IEnumerable<CoverageRecord> coverage)
    {
        IReadOnlyList<MemberRecord> members = FrozenRouting.Select(ir, coverage);
        foreach (MemberRecord member in members)
        {
            if (member.BindingKind is not ("member" or "virtual" or "static-address"))
                throw new InvalidOperationException($"frozen row is not callable: {member.Id}");
            if (string.IsNullOrWhiteSpace(member.Id) || string.IsNullOrWhiteSpace(member.Name))
                throw new InvalidOperationException("frozen binding has no logical source identity");
        }
    }

    private sealed class FrozenRoutingDocument
    {
        public int SchemaVersion { get; init; }
        public string IrSha256 { get; init; } = "";
        public int CallableCount { get; init; }
        public string CoverageIdSetSha256 { get; init; } = "";
        public IReadOnlyList<FrozenRoutingRecord> Entries { get; init; } = [];
    }

    private sealed class FrozenRoutingRecord
    {
        public string LogicalId { get; init; } = "";
        public string Marker { get; init; } = "";
        public string BindingKind { get; init; } = "";
        public string Receiver { get; init; } = "";
        public string HiddenReturn { get; init; } = "";
        public IReadOnlyList<FrozenCarrier> Arguments { get; init; } = [];
        public FrozenCarrier Result { get; init; } = new();
        public IReadOnlyList<FrozenCallback> Callbacks { get; init; } = [];
        public string CompiledContractHash { get; init; } = "";
        public FrozenRoute Route { get; init; } = new();
        public FrozenLayout Layout { get; init; } = new();
    }

    private sealed class FrozenCarrier
    {
        public string Kind { get; init; } = "";
        public int? Width { get; init; }
        public int? Alignment { get; init; }
        public override string ToString() => Kind + ":" + Width + ":" + Alignment;
    }

    private sealed class FrozenCallback
    {
        public int Position { get; init; }
        public IReadOnlyList<FrozenCarrier> Arguments { get; init; } = [];
        public FrozenCarrier Result { get; init; } = new();
    }

    private sealed class FrozenRoute
    {
        public string? BindingAddress { get; init; }
        public int? VtableSlot { get; init; }
        public bool? StaticIndirection { get; init; }
        public string? RelativeFollow { get; init; }
        public bool AutoRelativeFollow { get; init; }
    }

    private sealed class FrozenLayout
    {
        public ulong? SchemaId { get; init; }
        public int? PointeeSize { get; init; }
        public int? PointeeAlignment { get; init; }
        public int? Stride { get; init; }
        public IReadOnlyList<FrozenField> Fields { get; init; } = [];
    }

    private sealed class FrozenField
    {
        public string Name { get; init; } = "";
        public int? Offset { get; init; }
        public int Width { get; init; }
        public int Alignment { get; init; }
        public int Stride { get; init; }
        public string Kind { get; init; } = "";
    }
}
