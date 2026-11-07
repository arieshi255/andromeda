using System.Globalization;
using System.Diagnostics;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using System.Text.Json.Serialization;
using System.Text.RegularExpressions;

namespace Andromeda.FfxivApiGen;

/// Emits the maintained, game-specific C transport facade.  This emitter is
/// deliberately fed the accepted IR and the frozen routing artifact; it never
/// recaptures the upstream repository or invents a second callable inventory.
internal static class CApiEmitter
{
    private const int ValueVoid = 0;
    private const int ValueU8 = 1;
    private const int ValueI8 = 2;
    private const int ValueU16 = 3;
    private const int ValueI16 = 4;
    private const int ValueU32 = 5;
    private const int ValueI32 = 6;
    private const int ValueU64 = 7;
    private const int ValueI64 = 8;
    private const int ValueF32 = 9;
    private const int ValueF64 = 10;
    private const int ValueAddress = 11;
    private const int CallbackReason = 1;
    private const int CallbackFlag = 1;

    public static CApiEmissionResult Emit(
        IrDocument ir,
        FrozenRoutingDocument frozen,
        string apiRoot,
        string rustSourceRoot,
        string inventoryPath,
        string irSha256,
        string frozenRoutingSha256)
    {
        if (frozen.Entries.Count != 2_831)
            throw new InvalidOperationException($"frozen callable count changed: {frozen.Entries.Count}");
        if (frozen.CallableCount != 0 && frozen.CallableCount != frozen.Entries.Count)
            throw new InvalidOperationException("frozen callable count header does not match entries");
        if (!string.IsNullOrWhiteSpace(frozen.IrSha256) && !string.Equals(frozen.IrSha256, irSha256, StringComparison.OrdinalIgnoreCase))
            throw new InvalidOperationException($"frozen routing input drift: {frozen.IrSha256} != {irSha256}");
        var members = ir.Members.ToDictionary(member => member.Id, StringComparer.Ordinal);
        var types = CreateTypeInfos(ir);
        Dictionary<(string Owner, string Method, string Marker), WrapperSignature> wrappers = ReadWrapperSources(rustSourceRoot);
        var rows = new List<CApiRow>(frozen.Entries.Count);
        foreach (FrozenBinding entry in frozen.Entries.OrderBy(entry => entry.LogicalId, StringComparer.Ordinal))
        {
            if (!members.TryGetValue(entry.LogicalId, out MemberRecord? member))
                throw new InvalidOperationException($"frozen member is absent from IR: {entry.LogicalId}");
            if (!types.TryGetValue(member.ContainingTypeId, out RustTypeInfo? owner))
                throw new InvalidOperationException($"frozen owner has no Rust path: {entry.LogicalId}");
            string marker = "Binding_" + Repository.Sha(entry.LogicalId)[..12];
            string method = CallableSnake(member.Name) + "_" + Repository.Sha(entry.LogicalId)[..10];
            bool callback = entry.Callbacks.Count != 0;
            WrapperSignature? wrapper = null;
            if (!callback && !wrappers.TryGetValue((owner.RustPath, method, marker), out wrapper))
                throw new InvalidOperationException($"wrapper association failed for {entry.LogicalId}: {owner.RustPath}::{method} / {marker}");
            string function = callback ? "" : CFunctionName(member, entry.LogicalId);
            rows.Add(new CApiRow(entry, member, owner, method, marker, callback, function, types, wrapper));
        }

        foreach (CApiRow row in rows)
            ValidateSemanticRow(row);

        string root = Path.Combine(apiRoot, "src", "c_api");
        Directory.CreateDirectory(root);
        Directory.CreateDirectory(Path.Combine(apiRoot, "include"));
        // rustfmt expands the metadata and typed-call cases substantially;
        // keep each emitted module independently below the repository's
        // 2,000-physical-line source guard after formatting.
        const int shardSize = 32;
        int shardCount = (rows.Count + shardSize - 1) / shardSize;
        var shardNames = new List<string>(shardCount);
        for (int shard = 0; shard < shardCount; shard++)
        {
            string name = $"dispatch_{shard:000}";
            shardNames.Add(name);
            List<CApiRow> part = rows.Skip(shard * shardSize).Take(shardSize).ToList();
            File.WriteAllText(Path.Combine(root, name + ".rs"), EmitRustShard(part, shard * shardSize));
            File.WriteAllText(Path.Combine(apiRoot, "include", "andromeda_ffxiv_native_" + name[9..] + ".h"), EmitHeaderShard(part, name[9..]));
        }
        File.WriteAllText(Path.Combine(root, "mod.rs"), EmitRustRoot(rows, shardNames, ComputeSchema(ir, rows)));
        LayoutSchema.Write(ir, rows.Select(row => row.Entry), Path.Combine(apiRoot, "include", "andromeda_ffxiv_native.layout.json"));
        FormatRustFiles(root, apiRoot);
        File.WriteAllText(Path.Combine(apiRoot, "include", "andromeda_ffxiv_native.h"), EmitHeaderRoot(shardNames, ComputeSchema(ir, rows), rows.Count));
        RegisterRoot(apiRoot);

        var inventory = new CApiInventory
        {
            SchemaVersion = 2,
            IrSha256 = irSha256,
            FrozenRoutingSha256 = frozenRoutingSha256,
            FrozenCount = rows.Count,
            SupportedCount = rows.Count(row => !row.Callback),
            UnsupportedCount = rows.Count(row => row.Callback),
            SchemaHex = Convert.ToHexString(ComputeSchema(ir, rows)).ToLowerInvariant(),
            LayoutManifestSha256 = Hex(LayoutSchema.Hash(ir, rows.Select(row => row.Entry))),
            Outputs = GeneratedOutputs(apiRoot),
            Rows = rows.Select((row, index) => new CApiInventoryRow
            {
                Index = index,
                LogicalId = row.Entry.LogicalId,
                BindingId = Hex(BindingId(row.Entry.LogicalId)),
                RustOwner = row.Owner.RustPath,
                RustWrapper = row.Callback ? null : row.Owner.RustPath + "::" + row.Method,
                CFunction = row.Callback ? null : row.Function,
                Status = row.Callback ? "unsupported" : "supported",
                Reason = row.Callback ? "callback-retention-no-registration-quiescence-proof" : "",
                Arguments = row.Entry.Arguments.Select((value, index) => SemanticValue(value, row.Member.Parameters[index].Type, row.Member.Parameters[index].TypeShape, row.Member.Parameters[index].RefKind, TryRustParameter(row.Member.Parameters[index], row.Types, out string argumentRust, out _) ? argumentRust : "", row.Types)).ToList(),
                Result = SemanticValue(row.Entry.Result, string.IsNullOrWhiteSpace(row.Member.ReturnType) ? row.Member.Type : row.Member.ReturnType, row.Member.TypeShape, "None", RustResultType(row.Member, row.Types), row.Types)
            }).ToList(),
            SemanticAudit = BuildSemanticAudit(rows)
        };
        Directory.CreateDirectory(Path.GetDirectoryName(Path.GetFullPath(inventoryPath))!);
        File.WriteAllText(inventoryPath, JsonSerializer.Serialize(inventory, JsonOptions) + "\n");
        File.WriteAllText(Path.Combine(apiRoot, "include", "andromeda_ffxiv_native.schema"), inventory.SchemaHex + "\n");
        return new CApiEmissionResult(rows.Count, inventory.SupportedCount, inventory.UnsupportedCount, inventory.SchemaHex, inventoryPath);
    }

