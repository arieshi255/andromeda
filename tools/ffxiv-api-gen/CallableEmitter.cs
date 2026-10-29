using System.Globalization;
using System.Text;
using System.Text.RegularExpressions;

namespace Andromeda.FfxivApiGen;

/// Emits the small, typed invocation body for one extracted native method.
///
/// This class deliberately does not lower declarations or infer ABI layout.
/// The declaration owner supplies `lowerType`; an unlowerable type or an
/// unproven by-value aggregate is rejected for the exact record instead of
/// being replaced with a byte blob.
internal static class CallableEmitter
{
    private const string Support = "crate::native::support";
    private static readonly Regex BaseOffset = new(@"(?:BaseOffset|ParentOffset)\s*[:=]\s*(-?\d+)", RegexOptions.Compiled | RegexOptions.CultureInvariant | RegexOptions.IgnoreCase);

    public static string? Emit(MemberRecord member, string ownerRustPath, Func<string, string, string?> lowerType, out string? rejection, Func<string, string, bool>? isScalar = null, AbiProjectionContext? abiProjection = null, string bindingModule = "crate::native::binding_metadata")
    {
        rejection = null;
        if (member.BindingKind is not ("member" or "virtual" or "static-address"))
            return Reject(member, "not-a-callable-binding", out rejection);
        if (string.IsNullOrWhiteSpace(ownerRustPath))
            return Reject(member, "owner-rust-path-empty", out rejection);
        if (member.Parameters.Count > 17)
            return Reject(member, "more-than-17-explicit-arguments", out rejection);
        string pattern = "";
        string mask = "";
        if (member.BindingKind != "virtual" && !TryPattern(member, out pattern, out mask, out rejection)) return null;
        if (!TryFollowMetadata(member, out rejection)) return null;
        if (!TryMethodName(member, out string methodName, out rejection)) return null;

        if (member.BindingKind == "static-address")
            return EmitStatic(member, ownerRustPath, methodName, pattern, mask, lowerType, bindingModule, out rejection);

        if (!TryReturnType(member, lowerType, isScalar, abiProjection, out string returnType, out AbiValueProjection? returnProjection, out rejection)) return null;
        var parameters = new List<ParameterEmission>(member.Parameters.Count);
        var usedNames = new HashSet<string>(StringComparer.Ordinal)
        {
            "context",
            "__andromeda_receiver",
            "__andromeda_signature",
            "__andromeda_target",
            "__andromeda_address",
            "__andromeda_function",
            "__andromeda_adjusted_receiver"
        };
        for (int index = 0; index < member.Parameters.Count; index++)
        {
            ParameterRecord parameter = member.Parameters[index];
            if (!TryParameter(member, parameter, index, lowerType, isScalar, abiProjection, usedNames, out ParameterEmission? emitted, out rejection)) return null;
            parameters.Add(emitted!);
        }

        bool isVirtual = member.BindingKind == "virtual";
        if (isVirtual && member.VtableSlot is not >= 0)
            return Reject(member, "virtual-slot-missing", out rejection);
        int baseOffset = 0;
        if (isVirtual && !TryBaseOffset(member, out baseOffset, out rejection)) return null;

        var source = new StringBuilder();
        source.AppendLine($"impl {ownerRustPath} {{");
        source.Append("  /// Generated native callable for ").Append(member.Signature.Replace("\n", " ", StringComparison.Ordinal)).AppendLine(".");
        source.AppendLine("  /// # Safety");
        source.AppendLine("  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.");
        source.AppendLine("  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.");
        if (member.TypeShape.StartsWith("function-pointer(", StringComparison.Ordinal) || member.Parameters.Any(parameter => parameter.TypeShape.StartsWith("function-pointer(", StringComparison.Ordinal)))
        {
            source.AppendLine("  /// Function-pointer values are nullable Win64 callbacks; callback code, state, userdata, and backing modules must remain valid for every later native use, including uses after registration returns.");
            source.AppendLine("  /// The caller must explicitly unregister and quiesce native retention before releasing callback resources; no automatic lifetime or unwind guarantee is provided.");
        }
        source.Append("  pub unsafe fn ").Append(methodName).Append("<P: ").Append(Support).AppendLine("::NativeProvider>(");
        if (!member.IsStatic || isVirtual) source.AppendLine("    __andromeda_receiver: *mut Self,");
        source.Append("    context: &").Append(Support).AppendLine("::NativeExecutionContext<'_, P>,");
        foreach (ParameterEmission parameter in parameters)
            source.Append("    ").Append(parameter.Name).Append(": ").Append(parameter.RustType).AppendLine(",");
        source.Append("  ) -> core::result::Result<").Append(returnType).Append(", ").Append(Support).AppendLine("::CallError> {");
        source.AppendLine("    #[cfg(not(all(target_arch = \"x86_64\", target_os = \"windows\")))]");
        source.AppendLine("    {");
        source.AppendLine("      let _ = context;");
        source.AppendLine("      return Err(crate::native::support::CallError::UnsupportedPlatform);");
        source.AppendLine("    }");
        source.AppendLine("    #[cfg(all(target_arch = \"x86_64\", target_os = \"windows\"))]");
        source.AppendLine("    {");

        string receiverType = "*mut Self";
        string receiverExpression;
        var abiTypes = new List<string>();
        var callArguments = new List<string>();
        bool hasReceiver = !member.IsStatic || isVirtual;
        bool hasSret = returnProjection?.PassKind == AbiPassKind.Indirect;
        // Microsoft x64 member/virtual returns place `this` in RCX and the
        // hidden return buffer in RDX. Free/static aggregate returns place
        // the hidden buffer first in RCX. Keep this distinction explicit: the
        // GNU C ABI's sret-first convention is not evidence for MSVC.
        if (hasSret && !hasReceiver)
        {
            abiTypes.Add("*mut " + returnType);
            callArguments.Add("__andromeda_return.0.as_mut_ptr()");
        }
        if (hasReceiver)
        {
            abiTypes.Add(receiverType);
            receiverExpression = isVirtual ? "__andromeda_adjusted_receiver as *mut Self" : "__andromeda_receiver";
            callArguments.Add(receiverExpression);
        }
        if (hasSret && hasReceiver)
        {
            abiTypes.Add("*mut " + returnType);
            callArguments.Add("__andromeda_return.0.as_mut_ptr()");
        }
        foreach (ParameterEmission parameter in parameters)
        {
            abiTypes.Add(parameter.AbiType);
            callArguments.Add(parameter.AbiExpression);
        }

        // Route metadata is profile-owned.  The generated wrapper carries
        // only its compiled ABI and asks the selected profile for the route;
        // there is intentionally no signature, vtable, or fallback address in
        // this body.
        string binding = BindingType(member, bindingModule);
        source.Append("      let __andromeda_prepared = context.prepare::<").Append(binding).Append(">(")
            .Append(hasReceiver ? "__andromeda_receiver as u64" : "0")
            .AppendLine(")?;");
        source.AppendLine("      let __andromeda_address = __andromeda_prepared.revalidate(context)?;");
        if (isVirtual)
            source.AppendLine("      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;");
        foreach (ParameterEmission parameter in parameters)
            foreach (string preparation in parameter.Preparations)
                source.Append("      ").AppendLine(preparation);
        if (hasSret)
        {
            source.AppendLine("      #[repr(align(16))] struct __AndromedaReturnStorage<T>(core::mem::MaybeUninit<T>);");
            source.AppendLine("      let mut __andromeda_return = __AndromedaReturnStorage(core::mem::MaybeUninit::<" + returnType + ">::uninit());");
        }
        string abiReturnType = hasSret ? "()" : returnProjection?.AbiType ?? returnType;
        source.Append("      let __andromeda_function: unsafe extern \"win64\" fn(").Append(string.Join(", ", abiTypes)).Append(") -> ").Append(abiReturnType).AppendLine(" = unsafe { core::mem::transmute_copy(&__andromeda_address) };");
        source.Append("      let __andromeda_result = unsafe { __andromeda_function(").Append(string.Join(", ", callArguments)).AppendLine(") };");
        if (hasSret)
            source.AppendLine("      return Ok(unsafe { __andromeda_return.0.assume_init() });");
        else if (returnProjection?.PassKind == AbiPassKind.IntegerCarrier)
            source.AppendLine("      return Ok(unsafe { core::mem::transmute_copy(&__andromeda_result) });");
        else
            source.AppendLine("      return Ok(__andromeda_result);");
        source.AppendLine("    }");
        source.AppendLine("  }");
        source.AppendLine("}");
        return source.ToString();
    }

