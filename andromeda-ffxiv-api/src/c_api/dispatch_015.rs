use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x8b,
      0xf7,
      0xf0,
      0x4e,
      0xc9,
      0x45,
      0x1b,
      0xbf,
      0xda,
      0xbc,
      0x0d,
      0xe4,
      0x6e,
      0xb5,
      0x54,
      0x8d
    ] => Some((
      480,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x85, 0x84, 0x3e, 0x73, 0x3e, 0xa2, 0xb7, 0x74, 0x7d, 0xe0, 0x08, 0x18, 0xef, 0x4c, 0x9c, 0x26, 0xf3, 0x61,
            0x74, 0xbb, 0x8e, 0x47, 0xef, 0x26, 0xa7, 0x7b, 0xc4, 0x4d, 0xc7, 0xe1, 0xa8, 0xda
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
      0x30,
      0x6b,
      0xa1,
      0x75,
      0x5b,
      0x2e,
      0x28,
      0x57,
      0x7d,
      0x34,
      0x37,
      0xc2,
      0xfe,
      0xd5,
      0x2d,
      0x30
    ] => Some((
      481,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x27, 0x3f, 0x98, 0xac, 0xb9, 0xb6, 0x5f, 0x80, 0x5b, 0xd9, 0x0f, 0x5f, 0x82, 0x45, 0x29, 0x11, 0x03, 0xea,
            0xc5, 0xa6, 0x29, 0x07, 0x64, 0x77, 0x02, 0x21, 0xb2, 0x5d, 0x08, 0x2f, 0xb0, 0x81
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
      0xea,
      0x58,
      0x23,
      0x72,
      0x72,
      0x34,
      0x12,
      0x4b,
      0x93,
      0xd8,
      0x69,
      0x8f,
      0xe2,
      0x91,
      0x4c,
      0xbe
    ] => Some((
      482,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1e, 0xdd, 0x04, 0xea, 0x65, 0xd5, 0xb1, 0x26, 0x60, 0xae, 0xd8, 0x83, 0x49, 0x40, 0xf1, 0xac, 0xfb, 0xe8,
            0x17, 0xc1, 0x5c, 0x8c, 0xfb, 0x92, 0x88, 0xfe, 0x49, 0xdd, 0xd8, 0xf6, 0xbb, 0x7f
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
      0xd6,
      0x6b,
      0xc1,
      0x49,
      0x74,
      0x65,
      0xfc,
      0xac,
      0xe9,
      0x46,
      0x70,
      0xf0,
      0xfe,
      0xd8,
      0x5e,
      0xd8
    ] => Some((
      483,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x82, 0xbe, 0x7d, 0x4d, 0xb0, 0x05, 0x30, 0x41, 0x1c, 0xe3, 0x68, 0x43, 0xbc, 0xdb, 0xf2, 0x07, 0x81, 0xa8,
            0x51, 0x70, 0xb8, 0x14, 0xc3, 0x73, 0x25, 0xcf, 0xc4, 0xf9, 0xe8, 0x77, 0x71, 0x08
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
      0xd4,
      0xa9,
      0xa7,
      0x36,
      0x3a,
      0x2d,
      0x70,
      0x4d,
      0xe5,
      0x25,
      0x5a,
      0xb6,
      0xff,
      0x3f,
      0xb7,
      0xa4
    ] => Some((
      484,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x77, 0x08, 0xe0, 0x79, 0x51, 0x32, 0xde, 0x00, 0xed, 0xd2, 0xcb, 0x67, 0x42, 0x7f, 0xf1, 0x81, 0x8e, 0x01,
            0x46, 0xe1, 0x63, 0x0e, 0x7b, 0xd0, 0x7a, 0xf8, 0xba, 0x2b, 0xe1, 0xcd, 0x6d, 0x22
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
      0xcd,
      0x3e,
      0xba,
      0x0f,
      0x60,
      0x58,
      0xfe,
      0x55,
      0x27,
      0xc5,
      0xa7,
      0x0e,
      0xf4,
      0xee,
      0x1e,
      0xdc
    ] => Some((
      485,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x80, 0x35, 0xd1, 0x57, 0xb8, 0x1b, 0x6a, 0x4c, 0xe4, 0xb9, 0x8a, 0xe3, 0x60, 0x2d, 0x1f, 0x7e, 0xe2, 0xb4,
            0x19, 0x6a, 0xb3, 0x46, 0xad, 0xff, 0xd4, 0xa5, 0x81, 0xc5, 0xe5, 0x10, 0x72, 0xec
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
      0x1e,
      0x67,
      0xd8,
      0x69,
      0x43,
      0x91,
      0x79,
      0x70,
      0xd4,
      0x6d,
      0x66,
      0xec,
      0x5a,
      0x7c,
      0x2c,
      0x3f
    ] => Some((
      486,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8f, 0xf6, 0x10, 0xb7, 0x91, 0x14, 0xeb, 0xf7, 0x99, 0x2b, 0x17, 0x30, 0xa3, 0x48, 0x40, 0xdb, 0x7a, 0x11,
            0x30, 0x73, 0x6f, 0x70, 0x95, 0x7e, 0xc2, 0x00, 0x02, 0x8b, 0x3a, 0x5e, 0xb6, 0xce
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
      0x46,
      0xf9,
      0xf5,
      0x15,
      0xf3,
      0x91,
      0x3f,
      0x70,
      0x31,
      0x44,
      0x04,
      0xa9,
      0xdf,
      0xdd,
      0xa0,
      0x99
    ] => Some((
      487,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb4, 0xe1, 0xec, 0x56, 0x15, 0xd0, 0xa7, 0xc6, 0xc6, 0x3b, 0x02, 0x84, 0x1a, 0xc7, 0x7f, 0xb0, 0xb7, 0x82,
            0x00, 0x87, 0xc9, 0x7b, 0x2a, 0x37, 0x0f, 0xf0, 0xb9, 0xc3, 0x00, 0xd3, 0x8c, 0x8f
          ]
        },
        argument_count: 3,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x8b,
      0x66,
      0x56,
      0xa3,
      0xc9,
      0x47,
      0xdd,
      0xa5,
      0x0a,
      0xcd,
      0x13,
      0x29,
      0x7a,
      0x62,
      0x99,
      0x29
    ] => Some((
      488,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x57, 0xc8, 0xfc, 0x58, 0x06, 0x3e, 0x74, 0x7d, 0x31, 0xef, 0xa1, 0x79, 0x0f, 0x60, 0x8f, 0x58, 0x55, 0xa2,
            0x40, 0xcc, 0x00, 0x42, 0xc5, 0x4f, 0x8b, 0x09, 0x63, 0xef, 0x63, 0x5f, 0x78, 0x99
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
      0x68,
      0x87,
      0x1c,
      0xf4,
      0x51,
      0x84,
      0x55,
      0xe1,
      0x4b,
      0x3d,
      0x03,
      0x92,
      0x7a,
      0xfc,
      0x59,
      0xf8
    ] => Some((
      489,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfb, 0xd2, 0x5c, 0xf2, 0x49, 0x94, 0x40, 0xfa, 0xf3, 0x15, 0x60, 0xed, 0x55, 0x53, 0xd7, 0x2a, 0xcc, 0x5f,
            0x36, 0xc7, 0x95, 0x23, 0xd4, 0x67, 0x88, 0x81, 0xac, 0xd5, 0x2d, 0xb1, 0x0f, 0xc7
          ]
        },
        argument_count: 3,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x16,
      0x79,
      0x71,
      0x19,
      0x03,
      0x15,
      0x42,
      0x50,
      0x52,
      0x22,
      0x74,
      0x58,
      0xca,
      0x16,
      0x78,
      0xc6
    ] => Some((
      490,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x91, 0xbf, 0x68, 0xa5, 0xa6, 0x88, 0x01, 0x05, 0x52, 0xe2, 0x2d, 0x95, 0x07, 0x43, 0xde, 0xc0, 0xec, 0x04,
            0xbb, 0x7e, 0x30, 0x65, 0x14, 0x60, 0xd8, 0xc6, 0xcc, 0x2e, 0x2a, 0x85, 0xf1, 0x1c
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
      0x0c,
      0x4f,
      0xe4,
      0xb0,
      0x17,
      0x23,
      0xa1,
      0x2b,
      0x25,
      0xce,
      0x89,
      0xd9,
      0x04,
      0x01,
      0xc6,
      0x39
    ] => Some((
      491,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2a, 0x11, 0xe8, 0xc4, 0xa1, 0xff, 0x08, 0x02, 0x17, 0x78, 0x59, 0xac, 0xc1, 0x8e, 0xa0, 0xb7, 0xc8, 0x41,
            0xd3, 0x10, 0x22, 0x2e, 0x17, 0xd6, 0x8c, 0xa8, 0xf5, 0x03, 0x34, 0x64, 0x78, 0x8a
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
      0x15,
      0x7f,
      0xc0,
      0x1e,
      0x89,
      0xb4,
      0x6d,
      0x2a,
      0x00,
      0x3c,
      0x94,
      0x9d,
      0xc8,
      0x0f,
      0xd8,
      0x60
    ] => Some((
      492,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x71, 0x87, 0x7b, 0x98, 0xed, 0x8b, 0xea, 0xab, 0xc8, 0x89, 0x8c, 0x03, 0xdc, 0x96, 0xce, 0x0d, 0x8e, 0x30,
            0x2f, 0xa3, 0xf9, 0x02, 0x22, 0xb2, 0x2b, 0x8c, 0xc0, 0x3b, 0x63, 0x19, 0x04, 0x2e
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
      0xe2,
      0x90,
      0x83,
      0xa0,
      0x7b,
      0xa5,
      0xa1,
      0x9e,
      0x13,
      0x00,
      0xed,
      0x09,
      0x0c,
      0x4d,
      0x9d,
      0x08
    ] => Some((
      493,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x26, 0xab, 0x62, 0xd9, 0xd8, 0x3e, 0x3d, 0xd6, 0x5e, 0xd0, 0x9f, 0x3f, 0x5e, 0x9e, 0x48, 0x2c, 0x32, 0x99,
            0x66, 0xc7, 0xef, 0x89, 0xd1, 0x8d, 0x0d, 0xaf, 0x28, 0x35, 0x6d, 0x46, 0xa4, 0x62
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
      0xdf,
      0x1c,
      0x8a,
      0xfb,
      0xa7,
      0x16,
      0x55,
      0x5c,
      0xa9,
      0xf9,
      0x35,
      0x0c,
      0x43,
      0x22,
      0x97,
      0xc7
    ] => Some((
      494,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1e, 0xf0, 0x14, 0x21, 0xf5, 0xa2, 0x50, 0xdc, 0x57, 0xa8, 0x63, 0x47, 0x6e, 0xe9, 0x45, 0x5d, 0xea, 0x60,
            0x09, 0x55, 0x24, 0x25, 0x5a, 0x5a, 0xbc, 0x0f, 0x0c, 0xb7, 0xfb, 0x53, 0xa8, 0x8d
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
      0x0e,
      0x32,
      0x8d,
      0x15,
      0x8c,
      0x61,
      0xd6,
      0x95,
      0x0f,
      0x29,
      0x97,
      0xe5,
      0x5a,
      0xb9,
      0xf9,
      0xa3
    ] => Some((
      495,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4b, 0x62, 0x0e, 0xe9, 0x13, 0x18, 0x40, 0x55, 0x3f, 0x0c, 0x32, 0x1a, 0x5e, 0x69, 0x97, 0x38, 0xa0, 0x79,
            0x68, 0x07, 0x47, 0xda, 0xed, 0x5e, 0xdc, 0x2d, 0xe7, 0x67, 0xb7, 0x6b, 0x85, 0x2e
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
      0x0f,
      0xe2,
      0xf2,
      0x6b,
      0x83,
      0x48,
      0xea,
      0x4f,
      0x50,
      0x88,
      0x8a,
      0x77,
      0x3a,
      0xcc,
      0x40,
      0x57
    ] => Some((
      496,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x60, 0x49, 0x92, 0xbe, 0x47, 0xcb, 0x08, 0xe0, 0x1a, 0x6e, 0xa4, 0x17, 0x2d, 0x64, 0xc9, 0x31, 0xd8, 0xd8,
            0xdb, 0x17, 0xdd, 0x64, 0x30, 0x40, 0x7b, 0x8f, 0x7a, 0xa5, 0xdf, 0x2b, 0x41, 0xf5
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
      0x43,
      0xfc,
      0xf9,
      0x7c,
      0x85,
      0x90,
      0x67,
      0x0f,
      0xa5,
      0x7e,
      0x7d,
      0xba,
      0x10,
      0x89,
      0x62,
      0x90
    ] => Some((
      497,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9a, 0x7f, 0x6d, 0x1d, 0x17, 0x64, 0x58, 0xa9, 0x34, 0xdf, 0xe6, 0x20, 0xa6, 0x01, 0x59, 0x2a, 0x79, 0xb2,
            0x6e, 0x65, 0xb0, 0xb9, 0x11, 0x3e, 0xf9, 0xd5, 0x32, 0x02, 0xf1, 0xdb, 0x0b, 0xe1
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
      0xde,
      0xdf,
      0x2b,
      0x8e,
      0x33,
      0x60,
      0xf0,
      0x36,
      0x0d,
      0x43,
      0x12,
      0xcf,
      0x92,
      0x0e,
      0x83,
      0x67
    ] => Some((
      498,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfb, 0xec, 0xbe, 0x06, 0x02, 0x6a, 0x60, 0x32, 0xca, 0xc9, 0xfd, 0x3a, 0xb2, 0xe0, 0x5f, 0xe7, 0x40, 0xb9,
            0xf1, 0xa2, 0x34, 0x3d, 0x62, 0x89, 0xc6, 0xb2, 0x21, 0xba, 0x5e, 0xbc, 0x17, 0x1a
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
      0x0b,
      0xcf,
      0x66,
      0x23,
      0x9c,
      0xae,
      0xe2,
      0x58,
      0x12,
      0x8c,
      0xc1,
      0x8d,
      0xcd,
      0xb6,
      0xb5,
      0x60
    ] => Some((
      499,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xca, 0x53, 0xd8, 0x13, 0xd3, 0xef, 0xb1, 0xe9, 0xbb, 0x2e, 0xd2, 0xb5, 0x10, 0x0b, 0x10, 0xaa, 0x91, 0x7f,
            0x3c, 0x80, 0xb6, 0x28, 0x95, 0xb0, 0xd8, 0xd5, 0x0a, 0x8e, 0x76, 0x1f, 0x82, 0xa1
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
      0xd5,
      0xf3,
      0x46,
      0x28,
      0x15,
      0xa7,
      0xad,
      0xce,
      0xe1,
      0x5c,
      0x9f,
      0xca,
      0xca,
      0x6b,
      0xb2,
      0x81
    ] => Some((
      500,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5f, 0xc7, 0x2e, 0x38, 0x0c, 0x01, 0x18, 0x91, 0xad, 0xc9, 0x43, 0x62, 0xf9, 0xcb, 0xd8, 0xb6, 0x23, 0x97,
            0x9f, 0x02, 0x0b, 0x94, 0x11, 0x4c, 0xfe, 0x35, 0x0a, 0xdb, 0x07, 0xf9, 0xf5, 0xbf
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
      0x53,
      0xaf,
      0x02,
      0xe9,
      0xa7,
      0xe3,
      0xb8,
      0xac,
      0xae,
      0x94,
      0xc9,
      0x5e,
      0x16,
      0x0c,
      0xb5,
      0xc0
    ] => Some((
      501,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x54, 0xa9, 0xcd, 0x5f, 0xae, 0x5b, 0x16, 0xed, 0x23, 0x94, 0x3f, 0xb9, 0x18, 0xaa, 0x44, 0x73, 0x51, 0x21,
            0xf6, 0x47, 0x0d, 0x0f, 0x13, 0x93, 0x91, 0xba, 0x2f, 0xce, 0xdf, 0x4a, 0x3a, 0x92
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
      0xb8,
      0x0e,
      0x0d,
      0x1a,
      0xb0,
      0x0e,
      0xeb,
      0x87,
      0xae,
      0x08,
      0xd1,
      0x02,
      0x2d,
      0x5a,
      0x3a,
      0x42
    ] => Some((
      502,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x20, 0x40, 0x1c, 0x5c, 0xcf, 0xa2, 0x98, 0xb2, 0x0c, 0xc8, 0x93, 0x28, 0x82, 0x17, 0x39, 0xa0, 0x90, 0xed,
            0x4f, 0xa8, 0x64, 0xe5, 0x79, 0xa7, 0xb5, 0xa3, 0x6d, 0x44, 0x68, 0x77, 0x28, 0x07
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
      0x77,
      0xa4,
      0xaf,
      0x91,
      0xd2,
      0x8c,
      0xba,
      0xb3,
      0x43,
      0xf4,
      0x56,
      0x6c,
      0x48,
      0xeb,
      0x86,
      0x73
    ] => Some((
      503,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbf, 0xbd, 0xc8, 0x69, 0x7a, 0x65, 0x2f, 0xf2, 0x18, 0x3d, 0x5e, 0x3d, 0xe1, 0x70, 0x4a, 0x71, 0x30, 0xe0,
            0x5a, 0x46, 0xc2, 0xb0, 0x30, 0x49, 0x8c, 0xce, 0xf2, 0x3f, 0x96, 0xb5, 0x75, 0x8d
          ]
        },
        argument_count: 4,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x6c,
      0x91,
      0x94,
      0x25,
      0xd8,
      0x9c,
      0x2c,
      0x78,
      0x2e,
      0xfc,
      0xd7,
      0x98,
      0xfb,
      0x58,
      0x5a,
      0x80
    ] => Some((
      504,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x51, 0x96, 0x30, 0x12, 0xc8, 0x00, 0x6d, 0xa3, 0xda, 0x31, 0x34, 0xa2, 0xee, 0xbe, 0xc6, 0xaf, 0x81, 0x6c,
            0xb8, 0xb2, 0x6d, 0x4a, 0xac, 0x10, 0x59, 0x96, 0x06, 0x68, 0x51, 0x01, 0xe8, 0xd1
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
      0x49,
      0x73,
      0x97,
      0x3d,
      0x2f,
      0x4c,
      0x34,
      0x25,
      0x02,
      0x3e,
      0xa8,
      0xf3,
      0x64,
      0x57,
      0x3d,
      0x06
    ] => Some((
      505,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8e, 0x53, 0x44, 0x62, 0x5f, 0xb5, 0x5d, 0xe6, 0x2c, 0x97, 0x72, 0x8b, 0xd1, 0x75, 0x15, 0x9c, 0x3e, 0x4e,
            0x1a, 0x5c, 0xb8, 0x6a, 0x10, 0x15, 0x9c, 0x5e, 0xc9, 0xa2, 0x9b, 0x3b, 0x2c, 0x15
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
      0x5f,
      0xd2,
      0xba,
      0x3b,
      0x62,
      0x33,
      0xf2,
      0x4b,
      0x1e,
      0x06,
      0xc4,
      0x87,
      0x11,
      0x3b,
      0xe0
    ] => Some((
      506,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9b, 0x0f, 0x57, 0x3f, 0x99, 0xba, 0xd3, 0x58, 0x6a, 0x0c, 0xd4, 0xe4, 0x55, 0xd9, 0x4f, 0x78, 0xe8, 0x8d,
            0x45, 0xf4, 0x75, 0xd3, 0x01, 0xb0, 0x34, 0xea, 0x27, 0x3a, 0x5f, 0xc9, 0x3b, 0xfa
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
      0x88,
      0x61,
      0x05,
      0x4f,
      0x28,
      0x5f,
      0x03,
      0x57,
      0x2f,
      0x96,
      0xaf,
      0x2c,
      0xe5,
      0x70,
      0x74,
      0x7a
    ] => Some((
      507,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd3, 0x66, 0x24, 0xd4, 0x27, 0xdf, 0xf8, 0xd0, 0x9e, 0xa2, 0xd9, 0x9f, 0x15, 0x7b, 0x17, 0x08, 0x40, 0x08,
            0xb2, 0xbb, 0xde, 0xb5, 0xf6, 0xdd, 0x42, 0x9f, 0x26, 0xf2, 0x32, 0x37, 0xe4, 0x3e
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
      0xcd,
      0x17,
      0x1e,
      0x44,
      0x14,
      0xb9,
      0xb9,
      0xca,
      0xec,
      0x20,
      0x2b,
      0x25,
      0xa9,
      0x12,
      0xe9,
      0xd0
    ] => Some((
      508,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x46, 0x26, 0xb9, 0xcb, 0xec, 0x7c, 0xcd, 0x4a, 0xab, 0x3a, 0x04, 0xa1, 0x7a, 0x1e, 0x0d, 0x35, 0x3a, 0xe2,
            0x59, 0x93, 0x97, 0x83, 0x52, 0x5d, 0x77, 0x3d, 0x98, 0x8b, 0x4c, 0x0d, 0xa8, 0x9c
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
      0xe3,
      0x5d,
      0xc8,
      0x97,
      0x0b,
      0xc8,
      0x4a,
      0x71,
      0x95,
      0x14,
      0xcb,
      0x41,
      0x06,
      0xfa,
      0x54,
      0x76
    ] => Some((
      509,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcc, 0x83, 0xb4, 0x36, 0xf5, 0x45, 0xce, 0x76, 0x25, 0x99, 0xb6, 0x05, 0x25, 0x4e, 0x9c, 0x15, 0x79, 0x3d,
            0xf7, 0x2f, 0xbf, 0xe2, 0x6e, 0x4a, 0xf3, 0x7f, 0x00, 0x34, 0x34, 0x53, 0x5f, 0x8e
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
      0xef,
      0x28,
      0x65,
      0xed,
      0xdb,
      0x05,
      0x2e,
      0x37,
      0x1a,
      0x4c,
      0xa9,
      0xb0,
      0xe0,
      0xd9,
      0x4d,
      0x4a
    ] => Some((
      510,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd1, 0x6d, 0xc1, 0xab, 0x78, 0xbf, 0x29, 0x46, 0x4f, 0x2a, 0xae, 0xc6, 0xc4, 0x9a, 0x6d, 0x2a, 0x20, 0x0b,
            0xb3, 0xe5, 0xbe, 0x4c, 0xaf, 0xad, 0xca, 0x3a, 0xee, 0x6f, 0x21, 0x42, 0xfd, 0x0f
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
      0x1b,
      0x0e,
      0xd9,
      0xc6,
      0x23,
      0x6c,
      0xec,
      0x49,
      0x09,
      0xe1,
      0xcf,
      0x3c,
      0x7d,
      0x7d,
      0xd9,
      0xc0
    ] => Some((
      511,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x89, 0x04, 0x0a, 0xfd, 0x61, 0x25, 0x9b, 0x00, 0x6b, 0xf7, 0xd1, 0xa9, 0x05, 0x9d, 0x12, 0xda, 0x00, 0x76,
            0xfc, 0x8d, 0x38, 0xbb, 0x1a, 0xed, 0x01, 0xdf, 0x50, 0x78, 0x36, 0xfc, 0x29, 0x20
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
    480 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::is_timeline_playing_8bf7f04ec9(
        receiver as *mut crate::native::client::game::object::GameObject,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    481 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::on_initialize_306ba1755b(
        receiver as *mut crate::native::client::game::object::GameObject,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    482 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::play_timeline_ea58237272(
        receiver as *mut crate::native::client::game::object::GameObject,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    483 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::position_modified_d66bc14974(
        receiver as *mut crate::native::client::game::object::GameObject,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    484 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::rotation_modified_d4a9a7363a(
        receiver as *mut crate::native::client::game::object::GameObject,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    485 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::set_distance_cd3eba0f60(
        receiver as *mut crate::native::client::game::object::GameObject,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    486 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::set_draw_object_1e67d86943(
        receiver as *mut crate::native::client::game::object::GameObject,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::scene::DrawObject
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    487 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::set_draw_offset_46f9f515f3(
        receiver as *mut crate::native::client::game::object::GameObject,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32),
        f32::from_bits((check(args, 1, 9, 32)?) as u32),
        f32::from_bits((check(args, 2, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    488 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::set_event_state_8b6656a3c9(
        receiver as *mut crate::native::client::game::object::GameObject,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    489 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::set_position_68871cf451(
        receiver as *mut crate::native::client::game::object::GameObject,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32),
        f32::from_bits((check(args, 1, 9, 32)?) as u32),
        f32::from_bits((check(args, 2, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    490 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::set_ready_to_draw_1679711903(
        receiver as *mut crate::native::client::game::object::GameObject,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    491 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::set_rotation_0c4fe4b017(
        receiver as *mut crate::native::client::game::object::GameObject,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    492 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::set_target_status_157fc01e89(
        receiver as *mut crate::native::client::game::object::GameObject,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    493 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::set_visibility_e29083a07b(
        receiver as *mut crate::native::client::game::object::GameObject,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    494 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::stop_timeline_df1c8afba7(
        receiver as *mut crate::native::client::game::object::GameObject,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    495 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::terminate_0e328d158c(
        receiver as *mut crate::native::client::game::object::GameObject,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    496 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::update_0fe2f26b83(
        receiver as *mut crate::native::client::game::object::GameObject,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    497 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::update_next_distance_and_target_status_43fcf97c85(
        receiver as *mut crate::native::client::game::object::GameObject,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    498 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::update_shared_timeline_state_dedf2b8e33(
        receiver as *mut crate::native::client::game::object::GameObject,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    499 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObjectManager::get_draw_limit_0bcf66239c(
        receiver as *mut crate::native::client::game::object::GameObjectManager,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    500 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::object::GameObjectManager::instance_d5f3462815(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    501 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::game_object_manager_members::ObjectArrays::get_object_by_entity_id_53af02e9a7(receiver as *mut crate::native::client::game::object::game_object_manager_members::ObjectArrays, context, (check(args, 0, 5, 32)?) as u32).map(|result| value(VALUE_ADDRESS, result as u64)).map_err(status)
    }
    502 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GatheringPointObject::setup_b80e0d1ab0(
        receiver as *mut crate::native::client::game::object::GatheringPointObject,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    503 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::ReactionEventObjectManager::create_object_77a4af91d2(
        receiver as *mut crate::native::client::game::object::ReactionEventObjectManager,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 11, 8)?) as *mut crate::native::common::math::Vector3,
        f32::from_bits((check(args, 3, 9, 32)?) as u32)
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    504 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::object::ReactionEventObjectManager::instance_6c919425d8(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    505 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::object::StandObjectManager::instance_4973973d2f(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    506 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::OrchestrionManager::instance_025fd2ba3b(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    507 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::OrchestrionManager::is_in_range_8861054f28(context)
        .map(|result| result as u64)
        .map_err(status)
        .and_then(bool_result)
    }
    508 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::OrchestrionManager::play_sample_cd171e4414(context, (check(args, 0, 3, 16)?) as u16)
        .map(|_| value(VALUE_VOID, 0))
        .map_err(status)
    }
    509 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::OrchestrionManager::play_track_e35dc8970b(context, (check(args, 0, 3, 16)?) as u16)
        .map(|_| value(VALUE_VOID, 0))
        .map_err(status)
    }
    510 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::OrchestrionManager::stop_current_track_ef2865eddb(context)
        .map(|_| value(VALUE_VOID, 0))
        .map_err(status)
    }
    511 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::OrchestrionManager::stop_sample_1b0ed9c623(context)
        .map(|_| value(VALUE_VOID, 0))
        .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
