using System.Globalization;
using System.Security.Cryptography;
using System.Text;

namespace Andromeda.FfxivApiGen;

/// <summary>
/// Narrow consumer for <see cref="NativeHelperBody"/>.  It emits typed byte
/// view and raw-receiver functions only; it is intentionally not a C# or
/// arbitrary AST-to-Rust translator.
/// </summary>
public sealed class SemanticHelperEmitter
{
    private readonly SemanticHelperEmissionContext context;

    public SemanticHelperEmitter(SemanticHelperEmissionContext context) => this.context = context;

    public bool TryEmit(MemberRecord member, NativeHelperBody body, out string code, out string reason)
        => TryEmit(member, body, context, out code, out reason);

    public static bool TryEmit(MemberRecord member, NativeHelperBody body, SemanticHelperEmissionContext context, out string code, out string reason)
    {
        code = "";
        reason = "";
        if (member is null || body is null) { reason = "member and semantic body are required"; return false; }
        if (!string.Equals(member.Id, body.MemberId, StringComparison.Ordinal)) { reason = "semantic body member id does not match the member record"; return false; }
        if (member.BodySha256.Length == 0 || body.BodySha256.Length == 0 || !string.Equals(member.BodySha256, body.BodySha256, StringComparison.Ordinal))
        {
            reason = "semantic body hash does not match the exact member body hash";
            return false;
        }
        if (!string.Equals(body.Status, "supported", StringComparison.Ordinal))
        {
            reason = "semantic body is pending: " + (body.UnsupportedReason.Length == 0 ? "unsupported body" : body.UnsupportedReason);
            return false;
        }
        if (body.Nodes.Count == 0) { reason = "supported semantic body has no nodes"; return false; }
        try
        {
            var renderer = new Renderer(member, body, context);
            code = renderer.Render();
            return true;
        }
        catch (EmissionFailure failure)
        {
            reason = failure.Message;
            code = "";
            return false;
        }
        catch (InvalidOperationException failure)
        {
            reason = failure.Message;
            code = "";
            return false;
        }
    }

    public static bool TryEmit(MemberRecord member, NativeHelperBody body, IReadOnlyDictionary<string, NativeFieldMetadata> fields, IReadOnlyDictionary<string, NativeMethodMetadata> methods, Func<string, string?> lowerType, string ownerRustType, out string code, out string reason)
        => TryEmit(member, body, new SemanticHelperEmissionContext { OwnerRustType = ownerRustType, Fields = fields, Methods = methods, LowerType = lowerType }, out code, out reason);

    private sealed class Renderer
    {
        private readonly MemberRecord member;
        private readonly NativeHelperBody body;
        private readonly SemanticHelperEmissionContext context;
        private readonly Dictionary<string, NativeHelperNode> nodes;
        private readonly string helperId;
        private string readBytes = "";
        private string writeBytes = "";
        private string receiver = "";

        public Renderer(MemberRecord member, NativeHelperBody body, SemanticHelperEmissionContext context)
        {
            this.member = member;
            this.body = body;
            this.context = context;
            nodes = body.Nodes.ToDictionary(static node => node.NodeId, StringComparer.Ordinal);
            helperId = "__andromeda_helper_" + ShortId(member.Id);
        }

