using System.Collections.Immutable;
using System.Reflection;
using System.Text.RegularExpressions;
using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.CSharp.Syntax;
using Microsoft.CodeAnalysis.Diagnostics;

namespace Andromeda.FfxivApiGen;

public sealed class ExtractionResult
{
    public required CSharpCompilation Compilation { get; init; }
    public required IrDocument Ir { get; init; }
    public required IReadOnlyList<SyntaxTree> GeneratedTrees { get; init; }
}

public static class Extractor
{
    private static readonly Regex FixedArray = new(@"FixedSizeArray(?<n>\d+)", RegexOptions.Compiled | RegexOptions.CultureInvariant);

    public static ExtractionResult Run(string clone, string shadow, IReadOnlyList<SourceInventory> inventory, ShadowBuild shadowBuild, IReadOnlyList<string>? apiSources = null)
    {
        string sourceRoot = Path.Combine(clone, "FFXIVClientStructs");
        string runtimeRoot = Path.Combine(clone, "InteropGenerator.Runtime");
        var paths = (apiSources ?? Directory.EnumerateFiles(sourceRoot, "*.cs", SearchOption.AllDirectories).ToList())
            .Concat(Directory.EnumerateFiles(runtimeRoot, "*.cs", SearchOption.AllDirectories))
            .OrderBy(static x => x, StringComparer.Ordinal).ToList();
        var parse = new CSharpParseOptions(LanguageVersion.Latest, DocumentationMode.Parse, SourceCodeKind.Regular);
        var trees = paths.Select(path => CSharpSyntaxTree.ParseText(File.ReadAllText(path), parse,
            apiSources is null ? path : Path.GetRelativePath(clone, path))).ToList();
        foreach (string path in SdkGeneratedSources(shadow)) trees.Add(CSharpSyntaxTree.ParseText(File.ReadAllText(path), parse, path));
        trees.Add(CSharpSyntaxTree.ParseText(GlobalUsings, parse, "generated://global-usings.cs"));
        var refs = shadowBuild.Environment.ReferenceAssemblies().Select(static path => MetadataReference.CreateFromFile(path)).ToList();
        refs.Add(MetadataReference.CreateFromFile(shadowBuild.RuntimeAssembly));
        var compilation = CSharpCompilation.Create("FFXIVClientStructs.Shadow", trees, refs,
            new CSharpCompilationOptions(OutputKind.DynamicallyLinkedLibrary, allowUnsafe: true, deterministic: true, nullableContextOptions: NullableContextOptions.Enable));
        GeneratorDriver driver = CSharpGeneratorDriver.Create(LoadGenerators(shadow, shadowBuild.Environment.TargetFramework), parseOptions: parse, optionsProvider: new GlobalOptionsProvider());
        driver = driver.RunGeneratorsAndUpdateCompilation(compilation, out Compilation updated, out ImmutableArray<Diagnostic> generatorDiagnostics);
        compilation = (CSharpCompilation)updated;
        var inputTrees = trees.ToHashSet(ReferenceEqualityComparer.Instance);
        var generated = compilation.SyntaxTrees.Where(tree => !inputTrees.Contains(tree)).ToList();
        var hashes = inventory.ToDictionary(static x => Normalize(x.Path), static x => x.Sha256, StringComparer.Ordinal);
        var symbols = new List<INamedTypeSymbol>(); CollectTypes(compilation.Assembly.GlobalNamespace, symbols);
        var observations = LayoutOracle.Observe([shadowBuild.ApiAssembly, shadowBuild.RuntimeAssembly], symbols);
        var ir = BuildIr(compilation, generated, hashes, inventory, generatorDiagnostics, symbols, observations, shadowBuild.Environment);
        return new ExtractionResult { Compilation = compilation, Ir = ir, GeneratedTrees = generated };
    }

