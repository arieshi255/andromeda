using System.Drawing;
using System.Numerics;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Text.Json;

namespace Andromeda.FfxivApiGen;

/// A closed, executable witness for the framework fields absent from the IR.
/// It uses the existing independent size/stride/alignment/field-address probes;
/// no cloned source is loaded or built and no game object is inspected.
internal static class FrameworkLayoutWitness
{
    internal static void Emit(string output)
    {
        CandidateBindingMetadataEmitter.ValidateDestination(output, Path.Combine(output, "rust"));
        if (RuntimeInformation.ProcessArchitecture != Architecture.X64)
            throw new InvalidOperationException("framework witness requires the verified x64 runtime");
        Type[] selected = [typeof(Vector3), typeof(Vector4), typeof(Point)];
        var records = new List<object>();
        foreach (Type type in selected.OrderBy(type => type.FullName, StringComparer.Ordinal))
        {
            LayoutObservation observed = LayoutOracle.ObserveSingleForTesting(type);
            if (observed.Size is not > 0 || observed.Stride is not > 0 || observed.Alignment is not > 0 ||
                observed.SizeFailure.Length != 0 || observed.StrideFailure.Length != 0 || observed.AlignmentFailure.Length != 0 ||
                observed.FieldOffsets.Count == 0 || observed.FieldOffsetFailures.Count != 0)
                throw new InvalidOperationException("incomplete framework layout witness: " + type.FullName);
            records.Add(new
            {
                signature = "global::" + type.FullName,
                observation = observed,
                assemblyPath = type.Assembly.Location,
                assemblySha256 = Hash(type.Assembly.Location)
            });
        }
        var result = new
        {
            schemaVersion = 1,
            discriminator = "andromeda.framework-layout-witnesses.v1",
            runtime = RuntimeInformation.FrameworkDescription,
            operatingSystem = RuntimeInformation.OSDescription,
            processArchitecture = RuntimeInformation.ProcessArchitecture.ToString(),
            generatorBinarySha256 = Hash(Assembly.GetExecutingAssembly().Location),
            probe = "LayoutOracle.ObserveSingleForTesting",
            claims = "Executed CLR layout observations only; not native game execution or profile authorization",
            types = records
        };
        Directory.CreateDirectory(output);
        string path = Path.Combine(output, "framework-layout-witnesses.json");
        File.WriteAllText(path, JsonSerializer.Serialize(result, new JsonSerializerOptions { WriteIndented = true, PropertyNamingPolicy = JsonNamingPolicy.CamelCase }) + "\n");
        Console.WriteLine("framework layout probe executed for " + selected.Length + " types: " + path);
    }

    private static string Hash(string path)
    {
        using FileStream stream = File.OpenRead(path);
        return Convert.ToHexString(SHA256.HashData(stream)).ToLowerInvariant();
    }
}