    private static Dictionary<string, RustTypeInfo> CreateTypeInfos(IrDocument ir)
    {
        IEnumerable<TypeRecord> all = ir.Types.Concat(FrameworkLayouts.ReachableTypes(ir));
        var candidates = all.Where(type => type.Origin == "framework" || type.Namespace.Contains("FFXIVClientStructs", StringComparison.Ordinal) || type.Namespace.Contains("InteropGenerator", StringComparison.Ordinal) || type.Namespace.StartsWith("System.", StringComparison.Ordinal));
        var result = new Dictionary<string, RustTypeInfo>(StringComparer.Ordinal);
        foreach (IGrouping<string, TypeRecord> group in candidates.GroupBy(Domain, StringComparer.Ordinal))
        foreach (IGrouping<(string Module, string Name), TypeRecord> collision in group.GroupBy(type => (NamespacePath(type), TypeRustName(type))))
        foreach (TypeRecord type in collision.OrderBy(type => type.Id, StringComparer.Ordinal))
        {
            string name = collision.Count() == 1 ? collision.Key.Name : collision.Key.Name + "_" + Repository.Sha(type.Id)[..8];
            string path = "crate::native::" + group.Key + (collision.Key.Module.Length == 0 ? "" : "::" + collision.Key.Module) + "::" + name;
            RustTypeInfo info = new() { Record = type, Domain = group.Key, ModulePath = collision.Key.Module, Name = name, RustPath = path, Classification = type.Classification };
            result[type.Id] = info;
            if (!result.ContainsKey(type.Signature)) result[type.Signature] = info;
        }
        return result;
    }

    internal static Dictionary<(string Owner, string Method, string Marker), WrapperSignature> ReadWrapperSources(string root)
    {
        var result = new Dictionary<(string, string, string), WrapperSignature>();
        if (!Directory.Exists(root)) throw new DirectoryNotFoundException("Rust wrapper source root: " + root);
        foreach (string file in Directory.EnumerateFiles(root, "*.rs", SearchOption.AllDirectories))
        {
            string text = File.ReadAllText(file);
            MatchCollection impls = Regex.Matches(text, @"impl\s+(crate::native::[A-Za-z0-9_:]+)\s*\{");
            foreach (Match implMatch in impls)
            {
                int bodyStart = implMatch.Index + implMatch.Length;
                Match nextImplMatch = Regex.Match(text[bodyStart..], @"\nimpl\s+crate::native::");
                int bodyEnd = nextImplMatch.Success ? bodyStart + nextImplMatch.Index : text.Length;
                string body = text[bodyStart..bodyEnd];
                foreach (Match methodMatch in Regex.Matches(body, @"pub\s+unsafe\s+fn\s+([A-Za-z0-9_]+)\s*<"))
                {
                    int genericOpen = body.IndexOf('<', methodMatch.Index + methodMatch.Length - 1);
                    int paramsOpen = FindMatching(body, genericOpen, '<', '>');
                    paramsOpen = body.IndexOf('(', paramsOpen);
                    int paramsClose = FindMatching(body, paramsOpen, '(', ')');
                    if (paramsOpen < 0 || paramsClose < 0) continue;
                    string afterParams = body[(paramsClose + 1)..];
                    Match resultMatch = Regex.Match(afterParams, @"->\s*Result\s*<");
                    if (!resultMatch.Success) continue;
                    int resultOpen = paramsClose + 1 + resultMatch.Index + resultMatch.Value.LastIndexOf('<');
                    int resultClose = FindMatching(body, resultOpen, '<', '>');
                    if (resultClose < 0) continue;
                    string resultInner = body[(resultOpen + 1)..resultClose];
                    int errorComma = TopLevelComma(resultInner);
                    if (errorComma < 0) continue;
                    string resultType = resultInner[..errorComma].Trim();
                    List<string> parameters = SplitTopLevel(body[(paramsOpen + 1)..paramsClose])
                        .Where(parameter => !parameter.Contains("NativeExecutionContext", StringComparison.Ordinal) && !parameter.TrimStart().StartsWith("__andromeda_receiver", StringComparison.Ordinal))
                        .Select(parameter => parameter[(parameter.IndexOf(':') + 1)..].Trim())
                        .Where(parameter => !parameter.StartsWith("&", StringComparison.Ordinal))
                        .ToList();
                    string method = methodMatch.Groups[1].Value;
                    Match marker = Regex.Match(body[paramsClose..], @"Binding_([0-9a-f]{12})");
                    if (!marker.Success) continue;
                    var key = (implMatch.Groups[1].Value, method, "Binding_" + marker.Groups[1].Value);
                    bool receiver = body[(paramsOpen + 1)..paramsClose].Contains("__andromeda_receiver:", StringComparison.Ordinal);
                    result[key] = new WrapperSignature(parameters, resultType, resultInner[(errorComma + 1)..].Trim(), receiver);
                }
            }
        }
        return result;
    }

