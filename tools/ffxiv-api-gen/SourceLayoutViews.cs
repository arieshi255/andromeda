using System.Text;

namespace Andromeda.FfxivApiGen;

/// <summary>
/// Emits the deliberately non-layout Rust representation used for source
/// explicit records for which the CLR layout probe did not produce a witness.
/// The source attribute extent and offsets are useful for address views, but
/// are not native alignment or array-stride evidence.
/// </summary>
internal static class SourceLayoutViews
{
    // An owned copy is useful for small nested values.  In particular, do not
    // turn ThreadLocals (or another large source declaration) into a giant
    // stack value merely because StructLayout(Size=...) is present.
    private const int OwnedTransportLimit = 4096;

    internal sealed record FieldPlan(
        MemberRecord Field,
        string Name,
        int Offset,
        int Span,
        string? RustType,
        bool Typed,
        string? PendingReason,
        string? RawSpanEvidence);

    internal sealed record Plan(TypeRecord Type, int Extent, IReadOnlyList<FieldPlan> Fields)
    {
        public bool HasOwnedTransport => Extent <= OwnedTransportLimit;
    }

    public static bool TryCreate(
        TypeRecord type,
        IReadOnlyDictionary<string, RustTypeInfo> types,
        IReadOnlyDictionary<string, List<MemberRecord>> membersByOwner,
        IReadOnlyDictionary<string, TypeRecord> allTypesById,
        out Plan plan,
        out string reason)
    {
        plan = null!;
        reason = "";
        if (type.Origin != "source" || type.IsGenericInstance || type.GenericArity != 0 || type.Kind != "struct")
        {
            reason = "source-layout-view-requires-non-generic-source-struct";
            return false;
        }
        if (type.LayoutKind != "explicit" || type.DeclaredSize is not int extent || extent <= 0)
        {
            reason = "source-explicit-declared-extent-missing";
            return false;
        }

        var fields = new List<(MemberRecord Field, int Offset)>();
        var seen = new HashSet<string>(StringComparer.Ordinal);
        if (!CollectFields(type, 0, fields, seen, membersByOwner, allTypesById, out reason)) return false;

        // The source proof is only valid when every explicit offset is a
        // non-negative, checked source declaration.  FieldOffsetVerified is
        // the oracle bit; the attribute check is the Roslyn-source fallback
        // used when the oracle failed before it could copy the offset.
        foreach ((MemberRecord field, int offset) in fields)
        {
            if (offset < 0 || !HasSourceOffset(field))
            {
                reason = "source-field-offset-not-explicitly-verified:" + field.Id;
                return false;
            }
        }

        var plans = new List<FieldPlan>();
        foreach ((MemberRecord field, int offset) in fields.OrderBy(value => value.Offset).ThenBy(value => value.Field.Id, StringComparer.Ordinal))
        {
            int? next = fields.Where(value => value.Offset > offset).Select(value => (int?)value.Offset).OrderBy(value => value).FirstOrDefault();
            int remaining = next is int nextOffset ? nextOffset - offset : extent - offset;
            if (remaining <= 0 || offset > extent)
            {
                reason = "source-field-offset-out-of-declared-extent:" + field.Id;
                return false;
            }

            if (TryTypedField(field, type, types, out string rustType, out int size))
            {
                if (!Fits(offset, size, extent))
                {
                    reason = "source-field-span-out-of-declared-extent:" + field.Id;
                    return false;
                }
                plans.Add(new FieldPlan(field, RustFormatting.SnakeCase(field.Name), offset, size, rustType, true, null, null));
            }
            else
            {
                // Keep a bounded raw accessor only where the field's extent
                // is known from the next source offset (or the declaration
                // end).  Unknown/negative spans remain pending metadata.
                if (!Fits(offset, remaining, extent))
                {
                    reason = "source-raw-field-span-out-of-declared-extent:" + field.Id;
                    return false;
                }
                plans.Add(new FieldPlan(field, RustFormatting.SnakeCase(field.Name), offset, remaining, null, false, "bounded-source-bytes-not-field-extent", "bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent"));
            }
        }

        plan = new Plan(type, extent, plans);
        return true;
    }