        public string Render()
        {
            NativeMethodMetadata? ownMethod = context.Methods.GetValueOrDefault(member.Id);
            string returnType = context.Lower(member.ReturnType, ownMethod?.ReturnType);
            bool setter = member.MethodKind == "PropertySet" || member.Name.StartsWith("set_", StringComparison.Ordinal) || returnType == "()";
            string baseName = RustFormatting.SnakeCase(member.Name.StartsWith("get_", StringComparison.Ordinal) || member.Name.StartsWith("set_", StringComparison.Ordinal) ? member.Name[4..] : member.Name);
            if (!string.IsNullOrWhiteSpace(ownMethod?.RustName)) baseName = ownMethod.RustName;
            string safeName = baseName + "_from_bytes";
            string rawName = baseName + "_raw";
            var parameters = member.Parameters.Select(parameter => Parameter(parameter)).ToList();
            bool needsRawOnly = body.Nodes.Any(node => node.Kind == "pointer-address" || node.Kind == "direct-call" && (!context.Methods.TryGetValue(node.MethodId, out NativeMethodMetadata? method) || method.SafePath.Length == 0));
            var output = new StringBuilder();
            output.AppendLine("// semantic-helper: exact Roslyn operation consumer");
            output.AppendLine("// receiver is a copied byte view or an explicitly unsafe raw address; no Rust reference is fabricated.");
            output.AppendLine($"#[inline] fn {helperId}_read<T: Copy>(bytes: &[u8], offset: usize) -> core::option::Option<T> {{");
            output.AppendLine("  let end = offset.checked_add(core::mem::size_of::<T>())?;");
            output.AppendLine("  if end > bytes.len() { return None; }");
            output.AppendLine("  Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().add(offset).cast::<T>()) })");
            output.AppendLine("}");
            output.AppendLine($"#[inline] fn {helperId}_write<T: Copy>(bytes: &mut [u8], offset: usize, value: T) -> bool {{");
            output.AppendLine("  let Some(end) = offset.checked_add(core::mem::size_of::<T>()) else { return false; };");
            output.AppendLine("  if end > bytes.len() { return false; }");
            output.AppendLine("  unsafe { core::ptr::write_unaligned(bytes.as_mut_ptr().add(offset).cast::<T>(), value); }");
            output.AppendLine("  true");
            output.AppendLine("}");
            output.AppendLine($"#[inline] unsafe fn {helperId}_read_raw<T: Copy>(receiver: *const u8, offset: usize) -> T {{ core::ptr::read_unaligned(receiver.add(offset).cast::<T>()) }}");
            output.AppendLine($"#[inline] unsafe fn {helperId}_write_raw<T: Copy>(receiver: *mut u8, offset: usize, value: T) {{ core::ptr::write_unaligned(receiver.add(offset).cast::<T>(), value); }}");

            if (!needsRawOnly)
            {
                output.AppendLine(RustFormatting.BoundaryMarker);
                output.AppendLine($"impl {context.OwnerRustType} {{");
                string safeReturn = setter ? "core::option::Option<()>" : $"core::option::Option<{returnType}>";
                output.AppendLine($"  pub fn {safeName}(bytes: {(setter ? "&mut [u8]" : "&[u8]")}{ParameterList(parameters)}) -> {safeReturn} {{");
                readBytes = "bytes"; writeBytes = "bytes"; receiver = "bytes.as_ptr()";
                output.Append(Indent(RenderBody("safe", setter, returnType), 4));
                output.AppendLine("  }");
                output.AppendLine("}");
            }

            output.AppendLine(RustFormatting.BoundaryMarker);
            output.AppendLine($"impl {context.OwnerRustType} {{");
            string rawReturn = setter ? "()" : returnType;
            string rawReceiver = setter ? "*mut u8" : "*const u8";
            output.AppendLine($"  pub unsafe fn {rawName}(receiver: {rawReceiver}{ParameterList(parameters)}) -> {rawReturn} {{");
            readBytes = ""; writeBytes = ""; receiver = "receiver";
            output.Append(Indent(RenderBody("raw", setter, returnType), 4));
            output.AppendLine("  }");
            output.AppendLine("}");
            return output.ToString();
        }