    private static string? EmitStatic(MemberRecord member, string ownerRustPath, string methodName, string pattern, string mask, Func<string, string, string?> lowerType, string bindingModule, out string? rejection)
    {
        rejection = null;
        if (member.Parameters.Count != 0)
            return Reject(member, "static-address-has-arguments", out rejection);

        string sourceReturn = $"core::option::Option<{Support}::ValidatedDataAddress>";
        var source = new StringBuilder();
        source.AppendLine($"impl {ownerRustPath} {{");
        source.Append("  /// Generated static data accessor for ").Append(member.Signature.Replace("\n", " ", StringComparison.Ordinal)).AppendLine(".");
        source.AppendLine("  /// # Safety");
        source.AppendLine("  /// The caller must keep the returned foreign data address and its backing module alive.");
        source.Append("  pub unsafe fn ").Append(methodName).Append("<P: ").Append(Support).AppendLine("::NativeProvider>(");
        source.Append("    context: &").Append(Support).AppendLine("::NativeExecutionContext<'_, P>,");
        source.Append("  ) -> core::result::Result<").Append(sourceReturn).Append(", ").Append(Support).AppendLine("::ContextError> {");
        source.Append("    let prepared = context.prepare_data::<").Append(BindingType(member, bindingModule)).AppendLine(">()?;" );
        source.AppendLine("    let _ = prepared.revalidate(context)?;");
        source.AppendLine("    Ok(Some(prepared.data()))");
        source.AppendLine("  }");
        source.AppendLine("}");
        return source.ToString();
    }