    public static string CoverageReason(TypeRecord type, Plan plan)
    {
        string witness = string.IsNullOrWhiteSpace(type.LayoutSizeFailure) ? "layout-oracle-unavailable" : "layout-oracle-failure:" + type.LayoutSizeFailure;
        string offsets = string.IsNullOrWhiteSpace(type.LayoutAlignmentFailure) ? "source-offsets" : "layout-alignment-failure:" + type.LayoutAlignmentFailure;
        string stride = string.IsNullOrWhiteSpace(type.LayoutStrideFailure) ? "stride-witness-unavailable" : "stride-failure:" + type.LayoutStrideFailure;
        string fieldFailures = type.LayoutFieldOffsetFailures.Count == 0
            ? "no-field-offset-witness"
            : "field-offset-failures:" + string.Join(",", type.LayoutFieldOffsetFailures.OrderBy(pair => pair.Key, StringComparer.Ordinal).Select(pair => pair.Key + "=" + pair.Value));
        string pending = string.Join(",", plan.Fields.Where(field => !field.Typed).Select(field => field.Field.Id).OrderBy(value => value, StringComparer.Ordinal));
        return $"source-explicit-layout-view; declared-extent:{plan.Extent}; {witness}; {offsets}; {stride}; {fieldFailures}; pending-known-fields:{(pending.Length == 0 ? "none" : pending)}; no-measured-native-alignment-or-stride";
    }

    public static bool HasOwnedTransport(RustTypeInfo info)
        => info.SourceLayoutView && info.SourceExtent is int extent && extent <= OwnedTransportLimit;

    public static string ViewTypeName(RustTypeInfo info, IReadOnlyDictionary<string, RustTypeInfo> types)
        => types.Values.Any(candidate => candidate != info && candidate.Name == info.Name + "View") ? info.Name + "SourceLayoutView" : info.Name + "View";

    public static string TransportTypeName(RustTypeInfo info, IReadOnlyDictionary<string, RustTypeInfo> types)
        => types.Values.Any(candidate => candidate != info && candidate.Name == info.Name + "Bytes") ? info.Name + "SourceLayoutBytes" : info.Name + "Bytes";

    public static string TransportRustPath(RustTypeInfo info, IReadOnlyDictionary<string, RustTypeInfo> types)
    {
        int separator = info.RustPath.LastIndexOf("::", StringComparison.Ordinal);
        return separator < 0 ? TransportTypeName(info, types) : info.RustPath[..(separator + 2)] + TransportTypeName(info, types);
    }

    public static int? TransportExtent(RustTypeInfo info)
        => info.SourceLayoutView ? info.SourceExtent : null;

    public static bool RequiresBorrowedTransport(string rustType, IReadOnlyDictionary<string, RustTypeInfo> types)
        => ContainsLargeSourceDescriptor(rustType, types);

    public static string Emit(
        Plan plan,
        RustTypeInfo info,
        IReadOnlyDictionary<string, RustTypeInfo> types,
        IReadOnlyDictionary<string, List<MemberRecord>> membersByOwner,
        IReadOnlyDictionary<string, TypeRecord> allTypesById)
    {
        var b = new StringBuilder();
        b.AppendLine("#[doc = \"Source explicit layout descriptor; not a measured Rust value layout\"]");
        b.AppendLine("#[repr(C)]");
        b.AppendLine($"pub struct {info.Name} {{ _descriptor: [u8; 0] }}");
        b.AppendLine(RustFormatting.BoundaryMarker);
        b.AppendLine($"impl {info.Name} {{");
        b.AppendLine($"    pub const SOURCE_DECLARED_EXTENT: usize = {plan.Extent};");
        b.AppendLine($"    pub unsafe fn from_address(address: *mut u8) -> *mut Self {{ address.cast() }}");
        b.AppendLine("}");
        var functionFields = plan.Fields.Where(field => field.Field.TypeShape.StartsWith("function-pointer(", StringComparison.Ordinal)).ToList();
        if (functionFields.Count != 0)
        {
            b.AppendLine(RustFormatting.BoundaryMarker);
            b.AppendLine($"impl {info.Name} {{");
            foreach (FieldPlan field in functionFields)
            {
                string constant = RustFormatting.UpperSnakeCase(field.Field.Name);
                b.AppendLine($"    pub const {constant}_FUNCTION_POINTER_SIGNATURE: &'static str = \"{Escape(field.Field.TypeShape)}\";");
                b.AppendLine($"    pub const {constant}_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = \"{Escape(field.Field.FunctionPointerCallingConvention)}\";");
            }
            b.AppendLine("}");
        }

        string viewName = ViewTypeName(info, types);
        b.AppendLine(RustFormatting.BoundaryMarker);
        b.AppendLine($"pub struct {viewName}<'a> {{ bytes: &'a [u8] }}");
        b.AppendLine(RustFormatting.BoundaryMarker);
        b.AppendLine($"impl<'a> {viewName}<'a> {{");
        b.AppendLine($"    pub const SOURCE_DECLARED_EXTENT: usize = {plan.Extent};");
        b.AppendLine("    pub fn new(bytes: &'a [u8]) -> Option<Self> { bytes.get(..Self::SOURCE_DECLARED_EXTENT).map(|_| Self { bytes }) }");
        b.AppendLine("    pub fn from_slice(bytes: &'a [u8]) -> Option<Self> { Self::new(bytes) }");
        b.AppendLine("    pub fn as_bytes(&self) -> &'a [u8] { &self.bytes[..Self::SOURCE_DECLARED_EXTENT] }");
        b.AppendLine("}");
        foreach (FieldPlan field in plan.Fields)
        {
            b.AppendLine(RustFormatting.BoundaryMarker);
            b.AppendLine($"impl<'a> {viewName}<'a> {{");
            b.AppendLine($"    {RustFormatting.SourceNameAttribute(field.Field.Name)}");
            if (field.Typed)
            {
                AppendTypedAccessor(b, field, types);
            }
            else
            {
                b.AppendLine($"    /// Bounded source bytes; this span is not the field extent and has no typed mapping.");
                b.AppendLine($"    /// Evidence: {field.RawSpanEvidence}");
                b.AppendLine($"    pub fn {field.Name}_bytes(&self) -> Option<&'a [u8]> {{ self.bytes.get({field.Offset}..{field.Offset} + {field.Span}) }}");
            }
            b.AppendLine("}");
        }

        if (plan.HasOwnedTransport)
            AppendOwnedTransport(b, plan, info, types);
        return b.ToString();
    }

