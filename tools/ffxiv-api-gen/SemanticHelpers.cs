using System.Globalization;
using System.Text;
using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.CSharp.Syntax;
using Microsoft.CodeAnalysis.Operations;

namespace Andromeda.FfxivApiGen;

/// <summary>
/// Captures the small, intentionally finite helper language used by native
/// declarations.  This is not a C# to Rust translator.  Every accepted node
/// is produced from Roslyn's bound IOperation graph and carries symbol ids so
/// a later consumer can reject a lowering which is not exact.
/// </summary>
public static class SemanticHelpers
{
    public static IReadOnlyList<NativeHelperBody> Capture(
        CSharpCompilation compilation,
        IReadOnlyDictionary<string, ISymbol> symbols,
        IReadOnlyDictionary<string, MemberRecord> members)
    {
        var context = new CaptureContext(compilation, symbols, members);
        return members.Values
            .Where(static member => member.BodySha256.Length != 0)
            .Where(member => symbols.TryGetValue(member.Id, out ISymbol? symbol) && symbol is IMethodSymbol)
            .OrderBy(static member => member.Id, StringComparer.Ordinal)
            .Select(context.Capture)
            .ToList();
    }

    public static IReadOnlyList<NativeHelperBody> Capture(CSharpCompilation compilation, IReadOnlyList<MemberRecord> members)
    {
        var symbols = new Dictionary<string, ISymbol>(StringComparer.Ordinal);
        var all = new List<INamedTypeSymbol>();
        CollectTypes(compilation.Assembly.GlobalNamespace, all);
        foreach (INamedTypeSymbol type in all)
        {
            foreach (ISymbol member in type.GetMembers().Where(static x => x is not INamedTypeSymbol))
            {
                symbols[SymbolId(member)] = member;
                if (member is IPropertySymbol property)
                {
                    if (property.GetMethod is not null) symbols[SymbolId(property.GetMethod)] = property.GetMethod;
                    if (property.SetMethod is not null) symbols[SymbolId(property.SetMethod)] = property.SetMethod;
                }
            }
        }
        return Capture(compilation, symbols, members.ToDictionary(static x => x.Id, StringComparer.Ordinal));
    }

    private sealed class CaptureContext
    {
        private readonly CSharpCompilation compilation;
        private readonly IReadOnlyDictionary<string, ISymbol> symbols;
        private readonly IReadOnlyDictionary<string, MemberRecord> members;
        private readonly Dictionary<string, NativeHelperBody> cache = new(StringComparer.Ordinal);
        private readonly HashSet<string> active = new(StringComparer.Ordinal);

        public CaptureContext(CSharpCompilation compilation, IReadOnlyDictionary<string, ISymbol> symbols, IReadOnlyDictionary<string, MemberRecord> members)
        {
            this.compilation = compilation;
            this.symbols = symbols;
            this.members = members;
        }

        public NativeHelperBody Capture(MemberRecord member)
        {
            if (cache.TryGetValue(member.Id, out NativeHelperBody? known)) return known;
            if (!active.Add(member.Id)) return Unsupported(member, "recursive helper call is outside the finite helper language");

            NativeHelperBody result;
            if (!symbols.TryGetValue(member.Id, out ISymbol? symbol))
            {
                result = Unsupported(member, "member symbol is not present in the Roslyn compilation");
            }
            else if (FindBodyNode(symbol) is not { } body)
            {
                result = Unsupported(member, "body syntax is not an executable method or accessor body");
            }
            else
            {
                SemanticModel model = compilation.GetSemanticModel(body.Syntax.SyntaxTree);
                SyntaxNode operationSyntax = body.Syntax;
                IOperation? operation = model.GetOperation(operationSyntax);
                if (operation is null)
                {
                    result = Unsupported(member, "Roslyn did not produce an IOperation for the body");
                }
                else
                {
                    var visitor = new Visitor(this, model);
                    NodeResult root;
                    try { root = visitor.Visit(operation, "0"); }
                    catch (SemanticFailure failure) { root = new NodeResult(false, "", failure.Message); }
                    result = root.Success
                        ? new NativeHelperBody { MemberId = member.Id, BodySha256 = BodyHash(symbol, member), SourcePath = member.SourcePath, SourceLine = member.SourceLine, Origin = member.Origin, Status = "supported", Nodes = visitor.Nodes }
                        : Unsupported(member, root.Reason);
                }
            }
            active.Remove(member.Id);
            cache[member.Id] = result;
            return result;
        }

