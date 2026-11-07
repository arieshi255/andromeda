using System.Text;
using System.Text.Json;
using System.Text.RegularExpressions;

namespace Andromeda.FfxivApiGen;

/// Public source names are independent of the stable logical/wire binding IDs.
/// The accepted typed wrappers remain the implementation and compatibility API.
internal static class ReadableBindings
{
    public static void Emit(string inventoryPath, string sourceRoot, string output, IReadOnlySet<string>? selected)
    {
        var options = new JsonSerializerOptions { PropertyNameCaseInsensitive = true };
        CApiInventory inventory = JsonSerializer.Deserialize<CApiInventory>(File.ReadAllText(inventoryPath), options)
            ?? throw new InvalidOperationException("missing C API inventory");
        var wrappers = CApiEmitter.ReadWrapperSources(sourceRoot);
        var methods = inventory.Rows.Select(row =>
        {
            string marker = "Binding_" + Repository.Sha(row.LogicalId)[..12];
            var matches = wrappers.Where(pair => pair.Key.Owner == row.RustOwner && pair.Key.Marker == marker).ToArray();
            if (matches.Length != 1) throw new InvalidOperationException("ambiguous/missing accepted wrapper: " + row.LogicalId);
            var match = matches[0];
            string suffix = "_" + Repository.Sha(row.LogicalId)[..10];
            if (!match.Key.Method.EndsWith(suffix, StringComparison.Ordinal))
                throw new InvalidOperationException("unexpected legacy wrapper name: " + row.LogicalId);
            return new Method(row, match.Key.Method, match.Key.Method[..^suffix.Length], match.Value);
        }).ToArray();
        var names = Plan(methods.Select(method => new NameInput(method.Row.LogicalId, method.Row.RustOwner!, method.Base,
            method.Row.Arguments.Select(argument => argument.RefKind + ":" + argument.SourceType).ToArray())));
        var reserved = ExistingMethods(sourceRoot, wrappers.Keys.Select(key => key.Owner).ToHashSet(StringComparer.Ordinal));
        foreach (Method method in methods)
        {
            var occupied = reserved.GetValueOrDefault(method.Row.RustOwner!) ?? [];
            string name = names[method.Row.LogicalId];
            if (occupied.Contains(name)) name += "_native";
            if (occupied.Contains(name)) throw new InvalidOperationException("native/helper naming collision: " + method.Row.LogicalId);
            names[method.Row.LogicalId] = name;
        }
        if (methods.GroupBy(method => (method.Row.RustOwner, Name: names[method.Row.LogicalId])).Any(group => group.Count() != 1))
            throw new InvalidOperationException("readable native names collide after helper qualification");
        if (selected is not null && selected.Any(id => !names.ContainsKey(id)))
            throw new InvalidOperationException("selected readable binding is absent from accepted inventory");
        string rust = Path.Combine(output, "rust");
        string headers = Path.Combine(output, "include");
        if (Directory.Exists(output) && Directory.EnumerateFileSystemEntries(output).Any())
            throw new InvalidOperationException("readable binding output must be fresh");
        Directory.CreateDirectory(rust);
        Directory.CreateDirectory(headers);
        var chosen = methods.Where(method => selected is null || selected.Contains(method.Row.LogicalId))
            .OrderBy(method => method.Row.LogicalId, StringComparer.Ordinal).ToArray();
        var manifest = new List<object>();
        var cNames = new HashSet<string>(StringComparer.Ordinal);
        var modules = new StringBuilder("//! Generated readable aliases for the complete accepted binding family.\n");
        var headerRoot = new StringBuilder("#ifndef ANDROMEDA_FFXIV_READABLE_H\n#define ANDROMEDA_FFXIV_READABLE_H\n#include \"andromeda_ffxiv_native.h\"\n");
        int shard = 0;
        foreach (var part in chosen.Chunk(32))
        {
            string stem = $"bindings_{shard++:000}";
            modules.AppendLine($"mod {stem};");
            headerRoot.AppendLine($"#include \"andromeda_ffxiv_readable_{stem}.h\"");
            var code = new StringBuilder("// Generated from accepted wrapper signatures; do not edit.\n");
            var header = new StringBuilder($"#ifndef ANDROMEDA_FFXIV_READABLE_{stem.ToUpperInvariant()}_H\n#define ANDROMEDA_FFXIV_READABLE_{stem.ToUpperInvariant()}_H\n");
            foreach (Method method in part)
            {
                string name = names[method.Row.LogicalId];
                code.AppendLine($"impl {method.Row.RustOwner} {{");
                code.AppendLine($"  /// Readable binding for `{method.Legacy}`.");
                code.AppendLine("  /// # Safety\n  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.");
                code.AppendLine($"  pub unsafe fn {RustFormatting.SnakeCase(name)}<P: crate::native::support::NativeProvider>(");
                if (method.Signature.HasReceiver) code.AppendLine("    receiver: *mut Self,");
                code.AppendLine("    context: &crate::native::support::NativeExecutionContext<'_, P>,");
                for (int i = 0; i < method.Signature.Parameters.Count; i++) code.AppendLine($"    arg{i}: {method.Signature.Parameters[i]},");
                code.AppendLine($"  ) -> core::result::Result<{method.Signature.ReturnType}, {method.Signature.ErrorType}> {{");
                var arguments = new List<string>();
                if (method.Signature.HasReceiver) arguments.Add("receiver");
                arguments.Add("context");
                arguments.AddRange(Enumerable.Range(0, method.Signature.Parameters.Count).Select(i => $"arg{i}"));
                code.AppendLine($"    unsafe {{ Self::{method.Legacy}::<P>({string.Join(", ", arguments)}) }}\n  }}\n}}");
                string? cName = null;
                if (method.Row.CFunction is not null)
                {
                    cName = "andromeda_ffxiv_" + Token(method.Row.RustOwner!.Replace("crate::native::", "", StringComparison.Ordinal)) + "_" + name;
                    if (!cNames.Add(cName)) throw new InvalidOperationException("readable C name collision: " + cName);
                    header.AppendLine($"#define {cName} {method.Row.CFunction}");
                }
                manifest.Add(new { method.Row.LogicalId, method.Row.BindingId, owner = method.Row.RustOwner,
                    legacy = method.Legacy, name, cName, legacyC = method.Row.CFunction });
            }
            File.WriteAllText(Path.Combine(rust, stem + ".rs"), code.ToString());
            File.WriteAllText(Path.Combine(headers, "andromeda_ffxiv_readable_" + stem + ".h"), header.AppendLine("#endif").ToString());
        }
        File.WriteAllText(Path.Combine(rust, "mod.rs"), modules.ToString());
        File.WriteAllText(Path.Combine(headers, "andromeda_ffxiv_readable.h"), headerRoot.AppendLine("#endif").ToString());
        CApiEmitter.FormatRustFiles(rust, output);
        File.WriteAllText(Path.Combine(output, "names.json"), JsonSerializer.Serialize(new {
            schemaVersion = 1, inventory.IrSha256, inventory.SchemaHex,
            inventorySha256 = Repository.Sha(File.ReadAllText(inventoryPath)), rows = manifest
        }, new JsonSerializerOptions { WriteIndented = true, PropertyNamingPolicy = JsonNamingPolicy.CamelCase }) + "\n");
        Console.WriteLine($"READABLE_BINDINGS_EMITTED count={chosen.Length} wire-ids=unchanged schema={inventory.SchemaHex}");
    }

