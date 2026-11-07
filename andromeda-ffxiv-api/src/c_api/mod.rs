//! Generated FFXIV native transport facade.
#![allow(dead_code, unsafe_op_in_unsafe_fn, non_snake_case)]

use crate::native::support::{NativeExecutionContext, NativeProvider};
use andromeda_abi::native::{AnNativeBindingId, AnNativeBindingInfoV1, AnNativeHash, AnNativeValueV1};
use andromeda_abi::{
  AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_FOUND, AN_STATUS_NOT_READY, AN_STATUS_STALE,
  AN_STATUS_UNSUPPORTED, AN_STATUS_VERSION, AnStatus
};
pub type Binding = AnNativeBindingId;
pub type Value = AnNativeValueV1;
pub type Info = AnNativeBindingInfoV1;
pub const BINDING_COUNT: usize = 2831;
pub const VALUE_VOID: u32 = 0;
pub const VALUE_U8: u32 = 1;
pub const VALUE_I8: u32 = 2;
pub const VALUE_U16: u32 = 3;
pub const VALUE_I16: u32 = 4;
pub const VALUE_U32: u32 = 5;
pub const VALUE_I32: u32 = 6;
pub const VALUE_U64: u32 = 7;
pub const VALUE_I64: u32 = 8;
pub const VALUE_F32: u32 = 9;
pub const VALUE_F64: u32 = 10;
pub const VALUE_ADDRESS: u32 = 11;
pub const SCHEMA: AnNativeHash = AnNativeHash {
  bytes: [
    0x73, 0x1f, 0x09, 0x29, 0x7e, 0xfb, 0x99, 0xde, 0x93, 0x6d, 0xc8, 0x8e, 0x47, 0xe0, 0x36, 0x6f, 0xd6, 0xc8, 0x2f,
    0x1e, 0xfa, 0xe2, 0x98, 0xa3, 0x42, 0x14, 0xab, 0x83, 0xb6, 0x84, 0xf2, 0xfb
  ]
};
fn value(kind: u32, bits: u64) -> Value {
  Value {
    kind,
    reserved: 0,
    bits
  }
}
fn status(error: crate::native::support::CallError) -> AnStatus {
  match error {
    crate::native::support::CallError::UnsupportedPlatform => AN_STATUS_UNSUPPORTED,
    crate::native::support::CallError::Context(error) => context_status(error)
  }
}
fn context_status(error: crate::native::support::ContextError) -> AnStatus {
  match error {
    crate::native::support::ContextError::StaleGeneration | crate::native::support::ContextError::IdentityChanged => {
      AN_STATUS_STALE
    }
    crate::native::support::ContextError::InvalidVirtualObject | crate::native::support::ContextError::NullAddress => {
      AN_STATUS_INVALID_ARGUMENT
    }
    crate::native::support::ContextError::Provider(
      crate::native::support::ProviderError::NotReady | crate::native::support::ProviderError::Unavailable
    ) => AN_STATUS_NOT_READY,
    crate::native::support::ContextError::Binding(
      crate::native::support::BindingError::ProfileNotReady |
      crate::native::support::BindingError::MissingProfileEntry |
      crate::native::support::BindingError::MissingEntry
    ) => AN_STATUS_NOT_READY,
    crate::native::support::ContextError::Binding(
      crate::native::support::BindingError::WrongRoute |
      crate::native::support::BindingError::ContractMismatch |
      crate::native::support::BindingError::ProfileMismatch
    ) => AN_STATUS_VERSION,
    _ => AN_STATUS_FAULT
  }
}
fn check(args: &[Value], index: usize, kind: u32, width: u32) -> core::result::Result<u64, AnStatus> {
  let Some(value) = args.get(index) else {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  };
  if value.reserved != 0 || value.kind != kind || (width < 64 && value.bits >> width != 0) {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  Ok(value.bits)
}
fn check_bool(args: &[Value], index: usize) -> core::result::Result<u64, AnStatus> {
  let bits = check(args, index, VALUE_U8, 8)?;
  if bits > 1 { Err(AN_STATUS_INVALID_ARGUMENT) } else { Ok(bits) }
}
fn bool_result(bits: u64) -> core::result::Result<Value, AnStatus> {
  if bits <= 1 {
    Ok(value(VALUE_U8, bits))
  } else {
    Err(AN_STATUS_FAULT)
  }
}
pub fn describe(binding: Binding) -> core::result::Result<Info, AnStatus> {
  if let Some((_, info)) = dispatch_000::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_001::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_002::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_003::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_004::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_005::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_006::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_007::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_008::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_009::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_010::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_011::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_012::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_013::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_014::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_015::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_016::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_017::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_018::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_019::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_020::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_021::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_022::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_023::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_024::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_025::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_026::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_027::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_028::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_029::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_030::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_031::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_032::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_033::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_034::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_035::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_036::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_037::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_038::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_039::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_040::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_041::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_042::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_043::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_044::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_045::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_046::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_047::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_048::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_049::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_050::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_051::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_052::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_053::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_054::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_055::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_056::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_057::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_058::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_059::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_060::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_061::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_062::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_063::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_064::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_065::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_066::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_067::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_068::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_069::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_070::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_071::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_072::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_073::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_074::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_075::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_076::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_077::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_078::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_079::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_080::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_081::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_082::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_083::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_084::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_085::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_086::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_087::metadata(binding) {
    return Ok(info);
  }
  if let Some((_, info)) = dispatch_088::metadata(binding) {
    return Ok(info);
  }
  Err(AN_STATUS_NOT_FOUND)
}
pub unsafe fn invoke<P: NativeProvider>(
  context: &NativeExecutionContext<'_, P>,
  binding: Binding,
  receiver: u64,
  args: &[Value]
) -> core::result::Result<Value, AnStatus> {
  if let Some((index, _)) = dispatch_000::metadata(binding) {
    return match index {
      _ => dispatch_000::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_001::metadata(binding) {
    return match index {
      _ => dispatch_001::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_002::metadata(binding) {
    return match index {
      _ => dispatch_002::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_003::metadata(binding) {
    return match index {
      _ => dispatch_003::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_004::metadata(binding) {
    return match index {
      _ => dispatch_004::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_005::metadata(binding) {
    return match index {
      _ => dispatch_005::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_006::metadata(binding) {
    return match index {
      _ => dispatch_006::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_007::metadata(binding) {
    return match index {
      _ => dispatch_007::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_008::metadata(binding) {
    return match index {
      _ => dispatch_008::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_009::metadata(binding) {
    return match index {
      _ => dispatch_009::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_010::metadata(binding) {
    return match index {
      _ => dispatch_010::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_011::metadata(binding) {
    return match index {
      _ => dispatch_011::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_012::metadata(binding) {
    return match index {
      _ => dispatch_012::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_013::metadata(binding) {
    return match index {
      _ => dispatch_013::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_014::metadata(binding) {
    return match index {
      _ => dispatch_014::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_015::metadata(binding) {
    return match index {
      _ => dispatch_015::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_016::metadata(binding) {
    return match index {
      _ => dispatch_016::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_017::metadata(binding) {
    return match index {
      _ => dispatch_017::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_018::metadata(binding) {
    return match index {
      _ => dispatch_018::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_019::metadata(binding) {
    return match index {
      _ => dispatch_019::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_020::metadata(binding) {
    return match index {
      _ => dispatch_020::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_021::metadata(binding) {
    return match index {
      _ => dispatch_021::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_022::metadata(binding) {
    return match index {
      _ => dispatch_022::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_023::metadata(binding) {
    return match index {
      _ => dispatch_023::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_024::metadata(binding) {
    return match index {
      _ => dispatch_024::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_025::metadata(binding) {
    return match index {
      _ => dispatch_025::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_026::metadata(binding) {
    return match index {
      _ => dispatch_026::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_027::metadata(binding) {
    return match index {
      _ => dispatch_027::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_028::metadata(binding) {
    return match index {
      _ => dispatch_028::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_029::metadata(binding) {
    return match index {
      _ => dispatch_029::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_030::metadata(binding) {
    return match index {
      _ => dispatch_030::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_031::metadata(binding) {
    return match index {
      _ => dispatch_031::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_032::metadata(binding) {
    return match index {
      _ => dispatch_032::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_033::metadata(binding) {
    return match index {
      _ => dispatch_033::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_034::metadata(binding) {
    return match index {
      _ => dispatch_034::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_035::metadata(binding) {
    return match index {
      _ => dispatch_035::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_036::metadata(binding) {
    return match index {
      _ => dispatch_036::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_037::metadata(binding) {
    return match index {
      _ => dispatch_037::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_038::metadata(binding) {
    return match index {
      _ => dispatch_038::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_039::metadata(binding) {
    return match index {
      _ => dispatch_039::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_040::metadata(binding) {
    return match index {
      _ => dispatch_040::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_041::metadata(binding) {
    return match index {
      _ => dispatch_041::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_042::metadata(binding) {
    return match index {
      _ => dispatch_042::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_043::metadata(binding) {
    return match index {
      _ => dispatch_043::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_044::metadata(binding) {
    return match index {
      _ => dispatch_044::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_045::metadata(binding) {
    return match index {
      _ => dispatch_045::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_046::metadata(binding) {
    return match index {
      _ => dispatch_046::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_047::metadata(binding) {
    return match index {
      _ => dispatch_047::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_048::metadata(binding) {
    return match index {
      _ => dispatch_048::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_049::metadata(binding) {
    return match index {
      _ => dispatch_049::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_050::metadata(binding) {
    return match index {
      _ => dispatch_050::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_051::metadata(binding) {
    return match index {
      _ => dispatch_051::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_052::metadata(binding) {
    return match index {
      _ => dispatch_052::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_053::metadata(binding) {
    return match index {
      _ => dispatch_053::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_054::metadata(binding) {
    return match index {
      _ => dispatch_054::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_055::metadata(binding) {
    return match index {
      _ => dispatch_055::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_056::metadata(binding) {
    return match index {
      _ => dispatch_056::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_057::metadata(binding) {
    return match index {
      _ => dispatch_057::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_058::metadata(binding) {
    return match index {
      _ => dispatch_058::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_059::metadata(binding) {
    return match index {
      _ => dispatch_059::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_060::metadata(binding) {
    return match index {
      _ => dispatch_060::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_061::metadata(binding) {
    return match index {
      _ => dispatch_061::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_062::metadata(binding) {
    return match index {
      _ => dispatch_062::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_063::metadata(binding) {
    return match index {
      _ => dispatch_063::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_064::metadata(binding) {
    return match index {
      _ => dispatch_064::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_065::metadata(binding) {
    return match index {
      _ => dispatch_065::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_066::metadata(binding) {
    return match index {
      _ => dispatch_066::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_067::metadata(binding) {
    return match index {
      _ => dispatch_067::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_068::metadata(binding) {
    return match index {
      _ => dispatch_068::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_069::metadata(binding) {
    return match index {
      _ => dispatch_069::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_070::metadata(binding) {
    return match index {
      _ => dispatch_070::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_071::metadata(binding) {
    return match index {
      _ => dispatch_071::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_072::metadata(binding) {
    return match index {
      _ => dispatch_072::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_073::metadata(binding) {
    return match index {
      _ => dispatch_073::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_074::metadata(binding) {
    return match index {
      _ => dispatch_074::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_075::metadata(binding) {
    return match index {
      _ => dispatch_075::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_076::metadata(binding) {
    return match index {
      _ => dispatch_076::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_077::metadata(binding) {
    return match index {
      _ => dispatch_077::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_078::metadata(binding) {
    return match index {
      _ => dispatch_078::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_079::metadata(binding) {
    return match index {
      _ => dispatch_079::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_080::metadata(binding) {
    return match index {
      _ => dispatch_080::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_081::metadata(binding) {
    return match index {
      _ => dispatch_081::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_082::metadata(binding) {
    return match index {
      _ => dispatch_082::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_083::metadata(binding) {
    return match index {
      _ => dispatch_083::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_084::metadata(binding) {
    return match index {
      _ => dispatch_084::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_085::metadata(binding) {
    return match index {
      _ => dispatch_085::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_086::metadata(binding) {
    return match index {
      _ => dispatch_086::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_087::metadata(binding) {
    return match index {
      _ => dispatch_087::invoke(context, index, receiver, args)
    };
  }
  if let Some((index, _)) = dispatch_088::metadata(binding) {
    return match index {
      _ => dispatch_088::invoke(context, index, receiver, args)
    };
  }
  Err(AN_STATUS_NOT_FOUND)
}
mod dispatch_000;
mod dispatch_001;
mod dispatch_002;
mod dispatch_003;
mod dispatch_004;
mod dispatch_005;
mod dispatch_006;
mod dispatch_007;
mod dispatch_008;
mod dispatch_009;
mod dispatch_010;
mod dispatch_011;
mod dispatch_012;
mod dispatch_013;
mod dispatch_014;
mod dispatch_015;
mod dispatch_016;
mod dispatch_017;
mod dispatch_018;
mod dispatch_019;
mod dispatch_020;
mod dispatch_021;
mod dispatch_022;
mod dispatch_023;
mod dispatch_024;
mod dispatch_025;
mod dispatch_026;
mod dispatch_027;
mod dispatch_028;
mod dispatch_029;
mod dispatch_030;
mod dispatch_031;
mod dispatch_032;
mod dispatch_033;
mod dispatch_034;
mod dispatch_035;
mod dispatch_036;
mod dispatch_037;
mod dispatch_038;
mod dispatch_039;
mod dispatch_040;
mod dispatch_041;
mod dispatch_042;
mod dispatch_043;
mod dispatch_044;
mod dispatch_045;
mod dispatch_046;
mod dispatch_047;
mod dispatch_048;
mod dispatch_049;
mod dispatch_050;
mod dispatch_051;
mod dispatch_052;
mod dispatch_053;
mod dispatch_054;
mod dispatch_055;
mod dispatch_056;
mod dispatch_057;
mod dispatch_058;
mod dispatch_059;
mod dispatch_060;
mod dispatch_061;
mod dispatch_062;
mod dispatch_063;
mod dispatch_064;
mod dispatch_065;
mod dispatch_066;
mod dispatch_067;
mod dispatch_068;
mod dispatch_069;
mod dispatch_070;
mod dispatch_071;
mod dispatch_072;
mod dispatch_073;
mod dispatch_074;
mod dispatch_075;
mod dispatch_076;
mod dispatch_077;
mod dispatch_078;
mod dispatch_079;
mod dispatch_080;
mod dispatch_081;
mod dispatch_082;
mod dispatch_083;
mod dispatch_084;
mod dispatch_085;
mod dispatch_086;
mod dispatch_087;
mod dispatch_088;
