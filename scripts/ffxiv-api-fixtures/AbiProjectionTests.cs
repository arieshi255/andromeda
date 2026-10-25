using Andromeda.FfxivApiGen;

namespace Andromeda.FfxivApiGen
{
    // The focused projection test links the lowerer without the full emitter;
    // this is the narrow metadata shape that lowerer signatures require.
    internal sealed class RustTypeInfo
    {
        public required TypeRecord Record { get; init; }
        public required string RustPath { get; init; }
    }
}

namespace AbiProjectionFixture
{
internal static class Program
{
    private static readonly TypeRecord Owner = new() { Id = "T:Fixture", Name = "Fixture", Signature = "global::Fixture", Kind = "struct", Classification = "native-source", LayoutKind = "explicit", EffectiveSize = 8, Alignment = 8 };
    private static readonly TypeRecord Small = new() { Id = "T:Small", Name = "Small", Signature = "global::Small", Kind = "struct", Classification = "native-source", LayoutKind = "sequential", EffectiveSize = 4, EffectiveStride = 4, Alignment = 2 };
    private static readonly TypeRecord Large = new() { Id = "T:Large", Name = "Large", Signature = "global::Large", Kind = "struct", Classification = "native-source", LayoutKind = "sequential", EffectiveSize = 12, EffectiveStride = 12, Alignment = 4 };
    private static readonly TypeRecord BadVector = new() { Id = "T:BadVector", Name = "BadVector", Signature = "global::BadVector", Kind = "struct", Classification = "native-source", LayoutKind = "sequential", EffectiveSize = 8, EffectiveStride = 8, Alignment = 4 };
    private static readonly TypeRecord Mode = new() { Id = "T:Mode", Name = "Mode", Signature = "global::Mode", Kind = "enum", Classification = "native-source", EnumUnderlyingType = "byte", EffectiveSize = 1, EffectiveStride = 1, Alignment = 1 };
    private static readonly TypeRecord Tiny = new() { Id = "T:Tiny", Name = "Tiny", Signature = "global::Tiny", Kind = "struct", Classification = "native-source", LayoutKind = "sequential", EffectiveSize = 1, EffectiveStride = 1, Alignment = 1 };
    private static readonly TypeRecord ShortAggregate = new() { Id = "T:ShortAggregate", Name = "ShortAggregate", Signature = "global::ShortAggregate", Kind = "struct", Classification = "native-source", LayoutKind = "sequential", EffectiveSize = 2, EffectiveStride = 2, Alignment = 2 };
    private static readonly TypeRecord Transparent = new() { Id = "T:Transparent", Name = "Transparent", Signature = "global::Transparent", Kind = "struct", Classification = "native-source", LayoutKind = "sequential", EffectiveSize = 8, EffectiveStride = 8, Alignment = 8 };

