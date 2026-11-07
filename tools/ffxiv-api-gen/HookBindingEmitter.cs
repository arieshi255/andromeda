using System.Diagnostics;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using System.Text.Json.Serialization;
using System.Text.RegularExpressions;

namespace Andromeda.FfxivApiGen;

/// Emits the exhaustive, typed, on-demand hook association layer.  This is
/// deliberately separate from the C transport: hook targets use the exact raw
/// Win64 ABI extracted from the existing generated wrapper source and never
/// expose the wrapper's fallible Result return type.
internal static partial class HookBindingEmitter
{
    private const string WindowsCfg = "#[cfg(all(target_arch = \"x86_64\", target_os = \"windows\"))]";

    public static HookBindingEmissionResult Emit(
        IrDocument ir,
        string frozenRoutingPath,
        string apiRoot,
        string rustSourceRoot,
        string inventoryPath,
        string irSha256,
        string frozenRoutingSha256)
    {
        HookRoutingDocument frozen = JsonSerializer.Deserialize<HookRoutingDocument>(
            File.ReadAllText(frozenRoutingPath), JsonOptions) ?? throw new InvalidOperationException("invalid frozen routing document");
        if (frozen.Entries.Count != 2_831) throw new InvalidOperationException("hook routing count changed");
        if (!string.Equals(frozen.IrSha256, irSha256, StringComparison.OrdinalIgnoreCase))
            throw new InvalidOperationException($"hook routing IR drift: {frozen.IrSha256} != {irSha256}");

        Dictionary<string, MemberRecord> members = ir.Members.ToDictionary(member => member.Id, StringComparer.Ordinal);
        Dictionary<(string Owner, string Method, string Marker), HookWrapperSignature> wrappers = ReadWrapperSources(rustSourceRoot);
        var rows = new List<HookBindingRow>(frozen.Entries.Count);
        foreach (HookFrozenBinding entry in frozen.Entries.OrderBy(entry => entry.LogicalId, StringComparer.Ordinal))
        {
            if (!members.TryGetValue(entry.LogicalId, out MemberRecord? member))
                throw new InvalidOperationException($"hook routing member is absent from IR: {entry.LogicalId}");
            if (entry.BindingKind is not ("member" or "virtual" or "static-address"))
                throw new InvalidOperationException($"unsupported hook route {entry.BindingKind}: {entry.LogicalId}");
            string marker = entry.Marker.Length == 0 ? "Binding_" + Repository.Sha(entry.LogicalId)[..12] : entry.Marker;
            if (entry.BindingKind == "static-address")
            {
                if (entry.Receiver != "none")
                    throw new InvalidOperationException($"data entry has code-hook route facts: {entry.LogicalId}");
                rows.Add(new HookBindingRow(entry, member, marker, null, "", "", false));
                continue;
            }

            string method = CallableSnake(member.Name) + "_" + Repository.Sha(entry.LogicalId)[..10];
            HookWrapperSignature[] matches = wrappers
                .Where(pair => pair.Key.Method == method && pair.Key.Marker == marker)
                .Select(pair => pair.Value with { Owner = pair.Key.Owner })
                .ToArray();
            if (matches.Length != 1)
                throw new InvalidOperationException($"hook wrapper association expected one source match, got {matches.Length}: {entry.LogicalId} / {marker}");
            HookWrapperSignature wrapper = matches[0];
            if (wrapper.Parameters.Count != member.Parameters.Count)
                throw new InvalidOperationException($"hook wrapper parameter count mismatch: {entry.LogicalId}");
            if (entry.Receiver is not ("first-argument" or "none"))
                throw new InvalidOperationException($"unproven receiver ABI: {entry.LogicalId} ({entry.Receiver})");
            if (entry.Receiver == "first-argument" && member.IsStatic)
                throw new InvalidOperationException($"static code binding claims a receiver: {entry.LogicalId}");
            for (int index = 0; index < wrapper.Parameters.Count; index++)
                ValidateCarrier(entry.Arguments[index], wrapper.Parameters[index], entry.LogicalId, $"argument {index}");
            ValidateCarrier(entry.Result, wrapper.ReturnType, entry.LogicalId, "result");
            string rawAlias = marker + "Fn";
            string hierarchyAlias = CallableSnake(member.Name) + "_" + Repository.Sha(entry.LogicalId)[..10] + "Fn";
            rows.Add(new HookBindingRow(entry, member, marker, wrapper, rawAlias, hierarchyAlias, true));
        }

        if (rows.Count(row => row.Hookable) != 2_714 || rows.Count(row => row.Entry.BindingKind == "member") != 1_808 ||
            rows.Count(row => row.Entry.BindingKind == "virtual") != 906 || rows.Count(row => !row.Hookable) != 117)
            throw new InvalidOperationException("hook binding coverage counts changed");
        if (rows.Where(row => row.Hookable).Select(row => row.RawAlias).Distinct(StringComparer.Ordinal).Count() != 2_714)
            throw new InvalidOperationException("duplicate hook binding marker aliases");

        string hookRoot = Path.Combine(apiRoot, "src", "native", "hook_bindings");
        if (Directory.Exists(hookRoot)) Directory.Delete(hookRoot, recursive: true);
        Directory.CreateDirectory(hookRoot);
        var codeRows = rows.Where(row => row.Hookable).ToList();
        const int shardSize = 32;
        var shards = new List<string>();
        for (int index = 0; index < codeRows.Count; index += shardSize)
        {
            string shard = $"bindings_{index / shardSize:000}";
            shards.Add(shard);
            File.WriteAllText(Path.Combine(hookRoot, shard + ".rs"), EmitShard(codeRows.Skip(index).Take(shardSize)));
        }

        File.WriteAllText(Path.Combine(hookRoot, "mod.rs"), EmitRoot(shards, rows.Count, codeRows.Count, codeRows));
        EmitHierarchy(hookRoot, codeRows, shards);
        RegisterNativeModule(apiRoot);
        RegisterCompatibilityAliases(apiRoot, codeRows);
        FormatRustFiles(hookRoot, apiRoot);

        string outputRoot = Path.Combine(apiRoot, "src", "native", "hook_bindings");
        var inventory = new HookBindingInventory
        {
            SchemaVersion = 1,
            IrSha256 = irSha256,
            FrozenRoutingSha256 = frozenRoutingSha256,
            FrozenCount = rows.Count,
            TypedCount = codeRows.Count,
            StaticDataCount = rows.Count(row => !row.Hookable),
            InputHashes = new Dictionary<string, string>(StringComparer.Ordinal)
            {
                ["ir"] = irSha256,
                ["frozenRouting"] = frozenRoutingSha256,
                ["wrapperSources"] = HashWrapperSources(rustSourceRoot)
            },
            Outputs = GeneratedOutputs(apiRoot),
            Rows = rows.Select((row, index) => InventoryRow(row, index)).ToList()
        };
        Directory.CreateDirectory(Path.GetDirectoryName(Path.GetFullPath(inventoryPath))!);
        File.WriteAllText(inventoryPath, JsonSerializer.Serialize(inventory, JsonOptions) + "\n");
        return new HookBindingEmissionResult(rows.Count, codeRows.Count, inventory.StaticDataCount, inventoryPath);
    }