        private string RenderBody(string mode, bool setter, string returnType)
        {
            NativeHelperNode root = Root();
            if (root.Kind == "block")
            {
                var lines = new StringBuilder();
                foreach (string childId in root.Children)
                {
                    NativeHelperNode child = Node(childId);
                    if (child.Kind == "return") lines.AppendLine("return " + ReturnValue(child, mode) + ";");
                    else if (child.Kind == "expression-statement") lines.AppendLine(ExpressionStatement(child, mode) + ";");
                    else if (child.Kind is "assign" or "compound-Add" or "compound-Subtract" or "compound-Multiply" or "compound-Divide" or "compound-Remainder" or "compound-And" or "compound-Or" or "compound-ExclusiveOr") lines.AppendLine(AssignmentStatement(child, mode) + ";");
                    else throw Fail("unsupported statement node: " + child.Kind);
                }
                if (setter) lines.AppendLine(mode == "safe" ? "Some(())" : "()");
                return lines.ToString();
            }
            if (root.Kind == "return") return "return " + ReturnValue(root, mode) + ";\n";
            if (setter && root.Kind is "assign" or "compound-Add" or "compound-Subtract" or "compound-Multiply" or "compound-Divide" or "compound-Remainder" or "compound-And" or "compound-Or" or "compound-ExclusiveOr") return AssignmentStatement(root, mode) + (mode == "safe" ? ";\nSome(())\n" : ";\n");
            if (setter) throw Fail("setter body does not have a supported assignment statement");
            return (mode == "safe" ? "Some(" : "") + Expression(root, mode) + (mode == "safe" ? ")" : "") + "\n";
        }

        private string ReturnValue(NativeHelperNode node, string mode) => node.Children.Count == 1 ? Expression(Node(node.Children[0]), mode) : throw Fail("return node must have exactly one expression child");
        private string ExpressionStatement(NativeHelperNode node, string mode) => node.Children.Count == 1 ? Expression(Node(node.Children[0]), mode) : throw Fail("expression statement must have exactly one child");

        private string AssignmentStatement(NativeHelperNode node, string mode)
        {
            if (node.Children.Count != 2) throw Fail("assignment node must have target and value children");
            NativeHelperNode target = Node(node.Children[0]);
            string value = Expression(Node(node.Children[1]), mode);
            if (target.Kind != "field-read") throw Fail("only direct native field assignment has a reviewed byte-view lowering");
            NativeFieldMetadata field = Field(target.FieldId);
            if (node.Kind.StartsWith("compound-", StringComparison.Ordinal))
            {
                string operation = node.Kind[9..];
                value = Arithmetic(operation, ReadField(field, mode), value, node);
            }
            string write = WriteField(field, value, mode);
            return mode == "safe" ? $"if !({write}) {{ return None; }}" : write;
        }

        private string Expression(NativeHelperNode node, string mode)
        {
            switch (node.Kind)
            {
                case "field-read": return ReadField(Field(node.FieldId), mode);
                case "fixed-array-base": throw Fail("fixed-array base is only valid as a fixed-array-index child");
                case "fixed-array-index": return ArrayRead(node, mode);
                case "property-read": return PropertyRead(node, mode);
                case "parameter":
                    if (!member.Parameters.Any(parameter => parameter.Name == node.FieldId)) throw Fail("parameter node is not an exact member parameter");
                    return RustFormatting.SnakeCase(node.FieldId);
                case "this":
                    if (mode == "safe") throw Fail("implicit this cannot be used as a byte-view value");
                    return receiver;
                case "literal": return Literal(node.ConstantValue);
                case "default-literal": return Literal(node.ConstantValue);
                case "conditional": return Ternary(node, mode);
                case "conversion": return Conversion(node, mode);
                case "direct-call": return DirectCall(node, mode);
                case "pointer-address": return PointerAddress(node, mode);
                case "binary-Add": case "binary-Subtract": case "binary-Multiply": case "binary-Divide": case "binary-Remainder":
                case "binary-Equals": case "binary-NotEquals": case "binary-LessThan": case "binary-LessThanOrEqual": case "binary-GreaterThan": case "binary-GreaterThanOrEqual":
                case "binary-And": case "binary-Or": case "binary-ExclusiveOr": case "binary-LeftShift": case "binary-RightShift":
                    return Binary(node, mode);
                case "unary-Plus": case "unary-Minus": case "unary-Not": case "unary-BitwiseNegation": return Unary(node, mode);
                case "return": return ReturnValue(node, mode);
                case "expression-statement": return ExpressionStatement(node, mode);
                default: throw Fail("unsupported semantic node kind: " + node.Kind);
            }
        }