        public bool IsAllowedCall(IMethodSymbol target)
        {
            string id = SymbolId(target);
            if (!members.TryGetValue(id, out MemberRecord? member) && !members.TryGetValue(SymbolId(target.OriginalDefinition), out member)) return false;
            if (member.BindingKind != "none") return true;
            if (member.BodySha256.Length == 0) return false;
            return Capture(member).Status == "supported";
        }

        public NativeHelperBody? FindCaptured(IMethodSymbol target)
        {
            string id = SymbolId(target);
            if (members.TryGetValue(id, out MemberRecord? member)) return Capture(member);
            if (members.TryGetValue(SymbolId(target.OriginalDefinition), out member)) return Capture(member);
            return null;
        }

        private NativeHelperBody Unsupported(MemberRecord member, string reason)
            => new() { MemberId = member.Id, BodySha256 = BodyHash(symbols.GetValueOrDefault(member.Id), member), SourcePath = member.SourcePath, SourceLine = member.SourceLine, Origin = member.Origin, Status = "unsupported", UnsupportedReason = reason };

        private static string BodyHash(ISymbol? symbol, MemberRecord member)
        {
            if (member.BodySha256.Length != 0) return member.BodySha256;
            return symbol is null ? "" : Repository.Sha(Body(symbol));
        }
    }

    private sealed class Visitor
    {
        private readonly CaptureContext context;
        private readonly SemanticModel model;
        public List<NativeHelperNode> Nodes { get; } = [];

        public Visitor(CaptureContext context, SemanticModel model)
        {
            this.context = context;
            this.model = model;
        }

        public NodeResult Visit(IOperation operation, string nodeId)
        {
            switch (operation)
            {
                case IParenthesizedOperation parenthesized:
                    return Visit(parenthesized.Operand, nodeId);
                case IArgumentOperation argument:
                    return Visit(argument.Value, nodeId);
                case IBlockOperation block:
                    return Add(nodeId, "block", block.Type, Children(block.Operations, nodeId), false, "sequence");
                case IReturnOperation returned:
                    return returned.ReturnedValue is null
                        ? Add(nodeId, "return", returned.Type, [], false, "return")
                        : ChildNode(nodeId, "return", returned.Type, returned.ReturnedValue, false, "return");
                case IExpressionStatementOperation statement:
                    return ChildNode(nodeId, "expression-statement", statement.Type, statement.Operation, false, "sequence");
                case ISimpleAssignmentOperation assignment:
                    return Assignment(assignment, nodeId, "assign");
                case ICompoundAssignmentOperation compound:
                    if (!Primitive(compound.Type) || !Primitive(compound.Value.Type)) return Fail("compound assignment uses a non-primitive value");
                    return Assignment(compound, nodeId, "compound-" + compound.OperatorKind.ToString(), compound.IsChecked);
                case IFieldReferenceOperation field:
                    return Field(field, nodeId);
                case IPropertyReferenceOperation property:
                    return Property(property, nodeId);
                case IParameterReferenceOperation parameter:
                    return Add(nodeId, "parameter", parameter.Type, [], false, "none", parameter.Parameter.Name);
                case IInstanceReferenceOperation instance:
                    return Add(nodeId, "this", instance.Type, [], false, "none");
                case ILiteralOperation literal:
                    return Literal(literal, nodeId, "literal");
                case IDefaultValueOperation defaultValue:
                    return Add(nodeId, "default-literal", defaultValue.Type, [], false, "default-argument", FormatConstant(defaultValue.Type, null));
                case IConditionalOperation conditional:
                    if (!Primitive(conditional.Condition.Type) || conditional.WhenTrue is null || conditional.WhenFalse is null) return Fail("conditional does not have primitive branches");
                    return Add(nodeId, "conditional", conditional.Type,
                        Children([conditional.Condition, conditional.WhenTrue, conditional.WhenFalse], nodeId), false, "select");
                case IBinaryOperation binary:
                    if (!AllowedBinary(binary)) return Fail("binary operation is not a primitive arithmetic, comparison, or bitmask operation");
                    return Add(nodeId, "binary-" + binary.OperatorKind.ToString(), binary.Type,
                        Children([binary.LeftOperand, binary.RightOperand], nodeId), binary.IsChecked, Intent(binary.IsChecked));
                case IUnaryOperation unary:
                    if (!AllowedUnary(unary)) return Fail("unary operation is not a primitive arithmetic or bitmask operation");
                    return Add(nodeId, "unary-" + unary.OperatorKind.ToString(), unary.Type,
                        Children([unary.Operand], nodeId), unary.IsChecked, Intent(unary.IsChecked));
                case IConversionOperation conversion:
                    if (!AllowedConversion(conversion)) return Fail("conversion is not a checked primitive or enum conversion");
                    return Add(nodeId, "conversion", conversion.Type, Children([conversion.Operand], nodeId), conversion.IsChecked, Intent(conversion.IsChecked));
                case IInvocationOperation invocation:
                    return Invocation(invocation, nodeId);
                case IArrayElementReferenceOperation array:
                    return FixedArray(array, nodeId);
                case IAddressOfOperation address:
                    if (address.Reference is not IFieldReferenceOperation && address.Reference is not IArrayElementReferenceOperation) return Fail("address-of is restricted to a native field or fixed-array element");
                    if (address.Type is not IPointerTypeSymbol) return Fail("address-of does not produce a pointer type");
                    if (address.Reference is IFieldReferenceOperation addressField)
                        return Add(nodeId, "pointer-address", address.Type, [], false, "address-only", SymbolId(addressField.Field));
                    return Add(nodeId, "pointer-address", address.Type, Children([address.Reference], nodeId), false, "address-only");
                default:
                    return Fail("unsupported Roslyn operation: " + operation.Kind);
            }
        }