    internal static void RunRegressionTests()
    {
        ExpectFailure(() => ValidateCarrier(new FrozenValue { Kind = "pointer", Width = 8 }, "u64", "M:wrong", "pointer"), "wrong raw pointer carrier");
        ExpectFailure(() => ValidateCarrier(new FrozenValue { Kind = "void" }, "u32", "M:wrong", "result"), "wrong raw callback/result carrier");
        ValidateCarrier(new FrozenValue { Kind = "pointer", Width = 8 }, "Option<unsafe extern \"win64\" fn(*mut core::ffi::c_void) -> u8>", "M:callback", "argument 0");
        ExpectFailure(() => ValidateSourceIdentity("M:source", "Binding_actual", "Binding_expected"), "source-ID mismatch");
        ExpectFailure(() => ValidateRows([new HookBindingRow(new HookFrozenBinding { LogicalId = "M:duplicate", BindingKind = "member" }, new MemberRecord(), "Binding_same", null, "Binding_sameFn", "AliasFn", true), new HookBindingRow(new HookFrozenBinding { LogicalId = "M:duplicate2", BindingKind = "member" }, new MemberRecord(), "Binding_same", null, "Binding_sameFn", "Alias2Fn", true)], "duplicate marker"), "duplicate marker");
        ExpectFailure(() => ValidateRows([new HookBindingRow(new HookFrozenBinding { LogicalId = "M:static", BindingKind = "static-address" }, new MemberRecord(), "Binding_static", null, "", "", false)], "data-as-code", requireFullCoverage: true), "data-as-code omission");
        ExpectFailure(() => ValidateRows([], "omission", requireFullCoverage: true), "hook omission");
    }