    private static IrDocument BuildIr(CSharpCompilation compilation, IReadOnlyList<SyntaxTree> generated, IReadOnlyDictionary<string, string> hashes, IReadOnlyList<SourceInventory> inventory, ImmutableArray<Diagnostic> generatorDiagnostics, IReadOnlyList<INamedTypeSymbol> symbols, IReadOnlyDictionary<string, LayoutObservation> observations, EnvironmentInfo environment)
    {
        var types = new List<TypeRecord>(); var members = new List<MemberRecord>(); var unsupported = new List<UnsupportedRecord>();
        var semanticSymbols = new Dictionary<string, ISymbol>(StringComparer.Ordinal);
        var typeIds = new HashSet<string>(StringComparer.Ordinal); var memberIds = new HashSet<string>(StringComparer.Ordinal);
        var declarationSymbols = symbols.ToList();
        var genericInstances = LayoutOracle.ClosedGenericTypes(declarationSymbols);
        var allSymbols = declarationSymbols.Concat(genericInstances)
            .Distinct(SymbolEqualityComparer.Default)
            .OfType<INamedTypeSymbol>()
            .OrderBy(TypeSortKey, StringComparer.Ordinal)
            .ToList();
        foreach (INamedTypeSymbol type in allSymbols)
        {
            string typeId = TypeId(type);
            if (!typeIds.Add(typeId)) throw new InvalidOperationException("duplicate type identity: " + typeId + " type=" + TypeDisplay(type));
            var location = LocationOf(type, hashes); var attrs = type.GetAttributes(); var displayAttrs = Attributes(attrs);
            int? declaredSize = DeclaredSize(attrs); string layoutKind = Layout(displayAttrs); int? packing = Packing(attrs);
            observations.TryGetValue(LayoutOracle.ObservationKey(type), out LayoutObservation? oracle);
            var inheritance = Inheritance(type, observations);
            var typeBinding = TypeBinding(type);
            var directBases = DirectInherits(type).Select(x => TypeId(x.parent)).ToList();
            bool genericInstance = IsGenericInstance(type);
            types.Add(new TypeRecord { Id = typeId, Namespace = type.ContainingNamespace?.ToDisplayString() ?? "", ContainingType = type.ContainingType?.ToDisplayString() ?? "", Name = type.Name, GenericArity = type.Arity, IsGenericInstance = genericInstance, GenericDefinitionId = genericInstance ? TypeId(type.OriginalDefinition) : "", GenericArguments = genericInstance ? GenericArguments(type) : [], Kind = TypeKindName(type.TypeKind), Accessibility = type.DeclaredAccessibility.ToString(), Signature = type.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat), SourcePath = location.path, SourceLine = location.line, SourceSha256 = location.hash, Origin = genericInstance ? "generic-instance" : location.origin, Classification = Classification(type, location.origin), LayoutKind = oracle is null ? layoutKind : oracle.LayoutKind.ToString().ToLowerInvariant(), DeclaredSize = declaredSize, Packing = oracle?.Pack ?? packing, Alignment = oracle?.Alignment, EffectiveSize = oracle?.Size, EffectiveStride = oracle?.Stride, LayoutEvidence = oracle is null ? "requires-unmanaged-layout-oracle" : oracle.Evidence, StrideEvidence = oracle is null ? "requires-unmanaged-layout-oracle" : oracle.Evidence, LayoutSizeEvidence = oracle?.SizeEvidence ?? "", LayoutStrideEvidence = oracle?.StrideEvidence ?? "", LayoutAlignmentEvidence = oracle?.AlignmentEvidence ?? "", LayoutSizeFailure = oracle?.SizeFailure ?? "", LayoutStrideFailure = oracle?.StrideFailure ?? "", LayoutAlignmentFailure = oracle?.AlignmentFailure ?? "", LayoutFieldOffsetFailures = oracle?.FieldOffsetFailures ?? new(StringComparer.Ordinal), BaseTypes = directBases, Inheritance = inheritance, BindingKind = typeBinding.Kind, BindingSignature = typeBinding.Signature, BindingAddress = typeBinding.Address, RelativeFollowOffsets = typeBinding.Offsets, VtableFunctionCount = typeBinding.FunctionCount, GenericConstraints = Constraints(type), EnumUnderlyingType = type.TypeKind == TypeKind.Enum ? type.EnumUnderlyingType?.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat) ?? "" : "", Attributes = displayAttrs });
            IEnumerable<ISymbol> typeMembers = genericInstance
                ? CollectMembers(type).Where(static member => member is IFieldSymbol field && !field.IsStatic)
                : CollectMembers(type);
            foreach (ISymbol member in typeMembers.OrderBy(SymbolId, StringComparer.Ordinal))
            {
                string memberId = MemberId(type, member);
                if (!memberIds.Add(memberId)) throw new InvalidOperationException("duplicate member identity: " + memberId + " owner=" + TypeDisplay(type) + " member=" + member.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat) + " kind=" + member.Kind);
                MemberRecord? item = Member(compilation, type, member, typeId, hashes, oracle, memberId, out UnsupportedRecord? issue);
                if (item is not null)
                {
                    members.Add(item);
                    semanticSymbols[memberId] = member;
                    if (issue is not null) unsupported.Add(issue);
                }
            }
        }
        foreach (TypeRecord type in types)
            type.DependencyEdges = members.Where(member => member.ContainingTypeId == type.Id)
                .SelectMany(static member => member.DependencyEdges.Where(static edge => edge.Kind is not "behavior" and not "signature"))
                .Concat(type.Inheritance.Select(edge => new DependencyEdgeRecord { Kind = "by-value", TargetId = edge.BaseTypeId, TypeDisplay = edge.BaseTypeId, Shape = "base" }))
                .GroupBy(edge => (edge.Kind, edge.TargetId, edge.TypeDisplay, edge.Shape))
                .Select(group => group.First())
                .OrderBy(edge => edge.Kind, StringComparer.Ordinal)
                .ThenBy(edge => edge.TargetId, StringComparer.Ordinal)
                .ToList();
        var memberById = members.ToDictionary(static member => member.Id, StringComparer.Ordinal);
        IReadOnlyList<NativeHelperBody> helperBodies = SemanticHelpers.Capture(compilation, semanticSymbols, memberById);
        foreach (NativeHelperBody helper in helperBodies.Where(static body => body.Status == "unsupported"))
            unsupported.Add(new UnsupportedRecord { SymbolId = helper.MemberId, Category = "helper-body", Reason = helper.UnsupportedReason, SourcePath = helper.SourcePath, SourceLine = helper.SourceLine });

        foreach (SourceInventory source in inventory.Where(static x => x.Disposition is "compiled-api-input" or "compiled-runtime-input"))
            if (!SourceSeen(source, compilation)) unsupported.Add(new UnsupportedRecord { SymbolId = source.Path, Category = "source", Reason = "source compiled but produced no declared symbol; retained in inventory", SourcePath = source.Path });
        var diagnostics = compilation.GetDiagnostics().Where(static d => d.Severity == DiagnosticSeverity.Error).Select(static d => d.ToString()).OrderBy(static x => x, StringComparer.Ordinal).ToList();
        var generatedNames = generated.Select(static x => x.FilePath).OrderBy(static x => x, StringComparer.Ordinal).ToList();
        string roslynPath = environment.RoslynPath;
        var toolchain = environment.ReferenceAssemblies().Concat([environment.RoslynPath, environment.RoslynCSharpPath]).Distinct(StringComparer.Ordinal).OrderBy(static x => x, StringComparer.Ordinal).Select(path => new ToolchainFile { Kind = path.Contains("Roslyn", StringComparison.Ordinal) ? "roslyn" : "reference-assembly", Path = path, Sha256 = Repository.Sha(File.ReadAllBytes(path)) }).ToList();
        var closedGenericLayouts = genericInstances
            .Where(type => observations.ContainsKey(LayoutOracle.ObservationKey(type)))
            .Select(type =>
            {
                LayoutObservation observation = observations[LayoutOracle.ObservationKey(type)];
                return new ClosedGenericLayoutRecord { TypeId = TypeId(type), GenericDefinitionId = TypeId(type.OriginalDefinition), GenericArguments = GenericArguments(type), TypeDisplay = LayoutOracle.ObservationKey(type), Size = observation.Size, Stride = observation.Stride, Alignment = observation.Alignment, Pack = observation.Pack, LayoutKind = observation.LayoutKind.ToString().ToLowerInvariant(), FieldOffsets = observation.FieldOffsets, FieldTypes = GenericFieldTypes(type), Evidence = observation.Evidence, SizeEvidence = observation.SizeEvidence, StrideEvidence = observation.StrideEvidence, AlignmentEvidence = observation.AlignmentEvidence, SizeFailure = observation.SizeFailure, StrideFailure = observation.StrideFailure, AlignmentFailure = observation.AlignmentFailure, FieldOffsetFailures = observation.FieldOffsetFailures };
            })
            .OrderBy(static record => record.TypeDisplay, StringComparer.Ordinal)
            .ToList();
        var typeById = types.ToDictionary(static type => type.Id, StringComparer.Ordinal);
        var nativeBodies = helperBodies.Where(body => typeById.TryGetValue(members.First(member => member.Id == body.MemberId).ContainingTypeId, out TypeRecord? type) && type.Classification is "native-source" or "native-generated").ToList();
        var classCounts = nativeBodies
            .GroupBy(body => (SourceClass: members.First(member => member.Id == body.MemberId).ContainingTypeId, body.Origin))
            .Select(group => new SemanticCaptureClassCount { SourceClass = group.Key.SourceClass, Origin = group.Key.Origin, Eligible = group.Count(body => body.Status == "supported"), Unsupported = group.Count(body => body.Status != "supported") })
            .OrderBy(record => record.SourceClass, StringComparer.Ordinal).ThenBy(record => record.Origin, StringComparer.Ordinal).ToList();
        string semanticHash = Repository.Sha(string.Join("\n", helperBodies.Select(body => body.MemberId + "|" + body.BodySha256 + "|" + body.Status + "|" + body.UnsupportedReason + "|" + string.Join(",", body.Nodes.Select(node => node.NodeId + ":" + node.Kind + ":" + node.FieldId + ":" + node.MethodId))).OrderBy(static value => value, StringComparer.Ordinal)));
        return new IrDocument { CloneCommit = Repository.PinnedCommit, RoslynAssemblyVersion = typeof(CSharpCompilation).Assembly.GetName().Version?.ToString() ?? "", RoslynAssemblySha256 = Repository.Sha(File.ReadAllBytes(roslynPath)), RoslynAssemblyPath = roslynPath, DotnetSdk = environment.SdkVersion, ReferencePack = environment.ReferencePackVersion, ReferencePackPath = environment.ReferencePackPath, Toolchain = toolchain, Sources = inventory.ToList(), Types = types, Members = members, Unsupported = unsupported.OrderBy(static x => x.SymbolId, StringComparer.Ordinal).ThenBy(static x => x.Category, StringComparer.Ordinal).ToList(), ClosedGenericLayouts = closedGenericLayouts, NativeHelperBodies = helperBodies.ToList(), SemanticCapture = new SemanticCaptureRecord { EligibleHelpers = nativeBodies.Count(body => body.Status == "supported"), UnsupportedHelpers = nativeBodies.Count(body => body.Status != "supported"), SemanticIrSha256 = semanticHash, Classes = classCounts }, Capture = new CaptureRecord { InputSourceTrees = compilation.SyntaxTrees.Count() - generated.Count - 1, GeneratedSourceTrees = generated.Count, GeneratedFiles = generatedNames, CompilerDiagnostics = diagnostics, GeneratorDiagnostics = generatorDiagnostics.Select(static x => x.ToString()).OrderBy(static x => x, StringComparer.Ordinal).ToList(), Types = types.Count(x => !x.IsGenericInstance), Members = members.Count(x => string.IsNullOrEmpty(x.GenericDefinitionMemberId)), GenericInstanceTypes = types.Count(x => x.IsGenericInstance), GenericInstanceMembers = members.Count(x => !string.IsNullOrEmpty(x.GenericDefinitionMemberId)), GeneratedTypes = types.Count(x => x.Origin == "generated"), GeneratedMembers = members.Count(x => x.Origin == "generated"), Unsupported = unsupported.Count } };
    }

    internal static IrDocument BuildRegressionIr(CSharpCompilation compilation, string assemblyPath)
    {
        var symbols = new List<INamedTypeSymbol>();
        CollectTypes(compilation.Assembly.GlobalNamespace, symbols);
        SyntaxTree source = compilation.SyntaxTrees.Single();
        string sourcePath = Path.GetFileName(source.FilePath);
        string sourceText = source.GetText().ToString();
        var inventory = new[] { new SourceInventory { Path = sourcePath, Sha256 = Repository.Sha(sourceText), Origin = "source", Disposition = "compiled-api-input", Bytes = sourceText.Length } };
        var hashes = inventory.ToDictionary(static item => item.Path, static item => item.Sha256, StringComparer.Ordinal);
        IReadOnlyDictionary<string, LayoutObservation> observations = LayoutOracle.Observe([assemblyPath], symbols);
        return BuildIr(compilation, [], hashes, inventory, [], symbols, observations, EnvironmentInfo.Discover());
    }

    private static IEnumerable<ISymbol> CollectMembers(INamedTypeSymbol type)
    {
        var seen = new HashSet<ISymbol>(SymbolEqualityComparer.Default);
        foreach (ISymbol member in type.GetMembers())
        {
            if (member is INamedTypeSymbol) continue;
            if (seen.Add(member)) yield return member;
            if (member is IPropertySymbol property)
            {
                if (property.GetMethod is not null && seen.Add(property.GetMethod)) yield return property.GetMethod;
                if (property.SetMethod is not null && seen.Add(property.SetMethod)) yield return property.SetMethod;
            }
            if (member is IEventSymbol @event)
            {
                if (@event.AddMethod is not null && seen.Add(@event.AddMethod)) yield return @event.AddMethod;
                if (@event.RemoveMethod is not null && seen.Add(@event.RemoveMethod)) yield return @event.RemoveMethod;
            }
        }
    }

    private static MemberRecord? Member(CSharpCompilation compilation, INamedTypeSymbol type, ISymbol symbol, string typeId, IReadOnlyDictionary<string, string> hashes, LayoutObservation? oracle, string memberId, out UnsupportedRecord? issue)
    {
        issue = null; var location = LocationOf(symbol, hashes); string body = Body(symbol); string bodyHash = body.Length == 0 ? "" : Repository.Sha(body); var attrs = Attributes(symbol.GetAttributes());
        var binding = Binding(symbol); var method = symbol as IMethodSymbol; string memberType = MemberType(symbol); string returnType = method?.ReturnType.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat) ?? memberType;
        int? offset = null; bool offsetVerified = false;
        if (symbol is IFieldSymbol field && !field.IsStatic)
        {
            if (oracle?.FieldOffsets.TryGetValue(field.MetadataName, out int knownOffset) == true) { offset = knownOffset; offsetVerified = true; }
            else offset = AttributeCtorInt(symbol.GetAttributes(), "FieldOffsetAttribute");
        }
        int? length = symbol is IFieldSymbol fixedField && FixedArray.Match(fixedField.Type.Name) is Match match && match.Success ? int.Parse(match.Groups["n"].Value) : null;
        string translation = binding.Kind != "none" ? "binding-descriptor" : body.Length == 0 ? "declaration" : "unsupported-body";
        string? constant = symbol is IFieldSymbol constantField && constantField.HasConstantValue ? Constant(constantField.ConstantValue) : null;
        ITypeSymbol? symbolType = symbol switch { IFieldSymbol f => f.Type, IPropertySymbol p => p.Type, IMethodSymbol m => m.ReturnType, IEventSymbol e => e.Type, _ => null };
        List<string> bodyDependencies = BodyDependencies(compilation, symbol);
        bool noStorageDependency = symbol is IFieldSymbol storageField && storageField.IsStatic;
        return new MemberRecord { Id = memberId, GenericDefinitionMemberId = IsGenericInstance(type) ? SymbolId(symbol.OriginalDefinition) : "", ContainingTypeId = typeId, Name = symbol.Name, Kind = symbol.Kind == SymbolKind.Method && method?.MethodKind is MethodKind.PropertyGet or MethodKind.PropertySet or MethodKind.EventAdd or MethodKind.EventRemove ? "Accessor" : symbol.Kind.ToString(), MethodKind = method?.MethodKind.ToString() ?? "", Accessibility = symbol.DeclaredAccessibility.ToString(), Signature = symbol.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat), Type = memberType, TypeShape = TypeShape(symbolType), IsPointer = symbolType is IPointerTypeSymbol or IFunctionPointerTypeSymbol, ElementType = ElementType(symbolType), FunctionPointerCallingConvention = FunctionPointerConvention(symbolType), SourcePath = location.path, SourceLine = location.line, SourceSha256 = location.hash, Origin = IsGenericInstance(type) ? "generic-instance" : location.origin, BodySha256 = bodyHash, BindingKind = binding.Kind, RelativeFollow = binding.Offsets.Count == 0 ? null : string.Join(",", binding.Offsets), RelativeFollowOffsets = binding.Offsets, AutoRelativeFollow = binding.AutoFollow, VtableSlot = binding.Slot, StaticIndirection = binding.Indirection, FieldOffset = offset, FieldOffsetVerified = offsetVerified, FixedLength = length, Translation = translation, Attributes = attrs, Dependencies = bodyDependencies, DependencyEdges = TypeDependencies(symbolType, method, noStorageDependency || constant is not null).Concat(bodyDependencies.Select(dependency => new DependencyEdgeRecord { Kind = "behavior", TargetId = dependency, TypeDisplay = dependency, Shape = "body" })).ToList(), Parameters = method is null ? [] : method.Parameters.Select(Parameter).ToList(), ReturnType = returnType, CallingConvention = method is null ? "" : CallingConvention(symbolType), IsStatic = method?.IsStatic ?? symbol.IsStatic, ConstantValue = constant, BindingAddress = binding.Address, BindingSignature = binding.Signature };
    }

    private sealed record BindingData(string Kind, string? Address, string? Signature, List<int> Offsets, bool AutoFollow, int? Slot, bool? Indirection);
    private static BindingData Binding(ISymbol symbol)
    {
        foreach (AttributeData attr in symbol.GetAttributes())
        {
            string name = attr.AttributeClass?.Name ?? "";
            if (name == "MemberFunctionAttribute") { List<int>? offsets = OffsetArgument(attr, 1); return new("member", StringArgument(attr, 0), NormalizedBinding(symbol, attr, "member"), offsets ?? [], offsets is null, null, null); }
            if (name == "VirtualFunctionAttribute") return new("virtual", null, NormalizedBinding(symbol, attr, "virtual"), [], false, IntArgument(attr, 0), null);
            if (name == "StaticAddressAttribute") { List<int>? offsets = OffsetArgument(attr, 1); return new("static-address", StringArgument(attr, 0), NormalizedBinding(symbol, attr, "static-address"), offsets ?? [], offsets is null, null, BoolArgument(attr, 2)); }
        }
        return new("none", null, null, [], false, null, null);
    }

    private static ParameterRecord Parameter(IParameterSymbol parameter) => new() { Name = parameter.Name, Type = parameter.Type.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat), TypeShape = TypeShape(parameter.Type), RefKind = parameter.RefKind.ToString(), IsOptional = parameter.IsOptional, DefaultValue = parameter.HasExplicitDefaultValue ? Constant(parameter.ExplicitDefaultValue) : null };
    private static string TypeShape(ITypeSymbol? type) => type switch { null => "", IPointerTypeSymbol pointer => "pointer(" + TypeShape(pointer.PointedAtType) + ")", IArrayTypeSymbol array => "array(" + array.Rank + "," + TypeShape(array.ElementType) + ")", IFunctionPointerTypeSymbol function => "function-pointer(" + function.Signature.CallingConvention + ";" + string.Join(",", function.Signature.Parameters.Select(p => p.RefKind + ":" + TypeShape(p.Type))) + ")->" + TypeShape(function.Signature.ReturnType), _ => type.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat) };
    private static string CallingConvention(ITypeSymbol? type) => type is IFunctionPointerTypeSymbol pointer ? pointer.Signature.CallingConvention.ToString() : "managed-default";
    private static string FunctionPointerConvention(ITypeSymbol? type) => type is IFunctionPointerTypeSymbol pointer ? pointer.Signature.CallingConvention.ToString() : "";
    private static string ElementType(ITypeSymbol? type) => type switch { IPointerTypeSymbol pointer => TypeShape(pointer.PointedAtType), IArrayTypeSymbol array => TypeShape(array.ElementType), IFunctionPointerTypeSymbol function => TypeShape(function.Signature.ReturnType), _ => "" };
    private static string MemberType(ISymbol symbol) => symbol switch { IFieldSymbol field => field.Type.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat), IPropertySymbol property => property.Type.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat), IMethodSymbol method => method.ReturnType.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat), IEventSymbol @event => @event.Type.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat), _ => "" };

    private static string SymbolId(ISymbol symbol) => DocumentationCommentId.CreateDeclarationId(symbol) ?? symbol.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat);
    private static bool IsGenericInstance(INamedTypeSymbol type) => type.IsGenericType && !type.IsDefinition && !type.IsUnboundGenericType && !ContainsTypeParameter(type);
    private static string TypeDisplay(ITypeSymbol type) => type.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat);
    private static string TypeId(INamedTypeSymbol type)
        => IsGenericInstance(type) ? "T:generic-instance:" + Repository.Sha(TypeDisplay(type)) : SymbolId(type);
    private static string TypeSortKey(INamedTypeSymbol type) => TypeId(type);
    private static string MemberId(INamedTypeSymbol owner, ISymbol member)
        => IsGenericInstance(owner) ? "M:generic-instance:" + Repository.Sha(TypeDisplay(owner) + "::" + SymbolId(member)) : SymbolId(member);
    private static List<string> GenericArguments(INamedTypeSymbol type)
        => (type.ContainingType is null ? [] : GenericArguments(type.ContainingType)).Concat(OwnTypeArguments(type).Select(TypeDisplay)).ToList();
    private static IEnumerable<ITypeSymbol> OwnTypeArguments(INamedTypeSymbol type)
    {
        int ownCount = type.Arity;
        IReadOnlyList<ITypeSymbol> arguments = type.TypeArguments;
        int start = Math.Max(0, arguments.Count - ownCount);
        for (int index = start; index < arguments.Count; index++) yield return arguments[index];
    }
    private static Dictionary<string, string> GenericFieldTypes(INamedTypeSymbol type)
        => type.GetMembers().OfType<IFieldSymbol>().Where(static field => !field.IsStatic).ToDictionary(static field => field.Name, static field => TypeDisplay(field.Type), StringComparer.Ordinal);
    private static bool ContainsTypeParameter(ITypeSymbol type)
    {
        if (type.TypeKind == TypeKind.TypeParameter) return true;
        if (type is IPointerTypeSymbol pointer) return ContainsTypeParameter(pointer.PointedAtType);
        if (type is IArrayTypeSymbol array) return ContainsTypeParameter(array.ElementType);
        return type is INamedTypeSymbol named && (named.TypeArguments.Any(ContainsTypeParameter) || (named.ContainingType is not null && ContainsTypeParameter(named.ContainingType)));
    }
    private static string[] ReferenceAssemblies(string shadow) => EnvironmentInfo.Discover().ReferenceAssemblies().ToArray();
    private static IEnumerable<ISourceGenerator> LoadGenerators(string shadow, string targetFramework)
    {
        foreach (string path in new[] { Path.Combine(shadow, "bin", "Generators", targetFramework, "Generators.dll"), Path.Combine(shadow, "bin", "Interop", targetFramework, "Interop.dll") })
        {
            Assembly assembly = Assembly.LoadFrom(path);
            foreach (Type type in assembly.GetTypes().Where(static x => !x.IsAbstract && typeof(IIncrementalGenerator).IsAssignableFrom(x))) yield return ((IIncrementalGenerator)Activator.CreateInstance(type)!).AsSourceGenerator();
        }
    }

    private static IEnumerable<string> SdkGeneratedSources(string shadow) { string root = Path.Combine(shadow, "Generated"); if (!Directory.Exists(root)) yield break; foreach (string path in Directory.EnumerateFiles(root, "*.cs", SearchOption.AllDirectories).OrderBy(static x => x, StringComparer.Ordinal)) if (path.Contains("Microsoft.Interop.LibraryImportGenerator", StringComparison.Ordinal) || path.Contains("System.Text.Json.SourceGeneration", StringComparison.Ordinal)) yield return path; }
    private static void CollectTypes(INamespaceSymbol ns, List<INamedTypeSymbol> result) { foreach (INamedTypeSymbol type in ns.GetTypeMembers()) CollectType(type, result); foreach (INamespaceSymbol child in ns.GetNamespaceMembers()) CollectTypes(child, result); }
    private static void CollectType(INamedTypeSymbol type, List<INamedTypeSymbol> result) { result.Add(type); foreach (INamedTypeSymbol child in type.GetTypeMembers()) CollectType(child, result); }
    private static string TypeKindName(TypeKind kind) => kind.ToString().ToLowerInvariant();
    private static string Classification(INamedTypeSymbol type, string origin)
    {
        string ns = type.ContainingNamespace?.ToDisplayString() ?? "";
        if (ns.StartsWith("FFXIVClientStructs.", StringComparison.Ordinal)) return origin == "source" ? "native-source" : "native-generated";
        if (ns.StartsWith("InteropGenerator.Runtime", StringComparison.Ordinal)) return "runtime-support";
        return "compiler-infrastructure";
    }

    private static List<DependencyEdgeRecord> TypeDependencies(ITypeSymbol? returnType, IMethodSymbol? method, bool noStorageDependency = false)
    {
        var result = new List<DependencyEdgeRecord>();
        if (noStorageDependency) return result;
        if (method is null) AddTypeDependency(returnType, "by-value", result);
        else
        {
            AddTypeDependency(method.ReturnType, "signature", result);
            foreach (IParameterSymbol parameter in method.Parameters) AddTypeDependency(parameter.Type, "signature", result);
        }
        return result;
    }

    private static void AddTypeDependency(ITypeSymbol? type, string kind, List<DependencyEdgeRecord> result)
    {
        if (type is null || type.SpecialType == SpecialType.System_Void) return;
        switch (type)
        {
            case IPointerTypeSymbol pointer:
                AddTypeDependency(pointer.PointedAtType, "indirection", result);
                return;
            case IArrayTypeSymbol array:
                AddTypeDependency(array.ElementType, "by-value", result);
                return;
            case IFunctionPointerTypeSymbol function:
                AddTypeDependency(function.Signature.ReturnType, "signature", result);
                foreach (IParameterSymbol parameter in function.Signature.Parameters) AddTypeDependency(parameter.Type, "signature", result);
                return;
            case INamedTypeSymbol named:
                bool pointerWrapper = named.ContainingNamespace?.ToDisplayString().StartsWith("InteropGenerator.Runtime", StringComparison.Ordinal) == true && named.Name is "Pointer" or "CStringPointer";
                string edgeKind = pointerWrapper ? "indirection" : kind;
                result.Add(new DependencyEdgeRecord { Kind = edgeKind, TargetId = TypeId(named), TypeDisplay = TypeDisplay(named), Shape = named.IsGenericType ? "generic" : "named" });
                foreach (ITypeSymbol argument in named.TypeArguments) AddTypeDependency(argument, "signature", result);
                return;
        }
    }
    private static string NormalizedBinding(ISymbol symbol, AttributeData attr, string kind)
        => $"{kind};symbol={SymbolId(symbol)};address={StringArgument(attr, 0) ?? ""};follow=[{string.Join(",", OffsetArgument(attr, 1) ?? [])}];slot={(kind == "virtual" ? IntArgument(attr, 0).ToString(System.Globalization.CultureInfo.InvariantCulture) : "")};pointer={(BoolArgument(attr, 2)?.ToString().ToLowerInvariant() ?? "false")};signature={symbol.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat)}";

    private sealed record TypeBindingData(string Kind, string? Address, string? Signature, List<int> Offsets, int? FunctionCount);
    private static TypeBindingData TypeBinding(INamedTypeSymbol type)
    {
        AttributeData? attr = type.GetAttributes().FirstOrDefault(x => x.AttributeClass?.Name == "VirtualTableAttribute");
        if (attr is null) return new("none", null, null, [], null);
        return new("virtual-table", StringArgument(attr, 0), NormalizedBinding(type, attr, "virtual-table"), OffsetArgument(attr, 1) ?? [], attr.ConstructorArguments.Length > 2 ? Convert.ToInt32(attr.ConstructorArguments[2].Value) : null);
    }

    private static IEnumerable<(INamedTypeSymbol parent, int offset)> DirectInherits(INamedTypeSymbol type)
    {
        foreach (AttributeData attr in type.GetAttributes().Where(static x => x.AttributeClass?.Name.StartsWith("InheritsAttribute", StringComparison.Ordinal) == true))
            if (attr.AttributeClass is INamedTypeSymbol attrType && attrType.TypeArguments.Length == 1)
                yield return ((INamedTypeSymbol)attrType.TypeArguments[0], IntArgument(attr, 0));
    }

    private static List<InheritanceRecord> Inheritance(INamedTypeSymbol type, IReadOnlyDictionary<string, LayoutObservation> observations)
    {
        var result = new List<InheritanceRecord>(); var active = new HashSet<string>(StringComparer.Ordinal);
        void Walk(INamedTypeSymbol current, string path, bool declared, int order, int baseOffset)
        {
            if (!active.Add(TypeId(current))) return;
            int localOrder = 0;
            int cursor = 0;
            foreach ((INamedTypeSymbol parent, int requestedOffset) in DirectInherits(current))
            {
                int effective = requestedOffset != 0 ? requestedOffset : cursor;
                string next = path.Length == 0 ? TypeId(parent) : path + "->" + TypeId(parent);
                int? effectiveValue = observations.ContainsKey(LayoutOracle.ObservationKey(parent)) ? baseOffset + effective : null;
                result.Add(new InheritanceRecord { BaseTypeId = TypeId(parent), Path = next, Order = order == 0 ? localOrder : order + localOrder, Declared = declared, ParentOffset = requestedOffset, EffectiveOffset = effectiveValue });
                Walk(parent, next, false, order == 0 ? localOrder : order + localOrder, baseOffset + effective);
                if (observations.TryGetValue(LayoutOracle.ObservationKey(parent), out LayoutObservation? parentLayout) && parentLayout.Size is int parentSize) cursor = effective + parentSize;
                else cursor = effective;
                localOrder++;
            }
            active.Remove(TypeId(current));
        }
        Walk(type, "", true, 0, 0); return result;
    }
    private static List<GenericConstraintRecord> Constraints(INamedTypeSymbol type) => type.TypeParameters.Where(static x => x.ConstraintTypes.Length != 0 || x.HasReferenceTypeConstraint || x.HasValueTypeConstraint || x.HasConstructorConstraint).Select(static x => new GenericConstraintRecord { Parameter = x.Name, Constraints = x.ConstraintTypes.Select(y => y.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat) ?? "").Concat(x.HasReferenceTypeConstraint ? ["class"] : []).Concat(x.HasValueTypeConstraint ? ["struct"] : []).Concat(x.HasConstructorConstraint ? ["new()"] : []).OrderBy(static y => y, StringComparer.Ordinal).ToList() }).ToList();
    private static List<string> Attributes(ImmutableArray<AttributeData> attrs) => attrs.Select(static x => x.ToString() ?? "").OrderBy(static x => x, StringComparer.Ordinal).ToList();
    private static string Layout(List<string> attrs) => attrs.FirstOrDefault(static x => x.Contains("LayoutKind.Explicit", StringComparison.Ordinal)) is not null ? "explicit" : attrs.FirstOrDefault(static x => x.Contains("StructLayout", StringComparison.Ordinal)) is not null ? "sequential" : "auto";
    private static int? DeclaredSize(ImmutableArray<AttributeData> attrs) => NamedInt(attrs, "Size");
    private static int? Packing(ImmutableArray<AttributeData> attrs) => NamedInt(attrs, "Pack");
    private static int? NamedInt(ImmutableArray<AttributeData> attrs, string name) { AttributeData? attr = attrs.FirstOrDefault(x => x.AttributeClass?.Name is "StructLayoutAttribute" or "StructLayout"); foreach (var pair in attr?.NamedArguments ?? []) if (pair.Key == name && pair.Value.Value is int value) return value; return null; }
    private static int? AttributeCtorInt(ImmutableArray<AttributeData> attrs, string name) => attrs.FirstOrDefault(x => x.AttributeClass?.Name == name)?.ConstructorArguments.FirstOrDefault().Value as int?;
    private static int IntArgument(AttributeData attr, int index) => attr.ConstructorArguments.Length > index && attr.ConstructorArguments[index].Value is { } value ? Convert.ToInt32(value) : 0;
    private static bool? BoolArgument(AttributeData attr, int index) => attr.ConstructorArguments.Length > index && attr.ConstructorArguments[index].Value is { } value ? Convert.ToBoolean(value) : null;
    private static string? StringArgument(AttributeData attr, int index) => attr.ConstructorArguments.Length > index ? attr.ConstructorArguments[index].Value?.ToString() : null;
    private static List<int> IntArrayArgument(AttributeData attr, int index) => attr.ConstructorArguments.Length <= index || attr.ConstructorArguments[index].Kind != TypedConstantKind.Array ? [] : attr.ConstructorArguments[index].Values.Select(static x => Convert.ToInt32(x.Value)).ToList();
    private static List<int>? OffsetArgument(AttributeData attr, int index)
    {
        if (attr.ConstructorArguments.Length <= index) return null;
        TypedConstant value = attr.ConstructorArguments[index];
        if (value.Kind == TypedConstantKind.Array) return value.Values.Select(static x => Convert.ToInt32(x.Value)).ToList();
        return value.Value is null ? null : [Convert.ToInt32(value.Value)];
    }
    private static string Constant(object? value) => value switch { null => "null", string text => "\"" + text.Replace("\"", "\\\"", StringComparison.Ordinal) + "\"", char character => "'" + character + "'", bool boolean => boolean ? "true" : "false", _ => Convert.ToString(value, System.Globalization.CultureInfo.InvariantCulture) ?? "" };

    private static string Body(ISymbol symbol)
    {
        foreach (SyntaxReference reference in symbol.DeclaringSyntaxReferences)
        {
            SyntaxNode node = reference.GetSyntax();
            string? body = node switch { BaseMethodDeclarationSyntax method => method.Body?.ToFullString() ?? method.ExpressionBody?.ToFullString(), AccessorDeclarationSyntax accessor => accessor.Body?.ToFullString() ?? accessor.ExpressionBody?.ToFullString(), ArrowExpressionClauseSyntax arrow => arrow.ToFullString(), PropertyDeclarationSyntax property => property.ExpressionBody?.ToFullString(), IndexerDeclarationSyntax indexer => indexer.ExpressionBody?.ToFullString(), _ => null };
            if (!string.IsNullOrEmpty(body)) return body;
        }
        return "";
    }
    private static List<string> BodyDependencies(CSharpCompilation compilation, ISymbol symbol)
    {
        var result = new HashSet<string>(StringComparer.Ordinal);
        foreach (SyntaxReference reference in symbol.DeclaringSyntaxReferences)
        {
            SemanticModel model = compilation.GetSemanticModel(reference.SyntaxTree);
            foreach (SyntaxNode node in reference.GetSyntax().DescendantNodesAndSelf().Where(static x => x is IdentifierNameSyntax or GenericNameSyntax))
                if (model.GetSymbolInfo(node).Symbol is ISymbol dependency && dependency.Kind is not SymbolKind.Local and not SymbolKind.Parameter) result.Add(SymbolId(dependency));
        }
        return result.OrderBy(static x => x, StringComparer.Ordinal).ToList();
    }
    private static (string path, int line, string hash, string origin) LocationOf(ISymbol symbol, IReadOnlyDictionary<string, string> hashes)
    {
        Location location = symbol.Locations.FirstOrDefault(static x => x.IsInSource) ?? (symbol is IFieldSymbol field && field.AssociatedSymbol is not null ? field.AssociatedSymbol.Locations.FirstOrDefault(static x => x.IsInSource) ?? Location.None : Location.None);
        string relative = Normalize(location.SourceTree?.FilePath ?? "");
        string key = hashes.ContainsKey(relative) ? relative :
            relative.Contains("/FFXIVClientStructs/", StringComparison.Ordinal) ? relative[(relative.IndexOf("/FFXIVClientStructs/", StringComparison.Ordinal) + 1)..] :
            relative.Contains("/InteropGenerator.Runtime/", StringComparison.Ordinal) ? relative[(relative.IndexOf("/InteropGenerator.Runtime/", StringComparison.Ordinal) + 1)..] :
            relative.StartsWith("generated://", StringComparison.Ordinal) ? relative : Path.GetFileName(relative);
        bool known = hashes.TryGetValue(key, out string? value);
        string hash = known ? value! : Repository.Sha(location.SourceTree?.GetText().ToString() ?? "");
        int line = location.IsInSource ? location.GetLineSpan().StartLinePosition.Line + 1 : 0;
        return (key, line, hash, known ? "source" : "generated");
    }
    private static bool SourceSeen(SourceInventory source, CSharpCompilation compilation) => compilation.SyntaxTrees.Any(tree => tree.FilePath.Replace('\\', '/').EndsWith(source.Path, StringComparison.Ordinal));
    private static string Normalize(string path) => path.Replace('\\', '/');
    private const string GlobalUsings = "global using System; global using System.Collections.Generic; global using System.IO; global using System.Linq; global using System.Runtime.CompilerServices; global using System.Runtime.InteropServices; global using System.Text; global using System.Threading; global using System.Threading.Tasks;";
}

internal sealed class GlobalOptionsProvider : AnalyzerConfigOptionsProvider
{
    private readonly AnalyzerConfigOptions options = new GlobalOptions();
    public override AnalyzerConfigOptions GlobalOptions => options;
    public override AnalyzerConfigOptions GetOptions(SyntaxTree tree) => options;
    public override AnalyzerConfigOptions GetOptions(AdditionalText textFile) => options;
}

internal sealed class GlobalOptions : AnalyzerConfigOptions
{
    public override bool TryGetValue(string key, out string value) { if (key == "build_property.InteropGenerator_InteropNamespace") { value = "FFXIVClientStructs.Interop.Generated"; return true; } value = ""; return false; }
}
