namespace Andromeda.FfxivApiGen;

internal static class DescriptorTransport
{
    public static bool TryMapField(MemberRecord field, string loweredType, IReadOnlyDictionary<string, RustTypeInfo> types, out string transportType, out int size)
    {
        transportType = loweredType;
        size = 0;
        if (RustLowering.IsPointerLike(field.TypeShape) || RustLowering.IsPointerLike(field.Type)) return false;
        try
        {
            if (!TryMap(loweredType, types, out string mapped)) return false;
            if (!TrySize(mapped, field, types, out size)) return false;
            transportType = mapped;
            return true;
        }
        catch (OverflowException)
        {
            return false;
        }
    }

    public static bool ContainsDescriptor(string rustType, IReadOnlyDictionary<string, RustTypeInfo> types)
    {
        rustType = rustType.Trim();
        if (rustType.StartsWith("*", StringComparison.Ordinal)) return false;
        if (TryArray(rustType, out string element, out _)) return ContainsDescriptor(element, types);
        RustTypeInfo? target = types.Values.FirstOrDefault(info => info.RustPath == rustType);
        return target is not null && (target.AddressCopy || target.SourceLayoutView || target.Record.EffectiveSize is null);
    }

    private static bool TryMap(string rustType, IReadOnlyDictionary<string, RustTypeInfo> types, out string mapped)
    {
        rustType = rustType.Trim();
        if (TryArray(rustType, out string element, out int count) && TryMap(element, types, out string mappedElement))
        {
            mapped = $"[{mappedElement}; {count}]";
            return true;
        }
        RustTypeInfo? target = types.Values.FirstOrDefault(info => info.RustPath == rustType);
        if (target?.SourceLayoutView == true && target.SourceExtent is int sourceExtent)
        {
            mapped = SourceLayoutViews.HasOwnedTransport(target) ? SourceLayoutViews.TransportRustPath(target, types) : $"[u8; {sourceExtent}]";
            return true;
        }
        if (target?.AddressCopy == true && target.Record.EffectiveSize is not null)
        {
            mapped = target.RustPath + "Bytes";
            return true;
        }
        mapped = rustType;
        return false;
    }

    private static bool TrySize(string rustType, MemberRecord field, IReadOnlyDictionary<string, RustTypeInfo> types, out int size)
    {
        if (TryArray(rustType, out string element, out int count))
        {
            if (!TrySize(element, field, types, out int elementSize)) { size = 0; return false; }
            size = checked(elementSize * count);
            return true;
        }
        RustTypeInfo? transport = types.Values.FirstOrDefault(info => info.RustPath + "Bytes" == rustType || info.SourceLayoutView && SourceLayoutViews.TransportRustPath(info, types) == rustType);
        if (transport?.Record.EffectiveSize is int knownSize) { size = knownSize; return true; }
        if (transport?.SourceLayoutView == true && transport.SourceExtent is int sourceSize) { size = sourceSize; return true; }
        return RustLowering.TrySizeOf(rustType, field, types, out size);
    }

    private static bool TryArray(string rustType, out string element, out int count)
    {
        element = "";
        count = 0;
        if (!rustType.StartsWith("[", StringComparison.Ordinal) || !rustType.EndsWith("]", StringComparison.Ordinal)) return false;
        int separator = rustType.LastIndexOf(';');
        if (separator <= 1 || !int.TryParse(rustType[(separator + 1)..^1].Trim(), out count) || count < 0) return false;
        element = rustType[1..separator].Trim();
        return element.Length != 0;
    }
}
