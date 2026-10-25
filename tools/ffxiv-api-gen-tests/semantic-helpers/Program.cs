using Andromeda.FfxivApiGen;
using System.Globalization;
using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.CSharp.Syntax;

const string source = """
using System;
using System.Runtime.InteropServices;
namespace SemanticFixture;
[StructLayout(LayoutKind.Sequential)] public struct FixedSizeArray4<T> where T : unmanaged { public T A; public T B; public T C; public T D; public T this[int index] => index switch { 0 => A, 1 => B, 2 => C, 3 => D, _ => A }; }
public enum Unknown : short { Zero = 0, One = 1 }
public class Base { protected int BaseValue; public int BaseOffset => BaseValue + 8; }
public class Native : Base, IMarker {
    private int _field;
    private int _otherField;
    private byte _bits;
    private FixedSizeArray4<int> _array;
    [MemberFunction("native", 4)] private int NativeCall(int value = 7) => value;
    public int FieldAlias => _field;
    public int BitGet => _bits & 15;
    public void BitSet(int value) => _bits = (byte)((_bits & ~15) | (value & 15));
    public int Conditional(int value) => value > 0 ? value : 0;
    public Unknown EnumCast(int value) => (Unknown)value;
    public int FixedIndex => _array[2];
    public int OutOfBounds => _array[4];
    public int CallDefault() => NativeCall();
    public int InheritedOffset => BaseOffset + _field;
    public object Unsupported => new object();
    public int Mutation { set => _otherField = value; get => _otherField; }
}
public interface IMarker { }
[AttributeUsage(AttributeTargets.Method)] public sealed class MemberFunctionAttribute(string address, int offset) : Attribute { }
""";
const string generatedSource = """
namespace SemanticFixture.Generated;
public class Forwarded : SemanticFixture.Base { public int Value => BaseOffset + 1; }
""";

SyntaxTree tree = CSharpSyntaxTree.ParseText(source, path: "SemanticFixture.cs");
SyntaxTree generatedTree = CSharpSyntaxTree.ParseText(generatedSource, path: "generated://SemanticFixture.Forwarded.cs");
var references = ((string?)AppContext.GetData("TRUSTED_PLATFORM_ASSEMBLIES"))!.Split(Path.PathSeparator)
    .Select(path => MetadataReference.CreateFromFile(path)).ToArray();
CSharpCompilation compilation = CSharpCompilation.Create("SemanticFixture", [tree, generatedTree], references,
    new CSharpCompilationOptions(OutputKind.DynamicallyLinkedLibrary, allowUnsafe: true, deterministic: true));
IEnumerable<Diagnostic> errors = compilation.GetDiagnostics().Where(diagnostic => diagnostic.Severity == DiagnosticSeverity.Error);
if (errors.Any()) throw new InvalidOperationException(string.Join(Environment.NewLine, errors));

INamedTypeSymbol native = compilation.GetTypeByMetadataName("SemanticFixture.Native")!;
var symbols = native.GetMembers().OfType<IMethodSymbol>().Where(method => method.DeclaringSyntaxReferences.Length != 0).ToDictionary(SymbolId, StringComparer.Ordinal);
var members = symbols.Values.Select(method => new MemberRecord
{
    Id = SymbolId(method),
    Name = method.Name,
    MethodKind = method.MethodKind.ToString(),
    BodySha256 = Repository.Sha(Body(method)),
    SourcePath = "SemanticFixture.cs",
    SourceLine = method.Locations.First().GetLineSpan().StartLinePosition.Line + 1,
    Origin = "source",
    BindingKind = method.Name == "NativeCall" ? "member" : "none",
    ReturnType = method.ReturnType.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat),
    Parameters = method.Parameters.Select(parameter => new ParameterRecord { Name = parameter.Name, Type = parameter.Type.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat), RefKind = parameter.RefKind.ToString(), IsOptional = parameter.IsOptional, DefaultValue = parameter.HasExplicitDefaultValue ? Convert.ToString(parameter.ExplicitDefaultValue, CultureInfo.InvariantCulture) : null }).ToList()
}).ToList();
INamedTypeSymbol generatedType = compilation.GetTypeByMetadataName("SemanticFixture.Generated.Forwarded")!;
IMethodSymbol generatedGetter = generatedType.GetMembers().OfType<IMethodSymbol>().Single(method => method.Name == "get_Value");
members.Add(new MemberRecord { Id = SymbolId(generatedGetter), Name = generatedGetter.Name, MethodKind = generatedGetter.MethodKind.ToString(), BodySha256 = Repository.Sha(Body(generatedGetter)), SourcePath = "generated://SemanticFixture.Forwarded.cs", SourceLine = 3, Origin = "generated", ReturnType = generatedGetter.ReturnType.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat) });

