using System.Reflection;
using System.Reflection.Emit;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using Microsoft.CodeAnalysis;

namespace Andromeda.FfxivApiGen;

public sealed class LayoutObservation
{
    public int? Size { get; init; }
    public int? Stride { get; init; }
    public int? Alignment { get; init; }
    public int? Pack { get; init; }
    public LayoutKind LayoutKind { get; init; }
    public Dictionary<string, int> FieldOffsets { get; init; } = new(StringComparer.Ordinal);
    public Dictionary<string, string> FieldOffsetFailures { get; init; } = new(StringComparer.Ordinal);
    public string SizeEvidence { get; init; } = "";
    public string StrideEvidence { get; init; } = "";
    public string AlignmentEvidence { get; init; } = "";
    public string SizeFailure { get; init; } = "";
    public string StrideFailure { get; init; } = "";
    public string AlignmentFailure { get; init; } = "";
    public string Evidence { get; init; } = "";
}

/// <summary>
/// Observes the value-type representation used by the CLR without invoking a
/// user constructor or using the marshaller as a layout oracle.
///
/// Size is the IL sizeof result and stride is measured between two elements of
/// a pinned managed array.  If that bounded array probe fails after IL size is
/// known, stride is retained only as an explicitly IL-size-derived pointer
/// stride.  Alignment is measured independently: T is embedded
/// after a byte in a sequential, maximally-packed generic probe.  The offset
/// of that embedded field is the alignment imposed by T, rather than an
/// accident of the address at which an array happened to be allocated.
/// </summary>
public static class LayoutOracle
{
    public static Dictionary<string, LayoutObservation> Observe(IEnumerable<string> assemblyPaths, IEnumerable<INamedTypeSymbol> symbols)
    {
        Assembly[] assemblies = LoadAssemblies(assemblyPaths);
        Dictionary<string, Type> metadata = BuildMetadataIndex(assemblies);
        var observations = new Dictionary<string, LayoutObservation>(StringComparer.Ordinal);
        var allSymbols = new List<INamedTypeSymbol>();
        var seenSymbols = new HashSet<INamedTypeSymbol>(SymbolEqualityComparer.Default);
        var rootSymbols = symbols.ToList();
        foreach (INamedTypeSymbol symbol in rootSymbols.Concat(ClosedGenericTypes(rootSymbols)))
            if (seenSymbols.Add(symbol))
                allSymbols.Add(symbol);

        foreach (INamedTypeSymbol symbol in allSymbols)
        {
            if (symbol.TypeKind != TypeKind.Struct || symbol.IsUnboundGenericType) continue;
            Type? type = Find(metadata, symbol);
            if (type is null || !type.IsValueType || ContainsOpenType(type)) continue;
            ProbeResult probe;
            try { probe = Probe(type); }
            catch (Exception exception) { probe = FailedObservation(exception); }

            var offsets = new Dictionary<string, int>(StringComparer.Ordinal);
            var offsetFailures = new Dictionary<string, string>(StringComparer.Ordinal);
            foreach (FieldInfo field in type.GetFields(BindingFlags.Instance | BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.DeclaredOnly))
            {
                if (field.IsStatic) continue;
                try
                {
                    int? offset = FieldOffset(type, field);
                    if (offset is not null) offsets[field.Name] = offset.Value;
                    else offsetFailures[field.Name] = "field offset returned null";
                }
                catch (Exception exception) { offsetFailures[field.Name] = Failure(exception); }
            }

            StructLayoutAttribute? layout = type.StructLayoutAttribute;
            int? pack = layout?.Pack is > 0 ? layout.Pack : null;
            observations[ObservationKey(symbol)] = new LayoutObservation
            {
                Size = probe.Size,
                Stride = probe.Stride,
                Alignment = probe.Alignment,
                Pack = pack,
                LayoutKind = layout?.Value ?? LayoutKind.Auto,
                FieldOffsets = offsets,
                FieldOffsetFailures = offsetFailures,
                SizeEvidence = probe.SizeEvidence,
                StrideEvidence = probe.StrideEvidence,
                AlignmentEvidence = probe.AlignmentEvidence,
                SizeFailure = probe.SizeFailure,
                StrideFailure = probe.StrideFailure,
                AlignmentFailure = probe.AlignmentFailure,
                Evidence = Evidence(probe)
            };
        }
        return observations;
    }

