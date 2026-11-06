namespace Andromeda.FfxivApiGen;

internal static class SourceDefaultConstructorRegressionTests
{
    internal static void Run()
    {
        string root = Path.Combine(Path.GetTempPath(), "constructor-proof-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(root);
        try
        {
            foreach (var (declaration, expected) in new[] {
                ("public struct Value { public int X; }", true),
                ("public struct Value { public const int C = 1; public int X; }", true),
                ("public struct Value { public int X; public Value() { X = 7; } }", false),
                ("public struct Value { public int X = 7; }", false),
                ("public class Value { public int X; }", false) })
            {
                string text = "namespace Fixture; " + declaration;
                File.WriteAllText(Path.Combine(root, "Fixture.cs"), text);
                string hash = Repository.Sha(text);
                var ir = new IrDocument {
                    Types = [new TypeRecord { Id = "T:Fixture.Value", Kind = "struct", Origin = "source", SourcePath = "Fixture.cs", SourceLine = 1, SourceSha256 = hash }],
                    Members = [new MemberRecord { Id = "M:Fixture.Value.#ctor", ContainingTypeId = "T:Fixture.Value", MethodKind = "Constructor", Origin = "source", SourcePath = "Fixture.cs", SourceLine = 1, SourceSha256 = hash }]
                };
                SourceDefaultConstructorEmitter.Verify(ir, root);
                if (ir.VerifiedDefaultConstructors.Contains("M:Fixture.Value.#ctor") != expected)
                    throw new InvalidOperationException("constructor proof regression: " + declaration);
            }
            foreach (string underlying in new[] { "byte", "sbyte", "short", "ushort", "int", "uint", "long", "ulong" })
            {
                string text = $"namespace Fixture; public enum Value : {underlying} {{ First = 1 }}";
                File.WriteAllText(Path.Combine(root, "Fixture.cs"), text);
                foreach (string claimed in new[] { underlying, "decimal" })
                {
                    string hash = Repository.Sha(text);
                    var ir = new IrDocument {
                        Types = [new TypeRecord { Id = "T:Fixture.Value", Kind = "enum", EnumUnderlyingType = claimed, Origin = "source", SourcePath = "Fixture.cs", SourceLine = 1, SourceSha256 = hash }],
                        Members = [new MemberRecord { Id = "M:Fixture.Value.#ctor", ContainingTypeId = "T:Fixture.Value", MethodKind = "Constructor", Origin = "source", SourcePath = "Fixture.cs", SourceLine = 1, SourceSha256 = hash }]
                    };
                    SourceDefaultConstructorEmitter.Verify(ir, root);
                    if (ir.VerifiedDefaultConstructors.Contains("M:Fixture.Value.#ctor") != (claimed == underlying))
                        throw new InvalidOperationException("enum constructor proof regression: " + underlying + "/" + claimed);
                }
            }
        }
        finally { Directory.Delete(root, true); }
    }
}