    private static string BindingType(MemberRecord member, string bindingModule)
        => bindingModule + "::Binding_" + Repository.Sha(member.Id)[..12];

    private static bool TryReturnType(MemberRecord member, Func<string, string, string?> lowerType, Func<string, string, bool>? isScalar, AbiProjectionContext? abiProjection, out string rustType, out AbiValueProjection? projection, out string? rejection)
    {
        rejection = null; projection = null;
        string display = string.IsNullOrWhiteSpace(member.ReturnType) ? member.Type : member.ReturnType;
        if (IsVoid(display)) { rustType = "()"; return true; }
        if (!TryLower(member, display, member.TypeShape, lowerType, abiProjection, out rustType, out rejection)) return false;
        if (abiProjection is not null && !abiProjection.TryReturn(display, member.TypeShape, rustType, member.IsPointer, !member.IsStatic || member.BindingKind == "virtual", out projection!, out rejection)) return false;
        if (!IsKnownAbiShape(display, member.TypeShape, member.IsPointer, isScalar))
        {
            if (projection is not null) return true;
            rejection = $"{member.Id}: aggregate-return-abi-unproven";
            return false;
        }
        return true;
    }

    private static bool TryParameter(MemberRecord member, ParameterRecord parameter, int index, Func<string, string, string?> lowerType, Func<string, string, bool>? isScalar, AbiProjectionContext? abiProjection, HashSet<string> usedNames, out ParameterEmission? emission, out string? rejection)
    {
        emission = null; rejection = null;
        string display = parameter.Type;
        if (!TryLower(member, display, parameter.TypeShape, lowerType, abiProjection, out string lowered, out rejection)) return false;
        bool byReference = !string.Equals(parameter.RefKind, "none", StringComparison.OrdinalIgnoreCase);
        AbiValueProjection? projection = null;
        if (!byReference && abiProjection is not null && !abiProjection.TryParameter(display, parameter.TypeShape, lowered, parameter.TypeShape.StartsWith("pointer(", StringComparison.Ordinal), out projection!, out rejection)) return false;
        if (!byReference && abiProjection is null && !IsKnownAbiShape(display, parameter.TypeShape, parameter.TypeShape.StartsWith("pointer(", StringComparison.Ordinal), isScalar))
        {
            rejection = $"{member.Id}: aggregate-parameter-abi-unproven:{parameter.Name}";
            return false;
        }
        string type = byReference
            ? (string.Equals(parameter.RefKind, "in", StringComparison.OrdinalIgnoreCase) ? "*const " : "*mut ") + lowered
            : lowered;
        string name = RustIdentifier(parameter.Name, index);
        if (!usedNames.Add(name))
        {
            name = "__andromeda_arg_" + index.ToString(CultureInfo.InvariantCulture);
            while (!usedNames.Add(name)) name += "_";
        }
        if (byReference || projection is null)
            emission = new ParameterEmission(name, type, type, name, []);
        else if (projection.PassKind == AbiPassKind.IntegerCarrier)
            emission = new ParameterEmission(name, type, projection.AbiType, "unsafe { core::mem::transmute_copy(&" + name + ") }", []);
        else if (projection.PassKind == AbiPassKind.Indirect)
        {
            string storage = "__andromeda_" + name + "_storage";
            string alignedType = "__AndromedaAligned_" + name;
            emission = new ParameterEmission(name, type, projection.AbiType, "__andromeda_" + name + "_abi", [$"#[repr(align(16))] struct {alignedType}<T>(T);", $"let {storage} = {alignedType}({name});", $"let __andromeda_{name}_abi = &{storage}.0 as *const {type};"]);
        }
        else
            emission = new ParameterEmission(name, type, projection.AbiType, name, []);
        return true;
    }