    public static void Main(string[] args)
    {
        if (args.Length != 1) throw new ArgumentException("expected output directory");
        Directory.CreateDirectory(args[0]);
        var types = new Dictionary<string, TypeRecord>(StringComparer.Ordinal)
        {
            [Owner.Signature] = Owner,
            [Small.Signature] = Small,
            [Large.Signature] = Large,
            [BadVector.Signature] = BadVector,
            [Mode.Signature] = Mode,
            [Tiny.Signature] = Tiny,
            [ShortAggregate.Signature] = ShortAggregate,
            [Transparent.Signature] = Transparent
        };
        var rustPaths = new Dictionary<string, string>(StringComparer.Ordinal)
        {
            [Owner.Id] = "crate::fixture::Fixture",
            [Small.Id] = "crate::fixture::Small",
            [Large.Id] = "crate::fixture::Large",
            [BadVector.Id] = "crate::fixture::BadVector",
            [Mode.Id] = "crate::fixture::Mode",
            [Tiny.Id] = "crate::fixture::Tiny",
            [ShortAggregate.Id] = "crate::fixture::ShortAggregate",
            [Transparent.Id] = "crate::fixture::Transparent"
        };
        var members = new Dictionary<string, List<MemberRecord>>(StringComparer.Ordinal)
        {
            [Small.Id] = [Field(Small, "a", "ushort", "ushort", 0), Field(Small, "b", "ushort", "ushort", 2)],
            [Large.Id] = [Field(Large, "a", "ulong", "ulong", 0), Field(Large, "b", "uint", "uint", 8)],
            [BadVector.Id] = [Field(BadVector, "x", "float", "float", 0), Field(BadVector, "y", "float", "float", 4)],
            [Tiny.Id] = [Field(Tiny, "value", "byte", "byte", 0)],
            [ShortAggregate.Id] = [Field(ShortAggregate, "value", "ushort", "ushort", 0)],
            [Transparent.Id] = [Field(Transparent, "value", "ulong", "ulong", 0)]
        };
        AbiProjectionContext projection = AbiProjection.For(types, rustPaths, members);
        Require(projection.TryParameter(Tiny.Signature, Tiny.Signature, "crate::fixture::Tiny", false, out AbiValueProjection tinyProjection, out _)
            && tinyProjection.AbiType == "u8", "one-byte aggregate carrier");
        Require(projection.TryParameter(ShortAggregate.Signature, ShortAggregate.Signature, "crate::fixture::ShortAggregate", false, out AbiValueProjection shortProjection, out _)
            && shortProjection.AbiType == "u16", "two-byte aggregate carrier");
        Require(projection.TryParameter(Transparent.Signature, Transparent.Signature, "crate::fixture::Transparent", false, out AbiValueProjection transparentProjection, out _)
            && transparentProjection.AbiType == "u64", "eight-byte transparent integer wrapper");
        Func<string, string, string?> lower = (display, shape) => display switch
        {
            "global::Fixture" => "crate::fixture::Fixture",
            "global::Small" => "crate::fixture::Small",
            "global::Large" => "crate::fixture::Large",
            "global::BadVector" => "crate::fixture::BadVector",
            "global::Mode" => "crate::fixture::Mode",
            "global::Tiny" => "crate::fixture::Tiny",
            "global::ShortAggregate" => "crate::fixture::ShortAggregate",
            "global::Transparent" => "crate::fixture::Transparent",
            "byte" => "u8",
            "uint" => "u32",
            "ushort" => "u16",
            "ulong" => "u64",
            "float" => "f32",
            _ => null
        };

        string small = Emit(Callable("Small", "global::Small", [Param("value", "global::Small")], isStatic: true), lower, projection);
        Require(small.Contains("unsafe extern \"win64\" fn(u32) -> u32", StringComparison.Ordinal), "small free aggregate integer carrier");
        Require(small.Contains("transmute_copy(&value)", StringComparison.Ordinal), "small aggregate parameter copy");
        Require(small.Contains("transmute_copy(&__andromeda_result)", StringComparison.Ordinal), "small aggregate return copy");
        string smallMember = Emit(Callable("SmallMember", "global::Small", [Param("value", "global::Small")]), lower, projection);
        Require(smallMember.Contains("unsafe extern \"win64\" fn(*mut Self, *mut crate::fixture::Small, u32) -> ()", StringComparison.Ordinal), "small member always uses sret");

        string large = Emit(Callable("Large", "global::Large", [Param("value", "global::Large")]), lower, projection);
        Require(large.Contains("unsafe extern \"win64\" fn(*mut Self, *mut crate::fixture::Large, *const crate::fixture::Large) -> ()", StringComparison.Ordinal), "large member this/sret and indirect parameter ordering");
        Require(large.Contains("let __andromeda_value_storage = __AndromedaAligned_value(value);", StringComparison.Ordinal), "large parameter aligned temporary");
        Require(large.Contains("__andromeda_receiver, __andromeda_return.0.as_mut_ptr()", StringComparison.Ordinal), "member this precedes sret");

        string freeLarge = Emit(Callable("FreeLarge", "global::Large", [Param("value", "global::Large")], isStatic: true), lower, projection);
        Require(freeLarge.Contains("unsafe extern \"win64\" fn(*mut crate::fixture::Large, *const crate::fixture::Large) -> ()", StringComparison.Ordinal), "free sret precedes argument");
        Require(freeLarge.Contains("__andromeda_return.0.as_mut_ptr(), __andromeda_value_abi", StringComparison.Ordinal), "free sret call sequence");

        string virtualLarge = Emit(Callable("VirtualLarge", "global::Large", [], bindingKind: "virtual", vtableSlot: 0), lower, projection);
        Require(virtualLarge.Contains("unsafe extern \"win64\" fn(*mut Self, *mut crate::fixture::Large) -> ()", StringComparison.Ordinal), "virtual this/sret ordering");

        string mode = Emit(Callable("Mode", "global::Mode", [Param("mode", "global::Mode")]), lower, projection);
        Require(mode.Contains("unsafe extern \"win64\" fn(*mut Self, u8) -> u8", StringComparison.Ordinal), "enum scalar projection");

        string mixed = Emit(Callable("Mixed", "ulong", [Param("integer", "uint"), Param("real", "float"), Param("tail", "ulong")]), lower, projection);
        Require(mixed.Contains("unsafe extern \"win64\" fn(*mut Self, u32, f32, u64) -> u64", StringComparison.Ordinal), "mixed float/integer parameter projection");

        MemberRecord callback = Callable("Callback", "global::Mode", [new ParameterRecord { Name = "callback", Type = "delegate* unmanaged<global::Small, global::Large>", TypeShape = "function-pointer(Unmanaged;None:global::Small)->global::Large" }]);
        string callbackSource = Emit(callback, lower, projection);
        Require(callbackSource.Contains("Option<unsafe extern \"win64\" fn(*mut crate::fixture::Large, u32) -> ()>", StringComparison.Ordinal), "aggregate callback projection");

        MemberRecord bad = Callable("BadVector", "global::BadVector", [Param("value", "global::BadVector")]);
        string? badSource = CallableEmitter.Emit(bad, "crate::Fixture", lower, out string? badReason, abiProjection: projection);
        Require(badSource is null && badReason is not null && badReason.Contains("floating-register-class", StringComparison.Ordinal), "unsupported aggregate is rejected");

        string mutated = large.Replace("*const crate::fixture::Large", "crate::fixture::Large", StringComparison.Ordinal);
        Require(ValidateLargeProjection(large), "large projection validator accepts reviewed output");
        Require(!ValidateLargeProjection(mutated), "wrong projection mutation fails validator");

        File.WriteAllText(Path.Combine(args[0], "projected-callables.rs"), small + smallMember + large + freeLarge + virtualLarge + mode + mixed + callbackSource);
        string MethodName(string source) => System.Text.RegularExpressions.Regex.Match(source, @"pub unsafe fn (\w+)").Groups[1].Value;
        File.WriteAllText(Path.Combine(args[0], "abi-calls.rs"), $$"""
            pub unsafe fn run_generated<P: crate::native::support::NativeProvider>(context: &crate::native::support::NativeExecutionContext<'_, P>) {
               let mut receiver = crate::fixture::Fixture { value: 10 };
               let cpp_object = unsafe { crate::fixture_object() };
              let small = crate::fixture::Small { a: 1, b: 2 };
               let small_result = unsafe { crate::fixture::Fixture::{{MethodName(small)}}(context, small).unwrap() };
               assert_eq!((small_result.a, small_result.b), (11, 23));
               let small_member_result = unsafe { crate::fixture::Fixture::{{MethodName(smallMember)}}(cpp_object, context, small).unwrap() };
               assert_eq!((small_member_result.a, small_member_result.b), (11, 23));
              let large = crate::fixture::Large { a: 1, b: 2, c: 3 };
               let large_result = unsafe { crate::fixture::Fixture::{{MethodName(large)}}(cpp_object, context, large).unwrap() };
               assert_eq!((large_result.a, large_result.b, large_result.c), (101, 202, 303));
               let free_result = unsafe { crate::fixture::Fixture::{{MethodName(freeLarge)}}(context, large).unwrap() };
               assert_eq!((free_result.a, free_result.b, free_result.c), (1001, 2002, 3003));
               let virtual_result = unsafe { crate::fixture::Fixture::{{MethodName(virtualLarge)}}(cpp_object, context).unwrap() };
               assert_eq!((virtual_result.a, virtual_result.b, virtual_result.c), (501, 602, 703));
              let mode = unsafe { crate::fixture::Fixture::{{MethodName(mode)}}(&mut receiver, context, crate::fixture::Mode(7)).unwrap() };
              assert_eq!(mode.0, 9);
              let mixed = unsafe { crate::fixture::Fixture::{{MethodName(mixed)}}(&mut receiver, context, 3, 2.5, 40).unwrap() };
              assert_eq!(mixed, 55);
              unsafe extern "win64" fn aggregate_callback(out: *mut crate::fixture::Large, value: u32) {
                unsafe { *out = crate::fixture::Large { a: value + 1, b: 20, c: 30 }; }
              }
              let callback_result = unsafe { crate::fixture::Fixture::{{MethodName(callbackSource)}}(&mut receiver, context, Some(aggregate_callback)).unwrap() };
              assert_eq!(callback_result.0, 61);
              let nullable_none = unsafe { crate::fixture::Fixture::{{MethodName(callbackSource)}}(&mut receiver, context, None).unwrap() };
              assert_eq!(nullable_none.0, 0);
            }
            """);
         File.WriteAllText(Path.Combine(args[0], "abi-projection-summary.txt"), "small=member-this-rax-integer-carrier\nlarge=member-this-then-sret-and-aligned-indirect\nfree=retbuf-first\nvirtual=member-this-then-sret\nenum=scalar\ncallback=aggregate-sret\nunsupported-vector=rejected\nmutation=failed-as-expected\n");
    }