        private NodeResult Assignment(IAssignmentOperation assignment, string nodeId, string kind, bool isChecked = false)
        {
            if (!Primitive(assignment.Value.Type)) return Fail("assignment value is not primitive or enum");
            NodeResult target = Visit(assignment.Target, nodeId + ".target");
            if (!target.Success) return target;
            NodeResult value = Visit(assignment.Value, nodeId + ".value");
            if (!value.Success) return value;
            string fieldId = assignment.Target is IFieldReferenceOperation field ? SymbolId(field.Field) : "";
            string methodId = assignment.Target is IPropertyReferenceOperation property && property.Property.SetMethod is not null ? SymbolId(property.Property.SetMethod) : "";
            return Add(nodeId, kind, assignment.Type, [target.NodeId, value.NodeId], isChecked, Intent(isChecked), fieldId, methodId);
        }

        private NodeResult Field(IFieldReferenceOperation field, string nodeId)
        {
            if (!Primitive(field.Field.Type)) return Fail("field reference is not primitive or enum");
            var children = field.Field.IsStatic || field.Instance is null || field.Instance.IsImplicit
                ? []
                : Children([field.Instance], nodeId);
            return Add(nodeId, "field-read", field.Field.Type, children, false, "none", SymbolId(field.Field));
        }

        private NodeResult Property(IPropertyReferenceOperation property, string nodeId)
        {
            if (property.Property.ContainingType is INamedTypeSymbol arrayType && TryFixedArrayLength(arrayType.Name, out int length) && property.Arguments.Length != 0)
            {
                if (property.Arguments.Length != 1 || property.Arguments[0].Value is not ILiteralOperation literal || !literal.ConstantValue.HasValue || literal.ConstantValue.Value is not int index || index < 0 || index >= length)
                    return Fail("fixed-array index is not a verified constant within bounds");
                NodeResult receiver = property.Instance is IFieldReferenceOperation fieldReference
                    ? Add(nodeId + ".array", "fixed-array-base", fieldReference.Field.Type, [], false, "address-only", SymbolId(fieldReference.Field))
                    : property.Instance is null || property.Instance.IsImplicit
                        ? Add(nodeId + ".array", "this", property.Instance?.Type, [], false, "none")
                        : Visit(property.Instance, nodeId + ".array");
                if (!receiver.Success) return receiver;
                NodeResult indexNode = Visit(property.Arguments[0].Value, nodeId + ".index");
                if (!indexNode.Success) return indexNode;
                string fieldId = property.Instance is IFieldReferenceOperation field ? SymbolId(field.Field) : "";
                return Add(nodeId, "fixed-array-index", property.Property.Type, [receiver.NodeId, indexNode.NodeId], false, "bounds-checked", fieldId, SymbolId((ISymbol?)property.Property.GetMethod ?? property.Property), [], length, index);
            }
            if (!Primitive(property.Property.Type) || property.Property.GetMethod is null) return Fail("property reference is not a primitive getter");
            var children = property.Instance is null || property.Instance.IsImplicit
                ? []
                : Children([property.Instance], nodeId);
            return Add(nodeId, "property-read", property.Property.Type, children, false, "none", "", SymbolId(property.Property.GetMethod));
        }