    /// <summary>Bounded fixture hook for forcing one independent probe failure.</summary>
    public static LayoutObservation ObserveSingleForTesting(Type type, bool forceArrayFailure = false)
    {
        ProbeResult probe = Probe(type, forceArrayFailure);
        var offsets = new Dictionary<string, int>(StringComparer.Ordinal);
        var offsetFailures = new Dictionary<string, string>(StringComparer.Ordinal);
        foreach (FieldInfo field in type.GetFields(BindingFlags.Instance | BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.DeclaredOnly))
        {
            if (field.IsStatic) continue;
            try
            {
                int? offset = FieldOffset(type, field);
                if (offset is int knownOffset) offsets[field.Name] = knownOffset;
                else offsetFailures[field.Name] = "field offset returned null";
            }
            catch (Exception exception) { offsetFailures[field.Name] = Failure(exception); }
        }
        return new LayoutObservation
        {
            Size = probe.Size,
            Stride = probe.Stride,
            Alignment = probe.Alignment,
            SizeEvidence = probe.SizeEvidence,
            StrideEvidence = probe.StrideEvidence,
            AlignmentEvidence = probe.AlignmentEvidence,
            SizeFailure = probe.SizeFailure,
            StrideFailure = probe.StrideFailure,
            AlignmentFailure = probe.AlignmentFailure,
            FieldOffsets = offsets,
            FieldOffsetFailures = offsetFailures,
            Evidence = Evidence(probe)
        };
    }

    private static ProbeResult FailedObservation(Exception exception)
        => new() { SizeFailure = Failure(exception), StrideFailure = Failure(exception), AlignmentFailure = Failure(exception) };

    private static string Failure(Exception exception)
        => exception.GetType().Name + ": " + (exception.InnerException?.Message ?? exception.Message);

    private static string Evidence(ProbeResult probe)
        => string.Join(";", new[] { probe.SizeEvidence, probe.StrideEvidence, probe.AlignmentEvidence, "real-field-addresses", "initobj-no-constructor" }.Where(static value => value.Length != 0));