    private static void AppendTypedAccessor(StringBuilder b, FieldPlan field, IReadOnlyDictionary<string, RustTypeInfo> types)
    {
        string rustType = field.RustType!;
        string? viewType = ViewType(rustType, types);
        if (viewType is not null)
        {
            b.AppendLine($"    pub fn {field.Name}(&self) -> Option<{viewType}<'a>> {{ {viewType}::from_slice(self.bytes.get({field.Offset}..)?) }}");
            return;
        }
        b.AppendLine($"    pub fn {field.Name}(&self) -> Option<{rustType}> {{ let bytes = self.bytes.get({field.Offset}..{field.Offset} + {field.Span})?; Some(unsafe {{ core::ptr::read_unaligned(bytes.as_ptr().cast()) }}) }}");
    }

    private static string? ViewType(string rustType, IReadOnlyDictionary<string, RustTypeInfo> types)
    {
        rustType = rustType.Trim();
        if (rustType.StartsWith("[", StringComparison.Ordinal)) return null;
        RustTypeInfo? info = types.Values.FirstOrDefault(value => value.RustPath == rustType && value.SourceLayoutView && !HasOwnedTransport(value));
        return info is null ? null : ViewTypeName(info, types);
    }

    private static void AppendOwnedTransport(StringBuilder b, Plan plan, RustTypeInfo info, IReadOnlyDictionary<string, RustTypeInfo> types)
    {
        b.AppendLine(RustFormatting.BoundaryMarker);
        b.AppendLine("#[repr(C)]");
        b.AppendLine("#[derive(Copy, Clone)]");
        string transportName = TransportTypeName(info, types);
        b.AppendLine($"pub struct {transportName} {{ pub __storage: [u8; {plan.Extent}] }}");
        b.AppendLine(RustFormatting.BoundaryMarker);
        b.AppendLine($"impl {transportName} {{");
        b.AppendLine($"    pub const SOURCE_DECLARED_EXTENT: usize = {plan.Extent};");
        b.AppendLine("    pub fn from_slice(bytes: &[u8]) -> Option<Self> { let source = bytes.get(..Self::SOURCE_DECLARED_EXTENT)?; let mut value = Self { __storage: [0; Self::SOURCE_DECLARED_EXTENT] }; value.__storage.copy_from_slice(source); Some(value) }");
        b.AppendLine("    pub fn as_bytes(&self) -> &[u8] { &self.__storage }");
        b.AppendLine("}");
        foreach (FieldPlan field in plan.Fields)
        {
            b.AppendLine(RustFormatting.BoundaryMarker);
            b.AppendLine($"impl {transportName} {{");
            if (field.Typed)
            {
                b.AppendLine($"    pub fn {field.Name}(&self) -> Option<{field.RustType}> {{ let bytes = self.__storage.get({field.Offset}..{field.Offset} + {field.Span})?; Some(unsafe {{ core::ptr::read_unaligned(bytes.as_ptr().cast()) }}) }}");
            }
            else
            {
                b.AppendLine($"    /// Bounded source bytes; this span is not the field extent and has no typed mapping.");
                b.AppendLine($"    /// Evidence: {field.RawSpanEvidence}");
                b.AppendLine($"    pub fn {field.Name}_bytes(&self) -> Option<&[u8]> {{ self.__storage.get({field.Offset}..{field.Offset} + {field.Span}) }}");
            }
            b.AppendLine("}");
        }
    }

