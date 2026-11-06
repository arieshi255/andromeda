// Executable reference for the already-cached, pinned-source API assembly.
// No game entrypoints, native calls, source generation or clone build occurs.
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Text.Json;

internal static class ValueMathOracle
{
    private static string RuntimeName(string type) => type switch {
        "float" => "System.Single", "bool" => "System.Boolean", _ => type.Replace("global::", "")
    };

    public static int Main(string[] args)
    {
        string reference = Path.GetFullPath(args[0]);
        string runtime = Path.Combine(Path.GetDirectoryName(reference)!, "Runtime.dll");
        if (File.Exists(runtime)) Assembly.LoadFrom(runtime);
        Assembly api = Assembly.LoadFrom(reference);
        Type Resolve(string name) => api.GetType(name, throwOnError: false) ?? typeof(System.Numerics.Vector3).Assembly.GetType(name, throwOnError: true)!;
        FieldInfo Field(Type type, string name) => type.GetField(name, BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.Instance)!;
        using JsonDocument requests = JsonDocument.Parse(File.ReadAllText(args[1]));
        var shapes = requests.RootElement.GetProperty("types").EnumerateArray()
            .ToDictionary(t => RuntimeName(t.GetProperty("display").GetString()!), t => t);
        foreach (var pair in shapes)
        {
            Type type = Resolve(pair.Key);
            if (Marshal.SizeOf(type) != pair.Value.GetProperty("size").GetInt32()) throw new InvalidOperationException("cached layout extent mismatch: " + pair.Key);
            foreach (JsonElement field in pair.Value.GetProperty("fields").EnumerateArray())
                if ((int)Marshal.OffsetOf(type, field.GetProperty("name").GetString()!) != field.GetProperty("offset").GetInt32())
                    throw new InvalidOperationException("cached field offset mismatch");
        }
        object Value(string display, JsonElement bits)
        {
            if (display == "float") return BitConverter.UInt32BitsToSingle(bits[0].GetUInt32());
            int cursor = 0;
            object Record(string name)
            {
                Type type = Resolve(RuntimeName(name)); object value = Activator.CreateInstance(type)!;
                foreach (JsonElement field in shapes[RuntimeName(name)].GetProperty("fields").EnumerateArray())
                {
                    string fieldType = field.TryGetProperty("type", out JsonElement declared) ? declared.GetString()! : "float";
                    object component = fieldType == "float" ? BitConverter.UInt32BitsToSingle(bits[cursor++].GetUInt32()) : Record(fieldType);
                    Field(type, field.GetProperty("name").GetString()!).SetValue(value, component);
                }
                return value;
            }
            object result = Record(display);
            if (cursor != bits.GetArrayLength()) throw new InvalidOperationException("input component count mismatch");
            return result;
        }
        uint[] Components(object value)
        {
            var result = new List<uint>();
            void Record(object record)
            {
                foreach (JsonElement field in shapes[record.GetType().FullName!].GetProperty("fields").EnumerateArray())
                {
                    object component = Field(record.GetType(), field.GetProperty("name").GetString()!).GetValue(record)!;
                    if (component is float number) result.Add(BitConverter.SingleToUInt32Bits(number)); else Record(component);
                }
            }
            Record(value); return result.ToArray();
        }
        var results = new List<object>();
        foreach (JsonElement request in requests.RootElement.GetProperty("requests").EnumerateArray())
        {
            string owner = RuntimeName(request.GetProperty("owner").GetString()!);
            Type type = api.GetType(owner, throwOnError: true)!;
            string[] parameterTypes = request.GetProperty("parameterTypes").EnumerateArray().Select(p => p.GetString()!).ToArray();
            bool Matches(MethodBase method) => method.GetParameters().Select(p => p.ParameterType.FullName).SequenceEqual(parameterTypes.Select(RuntimeName));
            string kind = request.GetProperty("kind").GetString()!;
            MethodBase method;
            if (kind == "Constructor") method = type.GetConstructors().Single(Matches);
            else
            {
                string name = request.GetProperty("name").GetString()!;
                if (kind == "Property") name = "get_" + name;
                method = type.GetMethods(BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.Static | BindingFlags.Instance)
                    .Single(m => m.Name == name && Matches(m));
            }
            var cases = new List<object>();
            foreach (JsonElement input in request.GetProperty("cases").EnumerateArray())
            {
                object? receiver = input.TryGetProperty("receiver", out JsonElement receiverBits) ? Value(request.GetProperty("owner").GetString()!, receiverBits) : null;
                object[] values = parameterTypes.Select((p, i) => Value(p, input.GetProperty("arguments")[i])).ToArray();
                object? result = method is ConstructorInfo ctor ? ctor.Invoke(values) : ((MethodInfo)method).Invoke(receiver, values);
                if (result is bool boolean) cases.Add(new { boolean });
                else if (result is float scalar) cases.Add(new { bits = new[] { BitConverter.SingleToUInt32Bits(scalar) } });
                else
                {
                    if (result is null || !shapes.TryGetValue(result.GetType().FullName!, out JsonElement shape)) throw new InvalidOperationException("unexpected oracle result");
                    cases.Add(new { bits = Components(result) });
                }
            }
            results.Add(new { id = request.GetProperty("id").GetString(), cases });
        }
        File.WriteAllText(args[2], JsonSerializer.Serialize(results));
        Console.WriteLine("VALUE_MATH_ORIGINALS_EXECUTED " + results.Count);
        return 0;
    }
}
