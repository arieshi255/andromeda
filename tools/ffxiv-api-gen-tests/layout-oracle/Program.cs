using System.Reflection;
using System.Runtime.InteropServices;
using System.Numerics;
using Andromeda.FfxivApiGen;
using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.Emit;

const string runtimeSource = """
using System;
using System.Runtime.InteropServices;
namespace RuntimeOwned;
[StructLayout(LayoutKind.Sequential)]
public struct CStringPointer { public nint Value; }
""";

const string fixtureSource = """
using System;
using System.Numerics;
using System.Runtime.InteropServices;
using RuntimeOwned;
namespace OracleFixtures;
[StructLayout(LayoutKind.Sequential, Pack = 1)] public struct Pack1 { public byte Prefix; public long Value; }
[StructLayout(LayoutKind.Sequential, Pack = 2)] public struct Pack2 { public byte Prefix; public long Value; }
[StructLayout(LayoutKind.Sequential, Pack = 4)] public struct Pack4 { public byte Prefix; public long Value; }
[StructLayout(LayoutKind.Sequential)] public struct Natural { public byte Prefix; public long Value; }
[StructLayout(LayoutKind.Sequential)] public struct ScalarCalibration { public bool Flag; public char Character; public float Number; }
[StructLayout(LayoutKind.Sequential)] public struct PointerRecord { public nint Pointer; }
[StructLayout(LayoutKind.Sequential)] public struct VectorRecord { public Vector4 Vector; }
[StructLayout(LayoutKind.Explicit, Size = 16)] public struct Overlap { [FieldOffset(0)] public byte Byte; [FieldOffset(0)] public long Pointer; }
[StructLayout(LayoutKind.Sequential, Size = 3)] public struct OddExtent { public byte Value; }
[StructLayout(LayoutKind.Sequential, Pack = 1, Size = 16)] public struct FakeSixteenAlignment { public byte Value; }
[StructLayout(LayoutKind.Sequential)] public struct Inner { public byte Prefix; public long Value; }
[StructLayout(LayoutKind.Sequential)] public struct Nested { public Inner Value; public byte Tail; }
[StructLayout(LayoutKind.Explicit, Size = 33)] public struct OddExtent33 { [FieldOffset(0)] public long Value; }
public struct ClosedGeneric<T> where T : struct { public T Value; public byte Tail; }
public struct GenericUse { public ClosedGeneric<long> Value; }
public struct Leaf<T> where T : struct { public T Value; }
public struct Box<T> where T : struct { public Leaf<T> Field; }
public struct GenericPairRoot { public Box<long> LongBox; public Box<short> ShortBox; }
public struct GenericOuter<T> where T : struct { public struct Node<U> where U : struct { public T Outer; public U Inner; } }
public struct NestedGenericUse { public GenericOuter<long>.Node<short> Value; }
public struct RuntimeDependent { public CStringPointer Value; }
""";

string root = Path.Combine("/tmp/opencode/andromeda-full-ffxiv-api", "layout-oracle-tests");
Directory.CreateDirectory(root);
string runtimePath = Emit("RuntimeOwned", runtimeSource, root, Array.Empty<MetadataReference>());
var runtimeReference = MetadataReference.CreateFromFile(runtimePath);
string fixturePath = Emit("OracleFixtures", fixtureSource, root, new[] { runtimeReference });

SyntaxTree tree = CSharpSyntaxTree.ParseText(fixtureSource, path: "OracleFixtures.cs");
var references = new[]
{
    MetadataReference.CreateFromFile(typeof(object).Assembly.Location),
    MetadataReference.CreateFromFile(typeof(StructLayoutAttribute).Assembly.Location),
    MetadataReference.CreateFromFile(typeof(Vector4).Assembly.Location),
    runtimeReference
};
Compilation compilation = CSharpCompilation.Create(
    "OracleFixtures",
    new[] { tree },
    references,
    new CSharpCompilationOptions(OutputKind.DynamicallyLinkedLibrary, allowUnsafe: true));
var errors = compilation.GetDiagnostics().Where(diagnostic => diagnostic.Severity == DiagnosticSeverity.Error).ToArray();
if (errors.Length != 0) throw new InvalidOperationException(string.Join(Environment.NewLine, errors));

IEnumerable<INamedTypeSymbol> symbols = compilation.GetSymbolsWithName(static _ => true)
    .OfType<INamedTypeSymbol>()
    .Where(symbol => symbol.ContainingNamespace?.ToDisplayString() == "OracleFixtures");
Dictionary<string, LayoutObservation> observations = LayoutOracle.Observe(new[] { fixturePath, runtimePath }, symbols);