    private static bool TryLower(MemberRecord member, string display, string shape, Func<string, string, string?> lowerType, AbiProjectionContext? abiProjection, out string lowered, out string? rejection)
    {
        lowered = ""; rejection = null;
        string? loweringRejection = null;
        if (abiProjection is not null && shape.StartsWith("function-pointer(", StringComparison.Ordinal))
        {
            lowered = FunctionPointerLowering.Lower(display, shape, lowerType, out loweringRejection, abiProjection) ?? "";
            if (lowered.Length != 0) return true;
        }
        else
        {
            try { lowered = lowerType(display, shape) ?? ""; }
            catch (Exception exception) { loweringRejection = "lowerer-threw:" + exception.GetType().Name; lowered = ""; }
            if (lowered.Length != 0) return true;
        }
        rejection = $"{member.Id}: type-lowering-rejected:{display}" + (string.IsNullOrEmpty(loweringRejection) ? "" : ":" + loweringRejection);
        return false;
    }

    private static bool TryPattern(MemberRecord member, out string pattern, out string mask, out string? rejection)
    {
        pattern = ""; mask = ""; rejection = null;
        if (string.IsNullOrWhiteSpace(member.BindingAddress))
        {
            rejection = $"{member.Id}: raw-binding-address-missing";
            return false;
        }
        var bytes = new List<string>(); var masks = new List<string>();
        foreach (string token in member.BindingAddress.Split((char[]?)null, StringSplitOptions.RemoveEmptyEntries))
        {
            if (token is "?" or "??") { bytes.Add("0x00"); masks.Add("0x00"); continue; }
            if (token.Length != 2 || !byte.TryParse(token, NumberStyles.HexNumber, CultureInfo.InvariantCulture, out byte value))
            {
                rejection = $"{member.Id}: raw-binding-address-token-invalid:{token}";
                return false;
            }
            bytes.Add($"0x{value:x2}"); masks.Add("0xff");
        }
        if (bytes.Count == 0)
        {
            rejection = $"{member.Id}: raw-binding-address-empty";
            return false;
        }
        pattern = string.Join(", ", bytes); mask = string.Join(", ", masks); return true;
    }