        private string ReadField(NativeFieldMetadata field, string mode)
        {
            string type = RequireType(field.RustType, field.SourceType);
            if (string.Equals(type, "bool", StringComparison.Ordinal) && !field.IsBoolean) throw Fail("boolean field lacks verified byte-storage metadata");
            string readType = field.IsBoolean ? "u8" : field.IsEnum ? RequireType(field.EnumRawType, field.EnumRawType) : type;
            string value = mode == "safe" ? $"{helperId}_read::<{readType}>({readBytes}, {field.Offset.ToString(CultureInfo.InvariantCulture)})?" : $"unsafe {{ {helperId}_read_raw::<{readType}>({receiver}, {field.Offset.ToString(CultureInfo.InvariantCulture)}) }}";
            if (field.IsBoolean) return $"({value} != 0)";
            if (field.IsEnum) return $"{RequireType(field.EnumFromRaw, type)}({value})";
            return value;
        }

        private string WriteField(NativeFieldMetadata field, string value, string mode)
        {
            string type = RequireType(field.RustType, field.SourceType);
            if (string.Equals(type, "bool", StringComparison.Ordinal) && !field.IsBoolean) throw Fail("boolean field lacks verified byte-storage metadata");
            string writeType = field.IsBoolean ? "u8" : field.IsEnum ? RequireType(field.EnumRawType, field.EnumRawType) : type;
            string rawValue = field.IsBoolean ? $"u8::from({value})" : field.IsEnum ? $"{value}.{RequireType(field.EnumRaw, "raw") }()" : value;
            return mode == "safe" ? $"{helperId}_write::<{writeType}>({writeBytes}, {field.Offset.ToString(CultureInfo.InvariantCulture)}, {rawValue})" : $"unsafe {{ {helperId}_write_raw::<{writeType}>({receiver}, {field.Offset.ToString(CultureInfo.InvariantCulture)}, {rawValue}) }}";
        }

        private string ArrayRead(NativeHelperNode node, string mode)
        {
            if (node.Children.Count != 2 || node.FixedArrayLength is not int length || node.FixedArrayIndex is not int index) throw Fail("fixed-array node lacks verified extent/index");
            NativeHelperNode baseNode = Node(node.Children[0]);
            if (baseNode.Kind != "fixed-array-base" || !context.Fields.TryGetValue(baseNode.FieldId, out NativeFieldMetadata? field)) throw Fail("fixed-array node is not bound to a native field");
            if (field.FixedLength != length || field.ElementSize <= 0) throw Fail("fixed-array extent/stride is not verified in metadata");
            string type = RequireType(field.ElementRustType, field.SourceType);
            int offset = checked(field.Offset + index * field.ElementSize);
            string readType = field.ElementIsBoolean ? "u8" : field.ElementIsEnum ? RequireType(field.ElementEnumRawType, field.ElementEnumRawType) : type;
            string value = mode == "safe" ? $"{helperId}_read::<{readType}>({readBytes}, {offset})?" : $"unsafe {{ {helperId}_read_raw::<{readType}>({receiver}, {offset}) }}";
            if (field.ElementIsBoolean) return $"({value} != 0)";
            if (field.ElementIsEnum) return $"{RequireType(field.ElementEnumFromRaw, type)}({value})";
            return value;
        }

