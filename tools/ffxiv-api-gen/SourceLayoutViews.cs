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
        bool rawFields,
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
        var orderedFields = fields.OrderBy(value => value.Offset).ThenBy(value => value.Field.Id, StringComparer.Ordinal).ToList();
        var usedNames = new HashSet<string>(StringComparer.Ordinal);
        foreach ((MemberRecord field, int offset) in orderedFields)
        {
            string name = RustFormatting.SnakeCase(field.Name);
            if (!usedNames.Add(name))
            {
                string suffix = "_at_" + offset.ToString("X", System.Globalization.CultureInfo.InvariantCulture);
                name += suffix;
                if (!usedNames.Add(name))
                {
                    name = RustFormatting.SnakeCase(field.Name) + suffix + "_" + Repository.Sha(field.Id)[..8];
                    if (!usedNames.Add(name))
                    {
                        reason = "source-accessor-name-collision:" + field.Id;
                        return false;
                    }
                }
            }
            int? next = fields.Where(value => value.Offset > offset).Select(value => (int?)value.Offset).OrderBy(value => value).FirstOrDefault();
            int remaining = next is int nextOffset ? nextOffset - offset : extent - offset;
            if (remaining <= 0 || offset > extent)
            {
                reason = "source-field-offset-out-of-declared-extent:" + field.Id;
                return false;
            }

            if (!rawFields && TryTypedField(field, type, types, out string rustType, out int size))
            {
                if (!Fits(offset, size, extent))
                {
                    reason = "source-field-span-out-of-declared-extent:" + field.Id;
                    return false;
                }
                plans.Add(new FieldPlan(field, name, offset, size, rustType, true, null, null));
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
                plans.Add(new FieldPlan(field, name, offset, remaining, null, false, "bounded-source-bytes-not-field-extent", "bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent"));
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
        string aliases = string.Join(",", plan.Fields.GroupBy(field => field.Offset).Where(group => group.Count() > 1).OrderBy(group => group.Key).Select(group => group.Key.ToString(System.Globalization.CultureInfo.InvariantCulture) + "[" + string.Join("|", group.Select(field => field.Field.Id).OrderBy(value => value, StringComparer.Ordinal)) + "]"));
        return $"source-explicit-layout-view; declared-extent:{plan.Extent}; {witness}; {offsets}; {stride}; {fieldFailures}; storage-aliases:{(aliases.Length == 0 ? "none" : aliases)}; pending-known-fields:{(pending.Length == 0 ? "none" : pending)}; no-measured-native-alignment-or-stride";
    }

    public static bool HasOwnedTransport(RustTypeInfo info)
        => info.SourceLayoutView && info.SourceExtent is int extent && extent <= OwnedTransportLimit;

    public static string ViewTypeName(RustTypeInfo info, IReadOnlyDictionary<string, RustTypeInfo> types)
        => types is EmissionTypeIndex indexed ? indexed.ViewTypeName(info) : types.Values.Any(candidate => candidate != info && candidate.Name == info.Name + "View") ? info.Name + "SourceLayoutView" : info.Name + "View";

    public static string TransportTypeName(RustTypeInfo info, IReadOnlyDictionary<string, RustTypeInfo> types)
        => types is EmissionTypeIndex indexed ? indexed.TransportTypeName(info) : types.Values.Any(candidate => candidate != info && candidate.Name == info.Name + "Bytes") ? info.Name + "SourceLayoutBytes" : info.Name + "Bytes";

    public static string TransportRustPath(RustTypeInfo info, IReadOnlyDictionary<string, RustTypeInfo> types)
    {
        if (types is EmissionTypeIndex indexed) return indexed.TransportRustPath(info);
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
        foreach (FieldPlan field in plan.Fields)
            b.AppendLine($"    pub const {RustFormatting.UpperSnakeCase(field.Name)}_SOURCE_OFFSET: usize = {field.Offset};");
        b.AppendLine("}");
        var functionFields = plan.Fields.Where(field => field.Field.TypeShape.StartsWith("function-pointer(", StringComparison.Ordinal)).ToList();
        if (functionFields.Count != 0)
        {
            b.AppendLine(RustFormatting.BoundaryMarker);
            b.AppendLine($"impl {info.Name} {{");
            foreach (FieldPlan field in functionFields)
            {
                // Use the normalized, collision-free accessor name here as
                // well. Inherited interface storage can expose two distinct
                // function-pointer declarations with the same source name.
                string constant = RustFormatting.UpperSnakeCase(field.Name);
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
        b.AppendLine("    pub fn new(bytes: &'a [u8]) -> core::option::Option<Self> { bytes.get(..Self::SOURCE_DECLARED_EXTENT).map(|_| Self { bytes }) }");
        b.AppendLine("    pub fn from_slice(bytes: &'a [u8]) -> core::option::Option<Self> { Self::new(bytes) }");
        b.AppendLine("    pub fn as_bytes(&self) -> &'a [u8] { &self.bytes[..Self::SOURCE_DECLARED_EXTENT] }");
        b.AppendLine("}");
        AppendAddressView(b, plan, info, types, allTypesById);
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
                b.AppendLine($"    pub fn {field.Name}_bytes(&self) -> core::option::Option<&'a [u8]> {{ self.bytes.get({field.Offset}..{field.Offset} + {field.Span}) }}");
            }
            b.AppendLine("}");
        }

        if (plan.HasOwnedTransport)
            AppendOwnedTransport(b, plan, info, types);
        return b.ToString();
    }

    private static void AppendAddressView(StringBuilder b, Plan plan, RustTypeInfo info, IReadOnlyDictionary<string, RustTypeInfo> types, IReadOnlyDictionary<string, TypeRecord> allTypesById)
    {
        string addressName = info.Name + "AddressView";
        b.AppendLine(RustFormatting.BoundaryMarker);
        b.AppendLine($"pub struct {addressName} {{ address: *mut u8, available: usize }}");
        b.AppendLine(RustFormatting.BoundaryMarker);
        b.AppendLine($"impl {addressName} {{");
        b.AppendLine($"    pub const SOURCE_DECLARED_EXTENT: usize = {plan.Extent};");
        b.AppendLine("    /// Constructed from the original native object address; no byte copy is made.");
         b.AppendLine($"    pub unsafe fn from_address(address: *mut u8, available: usize) -> core::option::Option<Self> {{ if address.is_null() || available < Self::SOURCE_DECLARED_EXTENT {{ None }} else {{ Some(Self {{ address, available }}) }} }}");
         b.AppendLine("    pub unsafe fn from_address_range(address: *mut u8, available: usize) -> core::option::Option<Self> { if address.is_null() || available == 0 { None } else { Some(Self { address, available }) } }");
        b.AppendLine("    pub fn address(&self) -> *mut u8 { self.address }");
         b.AppendLine("    fn field_address(&self, offset: usize, width: usize) -> core::option::Option<*mut u8> { if self.address.is_null() || offset > self.available || width > self.available - offset { None } else { Some(unsafe { self.address.add(offset) }) } }");
        b.AppendLine("}");

        var usedAddressNames = new HashSet<string>(StringComparer.Ordinal);
        foreach (FieldPlan field in plan.Fields)
            usedAddressNames.Add(field.Name + "_address");

        foreach (InheritanceRecord edge in info.Record.Inheritance.Where(static value => value.Declared && value.EffectiveOffset is not null).OrderBy(static value => value.Order))
        {
            if (!allTypesById.TryGetValue(edge.BaseTypeId, out TypeRecord? parent)) continue;
            RustTypeInfo? parentInfo = types.Values.FirstOrDefault(value => value.Record.Id == parent.Id);
            if (parentInfo is null || !parentInfo.SourceLayoutView) continue;
            string alias = RustFormatting.SnakeCase(parent.Name);
            string methodName = "base_" + alias;
            if (!usedAddressNames.Add(methodName))
            {
                methodName += "_at_" + edge.EffectiveOffset!.Value.ToString("X", System.Globalization.CultureInfo.InvariantCulture);
                if (!usedAddressNames.Add(methodName))
                {
                    methodName += "_" + Repository.Sha(edge.BaseTypeId)[..8];
                    if (!usedAddressNames.Add(methodName))
                    {
                        continue;
                    }
                }
            }
            int offset = edge.EffectiveOffset!.Value;
            b.AppendLine(RustFormatting.BoundaryMarker);
             b.AppendLine($"impl {addressName} {{ pub unsafe fn {methodName}(&self) -> core::option::Option<*mut {parentInfo.RustPath}> {{ self.field_address({offset}, 1).map(|address| address.cast()) }} }}");
        }

        foreach (FieldPlan field in plan.Fields)
        {
            RustTypeInfo? target = SourceTarget(field.Field.Type, types);
            if (target is null) continue;
            bool pointer = RustLowering.IsPointerLike(field.Field.TypeShape) || RustLowering.IsPointerLike(field.Field.Type);
            // An address view returns the field's native address; it does not
            // decode or copy the pointee. For aggregate fields, one readable
            // byte at the source offset is sufficient and lets callers request
            // only the selected range they actually inspect.
            int width = pointer ? 8 : 1;
            string targetPath = target.RustPath;
            string method = field.Name + "_address";
            b.AppendLine(RustFormatting.BoundaryMarker);
            b.AppendLine($"impl {addressName} {{");
             b.AppendLine($"    pub unsafe fn {method}(&self) -> core::option::Option<*mut {targetPath}> {{");
            b.AppendLine($"        let field = self.field_address({field.Offset}, {Math.Max(1, Math.Min(width, plan.Extent - field.Offset))})?;");
            if (pointer)
            {
                b.AppendLine($"        let value: *mut {targetPath} = core::ptr::read_unaligned(field.cast());");
                b.AppendLine("        if value.is_null() { None } else { Some(value) }");
            }
            else
                b.AppendLine("        Some(field.cast())");
            b.AppendLine("    }");
            b.AppendLine("}");
        }
    }

    private static RustTypeInfo? SourceTarget(string type, IReadOnlyDictionary<string, RustTypeInfo> types)
    {
        string normalized = type.Replace("global::", "", StringComparison.Ordinal).Trim();
        while (normalized.EndsWith('*')) normalized = normalized[..^1].Trim();
        return types.Values.FirstOrDefault(value => value.SourceLayoutView && value.Record.Signature.Replace("global::", "", StringComparison.Ordinal) == normalized);
    }

    private static void AppendTypedAccessor(StringBuilder b, FieldPlan field, IReadOnlyDictionary<string, RustTypeInfo> types)
    {
        string rustType = field.RustType!;
        string? viewType = ViewType(rustType, types);
        if (viewType is not null)
        {
             b.AppendLine($"    pub fn {field.Name}(&self) -> core::option::Option<{viewType}<'a>> {{ {viewType}::from_slice(self.bytes.get({field.Offset}..)?) }}");
            return;
        }
         b.AppendLine($"    pub fn {field.Name}(&self) -> core::option::Option<{rustType}> {{ let bytes = self.bytes.get({field.Offset}..{field.Offset} + {field.Span})?; Some(unsafe {{ core::ptr::read_unaligned(bytes.as_ptr().cast()) }}) }}");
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
        b.AppendLine("    pub fn from_slice(bytes: &[u8]) -> core::option::Option<Self> { let source = bytes.get(..Self::SOURCE_DECLARED_EXTENT)?; let mut value = Self { __storage: [0; Self::SOURCE_DECLARED_EXTENT] }; value.__storage.copy_from_slice(source); Some(value) }");
        b.AppendLine("    pub fn as_bytes(&self) -> &[u8] { &self.__storage }");
        b.AppendLine("}");
        foreach (FieldPlan field in plan.Fields)
        {
            b.AppendLine(RustFormatting.BoundaryMarker);
            b.AppendLine($"impl {transportName} {{");
            if (field.Typed)
            {
                b.AppendLine($"    pub fn {field.Name}(&self) -> core::option::Option<{field.RustType}> {{ let bytes = self.__storage.get({field.Offset}..{field.Offset} + {field.Span})?; Some(unsafe {{ core::ptr::read_unaligned(bytes.as_ptr().cast()) }}) }}");
            }
            else
            {
                b.AppendLine($"    /// Bounded source bytes; this span is not the field extent and has no typed mapping.");
                b.AppendLine($"    /// Evidence: {field.RawSpanEvidence}");
                b.AppendLine($"    pub fn {field.Name}_bytes(&self) -> core::option::Option<&[u8]> {{ self.__storage.get({field.Offset}..{field.Offset} + {field.Span}) }}");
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
        RustTypeInfo? target = types is EmissionTypeIndex indexed ? indexed.FindRustPath(rustType) : types.Values.FirstOrDefault(info => info.RustPath == rustType);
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
            // Only the generator's exact StructSize declaration is proven
            // metadata. Every other generated no-offset field fails closed.
            if (IsProvenGeneratedMetadata(field)) continue;
            if (field.FieldOffset is not int offset || !TryAdd(baseOffset, offset, out int absolute))
            {
                reason = "source-field-offset-overflow:" + field.Id;
                return false;
            }
            // The same source declaration can be reached through repeated
            // interface paths.  Collapse only an exact declaration at the
            // exact storage address; a different address is a distinct
            // inherited storage witness and must remain an alias.
            if (seen.Add(field.Id + "@" + absolute.ToString(System.Globalization.CultureInfo.InvariantCulture))) result.Add((field, absolute));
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

    private static bool IsProvenGeneratedMetadata(MemberRecord field)
        => field.Origin == "generated"
            && field.FieldOffset is null
            && field.Name == "StructSize"
            && field.SourcePath.EndsWith(".InteropGenerator.g.cs", StringComparison.Ordinal);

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