IReadOnlyList<NativeHelperBody> captured = SemanticHelpers.Capture(compilation, members);
NativeHelperBody Get(string name) => captured.Single(body => body.MemberId == SymbolId(symbols.Single(pair => pair.Value.Name == name || pair.Value.Name == "get_" + name || pair.Value.Name == "set_" + name).Value));
Require(Get("FieldAlias").Status == "supported", "field forwarding getter");
Require(Get("BitGet").Nodes.Any(node => node.Kind.StartsWith("binary-", StringComparison.Ordinal)), "bitfield getter operation");
Require(Get("BitSet").Nodes.Any(node => node.FieldId.Contains("_bits", StringComparison.Ordinal)), "bitfield setter field target");
Require(Get("Conditional").Nodes.Any(node => node.Kind == "conditional"), "conditional operation");
Require(Get("EnumCast").Nodes.Any(node => node.Kind == "conversion" && node.Type.Contains("Unknown", StringComparison.Ordinal)), "enum cast operation");
Require(Get("FixedIndex").Nodes.Any(node => node.Kind == "fixed-array-index" && node.FixedArrayIndex == 2 && node.FixedArrayLength == 4), "verified fixed-array index");
Require(Get("OutOfBounds").Status == "unsupported" && Get("OutOfBounds").UnsupportedReason.Contains("bounds", StringComparison.Ordinal), "out-of-bounds rejection");
Require(Get("CallDefault").Nodes.Any(node => node.Kind == "direct-call" && node.DefaultArguments.Any(value => value.StartsWith("value=7", StringComparison.Ordinal))), "native default argument");
Require(Get("Unsupported").Status == "unsupported" && Get("Unsupported").UnsupportedReason.Length != 0, "explicit unsupported reason");
Require(Get("set_Mutation").Nodes.Any(node => node.Kind == "assign" && node.FieldId.Contains("_otherField", StringComparison.Ordinal)), "setter mutation target");
NativeHelperBody alias = Get("FieldAlias");
Require(alias.BodySha256 == members.Single(member => member.Id == alias.MemberId).BodySha256 && alias.BodySha256.Length == 64, "exact body hash binding");
string bitTarget = Get("BitSet").Nodes.Where(node => node.FieldId.Contains("_bits", StringComparison.Ordinal)).Select(node => node.FieldId).Distinct(StringComparer.Ordinal).Single();
string mutationTarget = Get("set_Mutation").Nodes.Where(node => node.FieldId.Contains("_otherField", StringComparison.Ordinal)).Select(node => node.FieldId).Distinct(StringComparer.Ordinal).Single();
Require(!string.Equals(bitTarget, mutationTarget, StringComparison.Ordinal), "mutation target changes field id");
NativeHelperBody generated = captured.Single(body => body.MemberId == SymbolId(generatedGetter));
Require(generated.Origin == "generated" && generated.Status == "supported" && generated.Nodes.Any(node => node.MethodId.Contains("get_BaseOffset", StringComparison.Ordinal)), "generated inherited getter capture");