        private string PropertyRead(NativeHelperNode node, string mode)
        {
            NativeMethodMetadata method = Method(node.MethodId);
            string path = mode == "safe" ? RequireType(method.SafePath, "safe property helper path") : RequireType(method.RawPath, "raw property helper path");
            string args = method.IsStatic ? "" : mode == "safe" ? readBytes : receiver;
            return mode == "safe" ? $"{path}({args})?" : $"unsafe {{ {path}({args}) }}";
        }

        private string DirectCall(NativeHelperNode node, string mode)
        {
            NativeMethodMetadata method = Method(node.MethodId);
            if (mode == "safe" && method.SafePath.Length == 0) throw Fail("direct native call requires an unsafe raw receiver; no safe provider path is declared");
            string path = mode == "safe" ? method.SafePath : method.RawPath;
            if (path.Length == 0) throw Fail("native call has no exact Rust method path");
            int start = !method.IsStatic && node.Children.Count != method.Parameters.Count ? 1 : 0;
            var args = node.Children.Skip(start).Select(child => Expression(Node(child), mode)).ToList();
            if (!method.IsStatic) args.Insert(0, mode == "safe" ? readBytes : receiver);
            string call = $"{path}({string.Join(", ", args)})";
            return mode == "safe" ? call + "?" : (method.IsUnsafe ? "unsafe { " + call + " }" : call);
        }

        private string PointerAddress(NativeHelperNode node, string mode)
        {
            if (mode == "safe") throw Fail("pointer-address cannot be returned from a safe copied byte view");
            NativeFieldMetadata field = Field(node.FieldId);
            string type = RequireType(field.RustType, field.SourceType);
            if (!type.Contains('*', StringComparison.Ordinal)) throw Fail("pointer-address target is not a pointer Rust type");
            return $"unsafe {{ {receiver}.add({field.Offset.ToString(CultureInfo.InvariantCulture)}) as {type} }}";
        }

        private string Ternary(NativeHelperNode node, string mode)
        {
            if (node.Children.Count != 3) throw Fail("conditional node must have condition and two branches");
            return $"if {Expression(Node(node.Children[0]), mode)} {{ {Expression(Node(node.Children[1]), mode)} }} else {{ {Expression(Node(node.Children[2]), mode)} }}";
        }

        private string Conversion(NativeHelperNode node, string mode)
        {
            if (node.Children.Count != 1) throw Fail("conversion node must have one operand");
            string target = context.Lower(node.Type, null);
            NativeTypeMetadata? targetInfo = context.Types.GetValueOrDefault(node.Type);
            NativeHelperNode operandNode = Node(node.Children[0]);
            string operand = Expression(operandNode, mode);
            if (targetInfo?.IsTransparentEnum == true) return $"{RequireType(targetInfo.FromRawPath, target)}({operand})";
            NativeTypeMetadata? sourceInfo = context.Types.GetValueOrDefault(operandNode.Type);
            if (sourceInfo?.IsTransparentEnum == true) return $"{operand}.{RequireType(sourceInfo.RawPath, "raw")}() as {target}";
            return $"({operand} as {target})";
        }

        private string Binary(NativeHelperNode node, string mode)
        {
            if (node.Children.Count != 2) throw Fail("binary node must have two operands");
            string left = Expression(Node(node.Children[0]), mode); string right = Expression(Node(node.Children[1]), mode);
            string op = node.Kind[7..];
            return Arithmetic(op, left, right, node);
        }

        private string Arithmetic(string op, string left, string right, NativeHelperNode node)
        {
            if (node.WrappingIntent == "checked" && op is "Add" or "Subtract" or "Multiply") return $"({left}.checked_{op.ToLowerInvariant()}({right}).expect(\"checked native helper arithmetic\"))";
            if (node.WrappingIntent == "native-default-wrapping" && IsInteger(node.Type) && op is "Add" or "Subtract" or "Multiply") return $"{left}.wrapping_{op.ToLowerInvariant()}({right})";
            string symbol = op switch { "Add" => "+", "Subtract" => "-", "Multiply" => "*", "Divide" => "/", "Remainder" => "%", "Equals" => "==", "NotEquals" => "!=", "LessThan" => "<", "LessThanOrEqual" => "<=", "GreaterThan" => ">", "GreaterThanOrEqual" => ">=", "And" => "&", "Or" => "|", "ExclusiveOr" => "^", "LeftShift" => "<<", "RightShift" => ">>", _ => throw Fail("unknown binary operation: " + op) };
            return $"({left} {symbol} {right})";
        }