    public static string ObservationKey(INamedTypeSymbol symbol)
        => symbol.IsGenericType && !symbol.IsUnboundGenericType && !symbol.IsDefinition
            ? symbol.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat)
            : MetadataName(symbol);

    private static Assembly[] LoadAssemblies(IEnumerable<string> assemblyPaths)
    {
        var result = new List<Assembly>();
        var locations = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
        foreach (string path in assemblyPaths.Where(File.Exists).Distinct(StringComparer.OrdinalIgnoreCase))
        {
            try
            {
                Assembly assembly = Assembly.LoadFrom(Path.GetFullPath(path));
                if (locations.Add(assembly.Location)) result.Add(assembly);
            }
            catch (FileLoadException) { }
            catch (BadImageFormatException) { }
            catch (FileNotFoundException) { }
        }

        return result.ToArray();
    }

    private static Dictionary<string, Type> BuildMetadataIndex(IEnumerable<Assembly> assemblies)
    {
        var result = new Dictionary<string, Type>(StringComparer.Ordinal);
        foreach (Assembly assembly in assemblies)
        {
            IEnumerable<Type> types;
            try { types = assembly.GetTypes(); }
            catch (ReflectionTypeLoadException exception) { types = exception.Types.Where(static type => type is not null)!; }
            catch (FileNotFoundException) { continue; }
            catch (TypeLoadException) { continue; }
            foreach (Type type in types)
            {
                string? name = type.FullName?.Replace('+', '.');
                if (name is not null) result.TryAdd(name, type);
            }
        }
        return result;
    }

    private static Type? Find(Dictionary<string, Type> metadata, INamedTypeSymbol symbol)
    {
        if (symbol.IsGenericType && !symbol.IsDefinition && !symbol.IsUnboundGenericType)
        {
            Type? definition = FindMetadata(metadata, symbol.OriginalDefinition);
            // Reflection represents nested generic types with one flattened
            // argument list (containing type arguments precede the nested
            // declaration's arguments). Roslyn's TypeArguments can expose
            // only the nested portion, so reconstruct that order explicitly.
            Type?[] arguments = FlattenTypeArguments(symbol).Select(argument => FindRuntimeType(metadata, argument)).ToArray();
            if (definition is not null && arguments.All(static argument => argument is not null))
            {
                try { return definition.MakeGenericType(arguments!); }
                catch (ArgumentException) { return null; }
                catch (TypeLoadException) { return null; }
            }
        }
        return FindMetadata(metadata, symbol);
    }

    private static Type? FindMetadata(Dictionary<string, Type> metadata, INamedTypeSymbol symbol)
    {
        string wanted = MetadataName(symbol);
        return metadata.TryGetValue(wanted, out Type? found) ? found : null;
    }

    private static bool Matches(Type type, string metadataName)
        => string.Equals(type.FullName?.Replace('+', '.'), metadataName, StringComparison.Ordinal);

    private static Type? FindRuntimeType(Dictionary<string, Type> metadata, ITypeSymbol symbol)
    {
        Type? primitive = symbol.SpecialType switch
        {
            SpecialType.System_Boolean => typeof(bool),
            SpecialType.System_Byte => typeof(byte),
            SpecialType.System_SByte => typeof(sbyte),
            SpecialType.System_Int16 => typeof(short),
            SpecialType.System_UInt16 => typeof(ushort),
            SpecialType.System_Int32 => typeof(int),
            SpecialType.System_UInt32 => typeof(uint),
            SpecialType.System_Int64 => typeof(long),
            SpecialType.System_UInt64 => typeof(ulong),
            SpecialType.System_Single => typeof(float),
            SpecialType.System_Double => typeof(double),
            SpecialType.System_Char => typeof(char),
            SpecialType.System_Decimal => typeof(decimal),
            SpecialType.System_IntPtr => typeof(nint),
            SpecialType.System_UIntPtr => typeof(nuint),
            _ => null
        };
        if (primitive is not null) return primitive;
        if (symbol is IPointerTypeSymbol pointer)
        {
            Type? element = FindRuntimeType(metadata, pointer.PointedAtType);
            return element?.MakePointerType();
        }
        if (symbol is IArrayTypeSymbol array)
        {
            Type? element = FindRuntimeType(metadata, array.ElementType);
            if (element is null) return null;
            return array.Rank == 1 && array.IsSZArray ? element.MakeArrayType() : element.MakeArrayType(array.Rank);
        }
        if (symbol is INamedTypeSymbol named) return Find(metadata, named);
        return null;
    }

    private static IEnumerable<ITypeSymbol> FlattenTypeArguments(INamedTypeSymbol symbol)
    {
        if (symbol.ContainingType is not null)
            foreach (ITypeSymbol argument in FlattenTypeArguments(symbol.ContainingType))
                yield return argument;
        foreach (ITypeSymbol argument in OwnTypeArguments(symbol))
            yield return argument;
    }

    private static IEnumerable<ITypeSymbol> OwnTypeArguments(INamedTypeSymbol symbol)
    {
        int ownCount = symbol.Arity;
        IReadOnlyList<ITypeSymbol> arguments = symbol.TypeArguments;
        int start = Math.Max(0, arguments.Count - ownCount);
        for (int index = start; index < arguments.Count; index++) yield return arguments[index];
    }

    private static int? FieldOffset(Type owner, FieldInfo field)
    {
        var method = new DynamicMethod("field_offset", typeof(nint), Type.EmptyTypes, typeof(LayoutOracle).Module, true);
        ILGenerator il = method.GetILGenerator();
        LocalBuilder value = il.DeclareLocal(owner);
        il.Emit(OpCodes.Ldloca_S, value);
        il.Emit(OpCodes.Initobj, owner);
        il.Emit(OpCodes.Ldloca_S, value);
        il.Emit(OpCodes.Ldflda, field);
        il.Emit(OpCodes.Conv_U);
        il.Emit(OpCodes.Ldloca_S, value);
        il.Emit(OpCodes.Conv_U);
        il.Emit(OpCodes.Sub);
        il.Emit(OpCodes.Ret);
        return checked((int)((Func<nint>)method.CreateDelegate(typeof(Func<nint>))!)());
    }

    private static int SizeOf(Type type)
    {
        var method = new DynamicMethod("sizeof_type", typeof(int), Type.EmptyTypes, typeof(LayoutOracle).Module, true);
        ILGenerator il = method.GetILGenerator();
        il.Emit(OpCodes.Sizeof, type);
        il.Emit(OpCodes.Ret);
        return ((Func<int>)method.CreateDelegate(typeof(Func<int>))!)();
    }

    private static ProbeResult Probe(Type type, bool forceArrayFailure = false)
    {
        MethodInfo method = typeof(LayoutOracle).GetMethod(nameof(ProbeGeneric), BindingFlags.NonPublic | BindingFlags.Static)!.MakeGenericMethod(type);
        return (ProbeResult)method.Invoke(null, [forceArrayFailure])!;
    }

    private static ProbeResult ProbeGeneric<T>(bool forceArrayFailure) where T : struct
    {
        int? size = null;
        string sizeEvidence = "";
        string sizeFailure = "";
        try
        {
            size = SizeOf(typeof(T));
            sizeEvidence = "il-sizeof";
        }
        catch (Exception exception) { sizeFailure = Failure(exception); }

        int? stride = null;
        string strideEvidence = "";
        string strideFailure = "";
        try
        {
            if (forceArrayFailure) throw new InvalidOperationException("forced array stride probe failure");
            T[] values = GC.AllocateUninitializedArray<T>(2);
            GCHandle pin = GCHandle.Alloc(values, GCHandleType.Pinned);
            try
            {
                // Index the actual second element. Unsafe.Add(ref first, 1)
                // would merely reproduce sizeof(T), not measure CLR array
                // indexing stride for an unusual representation.
                ref T first = ref values[0];
                ref T second = ref values[1];
                stride = checked((int)Unsafe.ByteOffset(ref first, ref second));
                strideEvidence = "array-index-stride-pinned;actual-second-element";
            }
            finally { pin.Free(); }
        }
        catch (Exception exception)
        {
            strideFailure = Failure(exception);
            if (size is int ilSize)
            {
                stride = ilSize;
                strideEvidence = "il-sizeof-derived-pointer-stride";
            }
        }

        int? alignment = null;
        string alignmentEvidence = "";
        string alignmentFailure = "";
        try
        {
            Type embedding = typeof(AlignmentEmbedding<>).MakeGenericType(typeof(T));
            FieldInfo value = embedding.GetField(nameof(AlignmentEmbedding<int>.Value), BindingFlags.Instance | BindingFlags.Public | BindingFlags.NonPublic)!;
            alignment = FieldOffset(embedding, value);
            if (alignment is not > 0) throw new InvalidOperationException("invalid unmanaged embedding probe");
            alignmentEvidence = "embedding-offset-pack128";
        }
        catch (Exception exception) { alignmentFailure = Failure(exception); }

        return new ProbeResult
        {
            Size = size,
            Stride = stride,
            Alignment = alignment,
            SizeEvidence = sizeEvidence,
            StrideEvidence = strideEvidence,
            AlignmentEvidence = alignmentEvidence,
            SizeFailure = sizeFailure,
            StrideFailure = strideFailure,
            AlignmentFailure = alignmentFailure
        };
    }

    [StructLayout(LayoutKind.Sequential, Pack = 128)]
    private struct AlignmentEmbedding<T> where T : struct
    {
        public byte Prefix;
        public T Value;
        public byte Suffix;
    }

    private static bool ContainsOpenType(Type type) => type.ContainsGenericParameters;

    public static IReadOnlyList<INamedTypeSymbol> ClosedGenericTypes(IEnumerable<INamedTypeSymbol> symbols)
    {
        IReadOnlyList<INamedTypeSymbol> roots = symbols.ToList();
        var nativeNames = roots.Select(MetadataName).ToHashSet(StringComparer.Ordinal);
        var pending = new Queue<ITypeSymbol>(roots);
        var seenTypes = new HashSet<ITypeSymbol>(SymbolEqualityComparer.Default);
        var inspectedNative = new HashSet<string>(StringComparer.Ordinal);
        var result = new List<INamedTypeSymbol>();
        while (pending.Count != 0)
        {
            ITypeSymbol current = pending.Dequeue();
            if (!seenTypes.Add(current)) continue;
            WalkType(current, pending, result, nativeNames, inspectedNative);
        }
        return result;
    }

    private static void WalkType(
        ITypeSymbol current,
        Queue<ITypeSymbol> pending,
        List<INamedTypeSymbol> result,
        HashSet<string> nativeNames,
        HashSet<string> inspectedNative)
    {
        if (current is IPointerTypeSymbol pointer)
        {
            pending.Enqueue(pointer.PointedAtType);
            return;
        }
        if (current is IArrayTypeSymbol array)
        {
            pending.Enqueue(array.ElementType);
            return;
        }
        if (current is IFunctionPointerTypeSymbol function)
        {
            pending.Enqueue(function.Signature.ReturnType);
            foreach (IParameterSymbol parameter in function.Signature.Parameters) pending.Enqueue(parameter.Type);
            return;
        }
        if (current is not INamedTypeSymbol named) return;

        string nativeName = MetadataName(named.OriginalDefinition);
        bool unresolvedArgument = ContainsTypeParameter(named);
        if (named.IsGenericType && !named.IsDefinition && !named.IsUnboundGenericType && !unresolvedArgument && nativeNames.Contains(nativeName)) result.Add(named);
        foreach (ITypeSymbol argument in named.TypeArguments) pending.Enqueue(argument);

        // Only declarations from the supplied native compilation may expose
        // their members. Referenced framework/runtime types contribute their
        // type arguments and pointer pointees, but not their entire API graph.
        if (!nativeNames.Contains(nativeName)) return;
        // A constructed generic is a distinct native layout witness. Do not
        // let the open `Box<T>` visit stand in for `Box<long>` and
        // `Box<short>`: their substituted field types can have different
        // sizes, offsets, and alignments. Conversely, an unresolved
        // `Leaf<T>` is only an open template and must not trigger expansion.
        if (unresolvedArgument) return;
        string inspectionKey = named.IsGenericType && !named.IsDefinition && !named.IsUnboundGenericType
            ? named.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat)
            : nativeName;
        if (!inspectedNative.Add(inspectionKey)) return;
        foreach (ITypeSymbol referenced in ReferencedTypes(named)) pending.Enqueue(referenced);
    }

    private static IEnumerable<ITypeSymbol> ReferencedTypes(INamedTypeSymbol symbol)
    {
        if (symbol.BaseType is not null) yield return symbol.BaseType;
        foreach (ISymbol member in symbol.GetMembers())
        {
            if (member is IFieldSymbol field && !field.IsStatic) yield return field.Type;
        }
    }

    private static bool ContainsTypeParameter(ITypeSymbol type)
    {
        if (type.TypeKind == TypeKind.TypeParameter) return true;
        if (type is IPointerTypeSymbol pointer) return ContainsTypeParameter(pointer.PointedAtType);
        if (type is IArrayTypeSymbol array) return ContainsTypeParameter(array.ElementType);
        return type is INamedTypeSymbol named && (named.TypeArguments.Any(ContainsTypeParameter) || (named.ContainingType is not null && ContainsTypeParameter(named.ContainingType)));
    }

    public static string MetadataName(INamedTypeSymbol symbol)
    {
        var parts = new Stack<string>();
        for (ISymbol? current = symbol; current is INamedTypeSymbol named; current = current.ContainingType) parts.Push(named.MetadataName);
        string ns = symbol.ContainingNamespace is { IsGlobalNamespace: false } containingNamespace
            ? containingNamespace.ToDisplayString() : "";
        return ns.Length == 0 ? string.Join('.', parts) : ns + "." + string.Join('.', parts);
    }

    private sealed class ProbeResult
    {
        public int? Size { get; init; }
        public int? Stride { get; init; }
        public int? Alignment { get; init; }
        public string SizeEvidence { get; init; } = "";
        public string StrideEvidence { get; init; } = "";
        public string AlignmentEvidence { get; init; } = "";
        public string SizeFailure { get; init; } = "";
        public string StrideFailure { get; init; } = "";
        public string AlignmentFailure { get; init; } = "";
    }
}
