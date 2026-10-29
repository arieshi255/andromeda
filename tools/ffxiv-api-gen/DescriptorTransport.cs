namespace Andromeda.FfxivApiGen;

internal sealed class EmissionTypeIndex : IReadOnlyDictionary<string, RustTypeInfo>
{
    private readonly IReadOnlyDictionary<string, RustTypeInfo> _source;
    private readonly RustTypeInfo[] _orderedTypes;
    private readonly Dictionary<string, List<RustTypeInfo>> _byRustPath = new(StringComparer.Ordinal);
    private readonly Dictionary<string, List<RustTypeInfo>> _byName = new(StringComparer.Ordinal);
    private readonly Dictionary<RustTypeInfo, string> _transportNames = new();
    private readonly Dictionary<RustTypeInfo, string> _transportPaths = new();
    private readonly Dictionary<string, List<TransportCandidate>> _transportCandidates = new(StringComparer.Ordinal);

    private readonly record struct TransportCandidate(RustTypeInfo Info, bool Unconditional, bool Conditional);

    public EmissionTypeIndex(IReadOnlyDictionary<string, RustTypeInfo> source)
    {
        _source = source;
        _orderedTypes = source.Values.ToArray();
        foreach (RustTypeInfo info in _orderedTypes)
        {
            Add(_byRustPath, info.RustPath, info);
            Add(_byName, info.Name, info);
        }
        foreach (RustTypeInfo info in _orderedTypes)
        {
            string transportName = HasOtherName(info, info.Name + "Bytes") ? info.Name + "SourceLayoutBytes" : info.Name + "Bytes";
            _transportNames[info] = transportName;
            int separator = info.RustPath.LastIndexOf("::", StringComparison.Ordinal);
            _transportPaths[info] = separator < 0 ? transportName : info.RustPath[..(separator + 2)] + transportName;
            AddTransport(info.RustPath + "Bytes", info, unconditional: true, conditional: false);
            AddTransport(_transportPaths[info], info, unconditional: false, conditional: true);
        }
    }

    public string ViewTypeName(RustTypeInfo info)
        => HasOtherName(info, info.Name + "View") ? info.Name + "SourceLayoutView" : info.Name + "View";

    public string TransportTypeName(RustTypeInfo info) => _transportNames[info];

    public string TransportRustPath(RustTypeInfo info) => _transportPaths[info];

    public RustTypeInfo? FindRustPath(string rustPath)
        => _byRustPath.TryGetValue(rustPath, out List<RustTypeInfo>? candidates) && candidates.Count != 0 ? candidates[0] : null;

    public RustTypeInfo? FindTransport(string rustType)
    {
        if (!_transportCandidates.TryGetValue(rustType, out List<TransportCandidate>? candidates)) return null;
        foreach (TransportCandidate candidate in candidates)
            if (candidate.Unconditional || candidate.Conditional && candidate.Info.SourceLayoutView)
                return candidate.Info;
        return null;
    }

    public bool HasOtherName(RustTypeInfo info, string name)
        => _byName.TryGetValue(name, out List<RustTypeInfo>? candidates) && candidates.Any(candidate => !ReferenceEquals(candidate, info));

    private static void Add(Dictionary<string, List<RustTypeInfo>> index, string key, RustTypeInfo info)
    {
        if (!index.TryGetValue(key, out List<RustTypeInfo>? candidates)) index[key] = candidates = [];
        candidates.Add(info);
    }

    private void AddTransport(string key, RustTypeInfo info, bool unconditional, bool conditional)
    {
        if (!_transportCandidates.TryGetValue(key, out List<TransportCandidate>? candidates)) _transportCandidates[key] = candidates = [];
        for (int index = 0; index < candidates.Count; index++)
        {
            if (!ReferenceEquals(candidates[index].Info, info)) continue;
            TransportCandidate prior = candidates[index];
            candidates[index] = new TransportCandidate(info, prior.Unconditional || unconditional, prior.Conditional || conditional);
            return;
        }
        candidates.Add(new TransportCandidate(info, unconditional, conditional));
    }

    public IEnumerable<string> Keys => _source.Keys;
    public IEnumerable<RustTypeInfo> Values => _source.Values;
    public int Count => _source.Count;
    public RustTypeInfo this[string key] => _source[key];
    public bool ContainsKey(string key) => _source.ContainsKey(key);
    public bool TryGetValue(string key, out RustTypeInfo value) => _source.TryGetValue(key, out value!);
    public IEnumerator<KeyValuePair<string, RustTypeInfo>> GetEnumerator() => _source.GetEnumerator();
    System.Collections.IEnumerator System.Collections.IEnumerable.GetEnumerator() => GetEnumerator();
}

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
        RustTypeInfo? target = types is EmissionTypeIndex indexed ? indexed.FindRustPath(rustType) : types.Values.FirstOrDefault(info => info.RustPath == rustType);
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
        RustTypeInfo? target = types is EmissionTypeIndex indexed ? indexed.FindRustPath(rustType) : types.Values.FirstOrDefault(info => info.RustPath == rustType);
        if (target?.SourceLayoutView == true && target.Emitted && target.SourceExtent is int sourceExtent)
        {
            mapped = SourceLayoutViews.HasOwnedTransport(target) ? SourceLayoutViews.TransportRustPath(target, types) : $"[u8; {sourceExtent}]";
            return true;
        }
        if (target?.AddressCopy == true && target.Emitted && target.Record.EffectiveSize is not null)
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
        RustTypeInfo? transport = types is EmissionTypeIndex indexed
            ? indexed.FindTransport(rustType)
            : types.Values.FirstOrDefault(info => info.RustPath + "Bytes" == rustType || info.SourceLayoutView && SourceLayoutViews.TransportRustPath(info, types) == rustType);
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