        private string Unary(NativeHelperNode node, string mode)
        {
            if (node.Children.Count != 1) throw Fail("unary node must have one operand");
            string value = Expression(Node(node.Children[0]), mode);
            return node.Kind[6..] switch { "Plus" => $"(+{value})", "Minus" => $"(-{value})", "Not" => $"(!{value})", "BitwiseNegation" => $"(!{value})", _ => throw Fail("unknown unary operation: " + node.Kind) };
        }

        private string Literal(string value)
        {
            if (value.Length == 0 || value == "null") throw Fail("null or missing literal has no reviewed native lowering");
            if (value.StartsWith("global::", StringComparison.Ordinal) && value.Contains(':', StringComparison.Ordinal)) throw Fail("enum literal requires a transparent enum metadata mapping");
            if (value.Any(character => !(char.IsLetterOrDigit(character) || character is '.' or '-' or '+' or '_'))) throw Fail("literal contains characters outside the finite literal grammar");
            return value switch { "true" => "true", "false" => "false", _ => value };
        }

        private Parameter Parameter(ParameterRecord parameter)
        {
            string type = context.Lower(parameter.Type, null);
            return new Parameter(RustFormatting.SnakeCase(parameter.Name), type);
        }

        private string ParameterList(IReadOnlyList<Parameter> parameters) => parameters.Count == 0 ? "" : ", " + string.Join(", ", parameters.Select(parameter => parameter.Name + ": " + parameter.Type));
        private NativeHelperNode Root() => nodes.TryGetValue("0", out NativeHelperNode? root) ? root : throw Fail("semantic body has no root node 0");
        private NativeHelperNode Node(string id) => nodes.TryGetValue(id, out NativeHelperNode? node) ? node : throw Fail("semantic node child is missing: " + id);
        private NativeFieldMetadata Field(string id) => context.Fields.TryGetValue(id, out NativeFieldMetadata? field) ? field : throw Fail("semantic field id is not present in metadata: " + id);
        private NativeMethodMetadata Method(string id) => context.Methods.TryGetValue(id, out NativeMethodMetadata? method) ? method : throw Fail("semantic method id is not present in metadata: " + id);
        private string RequireType(string? value, string fallback) => string.IsNullOrWhiteSpace(value) ? throw Fail("missing Rust lowering for " + fallback) : value;
        private string Indent(string text, int spaces) => string.Join("\n", text.Split('\n').Where(static line => line.Length != 0).Select(line => new string(' ', spaces) + line)) + "\n";
        private static string ShortId(string value) => Convert.ToHexString(SHA256.HashData(Encoding.UTF8.GetBytes(value)))[..10].ToLowerInvariant();
        private static bool IsInteger(string value) => !value.Contains("f32", StringComparison.Ordinal) && !value.Contains("f64", StringComparison.Ordinal) && !value.Contains("bool", StringComparison.Ordinal);
        private static EmissionFailure Fail(string message) => new(message);
    }

    private sealed record Parameter(string Name, string Type);
    private sealed class EmissionFailure(string message) : Exception(message);
}