Expect(observations, "OracleFixtures.Pack1", 9, 9, 1, ("Value", 1));
Expect(observations, "OracleFixtures.Pack2", 10, 10, 2, ("Value", 2));
Expect(observations, "OracleFixtures.Pack4", 12, 12, 4, ("Value", 4));
Expect(observations, "OracleFixtures.Natural", 16, 16, 8, ("Value", 8));
// Native bool storage is one byte and char storage is UTF-16 (two bytes).
Expect(observations, "OracleFixtures.ScalarCalibration", 8, 8, 4, ("Flag", 0), ("Character", 2), ("Number", 4));
Expect(observations, "OracleFixtures.PointerRecord", 8, 8, 8, ("Pointer", 0));
Expect(observations, "OracleFixtures.VectorRecord", 16, 16, 4, ("Vector", 0));
Expect(observations, "OracleFixtures.Overlap", 16, 16, 8, ("Byte", 0), ("Pointer", 0));
Expect(observations, "OracleFixtures.OddExtent", 3, 3, 1, ("Value", 0));
// A 16-byte extent must not be mistaken for 16-byte alignment.
Expect(observations, "OracleFixtures.FakeSixteenAlignment", 16, 16, 1, ("Value", 0));
Expect(observations, "OracleFixtures.Inner", 16, 16, 8, ("Value", 8));
Expect(observations, "OracleFixtures.Nested", 24, 24, 8, ("Value", 0), ("Tail", 16));
Expect(observations, "OracleFixtures.OddExtent33", 33, 33, 8, ("Value", 0));
Expect(observations, "global::OracleFixtures.ClosedGeneric<long>", 16, 16, 8, ("Value", 0), ("Tail", 8));
Expect(observations, "global::OracleFixtures.Leaf<long>", 8, 8, 8, ("Value", 0));
Expect(observations, "global::OracleFixtures.Leaf<short>", 2, 2, 2, ("Value", 0));
Expect(observations, "global::OracleFixtures.Box<long>", 8, 8, 8, ("Field", 0));
Expect(observations, "global::OracleFixtures.Box<short>", 2, 2, 2, ("Field", 0));
Expect(observations, "OracleFixtures.GenericPairRoot", 16, 16, 8, ("LongBox", 0), ("ShortBox", 8));
Expect(observations, "global::OracleFixtures.GenericOuter<long>.Node<short>", 16, 16, 8, ("Outer", 0), ("Inner", 8));
Expect(observations, "OracleFixtures.NestedGenericUse", 16, 16, 8, ("Value", 0));
Expect(observations, "OracleFixtures.RuntimeDependent", 8, 8, 8, ("Value", 0));

Assembly fixtureAssembly = Assembly.LoadFrom(fixturePath);
LayoutObservation forcedArrayFailure = LayoutOracle.ObserveSingleForTesting(fixtureAssembly.GetType("OracleFixtures.OddExtent33")!, forceArrayFailure: true);
if (forcedArrayFailure.Size != 33 || forcedArrayFailure.SizeEvidence != "il-sizeof")
    throw new InvalidOperationException($"forced array failure discarded IL sizeof: size={forcedArrayFailure.Size}, evidence={forcedArrayFailure.SizeEvidence}");
if (forcedArrayFailure.Stride != 33 || forcedArrayFailure.StrideEvidence != "il-sizeof-derived-pointer-stride" || !forcedArrayFailure.StrideFailure.Contains("forced array stride probe failure", StringComparison.Ordinal))
    throw new InvalidOperationException($"forced array failure was not retained independently: stride={forcedArrayFailure.Stride}, evidence={forcedArrayFailure.StrideEvidence}, failure={forcedArrayFailure.StrideFailure}");
if (forcedArrayFailure.Alignment != 8 || forcedArrayFailure.AlignmentEvidence != "embedding-offset-pack128")
    throw new InvalidOperationException($"forced array failure discarded independent alignment: alignment={forcedArrayFailure.Alignment}, evidence={forcedArrayFailure.AlignmentEvidence}");
if (!forcedArrayFailure.FieldOffsets.TryGetValue("Value", out int forcedOffset) || forcedOffset != 0)
    throw new InvalidOperationException("forced array failure discarded independent field offset");

LayoutObservation measuredStride = LayoutOracle.ObserveSingleForTesting(fixtureAssembly.GetType("OracleFixtures.OddExtent")!, forceArrayFailure: false);
if (measuredStride.StrideEvidence != "array-index-stride-pinned;actual-second-element")
    throw new InvalidOperationException($"array stride was not measured from the actual second element: {measuredStride.StrideEvidence}");

Console.WriteLine($"layout oracle: {observations.Count} observations passed");

static string Emit(string name, string source, string root, IEnumerable<MetadataReference> extra)
{
    SyntaxTree tree = CSharpSyntaxTree.ParseText(source, path: name + ".cs");
    var references = new List<MetadataReference>
    {
        MetadataReference.CreateFromFile(typeof(object).Assembly.Location),
        MetadataReference.CreateFromFile(typeof(StructLayoutAttribute).Assembly.Location)
    };
    references.AddRange(extra);
    CSharpCompilation compilation = CSharpCompilation.Create(
        name,
        new[] { tree },
        references,
        new CSharpCompilationOptions(OutputKind.DynamicallyLinkedLibrary, allowUnsafe: true));
    string path = Path.Combine(root, name + ".dll");
    using FileStream stream = File.Create(path);
    EmitResult result = compilation.Emit(stream);
    if (!result.Success) throw new InvalidOperationException(string.Join(Environment.NewLine, result.Diagnostics));
    return path;
}

static void Expect(
    IReadOnlyDictionary<string, LayoutObservation> observations,
    string key,
    int size,
    int stride,
    int alignment,
    params (string Name, int Offset)[] fields)
{
    if (!observations.TryGetValue(key, out LayoutObservation? observation))
        throw new InvalidOperationException($"missing observation: {key}");
    if (observation.Size != size || observation.Stride != stride || observation.Alignment != alignment)
        throw new InvalidOperationException($"{key}: got size={observation.Size}, stride={observation.Stride}, alignment={observation.Alignment}");
    foreach ((string name, int offset) in fields)
        if (!observation.FieldOffsets.TryGetValue(name, out int actual) || actual != offset)
            throw new InvalidOperationException($"{key}.{name}: got offset {actual}, expected {offset}");
}