        private NodeResult Invocation(IInvocationOperation invocation, string nodeId)
        {
            if (invocation.TargetMethod.MethodKind is MethodKind.DelegateInvoke or MethodKind.LocalFunction) return Fail("delegate or local-function invocation is not a native helper call");
            if (!Primitive(invocation.Type) || !context.IsAllowedCall(invocation.TargetMethod)) return Fail("invocation is not an exact bound native or supported mapped-helper call");
            if (invocation.Arguments.Any(static argument => argument.Parameter?.RefKind is not RefKind.None)) return Fail("ref, out, and in arguments are outside the helper language");
            var children = new List<string>();
            foreach (IArgumentOperation argument in invocation.Arguments.OrderBy(static argument => argument.Parameter?.Ordinal ?? int.MaxValue))
            {
                NodeResult child = Visit(argument.Value, nodeId + ".arg" + (argument.Parameter?.Ordinal ?? children.Count).ToString(CultureInfo.InvariantCulture));
                if (!child.Success) return child;
                children.Add(child.NodeId);
            }
            var defaults = new List<string>();
            var supplied = invocation.Arguments.Where(static argument => argument.Parameter is not null && !argument.IsImplicit).Select(static argument => argument.Parameter!.Ordinal).ToHashSet();
            foreach (IParameterSymbol parameter in invocation.TargetMethod.Parameters.OrderBy(static parameter => parameter.Ordinal))
            {
                if (supplied.Contains(parameter.Ordinal)) continue;
                IArgumentOperation? implicitArgument = invocation.Arguments.FirstOrDefault(argument => argument.IsImplicit && argument.Parameter?.Ordinal == parameter.Ordinal);
                if (implicitArgument is not null)
                {
                    object? value = implicitArgument.Value.ConstantValue.HasValue ? implicitArgument.Value.ConstantValue.Value : parameter.ExplicitDefaultValue;
                    defaults.Add(parameter.Name + "=" + FormatConstant(parameter.Type, value));
                    continue;
                }
                if (!parameter.IsOptional || !parameter.HasExplicitDefaultValue) return Fail("invocation omits a non-optional parameter");
                defaults.Add(parameter.Name + "=" + FormatConstant(parameter.Type, parameter.ExplicitDefaultValue));
            }
            if (!invocation.TargetMethod.IsStatic && invocation.Instance is not null && !invocation.Instance.IsImplicit)
            {
                NodeResult instance = Visit(invocation.Instance, nodeId + ".this");
                if (!instance.Success) return instance;
                children.Insert(0, instance.NodeId);
            }
            return Add(nodeId, "direct-call", invocation.Type, children, false, "native-call", "", SymbolId(invocation.TargetMethod), defaults);
        }

        private NodeResult FixedArray(IArrayElementReferenceOperation array, string nodeId)
        {
            if (array.ArrayReference.Type is not INamedTypeSymbol named || !TryFixedArrayLength(named.Name, out int length)) return Fail("array index has no verified fixed-array extent");
            if (array.Indices.Length != 1 || array.Indices[0] is not ILiteralOperation literal || !literal.ConstantValue.HasValue || literal.ConstantValue.Value is not int index || index < 0 || index >= length)
                return Fail("fixed-array index is not a verified constant within bounds");
            NodeResult receiver = array.ArrayReference is IFieldReferenceOperation fieldReference
                ? Add(nodeId + ".array", "fixed-array-base", fieldReference.Field.Type, [], false, "address-only", SymbolId(fieldReference.Field))
                : Visit(array.ArrayReference, nodeId + ".array");
            if (!receiver.Success) return receiver;
            NodeResult indexNode = Visit(array.Indices[0], nodeId + ".index");
            if (!indexNode.Success) return indexNode;
            string fieldId = array.ArrayReference is IFieldReferenceOperation field ? SymbolId(field.Field) : "";
            return Add(nodeId, "fixed-array-index", array.Type, [receiver.NodeId, indexNode.NodeId], false, "bounds-checked", fieldId, "", [], length, index);
        }

