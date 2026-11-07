use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x07,
      0x6b,
      0xd7,
      0x06,
      0x69,
      0x94,
      0xcb,
      0x2d,
      0x87,
      0x19,
      0xa1,
      0xbd,
      0xb4,
      0x48,
      0x46,
      0xfd
    ] => Some((
      2144,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcf, 0x7b, 0x79, 0x28, 0x78, 0x95, 0xa0, 0x26, 0x7c, 0x20, 0x4b, 0x58, 0x40, 0x03, 0xfa, 0x40, 0xfc, 0xa2,
            0x0e, 0x33, 0xe0, 0x4e, 0xf4, 0x9e, 0x86, 0xe4, 0x83, 0x4e, 0xd1, 0xae, 0xd2, 0x82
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
      0xb5,
      0x2e,
      0xfc,
      0x28,
      0x56,
      0x35,
      0x0a,
      0xae,
      0x8a,
      0xf9,
      0x0b,
      0x59,
      0x10,
      0x65,
      0x0b,
      0x6e
    ] => Some((
      2145,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x34, 0x45, 0xb7, 0x2a, 0xfb, 0xf8, 0x58, 0xf9, 0x9c, 0x29, 0x81, 0xf1, 0x5d, 0xba, 0x31, 0xf5, 0xef, 0xe9,
            0x20, 0xb6, 0xe3, 0xe7, 0x91, 0xad, 0x60, 0xd2, 0x4f, 0x9f, 0xa2, 0x4d, 0xf4, 0xc1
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
      0xcd,
      0x89,
      0x71,
      0x69,
      0x78,
      0x9e,
      0x21,
      0x9b,
      0x83,
      0xb2,
      0x63,
      0x34,
      0x2d,
      0x9e,
      0x81,
      0x2d
    ] => Some((
      2146,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd2, 0x93, 0xcd, 0xc5, 0x0b, 0x89, 0xf2, 0x2c, 0x49, 0xaa, 0xb2, 0xae, 0x20, 0xc7, 0xd9, 0x8b, 0xa1, 0x3a,
            0x01, 0xc2, 0x59, 0x75, 0x5a, 0x24, 0xd7, 0x85, 0xad, 0xc8, 0x96, 0x77, 0x30, 0x86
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
      0x27,
      0x52,
      0xbd,
      0x98,
      0x98,
      0x57,
      0xe9,
      0x9d,
      0x3f,
      0x81,
      0x81,
      0x82,
      0x89,
      0x1e,
      0x4c,
      0xc0
    ] => Some((
      2147,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x67, 0xea, 0x1a, 0xa2, 0x40, 0x46, 0xef, 0x95, 0xcc, 0xbe, 0x72, 0x65, 0x03, 0x93, 0xa2, 0x77, 0x5c, 0x09,
            0x5a, 0xbe, 0x9f, 0xc9, 0xd2, 0x79, 0xfe, 0xc9, 0x25, 0x34, 0x2b, 0x60, 0x66, 0xcd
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
      0x82,
      0xda,
      0x70,
      0x5d,
      0xe9,
      0x74,
      0x69,
      0x2b,
      0xe9,
      0xd3,
      0x93,
      0xdb,
      0x4e,
      0x1e,
      0xbf,
      0x5f
    ] => Some((
      2148,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb2, 0x39, 0x66, 0xe0, 0x45, 0x67, 0xc7, 0x06, 0x74, 0x86, 0x6f, 0x50, 0xaa, 0xcf, 0x95, 0xb5, 0x1d, 0x75,
            0xc5, 0xaa, 0xa5, 0x38, 0xeb, 0x4d, 0xbb, 0xec, 0x14, 0xd0, 0x0e, 0x75, 0x77, 0x96
          ]
        },
        argument_count: 6,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x84,
      0xdd,
      0x94,
      0xb0,
      0x8e,
      0x4c,
      0x21,
      0xb8,
      0xe0,
      0xe2,
      0x14,
      0x0c,
      0xdf,
      0xb2,
      0x41,
      0x50
    ] => Some((
      2149,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc0, 0x64, 0x6d, 0x80, 0x7d, 0x7d, 0xb5, 0x6d, 0x01, 0x73, 0x28, 0x55, 0x5a, 0x89, 0x86, 0xf6, 0x33, 0x7d,
            0x70, 0x67, 0xb8, 0x6a, 0x79, 0x16, 0xba, 0xc7, 0x17, 0x41, 0x47, 0x1b, 0xaf, 0x31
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
      0xf7,
      0xb7,
      0x22,
      0x5f,
      0x44,
      0x41,
      0x25,
      0x83,
      0x1a,
      0xa7,
      0x9e,
      0xd4,
      0xd1,
      0x7d,
      0xc7,
      0x3a
    ] => Some((
      2150,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x21, 0xc8, 0xe0, 0xb1, 0xbf, 0x44, 0xa0, 0xdf, 0xfd, 0xf4, 0x7c, 0x6c, 0x84, 0x43, 0x4f, 0xb6, 0x25, 0x24,
            0xac, 0x2f, 0x1e, 0x01, 0x07, 0x29, 0xc0, 0x12, 0x42, 0xc3, 0x9e, 0xa7, 0x80, 0xad
          ]
        },
        argument_count: 3,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xa9,
      0xdc,
      0xe6,
      0xc5,
      0xab,
      0xa3,
      0x73,
      0xde,
      0xd7,
      0xc1,
      0xaa,
      0x78,
      0xfa,
      0x92,
      0x86,
      0x9c
    ] => Some((
      2151,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbe, 0x61, 0x18, 0x4d, 0x6f, 0x7e, 0xbe, 0x0c, 0x7c, 0x3a, 0xc5, 0x8b, 0xb2, 0x41, 0x0d, 0x3c, 0xcb, 0x75,
            0x08, 0x4d, 0xed, 0xf3, 0x8f, 0xec, 0x6b, 0x55, 0x0b, 0x65, 0xcb, 0xb0, 0x23, 0xa7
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
      0xcc,
      0x5f,
      0x7d,
      0x43,
      0xb0,
      0x1d,
      0x5f,
      0x82,
      0xdd,
      0x00,
      0x3d,
      0x75,
      0xf1,
      0x59,
      0x2d,
      0x6b
    ] => Some((
      2152,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x87, 0x39, 0xfe, 0x63, 0x88, 0xcb, 0xed, 0xa2, 0x7d, 0xd2, 0x28, 0x70, 0xfd, 0x45, 0x67, 0xbf, 0x8f, 0x20,
            0xf0, 0x5d, 0x68, 0x73, 0x8d, 0xe1, 0x81, 0x9c, 0x3e, 0xac, 0x4e, 0xb2, 0xdc, 0x22
          ]
        },
        argument_count: 3,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xac,
      0xc5,
      0x1c,
      0x13,
      0xdb,
      0x85,
      0x15,
      0x06,
      0x74,
      0xc3,
      0xe3,
      0x52,
      0x70,
      0xe1,
      0xde,
      0xd7
    ] => Some((
      2153,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x09, 0x08, 0x2c, 0x29, 0x49, 0x5a, 0xd2, 0x6f, 0xdd, 0x54, 0x56, 0xcb, 0xfb, 0xed, 0xd2, 0xf0, 0x08, 0x18,
            0xd3, 0x13, 0xe3, 0xb2, 0x27, 0x4f, 0x08, 0x7e, 0x19, 0xda, 0x29, 0x7c, 0xd3, 0xca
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
      0x1c,
      0x0e,
      0x58,
      0xed,
      0xdd,
      0xbd,
      0xdb,
      0x72,
      0xaf,
      0x61,
      0xc3,
      0x95,
      0x61,
      0x6d,
      0xd1,
      0x20
    ] => Some((
      2154,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x15, 0x2c, 0x56, 0xcf, 0x7e, 0xa2, 0xf5, 0x7e, 0x93, 0x84, 0x40, 0xfb, 0x22, 0x8f, 0x51, 0xbe, 0x7c, 0x4f,
            0xf2, 0xbe, 0xb7, 0x73, 0x33, 0xdb, 0x96, 0x34, 0xbc, 0x42, 0x7a, 0x24, 0x66, 0xd3
          ]
        },
        argument_count: 4,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x6c,
      0xc9,
      0x23,
      0x50,
      0x4f,
      0x38,
      0x7c,
      0x56,
      0x6a,
      0xf5,
      0xed,
      0x4a,
      0xd7,
      0x10,
      0x97,
      0x17
    ] => Some((
      2155,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x55, 0x97, 0x15, 0xa2, 0x25, 0x73, 0x82, 0x03, 0x4b, 0x26, 0xae, 0x4e, 0x64, 0x5d, 0x87, 0x80, 0x9f, 0x4a,
            0xe1, 0xec, 0x09, 0xa6, 0xd5, 0xcf, 0xb5, 0x7d, 0x8c, 0x5d, 0x59, 0x22, 0x49, 0xfb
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
      0x69,
      0x86,
      0x36,
      0x89,
      0x33,
      0x64,
      0xe6,
      0xd8,
      0x21,
      0x0d,
      0xdf,
      0xed,
      0x1d,
      0xf5,
      0x7e,
      0x1a
    ] => Some((
      2156,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x44, 0xf1, 0x3d, 0x3d, 0x22, 0x05, 0xd4, 0x26, 0x74, 0xba, 0x66, 0xc5, 0x68, 0x3f, 0xe9, 0x73, 0xef, 0x38,
            0xc5, 0xb7, 0x46, 0x2a, 0x19, 0x33, 0xda, 0x10, 0xbe, 0x5a, 0x77, 0x6b, 0x09, 0x0c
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
      0x20,
      0x61,
      0x57,
      0x94,
      0x72,
      0xd9,
      0xf3,
      0x7b,
      0xc0,
      0x2c,
      0xbd,
      0x6c,
      0xa0,
      0x44,
      0xe3,
      0x92
    ] => Some((
      2157,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xed, 0x53, 0x2d, 0xc7, 0x0f, 0x39, 0xa4, 0x1d, 0xa7, 0xee, 0xc7, 0xae, 0x50, 0x3e, 0x90, 0x4e, 0x36, 0x89,
            0x27, 0x8d, 0xad, 0x0e, 0xcf, 0x28, 0x5e, 0xd4, 0x6f, 0xc7, 0x31, 0x0e, 0x56, 0x79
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
      0xf4,
      0x68,
      0x6c,
      0xae,
      0xc3,
      0x3a,
      0x2d,
      0x15,
      0xaa,
      0x6f,
      0xd7,
      0x1b,
      0xd8,
      0x6e,
      0xa3,
      0x03
    ] => Some((
      2158,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x86, 0xf1, 0x1c, 0x08, 0x1b, 0xe1, 0xbb, 0xa9, 0x4f, 0xe0, 0xc9, 0x77, 0x26, 0xa1, 0x85, 0x1c, 0x71, 0x17,
            0x3a, 0xa4, 0x13, 0xd5, 0xa5, 0xd2, 0xfd, 0x66, 0xf0, 0x9b, 0x0a, 0x28, 0x38, 0x94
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
      0x88,
      0x89,
      0xd6,
      0x1f,
      0x54,
      0x98,
      0x73,
      0x2e,
      0xcb,
      0xd8,
      0xaa,
      0xbc,
      0xf0,
      0x8c,
      0x86,
      0xee
    ] => Some((
      2159,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1a, 0x64, 0x80, 0x6a, 0xea, 0xb6, 0xf2, 0x24, 0x65, 0x03, 0xb2, 0x15, 0x2f, 0xf0, 0x28, 0xc7, 0xbc, 0xf9,
            0xa5, 0x8e, 0xb4, 0xa4, 0x10, 0x6f, 0x0c, 0xa1, 0xe0, 0x81, 0x78, 0x33, 0xda, 0x62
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
      0x9d,
      0xcb,
      0x27,
      0x65,
      0x6a,
      0xd5,
      0x5e,
      0xdc,
      0x20,
      0x3b,
      0x82,
      0x9f,
      0x97,
      0x80,
      0xb0,
      0xd3
    ] => Some((
      2160,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x33, 0x6f, 0xfc, 0x12, 0x14, 0xff, 0x96, 0xce, 0xe7, 0x54, 0xa5, 0x5b, 0x40, 0x7c, 0xab, 0x17, 0x2b, 0x7e,
            0x7c, 0x7f, 0x66, 0x92, 0x95, 0xf4, 0xa4, 0xf6, 0x4a, 0x2d, 0x35, 0x3a, 0x8d, 0x57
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
      0x49,
      0xac,
      0xaf,
      0xb5,
      0xff,
      0x0b,
      0xfa,
      0x77,
      0x14,
      0x04,
      0x76,
      0xc0,
      0x2d,
      0x1e,
      0x81,
      0x55
    ] => Some((
      2161,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x35, 0x56, 0x29, 0xea, 0x0f, 0x0a, 0x26, 0x03, 0x65, 0xa9, 0x4b, 0x80, 0x7e, 0x95, 0xec, 0x99, 0x0f, 0x43,
            0xd9, 0x85, 0x96, 0x15, 0xb3, 0xc8, 0x1e, 0xe5, 0x73, 0xf4, 0xa5, 0xf8, 0x9a, 0x79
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
      0xcf,
      0x83,
      0x08,
      0x43,
      0x07,
      0x6e,
      0x42,
      0xcb,
      0xc4,
      0xae,
      0x9a,
      0x68,
      0x99,
      0x60,
      0x45,
      0xaf
    ] => Some((
      2162,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb2, 0xa9, 0xbc, 0x09, 0xf4, 0xc4, 0xb8, 0xf9, 0xc0, 0x36, 0x91, 0x03, 0x85, 0x01, 0x77, 0x0f, 0x3d, 0x04,
            0x30, 0xeb, 0x60, 0x45, 0x95, 0x36, 0xf9, 0xd1, 0xd9, 0x8a, 0x20, 0xf0, 0xd2, 0xc0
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
      0x86,
      0x8f,
      0xa7,
      0x38,
      0x24,
      0x87,
      0x28,
      0x41,
      0x21,
      0x31,
      0x93,
      0x4a,
      0x04,
      0xaa,
      0x30,
      0x7e
    ] => Some((
      2163,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6f, 0x70, 0x2a, 0x64, 0xe7, 0xd7, 0xb1, 0x25, 0x93, 0x28, 0xff, 0xa0, 0xae, 0x86, 0x8a, 0xeb, 0x53, 0x08,
            0x34, 0xf5, 0xe0, 0x04, 0xff, 0xc6, 0xd5, 0x57, 0x87, 0xc5, 0xb7, 0xc8, 0x78, 0xc2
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
      0x12,
      0xf5,
      0xd3,
      0xf6,
      0xa3,
      0x5f,
      0x55,
      0x1f,
      0x0a,
      0xb5,
      0xc3,
      0x11,
      0x90,
      0xbc,
      0xc0,
      0x8b
    ] => Some((
      2164,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xab, 0x75, 0xb6, 0x07, 0x43, 0x7c, 0x55, 0xf5, 0x1d, 0x24, 0x79, 0x17, 0xc6, 0x93, 0x55, 0xc0, 0x10, 0x4c,
            0x4a, 0x17, 0x8b, 0x9d, 0x2d, 0x5a, 0xfd, 0xf1, 0xe1, 0xaa, 0x97, 0x50, 0x2a, 0xbe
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
      0xf1,
      0x6b,
      0x96,
      0xe5,
      0xb4,
      0xfa,
      0xb4,
      0x34,
      0xed,
      0xe6,
      0x93,
      0x57,
      0x24,
      0x34,
      0xe2,
      0xa8
    ] => Some((
      2165,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x24, 0xd2, 0x8c, 0x22, 0xc8, 0xdd, 0x92, 0x98, 0x11, 0xb5, 0x83, 0x85, 0xb2, 0x08, 0xda, 0xc6, 0xd7, 0xea,
            0xc5, 0x77, 0x87, 0x47, 0xae, 0xce, 0xea, 0xaf, 0xc8, 0x04, 0x34, 0xc3, 0x41, 0x6a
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
      0x13,
      0x7a,
      0x51,
      0x71,
      0x70,
      0xec,
      0xc1,
      0x5f,
      0x5a,
      0xad,
      0xa9,
      0xcd,
      0x99,
      0x2b,
      0xab,
      0xf9
    ] => Some((
      2166,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbf, 0xc3, 0xc5, 0x68, 0x0d, 0x0e, 0x35, 0xcc, 0xc2, 0x43, 0x38, 0x4b, 0x77, 0xc5, 0x7e, 0x8a, 0xb6, 0x62,
            0x4f, 0xb3, 0x49, 0xf9, 0xb9, 0xab, 0xb3, 0x56, 0x90, 0x13, 0x5e, 0x20, 0x08, 0xdf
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
      0x29,
      0xef,
      0x8b,
      0x84,
      0x29,
      0xc8,
      0xc3,
      0x5f,
      0xba,
      0x5d,
      0x5e,
      0xd9,
      0x3f,
      0x74,
      0x0b,
      0xce
    ] => Some((
      2167,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2b, 0xd0, 0x5c, 0x97, 0xdf, 0xd1, 0x81, 0x27, 0x4b, 0x8f, 0xe2, 0x91, 0x9d, 0x2e, 0xd3, 0xb5, 0xff, 0xe2,
            0x0d, 0xc6, 0x3f, 0x19, 0x93, 0xe3, 0x84, 0xc0, 0xda, 0xe0, 0x60, 0x18, 0x50, 0xff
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
      0xc0,
      0x6a,
      0x80,
      0x8c,
      0x64,
      0xc8,
      0xbf,
      0x96,
      0x34,
      0x62,
      0x22,
      0xfc,
      0x63,
      0xa5,
      0xf6,
      0x51
    ] => Some((
      2168,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa7, 0xf2, 0xc7, 0xa7, 0xcd, 0x78, 0xf8, 0x53, 0xb6, 0x39, 0x52, 0x7e, 0xd0, 0x0e, 0xeb, 0xd0, 0x1e, 0x6d,
            0x51, 0x00, 0xa3, 0xb0, 0xb5, 0x99, 0x21, 0x56, 0x1e, 0x84, 0x89, 0x5a, 0xe0, 0x2e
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
      0xe3,
      0x43,
      0x73,
      0xe3,
      0xdf,
      0x49,
      0x23,
      0x72,
      0xc9,
      0xa5,
      0xa6,
      0x33,
      0x19,
      0x2f,
      0xe5,
      0x14
    ] => Some((
      2169,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd0, 0xd7, 0xbb, 0xfc, 0x8f, 0xe0, 0x14, 0xe0, 0xc0, 0xbd, 0xe4, 0xe8, 0x8e, 0xf4, 0x0e, 0x01, 0xb1, 0x33,
            0x57, 0xa4, 0x4d, 0x3d, 0x24, 0x0d, 0xe5, 0x9c, 0xd3, 0xa5, 0x93, 0x9c, 0xd8, 0xb6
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
      0x8d,
      0x70,
      0xb6,
      0xc6,
      0x79,
      0x11,
      0xd2,
      0x9b,
      0xcd,
      0x49,
      0x77,
      0x1c,
      0xba,
      0x49,
      0xf9,
      0x5f
    ] => Some((
      2170,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xac, 0xcc, 0x4f, 0x0d, 0x4a, 0x84, 0xa5, 0xf8, 0x2a, 0xf8, 0x7b, 0x26, 0x9a, 0x50, 0x40, 0x8d, 0x28, 0x8f,
            0xfc, 0x5d, 0x2f, 0xbb, 0x2a, 0x20, 0x3c, 0x1a, 0x21, 0x0d, 0x1d, 0x5a, 0xb4, 0x98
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
      0x52,
      0xa0,
      0x37,
      0x3a,
      0xd6,
      0x61,
      0x25,
      0x15,
      0x2d,
      0x49,
      0xda,
      0x30,
      0xf8,
      0x9d,
      0xc7,
      0x40
    ] => Some((
      2171,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x34, 0x90, 0x54, 0x06, 0xa3, 0xf3, 0x2c, 0x41, 0xec, 0xbd, 0xec, 0x39, 0x22, 0xeb, 0x26, 0x85, 0x4a, 0x3e,
            0xe2, 0xf3, 0x98, 0xac, 0x01, 0xf1, 0xc8, 0x80, 0x3e, 0x7d, 0x89, 0x21, 0xda, 0x78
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
      0x02,
      0x54,
      0x5c,
      0xac,
      0xe1,
      0xf5,
      0x4b,
      0x0b,
      0x4f,
      0x94,
      0x85,
      0xf4,
      0xa4,
      0x8c,
      0x01,
      0x82
    ] => Some((
      2172,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd2, 0x6e, 0xa2, 0x51, 0x5b, 0x5f, 0x08, 0x1e, 0x88, 0x6d, 0x29, 0xfa, 0x4d, 0x57, 0x89, 0x0d, 0xcd, 0x82,
            0x48, 0x70, 0x50, 0x5f, 0x87, 0x2a, 0xdd, 0x7f, 0x96, 0x3f, 0x29, 0x6f, 0xac, 0xd8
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
      0x28,
      0x4b,
      0xe1,
      0x41,
      0x5f,
      0x75,
      0x38,
      0xe8,
      0x90,
      0x5d,
      0x2e,
      0xbe,
      0x0f,
      0x47,
      0x8d,
      0xe3
    ] => Some((
      2173,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8a, 0x9f, 0xee, 0x40, 0xe1, 0x78, 0x67, 0x40, 0xc3, 0xaa, 0x2c, 0x23, 0x85, 0xaa, 0x4e, 0x97, 0x03, 0x5b,
            0xa0, 0xf0, 0xea, 0x4e, 0xd3, 0x63, 0xee, 0xac, 0x4e, 0x70, 0x16, 0x3c, 0x30, 0x8d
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
      0xcd,
      0x53,
      0x47,
      0x87,
      0x1e,
      0x3e,
      0xdb,
      0x60,
      0x7a,
      0x6c,
      0x47,
      0x54,
      0x59,
      0xee,
      0x87,
      0x22
    ] => Some((
      2174,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7c, 0xa6, 0x07, 0x46, 0x79, 0x45, 0xee, 0x60, 0xf8, 0x18, 0x48, 0xbd, 0xa3, 0x9c, 0x52, 0x8e, 0x57, 0xc5,
            0xf4, 0xd3, 0xf7, 0x65, 0x2a, 0xb5, 0xf8, 0x05, 0xb3, 0xe0, 0x55, 0x38, 0xd2, 0xf1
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
      0x6a,
      0xcd,
      0xe3,
      0x12,
      0xf1,
      0x05,
      0x75,
      0xc6,
      0xc1,
      0x07,
      0x86,
      0xf0,
      0xb6,
      0xe8,
      0x82,
      0xbe
    ] => Some((
      2175,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xda, 0xa0, 0x4a, 0x5f, 0x9e, 0x43, 0x9a, 0x97, 0x88, 0x86, 0x2b, 0xf0, 0x65, 0x17, 0x9d, 0xd5, 0x01, 0xa3,
            0x82, 0x5d, 0x41, 0x75, 0x4b, 0xd8, 0x62, 0xc2, 0xa3, 0x35, 0xf6, 0xf2, 0x77, 0x3b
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
    2144 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::SceneWrapper::add_collider_plane_two_sided_076bd70669(
        receiver as *mut crate::native::common::component::bg_collision::SceneWrapper,
        context,
        (check(args, 0, 7, 64)?) as u64,
        (check(args, 1, 11, 8)?) as *mut crate::native::interop::framework::Vector3,
        (check(args, 2, 11, 8)?) as *mut crate::native::interop::framework::Vector3,
        (check(args, 3, 11, 8)?) as *mut crate::native::interop::framework::Vector3
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2145 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::SceneWrapper::add_collider_sphere_b52efc2856(
        receiver as *mut crate::native::common::component::bg_collision::SceneWrapper,
        context,
        (check(args, 0, 7, 64)?) as u64,
        (check(args, 1, 11, 8)?) as *mut crate::native::interop::framework::Vector3,
        (check(args, 2, 11, 8)?) as *mut crate::native::interop::framework::Vector3,
        (check(args, 3, 11, 8)?) as *mut crate::native::interop::framework::Vector3
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2146 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::SceneWrapper::add_collider_streamed_cd89716978(
        receiver as *mut crate::native::common::component::bg_collision::SceneWrapper,
        context,
        (check(args, 0, 7, 64)?) as u64,
        (check(args, 1, 11, 8)?) as *mut u8,
        (check_bool(args, 2)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2147 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::SceneWrapper::clear_2752bd9898(
        receiver as *mut crate::native::common::component::bg_collision::SceneWrapper,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2148 => {
      if args.len() != 6 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::SceneWrapper::execute_for_each_intersecting_82da705de9(
        receiver as *mut crate::native::common::component::bg_collision::SceneWrapper,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void,
        (check(args, 1, 7, 64)?) as u64,
        (check(args, 2, 11, 8)?) as *mut crate::native::common::component::bg_collision::RaycastMaterialFilter,
        (check(args, 3, 11, 8)?) as *mut crate::native::interop::framework::Vector3,
        (check(args, 4, 11, 8)?) as *mut crate::native::interop::framework::Vector3,
        f32::from_bits((check(args, 5, 9, 32)?) as u32)
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2149 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::SceneWrapper::find_containing_colliders_84dd94b08e(
        receiver as *mut crate::native::common::component::bg_collision::SceneWrapper,
        context,
        (check(args, 0, 11, 8)?)
          as *mut crate::native::common::component::bg_collision::scene_wrapper_members::ColliderList,
        (check(args, 1, 11, 8)?) as *mut crate::native::interop::framework::Vector3
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2150 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::SceneWrapper::find_containing_colliders_check_layer_f7b7225f44(
        receiver as *mut crate::native::common::component::bg_collision::SceneWrapper,
        context,
        (check(args, 0, 11, 8)?)
          as *mut crate::native::common::component::bg_collision::scene_wrapper_members::ColliderList,
        (check(args, 1, 7, 64)?) as u64,
        (check(args, 2, 11, 8)?) as *mut crate::native::interop::framework::Vector3
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2151 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::SceneWrapper::has_loading_colliders_a9dce6c5ab(
        receiver as *mut crate::native::common::component::bg_collision::SceneWrapper,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2152 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::SceneWrapper::raycast_cc5f7d43b0(
        receiver as *mut crate::native::common::component::bg_collision::SceneWrapper,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::component::bg_collision::RaycastHit,
        (check(args, 1, 7, 64)?) as u64,
        (check(args, 2, 11, 8)?) as *mut crate::native::common::component::bg_collision::RaycastParams
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2153 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::SceneWrapper::remove_collider_acc51c13db(
        receiver as *mut crate::native::common::component::bg_collision::SceneWrapper,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::component::bg_collision::Collider
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2154 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::SceneWrapper::set_streaming_sphere_1c0e58eddd(
        receiver as *mut crate::native::common::component::bg_collision::SceneWrapper,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32),
        f32::from_bits((check(args, 1, 9, 32)?) as u32),
        f32::from_bits((check(args, 2, 9, 32)?) as u32),
        f32::from_bits((check(args, 3, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2155 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::SceneWrapper::update_colliders_6cc923504f(
        receiver as *mut crate::native::common::component::bg_collision::SceneWrapper,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2156 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::environment::AllocatorInterface::dtor_6986368933(
        receiver as *mut crate::native::common::component::environment::AllocatorInterface,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2157 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::environment::AllocatorInterface::free_2061579472(
        receiver as *mut crate::native::common::component::environment::AllocatorInterface,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2158 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::environment::AllocatorInterface::mem_alloc_f4686caec3(
        receiver as *mut crate::native::common::component::environment::AllocatorInterface,
        context,
        (check(args, 0, 7, 64)?) as u64
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2159 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::environment::DebugInterface::dtor_8889d61f54(
        receiver as *mut crate::native::common::component::environment::DebugInterface,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2160 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::environment::ResourceInterface::dtor_9dcb27656a(
        receiver as *mut crate::native::common::component::environment::ResourceInterface,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2161 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::environment::resource_interface_members::ResourceHandleInterface::dtor_49acafb5ff(receiver as *mut crate::native::common::component::environment::resource_interface_members::ResourceHandleInterface, context, (check(args, 0, 1, 8)?) as u8).map(|result| value(VALUE_ADDRESS, result as u64)).map_err(status)
    }
    2162 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::environment::resource_interface_members::ResourceHandleInterface::get_data_cf83084307(receiver as *mut crate::native::common::component::environment::resource_interface_members::ResourceHandleInterface, context).map(|result| value(VALUE_ADDRESS, result as u64)).map_err(status)
    }
    2163 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::environment::resource_interface_members::ResourceHandleInterface::get_size_868fa73824(receiver as *mut crate::native::common::component::environment::resource_interface_members::ResourceHandleInterface, context).map(|result| value(5, result as u64)).map_err(status)
    }
    2164 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::environment::resource_interface_members::ResourceHandleInterface::is_load_fail_12f5d3f6a3(receiver as *mut crate::native::common::component::environment::resource_interface_members::ResourceHandleInterface, context).map(|result| result as u64).map_err(status).and_then(bool_result)
    }
    2165 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::environment::resource_interface_members::ResourceHandleInterface::is_load_succeed_f16b96e5b4(receiver as *mut crate::native::common::component::environment::resource_interface_members::ResourceHandleInterface, context).map(|result| result as u64).map_err(status).and_then(bool_result)
    }
    2166 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::excel::ExcelResourceListener::dtor_137a517170(
        receiver as *mut crate::native::common::component::excel::ExcelResourceListener,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2167 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::excel::ExcelResourceListener::on_resource_load_29ef8b8429(
        receiver as *mut crate::native::common::component::excel::ExcelResourceListener,
        context,
        (check(args, 0, 11, 8)?) as isize
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2168 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::excel::ExcelSheet::add_waiter_c06a808c64(
        receiver as *mut crate::native::common::component::excel::ExcelSheet,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::component::excel::ExcelSheetWaiter
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2169 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::excel::ExcelSheet::get_allocated_row_count_e34373e3df(
        receiver as *mut crate::native::common::component::excel::ExcelSheet,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    2170 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::excel::ExcelSheet::get_row_by_descriptor_8d70b6c679(
        receiver as *mut crate::native::common::component::excel::ExcelSheet,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::excel::ExcelRowDescriptor,
        (check(args, 1, 11, 8)?) as *mut u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2171 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::excel::ExcelSheet::get_row_by_id_52a0373ad6(
        receiver as *mut crate::native::common::component::excel::ExcelSheet,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2172 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::excel::ExcelSheet::get_row_by_index_02545cace1(
        receiver as *mut crate::native::common::component::excel::ExcelSheet,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::excel::ExcelRowDescriptor
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2173 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::excel::ExcelSheet::get_sub_row_by_descriptor_284be1415f(
        receiver as *mut crate::native::common::component::excel::ExcelSheet,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::excel::ExcelRowDescriptor,
        (check(args, 1, 11, 8)?) as *mut u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2174 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::excel::ExcelSheet::remove_waiter_cd5347871e(
        receiver as *mut crate::native::common::component::excel::ExcelSheet,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::component::excel::ExcelSheetWaiter
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2175 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::excel::ExcelSheetWaiter::dtor_6acde312f1(
        receiver as *mut crate::native::common::component::excel::ExcelSheetWaiter,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
