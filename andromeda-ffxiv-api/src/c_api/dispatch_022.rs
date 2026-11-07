use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xe4,
      0x8d,
      0x9e,
      0xf8,
      0xdd,
      0x3a,
      0x3f,
      0x14,
      0xe0,
      0xbc,
      0xf6,
      0xde,
      0x71,
      0xcd,
      0x9a,
      0x7f
    ] => Some((
      704,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xad, 0x84, 0x4e, 0x2a, 0x78, 0xa2, 0x83, 0x9b, 0x95, 0xda, 0xfb, 0x7f, 0x52, 0x0a, 0xd8, 0x9d, 0xd7, 0x63,
            0xd5, 0x8c, 0xe8, 0xa9, 0x16, 0xe3, 0xad, 0x80, 0x15, 0x42, 0x64, 0x0c, 0xf6, 0x3a
          ]
        },
        argument_count: 1,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x4d,
      0xd8,
      0x7c,
      0xa5,
      0x94,
      0xdd,
      0xe4,
      0xd8,
      0x89,
      0x99,
      0xde,
      0x8c,
      0x6d,
      0xe9,
      0x7e,
      0xcd
    ] => Some((
      705,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2c, 0xaf, 0x89, 0x24, 0x6f, 0x12, 0x93, 0x84, 0x8f, 0x96, 0x94, 0xaf, 0x2e, 0xcd, 0xde, 0x40, 0x96, 0x55,
            0xf9, 0xaa, 0x75, 0x7d, 0x65, 0x7e, 0x05, 0xf1, 0x42, 0xfe, 0xc2, 0xd7, 0xbe, 0x5d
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
      0xa5,
      0x27,
      0x5d,
      0x4a,
      0x8e,
      0x12,
      0x3f,
      0xc6,
      0xa9,
      0x6b,
      0xfc,
      0x01,
      0x8f,
      0xaa,
      0x28,
      0x66
    ] => Some((
      706,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x22, 0xb9, 0xbe, 0xc1, 0x5a, 0xaf, 0x8e, 0x49, 0x75, 0xb0, 0x42, 0xb5, 0x34, 0x8b, 0x7e, 0xe6, 0xc9, 0x5e,
            0xa1, 0xb1, 0x42, 0x7e, 0x7f, 0xba, 0x90, 0x47, 0xf6, 0x11, 0x69, 0xaa, 0x14, 0x90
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
      0x15,
      0x6f,
      0x8d,
      0x5c,
      0x76,
      0xb9,
      0xc8,
      0x44,
      0x36,
      0x0d,
      0xb3,
      0xed,
      0xe5,
      0xb6,
      0xdf,
      0x25
    ] => Some((
      707,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd8, 0x56, 0x61, 0x15, 0x37, 0x95, 0x27, 0x03, 0x9a, 0x5e, 0x63, 0x35, 0x9b, 0x50, 0xed, 0x85, 0x35, 0x01,
            0xc8, 0xfb, 0x84, 0xfb, 0xba, 0xae, 0x68, 0xb9, 0x13, 0xdf, 0x10, 0x5e, 0xe7, 0xb2
          ]
        },
        argument_count: 2,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x71,
      0x98,
      0xf7,
      0x67,
      0xce,
      0xa9,
      0xc3,
      0xc6,
      0x5e,
      0xee,
      0x9c,
      0x97,
      0xd7,
      0x8a,
      0x9c,
      0x3e
    ] => Some((
      708,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x62, 0xdc, 0xa4, 0x23, 0x4a, 0xf7, 0xed, 0xd8, 0x97, 0xb5, 0x8f, 0x0d, 0x0e, 0xb9, 0x5d, 0xc7, 0xce, 0xae,
            0xa0, 0x1f, 0x44, 0xc3, 0xa9, 0xe1, 0xc7, 0xda, 0x27, 0x45, 0x62, 0xbf, 0x51, 0x54
          ]
        },
        argument_count: 1,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x97,
      0x88,
      0x15,
      0xb3,
      0x9b,
      0xd7,
      0xb7,
      0xdd,
      0xf3,
      0xd0,
      0xaa,
      0xa5,
      0xf4,
      0xc5,
      0x87,
      0xdd
    ] => Some((
      709,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb6, 0xde, 0x47, 0xaa, 0x0f, 0xbf, 0x57, 0x07, 0xff, 0xa6, 0xe8, 0xfc, 0x07, 0x4e, 0xd6, 0x9f, 0x74, 0xa9,
            0x6d, 0x36, 0x85, 0x89, 0x15, 0x98, 0xad, 0x83, 0x2f, 0xdf, 0x6e, 0xc4, 0xc3, 0x16
          ]
        },
        argument_count: 1,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x44,
      0xbc,
      0x6c,
      0x03,
      0x47,
      0x28,
      0xfa,
      0x16,
      0x6a,
      0x62,
      0x52,
      0x77,
      0x18,
      0x6c,
      0x76,
      0x53
    ] => Some((
      710,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xaa, 0x92, 0xef, 0x0e, 0xf5, 0x41, 0x51, 0x28, 0xab, 0x74, 0x8b, 0x36, 0x69, 0x0e, 0x4f, 0xb0, 0x6d, 0x6a,
            0x83, 0x2f, 0xbd, 0x61, 0x9b, 0x75, 0x12, 0xe4, 0x81, 0xdc, 0x30, 0x76, 0x84, 0x28
          ]
        },
        argument_count: 2,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x9d,
      0xf1,
      0xa5,
      0x3b,
      0xfe,
      0xa0,
      0x05,
      0xcf,
      0x0c,
      0x34,
      0xc9,
      0x71,
      0x0f,
      0x0a,
      0x24,
      0x2e
    ] => Some((
      711,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7f, 0xae, 0x38, 0x82, 0xc0, 0x6b, 0x5f, 0x32, 0x04, 0x96, 0x11, 0xfa, 0x9f, 0xe8, 0x31, 0xe4, 0xbf, 0xed,
            0x0b, 0x3a, 0x02, 0x25, 0x75, 0x14, 0xd4, 0x2f, 0xd2, 0x41, 0xa1, 0x34, 0x10, 0xcc
          ]
        },
        argument_count: 1,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x01,
      0x20,
      0x06,
      0x7e,
      0x71,
      0xa0,
      0x21,
      0x1a,
      0x74,
      0xee,
      0x44,
      0x3a,
      0x73,
      0x8e,
      0x70,
      0xb6
    ] => Some((
      712,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5c, 0xab, 0x11, 0xd3, 0xe1, 0x11, 0x7b, 0xd0, 0xa6, 0x22, 0x00, 0xb0, 0x75, 0xf2, 0x68, 0x3a, 0x48, 0x6f,
            0xe6, 0xf7, 0x49, 0x0b, 0xb4, 0xc7, 0x37, 0xc9, 0x51, 0xb7, 0xd9, 0x78, 0x50, 0xce
          ]
        },
        argument_count: 1,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xf3,
      0x9c,
      0xe2,
      0x78,
      0x12,
      0x05,
      0x64,
      0x03,
      0x27,
      0x64,
      0x9b,
      0xcb,
      0xd3,
      0xec,
      0xa8,
      0x67
    ] => Some((
      713,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc3, 0x20, 0xf8, 0x7f, 0xe3, 0xf1, 0x30, 0xd2, 0xb8, 0x91, 0x2a, 0x05, 0xc1, 0x85, 0xa0, 0x49, 0x60, 0x78,
            0xde, 0x9a, 0x92, 0xf0, 0x69, 0xf9, 0x29, 0x1b, 0x15, 0x5e, 0x1a, 0xdd, 0x2e, 0x15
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
      0xee,
      0x47,
      0xc4,
      0x92,
      0x23,
      0x8f,
      0xff,
      0x86,
      0x5b,
      0xb4,
      0xce,
      0xdc,
      0x3e,
      0x9b,
      0x51,
      0x4e
    ] => Some((
      714,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xee, 0x50, 0x17, 0xff, 0x10, 0xc6, 0x1b, 0xc5, 0xa4, 0x06, 0x3b, 0x02, 0x24, 0x28, 0x50, 0x43, 0x0e, 0x89,
            0xa9, 0x7a, 0xfc, 0xc0, 0xfb, 0xc8, 0xdb, 0x0a, 0x27, 0x46, 0x6b, 0x16, 0x5f, 0x0a
          ]
        },
        argument_count: 1,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x72,
      0xf1,
      0x03,
      0x22,
      0xc3,
      0xdc,
      0xc8,
      0xc9,
      0x2b,
      0x94,
      0xd6,
      0xba,
      0xb0,
      0xa5,
      0x99,
      0x1f
    ] => Some((
      715,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcc, 0x47, 0x8f, 0x8e, 0x70, 0x7b, 0xc8, 0xda, 0xf6, 0x68, 0xc7, 0x4d, 0x1c, 0xce, 0x83, 0x44, 0x18, 0xaa,
            0x91, 0x9d, 0xf2, 0x6d, 0xee, 0x1c, 0x04, 0x41, 0x26, 0x6f, 0xf2, 0xed, 0xe5, 0xff
          ]
        },
        argument_count: 1,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xed,
      0x45,
      0xcf,
      0xc4,
      0xd1,
      0xd9,
      0x5f,
      0xa4,
      0x4a,
      0x56,
      0xd9,
      0xc0,
      0xc0,
      0xe1,
      0x7b,
      0xfa
    ] => Some((
      716,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2e, 0xbb, 0x68, 0x94, 0x08, 0x78, 0xe3, 0x0c, 0x1c, 0xd4, 0x0f, 0x5b, 0x44, 0x71, 0xe5, 0x0d, 0x2d, 0xac,
            0x30, 0xb5, 0xcb, 0xc8, 0xda, 0xd8, 0xe5, 0xed, 0x59, 0x6c, 0x98, 0x84, 0x0b, 0xf0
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
      0x30,
      0x64,
      0x6f,
      0x68,
      0x73,
      0x4e,
      0xe8,
      0xc5,
      0x12,
      0x68,
      0x71,
      0xef,
      0x22,
      0x59,
      0xcc,
      0x56
    ] => Some((
      717,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x02, 0xcc, 0xb4, 0x40, 0xa1, 0x26, 0xa5, 0x27, 0xb3, 0x36, 0x8c, 0xa0, 0x36, 0x5d, 0xd9, 0x45, 0xcf, 0x42,
            0x67, 0x39, 0x46, 0x29, 0x1d, 0x78, 0x7b, 0x23, 0xcd, 0x05, 0xb9, 0xd6, 0xf8, 0xce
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
      0x0d,
      0x65,
      0xfc,
      0xc8,
      0xf4,
      0xd2,
      0xbd,
      0x32,
      0xfd,
      0xfb,
      0xaa,
      0xbf,
      0x6c,
      0x59,
      0xac,
      0xac
    ] => Some((
      718,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa5, 0xd0, 0x53, 0x41, 0xee, 0xb4, 0x8c, 0xa3, 0x2c, 0xe5, 0xaf, 0xca, 0xbe, 0x7c, 0x12, 0x1f, 0xce, 0x60,
            0x89, 0xdc, 0x2b, 0x62, 0x6d, 0x0e, 0x36, 0x1c, 0x8e, 0x66, 0xce, 0x7c, 0x9c, 0xbc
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
      0x16,
      0x04,
      0x95,
      0x9f,
      0x28,
      0xf7,
      0x60,
      0x91,
      0x60,
      0xc7,
      0xdb,
      0xec,
      0x4b,
      0x50,
      0x70,
      0x6f
    ] => Some((
      719,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x02, 0x72, 0x58, 0xe7, 0x60, 0x01, 0x9f, 0xf4, 0xc8, 0xaa, 0x55, 0xc7, 0xe7, 0xe6, 0xd0, 0xd9, 0xf0, 0x35,
            0x02, 0xf7, 0x17, 0x31, 0x29, 0xd0, 0x34, 0x6c, 0x00, 0x2d, 0x11, 0x81, 0xad, 0x19
          ]
        },
        argument_count: 1,
        result_kind: 3,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x0b,
      0xed,
      0xf2,
      0xc3,
      0x07,
      0x2a,
      0x0b,
      0x03,
      0x20,
      0xcf,
      0x4d,
      0xea,
      0x00,
      0x36,
      0x76,
      0xac
    ] => Some((
      720,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7f, 0x28, 0x29, 0x26, 0x11, 0x38, 0x72, 0x32, 0x2d, 0x44, 0x02, 0xd2, 0xd5, 0x62, 0x68, 0x78, 0x3d, 0x09,
            0xcb, 0x6c, 0x79, 0x61, 0x35, 0x2e, 0xd1, 0x00, 0x40, 0xf7, 0x04, 0xc0, 0xc5, 0x61
          ]
        },
        argument_count: 1,
        result_kind: 3,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xaa,
      0xdb,
      0x6e,
      0x67,
      0x30,
      0xa9,
      0x96,
      0x72,
      0x77,
      0xdc,
      0x84,
      0x35,
      0xdf,
      0x83,
      0x98,
      0x94
    ] => Some((
      721,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7e, 0x53, 0xea, 0xee, 0xd4, 0x51, 0x28, 0x3c, 0x7b, 0xdb, 0x37, 0xcd, 0x0f, 0xad, 0x79, 0xd8, 0x2c, 0x3a,
            0x43, 0xe0, 0xf1, 0xe4, 0x06, 0x77, 0x11, 0x47, 0xd3, 0x8d, 0xff, 0xfb, 0x76, 0x2e
          ]
        },
        argument_count: 1,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x96,
      0x01,
      0x12,
      0x46,
      0xf8,
      0x0a,
      0x26,
      0x6b,
      0x66,
      0xbe,
      0xa9,
      0x31,
      0xb4,
      0xe3,
      0x01,
      0xde
    ] => Some((
      722,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x71, 0x21, 0xa7, 0xe7, 0x68, 0x97, 0x1b, 0xf9, 0x71, 0xa6, 0x52, 0x16, 0x84, 0x67, 0xe8, 0x84, 0xfa, 0x01,
            0x88, 0xa8, 0xbe, 0x48, 0xba, 0xb6, 0xaa, 0x7e, 0xf2, 0x45, 0xef, 0x9d, 0xd0, 0xa6
          ]
        },
        argument_count: 1,
        result_kind: 5,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x1f,
      0x9e,
      0x48,
      0x69,
      0xf2,
      0x5e,
      0x81,
      0x56,
      0x6b,
      0xae,
      0xb1,
      0xd7,
      0x5b,
      0xab,
      0xfc,
      0x43
    ] => Some((
      723,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd8, 0x1d, 0x22, 0x88, 0x5b, 0x58, 0x30, 0x86, 0x87, 0x0c, 0xb4, 0x79, 0x90, 0x8c, 0x82, 0x3b, 0xfe, 0x9d,
            0xa0, 0xfc, 0x4d, 0xdb, 0xd4, 0x5b, 0xe8, 0x41, 0x29, 0xaa, 0x40, 0x08, 0xf2, 0x02
          ]
        },
        argument_count: 2,
        result_kind: 3,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x72,
      0x53,
      0xab,
      0x20,
      0x75,
      0x80,
      0xad,
      0x28,
      0x96,
      0x88,
      0xcb,
      0x75,
      0x7c,
      0x80,
      0x89,
      0xf8
    ] => Some((
      724,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1d, 0xc7, 0xad, 0xfd, 0x66, 0x4c, 0xbf, 0xfa, 0xac, 0x33, 0x21, 0x1c, 0x2e, 0xb9, 0xfe, 0x40, 0xa2, 0x52,
            0x26, 0x37, 0x4a, 0x0d, 0xd7, 0xee, 0x95, 0xb0, 0x30, 0x74, 0x8a, 0x72, 0x6f, 0xd4
          ]
        },
        argument_count: 1,
        result_kind: 5,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x2e,
      0x6b,
      0x3a,
      0x00,
      0x03,
      0x54,
      0x3e,
      0x96,
      0x0c,
      0x75,
      0x09,
      0x94,
      0x8c,
      0xb4,
      0x0c,
      0x00
    ] => Some((
      725,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdf, 0x71, 0xb8, 0x02, 0x4d, 0xff, 0x28, 0xb4, 0x4a, 0x18, 0x84, 0x90, 0x80, 0xff, 0xa6, 0x99, 0x9c, 0x52,
            0xe0, 0xc1, 0xf6, 0xdb, 0x74, 0x5c, 0xd2, 0x92, 0xbe, 0xa6, 0xbc, 0x71, 0x77, 0xa5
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
      0xce,
      0x7a,
      0x02,
      0xa8,
      0x52,
      0xa4,
      0x09,
      0x91,
      0xad,
      0x11,
      0x40,
      0x40,
      0xb5,
      0x3a,
      0xf8,
      0x41
    ] => Some((
      726,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6c, 0xaa, 0x7e, 0xae, 0x66, 0xd9, 0x2a, 0x66, 0xbd, 0x8a, 0xf3, 0x18, 0x25, 0x90, 0x6d, 0x6d, 0x93, 0xf4,
            0x58, 0x16, 0x75, 0xdb, 0xa5, 0xb6, 0x76, 0x90, 0x25, 0x29, 0x53, 0x1a, 0x5c, 0x76
          ]
        },
        argument_count: 0,
        result_kind: 5,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xdf,
      0x5f,
      0xb7,
      0xbe,
      0x04,
      0x40,
      0xea,
      0x5a,
      0xb1,
      0x5c,
      0x6c,
      0x0d,
      0xda,
      0xea,
      0x10,
      0x54
    ] => Some((
      727,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x18, 0xd5, 0xf0, 0xe9, 0x6f, 0x17, 0x44, 0x60, 0xe5, 0x65, 0x41, 0xbf, 0xca, 0x50, 0x8b, 0x1a, 0xa2, 0x02,
            0x9d, 0x65, 0xce, 0x2e, 0xa9, 0x93, 0xf2, 0x67, 0xe2, 0x3e, 0xcb, 0xe5, 0xd2, 0x59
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
      0x0e,
      0x57,
      0xfb,
      0xcc,
      0xbc,
      0x2e,
      0xaf,
      0xf5,
      0x6f,
      0xbd,
      0x74,
      0x76,
      0xe6,
      0x44,
      0x7e,
      0x0f
    ] => Some((
      728,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x00, 0xef, 0xc9, 0x6c, 0xe0, 0xe6, 0x13, 0xdc, 0x14, 0x27, 0x60, 0xcc, 0x04, 0x5e, 0x35, 0x77, 0x84, 0x29,
            0xa5, 0x44, 0x1f, 0x95, 0xc2, 0x72, 0x5f, 0x3a, 0x7f, 0xd2, 0x0b, 0x6a, 0x09, 0x17
          ]
        },
        argument_count: 0,
        result_kind: 5,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x94,
      0x03,
      0x83,
      0xb5,
      0x28,
      0x55,
      0x25,
      0x4e,
      0x4a,
      0x69,
      0x0e,
      0x87,
      0x0d,
      0xaa,
      0x08,
      0x88
    ] => Some((
      729,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x09, 0xac, 0x86, 0xbe, 0x9b, 0x08, 0x42, 0x61, 0x43, 0x39, 0x84, 0xec, 0xf6, 0x14, 0xdf, 0xfc, 0x67, 0xca,
            0x0e, 0x3b, 0xf4, 0x51, 0x14, 0xea, 0x00, 0xa4, 0xf8, 0x49, 0x1c, 0xcb, 0x1f, 0x85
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
      0xe2,
      0x9f,
      0x41,
      0x81,
      0x8d,
      0xbb,
      0x85,
      0xdb,
      0xc8,
      0xf3,
      0xab,
      0x42,
      0x3b,
      0x13,
      0xe7,
      0x8c
    ] => Some((
      730,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4a, 0xa3, 0x71, 0x1a, 0xb3, 0x31, 0x22, 0xd5, 0x9e, 0xb8, 0x36, 0x52, 0x1a, 0x7b, 0x5d, 0xd7, 0xdd, 0x25,
            0xed, 0x3d, 0x93, 0x06, 0x41, 0xde, 0xbf, 0x28, 0xc4, 0xfe, 0xbf, 0x88, 0xeb, 0xdd
          ]
        },
        argument_count: 0,
        result_kind: 5,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x09,
      0x18,
      0x97,
      0x6c,
      0xf7,
      0x1e,
      0x4c,
      0xcd,
      0x8a,
      0x80,
      0x25,
      0xe3,
      0xcc,
      0xc7,
      0xa4,
      0x02
    ] => Some((
      731,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6c, 0x71, 0x85, 0x9e, 0x1e, 0xd4, 0xb4, 0xbe, 0xcb, 0x5f, 0x27, 0xba, 0xd6, 0x8b, 0x3c, 0x41, 0xc5, 0xb2,
            0x7b, 0x89, 0xba, 0x95, 0xba, 0x13, 0x74, 0x8f, 0x71, 0x46, 0x23, 0x7d, 0x71, 0x54
          ]
        },
        argument_count: 0,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xe9,
      0x8a,
      0xab,
      0x95,
      0x11,
      0xc9,
      0xf2,
      0x4b,
      0xc5,
      0x04,
      0xb3,
      0xfa,
      0x5e,
      0xd0,
      0xba,
      0x2a
    ] => Some((
      732,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x44, 0x55, 0x16, 0x3e, 0xbf, 0x48, 0xff, 0xac, 0x19, 0xd7, 0xa3, 0x52, 0x1c, 0x76, 0x0c, 0xf6, 0x97, 0x07,
            0x78, 0x16, 0x14, 0x82, 0x60, 0x3a, 0x9c, 0x76, 0x5c, 0xa8, 0x2a, 0xa6, 0x2f, 0x71
          ]
        },
        argument_count: 1,
        result_kind: 5,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x1b,
      0x7e,
      0x53,
      0xf4,
      0xbf,
      0x6e,
      0x92,
      0x1c,
      0x0a,
      0x89,
      0x38,
      0x24,
      0xa5,
      0x39,
      0x01,
      0xa9
    ] => Some((
      733,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xce, 0xda, 0x3b, 0xd5, 0x3f, 0xf6, 0x3a, 0x11, 0x19, 0x9f, 0x2b, 0x49, 0x02, 0x14, 0x00, 0xef, 0x69, 0xb8,
            0x78, 0x2f, 0xc9, 0x82, 0xa1, 0xde, 0x67, 0x48, 0xaa, 0xfa, 0x15, 0x72, 0xb9, 0x0c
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
      0xb2,
      0xbb,
      0x15,
      0x26,
      0xdb,
      0x81,
      0x38,
      0xe2,
      0x52,
      0x2f,
      0x04,
      0xc9,
      0x1a,
      0x32,
      0xdd,
      0xff
    ] => Some((
      734,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x66, 0x04, 0xef, 0x47, 0x79, 0xbc, 0xac, 0x86, 0x3d, 0x74, 0xed, 0xe4, 0xa7, 0x48, 0x99, 0xd3, 0xec, 0x44,
            0xef, 0xb0, 0x69, 0x55, 0x67, 0xa9, 0xc6, 0x25, 0xdc, 0x30, 0x9c, 0xbd, 0x3c, 0x63
          ]
        },
        argument_count: 1,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x93,
      0x91,
      0x4e,
      0xc7,
      0xeb,
      0x60,
      0x71,
      0xea,
      0x39,
      0x90,
      0x9f,
      0x18,
      0xc4,
      0x85,
      0xf4,
      0x3b
    ] => Some((
      735,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4b, 0x57, 0xd4, 0x01, 0x2a, 0x89, 0x31, 0x09, 0x11, 0xa8, 0x83, 0xa3, 0x50, 0x28, 0x61, 0xb2, 0x01, 0x62,
            0xf3, 0xad, 0xf1, 0x74, 0xc9, 0xda, 0xf5, 0x78, 0x92, 0xeb, 0xa4, 0xf7, 0xce, 0x35
          ]
        },
        argument_count: 1,
        result_kind: 1,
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
    704 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::MarkingController::clear_field_marker_e48d9ef8dd(
        receiver as *mut crate::native::client::game::ui::MarkingController,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    705 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::MarkingController::clear_field_markers_4dd87ca594(
        receiver as *mut crate::native::client::game::ui::MarkingController,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    706 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::ui::MarkingController::instance_a5275d4a8e(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    707 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::MarkingController::place_field_marker_156f8d5c76(
        receiver as *mut crate::native::client::game::ui::MarkingController,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::interop::framework::Vector3
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    708 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::MarkingController::place_preset_7198f767ce(
        receiver as *mut crate::native::client::game::ui::MarkingController,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::ui::MarkerPresetPlacement
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    709 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::MobHunt::get_available_hunt_order_row_id_978815b39b(
        receiver as *mut crate::native::client::game::ui::MobHunt,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    710 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::MobHunt::get_kill_count_44bc6c0347(
        receiver as *mut crate::native::client::game::ui::MobHunt,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    711 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::MobHunt::get_mark_index_from_item_id_9df1a53bfe(
        receiver as *mut crate::native::client::game::ui::MobHunt,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    712 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::MobHunt::get_obtained_hunt_order_row_id_0120067e71(
        receiver as *mut crate::native::client::game::ui::MobHunt,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    713 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::ui::MobHunt::instance_f39ce27812(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    714 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::MobHunt::is_hunt_target_ee47c49223(
        receiver as *mut crate::native::client::game::ui::MobHunt,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::character::Character
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    715 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::MobHunt::is_mark_bill_unlocked_72f10322c3(
        receiver as *mut crate::native::client::game::ui::MobHunt,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    716 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::NpcTrade::can_satisfy_requests_ed45cfc4d1(
        receiver as *mut crate::native::client::game::ui::NpcTrade,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    717 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::NpcTrade::dtor_30646f6873(
        receiver as *mut crate::native::client::game::ui::NpcTrade,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    718 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::ui::NpcYell::instance_0d65fcc8f4(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    719 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::get_beast_tribe_current_reputation_1604959f28(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    720 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::get_beast_tribe_needed_reputation_0bedf2c307(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    721 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::get_beast_tribe_rank_aadb6e6730(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    722 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::get_class_job_exp_96011246f8(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    723 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::get_class_job_level_1f9e4869f2(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check_bool(args, 1)?) as u8
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    724 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::get_class_job_needed_exp_7253ab2075(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    725 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::get_current_class_job_content_max_level_2e6b3a0003(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    726 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::get_current_class_job_exp_ce7a02a852(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    727 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::get_current_class_job_max_level_df5fb7be04(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    728 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::get_current_class_job_needed_exp_0e57fbccbc(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    729 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::get_grand_company_rank_940383b528(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    730 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::get_weekly_bingo_exp_multiplier_e29f41818d(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    731 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::get_weekly_bingo_expire_unix_timestamp_0918976cf7(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    732 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::get_weekly_bingo_flags_value_e98aab9511(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    733 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::ui::PlayerState::instance_1b7e53f4bf(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    734 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::is_adventure_complete_b2bb1526db(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    735 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::is_aether_current_zone_complete_93914ec7eb(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