    private static bool TryTypedField(MemberRecord field, TypeRecord owner, IReadOnlyDictionary<string, RustTypeInfo> types, out string rustType, out int size)
    {
        rustType = "";
        size = 0;
        if (!RustLowering.TryField(field, types, owner, out string lowered, out _)) return false;
        try
        {
            // Do not make a large nested source declaration an owned array merely
            // to satisfy a typed getter.  The safe representation is the
            // borrower's bounded raw span; the nested view can be constructed by
            // the caller without copying the whole game object.
            if (ContainsLargeSourceDescriptor(lowered, types)) return false;
            if (DescriptorTransport.TryMapField(field, lowered, types, out rustType, out size)) return true;
            if (!RustLowering.TrySizeOf(lowered, field, types, out size)) return false;
            rustType = lowered;
            return size > 0;
        }
        catch (OverflowException)
        {
            rustType = "";
            size = 0;
            return false;
        }
    }

    private static bool ContainsLargeSourceDescriptor(string rustType, IReadOnlyDictionary<string, RustTypeInfo> types)
    {
        rustType = rustType.Trim();
        if (rustType.StartsWith("[", StringComparison.Ordinal) && rustType.LastIndexOf(';') is int separator)
            return ContainsLargeSourceDescriptor(rustType[1..separator].Trim(), types);
        RustTypeInfo? target = types.Values.FirstOrDefault(info => info.RustPath == rustType);
        return target is not null && target.SourceLayoutView && !HasOwnedTransport(target);
    }

    private static bool CollectFields(
        TypeRecord type,
        int baseOffset,
        List<(MemberRecord Field, int Offset)> result,
        HashSet<string> seen,
        IReadOnlyDictionary<string, List<MemberRecord>> membersByOwner,
        IReadOnlyDictionary<string, TypeRecord> allTypesById,
        out string reason)
    {
        reason = "";
        if (!membersByOwner.TryGetValue(type.Id, out List<MemberRecord>? owned)) owned = [];
        foreach (MemberRecord field in owned.Where(value => value.Kind == "Field" && !value.IsStatic && value.ConstantValue is null))
        {
            if (field.FieldOffset is not int offset || !TryAdd(baseOffset, offset, out int absolute))
            {
                reason = "source-field-offset-overflow:" + field.Id;
                return false;
            }
            if (seen.Add(field.Id)) result.Add((field, absolute));
        }
        foreach (InheritanceRecord edge in type.Inheritance.Where(value => value.Declared && value.EffectiveOffset is not null))
        {
            if (edge.EffectiveOffset!.Value < 0 || !TryAdd(baseOffset, edge.EffectiveOffset.Value, out int nestedOffset))
            {
                reason = "source-base-offset-overflow:" + type.Id;
                return false;
            }
            if (!allTypesById.TryGetValue(edge.BaseTypeId, out TypeRecord? parent))
            {
                reason = "source-base-type-missing:" + edge.BaseTypeId;
                return false;
            }
            if (!CollectFields(parent, nestedOffset, result, seen, membersByOwner, allTypesById, out reason)) return false;
        }
        return true;
    }

    private static bool HasSourceOffset(MemberRecord field)
        => field.FieldOffsetVerified || field.Attributes.Any(attribute => attribute.Contains("FieldOffset", StringComparison.Ordinal));

    private static bool Fits(int offset, int size, int extent)
        => offset >= 0 && size > 0 && offset <= extent && size <= extent - offset;

    private static bool TryAdd(int left, int right, out int result)
    {
        result = 0;
        if (left < 0 || right < 0) return false;
        try { result = checked(left + right); return true; }
        catch (OverflowException) { return false; }
    }

    private static string Escape(string value)
        => value.Replace("\\", "\\\\", StringComparison.Ordinal).Replace("\"", "\\\"", StringComparison.Ordinal).Replace("\n", "\\n", StringComparison.Ordinal);
}