        private NodeResult Literal(ILiteralOperation literal, string nodeId, string kind)
        {
            if (!Primitive(literal.Type) && literal.ConstantValue.HasValue) return Fail("literal is not a native primitive or enum value");
            return Add(nodeId, kind, literal.Type, [], false, "none", constantValue: FormatConstant(literal.Type, literal.ConstantValue.HasValue ? literal.ConstantValue.Value : null));
        }

        private List<string> Children(IEnumerable<IOperation> operations, string parent)
        {
            var result = new List<string>();
            int index = 0;
            foreach (IOperation operation in operations)
            {
                NodeResult child = Visit(operation, parent + "." + index.ToString(CultureInfo.InvariantCulture));
                if (!child.Success) throw new SemanticFailure(child.Reason);
                result.Add(child.NodeId);
                index++;
            }
            return result;
        }

        private NodeResult Add(string id, string kind, ITypeSymbol? type, List<string> children, bool isChecked, string intent, string fieldId = "", string methodId = "", List<string>? defaults = null, int? arrayLength = null, int? arrayIndex = null, string constantValue = "")
        {
            var node = new NativeHelperNode { NodeId = id, Kind = kind, Type = Display(type), FieldId = fieldId, MethodId = methodId, Checked = isChecked, WrappingIntent = intent, Children = children, ConstantValue = constantValue, DefaultArguments = defaults ?? [], FixedArrayLength = arrayLength, FixedArrayIndex = arrayIndex };
            Nodes.Add(node);
            return new NodeResult(true, id, "");
        }

        private NodeResult ChildNode(string id, string kind, ITypeSymbol? type, IOperation child, bool isChecked, string intent)
        {
            NodeResult result;
            try { result = Visit(child, id + ".0"); }
            catch (SemanticFailure failure) { return Fail(failure.Message); }
            return result.Success ? Add(id, kind, type, [result.NodeId], isChecked, intent) : result;
        }

        private static bool AllowedBinary(IBinaryOperation operation)
            => operation.LeftOperand is { Type: not null } left && operation.RightOperand is { Type: not null } right && Primitive(operation.Type) && Primitive(left.Type) && Primitive(right.Type) && operation.OperatorKind is
                BinaryOperatorKind.Add or BinaryOperatorKind.Subtract or BinaryOperatorKind.Multiply or BinaryOperatorKind.Divide or BinaryOperatorKind.Remainder or
                BinaryOperatorKind.Equals or BinaryOperatorKind.NotEquals or BinaryOperatorKind.LessThan or BinaryOperatorKind.LessThanOrEqual or BinaryOperatorKind.GreaterThan or BinaryOperatorKind.GreaterThanOrEqual or
                BinaryOperatorKind.And or BinaryOperatorKind.Or or BinaryOperatorKind.ExclusiveOr or BinaryOperatorKind.LeftShift or BinaryOperatorKind.RightShift;

        private static bool AllowedUnary(IUnaryOperation operation)
            => Primitive(operation.Type) && Primitive(operation.Operand.Type) && operation.OperatorKind is UnaryOperatorKind.Plus or UnaryOperatorKind.Minus or UnaryOperatorKind.Not or UnaryOperatorKind.BitwiseNegation;

        private static bool AllowedConversion(IConversionOperation operation)
            => operation.Type is not IPointerTypeSymbol && operation.Operand is { Type: not null } operand && operand.Type is not IPointerTypeSymbol && Primitive(operation.Type) && Primitive(operand.Type) &&
               (operation.Type?.TypeKind == TypeKind.Enum || operand.Type.TypeKind == TypeKind.Enum || Numeric(operation.Type) && Numeric(operand.Type));

        private static bool Primitive(ITypeSymbol? type)
            => type is not null && (Numeric(type) || type.TypeKind == TypeKind.Enum || type.SpecialType == SpecialType.System_Boolean);

        private static bool Numeric(ITypeSymbol? type)
            => type is not null && type.SpecialType is SpecialType.System_SByte or SpecialType.System_Byte or SpecialType.System_Int16 or SpecialType.System_UInt16 or SpecialType.System_Int32 or SpecialType.System_UInt32 or SpecialType.System_Int64 or SpecialType.System_UInt64 or SpecialType.System_Single or SpecialType.System_Double or SpecialType.System_Char or SpecialType.System_IntPtr or SpecialType.System_UIntPtr;