public sealed class SemanticHelperEmissionContext
{
    public string OwnerRustType { get; init; } = "NativeObject";
    public IReadOnlyDictionary<string, NativeFieldMetadata> Fields { get; init; } = new Dictionary<string, NativeFieldMetadata>(StringComparer.Ordinal);
    public IReadOnlyDictionary<string, NativeMethodMetadata> Methods { get; init; } = new Dictionary<string, NativeMethodMetadata>(StringComparer.Ordinal);
    public IReadOnlyDictionary<string, NativeTypeMetadata> Types { get; init; } = new Dictionary<string, NativeTypeMetadata>(StringComparer.Ordinal);
    public Func<string, string?>? LowerType { get; init; }

    internal string Lower(string sourceType, string? fallback)
    {
        string? lowered = LowerType?.Invoke(sourceType);
        if (!string.IsNullOrWhiteSpace(lowered)) return lowered;
        if (Types.TryGetValue(sourceType, out NativeTypeMetadata? nativeType) && nativeType.RustType.Length != 0) return nativeType.RustType;
        if (PrimitiveTypes.TryGetValue(sourceType, out string? primitive)) return primitive;
        return fallback ?? throw new InvalidOperationException("missing Rust lowering for " + sourceType);
    }

    private static readonly IReadOnlyDictionary<string, string> PrimitiveTypes = new Dictionary<string, string>(StringComparer.Ordinal)
    {
        ["void"] = "()", ["global::System.Void"] = "()", ["bool"] = "bool", ["global::System.Boolean"] = "bool", ["byte"] = "u8", ["global::System.Byte"] = "u8", ["sbyte"] = "i8", ["global::System.SByte"] = "i8",
        ["short"] = "i16", ["global::System.Int16"] = "i16", ["ushort"] = "u16", ["global::System.UInt16"] = "u16", ["int"] = "i32", ["global::System.Int32"] = "i32", ["uint"] = "u32", ["global::System.UInt32"] = "u32",
        ["long"] = "i64", ["global::System.Int64"] = "i64", ["ulong"] = "u64", ["global::System.UInt64"] = "u64", ["float"] = "f32", ["global::System.Single"] = "f32", ["double"] = "f64", ["global::System.Double"] = "f64", ["char"] = "u16", ["global::System.Char"] = "u16", ["nint"] = "isize", ["nuint"] = "usize", ["global::System.IntPtr"] = "isize", ["global::System.UIntPtr"] = "usize"
    };
}

public sealed class NativeFieldMetadata
{
    public string Id { get; init; } = "";
    public string SourceType { get; init; } = "";
    public string RustName { get; init; } = "";
    public string RustType { get; init; } = "";
    public int Offset { get; init; }
    public int Size { get; init; }
    public bool IsBoolean { get; init; }
    public bool IsEnum { get; init; }
    public string EnumRawType { get; init; } = "";
    public string EnumFromRaw { get; init; } = "from_raw";
    public string EnumRaw { get; init; } = "raw";
    public int FixedLength { get; init; }
    public int ElementSize { get; init; }
    public string ElementRustType { get; init; } = "";
    public bool ElementIsBoolean { get; init; }
    public bool ElementIsEnum { get; init; }
    public string ElementEnumRawType { get; init; } = "";
    public string ElementEnumFromRaw { get; init; } = "from_raw";
}

public sealed class NativeMethodMetadata
{
    public string Id { get; init; } = "";
    public string RustName { get; init; } = "";
    public string RawPath { get; init; } = "";
    public string SafePath { get; init; } = "";
    public string ReturnType { get; init; } = "";
    public bool IsStatic { get; init; }
    public bool IsUnsafe { get; init; } = true;
    public List<NativeParameterMetadata> Parameters { get; init; } = [];
}

public sealed class NativeParameterMetadata
{
    public string Name { get; init; } = "";
    public string RustType { get; init; } = "";
}

public sealed class NativeTypeMetadata
{
    public string SourceType { get; init; } = "";
    public string RustType { get; init; } = "";
    public bool IsTransparentEnum { get; init; }
    public string FromRawPath { get; init; } = "from_raw";
    public string RawPath { get; init; } = "raw";
}