    private static string Signature(string pattern, string mask, MemberRecord member)
    {
        string follow = member.AutoRelativeFollow
            ? ".with_follow(crate::native::support::RelativeFollow::Auto)"
            : member.RelativeFollowOffsets.Count == 0
                ? ""
                : ".with_follow(crate::native::support::RelativeFollow::Explicit { offsets: &[" + string.Join(", ", member.RelativeFollowOffsets.Select(x => x.ToString(CultureInfo.InvariantCulture) + "u16")) + "] })";
        return $"crate::native::support::Signature::new(&[{pattern}], &[{mask}]){follow}";
    }

    private static bool TryFollowMetadata(MemberRecord member, out string? rejection)
    {
        rejection = null;
        if (member.AutoRelativeFollow && member.RelativeFollowOffsets.Count != 0)
        {
            Reject(member, "auto-and-explicit-relative-follow-both-present", out rejection);
            return false;
        }
        if (member.RelativeFollowOffsets.Any(offset => offset < 0 || offset > ushort.MaxValue))
        {
            rejection = $"{member.Id}: relative-follow-offset-out-of-u16-range";
            return false;
        }
        return true;
    }

    private static bool TryMethodName(MemberRecord member, out string name, out string? rejection)
    {
        rejection = null; name = Snake(member.Name);
        if (name.Length == 0) { rejection = $"{member.Id}: method-name-empty"; return false; }
        // Every emitted name is collision-safe without requiring declaration-order state.
        name += "_" + Repository.Sha(member.Id)[..10];
        return true;
    }

    private static bool TryBaseOffset(MemberRecord member, out int offset, out string? rejection)
    {
        offset = 0; rejection = null;
        foreach (string attribute in member.Attributes)
        {
            Match match = BaseOffset.Match(attribute);
            if (!match.Success) continue;
            if (int.TryParse(match.Groups[1].Value, NumberStyles.Integer, CultureInfo.InvariantCulture, out offset)) return true;
            rejection = $"{member.Id}: virtual-base-offset-invalid"; return false;
        }
        return true;
    }

    private static bool IsKnownAbiShape(string display, string shape, bool pointer, Func<string, string, bool>? isScalar = null)
    {
        if (pointer || shape.StartsWith("pointer(", StringComparison.Ordinal) || shape.StartsWith("function-pointer(", StringComparison.Ordinal)) return true;
        if (isScalar is not null)
        {
            try
            {
                if (isScalar(display, shape)) return true;
            }
            catch (Exception)
            {
                // Semantic approval is advisory. A failed classifier must not
                // turn an unproven aggregate into an ABI declaration.
            }
        }
        string value = display.Replace("global::", "", StringComparison.Ordinal).ToLowerInvariant();
        return value is "bool" or "byte" or "sbyte" or "short" or "ushort" or "int" or "uint" or "long" or "ulong" or "nint" or "nuint" or "float" or "double" or "char"
            || value.StartsWith("system.boolean", StringComparison.Ordinal)
            || value.StartsWith("system.byte", StringComparison.Ordinal)
            || value.StartsWith("system.sbyte", StringComparison.Ordinal)
            || value.StartsWith("system.int16", StringComparison.Ordinal)
            || value.StartsWith("system.uint16", StringComparison.Ordinal)
            || value.StartsWith("system.int32", StringComparison.Ordinal)
            || value.StartsWith("system.uint32", StringComparison.Ordinal)
            || value.StartsWith("system.int64", StringComparison.Ordinal)
            || value.StartsWith("system.uint64", StringComparison.Ordinal)
            || value.StartsWith("system.single", StringComparison.Ordinal)
            || value.StartsWith("system.double", StringComparison.Ordinal)
            || value is "system.intptr" or "system.uintptr";
    }

    private static bool IsVoid(string value) => value.Replace("global::", "", StringComparison.Ordinal) is "void" or "System.Void";
    private static string RustIdentifier(string value, int index)
    {
        string result = string.IsNullOrWhiteSpace(value) ? "arg" + index.ToString(CultureInfo.InvariantCulture) : Snake(value);
        if (result is "self" or "crate" or "super" or "Self" or "type" or "ref" or "move" or "match" or "loop" or "fn" or "struct" or "enum" or "const" or "static" or "pub" or "use" or "where" or "impl" or "trait" or "as" or "in" or "let" or "return" or "async" or "await" or "dyn") result += "_";
        return result;
    }

