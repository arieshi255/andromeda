using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.CSharp.Syntax;

namespace Andromeda.FfxivApiGen;

internal static class SourceDefaultConstructorEmitter
{
    // Read-only semantic inspection: no assembly emission, source generation or build.
    internal static void Verify(IrDocument ir, string clone)
    {
        var records = ir.Types.Where(t => t.Origin == "source").Select(t => (t.SourcePath, t.SourceSha256))
            .Concat(ir.Members.Where(m => m.Origin == "source").Select(m => (m.SourcePath, m.SourceSha256)))
            .Where(x => x.SourcePath.Length != 0).GroupBy(x => x.SourcePath).ToList();
        var trees = new List<SyntaxTree>();
        foreach (var group in records)
        {
            string root = Path.GetFullPath(clone) + Path.DirectorySeparatorChar;
            string path = Path.GetFullPath(Path.Combine(root, group.Key));
            if (!path.StartsWith(root, StringComparison.Ordinal)) throw new InvalidOperationException("source path escapes clone");
            byte[] bytes = File.ReadAllBytes(path);
            string hash = Convert.ToHexString(System.Security.Cryptography.SHA256.HashData(bytes)).ToLowerInvariant();
            if (group.Any(x => x.SourceSha256 != hash)) throw new InvalidOperationException("constructor source hash mismatch: " + group.Key);
            trees.Add(CSharpSyntaxTree.ParseText(System.Text.Encoding.UTF8.GetString(bytes), path: group.Key));
        }
        var compilation = CSharpCompilation.Create("ConstructorInspection", trees,
            [MetadataReference.CreateFromFile(typeof(object).Assembly.Location)],
            new CSharpCompilationOptions(OutputKind.DynamicallyLinkedLibrary, allowUnsafe: true));
        var members = ir.Members.Where(m => m.Origin == "source" && m.MethodKind == "Constructor" && m.Parameters.Count == 0)
            .ToDictionary(m => m.Id, StringComparer.Ordinal);
        var types = ir.Types.ToDictionary(t => t.Id, StringComparer.Ordinal);
        foreach (SyntaxTree tree in trees)
        {
            SemanticModel model = compilation.GetSemanticModel(tree);
            foreach (EnumDeclarationSyntax syntax in tree.GetRoot().DescendantNodes().OfType<EnumDeclarationSyntax>())
            {
                if (model.GetDeclaredSymbol(syntax) is not INamedTypeSymbol symbol ||
                    symbol.GetDocumentationCommentId() is not string typeId || !types.TryGetValue(typeId, out TypeRecord? owner) ||
                    owner.Kind != "enum" || owner.EnumUnderlyingType != symbol.EnumUnderlyingType?.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat)) continue;
                string id = "M:" + typeId[2..] + ".#ctor";
                if (!members.TryGetValue(id, out MemberRecord? member) || member.ContainingTypeId != typeId ||
                    member.BodySha256.Length != 0 || member.SourcePath != owner.SourcePath || member.SourceSha256 != owner.SourceSha256 ||
                    member.SourceLine != owner.SourceLine || owner.SourcePath != tree.FilePath ||
                    syntax.Identifier.GetLocation().GetLineSpan().StartLinePosition.Line + 1 != owner.SourceLine) continue;
                // Every C# enum admits the zero value, even without a named zero
                // enumerator. Emit storage initialization, never an invalid Rust enum.
                ir.VerifiedDefaultConstructors.Add(id);
            }
            foreach (StructDeclarationSyntax syntax in tree.GetRoot().DescendantNodes().OfType<StructDeclarationSyntax>())
            {
                if (model.GetDeclaredSymbol(syntax) is not INamedTypeSymbol symbol || symbol.Arity != 0) continue;
                foreach (IMethodSymbol ctor in symbol.InstanceConstructors.Where(c => c.Parameters.Length == 0 && c.IsImplicitlyDeclared))
                {
                    string? id = ctor.GetDocumentationCommentId();
                    if (id is null || !members.TryGetValue(id, out MemberRecord? member) || !types.TryGetValue(member.ContainingTypeId, out TypeRecord? owner)) continue;
                    if (owner.Id != symbol.GetDocumentationCommentId() || owner.Kind != "struct" || member.BodySha256.Length != 0 ||
                        member.SourcePath != owner.SourcePath || member.SourceSha256 != owner.SourceSha256 || member.SourceLine != owner.SourceLine) continue;
                    // Explicit constructors and instance initializers anywhere in the
                    // source partial type must never be mistaken for default init.
                    bool unsafeDeclaration = symbol.DeclaringSyntaxReferences.Any(reference =>
                    {
                        var declaration = (StructDeclarationSyntax)reference.GetSyntax();
                        return declaration.Members.OfType<ConstructorDeclarationSyntax>().Any(c => c.ParameterList.Parameters.Count == 0 && !c.Modifiers.Any(SyntaxKind.StaticKeyword)) ||
                            declaration.Members.OfType<FieldDeclarationSyntax>().Any(f => !f.Modifiers.Any(SyntaxKind.StaticKeyword) && !f.Modifiers.Any(SyntaxKind.ConstKeyword) && f.Declaration.Variables.Any(v => v.Initializer is not null)) ||
                            declaration.Members.OfType<PropertyDeclarationSyntax>().Any(p => !p.Modifiers.Any(SyntaxKind.StaticKeyword) && p.Initializer is not null);
                    });
                    if (!unsafeDeclaration) ir.VerifiedDefaultConstructors.Add(id);
                }
            }
        }
    }

    internal static bool TryEmit(MemberRecord member, RustTypeInfo owner, out string code)
    {
        code = "";
        TypeRecord type = owner.Record;
        if (!owner.Emitted || type.Kind is not ("struct" or "enum") || type.GenericArity != 0 || type.IsGenericInstance ||
            type.Origin != "source" || member.Origin != "source" || member.MethodKind != "Constructor" ||
            member.IsStatic || member.Parameters.Count != 0 || member.BindingKind != "none" || member.BodySha256.Length != 0 ||
            type.LayoutSizeFailure.Length != 0)
            return false;
        int size;
        if (type.Kind == "enum")
        {
            size = type.EnumUnderlyingType switch { "byte" or "sbyte" => 1, "short" or "ushort" => 2, "int" or "uint" => 4, "long" or "ulong" => 8, _ => 0 };
            if (size == 0 || type.EffectiveSize is int observed && observed != size) return false;
        }
        else
        {
            if (type.EffectiveSize is not int observed || observed <= 0 || type.LayoutSizeEvidence.Length == 0) return false;
            size = observed;
        }
        string name = "default_initialize_" + Repository.Sha(member.Id)[..10] + "_bytes";
        code = $"{RustFormatting.BoundaryMarker}\nimpl {owner.RustPath} {{\n" +
            "    /// Initialize a copied storage image as the implicit C# value-type constructor.\n" +
            "    /// This does not construct a live native object or install a vtable.\n" +
            $"    pub fn {name}(bytes: &mut [u8]) -> core::option::Option<()> {{\n" +
            $"        bytes.get_mut(..{size})?.fill(0);\n        Some(())\n    }}\n}}\n";
        return true;
    }
}