        private static string Intent(bool isChecked) => isChecked ? "checked" : "native-default-wrapping";

        private static NodeResult Fail(string reason) => new(false, "", reason);
    }

    private readonly record struct NodeResult(bool Success, string NodeId, string Reason);
    private sealed class SemanticFailure(string message) : Exception(message);
    private readonly record struct BodyNode(SyntaxNode Syntax);

    private static BodyNode? FindBodyNode(ISymbol symbol)
    {
        foreach (SyntaxReference reference in symbol.DeclaringSyntaxReferences)
        {
            SyntaxNode node = reference.GetSyntax();
            SyntaxNode? body = node switch
            {
                BaseMethodDeclarationSyntax method when method.Body is not null => method.Body,
                BaseMethodDeclarationSyntax method when method.ExpressionBody is not null => method.ExpressionBody.Expression,
                AccessorDeclarationSyntax accessor when accessor.Body is not null => accessor.Body,
                AccessorDeclarationSyntax accessor when accessor.ExpressionBody is not null => accessor.ExpressionBody.Expression,
                ArrowExpressionClauseSyntax arrow => arrow.Expression,
                PropertyDeclarationSyntax property when property.ExpressionBody is not null && symbol is IMethodSymbol method && method.MethodKind == MethodKind.PropertyGet => property.ExpressionBody.Expression,
                PropertyDeclarationSyntax property when property.AccessorList is not null && symbol is IMethodSymbol method => property.AccessorList.Accessors.FirstOrDefault(accessor => (method.MethodKind == MethodKind.PropertyGet && accessor.Kind() == SyntaxKind.GetAccessorDeclaration) || (method.MethodKind == MethodKind.PropertySet && accessor.Kind() == SyntaxKind.SetAccessorDeclaration)) is { } accessor && (accessor.Body ?? (SyntaxNode?)accessor.ExpressionBody?.Expression) is { } accessorBody ? accessorBody : null,
                _ => null
            };
            if (body is not null) return new BodyNode(body);
        }
        return null;
    }

    private static string Body(ISymbol symbol)
    {
        foreach (SyntaxReference reference in symbol.DeclaringSyntaxReferences)
        {
            SyntaxNode node = reference.GetSyntax();
            string? body = node switch
            {
                BaseMethodDeclarationSyntax method => method.Body?.ToFullString() ?? method.ExpressionBody?.ToFullString(),
                AccessorDeclarationSyntax accessor => accessor.Body?.ToFullString() ?? accessor.ExpressionBody?.ToFullString(),
                ArrowExpressionClauseSyntax arrow => arrow.ToFullString(),
                PropertyDeclarationSyntax property => property.ExpressionBody?.ToFullString(),
                _ => null
            };
            if (!string.IsNullOrEmpty(body)) return body;
        }
        return "";
    }

    private static string SymbolId(ISymbol symbol) => DocumentationCommentId.CreateDeclarationId(symbol) ?? symbol.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat);
    private static string Display(ITypeSymbol? type) => type?.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat) ?? "";
    private static bool TryFixedArrayLength(string name, out int length)
    {
        if (name.StartsWith("FixedSizeArray", StringComparison.Ordinal) && int.TryParse(name[14..], NumberStyles.None, CultureInfo.InvariantCulture, out length)) return true;
        length = 0;
        return false;
    }

    private static string FormatConstant(ITypeSymbol? type, object? value)
    {
        if (value is null) return "null";
        if (type?.TypeKind == TypeKind.Enum) return Display(type) + ":" + Convert.ToString(value, CultureInfo.InvariantCulture);
        return value switch
        {
            bool boolean => boolean ? "true" : "false",
            char character => ((int)character).ToString(CultureInfo.InvariantCulture),
            string text => text,
            _ => Convert.ToString(value, CultureInfo.InvariantCulture) ?? ""
        };
    }

    private static void CollectTypes(INamespaceSymbol ns, List<INamedTypeSymbol> result)
    {
        foreach (INamedTypeSymbol type in ns.GetTypeMembers()) CollectType(type, result);
        foreach (INamespaceSymbol child in ns.GetNamespaceMembers()) CollectTypes(child, result);
    }

    private static void CollectType(INamedTypeSymbol type, List<INamedTypeSymbol> result)
    {
        result.Add(type);
        foreach (INamedTypeSymbol child in type.GetTypeMembers()) CollectType(child, result);
    }
}