    private static string Snake(string value)
    {
        var result = new StringBuilder();
        for (int index = 0; index < value.Length; index++)
        {
            char current = value[index];
            if (char.IsUpper(current) && index > 0 && (char.IsLower(value[index - 1]) || (index + 1 < value.Length && char.IsLower(value[index + 1])))) result.Append('_');
            result.Append(char.ToLowerInvariant(current is '.' or '-' or ' ' ? '_' : current));
        }
        return result.ToString().Trim('_');
    }

    private static string? Reject(MemberRecord member, string reason, out string? rejection)
    {
        rejection = $"{member.Id}: {reason}";
        return null;
    }

    private sealed record ParameterEmission(string Name, string RustType, string AbiType, string AbiExpression, IReadOnlyList<string> Preparations);
}

/// <summary>
/// The reviewed Microsoft x64 projection for a native value.  Rust keeps the
/// source type at the public wrapper boundary; <see cref="AbiType"/> is only
/// the type used by the transmuted Win64 function pointer.
/// </summary>
internal enum AbiPassKind
{
    Direct,
    IntegerCarrier,
    Indirect,
    Pointer,
    Callback
}

internal sealed record AbiValueProjection(
    string PublicType,
    string AbiType,
    AbiPassKind PassKind,
    int? Size,
    int? Alignment);

/// <summary>
/// ABI metadata bound to the actual frozen IR.  This class intentionally does
/// not infer a layout from a Rust name: named values must resolve to a type
/// record with a verified size/alignment and, for aggregates, witnessed field
/// semantics.
/// </summary>
internal sealed class AbiProjectionContext
{
    private readonly IReadOnlyDictionary<string, TypeRecord> types;
    private readonly IReadOnlyDictionary<string, string> rustPaths;
    private readonly IReadOnlyDictionary<string, List<MemberRecord>> membersByOwner;

    public AbiProjectionContext(
        IReadOnlyDictionary<string, TypeRecord> types,
        IReadOnlyDictionary<string, string> rustPaths,
        IReadOnlyDictionary<string, List<MemberRecord>> membersByOwner)
    {
        this.types = types;
        this.rustPaths = rustPaths;
        this.membersByOwner = membersByOwner;
    }

    public bool TryReturn(
        string display,
        string shape,
        string lowered,
        bool pointer,
        bool memberReturn,
        out AbiValueProjection projection,
        out string rejection)
        => TryValue(display, shape, lowered, pointer, allowLarge: true, memberReturn, out projection, out rejection);

    public bool TryReturn(
        string display,
        string shape,
        string lowered,
        bool pointer,
        out AbiValueProjection projection,
        out string rejection)
        => TryReturn(display, shape, lowered, pointer, memberReturn: false, out projection, out rejection);

    public bool TryParameter(
        string display,
        string shape,
        string lowered,
        bool pointer,
        out AbiValueProjection projection,
        out string rejection)
        => TryValue(display, shape, lowered, pointer, allowLarge: true, memberReturn: false, out projection, out rejection);

