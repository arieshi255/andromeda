use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x8c,
      0x30,
      0xc5,
      0x35,
      0x86,
      0xa2,
      0xf6,
      0x46,
      0x14,
      0x73,
      0xbb,
      0xf4,
      0x37,
      0x4b,
      0xff,
      0xe0
    ] => Some((
      2816,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf0, 0x8d, 0xf7, 0xde, 0xd0, 0x6c, 0x80, 0x57, 0xa4, 0x15, 0x7d, 0xca, 0xd2, 0xd5, 0x17, 0x89, 0x84, 0xd2,
            0x8c, 0x53, 0xee, 0x38, 0xc0, 0x64, 0x34, 0x1c, 0x93, 0x2d, 0x84, 0x91, 0x18, 0xef
          ]
        },
        argument_count: 1,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x7e,
      0xfd,
      0x61,
      0x19,
      0x0c,
      0x18,
      0x9f,
      0x2c,
      0x6e,
      0x3b,
      0xe7,
      0x6a,
      0x6c,
      0xc9,
      0x1b,
      0x99
    ] => Some((
      2817,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb1, 0x70, 0xf7, 0xff, 0xa3, 0x2f, 0x75, 0xfa, 0xf7, 0xc2, 0xb6, 0x50, 0xc5, 0xe2, 0xb3, 0xde, 0x91, 0xb0,
            0xc9, 0xcd, 0x2c, 0xb8, 0xf8, 0x52, 0x23, 0x25, 0xc0, 0xfe, 0x2b, 0x5f, 0x3e, 0x5d
          ]
        },
        argument_count: 2,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x4e,
      0x89,
      0x47,
      0x52,
      0x63,
      0x91,
      0xc9,
      0x9f,
      0xbb,
      0x4e,
      0x73,
      0x1a,
      0x35,
      0xa1,
      0x15,
      0xd5
    ] => Some((
      2818,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7c, 0x7d, 0xa8, 0x4b, 0x20, 0x7d, 0x5b, 0xbe, 0x60, 0xd5, 0x55, 0xdf, 0x4b, 0x04, 0x08, 0x86, 0xa0, 0xce,
            0xbc, 0x50, 0xc4, 0xe6, 0x39, 0xf0, 0x13, 0x43, 0xb8, 0x31, 0x92, 0x82, 0xda, 0x53
          ]
        },
        argument_count: 0,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x07,
      0x36,
      0x33,
      0x53,
      0x6e,
      0x73,
      0x14,
      0x27,
      0x9e,
      0x02,
      0xa0,
      0x04,
      0x66,
      0x36,
      0x25,
      0x2b
    ] => Some((
      2819,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xac, 0xf5, 0x07, 0xb4, 0x09, 0x8a, 0x54, 0xc1, 0xa5, 0x3e, 0xa9, 0x03, 0x4b, 0xb0, 0x34, 0xe6, 0x9a, 0xea,
            0xac, 0x80, 0x2d, 0x1b, 0x90, 0x2c, 0x68, 0x4f, 0x7f, 0x06, 0x54, 0x4f, 0x35, 0x2b
          ]
        },
        argument_count: 0,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x58,
      0x86,
      0xac,
      0x5a,
      0xb0,
      0xdf,
      0xf2,
      0x1b,
      0xbb,
      0xe8,
      0x91,
      0xe7,
      0x64,
      0x5a,
      0x15,
      0x83
    ] => Some((
      2820,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x75, 0xb3, 0xeb, 0xfa, 0x37, 0x15, 0xa3, 0x5e, 0xd9, 0xed, 0x12, 0xf1, 0x26, 0xda, 0xd7, 0xdd, 0xfa, 0x3f,
            0x66, 0x7d, 0x86, 0x1e, 0x5b, 0xe5, 0xce, 0x82, 0xb6, 0xf8, 0xa6, 0xe7, 0x2e, 0x6e
          ]
        },
        argument_count: 0,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x98,
      0xbb,
      0x1d,
      0x12,
      0x5c,
      0xfe,
      0x70,
      0x38,
      0x20,
      0x13,
      0x4c,
      0xc1,
      0xeb,
      0x47,
      0x77,
      0x4d
    ] => Some((
      2821,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x71, 0x3c, 0xa7, 0x18, 0x5b, 0x8f, 0x59, 0x33, 0x80, 0x7a, 0xb9, 0x9b, 0xae, 0xf0, 0xd9, 0x8f, 0x4f, 0x8d,
            0x34, 0x4a, 0x17, 0x6b, 0xa9, 0x58, 0x2e, 0xff, 0x28, 0x3c, 0x82, 0xd5, 0x2f, 0x25
          ]
        },
        argument_count: 0,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x81,
      0x93,
      0x95,
      0x47,
      0x6e,
      0x20,
      0xec,
      0xa3,
      0x3c,
      0x83,
      0x26,
      0x13,
      0x26,
      0x46,
      0x5a,
      0xc2
    ] => Some((
      2822,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc8, 0x9c, 0x4b, 0x69, 0xb8, 0xd5, 0x61, 0xda, 0x1c, 0x87, 0xa4, 0xe9, 0xa9, 0xce, 0x3d, 0x4a, 0x48, 0x92,
            0x1c, 0xd2, 0x41, 0x55, 0x78, 0x9c, 0x59, 0x7d, 0x0d, 0x97, 0x3f, 0x92, 0x06, 0xf8
          ]
        },
        argument_count: 2,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x95,
      0x00,
      0xe2,
      0xe8,
      0xa9,
      0x84,
      0xa6,
      0x0b,
      0x7d,
      0x93,
      0x61,
      0x07,
      0xe2,
      0x02,
      0xc4,
      0x34
    ] => Some((
      2823,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x20, 0x53, 0xb9, 0x58, 0x7e, 0x16, 0xb0, 0xd4, 0x15, 0x22, 0xb5, 0x6b, 0xe6, 0xe0, 0x6b, 0xe1, 0xa6, 0xc2,
            0x03, 0xcf, 0x01, 0xd8, 0x3e, 0x1a, 0x37, 0x72, 0x0b, 0x84, 0x4e, 0xd5, 0x4b, 0x80
          ]
        },
        argument_count: 0,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x02,
      0xf1,
      0xf0,
      0x03,
      0x3d,
      0xb5,
      0x9a,
      0xe2,
      0x64,
      0xe7,
      0xe3,
      0xd0,
      0xec,
      0x8c,
      0x63,
      0xe5
    ] => Some((
      2824,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8f, 0x05, 0x09, 0xef, 0x7a, 0xd5, 0xee, 0xcb, 0xe8, 0x9c, 0xad, 0xec, 0x7f, 0x8f, 0xe9, 0x02, 0x62, 0xbb,
            0xd0, 0xd8, 0xc0, 0xd7, 0x65, 0x0d, 0xc2, 0x46, 0xf5, 0x5c, 0x56, 0x42, 0x88, 0x5a
          ]
        },
        argument_count: 0,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xad,
      0xf2,
      0x9a,
      0x30,
      0x74,
      0xd8,
      0x04,
      0xeb,
      0x29,
      0xd4,
      0xdc,
      0x81,
      0x6b,
      0xa4,
      0x38,
      0x41
    ] => Some((
      2825,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbe, 0x91, 0x81, 0x89, 0x9d, 0x7a, 0x5c, 0x2f, 0xc6, 0x50, 0xf3, 0xa2, 0xb2, 0x59, 0xe0, 0x3a, 0x25, 0xc7,
            0x6d, 0x40, 0xeb, 0xda, 0x0a, 0xa1, 0x95, 0xe2, 0x7b, 0xd6, 0xb5, 0xaf, 0xf2, 0xa5
          ]
        },
        argument_count: 0,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xde,
      0x3e,
      0x2c,
      0x33,
      0x30,
      0x6e,
      0xf8,
      0x58,
      0xe4,
      0x7f,
      0x2f,
      0x73,
      0xd6,
      0x23,
      0x64,
      0xbd
    ] => Some((
      2826,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb0, 0x1a, 0x9e, 0x0d, 0x8a, 0x93, 0x9b, 0x81, 0x03, 0x41, 0x61, 0xae, 0xe1, 0x92, 0xfe, 0x23, 0x0e, 0x5a,
            0xba, 0xf8, 0xe3, 0xd6, 0xa1, 0xce, 0x58, 0x2b, 0xb6, 0xe8, 0x52, 0xd4, 0xee, 0x5d
          ]
        },
        argument_count: 1,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x19,
      0x14,
      0x28,
      0x39,
      0xae,
      0xd8,
      0x74,
      0xd7,
      0x15,
      0xd9,
      0xfd,
      0x1c,
      0xfc,
      0x43,
      0x94,
      0x7e
    ] => Some((
      2827,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x49, 0xad, 0x9f, 0x20, 0xae, 0xbc, 0xf5, 0xc6, 0x28, 0x61, 0x60, 0x5d, 0xd8, 0x96, 0x45, 0x02, 0x94, 0xaa,
            0x06, 0x2d, 0x3e, 0x8e, 0xd8, 0xd5, 0xcd, 0xc4, 0x1e, 0x13, 0x51, 0x21, 0x29, 0x43
          ]
        },
        argument_count: 3,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xd4,
      0xb3,
      0xfd,
      0x93,
      0xa1,
      0xe9,
      0x70,
      0xd7,
      0x20,
      0x3e,
      0xd2,
      0xd1,
      0x6b,
      0x7e,
      0xf9,
      0xea
    ] => Some((
      2828,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb6, 0x03, 0x3b, 0x15, 0x45, 0x09, 0xed, 0x1d, 0x2c, 0x62, 0xb0, 0xe6, 0x4f, 0x91, 0xa1, 0x36, 0x87, 0x30,
            0x99, 0xa9, 0xb3, 0x57, 0x5e, 0x2e, 0x6c, 0x9b, 0x82, 0x03, 0x76, 0xda, 0x3a, 0xe5
          ]
        },
        argument_count: 4,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xc7,
      0x64,
      0x6d,
      0x0d,
      0x29,
      0xeb,
      0xad,
      0x59,
      0xd8,
      0x58,
      0xc5,
      0xd2,
      0x93,
      0x78,
      0x4f,
      0x4c
    ] => Some((
      2829,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xea, 0x63, 0x19, 0x79, 0xa6, 0xa8, 0xdb, 0x6f, 0xa9, 0xeb, 0x5e, 0x4d, 0x74, 0x5f, 0x9e, 0xc6, 0xf0, 0x63,
            0x80, 0xab, 0x9b, 0x23, 0xf8, 0x32, 0xbe, 0x47, 0x67, 0x1b, 0x5d, 0xdd, 0x6c, 0xb8
          ]
        },
        argument_count: 1,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x2a,
      0x22,
      0xfb,
      0x2b,
      0xe8,
      0x63,
      0x94,
      0xa6,
      0xf4,
      0xbf,
      0x47,
      0xc5,
      0x5f,
      0x5d,
      0xb8,
      0x9b
    ] => Some((
      2830,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x30, 0xe3, 0xc7, 0x94, 0x74, 0x2d, 0x5e, 0x9f, 0xcf, 0x3f, 0x65, 0x1a, 0x9e, 0x2d, 0x4d, 0x37, 0x51, 0xda,
            0x95, 0xba, 0x1d, 0x64, 0xcb, 0xaf, 0x88, 0x05, 0xfe, 0xfc, 0x20, 0xd1, 0xeb, 0x7d
          ]
        },
        argument_count: 1,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    _ => None
  }
}