    private static int FindMatching(string text, int open, char opening, char closing)
    {
        if (open < 0) return -1;
        int depth = 0;
        for (int index = open; index < text.Length; index++)
        {
            if (text[index] == opening) depth++;
            else if (text[index] == closing && !(closing == '>' && index > 0 && text[index - 1] == '-') && --depth == 0) return index;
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

    private static byte[] ComputeSchema(IrDocument ir, IReadOnlyList<CApiRow> rows)
    {
        byte[] typeManifest = LayoutSchema.Hash(ir, rows.Select(row => row.Entry));
        return Hash(Encode(writer =>
        {
            U32(writer, 2); Span(writer, "andromeda.ffxiv.native.schema"); Span(writer, typeManifest);
            foreach (CApiRow row in rows)
            {
                Span(writer, row.Entry.LogicalId); writer.Write(BindingId(row.Entry.LogicalId)); writer.Write(ContractHash(row.Entry));
                writer.Write((byte)ResultKind(row)); writer.Write((byte)(row.Callback ? CallbackFlag : 0)); writer.Write((byte)row.Entry.Arguments.Count);
                for (int index = 0; index < row.Entry.Arguments.Count; index++) { FrozenValue value = row.Entry.Arguments[index]; writer.Write((byte)ArgumentKind(row, index)); writer.Write((byte)(value.Width ?? 0)); }
                writer.Write((byte)ResultKind(row)); writer.Write((byte)(row.Entry.Result.Width ?? 0));
                writer.Write((byte)(row.Callback ? CallbackReason : 0));
            }
        }));
    }

    private static byte[] Encode(Action<BinaryWriter> action)
    {
        using var stream = new MemoryStream();
        using (var writer = new BinaryWriter(stream, Encoding.UTF8, leaveOpen: true)) action(writer);
        return stream.ToArray();
    }
    private static void Span(BinaryWriter writer, string value) { byte[] bytes = Encoding.UTF8.GetBytes(value); U32(writer, (uint)bytes.Length); writer.Write(bytes); }
    private static void Span(BinaryWriter writer, byte[] value) { U32(writer, (uint)value.Length); writer.Write(value); }
    private static void U32(BinaryWriter writer, uint value) => writer.Write(value);
    private static byte[] Hash(byte[] bytes) => SHA256.HashData(bytes);
    private static string Sha256(string path) => File.Exists(path) ? Convert.ToHexString(Hash(File.ReadAllBytes(path))).ToLowerInvariant() : "unknown";
    private static Dictionary<string, string> GeneratedOutputs(string apiRoot)
    {
        string[] files = Directory.EnumerateFiles(Path.Combine(apiRoot, "src", "c_api"), "*.rs", SearchOption.TopDirectoryOnly)
            .Concat(Directory.EnumerateFiles(Path.Combine(apiRoot, "include"), "andromeda_ffxiv_native*", SearchOption.TopDirectoryOnly))
            .OrderBy(path => path, StringComparer.Ordinal).ToArray();
        return files.ToDictionary(path => Path.GetRelativePath(apiRoot, path).Replace(Path.DirectorySeparatorChar, '/'), path => Sha256(path), StringComparer.Ordinal);
    }
    private static byte[] BindingId(string logicalId) => Hash(Encoding.UTF8.GetBytes(logicalId))[..16];
    private static string Hex(byte[] bytes) => Convert.ToHexString(bytes).ToLowerInvariant();

    private static string EmitRustRoot(IReadOnlyList<CApiRow> rows, IReadOnlyList<string> shards, byte[] schema)
    {
        var b = new StringBuilder("//! Generated FFXIV native transport facade.\n#![allow(dead_code, unsafe_op_in_unsafe_fn, non_snake_case)]\n\n");
        b.AppendLine("use andromeda_abi::{AnStatus, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_FOUND, AN_STATUS_NOT_READY, AN_STATUS_STALE, AN_STATUS_UNSUPPORTED, AN_STATUS_VERSION};");
        b.AppendLine("use andromeda_abi::native::{AnNativeBindingId, AnNativeBindingInfoV1, AnNativeHash, AnNativeValueV1};");
        b.AppendLine("use crate::native::support::{NativeExecutionContext, NativeProvider};");
        b.AppendLine("pub type Binding = AnNativeBindingId;"); b.AppendLine("pub type Value = AnNativeValueV1;"); b.AppendLine("pub type Info = AnNativeBindingInfoV1;");
        b.AppendLine($"pub const BINDING_COUNT: usize = {rows.Count};"); b.AppendLine("pub const VALUE_VOID: u32 = 0; pub const VALUE_U8: u32 = 1; pub const VALUE_I8: u32 = 2; pub const VALUE_U16: u32 = 3; pub const VALUE_I16: u32 = 4; pub const VALUE_U32: u32 = 5; pub const VALUE_I32: u32 = 6; pub const VALUE_U64: u32 = 7; pub const VALUE_I64: u32 = 8; pub const VALUE_F32: u32 = 9; pub const VALUE_F64: u32 = 10; pub const VALUE_ADDRESS: u32 = 11;");
        b.Append("pub const SCHEMA: AnNativeHash = AnNativeHash { bytes: ["); b.Append(string.Join(", ", schema.Select(value => $"0x{value:x2}"))); b.AppendLine("] };");
        b.AppendLine("fn value(kind: u32, bits: u64) -> Value { Value { kind, reserved: 0, bits } }");
        b.AppendLine("fn status(error: crate::native::support::CallError) -> AnStatus { match error { crate::native::support::CallError::UnsupportedPlatform => AN_STATUS_UNSUPPORTED, crate::native::support::CallError::Context(error) => context_status(error) } }");
         b.AppendLine("fn context_status(error: crate::native::support::ContextError) -> AnStatus { match error { crate::native::support::ContextError::StaleGeneration | crate::native::support::ContextError::IdentityChanged => AN_STATUS_STALE, crate::native::support::ContextError::InvalidVirtualObject | crate::native::support::ContextError::NullAddress => AN_STATUS_INVALID_ARGUMENT, crate::native::support::ContextError::Provider(crate::native::support::ProviderError::NotReady | crate::native::support::ProviderError::Unavailable) => AN_STATUS_NOT_READY, crate::native::support::ContextError::Binding(crate::native::support::BindingError::ProfileNotReady | crate::native::support::BindingError::MissingProfileEntry | crate::native::support::BindingError::MissingEntry) => AN_STATUS_NOT_READY, crate::native::support::ContextError::Binding(crate::native::support::BindingError::WrongRoute | crate::native::support::BindingError::ContractMismatch | crate::native::support::BindingError::ProfileMismatch) => AN_STATUS_VERSION, _ => AN_STATUS_FAULT } }");
         b.AppendLine("fn check(args: &[Value], index: usize, kind: u32, width: u32) -> core::result::Result<u64, AnStatus> { let Some(value) = args.get(index) else { return Err(AN_STATUS_INVALID_ARGUMENT); }; if value.reserved != 0 || value.kind != kind || (width < 64 && value.bits >> width != 0) { return Err(AN_STATUS_INVALID_ARGUMENT); } Ok(value.bits) }");
         b.AppendLine("fn check_bool(args: &[Value], index: usize) -> core::result::Result<u64, AnStatus> { let bits = check(args, index, VALUE_U8, 8)?; if bits > 1 { Err(AN_STATUS_INVALID_ARGUMENT) } else { Ok(bits) } }");
         b.AppendLine("fn bool_result(bits: u64) -> core::result::Result<Value, AnStatus> { if bits <= 1 { Ok(value(VALUE_U8, bits)) } else { Err(AN_STATUS_FAULT) } }");
        b.AppendLine("pub fn describe(binding: Binding) -> core::result::Result<Info, AnStatus> {");
        foreach (string shard in shards) b.AppendLine($"  if let Some((_, info)) = {shard}::metadata(binding) {{ return Ok(info); }}");
        b.AppendLine("  Err(AN_STATUS_NOT_FOUND)\n}");
        b.AppendLine("pub unsafe fn invoke<P: NativeProvider>(context: &NativeExecutionContext<'_, P>, binding: Binding, receiver: u64, args: &[Value]) -> core::result::Result<Value, AnStatus> {");
        foreach (string shard in shards) b.AppendLine($"  if let Some((index, _)) = {shard}::metadata(binding) {{ return match index {{ _ => {shard}::invoke(context, index, receiver, args) }}; }}");
        b.AppendLine("  Err(AN_STATUS_NOT_FOUND)\n}");
        foreach (string shard in shards) b.AppendLine($"mod {shard};");
        return b.ToString();
    }

    private static string EmitRustShard(IReadOnlyList<CApiRow> rows, int offset)
    {
        var b = new StringBuilder("use super::*;\n\n");
        b.AppendLine("pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> { match binding.bytes {");
        foreach ((CApiRow row, int local) in rows.Select((row, index) => (row, index)))
            b.AppendLine($"  [{string.Join(", ", BindingId(row.Entry.LogicalId).Select(value => $"0x{value:x2}"))}] => Some(({offset + local}, Info {{ header: andromeda_abi::AnHeader {{ struct_size: core::mem::size_of::<Info>() as u32, major: andromeda_abi::ABI_MAJOR, minor: andromeda_abi::ABI_MINOR }}, binding, wire_contract: AnNativeHash {{ bytes: [{string.Join(", ", ContractHash(row.Entry).Select(value => $"0x{value:x2}"))}] }}, argument_count: {row.Entry.Arguments.Count}, result_kind: {ResultKind(row)}, flags: {(row.Callback ? CallbackFlag : 0)}, reason: {(row.Callback ? CallbackReason : 0)}, marshal_status: {(row.Callback ? "AN_STATUS_UNSUPPORTED" : "andromeda_abi::AN_OK")}, reserved: 0 }})),");
        b.AppendLine("  _ => None, } }\n");
        b.AppendLine("pub(super) unsafe fn invoke<P: NativeProvider>(context: &NativeExecutionContext<'_, P>, index: usize, receiver: u64, args: &[Value]) -> core::result::Result<Value, AnStatus> { match index {");
        foreach ((CApiRow row, int local) in rows.Select((row, index) => (row, index)))
            b.AppendLine($"  {offset + local} => {EmitCase(row)},");
        b.AppendLine("  _ => Err(AN_STATUS_NOT_FOUND), } }");
        return b.ToString();
    }

    private static string EmitCase(CApiRow row)
    {
        if (row.Callback) return "Err(AN_STATUS_UNSUPPORTED)";
        var member = row.Member;
        var types = row.Types;
        if (row.Wrapper is null || row.Wrapper.Parameters.Count != member.Parameters.Count)
            return "Err(AN_STATUS_FAULT)";
        var args = new List<string>();
        for (int index = 0; index < member.Parameters.Count; index++)
        {
            ParameterRecord parameter = member.Parameters[index];
            FrozenValue wire = row.Entry.Arguments[index];
            string raw = IsBooleanInput(parameter) ? $"check_bool(args, {index})?" : $"check(args, {index}, {ArgumentKind(row, index)}, {(wire.Width ?? 64)})?";
            args.Add(ConvertArgument(raw, row.Wrapper.Parameters[index], parameter.Type, types));
        }
        string call = row.Entry.BindingKind == "static-address"
            ? $"Ok({row.Owner.RustPath}::{row.Method}(context).map_err(context_status)?.map_or(value(VALUE_ADDRESS, 0), |address| value(VALUE_ADDRESS, address.address())))"
            : $"{row.Owner.RustPath}::{row.Method}({(row.Member.IsStatic ? "" : $"receiver as *mut {row.Owner.RustPath}, ")}context{(args.Count == 0 ? "" : ", " + string.Join(", ", args))})";
        string result = ResultExpression(row, call, types);
        string count = row.Entry.Arguments.Count.ToString(CultureInfo.InvariantCulture);
        string precheck = $"if args.len() != {count} {{ return Err(AN_STATUS_INVALID_ARGUMENT); }}";
        return $"{{ {precheck} {result} }}";
    }

    private static string ResultExpression(CApiRow row, string call, Dictionary<string, RustTypeInfo> types)
    {
        if (row.Entry.BindingKind == "static-address") return call;
        string resultType = row.Wrapper?.ReturnType ?? "";
        if (resultType == "()") return $"{call}.map(|_| value(VALUE_VOID, 0)).map_err(status)";
        if (IsBooleanSource(row.Member.ReturnType.Length == 0 ? row.Member.Type : row.Member.ReturnType, row.Member.TypeShape))
            return $"{call}.map(|result| result as u64).map_err(status).and_then(bool_result)";
        return $"{call}.map(|result| {ConvertResult("result", resultType, row.Entry.Result, types)}).map_err(status)";
    }

    private static string ConvertArgument(string raw, string rustType, string sourceType, Dictionary<string, RustTypeInfo> types)
    {
        if (rustType.StartsWith("*mut ", StringComparison.Ordinal) || rustType.StartsWith("*const ", StringComparison.Ordinal)) return $"({raw}) as {rustType}";
        if (rustType == "f32") return $"f32::from_bits(({raw}) as u32)";
        if (rustType == "f64") return $"f64::from_bits({raw})";
        if (types.Values.FirstOrDefault(info => info.RustPath == rustType)?.Record.Kind == "enum") return $"{rustType}(({raw}) as _)";
        return $"({raw}) as {rustType}";
    }

    private static string ConvertResult(string name, string rustType, FrozenValue wire, Dictionary<string, RustTypeInfo> types)
    {
        if (rustType == "f32") return $"value(VALUE_F32, {name}.to_bits() as u64)";
        if (rustType == "f64") return $"value(VALUE_F64, {name}.to_bits())";
        if (rustType.StartsWith("*", StringComparison.Ordinal)) return $"value(VALUE_ADDRESS, {name} as u64)";
        if (rustType == "()") return "value(VALUE_VOID, 0)";
        if (types.Values.FirstOrDefault(info => info.RustPath == rustType)?.Record.Kind == "enum") return $"value({ResultKind(wire, rustType, types)}, {name}.0 as u64)";
        return $"value({ResultKind(wire, rustType, types)}, {name} as u64)";
    }

    private static bool TryRustParameter(ParameterRecord parameter, Dictionary<string, RustTypeInfo> types, out string result, out string reason)
    {
        if (!RustLowering.TryQualifiedType(parameter.Type, parameter.TypeShape, types, null, false, out string lowered, out reason)) { result = ""; return false; }
        result = parameter.RefKind is "in" or "In" ? "*const " + lowered : parameter.RefKind is "ref" or "Ref" or "out" or "Out" ? "*mut " + lowered : lowered;
        return true;
    }
    private static string RustResultType(MemberRecord member, Dictionary<string, RustTypeInfo> types)
        => RustLowering.TryQualifiedType(string.IsNullOrWhiteSpace(member.ReturnType) ? member.Type : member.ReturnType, member.TypeShape, types, null, true, out string result, out _) ? result : "";

    private static string EmitHeaderRoot(IReadOnlyList<string> shards, byte[] schema, int count)
    {
        var b = new StringBuilder("#ifndef ANDROMEDA_FFXIV_NATIVE_H\n#define ANDROMEDA_FFXIV_NATIVE_H\n#include <andromeda_native.h>\n#include <string.h>\n#ifdef __cplusplus\nextern \"C\" {\n#endif\n\n");
        b.AppendLine("typedef AnNativeAddress AnFfxivAddress;");
        b.AppendLine($"#define ANDROMEDA_FFXIV_BINDING_COUNT {count}u");
        b.AppendLine("/* Pass this client-compiled schema to open; do not echo the host's schema. */");
        b.AppendLine("static const AnNativeHash ANDROMEDA_FFXIV_SCHEMA = {{ " + string.Join(", ", schema.Select(value => $"0x{value:x2}")) + " }};");
        b.AppendLine("static inline AnNativeValueV1 andromeda_ffxiv_pack_u8(uint8_t value) { AnNativeValueV1 result = { 1u, 0u, value }; return result; }");
        b.AppendLine("static inline AnNativeValueV1 andromeda_ffxiv_pack_i8(int8_t value) { AnNativeValueV1 result = { 2u, 0u, (uint8_t)value }; return result; }");
        b.AppendLine("static inline AnNativeValueV1 andromeda_ffxiv_pack_u16(uint16_t value) { AnNativeValueV1 result = { 3u, 0u, value }; return result; }");
        b.AppendLine("static inline AnNativeValueV1 andromeda_ffxiv_pack_i16(int16_t value) { AnNativeValueV1 result = { 4u, 0u, (uint16_t)value }; return result; }");
        b.AppendLine("static inline AnNativeValueV1 andromeda_ffxiv_pack_u32(uint32_t value) { AnNativeValueV1 result = { 5u, 0u, value }; return result; }");
        b.AppendLine("static inline AnNativeValueV1 andromeda_ffxiv_pack_i32(int32_t value) { AnNativeValueV1 result = { 6u, 0u, (uint32_t)value }; return result; }");
        b.AppendLine("static inline AnNativeValueV1 andromeda_ffxiv_pack_u64(uint64_t value) { AnNativeValueV1 result = { 7u, 0u, value }; return result; }");
        b.AppendLine("static inline AnNativeValueV1 andromeda_ffxiv_pack_i64(int64_t value) { AnNativeValueV1 result = { 8u, 0u, (uint64_t)value }; return result; }");
        b.AppendLine("static inline AnNativeValueV1 andromeda_ffxiv_pack_address(uint64_t value) { AnNativeValueV1 result = { 11u, 0u, value }; return result; }");
        b.AppendLine("static inline AnNativeValueV1 andromeda_ffxiv_pack_f32(float value) { uint32_t bits; memcpy(&bits, &value, sizeof(bits)); AnNativeValueV1 result = { 9u, 0u, bits }; return result; }");
        b.AppendLine("static inline AnNativeValueV1 andromeda_ffxiv_pack_f64(double value) { uint64_t bits; memcpy(&bits, &value, sizeof(bits)); AnNativeValueV1 result = { 10u, 0u, bits }; return result; }");
        foreach (string shard in shards) b.AppendLine($"#include \"andromeda_ffxiv_native_{shard[9..]}.h\"");
        b.AppendLine("#ifdef __cplusplus\n}\n#endif\n#endif\n");
        return b.ToString();
    }

    private static string EmitHeaderShard(IReadOnlyList<CApiRow> rows, string shard)
    {
        var b = new StringBuilder($"#ifndef ANDROMEDA_FFXIV_NATIVE_{shard}_H\n#define ANDROMEDA_FFXIV_NATIVE_{shard}_H\n#include <andromeda_native.h>\n#include <string.h>\n#ifdef __cplusplus\nextern \"C\" {{\n#endif\n\n");
        foreach (CApiRow row in rows.Where(row => !row.Callback))
        {
            var parameters = new List<string> { "const AnNativeApiV1 *api", "void *session", "uint64_t interface_token", "AnNativeContext context", "AnNativeAddress receiver" };
            for (int index = 0; index < row.Entry.Arguments.Count; index++) parameters.Add(CType(row.Entry.Arguments[index], row.Member, index, row.Types) + " arg" + index);
            parameters.Add("AnNativeValueV1 *out_result");
            b.AppendLine($"static inline AnStatus {row.Function}({string.Join(", ", parameters)}) {{");
            if (row.Entry.Arguments.Count == 0) b.AppendLine("    const AnNativeValueV1 *arguments = NULL;");
            else
            {
                b.AppendLine($"    AnNativeValueV1 arguments[{row.Entry.Arguments.Count}];");
                for (int index = 0; index < row.Entry.Arguments.Count; index++) b.AppendLine($"    arguments[{index}] = andromeda_ffxiv_pack_{KindName(row.Entry.Arguments[index], row.Member, index, row.Types)}(arg{index});");
            }
            b.AppendLine($"    const AnNativeBindingId binding = {{ {{ {string.Join(", ", BindingId(row.Entry.LogicalId).Select(value => $"0x{value:x2}"))} }} }};");
            b.AppendLine($"    const AnNativeHash contract = {{ {{ {string.Join(", ", ContractHash(row.Entry).Select(value => $"0x{value:x2}"))} }} }};");
            b.AppendLine($"    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, {row.Entry.Arguments.Count}, out_result);");
            b.AppendLine("}\n");
        }
        b.AppendLine($"#ifdef __cplusplus\n}}\n#endif\n#endif\n");
        return b.ToString();
    }

    private static string CType(FrozenValue value, MemberRecord member, int index, Dictionary<string, RustTypeInfo> types)
    {
        string? actual = index < member.Parameters.Count && TryRustParameter(member.Parameters[index], types, out string lowered, out _) ? lowered : null;
        if (value.Kind == "pointer") return "AnNativeAddress";
        if (value.Kind == "float") return value.Width == 32 ? "float" : "double";
        bool signed = IsSigned(actual ?? "", types);
        return value.Width switch { 8 => signed ? "int8_t" : "uint8_t", 16 => signed ? "int16_t" : "uint16_t", 32 => signed ? "int32_t" : "uint32_t", _ => signed ? "int64_t" : "uint64_t" };
    }
    private static string KindName(FrozenValue value, MemberRecord member, int index, Dictionary<string, RustTypeInfo> types)
    {
        string actual = index < member.Parameters.Count && TryRustParameter(member.Parameters[index], types, out string lowered, out _) ? lowered : "";
        bool signed = IsSigned(actual, types);
        return value.Kind switch { "pointer" => "address", "float" when value.Width == 32 => "f32", "float" => "f64", "integer" when value.Width == 8 => signed ? "i8" : "u8", "integer" when value.Width == 16 => signed ? "i16" : "u16", "integer" when value.Width == 32 => signed ? "i32" : "u32", "integer" => signed ? "i64" : "u64", _ => "address" };
    }
    private static int ArgumentKind(CApiRow row, int index) => Kind(row.Entry.Arguments[index], index < row.Member.Parameters.Count && TryRustParameter(row.Member.Parameters[index], row.Types, out string actual, out _) ? actual : "", row.Types);
    private static int ResultKind(CApiRow row) => Kind(row.Entry.Result, RustResultType(row.Member, row.Types), row.Types);
    private static int ResultKind(FrozenValue value, string rustType, Dictionary<string, RustTypeInfo> types) => Kind(value, rustType, types);
    private static int Kind(FrozenValue value, string rustType, Dictionary<string, RustTypeInfo> types)
    {
        if (value.Kind == "integer" && value.Width is not (8 or 16 or 32 or 64) || value.Kind == "float" && value.Width is not (32 or 64) || value.Kind == "pointer" && value.Width is not 8 || value.Kind == "void" && value.Width is not null)
            throw new InvalidOperationException("unsupported wire width: " + value.Kind + "/" + value.Width);
        bool signed = IsSigned(rustType, types);
        return value.Kind switch { "void" => ValueVoid, "pointer" => ValueAddress, "float" when value.Width == 32 => ValueF32, "float" => ValueF64, "integer" when value.Width == 8 => signed ? ValueI8 : ValueU8, "integer" when value.Width == 16 => signed ? ValueI16 : ValueU16, "integer" when value.Width == 32 => signed ? ValueI32 : ValueU32, "integer" => signed ? ValueI64 : ValueU64, _ => throw new InvalidOperationException("unsupported wire value kind: " + value.Kind) };
    }
    private static bool IsSigned(string rustType, Dictionary<string, RustTypeInfo> types)
    {
        if (rustType is "i8" or "i16" or "i32" or "i64" or "isize") return true;
        RustTypeInfo? info = types.Values.FirstOrDefault(candidate => candidate.RustPath == rustType);
        if (info?.Record.Kind == "enum") return RustLowering.Primitive(info.Record.EnumUnderlyingType) is "i8" or "i16" or "i32" or "i64";
        return false;
    }

    private static bool IsBooleanSource(string sourceType, string typeShape)
        => !IsPointerShape(typeShape, sourceType) && sourceType.Replace("global::", "", StringComparison.Ordinal) is "bool" or "System.Boolean";

    private static bool IsBooleanPointee(string sourceType)
        => sourceType.Trim().TrimEnd('*').Replace("global::", "", StringComparison.Ordinal) is "bool" or "System.Boolean";

    private static bool IsPointerShape(string typeShape, string sourceType)
        => typeShape.StartsWith("pointer(", StringComparison.Ordinal) || sourceType.TrimEnd().EndsWith("*", StringComparison.Ordinal);

    private static bool IsBooleanInput(ParameterRecord parameter)
        => IsByValue(parameter.RefKind) && IsBooleanSource(parameter.Type, parameter.TypeShape);

    private static bool IsByValue(string refKind)
        => string.Equals(refKind, "none", StringComparison.OrdinalIgnoreCase);

    private static RustTypeInfo? SourceTypeInfo(string sourceType, Dictionary<string, RustTypeInfo> types)
    {
        string normalized = sourceType.Replace("global::", "", StringComparison.Ordinal);
        return types.Values.FirstOrDefault(info =>
            info.Record.Signature.Replace("global::", "", StringComparison.Ordinal).Equals(normalized, StringComparison.Ordinal));
    }

    private static bool IsEnumSource(string sourceType, string typeShape, Dictionary<string, RustTypeInfo> types)
        => !IsPointerShape(typeShape, sourceType) && SourceTypeInfo(sourceType, types)?.Record.Kind == "enum";

    private static CApiSemanticValue SemanticValue(
        FrozenValue wire,
        string sourceType,
        string typeShape,
        string refKind,
        string rustType,
        Dictionary<string, RustTypeInfo> types)
    {
        bool pointer = wire.Kind == "pointer" || IsPointerShape(typeShape, sourceType) || !IsByValue(refKind);
        RustTypeInfo? enumInfo = SourceTypeInfo(sourceType.TrimEnd('*').Trim(), types);
        bool enumSource = enumInfo?.Record.Kind == "enum";
        bool boolSource = IsBooleanPointee(sourceType);
        string semanticKind = pointer
            ? boolSource ? "bool-address" : enumSource ? "enum-address" : "address"
            : boolSource ? "bool-value" : enumSource ? "enum-value" : wire.Kind;
        int? enumWidth = enumSource ? UnderlyingWidth(RustLowering.Primitive(enumInfo!.Record.EnumUnderlyingType) ?? "") : null;
        return new CApiSemanticValue
        {
            SourceType = sourceType,
            SourceShape = typeShape,
            RefKind = refKind,
            RustType = rustType,
            WireKind = wire.Kind,
            WireWidth = wire.Width,
            SemanticKind = semanticKind,
            ByValue = !pointer,
            EnumUnderlyingWidth = enumWidth,
            Validation = semanticKind switch
            {
                "bool-value" => "u8-0-or-1",
                "enum-value" => "underlying-width-only",
                "bool-address" => "address-not-bool-value",
                "enum-address" => "address-not-enum-value",
                _ => "wire-width-and-wrapper"
            }
        };
    }

    private static int? UnderlyingWidth(string rustType) => rustType switch
    {
        "i8" or "u8" => 8,
        "i16" or "u16" => 16,
        "i32" or "u32" => 32,
        "i64" or "u64" => 64,
        _ => null
    };

    private static void ValidateSemanticRow(CApiRow row)
    {
        for (int index = 0; index < row.Member.Parameters.Count; index++)
        {
            ParameterRecord parameter = row.Member.Parameters[index];
            ValidateSemanticValue(row.Entry.Arguments[index], parameter.Type, parameter.TypeShape, parameter.RefKind,
                TryRustParameter(parameter, row.Types, out string rustType, out string reason) ? rustType : throw new InvalidOperationException($"{row.Entry.LogicalId}:{parameter.Name}: {reason}"), row.Types, "argument");
        }
        string resultSource = string.IsNullOrWhiteSpace(row.Member.ReturnType) ? row.Member.Type : row.Member.ReturnType;
        ValidateSemanticValue(row.Entry.Result, resultSource, row.Member.TypeShape, "None", RustResultType(row.Member, row.Types), row.Types, "result");
    }

    private static void ValidateSemanticValue(FrozenValue wire, string sourceType, string typeShape, string refKind, string rustType,
        Dictionary<string, RustTypeInfo> types, string role)
    {
        CApiSemanticValue semantic = SemanticValue(wire, sourceType, typeShape, refKind, rustType, types);
        RustTypeInfo? enumInfo = SourceTypeInfo(sourceType.TrimEnd('*').Trim(), types);
        if (semantic.SemanticKind == "bool-value")
        {
            if (wire.Kind != "integer" || wire.Width != 8 || rustType != "u8")
                throw new InvalidOperationException($"{role} bool shape is not an exact u8 wrapper: {sourceType}/{rustType}/{wire.Kind}/{wire.Width}");
        }
        if (semantic.SemanticKind == "enum-value")
        {
            if (enumInfo is null || enumInfo.Record.EnumUnderlyingType.Length == 0 || wire.Kind != "integer" || wire.Width != semantic.EnumUnderlyingWidth)
                throw new InvalidOperationException($"{role} enum shape lacks evidenced underlying width: {sourceType}/{rustType}/{wire.Kind}/{wire.Width}");
            if (!rustType.Contains("::", StringComparison.Ordinal))
                throw new InvalidOperationException($"{role} enum was lowered as a permissive primitive: {sourceType}/{rustType}");
        }
        if (semantic.SemanticKind is "bool-address" or "enum-address" && wire.Kind != "pointer")
            throw new InvalidOperationException($"{role} address shape was mapped as a value: {sourceType}/{wire.Kind}");
    }

    private static CApiSemanticAudit BuildSemanticAudit(IReadOnlyList<CApiRow> rows)
    {
        var values = rows.SelectMany(row => row.Entry.Arguments.Select((value, index) => SemanticValue(value,
                row.Member.Parameters[index].Type, row.Member.Parameters[index].TypeShape, row.Member.Parameters[index].RefKind,
                TryRustParameter(row.Member.Parameters[index], row.Types, out string rust, out _) ? rust : "", row.Types))
            .Append(SemanticValue(row.Entry.Result, string.IsNullOrWhiteSpace(row.Member.ReturnType) ? row.Member.Type : row.Member.ReturnType,
                row.Member.TypeShape, "None", RustResultType(row.Member, row.Types), row.Types))).ToList();
        return new CApiSemanticAudit
        {
            RowsAudited = rows.Count,
            ValuesAudited = values.Count,
            BooleanInputValues = rows.SelectMany(row => row.Entry.Arguments.Select((value, index) => SemanticValue(value,
                row.Member.Parameters[index].Type, row.Member.Parameters[index].TypeShape, row.Member.Parameters[index].RefKind,
                TryRustParameter(row.Member.Parameters[index], row.Types, out string rust, out _) ? rust : "", row.Types))).Count(value => value.SemanticKind == "bool-value"),
            BooleanOutputValues = rows.Count(row => IsBooleanSource(string.IsNullOrWhiteSpace(row.Member.ReturnType) ? row.Member.Type : row.Member.ReturnType, row.Member.TypeShape)),
            BooleanAddressValues = values.Count(value => value.SemanticKind == "bool-address"),
            EnumValueValues = values.Count(value => value.SemanticKind == "enum-value"),
            EnumAddressValues = values.Count(value => value.SemanticKind == "enum-address"),
            UnknownBooleanShapes = values.Count(value => value.SemanticKind == "bool-value" && value.RustType != "u8"),
            UnknownEnumShapes = values.Count(value => value.SemanticKind == "enum-value" && value.EnumUnderlyingWidth is null),
            EnumValueEvidence = values.Any(value => value.SemanticKind == "enum-value") ? "present-and-width-checked" : "none-in-frozen-rows; source enum shapes remain guarded",
            Policy = "bool values are u8 and restricted to 0/1; bool* remains address; enum values use evidenced underlying width only; no valid-value whitelist"
        };
    }
    private static string CFunctionName(MemberRecord member, string logicalId) => "andromeda_ffxiv_" + CIdentifier(logicalId) + "_" + Repository.Sha(logicalId)[..10];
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
    private static string CIdentifier(string value) { var b = new StringBuilder(); foreach (char c in value) b.Append(char.IsLetterOrDigit(c) ? char.ToLowerInvariant(c) : '_'); return b.ToString().Trim('_'); }

    private static int NativeRootIndex(string[] parts)
    {
        int owner = Array.FindIndex(parts, part => part.Equals("FFXIVClientStructs", StringComparison.OrdinalIgnoreCase));
        if (owner < 0) return -1;
        int first = owner + 1;
        return first < parts.Length && parts[first].Equals("FFXIV", StringComparison.OrdinalIgnoreCase) ? first + 1 : first;
    }
    private static string Domain(TypeRecord type) { string[] parts = type.Namespace.Replace("global::", "", StringComparison.Ordinal).Replace("<global namespace>", "", StringComparison.Ordinal).Split('.', StringSplitOptions.RemoveEmptyEntries); int root = NativeRootIndex(parts); string value = root >= 0 && root < parts.Length ? RustFormatting.SnakeCase(parts[root]) : parts.FirstOrDefault() is string first ? RustFormatting.SnakeCase(first) : "interop"; return new[] { "client", "common", "component", "havok", "std", "interop", "sqex", "application", "shader" }.Contains(value, StringComparer.Ordinal) ? value : type.Classification == "runtime-support" ? "interop" : "client"; }
    private static string NamespacePath(TypeRecord type) { string ns = type.Namespace.Replace("global::", "", StringComparison.Ordinal).Replace("<global namespace>", "", StringComparison.Ordinal); string[] parts = ns.Split('.', StringSplitOptions.RemoveEmptyEntries); int root = NativeRootIndex(parts); var path = (root >= 0 && root + 1 < parts.Length ? parts[(root + 1)..] : root >= 0 ? Array.Empty<string>() : parts).Select(RustFormatting.SnakeCase).ToList(); if (type.ContainingType.Length != 0) { string prefix = ns.Length == 0 ? "" : ns + "."; string nested = type.ContainingType.StartsWith(prefix, StringComparison.Ordinal) ? type.ContainingType[prefix.Length..] : type.ContainingType; path.AddRange(nested.Split('.', StringSplitOptions.RemoveEmptyEntries).Select(part => RustFormatting.SnakeCase(part.Split('<')[0]) + "_members")); } return string.Join("::", path.Where(part => part.Length != 0)); }
    private static string TypeRustName(TypeRecord type) => RustName(type.Name) + (type.IsGenericInstance && type.GenericArguments.Count != 0 ? "__" + string.Join("__", type.GenericArguments.Select(argument => CIdentifier(argument))) : "");
    private static string RustName(string value)
    {
        string result = new(value.Select(character => char.IsLetterOrDigit(character) ? character : '_').ToArray());
        if (result.Length == 0) return "_";
        if (char.IsDigit(result[0])) result = "_" + result;
        return result;
    }
    private static void RegisterRoot(string apiRoot) { string path = Path.Combine(apiRoot, "src", "lib.rs"); if (!File.Exists(path)) return; string text = File.ReadAllText(path); if (!text.Split('\n').Any(line => line.Trim() == "pub mod c_api;")) File.WriteAllText(path, text.TrimEnd() + "\npub mod c_api;\n"); }
    private static readonly JsonSerializerOptions JsonOptions = new() { WriteIndented = true, PropertyNamingPolicy = JsonNamingPolicy.CamelCase, DefaultIgnoreCondition = JsonIgnoreCondition.Never };

    internal static void FormatRustFiles(string cApiRoot, string apiRoot)
    {
        string[] files = Directory.GetFiles(cApiRoot, "*.rs", SearchOption.TopDirectoryOnly);
        if (files.Length == 0) return;
        var process = new ProcessStartInfo("rustfmt") { WorkingDirectory = apiRoot, RedirectStandardOutput = true, RedirectStandardError = true, UseShellExecute = false };
        // Scratch outputs sit outside rust-toolchain.toml; retain this repository's
        // formatter and its nightly-only style settings there too.
        process.ArgumentList.Add("+nightly");
        process.ArgumentList.Add("--edition"); process.ArgumentList.Add("2024"); process.ArgumentList.Add("--config"); process.ArgumentList.Add("skip_children=true");
        string config = Path.Combine(Directory.GetCurrentDirectory(), "rustfmt.toml");
        if (File.Exists(config))
        {
            // Repository-relative exclusions do not apply to emitted shards,
            // and rustfmt cannot match paths outside their configuration root.
            string localConfig = Path.Combine(apiRoot, "rustfmt.generated.toml");
            File.WriteAllLines(localConfig, File.ReadLines(config).Where(line => !line.TrimStart().StartsWith("ignore =", StringComparison.Ordinal)));
            process.ArgumentList.Add("--config-path"); process.ArgumentList.Add(Path.GetFullPath(localConfig));
        }
        foreach (string file in files) process.ArgumentList.Add(Path.GetRelativePath(apiRoot, file));
        using Process? formatter = Process.Start(process);
        if (formatter is null) throw new InvalidOperationException("failed to start rustfmt for generated C API");
        string stdout = formatter.StandardOutput.ReadToEnd(); string stderr = formatter.StandardError.ReadToEnd(); formatter.WaitForExit();
        if (formatter.ExitCode != 0) throw new InvalidOperationException($"rustfmt failed ({formatter.ExitCode}): {stdout}{stderr}");
        foreach (string file in files) if (File.ReadLines(file).Count() > 2_000) throw new InvalidOperationException("generated C API shard exceeds 2,000 lines: " + file);
    }

    internal static void RunRegressionTests()
    {
        if (SplitTopLevel("callback: Option<unsafe extern \"win64\" fn(u8, u8) -> ()>, userdata: *mut core::ffi::c_void").Count != 2)
            throw new InvalidOperationException("callback arrow swallowed trailing wrapper argument");
        LayoutSchema.RunRegressionTests();
        ExpectFailure(() => Kind(new FrozenValue { Kind = "aggregate", Width = 8 }, "", new(StringComparer.Ordinal)), "unknown carrier");
        ExpectFailure(() => Kind(new FrozenValue { Kind = "integer", Width = 24 }, "", new(StringComparer.Ordinal)), "wrong integer width");
        ExpectFailure(() => Kind(new FrozenValue { Kind = "float", Width = 16 }, "", new(StringComparer.Ordinal)), "wrong float width");
        ExpectFailure(() => ContractHash(new FrozenBinding { CompiledContractHash = "00" }), "forged ABI hash");
        string left = CFunctionName(new MemberRecord(), "M:left");
        string right = CFunctionName(new MemberRecord(), "M:right");
        if (left == right) throw new InvalidOperationException("C API collision regression failed");
        var callback = new CApiRow(new FrozenBinding { LogicalId = "M:callback", BindingKind = "member", Callbacks = [new FrozenCallback()] }, new MemberRecord(), new RustTypeInfo { Record = new TypeRecord(), Domain = "client", ModulePath = "", Name = "Owner", RustPath = "crate::native::client::Owner", Classification = "native" }, "", "", true, "", new(StringComparer.Ordinal), null);
        if (!EmitCase(callback).Contains("AN_STATUS_UNSUPPORTED", StringComparison.Ordinal)) throw new InvalidOperationException("callback fail-closed regression failed");
        string statusSource = ContextStatusSource();
        if (!statusSource.Contains("MissingProfileEntry | crate::native::support::BindingError::MissingEntry => AN_STATUS_NOT_READY", StringComparison.Ordinal)) throw new InvalidOperationException("missing profile status regression failed");
        ExpectFailure(() => ValidateContextStatusSource(statusSource.Replace("MissingProfileEntry | crate::native::support::BindingError::MissingEntry => AN_STATUS_NOT_READY", "MissingProfileEntry | crate::native::support::BindingError::MissingEntry => AN_STATUS_NOT_FOUND", StringComparison.Ordinal)), "old missing profile status mutant");
        ExpectFailure(() => ValidateSemanticValue(new FrozenValue { Kind = "integer", Width = 8 }, "bool", "bool", "None", "u16", new(StringComparer.Ordinal), "bool input"), "permissive bool mapper mutant");
        var enumInfo = new RustTypeInfo
        {
            Record = new TypeRecord { Signature = "global::Regression.Mode", Kind = "enum", EnumUnderlyingType = "ushort" },
            Domain = "client",
            ModulePath = "regression",
            Name = "Mode",
            RustPath = "crate::native::Regression::Mode",
            Classification = "native"
        };
        var enumTypes = new Dictionary<string, RustTypeInfo>(StringComparer.Ordinal) { [enumInfo.Record.Signature] = enumInfo };
        ExpectFailure(() => ValidateSemanticValue(new FrozenValue { Kind = "integer", Width = 8 }, enumInfo.Record.Signature, enumInfo.Record.Signature, "None", enumInfo.RustPath, enumTypes, "enum input"), "enum width mapper mutant");
    }

    private static string ContextStatusSource()
        => "MissingProfileEntry | crate::native::support::BindingError::MissingEntry => AN_STATUS_NOT_READY";

    private static void ValidateContextStatusSource(string source)
    {
        if (!source.Contains(ContextStatusSource(), StringComparison.Ordinal)) throw new InvalidOperationException("known binding missing-profile status must be NOT_READY");
    }

    private static void ExpectFailure(Action action, string name)
    {
        try { action(); } catch (Exception) { return; }
        throw new InvalidOperationException(name + " regression failed");
    }

    private static byte[] ContractHash(FrozenBinding entry)
    {
        byte[] value = Convert.FromHexString(entry.CompiledContractHash);
        if (value.Length != 32) throw new InvalidOperationException("compiled contract hash must be exactly 32 bytes");
        return value;
    }

    internal sealed record WrapperSignature(IReadOnlyList<string> Parameters, string ReturnType, string ErrorType, bool HasReceiver);
    private sealed record CApiRow(FrozenBinding Entry, MemberRecord Member, RustTypeInfo Owner, string Method, string Marker, bool Callback, string Function, Dictionary<string, RustTypeInfo> Types, WrapperSignature? Wrapper);
}

internal sealed class CApiEmissionResult
{
    public CApiEmissionResult(int total, int supported, int unsupported, string schema, string inventory) { Total = total; Supported = supported; Unsupported = unsupported; Schema = schema; Inventory = inventory; }
    public int Total { get; }
    public int Supported { get; }
    public int Unsupported { get; }
    public string Schema { get; }
    public string Inventory { get; }
}

internal sealed class FrozenRoutingDocument { public string IrSha256 { get; init; } = ""; public int CallableCount { get; init; } public List<FrozenBinding> Entries { get; init; } = []; }
internal sealed class FrozenBinding
{
    public JsonElement? Layout { get; init; }
    public string LogicalId { get; init; } = "";
    public string BindingKind { get; init; } = "";
    public List<FrozenValue> Arguments { get; init; } = [];
    public FrozenValue Result { get; init; } = new();
    public List<FrozenCallback> Callbacks { get; init; } = [];
    public string CompiledContractHash { get; init; } = "";
}
internal sealed class FrozenValue { public string Kind { get; init; } = ""; public int? Width { get; init; } public int? Alignment { get; init; } }
internal sealed class FrozenCallback { public int Position { get; init; } }
internal sealed class CApiInventory
{
    public int SchemaVersion { get; init; }
    public string IrSha256 { get; init; } = "";
    public string FrozenRoutingSha256 { get; init; } = "";
    public int FrozenCount { get; init; }
    public int SupportedCount { get; init; }
    public int UnsupportedCount { get; init; }
    public string SchemaHex { get; init; } = "";
    public string LayoutManifestSha256 { get; init; } = "";
    public Dictionary<string, string> Outputs { get; init; } = new(StringComparer.Ordinal);
    public List<CApiInventoryRow> Rows { get; init; } = [];
    public CApiSemanticAudit SemanticAudit { get; init; } = new();
}
internal sealed class CApiInventoryRow
{
    public int Index { get; init; }
    public string LogicalId { get; init; } = "";
    public string BindingId { get; init; } = "";
    public string? RustOwner { get; init; }
    public string? RustWrapper { get; init; }
    public string? CFunction { get; init; }
    public string Status { get; init; } = "";
    public string Reason { get; init; } = "";
    public List<CApiSemanticValue> Arguments { get; init; } = [];
    public CApiSemanticValue Result { get; init; } = new();
}

internal sealed class CApiSemanticValue
{
    public string SourceType { get; init; } = "";
    public string SourceShape { get; init; } = "";
    public string RefKind { get; init; } = "";
    public string RustType { get; init; } = "";
    public string WireKind { get; init; } = "";
    public int? WireWidth { get; init; }
    public string SemanticKind { get; init; } = "";
    public bool ByValue { get; init; }
    public int? EnumUnderlyingWidth { get; init; }
    public string Validation { get; init; } = "";
}

internal sealed class CApiSemanticAudit
{
    public int RowsAudited { get; init; }
    public int ValuesAudited { get; init; }
    public int BooleanInputValues { get; init; }
    public int BooleanOutputValues { get; init; }
    public int BooleanAddressValues { get; init; }
    public int EnumValueValues { get; init; }
    public int EnumAddressValues { get; init; }
    public int UnknownBooleanShapes { get; init; }
    public int UnknownEnumShapes { get; init; }
    public string EnumValueEvidence { get; init; } = "";
    public string Policy { get; init; } = "";
}