    private bool TryValue(
        string display,
        string shape,
        string lowered,
        bool pointer,
        bool allowLarge,
        bool memberReturn,
        out AbiValueProjection projection,
        out string rejection)
    {
        projection = null!;
        rejection = "";
        if (pointer || shape.StartsWith("pointer(", StringComparison.Ordinal) || lowered.StartsWith("*", StringComparison.Ordinal))
        {
            projection = new AbiValueProjection(lowered, lowered, AbiPassKind.Pointer, 8, 8);
            return true;
        }
        if (shape.StartsWith("function-pointer(", StringComparison.Ordinal) || lowered.StartsWith("Option<unsafe extern", StringComparison.Ordinal))
        {
            projection = new AbiValueProjection(lowered, lowered, AbiPassKind.Callback, 8, 8);
            return true;
        }

        int primitiveSize = AbiProjectionPrimitives.PrimitiveSizeOf(lowered);
        if (primitiveSize != 0)
        {
            projection = new AbiValueProjection(lowered, lowered, AbiPassKind.Direct, primitiveSize, primitiveSize);
            return true;
        }

        TypeRecord? info = FindType(display, lowered);
        if (info is null)
        {
            rejection = "abi-type-record-missing:" + display;
            return false;
        }
        TypeRecord record = info;
        if (record.Kind == "enum")
        {
            string? underlying = AbiProjectionPrimitives.Primitive(record.EnumUnderlyingType);
            int size = AbiProjectionPrimitives.PrimitiveSizeOf(underlying ?? "");
            if (underlying is null || size == 0 || !IsInteger(underlying))
            {
                rejection = "enum-underlying-type-not-integer:" + display;
                return false;
            }
            projection = new AbiValueProjection(lowered, underlying, AbiPassKind.IntegerCarrier, size, size);
            return true;
        }

        if (record.EffectiveSize is not int aggregateSize || record.Alignment is not int alignment || aggregateSize <= 0 || alignment <= 0)
        {
            rejection = "aggregate-layout-unverified:" + display;
            return false;
        }
        if (!IsPowerOfTwo(alignment) || alignment > 8)
        {
            rejection = "aggregate-alignment-not-win64:" + display;
            return false;
        }
        AggregateSemantics semantics = InspectAggregate(record, new HashSet<string>(StringComparer.Ordinal));
        if (!semantics.Verified)
        {
            rejection = semantics.Rejection ?? "aggregate-field-semantics-unverified:" + display;
            return false;
        }
        if (semantics.ContainsVector || semantics.ContainsFloating)
        {
            rejection = semantics.ContainsVector
                ? "aggregate-vector-or-hfa-register-class-unreviewed:" + display
                : "aggregate-floating-register-class-not-integer-carrier:" + display;
            return false;
        }

        if (!memberReturn && aggregateSize is (1 or 2 or 4 or 8))
        {
            string carrier = IntegerCarrier(aggregateSize);
            projection = new AbiValueProjection(lowered, carrier, AbiPassKind.IntegerCarrier, aggregateSize, alignment);
            return true;
        }
        if (!allowLarge)
        {
            rejection = "large-aggregate-not-allowed:" + display;
            return false;
        }
        // Microsoft x64 passes a non-1/2/4/8-byte by-value aggregate through
        // caller storage.  The wrapper creates that storage and passes its
        // address; this is not a guessed Rust representation.
        projection = new AbiValueProjection(lowered, "*const " + lowered, AbiPassKind.Indirect, aggregateSize, alignment);
        return true;
    }

    private AggregateSemantics InspectAggregate(TypeRecord record, HashSet<string> visiting)
    {
        if (!visiting.Add(record.Id)) return new(false, false, false, "aggregate-field-cycle:" + record.Signature);
        try
        {
            if (!membersByOwner.TryGetValue(record.Id, out List<MemberRecord>? fields))
                return new(false, false, false, "aggregate-fields-missing:" + record.Signature);
            List<MemberRecord> storage = fields.Where(static field => field.Kind == "Field" && !field.IsStatic && field.ConstantValue is null).ToList();
            if (storage.Count == 0)
                return new(false, false, false, "aggregate-storage-fields-missing:" + record.Signature);

            bool floating = false;
            bool vector = false;
            foreach (MemberRecord field in storage)
            {
                if (!InspectField(field, visiting, ref floating, ref vector))
                    return new(false, floating, vector, "aggregate-field-unreviewed:" + field.Id);
            }
            return new(true, floating, vector, null);
        }
        finally
        {
            visiting.Remove(record.Id);
        }
    }