    /// Candidate-only hook associations. This intentionally does not touch the
    /// frozen hook tree or its count guards; the returned source is written only
    /// below the isolated candidate metadata output root.
    internal static string EmitCandidateOnly(IReadOnlyList<CandidateBindingRecord> records, string metadataModule = "candidate_metadata")
    {
        var builder = new StringBuilder("//! Isolated candidate hook associations; not registered in the frozen profile.\n#![allow(non_camel_case_types, dead_code)]\n\n");
        foreach (CandidateBindingRecord record in records.Where(record => record.BindingKind != "static-address"))
        {
            string suffix = record.Marker["Binding_".Length..];
            string parameters = string.Join(", ", new[] { "*mut " + record.OwnerRustPath }.Concat(record.Abi.Arguments.Select(CandidateCarrier)));
            string raw = $"unsafe extern \"win64\" fn({parameters}) -> {CandidateResult(record.Abi.Result)}";
            builder.AppendLine($"pub type {record.Marker}Fn = {raw};");
            builder.AppendLine($"unsafe impl andromeda_native::support::HookBinding for crate::native::{metadataModule}::{record.Marker} {{ type Function = {record.Marker}Fn; }}");
            builder.AppendLine($"pub const {record.Marker}_SOURCE_ID: &str = \"{record.Id.Replace("\\", "\\\\", StringComparison.Ordinal).Replace("\"", "\\\"", StringComparison.Ordinal)}\";");
            builder.AppendLine($"pub const {record.Marker}_SPEC_MARKER: &str = \"{record.Marker}\";");
            builder.AppendLine();
        }
        builder.AppendLine("pub const CANDIDATE_HOOK_BINDING_COUNT: usize = " + records.Count(record => record.BindingKind != "static-address") + ";");
        builder.AppendLine("pub const CANDIDATE_STATIC_DATA_COUNT: usize = " + records.Count(record => record.BindingKind == "static-address") + ";");
        return builder.ToString();
    }

    private static string CandidateParameters(IReadOnlyList<AbiCarrier> arguments)
        => string.Join(", ", arguments.Select(CandidateCarrier));

    private static string CandidateResult(AbiCarrier carrier) => CandidateCarrier(carrier);

    private static string CandidateCarrier(AbiCarrier carrier) => carrier.Kind switch
    {
        "void" => "()",
        "pointer" => "*mut core::ffi::c_void",
        "integer" when carrier.Width == 8 => "u8",
        "integer" when carrier.Width == 16 => "u16",
        "integer" when carrier.Width == 32 => "u32",
        "integer" when carrier.Width == 64 => "u64",
        "float" when carrier.Width == 32 => "f32",
        "float" when carrier.Width == 64 => "f64",
        _ => throw new InvalidOperationException("unsupported candidate hook carrier")
    };

    private static void ValidateRows(IReadOnlyList<HookBindingRow> rows, string reason, bool requireFullCoverage = false)
    {
        if (rows.Select(row => row.RawAlias).Where(alias => alias.Length != 0).Distinct(StringComparer.Ordinal).Count() != rows.Count(row => row.RawAlias.Length != 0))
            throw new InvalidOperationException(reason + ": duplicate aliases");
        if (requireFullCoverage && (rows.Count != 2_831 || rows.Count(row => row.Hookable) != 2_714))
            throw new InvalidOperationException(reason + ": incomplete coverage");
    }

    private static void ValidateSourceIdentity(string logicalId, string actualMarker, string expectedMarker)
    {
        if (!string.Equals(actualMarker, expectedMarker, StringComparison.Ordinal))
            throw new InvalidOperationException($"source-ID mismatch for {logicalId}: {actualMarker} != {expectedMarker}");
    }

    private static HookBindingInventoryRow InventoryRow(HookBindingRow row, int index)
    {
        return new HookBindingInventoryRow
        {
            Index = index,
            LogicalId = row.Entry.LogicalId,
            BindingId = Hex(Hash(Encoding.UTF8.GetBytes(row.Entry.LogicalId))[..16]),
            SpecMarker = row.Marker,
            RawFunction = row.Hookable ? "native::hook_bindings::" + HierarchyPath(row) : null,
            RustWrapperPath = row.Wrapper is null ? null : row.Wrapper.Owner + "::" + CallableSnake(row.Member.Name) + "_" + Repository.Sha(row.Entry.LogicalId)[..10],
            Kind = row.Entry.BindingKind,
            Reason = row.Hookable ? "" : "static-address-data-non-hookable",
            Abi = new HookAbiReference
            {
                Receiver = row.Entry.Receiver,
                HiddenReturn = row.Entry.HiddenReturn,
                Arguments = row.Entry.Arguments,
                Result = row.Entry.Result,
                Callbacks = row.Entry.Callbacks,
                CompiledContractHash = row.Entry.CompiledContractHash
            },
            Layout = row.Entry.Layout
        };
    }

    private static string EmitRoot(IReadOnlyList<string> shards, int total, int typed, IReadOnlyList<HookBindingRow> rows)
    {
        var b = new StringBuilder("//! Generated typed on-demand native hook associations.\n#![allow(non_snake_case, dead_code)]\n\n");
        b.AppendLine($"pub const HOOK_BINDING_COUNT: usize = {total};");
        b.AppendLine($"pub const TYPED_HOOK_BINDING_COUNT: usize = {typed};");
        b.AppendLine("pub const STATIC_DATA_BINDING_COUNT: usize = 117;");
        foreach (string shard in shards)
        {
            b.AppendLine($"pub mod {shard};");
            b.AppendLine($"pub use {shard}::*;");
        }
        foreach (string domain in rows.Select(row => ModuleParts(row.Wrapper!.Owner)[0]).Distinct(StringComparer.Ordinal).OrderBy(value => value, StringComparer.Ordinal))
            b.AppendLine($"pub mod {RustModuleIdentifier(domain)};");
        return b.ToString();
    }

    private static string EmitShard(IEnumerable<HookBindingRow> rows)
    {
        var b = new StringBuilder("//! Generated raw Win64 hook function aliases and marker associations.\n#![allow(non_camel_case_types, dead_code)]\n\n");
        foreach (HookBindingRow row in rows)
        {
            b.AppendLine(WindowsCfg);
            b.AppendLine($"pub type {row.RawAlias} = unsafe extern \"win64\" fn({FunctionParameters(row)}) -> {row.Wrapper!.ReturnType};");
            b.AppendLine(WindowsCfg);
            b.AppendLine($"unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::{row.Marker} {{");
            b.AppendLine($"  type Function = {row.RawAlias};");
            b.AppendLine("}");
            b.AppendLine();
        }
        return b.ToString();
    }

    private static string FunctionParameters(HookBindingRow row)
    {
        var parameters = new List<string>();
        if (row.Entry.Receiver == "first-argument") parameters.Add($"*mut {row.Wrapper!.Owner}");
        parameters.AddRange(row.Wrapper!.Parameters);
        return string.Join(", ", parameters);
    }

    private static void EmitHierarchy(string root, IReadOnlyList<HookBindingRow> rows, IReadOnlyList<string> shards)
    {
        var rootNode = new HookModuleNode("");
        foreach ((HookBindingRow row, int index) in rows.Select((row, index) => (row, index)))
        {
            string[] parts = ModuleParts(row.Wrapper!.Owner);
            HookModuleNode node = rootNode;
            foreach (string part in parts) node = node.Children.TryGetValue(part, out HookModuleNode? child) ? child : node.Children[part] = new HookModuleNode(part);
            node.Definitions.Add((row, shards[index / 32]));
        }
        foreach (HookModuleNode node in rootNode.Children.Values) EmitHierarchyNode(root, [], node);
    }

    private static void EmitHierarchyNode(string root, IReadOnlyList<string> parent, HookModuleNode node)
    {
        string[] parts = parent.Concat([node.Name]).ToArray();
        string directory = Path.Combine(root, Path.Combine(parts));
        bool hasChildren = node.Children.Count != 0;
        string path;
        if (hasChildren)
        {
            Directory.CreateDirectory(directory);
            path = Path.Combine(directory, "mod.rs");
        }
        else
        {
            Directory.CreateDirectory(Path.GetDirectoryName(directory)!);
            path = directory + ".rs";
        }
        var b = new StringBuilder("//! Hierarchical reexports for generated native hook bindings.\n\n");
        foreach ((HookBindingRow row, string shard) in node.Definitions)
        {
            b.AppendLine($"pub use crate::native::hook_bindings::{shard}::{row.RawAlias} as {row.HierarchyAlias};");
            b.AppendLine($"pub use crate::native::hook_bindings::{shard}::{row.RawAlias} as {row.RawAlias};");
        }
        foreach (HookModuleNode child in node.Children.Values.OrderBy(child => child.Name, StringComparer.Ordinal))
            b.AppendLine($"pub mod {RustModuleIdentifier(child.Name)};");
        File.WriteAllText(path, b.ToString());
        foreach (HookModuleNode child in node.Children.Values.OrderBy(child => child.Name, StringComparer.Ordinal)) EmitHierarchyNode(root, parts, child);
    }

    private static string[] ModuleParts(string owner)
    {
        string[] parts = owner.Split("::", StringSplitOptions.RemoveEmptyEntries);
        if (parts.Length < 3 || parts[0] != "crate" || parts[1] != "native") throw new InvalidOperationException("unexpected wrapper owner: " + owner);
        return parts[2..].Select(RustFormatting.SnakeCase).ToArray();
    }

    private static string HierarchyPath(HookBindingRow row) => string.Join("::", ModuleParts(row.Wrapper!.Owner).Select(RustModuleIdentifier).Append(row.HierarchyAlias));

    private static string RustModuleIdentifier(string value) => value switch
    {
        "as" or "break" or "const" or "continue" or "crate" or "else" or "enum" or "extern" or "false" or "fn" or "for" or "if" or "impl" or "in" or "let" or "loop" or "match" or "mod" or "move" or "mut" or "pub" or "ref" or "return" or "self" or "Self" or "static" or "struct" or "super" or "trait" or "true" or "type" or "unsafe" or "use" or "where" or "while" or "async" or "await" or "dyn" or "abstract" or "become" or "box" or "do" or "final" or "macro" or "override" or "priv" or "typeof" or "unsized" or "virtual" or "yield" or "try" => "r#" + value,
        _ => value
    };

    private static Dictionary<(string Owner, string Method, string Marker), HookWrapperSignature> ReadWrapperSources(string root)
    {
        var result = new Dictionary<(string, string, string), HookWrapperSignature>();
        if (!Directory.Exists(root)) throw new DirectoryNotFoundException("Rust wrapper source root: " + root);
        foreach (string file in Directory.EnumerateFiles(root, "*.rs", SearchOption.AllDirectories))
        {
            string text = File.ReadAllText(file);
            foreach (Match implMatch in Regex.Matches(text, @"impl\s+(crate::native::[A-Za-z0-9_:]+)\s*\{"))
            {
                int bodyStart = implMatch.Index + implMatch.Length;
                Match nextImpl = Regex.Match(text[bodyStart..], @"\nimpl\s+crate::native::");
                int bodyEnd = nextImpl.Success ? bodyStart + nextImpl.Index : text.Length;
                string body = text[bodyStart..bodyEnd];
                foreach (Match methodMatch in Regex.Matches(body, @"pub\s+unsafe\s+fn\s+([A-Za-z0-9_]+)\s*<"))
                {
                    int genericOpen = body.IndexOf('<', methodMatch.Index + methodMatch.Length - 1);
                    int paramsOpen = FindMatching(body, genericOpen, '<', '>');
                    paramsOpen = body.IndexOf('(', paramsOpen);
                    int paramsClose = FindMatching(body, paramsOpen, '(', ')');
                    if (paramsOpen < 0 || paramsClose < 0) continue;
                    Match resultMatch = Regex.Match(body[(paramsClose + 1)..], @"->\s*(?:core::result::)?Result\s*<");
                    if (!resultMatch.Success) continue;
                    int resultOpen = paramsClose + 1 + resultMatch.Index + resultMatch.Value.LastIndexOf('<');
                    int resultClose = FindMatching(body, resultOpen, '<', '>');
                    if (resultClose < 0) continue;
                    string resultInner = body[(resultOpen + 1)..resultClose];
                    int errorComma = TopLevelComma(resultInner);
                    if (errorComma < 0) continue;
                    List<string> parameters = SplitTopLevel(body[(paramsOpen + 1)..paramsClose])
                        .Where(parameter => !parameter.Contains("NativeExecutionContext", StringComparison.Ordinal) && !parameter.TrimStart().StartsWith("__andromeda_receiver", StringComparison.Ordinal))
                        .Select(parameter => parameter[(parameter.IndexOf(':') + 1)..].Trim())
                        .Where(parameter => !parameter.StartsWith("&", StringComparison.Ordinal))
                        .ToList();
                    Match marker = Regex.Match(body[paramsClose..], @"Binding_([0-9a-f]{12})");
                    if (!marker.Success) continue;
                    string method = methodMatch.Groups[1].Value;
                    var key = (implMatch.Groups[1].Value, method, "Binding_" + marker.Groups[1].Value);
                    result[key] = new HookWrapperSignature([], resultInner[..errorComma].Trim(), implMatch.Groups[1].Value) with { Parameters = parameters };
                }
            }
        }
        return result;
    }

    private static void ValidateCarrier(FrozenValue value, string rustType, string logicalId, string position)
    {
        if (value.Kind == "void")
        {
            if (rustType != "()") throw new InvalidOperationException($"unproven raw carrier {logicalId} {position}: {rustType}");
            return;
        }
        if (value.Kind == "pointer" && !(rustType.StartsWith("*", StringComparison.Ordinal) || rustType is "isize" or "usize" || rustType.Contains("extern \"win64\" fn", StringComparison.Ordinal)))
            throw new InvalidOperationException($"unproven raw pointer carrier {logicalId} {position}: {rustType}");
        if (value.Kind == "float" && rustType is not ("f32" or "f64"))
            throw new InvalidOperationException($"unproven raw float carrier {logicalId} {position}: {rustType}");
        if (value.Kind is not ("pointer" or "float" or "integer"))
            throw new InvalidOperationException($"unknown raw carrier {logicalId} {position}: {value.Kind}");
    }

    private static int FindMatching(string text, int open, char opening, char closing)
    {
        if (open < 0) return -1;
        int depth = 0;
        for (int index = open; index < text.Length; index++)
        {
            if (text[index] == opening) depth++;
            else if (text[index] == closing && --depth == 0) return index;
        }
        return -1;
    }
    private static int TopLevelComma(string text)
    {
        int angle = 0, paren = 0;
        for (int index = 0; index < text.Length; index++)
        {
            switch (text[index]) { case '<': angle++; break; case '>' when index == 0 || text[index - 1] != '-': angle--; break; case '(': paren++; break; case ')': paren--; break; case ',' when angle == 0 && paren == 0: return index; }
        }
        return -1;
    }
    private static List<string> SplitTopLevel(string text)
    {
        var values = new List<string>(); int start = 0, angle = 0, paren = 0;
        for (int index = 0; index < text.Length; index++)
        {
            switch (text[index]) { case '<': angle++; break; case '>' when index == 0 || text[index - 1] != '-': angle--; break; case '(': paren++; break; case ')': paren--; break; case ',' when angle == 0 && paren == 0: values.Add(text[start..index].Trim()); start = index + 1; break; }
        }
        if (start < text.Length) values.Add(text[start..].Trim());
        return values.Where(value => value.Length != 0).ToList();
    }
    private static string CallableSnake(string value)
    {
        var result = new StringBuilder();
        for (int index = 0; index < value.Length; index++)
        {
            char current = value[index];
            if (char.IsUpper(current) && index > 0 && (char.IsLower(value[index - 1]) || index + 1 < value.Length && char.IsLower(value[index + 1]))) result.Append('_');
            result.Append(char.ToLowerInvariant(current is '.' or '-' or ' ' ? '_' : current));
        }
        return result.ToString().Trim('_');
    }
    private static byte[] Hash(byte[] bytes) => SHA256.HashData(bytes);
    private static string Hex(byte[] bytes) => Convert.ToHexString(bytes).ToLowerInvariant();
    private static string HashWrapperSources(string root)
    {
        string manifest = string.Join("\n", Directory.EnumerateFiles(root, "*.rs", SearchOption.AllDirectories)
            .OrderBy(path => path, StringComparer.Ordinal)
            .Select(path => Path.GetRelativePath(root, path).Replace(Path.DirectorySeparatorChar, '/') + ":" + Hex(Hash(File.ReadAllBytes(path)))));
        return Hex(Hash(Encoding.UTF8.GetBytes(manifest)));
    }

    private static Dictionary<string, string> GeneratedOutputs(string apiRoot)
    {
        string root = Path.Combine(apiRoot, "src", "native", "hook_bindings");
        return Directory.EnumerateFiles(root, "*.rs", SearchOption.AllDirectories).OrderBy(path => path, StringComparer.Ordinal)
            .ToDictionary(path => Path.GetRelativePath(apiRoot, path).Replace(Path.DirectorySeparatorChar, '/'), path => Hex(Hash(File.ReadAllBytes(path))), StringComparer.Ordinal);
    }

    private static void RegisterNativeModule(string apiRoot)
    {
        string path = Path.Combine(apiRoot, "src", "native", "mod.rs");
        string text = File.ReadAllText(path);
        text = Regex.Replace(text, @"(?m)^pub mod hook_bindings;\r?\n", "");
        int testModule = text.IndexOf("\n#[cfg(test)]", StringComparison.Ordinal);
        if (testModule >= 0)
        {
            int start = testModule;
            while (start > 0 && (text[start - 1] is '\n' or '\r')) start--;
            text = text.Remove(start, testModule - start).Insert(start, "\n\npub mod hook_bindings;\n\n");
        }
        else text = text.TrimEnd() + "\n\npub mod hook_bindings;\n";
        File.WriteAllText(path, text);
    }

    private static void RegisterCompatibilityAliases(string apiRoot, IReadOnlyList<HookBindingRow> rows)
    {
        string path = Path.Combine(apiRoot, "src", "native", "bindings.rs");
        string text = File.ReadAllText(path);
        foreach (Match alias in Regex.Matches(text, @"(?ms)^pub type (?<name>[A-Za-z0-9_]+Fn)\s*=\s*unsafe extern ""win64"" fn\(.*?\)\s*->\s*[^;]+;\s*"))
        {
            Match marker = Regex.Match(text[alias.Index..], @"Binding_[0-9a-f]{12}");
            if (!marker.Success) continue;
            HookBindingRow? row = rows.FirstOrDefault(candidate => candidate.Marker == marker.Value);
            if (row is null) continue;
            string replacement = "pub use super::hook_bindings::" + HierarchyPath(row) + " as " + alias.Groups["name"].Value + ";\n";
            text = text.Remove(alias.Index, alias.Length).Insert(alias.Index, replacement);
        }
        File.WriteAllText(path, text);
    }

    private static void FormatRustFiles(string hookRoot, string apiRoot)
    {
        string[] files = Directory.GetFiles(hookRoot, "*.rs", SearchOption.AllDirectories);
        var process = new ProcessStartInfo("rustfmt") { WorkingDirectory = apiRoot, RedirectStandardOutput = true, RedirectStandardError = true, UseShellExecute = false };
        process.ArgumentList.Add("--edition"); process.ArgumentList.Add("2024"); process.ArgumentList.Add("--config"); process.ArgumentList.Add("skip_children=true");
        string config = Path.Combine(Directory.GetCurrentDirectory(), "rustfmt.toml");
        if (File.Exists(config)) { process.ArgumentList.Add("--config-path"); process.ArgumentList.Add(config); }
        foreach (string file in files) process.ArgumentList.Add(Path.GetRelativePath(apiRoot, file));
        using Process? formatter = Process.Start(process) ?? throw new InvalidOperationException("failed to start rustfmt for generated hook bindings");
        string stdout = formatter.StandardOutput.ReadToEnd(); string stderr = formatter.StandardError.ReadToEnd(); formatter.WaitForExit();
        if (formatter.ExitCode != 0) throw new InvalidOperationException($"rustfmt failed ({formatter.ExitCode}): {stdout}{stderr}");
        foreach (string file in files) if (File.ReadLines(file).Count() > 2_000) throw new InvalidOperationException("generated hook shard exceeds 2,000 lines: " + file);
    }

    private static void ExpectFailure(Action action, string name)
    {
        try { action(); } catch (Exception) { return; }
        throw new InvalidOperationException(name + " regression failed");
    }

    private static readonly JsonSerializerOptions JsonOptions = new() { PropertyNameCaseInsensitive = true, PropertyNamingPolicy = JsonNamingPolicy.CamelCase, WriteIndented = true, DefaultIgnoreCondition = JsonIgnoreCondition.Never };
    private sealed class HookModuleNode(string name) { public string Name { get; } = name; public SortedDictionary<string, HookModuleNode> Children { get; } = new(StringComparer.Ordinal); public List<(HookBindingRow Row, string Shard)> Definitions { get; } = []; }
    private sealed record HookWrapperSignature(IReadOnlyList<string> Parameters, string ReturnType, string Owner);
    private sealed record HookBindingRow(HookFrozenBinding Entry, MemberRecord Member, string Marker, HookWrapperSignature? Wrapper, string RawAlias, string HierarchyAlias, bool Hookable);
}