    private static MemberRecord Field(TypeRecord owner, string name, string type, string shape, int offset) => new() { Id = $"F:{owner.Name}.{name}", ContainingTypeId = owner.Id, Name = name, Kind = "Field", Type = type, TypeShape = shape, FieldOffset = offset, FieldOffsetVerified = true };
    private static ParameterRecord Param(string name, string type) => new() { Name = name, Type = type, TypeShape = type };
    private static MemberRecord Callable(string name, string returnType, IReadOnlyList<ParameterRecord> parameters, bool isStatic = false, string bindingKind = "member", int? vtableSlot = null) => new() { Id = "M:Fixture." + name, Name = name, Signature = "Fixture." + name, BindingKind = bindingKind, BindingAddress = name switch { "Small" => "51 01", "Large" => "52 01", "Mode" => "53 01", "Callback" => "54 01", "Mixed" => "55 01", "FreeLarge" => "56 01", "SmallMember" => "57 01", _ => "48 8B" }, IsStatic = isStatic, VtableSlot = vtableSlot, ReturnType = returnType, Type = returnType, TypeShape = returnType, Parameters = parameters.ToList() };
    private static string Emit(MemberRecord member, Func<string, string, string?> lower, AbiProjectionContext projection) => CallableEmitter.Emit(member, "crate::fixture::Fixture", lower, out string? rejection, abiProjection: projection) ?? throw new InvalidOperationException(member.Id + ": " + rejection);
        private static bool ValidateLargeProjection(string source) => source.Contains("fn(*mut Self, *mut crate::fixture::Large, *const crate::fixture::Large) -> ()", StringComparison.Ordinal) && source.Contains("__andromeda_receiver, __andromeda_return.0.as_mut_ptr()", StringComparison.Ordinal) && source.Contains("__AndromedaAligned_value", StringComparison.Ordinal);
    private static void Require(bool condition, string message) { if (!condition) throw new InvalidOperationException(message); }
}
}
