using System.Text.RegularExpressions;

namespace Andromeda.FfxivApiGen;

internal static class RustLowering
{
    public static bool TryField(MemberRecord field, IReadOnlyDictionary<string, RustTypeInfo> types, TypeRecord owner, out string rustType, out string reason)
    {
        if (field.TypeShape.StartsWith("function-pointer(", StringComparison.Ordinal))
        {
            rustType = "u64";
            reason = "";
            return true;
        }
        if (field.FixedLength is > 0)
        {
            string element = GenericArgument(field.Type);
            if (!TryQualifiedType(element, field.ElementType, types, owner, false, out string elementType, out reason)) { rustType = ""; return false; }
            rustType = $"[{elementType}; {field.FixedLength}]";
            return true;
        }
        return TryQualifiedType(field.Type, field.TypeShape, types, owner, false, out rustType, out reason);
    }

    public static bool TryMethodAbi(MemberRecord method, IReadOnlyDictionary<string, RustTypeInfo> types, IReadOnlyDictionary<string, RustTypeInfo> owners, out string abi, out string reason)
    {
        var parameters = new List<string>();
        if (!method.IsStatic)
        {
            if (!owners.TryGetValue(method.ContainingTypeId, out RustTypeInfo? owner)) { abi = ""; reason = "missing-containing-type"; return false; }
            parameters.Add("*mut " + owner.RustPath);
        }
        foreach (ParameterRecord parameter in method.Parameters)
        {
            if (!TryQualifiedType(parameter.Type, parameter.TypeShape, types, null, false, out string type, out reason)) { abi = ""; return false; }
            type = parameter.RefKind switch { "Ref" or "Out" => "*mut " + type, "In" => "*const " + type, _ => type };
            parameters.Add(type);
        }
        if (!TryQualifiedType(method.ReturnType, method.TypeShape, types, null, true, out string result, out reason)) { abi = ""; return false; }
        abi = $"unsafe extern \"C\" fn({string.Join(", ", parameters)}) -> {result}";
        return true;
    }

    public static bool TryQualifiedType(string type, string shape, IReadOnlyDictionary<string, RustTypeInfo> types, TypeRecord? owner, bool allowVoid, out string rustType, out string reason)
    {
        type = type.Trim();
        if (allowVoid && IsVoid(type)) { rustType = "()"; reason = ""; return true; }
        if (shape.StartsWith("pointer(", StringComparison.Ordinal))
        {
            string inner = shape["pointer(".Length..^1];
            if (IsVoid(type) || IsVoid(inner)) { rustType = "*mut core::ffi::c_void"; reason = ""; return true; }
            if (!TryQualifiedType(PointerInnerDisplay(type), inner, types, owner, false, out string pointee, out reason)) { rustType = "*mut core::ffi::c_void"; reason = "pointer-only-native-address"; return true; }
            rustType = "*mut " + pointee;
            return true;
        }
        if (IsPointerWrapper(type))
        {
            if (type.EndsWith("CStringPointer", StringComparison.Ordinal)) { rustType = "*const core::ffi::c_char"; reason = ""; return true; }
            string argument = GenericArgument(type);
            if (argument.Length == 0) { rustType = "*mut core::ffi::c_void"; reason = ""; return true; }
            if (!TryQualifiedType(argument, argument, types, owner, false, out string pointee, out reason)) { rustType = "*mut core::ffi::c_void"; reason = "pointer-only-native-address"; return true; }
            rustType = "*mut " + pointee;
            return true;
        }
        if (shape.StartsWith("function-pointer(", StringComparison.Ordinal))
        {
            string? pointerRejection;
            string? lowered = FunctionPointerLowering.Lower(type, shape, (display, nestedShape) => TryQualifiedType(display, nestedShape, types, owner, true, out string nested, out _) ? nested : null, out pointerRejection);
            rustType = lowered ?? "";
            reason = pointerRejection ?? "function-pointer-abi-not-reviewed";
            return lowered is not null;
        }
        if (shape.StartsWith("array(", StringComparison.Ordinal))
        {
            string element = GenericArgument(type);
            if (!TryQualifiedType(element, ElementShape(shape), types, owner, false, out string elementType, out reason)) { rustType = ""; return false; }
            rustType = "*mut " + elementType;
            return true;
        }
        string? primitive = Primitive(type);
        if (primitive is not null) { rustType = primitive; reason = ""; return true; }
        if (IsTypeParameter(type, owner)) { rustType = RustName(type); reason = ""; return true; }
        if (types.TryGetValue(type, out RustTypeInfo? info) || (!type.StartsWith("global::", StringComparison.Ordinal) && types.TryGetValue("global::" + type, out info)))
        {
            rustType = info.RustPath;
            reason = "";
            return true;
        }
        if (type.Contains('<', StringComparison.Ordinal))
        {
            rustType = "";
            reason = "generic-instantiation-not-observed";
            return false;
        }
        rustType = "";
        reason = "type-not-modeled";
        return false;
    }