    internal sealed record NameInput(string Id, string Owner, string Name, IReadOnlyList<string> Parameters);
    internal static Dictionary<string, string> Plan(IEnumerable<NameInput> input)
    {
        var result = new Dictionary<string, string>(StringComparer.Ordinal);
        foreach (var owner in input.GroupBy(row => row.Owner, StringComparer.Ordinal))
        {
            var candidates = new List<(NameInput Row, string Name)>();
            foreach (var group in owner.GroupBy(row => row.Name, StringComparer.Ordinal))
                foreach (var row in group)
                    candidates.Add((row, group.Count() == 1 ? row.Name : row.Name + (row.Parameters.Count == 0 ? "_without_args" : "_with_" + string.Join("_and_", row.Parameters.Select(ParameterName)))));
            // Ambiguity must be explicit; never silently choose an overload or
            // make selected-subset naming depend on declaration order.
            foreach (var collision in candidates.GroupBy(row => row.Name, StringComparer.Ordinal))
            {
                if (collision.Count() != 1) throw new InvalidOperationException("readable overload collision: " + owner.Key + "::" + collision.Key);
                var row = collision.Single();
                result.Add(row.Row.Id, row.Name);
            }
        }
        return result;
    }

    private static string ParameterName(string value)
    {
        string name = value.Replace("None:", "", StringComparison.OrdinalIgnoreCase).Replace("global::", "", StringComparison.Ordinal);
        name = name.Replace("*", "_ptr", StringComparison.Ordinal).Replace("[]", "_array", StringComparison.Ordinal);
        return Token(name);
    }
    private static string Token(string value) => Regex.Replace(RustFormatting.SnakeCase(value).Replace("r#", "", StringComparison.Ordinal), "_+", "_").Trim('_');