var fields = new Dictionary<string, NativeFieldMetadata>(StringComparer.Ordinal);
foreach (IFieldSymbol field in native.GetMembers().OfType<IFieldSymbol>())
{
    (int offset, string rustType, int size) = field.Name switch
    {
        "_field" => (0, "i32", 4),
        "_otherField" => (4, "i32", 4),
        "_bits" => (8, "u8", 1),
        "_array" => (20, "[i32; 4]", 16),
        _ => (-1, "", 0)
    };
    if (offset >= 0) fields[SymbolId(field)] = new NativeFieldMetadata { Id = SymbolId(field), SourceType = field.Type.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat), RustName = field.Name.TrimStart('_'), RustType = rustType, Offset = offset, Size = size, FixedLength = field.Name == "_array" ? 4 : 0, ElementSize = field.Name == "_array" ? 4 : 0, ElementRustType = field.Name == "_array" ? "i32" : "" };
}
string unknownType = Get("EnumCast").Nodes.Single(node => node.Kind == "conversion").Type;
var methods = new Dictionary<string, NativeMethodMetadata>(StringComparer.Ordinal)
{
    [SymbolId(symbols.Single(pair => pair.Value.Name == "NativeCall").Value)] = new NativeMethodMetadata { RawPath = "NativeFixture::native_call_raw", ReturnType = "i32", Parameters = [new NativeParameterMetadata { Name = "value", RustType = "i32" }] },
    [SymbolId(compilation.GetTypeByMetadataName("SemanticFixture.Base")!.GetMembers().OfType<IMethodSymbol>().Single(method => method.Name == "get_BaseOffset"))] = new NativeMethodMetadata { RawPath = "NativeFixture::base_offset_raw", SafePath = "NativeFixture::base_offset_from_bytes", ReturnType = "i32" }
};
var types = new Dictionary<string, NativeTypeMetadata>(StringComparer.Ordinal)
{
    [unknownType] = new NativeTypeMetadata { SourceType = unknownType, RustType = "FixtureEnum", IsTransparentEnum = true, FromRawPath = "FixtureEnum::from_raw", RawPath = "raw" }
};
var emissionContext = new SemanticHelperEmissionContext { OwnerRustType = "NativeFixture", Fields = fields, Methods = methods, Types = types };
var rustBodies = new List<string>();
foreach (string name in new[] { "FieldAlias", "BitSet", "Conditional", "EnumCast", "FixedIndex", "CallDefault", "InheritedOffset" })
{
    NativeHelperBody helper = Get(name);
    MemberRecord record = members.Single(member => member.Id == helper.MemberId);
    if (!SemanticHelperEmitter.TryEmit(record, helper, emissionContext, out string rust, out string reason)) throw new InvalidOperationException($"consumer rejected {name}: {reason}");
    rustBodies.Add(rust);
}
NativeHelperBody disabled = new() { MemberId = Get("FieldAlias").MemberId, BodySha256 = Get("FieldAlias").BodySha256, Status = "unsupported", UnsupportedReason = "fixture-disabled" };
Require(!SemanticHelperEmitter.TryEmit(members.Single(member => member.Id == disabled.MemberId), disabled, emissionContext, out _, out string disabledReason) && disabledReason.Contains("pending", StringComparison.Ordinal), "disabled body must fail consumer");
Require(!SemanticHelperEmitter.TryEmit(members.Single(member => member.Id == Get("OutOfBounds").MemberId), Get("OutOfBounds"), emissionContext, out _, out string boundsReason) && boundsReason.Contains("pending", StringComparison.Ordinal), "unsupported bounds body must remain pending");
RunRustConsumerFixture(string.Join(Environment.NewLine, rustBodies));

Console.WriteLine($"semantic helpers: {captured.Count} bodies captured; supported={captured.Count(body => body.Status == "supported")}");

static string SymbolId(ISymbol symbol) => DocumentationCommentId.CreateDeclarationId(symbol) ?? symbol.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat);
static string Body(ISymbol symbol)
{
    SyntaxNode node = symbol.DeclaringSyntaxReferences.Single().GetSyntax();
    return node switch
    {
        BaseMethodDeclarationSyntax method => method.Body?.ToFullString() ?? method.ExpressionBody?.ToFullString() ?? "",
        AccessorDeclarationSyntax accessor => accessor.Body?.ToFullString() ?? accessor.ExpressionBody?.ToFullString() ?? "",
        ArrowExpressionClauseSyntax arrow => arrow.ToFullString(),
        _ => ""
    };
}
static void Require(bool condition, string description)
{
    if (!condition) throw new InvalidOperationException("semantic helper assertion failed: " + description);
}

