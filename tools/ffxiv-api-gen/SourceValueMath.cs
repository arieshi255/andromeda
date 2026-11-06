using System.Collections.Immutable;
using System.Globalization;
using System.Runtime.InteropServices;
using System.Text;
using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.CSharp.Syntax;
using Microsoft.CodeAnalysis.Operations;

namespace Andromeda.FfxivApiGen;

internal sealed record ValueMathField(string Name, int Offset, string Type = "float");
internal sealed record ValueMathType(string Id, string Display, int Size, List<ValueMathField> Fields);
internal sealed record ValueMathArgument(string Name, string Type);
internal sealed record ValueMathPlan(string Id, string Owner, string Name, string Result, List<ValueMathArgument> Arguments, string Body);

/// A bounded, source-bound value calculator, not a native object or pointer translator.
internal static class SourceValueMath
{
    private static readonly HashSet<string> Names = ["Vector2", "Vector3", "Vector4", "Quaternion", "Matrix2x2", "Matrix4x4", "AxisAlignedBounds", "SphereBounds", "OrientedBounds"];
    internal static object Verify(IrDocument ir, string clone, string reference)
    {
        ir.VerifiedValueMath.Clear();
        var types = ir.Types.Where(t => t.Origin == "source" && (t.Namespace == "FFXIVClientStructs.FFXIV.Common.Math" && Names.Contains(t.Name) ||
                t.Id == "T:FFXIVClientStructs.FFXIV.Client.Graphics.Ray"))
            .ToDictionary(t => t.Id, StringComparer.Ordinal);
        var members = ir.Members.Where(m => types.ContainsKey(m.ContainingTypeId)).ToDictionary(m => m.Id, StringComparer.Ordinal);
        var trees = new List<SyntaxTree>();
        foreach (var group in types.Values.GroupBy(t => t.SourcePath))
        {
            string root = Path.GetFullPath(clone) + Path.DirectorySeparatorChar;
            string path = Path.GetFullPath(Path.Combine(root, group.Key));
            if (!path.StartsWith(root, StringComparison.Ordinal)) throw new InvalidOperationException("value helper path escapes source root");
            byte[] bytes = File.ReadAllBytes(path);
            string hash = Convert.ToHexString(System.Security.Cryptography.SHA256.HashData(bytes)).ToLowerInvariant();
            if (group.Any(t => t.SourceSha256 != hash) || members.Values.Any(m => m.SourcePath == group.Key && m.SourceSha256 != hash))
                throw new InvalidOperationException("value helper source hash mismatch: " + group.Key);
            trees.Add(CSharpSyntaxTree.ParseText(Encoding.UTF8.GetString(bytes), path: group.Key));
        }
        trees.Add(CSharpSyntaxTree.ParseText("global using System; global using System.Runtime.InteropServices; global using FFXIVClientStructs.Attributes; global using FFXIVClientStructs.Interop.Generated; global using InteropGenerator.Runtime.Attributes;"));
        // Read the already-running generator's runtime metadata; do not fetch or
        // silently select another SDK when a historical reference pack is gone.
        var referenceFiles = Directory.GetFiles(Path.GetDirectoryName(typeof(object).Assembly.Location)!, "*.dll");
        string runtime = Path.Combine(Path.GetDirectoryName(Path.GetFullPath(reference))!, "Runtime.dll");
        string[] referencePaths = referenceFiles.Append(Path.GetFullPath(reference)).Concat(File.Exists(runtime) ? [runtime] : []).Distinct(StringComparer.Ordinal).ToArray();
        var references = referencePaths.Select(p => MetadataReference.CreateFromFile(p)).ToList();
        var compilation = CSharpCompilation.Create("ValueMathInspection", trees, references,
            new CSharpCompilationOptions(OutputKind.DynamicallyLinkedLibrary, allowUnsafe: true));
        var shapes = new Dictionary<string, ValueMathType>(StringComparer.Ordinal);
        var typesByDisplay = types.Values.ToDictionary(t => t.Signature, StringComparer.Ordinal);
        var building = new HashSet<string>(StringComparer.Ordinal);
        ValueMathType? Shape(TypeRecord type)
        {
            if (shapes.TryGetValue(type.Signature, out ValueMathType? existing)) return existing;
            if (!building.Add(type.Id)) return null;
            try
            {
                int? extent = type.EffectiveSize ?? type.DeclaredSize;
                if (type.Kind != "struct" || type.GenericArity != 0 || type.IsGenericInstance || type.LayoutKind != "explicit" || extent is not > 0 or > 256 ||
                    type.EffectiveSize is int measured && type.DeclaredSize is int declared && measured != declared) return null;
                var fields = members.Values.Where(m => m.ContainingTypeId == type.Id && m.Kind == "Field" && !m.IsStatic && (m.Type == "float" || typesByDisplay.ContainsKey(m.Type)))
                    .OrderBy(m => m.FieldOffset).ToList();
                if (fields.Count == 0 || fields.Any(m => m.TypeShape != m.Type || !m.FieldOffsetVerified || m.FieldOffset is not int offset ||
                    offset < 0 || offset > extent - 4 || m.SourcePath != type.SourcePath)) return null;
                INamedTypeSymbol? symbol = compilation.GetTypeByMetadataName(type.Id[2..]);
                if (symbol?.TypeKind != TypeKind.Struct || symbol.IsRefLikeType) return null;
                var declaredFields = symbol.GetMembers().OfType<IFieldSymbol>().Where(f => !f.IsStatic && (f.Type.SpecialType == SpecialType.System_Single || typesByDisplay.ContainsKey(Display(f.Type)))).ToList();
                if (declaredFields.Count != fields.Count || fields.Any(f => !declaredFields.Any(s => s.Name == f.Name &&
                    Display(s.Type) == f.Type &&
                    s.Locations.FirstOrDefault()?.GetLineSpan().StartLinePosition.Line + 1 == f.SourceLine &&
                    s.GetAttributes().Any(a => a.AttributeClass?.ToDisplayString() == "System.Runtime.InteropServices.FieldOffsetAttribute" &&
                        a.ConstructorArguments.Length == 1 && a.ConstructorArguments[0].Value is int offset && offset == f.FieldOffset))) ||
                    !symbol.GetAttributes().Any(a => a.AttributeClass?.ToDisplayString() == "System.Runtime.InteropServices.StructLayoutAttribute" &&
                        a.ConstructorArguments.Length == 1 && a.ConstructorArguments[0].Value is int kind && kind == (int)LayoutKind.Explicit &&
                        a.NamedArguments.Any(n => n.Key == "Size" && n.Value.Value is int size && size == extent))) return null;
                int Size(MemberRecord field) => field.Type == "float" ? 4 : Shape(typesByDisplay[field.Type])?.Size ?? -1;
                if (fields.Any(f => Size(f) <= 0 || f.FieldOffset > extent - Size(f)) ||
                    fields.Where((f, i) => fields.Skip(i + 1).Any(g => f.FieldOffset < g.FieldOffset + Size(g) && g.FieldOffset < f.FieldOffset + Size(f))).Any()) return null;
                var shape = new ValueMathType(type.Id, type.Signature, extent.Value, fields.Select(m => new ValueMathField(m.Name, m.FieldOffset!.Value, m.Type)).ToList());
                shapes[type.Signature] = shape;
                return shape;
            }
            finally { building.Remove(type.Id); }
        }
        foreach (TypeRecord type in types.Values) Shape(type);
        // Framework images are component transports, never native ABI declarations.
        foreach (Type framework in new[] { typeof(System.Numerics.Vector2), typeof(System.Numerics.Vector3), typeof(System.Numerics.Vector4), typeof(System.Numerics.Quaternion), typeof(System.Numerics.Matrix4x4) })
        {
            string display = "global::" + framework.FullName;
            int size = Marshal.SizeOf(framework);
            var fields = framework.GetFields().Where(f => !f.IsStatic && f.FieldType == typeof(float))
                .Select(f => new ValueMathField(f.Name, (int)Marshal.OffsetOf(framework, f.Name))).OrderBy(f => f.Offset).ToList();
            if (fields.Count * 4 != size || fields.Where((f, i) => f.Offset != i * 4).Any()) throw new InvalidOperationException("framework float image is not contiguous");
            shapes[display] = new("framework:" + framework.FullName, display, size, fields);
        }
        var context = new Context(compilation, types, members, shapes);
        var refused = new Dictionary<string, string>(StringComparer.Ordinal);
        foreach (MemberRecord member in members.Values.Where(m => m.Origin == "source" && m.Kind is "Method" or "Accessor" or "Property").OrderBy(m => m.Id, StringComparer.Ordinal))
        {
            try { ir.VerifiedValueMath[member.Id] = context.Plan(member); }
            catch (Refusal failure) { refused[member.Id] = failure.Message; }
        }
        return new { types = shapes.Values, helpers = ir.VerifiedValueMath.Values, refused,
            references = referencePaths.ToDictionary(p => p,
                p => Convert.ToHexString(System.Security.Cryptography.SHA256.HashData(File.ReadAllBytes(p))).ToLowerInvariant(), StringComparer.Ordinal) };
    }