    private static Dictionary<string, HashSet<string>> ExistingMethods(string root, HashSet<string> owners)
    {
        var files = Directory.EnumerateFiles(root, "*.rs", SearchOption.AllDirectories)
            .Select(path => (Directory: Path.GetDirectoryName(path)!, Text: File.ReadAllText(path))).ToArray();
        var paths = new Dictionary<(string Directory, string Type), string>();
        foreach (var file in files)
            foreach (Match match in Regex.Matches(file.Text, @"impl\s+(crate::native::[A-Za-z0-9_:]+)\s*\{"))
            {
                string owner = match.Groups[1].Value;
                paths[(file.Directory, owner.Split("::")[^1])] = owner;
            }
        var result = owners.ToDictionary(owner => owner, _ => new HashSet<string>(StringComparer.Ordinal));
        foreach (var file in files)
        {
            var impls = Regex.Matches(file.Text, @"impl\s+([A-Za-z0-9_:]+)\s*\{").Cast<Match>().ToArray();
            for (int i = 0; i < impls.Length; i++)
            {
                string owner = impls[i].Groups[1].Value;
                if (!owner.StartsWith("crate::native::", StringComparison.Ordinal)) owner = paths.GetValueOrDefault((file.Directory, owner)) ?? "";
                if (!result.TryGetValue(owner, out var names)) continue;
                int start = impls[i].Index + impls[i].Length;
                int end = i + 1 < impls.Length ? impls[i + 1].Index : file.Text.Length;
                foreach (Match method in Regex.Matches(file.Text[start..end], @"pub\s+(?:unsafe\s+)?fn\s+([A-Za-z0-9_#]+)"))
                    names.Add(method.Groups[1].Value.Replace("r#", "", StringComparison.Ordinal));
            }
        }
        return result;
    }
    private sealed record Method(CApiInventoryRow Row, string Legacy, string Base, CApiEmitter.WrapperSignature Signature);

    internal static void RunRegressionTests()
    {
        NameInput[] rows = [new("one", "Owner", "find", ["None:int"]), new("two", "Owner", "find", ["None:byte*"]), new("three", "Owner", "tick", [])];
        var names = Plan(rows);
        if (names["one"] != "find_with_int" || names["two"] != "find_with_byte_ptr" || names["three"] != "tick" ||
            !names.OrderBy(pair => pair.Key).SequenceEqual(Plan(rows.Reverse()).OrderBy(pair => pair.Key)))
            throw new InvalidOperationException("readable overload naming regression");
        try { Plan([rows[0], rows[0] with { Id = "collision" }]); }
        catch (InvalidOperationException) { return; }
        throw new InvalidOperationException("readable collision was accepted");
    }
}