static void RunRustConsumerFixture(string generated)
{
    string root = Environment.GetEnvironmentVariable("ANDROMEDA_SEMANTIC_TEST_ROOT") ?? Path.Combine(Directory.GetCurrentDirectory(), ".semantic-rust-test");
    Directory.CreateDirectory(root);
    string sourcePath = Path.Combine(root, "semantic_helper_fixture.rs");
    string binaryPath = Path.Combine(root, OperatingSystem.IsWindows() ? "semantic_helper_fixture.exe" : "semantic_helper_fixture");
    string source = """
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FixtureEnum(pub i32);
impl FixtureEnum { pub const fn from_raw(value: i32) -> Self { Self(value) } pub const fn raw(self) -> i32 { self.0 } }
pub struct NativeFixture;
impl NativeFixture {
  unsafe fn native_call_raw(_receiver: *const u8, value: i32) -> i32 { value + 100 }
  unsafe fn base_offset_raw(receiver: *const u8) -> i32 { core::ptr::read_unaligned(receiver.add(16).cast::<i32>()) + 8 }
  fn base_offset_from_bytes(bytes: &[u8]) -> Option<i32> { let value = bytes.get(16..20)?.try_into().ok().map(i32::from_ne_bytes)?; Some(value + 8) }
}
""" + generated + """
fn put(bytes: &mut [u8], offset: usize, value: i32) { bytes[offset..offset + 4].copy_from_slice(&value.to_ne_bytes()); }
fn main() {
  let mut bytes = vec![0u8; 40];
  put(&mut bytes, 0, 41); put(&mut bytes, 4, 99); put(&mut bytes, 16, 3); put(&mut bytes, 20, 10); put(&mut bytes, 24, 20); put(&mut bytes, 28, 77); put(&mut bytes, 32, 40);
  assert_eq!(NativeFixture::field_alias_from_bytes(&mut bytes).unwrap(), 41);
  let before = bytes.clone(); assert!(NativeFixture::bit_set_from_bytes(&mut bytes, 5).is_some()); assert_eq!(bytes[8], 5); assert_eq!(&bytes[..8], &before[..8]); assert_eq!(&bytes[9..], &before[9..]);
  assert_eq!(unsafe { NativeFixture::conditional_raw(bytes.as_ptr(), -1) }, 0);
  assert_eq!(unsafe { NativeFixture::enum_cast_raw(bytes.as_ptr(), 123).raw() }, 123);
  assert_eq!(NativeFixture::fixed_index_from_bytes(&mut bytes).unwrap(), 77);
  assert_eq!(unsafe { NativeFixture::call_default_raw(bytes.as_ptr()) }, 107);
  assert_eq!(unsafe { NativeFixture::inherited_offset_raw(bytes.as_ptr()) }, 52);
}
""";
    File.WriteAllText(sourcePath, source);
    var process = new System.Diagnostics.ProcessStartInfo("rustc") { WorkingDirectory = root, RedirectStandardOutput = true, RedirectStandardError = true, UseShellExecute = false };
    process.ArgumentList.Add("--edition"); process.ArgumentList.Add("2024"); process.ArgumentList.Add(sourcePath); process.ArgumentList.Add("-O"); process.ArgumentList.Add("-o"); process.ArgumentList.Add(binaryPath);
    using System.Diagnostics.Process compiler = System.Diagnostics.Process.Start(process) ?? throw new InvalidOperationException("failed to start rustc semantic helper fixture");
    string compileLog = compiler.StandardOutput.ReadToEnd() + compiler.StandardError.ReadToEnd(); compiler.WaitForExit();
    if (compiler.ExitCode != 0) throw new InvalidOperationException("rust consumer fixture failed to compile: " + compileLog);
    using System.Diagnostics.Process runner = System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo(binaryPath) { WorkingDirectory = root, RedirectStandardOutput = true, RedirectStandardError = true, UseShellExecute = false }) ?? throw new InvalidOperationException("failed to start rust semantic helper fixture");
    string runLog = runner.StandardOutput.ReadToEnd() + runner.StandardError.ReadToEnd(); runner.WaitForExit();
    if (runner.ExitCode != 0) throw new InvalidOperationException("rust consumer fixture failed: " + runLog);
}
