using System.Text.RegularExpressions;
using Andromeda.FfxivApiGen;

namespace CallableEmitterFixture;

internal static class Program
{
    private static readonly Func<string, string, string?> Lower = static (display, shape) => display.Replace("global::System.", "", StringComparison.Ordinal) switch
    {
        "Int64" => "i64",
        "UInt64" => "u64",
        "Double" => "f64",
        "UInt16" => "u16",
        "Int32" => "i32",
        "Void*" => "*mut core::ffi::c_void",
        "void" or "System.Void" => "()",
        _ => null
    };

    public static void Main(string[] args)
    {
        if (args.Length != 1) throw new ArgumentException("expected output directory");
        Directory.CreateDirectory(args[0]);

        MemberRecord member = new()
        {
            Id = "M:Fixture.Add(System.Int64,System.Int64)",
            Name = "Add",
            Signature = "Fixture.Add(long, long)",
            BindingKind = "member",
            BindingAddress = "4A 8B",
            ReturnType = "global::System.Int64",
            Type = "global::System.Int64",
            TypeShape = "global::System.Int64",
            Parameters =
            [
                new ParameterRecord { Name = "left", Type = "global::System.Int64", TypeShape = "global::System.Int64" },
                new ParameterRecord { Name = "right", Type = "global::System.Int64", TypeShape = "global::System.Int64" }
            ]
        };
        MemberRecord scalar3 = new()
        {
            Id = "M:Fixture.Mix(System.Int64,System.Double,System.Int64)",
            Name = "Mix",
            Signature = "Fixture.Mix(long, double, long)",
            BindingKind = "member",
            BindingAddress = "49 8B",
            ReturnType = "global::System.Int64",
            Type = "global::System.Int64",
            TypeShape = "global::System.Int64",
            Parameters =
            [
                new ParameterRecord { Name = "first", Type = "global::System.Int64", TypeShape = "global::System.Int64" },
                new ParameterRecord { Name = "middle", Type = "global::System.Double", TypeShape = "global::System.Double" },
                new ParameterRecord { Name = "last", Type = "global::System.Int64", TypeShape = "global::System.Int64" }
            ]
        };
        MemberRecord virtualMember = new()
        {
            Id = "M:Fixture.VirtualAdd(System.Int64)",
            Name = "VirtualAdd",
            Signature = "Fixture.VirtualAdd(long)",
            BindingKind = "virtual",
            VtableSlot = 0,
            ReturnType = "global::System.Int64",
            Type = "global::System.Int64",
            TypeShape = "global::System.Int64",
            Parameters = [new ParameterRecord { Name = "value", Type = "global::System.Int64", TypeShape = "global::System.Int64" }]
        };
        MemberRecord staticAddress = new()
        {
            Id = "F:Fixture.StaticData",
            Name = "StaticData",
            Signature = "Fixture.StaticData",
            BindingKind = "static-address",
            BindingAddress = "BB",
            StaticIndirection = true,
            ReturnType = "global::System.UInt64",
            Type = "global::System.UInt64",
            TypeShape = "global::System.UInt64"
        };

        Func<string, string, string?> TypedLower = (display, shape) => shape.StartsWith("function-pointer(", StringComparison.Ordinal)
            ? FunctionPointerLowering.Lower(display, shape, Lower, out _)
            : Lower(display, shape);

        string Emit(MemberRecord record)
        {
            string? source = CallableEmitter.Emit(record, "crate::Fixture", TypedLower, out string? rejection);
            if (source is null) throw new InvalidOperationException($"{record.Id}: {rejection}");
            return source;
        }

        string memberSource = Emit(member);
        string scalar3Source = Emit(scalar3);
        string virtualSource = Emit(virtualMember);
        string staticSource = Emit(staticAddress);
        MemberRecord collision = new()
        {
            Id = "M:Fixture.ContextAddress(System.Int64,System.Int64)",
            Name = "ContextAddress",
            Signature = "Fixture.ContextAddress(long, long)",
            BindingKind = "member",
            BindingAddress = "48 8B",
            ReturnType = "global::System.Int64",
            Type = "global::System.Int64",
            TypeShape = "global::System.Int64",
            Parameters =
            [
                new ParameterRecord { Name = "context", Type = "global::System.Int64", TypeShape = "global::System.Int64" },
                new ParameterRecord { Name = "address", Type = "global::System.Int64", TypeShape = "global::System.Int64" }
            ]
        };
        string collisionSource = Emit(collision);
        if (!memberSource.Contains("receiver: *mut Self", StringComparison.Ordinal) || memberSource.Contains("&self", StringComparison.Ordinal)) throw new InvalidOperationException("raw receiver ABI was not emitted");
        if (!memberSource.Contains("context.prepare::<crate::native::binding_metadata::Binding_", StringComparison.Ordinal)) throw new InvalidOperationException("profile preparation was not emitted");
        if (!memberSource.Contains("unsafe extern \"win64\" fn(*mut Self, i64, i64) -> i64", StringComparison.Ordinal)) throw new InvalidOperationException("member ABI was not emitted");
        if (!scalar3Source.Contains("fn(*mut Self, i64, f64, i64)", StringComparison.Ordinal)) throw new InvalidOperationException("scalar3 ABI was not emitted");
        if (!virtualSource.Contains("adjusted_receiver", StringComparison.Ordinal) || virtualSource.Contains("virtual_target", StringComparison.Ordinal) || virtualSource.Contains("(),", StringComparison.Ordinal)) throw new InvalidOperationException("virtual profile route failed");
        if (!staticSource.Contains("prepare_data::<crate::native::binding_metadata::Binding_", StringComparison.Ordinal) || staticSource.Contains("resolve_signature_data", StringComparison.Ordinal) || staticSource.Contains("transmute_copy", StringComparison.Ordinal)) throw new InvalidOperationException("static profile route failed");
        if (!collisionSource.Contains("__andromeda_arg_0", StringComparison.Ordinal) || !collisionSource.Contains("__andromeda_function(__andromeda_receiver, __andromeda_arg_0, address)", StringComparison.Ordinal)) throw new InvalidOperationException("source parameter collision was rejected or dropped");

        const string callbackShape = "function-pointer(Unmanaged;None:global::System.Int64,In:global::System.UInt16,Ref:pointer(global::System.Void))->global::System.Int32";
        string? callbackType = FunctionPointerLowering.Lower(
            "delegate* unmanaged<global::System.Int64, global::System.UInt16, ref global::System.Void*, global::System.Int32>",
            callbackShape,
            Lower,
            out string? callbackRejection);
        if (callbackType != "Option<unsafe extern \"win64\" fn(i64, *const u16, *mut *mut core::ffi::c_void) -> i32>" || callbackRejection is not null)
            throw new InvalidOperationException("typed callback lowering failed: " + callbackRejection);

        string? managedType = FunctionPointerLowering.Lower(
            "delegate* managed<global::System.Int64, global::System.Int64>",
            "function-pointer(Default;None:global::System.Int64)->global::System.Int64",
            Lower,
            out string? managedRejection);
        if (managedType is not null || managedRejection is null || !managedRejection.Contains("managed", StringComparison.OrdinalIgnoreCase))
            throw new InvalidOperationException("managed function-pointer convention was accepted");

        MemberRecord callbackMember = new()
        {
            Id = "M:Fixture.CallCallback(delegate*,System.Int64)",
            Name = "CallCallback",
            Signature = "Fixture.CallCallback(delegate*, long)",
            BindingKind = "member",
            BindingAddress = "CC",
            ReturnType = "global::System.Int64",
            Type = "global::System.Int64",
            TypeShape = "global::System.Int64",
            Parameters =
            [
                new ParameterRecord
                {
                    Name = "callback",
                    Type = "delegate* unmanaged<global::System.Int64, global::System.Int64>",
                    TypeShape = "function-pointer(Unmanaged;None:global::System.Int64)->global::System.Int64"
                },
                new ParameterRecord { Name = "value", Type = "global::System.Int64", TypeShape = "global::System.Int64" }
            ]
        };
        string callbackMemberSource = Emit(callbackMember);
        if (!callbackMemberSource.Contains("Option<unsafe extern \"win64\" fn(i64) -> i64>", StringComparison.Ordinal))
            throw new InvalidOperationException("callable callback argument was not emitted");

        MemberRecord registerCallback = new()
        {
            Id = "M:Fixture.RegisterCallback(delegate*,System.Void*)",
            Name = "RegisterCallback",
            Signature = "Fixture.RegisterCallback(delegate*, void*)",
            BindingKind = "member",
            BindingAddress = "D0",
            IsStatic = true,
            ReturnType = "global::System.Int64",
            Type = "global::System.Int64",
            TypeShape = "global::System.Int64",
            Parameters =
            [
                new ParameterRecord
                {
                    Name = "callback",
                    Type = "delegate* unmanaged<global::System.Int64, global::System.Void*, global::System.Int64>",
                    TypeShape = "function-pointer(Unmanaged;None:global::System.Int64,None:pointer(global::System.Void))->global::System.Int64"
                },
                new ParameterRecord { Name = "userdata", Type = "global::System.Void*", TypeShape = "pointer(global::System.Void)" }
            ]
        };
        MemberRecord invokeRegistered = new()
        {
            Id = "M:Fixture.InvokeRegistered(System.Int64)", Name = "InvokeRegistered", Signature = "Fixture.InvokeRegistered(long)",
            BindingKind = "member", BindingAddress = "D1", IsStatic = true, ReturnType = "global::System.Int64",
            Type = "global::System.Int64", TypeShape = "global::System.Int64",
            Parameters = [new ParameterRecord { Name = "value", Type = "global::System.Int64", TypeShape = "global::System.Int64" }]
        };
        MemberRecord unregisterCallback = new()
        {
            Id = "M:Fixture.UnregisterCallback", Name = "UnregisterCallback", Signature = "Fixture.UnregisterCallback()",
            BindingKind = "member", BindingAddress = "D2", IsStatic = true, ReturnType = "global::System.Int64",
            Type = "global::System.Int64", TypeShape = "global::System.Int64"
        };
        MemberRecord quiesceCallback = new()
        {
            Id = "M:Fixture.QuiesceCallback", Name = "QuiesceCallback", Signature = "Fixture.QuiesceCallback()",
            BindingKind = "member", BindingAddress = "D3", IsStatic = true, ReturnType = "global::System.Int64",
            Type = "global::System.Int64", TypeShape = "global::System.Int64"
        };
        string registerCallbackSource = Emit(registerCallback);
        string invokeRegisteredSource = Emit(invokeRegistered);
        string unregisterCallbackSource = Emit(unregisterCallback);
        string quiesceCallbackSource = Emit(quiesceCallback);
        if (!registerCallbackSource.Contains("Option<unsafe extern \"win64\" fn(i64, *mut core::ffi::c_void) -> i64>", StringComparison.Ordinal))
            throw new InvalidOperationException("registration callback ABI was not emitted");

        MemberRecord enumScalar = new()
        {
            Id = "M:Fixture.EnumScalar(global::Fixture.Mode)",
            Name = "EnumScalar",
            Signature = "Fixture.EnumScalar(Mode)",
            BindingKind = "member",
            BindingAddress = "CE",
            ReturnType = "global::Fixture.Mode",
            Type = "global::Fixture.Mode",
            TypeShape = "global::Fixture.Mode",
            Parameters = [new ParameterRecord { Name = "mode", Type = "global::Fixture.Mode", TypeShape = "global::Fixture.Mode" }]
        };
        string? enumSource = CallableEmitter.Emit(
            enumScalar,
            "crate::Fixture",
            static (_, _) => "Mode",
            out string? enumRejection,
            static (display, _) => display.Contains("Mode", StringComparison.Ordinal));
        if (enumSource is null || enumRejection is not null || !enumSource.Contains("fn(*mut Self, Mode) -> Mode", StringComparison.Ordinal))
            throw new InvalidOperationException("reviewed enum scalar ABI was not emitted: " + enumRejection);

        MemberRecord pointerWrapper = new()
        {
            Id = "M:Fixture.PointerWrapper(global::Fixture.PointerWrapper)",
            Name = "PointerWrapper",
            Signature = "Fixture.PointerWrapper(PointerWrapper)",
            BindingKind = "member",
            BindingAddress = "CF",
            ReturnType = "global::Fixture.PointerWrapper",
            Type = "global::Fixture.PointerWrapper",
            TypeShape = "global::Fixture.PointerWrapper",
            Parameters = [new ParameterRecord { Name = "pointer", Type = "global::Fixture.PointerWrapper", TypeShape = "global::Fixture.PointerWrapper" }]
        };
        string? wrapperSource = CallableEmitter.Emit(
            pointerWrapper,
            "crate::Fixture",
            static (_, _) => "*mut core::ffi::c_void",
            out string? wrapperRejection,
            static (display, _) => display.Contains("PointerWrapper", StringComparison.Ordinal));
        if (wrapperSource is null || wrapperRejection is not null || !wrapperSource.Contains("fn(*mut Self, *mut core::ffi::c_void) -> *mut core::ffi::c_void", StringComparison.Ordinal))
            throw new InvalidOperationException("reviewed pointer-wrapper ABI was not emitted: " + wrapperRejection);
        MemberRecord aggregate = new()
        {
            Id = "M:Fixture.Aggregate(Fixture.Aggregate)",
            Name = "Aggregate",
            Signature = "Fixture.Aggregate(Fixture.Aggregate)",
            BindingKind = "member",
            BindingAddress = "48 8B",
            ReturnType = "Fixture.Aggregate",
            Type = "Fixture.Aggregate",
            TypeShape = "Fixture.Aggregate",
            Parameters = [new ParameterRecord { Name = "value", Type = "Fixture.Aggregate", TypeShape = "Fixture.Aggregate" }]
        };
        string? aggregateSource = CallableEmitter.Emit(aggregate, "crate::Fixture", static (_, _) => "Aggregate", out string? aggregateRejection);
        if (aggregateSource is not null || aggregateRejection is null || !aggregateRejection.Contains("aggregate-return-abi-unproven", StringComparison.Ordinal)) throw new InvalidOperationException("aggregate ABI was not rejected");

        string all = memberSource + scalar3Source + virtualSource + staticSource + callbackMemberSource + registerCallbackSource + invokeRegisteredSource + unregisterCallbackSource + quiesceCallbackSource;
        File.WriteAllText(Path.Combine(args[0], "callable.rs"), all);
        string memberName = MethodName(memberSource);
        string scalar3Name = MethodName(scalar3Source);
        string virtualName = MethodName(virtualSource);
        string staticName = MethodName(staticSource);
        string registerName = MethodName(registerCallbackSource);
        string invokeName = MethodName(invokeRegisteredSource);
        string unregisterName = MethodName(unregisterCallbackSource);
        string quiesceName = MethodName(quiesceCallbackSource);
        File.WriteAllText(Path.Combine(args[0], "callable_calls.rs"), $$"""
            unsafe fn run_generated<P: crate::native::support::NativeProvider>(context: &crate::native::support::NativeExecutionContext<'_, P>, member_object: *mut crate::Fixture, virtual_object: *mut crate::Fixture, expected_static: u64) {
              unsafe {
                assert_eq!(crate::Fixture::{{memberName}}(member_object, context, 4, 5).unwrap(), 119);
                assert_eq!((*member_object).value, 110);
                assert_eq!(crate::Fixture::{{scalar3Name}}(member_object, context, 4, 2.0, 5).unwrap(), 121);
                assert_eq!(crate::Fixture::{{virtualName}}(virtual_object, context, 5).unwrap(), 35);
                assert_eq!(crate::Fixture::{{staticName}}(context).unwrap().unwrap().address(), expected_static);
                let mut drop_count = 0u32;
                {
                  let mut state = crate::RetainedCallbackState { counter: 0, drop_count: &mut drop_count as *mut u32 };
                  let userdata = (&mut state as *mut crate::RetainedCallbackState).cast::<core::ffi::c_void>();
                  assert_eq!(crate::Fixture::{{registerName}}(context, Some(crate::retained_callback), userdata).unwrap(), 1);
                  assert_eq!(crate::Fixture::{{invokeName}}(context, 7).unwrap(), 7);
                  assert_eq!(state.counter, 7);
                  assert_eq!(crate::Fixture::{{unregisterName}}(context).unwrap(), 1);
                  assert_eq!(crate::Fixture::{{invokeName}}(context, 9).unwrap(), -1);
                  assert_eq!(crate::Fixture::{{quiesceName}}(context).unwrap(), 1);
                }
                assert_eq!(drop_count, 1);
              }
            }
            """);
    }

    private static string MethodName(string source) => Regex.Match(source, @"pub unsafe fn (\w+)").Groups[1].Value;
}