internal sealed class HookBindingEmissionResult
{
    public HookBindingEmissionResult(int total, int typed, int staticData, string inventory) { Total = total; Typed = typed; StaticData = staticData; Inventory = inventory; }
    public int Total { get; }
    public int Typed { get; }
    public int StaticData { get; }
    public string Inventory { get; }
}

internal sealed class HookRoutingDocument { public string IrSha256 { get; init; } = ""; public int CallableCount { get; init; } public List<HookFrozenBinding> Entries { get; init; } = []; }
internal sealed class HookFrozenBinding
{
    public string LogicalId { get; init; } = ""; public string Marker { get; init; } = ""; public string BindingKind { get; init; } = ""; public string Receiver { get; init; } = ""; public string HiddenReturn { get; init; } = "";
    public List<FrozenValue> Arguments { get; init; } = []; public FrozenValue Result { get; init; } = new(); public List<HookFrozenCallback> Callbacks { get; init; } = [];
    public string CompiledContractHash { get; init; } = ""; public HookFrozenRoute? Route { get; init; } public HookFrozenLayout? Layout { get; init; }
}
internal sealed class HookFrozenCallback { public int Position { get; init; } public List<FrozenValue> Arguments { get; init; } = []; public FrozenValue Result { get; init; } = new(); }
internal sealed class HookFrozenRoute { public string? BindingAddress { get; init; } public int? VtableSlot { get; init; } public bool? StaticIndirection { get; init; } public string? RelativeFollow { get; init; } public bool AutoRelativeFollow { get; init; } }
internal sealed class HookFrozenLayout { public ulong SchemaId { get; init; } public int? PointeeSize { get; init; } public int? PointeeAlignment { get; init; } public int? Stride { get; init; } public List<HookFrozenField> Fields { get; init; } = []; }
internal sealed class HookFrozenField { public string Name { get; init; } = ""; public int Offset { get; init; } public int Width { get; init; } public int Alignment { get; init; } public int Stride { get; init; } public string Kind { get; init; } = ""; }
internal sealed class HookAbiReference { public string Receiver { get; init; } = ""; public string HiddenReturn { get; init; } = ""; public List<FrozenValue> Arguments { get; init; } = []; public FrozenValue Result { get; init; } = new(); public List<HookFrozenCallback> Callbacks { get; init; } = []; public string CompiledContractHash { get; init; } = ""; }
internal sealed class HookBindingInventory
{
    public int SchemaVersion { get; init; } public string IrSha256 { get; init; } = ""; public string FrozenRoutingSha256 { get; init; } = ""; public int FrozenCount { get; init; } public int TypedCount { get; init; } public int StaticDataCount { get; init; }
    public Dictionary<string, string> InputHashes { get; init; } = new(StringComparer.Ordinal); public Dictionary<string, string> Outputs { get; init; } = new(StringComparer.Ordinal); public List<HookBindingInventoryRow> Rows { get; init; } = [];
}
internal sealed class HookBindingInventoryRow
{
    public int Index { get; init; } public string LogicalId { get; init; } = ""; public string BindingId { get; init; } = ""; public string SpecMarker { get; init; } = ""; public string? RawFunction { get; init; } public string? RustWrapperPath { get; init; } public string Kind { get; init; } = ""; public string Reason { get; init; } = "";
    public HookAbiReference Abi { get; init; } = new(); public HookFrozenLayout? Layout { get; init; }
}