    public static bool TrySizeOf(string rustType, MemberRecord field, IReadOnlyDictionary<string, RustTypeInfo> types, out int size)
    {
        if (rustType.StartsWith("[", StringComparison.Ordinal) && rustType.LastIndexOf(';') is int separator && int.TryParse(rustType[(separator + 1)..^1].Trim(), out int count))
        {
            if (!TrySizeOf(rustType[1..separator].Trim(), field, types, out int elementSize)) { size = 0; return false; }
            size = checked(elementSize * count);
            return true;
        }
        int primitive = PrimitiveSize(rustType);
        if (primitive != 0) { size = primitive; return true; }
        if (rustType.StartsWith("*", StringComparison.Ordinal)) { size = 8; return true; }
        if (types.Values.FirstOrDefault(x => x.RustPath == rustType) is RustTypeInfo info)
        {
            if (info.Record.Kind == "enum")
            {
                size = PrimitiveSize(Primitive(info.Record.EnumUnderlyingType) ?? "");
                return size != 0;
            }
            if (info.Record.EffectiveSize is int knownSize) { size = knownSize; return true; }
        }
        RustTypeInfo? transport = types.Values.FirstOrDefault(x => x.RustPath + "Bytes" == rustType || x.SourceLayoutView && SourceLayoutViews.TransportRustPath(x, types) == rustType);
        if (transport is not null)
        {
            if (transport.Record.EffectiveSize is int measuredSize) { size = measuredSize; return true; }
            if (transport.SourceLayoutView && transport.SourceExtent is int sourceSize) { size = sourceSize; return true; }
        }
        size = 0;
        return false;
    }

    public static string? Primitive(string type)
    {
        string shortName = type.Replace("global::", "", StringComparison.Ordinal).Split('.').Last();
        return shortName switch
        {
            "Void" or "void" => "()",
            "Boolean" or "bool" or "Byte" or "byte" => "u8",
            "SByte" or "sbyte" => "i8",
            "Int16" or "short" => "i16", "UInt16" or "ushort" => "u16",
            "Int32" or "int" => "i32", "UInt32" or "uint" => "u32",
            "Int64" or "long" => "i64", "UInt64" or "ulong" => "u64",
            "Single" or "float" => "f32", "Double" or "double" => "f64",
            "Char" or "char" => "u16", "IntPtr" => "isize", "UIntPtr" => "usize",
            "nint" => "isize", "nuint" => "usize",
            _ => null
        };
    }

    private static bool IsVoid(string value) => value.Replace("global::", "", StringComparison.Ordinal) is "void" or "System.Void";
    public static bool IsPointerLike(string value) => IsPointerWrapper(value) || value.EndsWith("*", StringComparison.Ordinal);
    private static bool IsPointerWrapper(string value) => value.EndsWith("CStringPointer", StringComparison.Ordinal) || value.Contains("InteropGenerator.Runtime.Pointer<", StringComparison.Ordinal);
    private static string PointerInnerDisplay(string value) => value.EndsWith("*", StringComparison.Ordinal) ? value[..^1].Trim() : GenericArgument(value);
    private static string GenericArgument(string value)
    {
        int open = value.IndexOf('<'); int close = value.LastIndexOf('>');
        return open >= 0 && close > open ? value[(open + 1)..close].Trim() : "";
    }
    private static string ElementShape(string shape)
    {
        int comma = shape.IndexOf(','); int open = shape.IndexOf('(');
        return open >= 0 ? shape[(comma >= 0 ? comma + 1 : open + 1)..].TrimEnd(')') : shape;
    }
    private static bool IsTypeParameter(string type, TypeRecord? owner) => owner is not null && owner.GenericArity > 0 && type.Length <= 3 && type.All(char.IsLetterOrDigit) && owner.Signature.Contains(type, StringComparison.Ordinal);
    private static string RustName(string value) => value is "Self" or "self" or "crate" or "super" ? value + "_" : value;
    private static int PrimitiveSize(string type) => type switch { "u8" or "i8" => 1, "u16" or "i16" => 2, "u32" or "i32" or "f32" => 4, "u64" or "i64" or "f64" or "usize" or "isize" => 8, "()" => 0, _ => 0 };
    public static int PrimitiveSizeOf(string type) => PrimitiveSize(type);
}