    private bool InspectField(MemberRecord field, HashSet<string> visiting, ref bool floating, ref bool vector)
    {
        if (field.TypeShape.StartsWith("pointer(", StringComparison.Ordinal) || field.TypeShape.StartsWith("function-pointer(", StringComparison.Ordinal) || AbiProjectionPrimitives.IsPointerLike(field.Type))
            return true;
        if (field.FixedLength is > 0)
        {
            if (FindType(field.ElementType, field.ElementType) is TypeRecord elementInfo)
            {
                AggregateSemantics nested = elementInfo.Kind == "enum"
                    ? new(true, false, false, null)
                    : InspectAggregate(elementInfo, visiting);
                floating |= nested.ContainsFloating;
                vector |= nested.ContainsVector;
                return nested.Verified;
            }
            string? primitiveElement = AbiProjectionPrimitives.Primitive(field.ElementType);
            if (primitiveElement is not null)
            {
                floating |= IsFloating(primitiveElement);
                return true;
            }
            return false;
        }
        string? primitive = AbiProjectionPrimitives.Primitive(field.Type);
        if (primitive is not null)
        {
            floating |= IsFloating(primitive);
            return true;
        }
        if (field.Type.Contains("Vector", StringComparison.OrdinalIgnoreCase) || field.Type.Contains("Simd", StringComparison.OrdinalIgnoreCase) || field.Type.Contains("Half", StringComparison.OrdinalIgnoreCase))
            vector = true;
        TypeRecord? nestedInfo = FindType(field.Type, field.Type);
        if (nestedInfo is null) return false;
        if (nestedInfo.Kind == "enum") return true;
        AggregateSemantics nestedSemantics = InspectAggregate(nestedInfo, visiting);
        floating |= nestedSemantics.ContainsFloating;
        vector |= nestedSemantics.ContainsVector;
        return nestedSemantics.Verified;
    }

    private TypeRecord? FindType(string display, string lowered)
    {
        return types.Values.FirstOrDefault(record => rustPaths.TryGetValue(record.Id, out string? path) && path == lowered)
            ?? types.Values.FirstOrDefault(record => SameType(record.Signature, display));
    }

    private static bool SameType(string left, string right)
        => string.Equals(left.Replace("global::", "", StringComparison.Ordinal), right.Replace("global::", "", StringComparison.Ordinal), StringComparison.Ordinal);

    private static string IntegerCarrier(int size) => size switch
    {
        1 => "u8",
        2 => "u16",
        4 => "u32",
        8 => "u64",
        _ => throw new ArgumentOutOfRangeException(nameof(size))
    };

    private static bool IsInteger(string value) => value is "u8" or "i8" or "u16" or "i16" or "u32" or "i32" or "u64" or "i64";
    private static bool IsFloating(string value) => value is "f32" or "f64";
    private static bool IsPowerOfTwo(int value) => (value & (value - 1)) == 0;

    private sealed record AggregateSemantics(bool Verified, bool ContainsFloating, bool ContainsVector, string? Rejection);
}


internal static class AbiProjectionPrimitives
{
    public static string? Primitive(string type)
    {
        string shortName = type.Replace("global::", "", StringComparison.Ordinal).Split('.').Last();
        return shortName switch
        {
            "Void" or "void" => "()",
            "Boolean" or "bool" or "Byte" or "byte" => "u8",
            "SByte" or "sbyte" => "i8",
            "Int16" or "short" => "i16",
            "UInt16" or "ushort" => "u16",
            "Int32" or "int" => "i32",
            "UInt32" or "uint" => "u32",
            "Int64" or "long" => "i64",
            "UInt64" or "ulong" => "u64",
            "Single" or "float" => "f32",
            "Double" or "double" => "f64",
            "Char" or "char" => "u16",
            "IntPtr" => "isize",
            "UIntPtr" => "usize",
            "nint" => "isize",
            "nuint" => "usize",
            _ => null
        };
    }

    public static int PrimitiveSizeOf(string type) => (Primitive(type) ?? type) switch
    {
        "u8" or "i8" => 1,
        "u16" or "i16" => 2,
        "u32" or "i32" or "f32" => 4,
        "u64" or "i64" or "f64" or "usize" or "isize" => 8,
        _ => 0
    };

    public static bool IsPointerLike(string value)
        => value.EndsWith("*", StringComparison.Ordinal)
            || value.EndsWith("CStringPointer", StringComparison.Ordinal)
            || value.Contains("InteropGenerator.Runtime.Pointer<", StringComparison.Ordinal);
}