pub(super) unsafe fn invoke<P: NativeProvider>(
  context: &NativeExecutionContext<'_, P>,
  index: usize,
  receiver: u64,
  args: &[Value]
) -> core::result::Result<Value, AnStatus> {
  match index {
    2816 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::common::base::system::io::i_stream::hkIstream::ctor1_8c30c53586(
        receiver as *mut crate::native::havok::common::base::system::io::i_stream::hkIstream,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::havok::common::base::system::io::reader::hkStreamReader
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2817 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::common::base::system::io::i_stream::hkIstream::ctor3_7efd61190c(
        receiver as *mut crate::native::havok::common::base::system::io::i_stream::hkIstream,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2818 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::common::base::system::io::i_stream::hkIstream::dtor_4e89475263(
        receiver as *mut crate::native::havok::common::base::system::io::i_stream::hkIstream,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2819 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::common::base::system::io::i_stream::hkIstream::is_ok_073633536e(
        receiver as *mut crate::native::havok::common::base::system::io::i_stream::hkIstream,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    2820 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::common::base::system::io::o_stream::hkOstream::dtor_5886ac5ab0(
        receiver as *mut crate::native::havok::common::base::system::io::o_stream::hkOstream,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2821 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::common::base::types::hkRefVariant::get_class_98bb1d125c(
        receiver as *mut crate::native::havok::common::base::types::hkRefVariant,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2822 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::common::base::types::hkRefVariant::set_819395476e(
        receiver as *mut crate::native::havok::common::base::types::hkRefVariant,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void,
        (check(args, 1, 11, 8)?) as *mut crate::native::havok::common::base::reflection::hkClass
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2823 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::common::serialize::util::hkBuiltinTypeRegistry::get_class_name_registry_9500e2e8a9(
        receiver as *mut crate::native::havok::common::serialize::util::hkBuiltinTypeRegistry,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2824 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::common::serialize::util::hkBuiltinTypeRegistry::get_type_info_registry_02f1f0033d(
        receiver as *mut crate::native::havok::common::serialize::util::hkBuiltinTypeRegistry,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2825 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::havok::common::serialize::util::hkBuiltinTypeRegistry::instance_adf29a3074(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    2826 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::common::serialize::util::hkLoader::load_de3e2c3330(
        receiver as *mut crate::native::havok::common::serialize::util::hkLoader,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::havok::common::base::system::io::reader::hkStreamReader
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2827 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::common::serialize::util::hkSerializeUtil::load_19142839ae(
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::havok::common::base::system::io::reader::hkStreamReader,
        (check(args, 1, 11, 8)?)
          as *mut crate::native::havok::common::serialize::util::hk_serialize_util_members::ErrorDetails,
        (check(args, 2, 11, 8)?)
          as *mut crate::native::havok::common::serialize::util::hk_serialize_util_members::LoadOptions
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2828 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::common::serialize::util::hkSerializeUtil::load_from_buffer_d4b3fd93a1(
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 11, 8)?)
          as *mut crate::native::havok::common::serialize::util::hk_serialize_util_members::ErrorDetails,
        (check(args, 3, 11, 8)?)
          as *mut crate::native::havok::common::serialize::util::hk_serialize_util_members::LoadOptions
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2829 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::sqex::c_dev::engine::sd::driver::SoundController::set_is_non_positional_c7646d0d29(
        receiver as *mut crate::native::sqex::c_dev::engine::sd::driver::SoundController,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2830 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::sqex::c_dev::engine::sd::driver::SoundController::set_position_2a22fb2be8(
        receiver as *mut crate::native::sqex::c_dev::engine::sd::driver::SoundController,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::math::Vector4
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