    internal static bool TryEmit(MemberRecord member, RustTypeInfo owner, IrDocument ir, out string code)
    {
        code = "";
        if (!owner.Emitted || !ir.VerifiedValueMath.TryGetValue(member.Id, out ValueMathPlan? plan) || plan.Owner != owner.Record.Id) return false;
        code = $"{RustFormatting.BoundaryMarker}\nimpl {owner.RustPath} {{\n    {RustFormatting.SourceNameAttribute(member.Name)}\n" +
            $"    pub fn {plan.Name}({string.Join(", ", plan.Arguments.Select(p => p.Name + ": " + p.Type))}) -> core::option::Option<{plan.Result}> {{\n{plan.Body}    }}\n}}\n";
        return true;
    }

    private sealed record Value(string Type, string Scalar, Dictionary<string, Value>? Fields = null);
    private sealed class Refusal(string reason) : Exception(reason);
    private static Refusal No(string reason) => new(reason);
    private static string Display(ITypeSymbol? type) => type?.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat) ?? "void";
    private static string Id(ISymbol symbol) => DocumentationCommentId.CreateDeclarationId(symbol) ?? throw No("symbol has no declaration id");

    private sealed class Context(CSharpCompilation compilation, Dictionary<string, TypeRecord> types,
        Dictionary<string, MemberRecord> members, Dictionary<string, ValueMathType> shapes)
    {
        private readonly Dictionary<string, IMethodSymbol> methods = FindMethods(compilation);
        private List<string> lines = [];
        private readonly HashSet<string> active = new(StringComparer.Ordinal);
        private int sequence;
        private bool assigningConstructor;

        internal ValueMathPlan Plan(MemberRecord record)
        {
            lines = []; sequence = 0; active.Clear();
            MemberRecord member = record;
            if (record.Origin != "source" || !types.TryGetValue(record.ContainingTypeId, out TypeRecord? own) ||
                record.SourcePath != own.SourcePath || record.SourceSha256 != own.SourceSha256) throw No("member source provenance mismatch");
            if (record.Kind == "Property")
            {
                var accessors = members.Values.Where(m => m.Kind == "Accessor" && m.ContainingTypeId == record.ContainingTypeId &&
                    (m.Name == "get_" + record.Name || m.Name == "set_" + record.Name)).ToList();
                if (accessors.Count != 1 || accessors[0].MethodKind != "PropertyGet") throw No("property requires a supported read-only getter");
                member = accessors[0];
                if (record.Type != member.Type || record.TypeShape != record.Type || record.IsStatic != member.IsStatic) throw No("property/getter shape mismatch");
                if (record.BodySha256.Length != 0 && record.BodySha256 != member.BodySha256) throw No("property/getter body mismatch");
            }
            if (!methods.TryGetValue(member.Id, out IMethodSymbol? method) || !shapes.ContainsKey(Display(method.ContainingType))) throw No("owner shape unavailable");
            if (record.Kind == "Property" && (method.AssociatedSymbol is not IPropertySymbol property || Id(property) != record.Id || property.Name != record.Name ||
                property.Locations.FirstOrDefault()?.GetLineSpan().StartLinePosition.Line + 1 != record.SourceLine)) throw No("property identity mismatch");
            Value? receiver = null;
            var arguments = new List<ValueMathArgument>();
            if (!method.IsStatic && method.MethodKind != MethodKind.Constructor)
            {
                arguments.Add(new("receiver", "&[u8]")); receiver = Read(Display(method.ContainingType), "receiver");
            }
            var values = new List<Value>();
            foreach (IParameterSymbol parameter in method.Parameters)
            {
                if (parameter.RefKind != RefKind.None) throw No("by-reference parameter");
                string type = Display(parameter.Type); string parameterName = "arg" + parameter.Ordinal;
                if (type == "float") { arguments.Add(new(parameterName, "f32")); values.Add(new(type, parameterName)); }
                else { arguments.Add(new(parameterName, "&[u8]")); values.Add(Read(type, parameterName)); }
            }
            Value value = Call(method, receiver, values);
            string result;
            if (value.Fields is not null)
            {
                ValueMathType shape = shapes[value.Type]; result = $"[u8; {shape.Size}]";
                lines.Add($"let mut result = [0u8; {shape.Size}];");
                foreach (ValueMathField field in shape.Fields)
                    Write(value.Fields[field.Name], field.Offset);
                lines.Add("Some(result)");
            }
            else { result = Rust(value.Type); lines.Add($"Some({value.Scalar})"); }
            string name = "value_" + RustFormatting.SnakeCase(record.Name) + "_" + Repository.Sha(record.Id)[..10] + "_from_bytes";
            return new(record.Id, record.ContainingTypeId, name, result, arguments, string.Join("\n", lines.Select(l => "        " + l)) + "\n");
        }

        private Value Read(string type, string parameter)
        {
            if (!shapes.TryGetValue(type, out ValueMathType? shape)) throw No("parameter is not a verified value shape: " + type);
            lines.Add($"let {parameter} = {parameter}.get(..{shape.Size})?;");
            return ReadFields(shape, parameter, 0);
        }

        private Value ReadFields(ValueMathType shape, string parameter, int offset) => new(shape.Display, "", shape.Fields.ToDictionary(f => f.Name,
            f => f.Type == "float" ? Let("float", $"f32::from_le_bytes({parameter}[{offset + f.Offset}..{offset + f.Offset + 4}].try_into().ok()?)") :
                ReadFields(shapes[f.Type], parameter, offset + f.Offset), StringComparer.Ordinal));

        private void Write(Value value, int offset)
        {
            if (value.Type == "float") { lines.Add($"result[{offset}..{offset + 4}].copy_from_slice(&({value.Scalar}).to_le_bytes());"); return; }
            foreach (ValueMathField field in shapes[value.Type].Fields) Write(value.Fields![field.Name], offset + field.Offset);
        }

        private Value Zero(string type)
        {
            if (!shapes.TryGetValue(type, out ValueMathType? shape)) throw No("default is not a verified value shape");
            return new(type, "", shape.Fields.ToDictionary(f => f.Name, f => f.Type == "float" ? new Value("float", "0.0f32") : Zero(f.Type), StringComparer.Ordinal));
        }

        private static Value Copy(Value value) => value.Fields is null ? value : value with { Fields = value.Fields.ToDictionary(p => p.Key, p => Copy(p.Value), StringComparer.Ordinal) };

        private Value Call(IMethodSymbol method, Value? receiver, List<Value> arguments)
        {
            string id = Id(method);
            if (active.Count >= 16 || !active.Add(id)) throw No("recursive/deep helper graph");
            bool previousAssignmentMode = assigningConstructor;
            try
            {
                if (method.MethodKind == MethodKind.Constructor && shapes.TryGetValue(Display(method.ContainingType), out ValueMathType? framework) && framework.Id.StartsWith("framework:", StringComparison.Ordinal))
                {
                    if (arguments.Count != framework.Fields.Count || method.Parameters.Length != arguments.Count || arguments.Any(v => v.Type != "float") ||
                        method.Parameters.Where((p, i) => p.RefKind != RefKind.None || Display(p.Type) != "float" || !p.Name.Equals(framework.Fields[i].Name, StringComparison.OrdinalIgnoreCase)).Any())
                        throw No("framework construction is not an exact component constructor");
                    return new(framework.Display, "", framework.Fields.Select((f, i) => (f.Name, arguments[i])).ToDictionary(p => p.Name, p => p.Item2, StringComparer.Ordinal));
                }
                if (!members.TryGetValue(id, out MemberRecord? member) || member.Origin != "source" || member.BindingKind != "none" ||
                    member.Parameters.Count != arguments.Count || method.Parameters.Any(p => p.RefKind != RefKind.None) ||
                    !types.TryGetValue(member.ContainingTypeId, out TypeRecord? owner) || !shapes.ContainsKey(Display(method.ContainingType))) throw No("call is outside the source value language");
                SyntaxNode syntax = method.DeclaringSyntaxReferences.SingleOrDefault()?.GetSyntax() ?? throw No("method syntax unavailable");
                SyntaxNode? body = syntax switch {
                    BaseMethodDeclarationSyntax m => m.Body ?? (SyntaxNode?)m.ExpressionBody,
                    AccessorDeclarationSyntax a => a.Body ?? (SyntaxNode?)a.ExpressionBody,
                    PropertyDeclarationSyntax p => p.ExpressionBody,
                    ArrowExpressionClauseSyntax a => a,
                    _ => null
                };
                if (body is null || member.SourcePath != syntax.SyntaxTree.FilePath || member.SourceSha256 != owner.SourceSha256 ||
                    method.Locations.FirstOrDefault()?.GetLineSpan().StartLinePosition.Line + 1 != member.SourceLine ||
                    member.ReturnType != Display(method.ReturnType) || member.Type != Display(method.ReturnType) || member.TypeShape != member.Type ||
                    member.Kind != (method.MethodKind is MethodKind.PropertyGet or MethodKind.PropertySet ? "Accessor" : "Method") || member.Name != method.Name ||
                    member.MethodKind != method.MethodKind.ToString() || member.IsStatic != method.IsStatic ||
                    Repository.Sha(body.ToFullString()) != member.BodySha256) throw No("exact source body correspondence unavailable");
                SemanticModel model = compilation.GetSemanticModel(syntax.SyntaxTree);
                if (model.GetDiagnostics(body.Span).Any(d => d.Severity == DiagnosticSeverity.Error)) throw No("bound source body has errors");
                var env = new Dictionary<ISymbol, Value>(SymbolEqualityComparer.Default);
                for (int i = 0; i < arguments.Count; i++)
                {
                    if (Display(method.Parameters[i].Type) != arguments[i].Type || member.Parameters[i].Type != arguments[i].Type ||
                        member.Parameters[i].TypeShape != member.Parameters[i].Type) throw No("parameter correspondence mismatch");
                    if (member.Parameters[i].Name != method.Parameters[i].Name || member.Parameters[i].RefKind != "None") throw No("parameter identity mismatch");
                    env.Add(method.Parameters[i], arguments[i]);
                }
                bool constructor = method.MethodKind == MethodKind.Constructor;
                assigningConstructor = constructor;
                if (constructor)
                {
                    receiver = Zero(Display(method.ContainingType));
                    if (syntax is ConstructorDeclarationSyntax { Initializer: { } initializer })
                    {
                        if (model.GetOperation(initializer) is not IInvocationOperation invocation) throw No("constructor initializer is not bound");
                        receiver = Call(invocation.TargetMethod, null, Args(invocation.Arguments, env, receiver));
                    }
                }
                IOperation operation = model.GetOperation(body is ArrowExpressionClauseSyntax arrow ? arrow.Expression : body) ?? throw No("body operation unavailable");
                if (operation is IBlockOperation block)
                {
                    Value? result = Block(block.Operations.ToList(), env, receiver, constructor);
                    return result ?? (constructor ? receiver! : throw No("body has no value return"));
                }
                return Expression(operation, env, receiver);
            }
            finally { active.Remove(id); assigningConstructor = previousAssignmentMode; }
        }

        private Value? Block(List<IOperation> operations, Dictionary<ISymbol, Value> env, Value? receiver, bool constructor)
        {
            for (int index = 0; index < operations.Count; index++)
            {
                switch (operations[index])
                {
                    case IVariableDeclarationGroupOperation group:
                        foreach (IVariableDeclaratorOperation variable in group.Declarations.SelectMany(d => d.Declarators))
                            env[variable.Symbol] = Expression(variable.Initializer?.Value ?? throw No("uninitialized local"), env, receiver);
                        break;
                    case IReturnOperation ret: return ret.ReturnedValue is null ? null : Expression(ret.ReturnedValue, env, receiver);
                    case IExpressionStatementOperation { Operation: ISimpleAssignmentOperation assignment }:
                        Value value = Expression(assignment.Value, env, receiver);
                        Assign(assignment.Target, value, env, constructor ? receiver : null); break;
                    case IConditionalOperation conditional:
                        Value condition = Expression(conditional.Condition, env, receiver);
                        var tail = operations.Skip(index + 1).ToList();
                        List<IOperation> Statements(IOperation? op) => op is IBlockOperation b ? b.Operations.ToList() : op is null ? [] : [op];
                        Value? yes = Block(Statements(conditional.WhenTrue).Concat(tail).ToList(), new(env, SymbolEqualityComparer.Default), receiver, constructor);
                        Value? no = Block(Statements(conditional.WhenFalse).Concat(tail).ToList(), new(env, SymbolEqualityComparer.Default), receiver, constructor);
                        if (constructor || yes is null || no is null) throw No("conditional mutation or missing return");
                        return Select(condition, yes, no);
                    default: throw No("unsupported statement: " + operations[index].Kind);
                }
            }
            return null;
        }

        private Value Expression(IOperation op, Dictionary<ISymbol, Value> env, Value? receiver)
        {
            if (++sequence > 4096) throw No("value helper operation budget exceeded");
            if (op.ConstantValue.HasValue)
            {
                if (op.ConstantValue.Value is float number) return new("float", $"f32::from_bits(0x{BitConverter.SingleToUInt32Bits(number):x8}u32)");
                if (op.ConstantValue.Value is bool boolean) return new("bool", boolean ? "true" : "false");
                if (op.ConstantValue.Value is int integer) return new("int", integer.ToString(CultureInfo.InvariantCulture) + "i32");
            }
            switch (op)
            {
                case IParameterReferenceOperation p: return env.GetValueOrDefault(p.Parameter) ?? throw No("unknown parameter");
                case ILocalReferenceOperation l: return env.GetValueOrDefault(l.Local) ?? throw No("unknown local");
                case IInstanceReferenceOperation: return receiver ?? throw No("instance is unavailable");
                case IFieldReferenceOperation field:
                    if (field.Instance is not null)
                    {
                        Value fieldReceiver = Expression(field.Instance, env, receiver);
                        return fieldReceiver.Fields?.GetValueOrDefault(field.Field.Name) ?? throw No("field is not a verified float component");
                    }
                    if (members.TryGetValue(Id(field.Field), out MemberRecord? record) && record.IsStatic && record.Type == Display(field.Field.Type) && record.TypeShape == record.Type &&
                        record.SourceSha256 == types[record.ContainingTypeId].SourceSha256 &&
                        field.Field.IsReadOnly && field.Field.DeclaringSyntaxReferences.SingleOrDefault()?.GetSyntax() is VariableDeclaratorSyntax { Initializer: { } initializer })
                        return Expression(compilation.GetSemanticModel(initializer.SyntaxTree).GetOperation(initializer.Value) ?? throw No("static initializer unavailable"), env, null);
                    throw No("static field has no finite initializer");
                case IConversionOperation conversion when !conversion.IsChecked && conversion.OperatorMethod is null:
                    Value converted = Expression(conversion.Operand, env, receiver);
                    if (Display(conversion.Type) == converted.Type) return converted;
                    if (Display(conversion.Type) == "float" && converted.Type == "int") return Let("float", $"({converted.Scalar} as f32)");
                    throw No("conversion is outside float value language");
                case IConversionOperation conversion when !conversion.IsChecked && conversion.OperatorMethod is not null:
                    return Call(conversion.OperatorMethod, null, [Expression(conversion.Operand, env, receiver)]);
                case IBinaryOperation binary when !binary.IsChecked:
                    Value left = Expression(binary.LeftOperand, env, receiver); Value right = Expression(binary.RightOperand, env, receiver);
                    if (binary.OperatorMethod is not null) return Call(binary.OperatorMethod, null, [left, right]);
                    if (left.Type != right.Type || left.Fields is not null || right.Fields is not null) throw No("binary operands have incompatible shapes");
                    string symbol = binary.OperatorKind switch {
                        BinaryOperatorKind.Add => "+", BinaryOperatorKind.Subtract => "-", BinaryOperatorKind.Multiply => "*", BinaryOperatorKind.Divide => "/",
                        BinaryOperatorKind.Equals => "==", BinaryOperatorKind.NotEquals => "!=", BinaryOperatorKind.GreaterThan => ">", BinaryOperatorKind.LessThan => "<",
                        BinaryOperatorKind.GreaterThanOrEqual => ">=", BinaryOperatorKind.LessThanOrEqual => "<=", BinaryOperatorKind.ConditionalAnd => "&&", BinaryOperatorKind.ConditionalOr => "||", _ => throw No("unsupported binary operator")
                    };
                    if (left.Type is not ("float" or "bool")) throw No("non-float arithmetic");
                    return Let(Display(binary.Type), $"({left.Scalar} {symbol} {right.Scalar})");
                case IUnaryOperation unary when !unary.IsChecked:
                    Value operand = Expression(unary.Operand, env, receiver);
                    if (unary.OperatorMethod is not null) return Call(unary.OperatorMethod, null, [operand]);
                    if (unary.OperatorKind == UnaryOperatorKind.Minus && operand.Type == "float") return Let("float", $"-({operand.Scalar})");
                    if (unary.OperatorKind == UnaryOperatorKind.Not && operand.Type == "bool") return Let("bool", $"!({operand.Scalar})");
                    throw No("unsupported unary operator");
                case IConditionalOperation conditional:
                    return Select(Expression(conditional.Condition, env, receiver), Expression(conditional.WhenTrue, env, receiver),
                        Expression(conditional.WhenFalse ?? throw No("missing conditional branch"), env, receiver));
                case IInvocationOperation invocation:
                    Value? instance = invocation.Instance is null ? null : Expression(invocation.Instance, env, receiver);
                    List<Value> args = Args(invocation.Arguments, env, receiver);
                    string owner = Display(invocation.TargetMethod.ContainingType);
                    if (owner == "float" && invocation.TargetMethod.Name == "Equals" && instance?.Type == "float" && args.Count == 1 && args[0].Type == "float")
                        return Let("bool", $"({instance.Scalar} == {args[0].Scalar} || ({instance.Scalar}.is_nan() && {args[0].Scalar}.is_nan()))");
                    if (owner == "global::System.MathF" && invocation.TargetMethod.IsStatic && args.All(a => a.Type == "float"))
                    {
                        if (invocation.TargetMethod.Name == "Sqrt" && args.Count == 1) return Let("float", $"{args[0].Scalar}.sqrt()");
                        if (invocation.TargetMethod.Name is "Min" or "Max" && args.Count == 2)
                        {
                            string a = args[0].Scalar, b = args[1].Scalar; bool max = invocation.TargetMethod.Name == "Max";
                            return Let("float", $"(if {a}.is_nan() || {b}.is_nan() {{ f32::NAN }} else if {a} == {b} {{ f32::from_bits({a}.to_bits() {(max ? "&" : "|")} {b}.to_bits()) }} else if {a} < {b} {{ {(max ? b : a)} }} else {{ {(max ? a : b)} }})");
                        }
                    }
                    if (owner == "global::System.Math" && invocation.TargetMethod.Name == "Clamp" && invocation.TargetMethod.IsStatic && args.Count == 3 && args.All(a => a.Type == "float") &&
                        invocation.Arguments[1].Value.ConstantValue is { HasValue: true, Value: float minimum } &&
                        invocation.Arguments[2].Value.ConstantValue is { HasValue: true, Value: float maximum } && !float.IsNaN(minimum) && !float.IsNaN(maximum) && minimum <= maximum)
                        return Let("float", $"(if {args[0].Scalar} < {args[1].Scalar} {{ {args[1].Scalar} }} else if {args[0].Scalar} > {args[2].Scalar} {{ {args[2].Scalar} }} else {{ {args[0].Scalar} }})");
                    return Call(invocation.TargetMethod, instance, args);
                case IPropertyReferenceOperation property when property.Arguments.Length == 0 && property.Property.GetMethod is not null:
                    return Call(property.Property.GetMethod, property.Instance is null ? null : Expression(property.Instance, env, receiver), []);
                case IObjectCreationOperation creation when creation.Constructor is not null:
                    Value created = creation.Constructor.IsImplicitlyDeclared ? Zero(Display(creation.Type)) : Call(creation.Constructor, null, Args(creation.Arguments, env, receiver));
                    if (creation.Initializer is not null)
                        foreach (IOperation item in creation.Initializer.Initializers)
                        {
                            if (item is not ISimpleAssignmentOperation assignment) throw No("unsupported object initializer");
                            Assign(assignment.Target, Expression(assignment.Value, env, receiver), env, created);
                        }
                    return created;
                case IWithOperation with when with.CloneMethod is null:
                    Value copied = Copy(Expression(with.Operand, env, receiver));
                    if (copied.Fields is null) throw No("with requires a verified record image");
                    foreach (IOperation item in with.Initializer.Initializers)
                    {
                        if (item is not ISimpleAssignmentOperation assignment) throw No("unsupported with initializer");
                        Assign(assignment.Target, Expression(assignment.Value, env, receiver), env, copied);
                    }
                    return copied;
                case IDefaultValueOperation: return Zero(Display(op.Type));
                case ISimpleAssignmentOperation assignment:
                    // Only a constructor's nested `X = Y = value` chain is an
                    // expression assignment. Locals/arguments remain immutable
                    // inside expressions, so expanding both pure branches is exact.
                    if (!assigningConstructor || op.Syntax.Parent is not AssignmentExpressionSyntax) throw No("side-effecting value expression");
                    Value assigned = Expression(assignment.Value, env, receiver);
                    Assign(assignment.Target, assigned, env, assigningConstructor ? receiver : null);
                    return assigned;
                default: throw No("unsupported expression: " + op.Kind);
            }
        }

        private void Assign(IOperation target, Value value, Dictionary<ISymbol, Value> env, Value? receiver)
        {
            if (target is ILocalReferenceOperation local && Display(local.Type) == value.Type) { env[local.Local] = value; return; }
            if (target is IParameterReferenceOperation parameter && Display(parameter.Type) == value.Type) { env[parameter.Parameter] = value; return; }
            if (target is IFieldReferenceOperation { Instance: IInstanceReferenceOperation } field && receiver?.Fields is not null &&
                receiver.Type == Display(field.Field.ContainingType) && receiver.Fields.TryGetValue(field.Field.Name, out Value? component) && component.Type == value.Type)
            { receiver.Fields[field.Field.Name] = Copy(value); return; }
            throw No("assignment is not a local or constructor component");
        }

        private List<Value> Args(ImmutableArray<IArgumentOperation> arguments, Dictionary<ISymbol, Value> env, Value? receiver)
        {
            if (arguments.Any(a => a.Parameter is null || a.Parameter.RefKind != RefKind.None || a.ArgumentKind != ArgumentKind.Explicit)) throw No("non-explicit value argument");
            if (arguments.Where((a, i) => a.Parameter!.Ordinal != i).Any()) throw No("reordered named arguments");
            return arguments.OrderBy(a => a.Parameter!.Ordinal).Select(a => Expression(a.Value, env, receiver)).ToList();
        }

        private Value Select(Value condition, Value yes, Value no)
        {
            if (condition.Type != "bool" || yes.Type != no.Type) throw No("conditional type mismatch");
            if (yes.Fields is not null && no.Fields is not null)
                return new(yes.Type, "", yes.Fields.ToDictionary(p => p.Key, p => Select(condition, p.Value, no.Fields[p.Key]), StringComparer.Ordinal));
            return Let(yes.Type, $"(if {condition.Scalar} {{ {yes.Scalar} }} else {{ {no.Scalar} }})");
        }

        private Value Let(string type, string expression)
        {
            if (lines.Count >= 4096) throw No("value helper output budget exceeded");
            string name = "v" + ++sequence; lines.Add($"let {name}: {Rust(type)} = {expression};"); return new(type, name);
        }
        private static string Rust(string type) => type switch { "float" => "f32", "bool" => "bool", _ => throw No("result is not a scalar or value shape") };

        private static Dictionary<string, IMethodSymbol> FindMethods(CSharpCompilation compilation)
        {
            var result = new Dictionary<string, IMethodSymbol>(StringComparer.Ordinal);
            foreach (SyntaxTree tree in compilation.SyntaxTrees)
            {
                SemanticModel model = compilation.GetSemanticModel(tree);
                foreach (SyntaxNode declaration in tree.GetRoot().DescendantNodes().Where(n => n is BaseMethodDeclarationSyntax or AccessorDeclarationSyntax or PropertyDeclarationSyntax))
                {
                    ISymbol? symbol = model.GetDeclaredSymbol(declaration);
                    if (symbol is IMethodSymbol method && DocumentationCommentId.CreateDeclarationId(method) is string id) result[id] = method;
                    if (symbol is IPropertySymbol { GetMethod: { } getter } && DocumentationCommentId.CreateDeclarationId(getter) is string getterId) result[getterId] = getter;
                }
            }
            return result;
        }
    }
}
