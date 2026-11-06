using System.Text;
using System.Text.RegularExpressions;

namespace Andromeda.FfxivApiGen;

/// A source property projection exists only when every declared accessor has
/// a verified copied-byte implementation. Never count a read/write property
/// merely because its getter happened to be supported.
internal static class SourcePropertyEmitter
{
    internal static bool TryEmit(MemberRecord property, RustTypeInfo owner,
        IReadOnlyDictionary<string, MemberRecord> members, IReadOnlyDictionary<string, NativeHelperBody> bodies, out string code)
    {
        code = "";
        if (!owner.Emitted || !owner.Record.Id.StartsWith("T:", StringComparison.Ordinal) || owner.Record.Origin != "source" || owner.Record.GenericArity != 0 || owner.Record.IsGenericInstance ||
            property.Kind != "Property" || property.Origin != "source" || property.BindingKind != "none" ||
            property.ContainingTypeId != owner.Record.Id || property.TypeShape != property.Type ||
            property.Id != "P:" + owner.Record.Id[2..] + "." + property.Name || !SourceIntegerGetterEmitter.Provenance(property, owner.Record)) return false;
        string? rustType = property.Type switch {
            "bool" => "bool", "byte" => "u8", "sbyte" => "i8", "short" => "i16", "ushort" => "u16",
            "int" => "i32", "uint" => "u32", "long" => "i64", "ulong" => "u64", "float" => "f32", "double" => "f64", "char" => "u16", _ => null
        };
        if (rustType is null) return false;
        List<MemberRecord> accessors = members.Values.Where(m => m.ContainingTypeId == owner.Record.Id &&
            m.Kind == "Accessor" && (m.Name == "get_" + property.Name || m.Name == "set_" + property.Name)).ToList();
        List<MemberRecord> getters = accessors.Where(m => m.MethodKind == "PropertyGet").ToList();
        List<MemberRecord> setters = accessors.Where(m => m.MethodKind == "PropertySet").ToList();
        if (getters.Count != 1 || setters.Count > 1 || accessors.Count != getters.Count + setters.Count) return false;
        MemberRecord getter = getters[0];
        if (getter.Type != property.Type || getter.IsStatic != property.IsStatic || getter.Parameters.Count != 0 || !bodies.TryGetValue(getter.Id, out NativeHelperBody? getBody) ||
            property.BodySha256.Length != 0 && property.BodySha256 != getter.BodySha256) return false;
        bool supported = SourceAliasEmitter.TryEmit(getter, getBody, owner.Record, owner, members, out string getterCode, out _) ||
            SourceBitmaskEmitter.TryEmit(getter, getBody, owner, members, out getterCode) ||
            SourceIntegerGetterEmitter.TryEmit(getter, getBody, owner, members, out getterCode) ||
            SourceFloatGetterEmitter.TryEmit(getter, getBody, owner, members, out getterCode);
        if (!supported || !MethodName(getterCode, out string getName)) return false;
        string? setName = null;
        if (setters.Count == 1)
        {
            MemberRecord setter = setters[0];
            if (setter.Parameters.Count != 1 || setter.Parameters[0].Type != property.Type ||
                !bodies.TryGetValue(setter.Id, out NativeHelperBody? setBody) ||
                !SourceIntegerSetterEmitter.TryEmit(setter, setBody, owner, members, out string setterCode) ||
                !MethodName(setterCode, out string name)) return false;
            setName = name;
        }
        string suffix = RustFormatting.SnakeCase(property.Name) + "_" + Repository.Sha(property.Id)[..10];
        var output = new StringBuilder();
        output.AppendLine(RustFormatting.BoundaryMarker);
        output.AppendLine($"impl {owner.RustPath} {{");
        output.AppendLine($"    {RustFormatting.SourceNameAttribute(property.Name)}");
        output.AppendLine($"    pub fn property_{suffix}_from_bytes(bytes: &[u8]) -> core::option::Option<{rustType}> {{ Self::{getName}(bytes) }}");
        if (setName is not null)
            output.AppendLine($"    pub fn property_{suffix}_in_bytes(bytes: &mut [u8], value: {rustType}) -> core::option::Option<()> {{ Self::{setName}(bytes, value) }}");
        output.AppendLine("}"); code = output.ToString(); return true;
    }

    private static bool MethodName(string code, out string name)
    {
        MatchCollection matches = Regex.Matches(code, @"\bpub fn ([A-Za-z_][A-Za-z0-9_]*)\(", RegexOptions.CultureInvariant);
        name = matches.Count == 1 ? matches[0].Groups[1].Value : "";
        return matches.Count == 1;
    }
}
