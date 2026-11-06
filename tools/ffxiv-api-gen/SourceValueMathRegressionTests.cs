using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.CSharp.Syntax;

namespace Andromeda.FfxivApiGen;

internal static class SourceValueMathRegressionTests
{
    internal static void Run()
    {
        foreach (string body in new[] {
            "=> Add(b: a, a: (a = b));",
            "{ float x = 0; return new Vector2(a.X > 0 ? (x = 1) : (x = 2), x); }"
        })
        {
            string root = Path.Combine(Path.GetTempPath(), "opencode", "andromeda-value-math-" + Guid.NewGuid().ToString("N"));
            Directory.CreateDirectory(root);
            try
            {
                string source = "using System.Runtime.InteropServices; namespace FFXIVClientStructs.FFXIV.Common.Math; " +
                    "[StructLayout(LayoutKind.Explicit, Size=8)] public struct Vector2 { " +
                    "[FieldOffset(0)] public float X; [FieldOffset(4)] public float Y; " +
                    "public Vector2(float x, float y) { X=x; Y=y; } " +
                    "public static Vector2 Add(Vector2 a, Vector2 b) => new Vector2(a.X+b.X,a.Y+b.Y); " +
                    "public static Vector2 CopyValue(Vector2 a) { var copy = a with { X = a.Y }; return new Vector2(a.X, copy.X); } " +
                    "public static float ClampValue(float value) => System.Math.Clamp(value, 0f, 1f); " +
                    "public static float RejectClamp(float value, float low, float high) => System.Math.Clamp(value, low, high); " +
                    "public static float RejectBounds(float value) => System.Math.Clamp(value, 1f, 0f); " +
                    "public static Vector2 Reject(Vector2 a, Vector2 b) " + body + " }";
                File.WriteAllText(Path.Combine(root, "Fixture.cs"), source);
                SyntaxTree tree = CSharpSyntaxTree.ParseText(source, path: "Fixture.cs");
                var references = Directory.GetFiles(Path.GetDirectoryName(typeof(object).Assembly.Location)!, "*.dll").Select(p => MetadataReference.CreateFromFile(p));
                var compilation = CSharpCompilation.Create("ValueMathRegression", [tree], references, new CSharpCompilationOptions(OutputKind.DynamicallyLinkedLibrary));
                SemanticModel model = compilation.GetSemanticModel(tree);
                var declaration = tree.GetRoot().DescendantNodes().OfType<StructDeclarationSyntax>().Single();
                var symbol = (INamedTypeSymbol)model.GetDeclaredSymbol(declaration)!;
                string typeId = DocumentationCommentId.CreateDeclarationId(symbol)!;
                string hash = Repository.Sha(source);
                var ir = new IrDocument { Types = [new TypeRecord {
                    Id = typeId, Name = "Vector2", Namespace = "FFXIVClientStructs.FFXIV.Common.Math", Kind = "struct", Origin = "source",
                    Signature = symbol.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat), LayoutKind = "explicit", DeclaredSize = 8, EffectiveSize = 8,
                    SourcePath = "Fixture.cs", SourceSha256 = hash, SourceLine = 1
                }] };
                foreach (IFieldSymbol field in symbol.GetMembers().OfType<IFieldSymbol>())
                    ir.Members.Add(new MemberRecord {
                        Id = DocumentationCommentId.CreateDeclarationId(field)!, ContainingTypeId = typeId, Name = field.Name,
                        Kind = "Field", Type = "float", TypeShape = "float", Origin = "source", SourcePath = "Fixture.cs", SourceSha256 = hash, SourceLine = 1,
                        FieldOffset = field.Name == "X" ? 0 : 4, FieldOffsetVerified = true
                    });
                foreach (var syntax in tree.GetRoot().DescendantNodes().OfType<BaseMethodDeclarationSyntax>())
                {
                    var method = (IMethodSymbol)model.GetDeclaredSymbol(syntax)!;
                    string result = method.ReturnType.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat);
                    ir.Members.Add(new MemberRecord {
                        Id = DocumentationCommentId.CreateDeclarationId(method)!, ContainingTypeId = typeId, Name = method.Name,
                        Kind = "Method", MethodKind = method.MethodKind.ToString(), Type = result, ReturnType = result, TypeShape = result,
                        IsStatic = method.IsStatic, Origin = "source", SourcePath = "Fixture.cs", SourceSha256 = hash, SourceLine = 1,
                        BodySha256 = Repository.Sha((syntax.Body ?? (SyntaxNode?)syntax.ExpressionBody)!.ToFullString()),
                        Parameters = method.Parameters.Select(p => new ParameterRecord { Name = p.Name, Type = p.Type.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat),
                            TypeShape = p.Type.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat), RefKind = "None" }).ToList()
                    });
                }
                SourceValueMath.Verify(ir, root, typeof(object).Assembly.Location);
                string add = ir.Members.Single(m => m.Name == "Add").Id;
                string reject = ir.Members.Single(m => m.Name == "Reject").Id;
                if (!ir.VerifiedValueMath.ContainsKey(add) || ir.VerifiedValueMath.ContainsKey(reject))
                    throw new InvalidOperationException("value expression purity regression: " + body);
                string copied = ir.Members.Single(m => m.Name == "CopyValue").Id;
                if (!ir.VerifiedValueMath.TryGetValue(copied, out ValueMathPlan? copyPlan) ||
                    !copyPlan.Body.Contains("result[0..4].copy_from_slice(&(v1).to_le_bytes())", StringComparison.Ordinal) ||
                    !copyPlan.Body.Contains("result[4..8].copy_from_slice(&(v2).to_le_bytes())", StringComparison.Ordinal))
                    throw new InvalidOperationException("with changed the original value");
                if (!ir.VerifiedValueMath.ContainsKey(ir.Members.Single(m => m.Name == "ClampValue").Id) ||
                    ir.VerifiedValueMath.ContainsKey(ir.Members.Single(m => m.Name == "RejectClamp").Id) ||
                    ir.VerifiedValueMath.ContainsKey(ir.Members.Single(m => m.Name == "RejectBounds").Id))
                    throw new InvalidOperationException("clamp bounds must be statically valid");
                // A failed second inspection must not retain previously accepted plans.
                ir.Members.RemoveAll(m => m.Name == "Add");
                SourceValueMath.Verify(ir, root, typeof(object).Assembly.Location);
                if (ir.VerifiedValueMath.ContainsKey(add)) throw new InvalidOperationException("stale value plan survived reinspection");
            }
            finally { Directory.Delete(root, recursive: true); }
        }
    }
}
