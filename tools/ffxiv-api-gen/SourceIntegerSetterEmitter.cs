namespace Andromeda.FfxivApiGen;

/// One pure scalar assignment, computed before any storage mutation.
internal static class SourceIntegerSetterEmitter
{
    internal static bool TryEmit(MemberRecord member, NativeHelperBody body, RustTypeInfo owner,
        IReadOnlyDictionary<string, MemberRecord> members, out string code)
    {
        code = "";
        TypeRecord type = owner.Record;
        if (!owner.Emitted || type.Origin != "source" || type.GenericArity != 0 || type.IsGenericInstance ||
            member.ContainingTypeId != type.Id || member.Origin != "source" || member.IsStatic || member.Kind != "Accessor" ||
            member.MethodKind != "PropertySet" || member.Parameters.Count != 1 || member.Parameters[0].RefKind != "None" || member.Parameters[0].TypeShape != member.Parameters[0].Type ||
            member.Type != "void" || member.ReturnType != "void" || member.BindingKind != "none" ||
            !member.Name.StartsWith("set_", StringComparison.Ordinal) || member.Name.Length <= 4 ||
            !SourceIntegerGetterEmitter.Provenance(member, type) || !SourceIntegerGetterEmitter.Hash(member.BodySha256) ||
            body.BodySha256 != member.BodySha256 || body.MemberId != member.Id || body.Origin != member.Origin ||
            body.SourcePath != member.SourcePath || body.SourceLine != member.SourceLine || body.Status != "supported" || body.Nodes.Count is < 3 or > 32)
            return false;
        string inputType = member.Parameters[0].Type;
        string? inputRust = inputType == "bool" ? "bool" : SourceIntegerGetterEmitter.Integers.GetValueOrDefault(inputType)?.Rust;
        if (inputRust is null) return false;
        var nodes = new Dictionary<string, NativeHelperNode>(StringComparer.Ordinal);
        foreach (NativeHelperNode node in body.Nodes)
            if (!nodes.TryAdd(node.NodeId, node)) return false;
        if (!nodes.TryGetValue("0", out NativeHelperNode? root) || root.Kind != "assign" || root.Children.Count != 2 ||
            root.Checked || root.ConstantValue.Length != 0 || root.DefaultArguments.Count != 0 ||
            root.FixedArrayLength is not null || root.FixedArrayIndex is not null || root.WrappingIntent != "native-default-wrapping" ||
            !nodes.TryGetValue(root.Children[0], out NativeHelperNode? target)) return false;
        var renderer = new SourceIntegerGetterEmitter.Renderer(nodes, members, owner, member.Parameters[0]);
        if (!renderer.TryRender(root.Children[0], out var destination) || !renderer.TryRender(root.Children[1], out var value) ||
            destination.Type != value.Type || root.Type != value.Type || renderer.Visited != nodes.Count - 1) return false;
        string write;
        if (target.Kind == "field-read")
        {
            if (root.MethodId.Length != 0 || root.FieldId != target.FieldId || !members.TryGetValue(target.FieldId, out MemberRecord? field) ||
                !SourceIntegerGetterEmitter.Integers.TryGetValue(field.Type, out var integer) || field.FieldOffset is not int offset) return false;
            write = $"bytes.get_mut({offset}..{offset + integer.Bytes})?.copy_from_slice(&new_value.to_le_bytes());\n        Some(())";
        }
        else if (target.Kind == "property-read")
        {
            if (root.FieldId.Length != 0 || !members.TryGetValue(root.MethodId, out MemberRecord? setter) || setter.MethodKind != "PropertySet" ||
                setter.Parameters.Count != 1 || setter.Parameters[0].Type != value.Type ||
                !members.TryGetValue(target.MethodId, out MemberRecord? getter) || setter.Name != "set_" + getter.Name[4..] ||
                !SourceBitfieldAccessorEmitter.TryEmit(setter, owner, members, out _)) return false;
            write = $"Self::{SourceBitfieldAccessorEmitter.AccessorName(setter, true)}(bytes, new_value)";
        }
        else return false;
        string name = RustFormatting.SnakeCase(member.Name[4..]) + "_" + Repository.Sha(member.Id)[..10] + "_in_bytes";
        code = $"{RustFormatting.BoundaryMarker}\nimpl {owner.RustPath} {{\n" +
            $"    {RustFormatting.SourceNameAttribute(member.Name)}\n" +
            $"    pub fn {name}(bytes: &mut [u8], value: {inputRust}) -> core::option::Option<()> {{\n" +
            $"        let new_value = {value.Code};\n        {write}\n    }}\n}}\n";
        return true;
    }
}
