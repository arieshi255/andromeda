use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xaf,
      0x4e,
      0x5b,
      0xf1,
      0xa2,
      0x1c,
      0x33,
      0x46,
      0xa6,
      0x51,
      0xa9,
      0x6d,
      0x15,
      0xfb,
      0x3a,
      0xac
    ] => Some((
      2176,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd0, 0x67, 0xbe, 0x8a, 0x64, 0xd8, 0xaa, 0x67, 0xa1, 0xd3, 0xa4, 0x3b, 0xff, 0xca, 0x4c, 0x1d, 0x5a, 0x8f,
            0xa0, 0x17, 0x33, 0x70, 0x10, 0xa3, 0x2a, 0x46, 0xcc, 0x6e, 0xae, 0xb2, 0x66, 0xb2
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
      0xf8,
      0x04,
      0x4f,
      0x54,
      0x7e,
      0x51,
      0x5e,
      0x5f,
      0x65,
      0x19,
      0x79,
      0x3f,
      0xca,
      0x8f,
      0xfc,
      0x76
    ] => Some((
      2177,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfc, 0x9b, 0xca, 0xdc, 0xa9, 0x5f, 0x70, 0x6a, 0x18, 0x0a, 0xdc, 0xe6, 0xff, 0x8d, 0x25, 0x1e, 0x51, 0xd0,
            0x90, 0xe4, 0xb4, 0x90, 0xb9, 0xc7, 0x59, 0xf9, 0xa6, 0xb7, 0x6e, 0x02, 0xd3, 0xa3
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
      0x99,
      0xff,
      0xd7,
      0x96,
      0xce,
      0x01,
      0xf4,
      0x30,
      0x2f,
      0xa2,
      0x30,
      0x5f,
      0xfe,
      0x9b,
      0xf8,
      0xdd
    ] => Some((
      2178,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5f, 0x7c, 0x39, 0x9d, 0x08, 0x96, 0x01, 0x74, 0x14, 0xe8, 0x22, 0x2d, 0xfa, 0x57, 0x85, 0xc6, 0x83, 0x75,
            0x69, 0x61, 0xf4, 0x66, 0xff, 0x4d, 0x74, 0x37, 0x06, 0xcc, 0xe4, 0x5d, 0x65, 0xf8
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
      0xff,
      0xed,
      0x31,
      0xec,
      0x58,
      0x8d,
      0x70,
      0x56,
      0x11,
      0x4b,
      0x9a,
      0x3f,
      0x85,
      0x86,
      0xc4,
      0x5c
    ] => Some((
      2179,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x87, 0x44, 0x23, 0x65, 0x1d, 0xb6, 0x58, 0x61, 0x72, 0xcf, 0x38, 0xcd, 0xe4, 0x17, 0xc2, 0x08, 0x3c, 0xf4,
            0xe7, 0x1a, 0xf4, 0x6e, 0xc0, 0xc8, 0xf4, 0x34, 0x52, 0x7c, 0xdb, 0x5b, 0xce, 0xfd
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
      0xfa,
      0xb3,
      0x7a,
      0x9e,
      0xe3,
      0x42,
      0x3c,
      0x51,
      0x09,
      0x52,
      0x97,
      0xa0,
      0x17,
      0x43,
      0x7f,
      0xd1
    ] => Some((
      2180,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7d, 0x63, 0x54, 0x6c, 0x92, 0x46, 0xff, 0x50, 0x62, 0xa2, 0x68, 0x0b, 0xc3, 0xa6, 0x43, 0xa2, 0x04, 0xde,
            0x30, 0x6d, 0x8d, 0xa0, 0xb7, 0x48, 0x41, 0x76, 0xb2, 0xbf, 0x08, 0x6c, 0x0f, 0x70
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
      0x1b,
      0x10,
      0xb7,
      0xac,
      0xc8,
      0x82,
      0xc2,
      0xcd,
      0x0c,
      0x40,
      0xae,
      0x44,
      0xba,
      0xe9,
      0xb1,
      0xed
    ] => Some((
      2181,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd1, 0xba, 0x1e, 0x0c, 0xbb, 0xa8, 0x99, 0xc5, 0x2a, 0x2f, 0xeb, 0xe7, 0x41, 0x42, 0x61, 0x5f, 0x31, 0x15,
            0x18, 0x88, 0xcf, 0x29, 0xa2, 0x91, 0x3f, 0xb4, 0x92, 0xa2, 0xe9, 0x94, 0xb4, 0x54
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
      0x44,
      0x85,
      0x7b,
      0x48,
      0x41,
      0xb2,
      0x85,
      0x7e,
      0x48,
      0xd5,
      0x23,
      0x94,
      0x6f,
      0xce,
      0x0c,
      0xf2
    ] => Some((
      2182,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x42, 0x38, 0x0e, 0xb7, 0x36, 0xd3, 0x76, 0x78, 0x3b, 0x71, 0xf1, 0x74, 0x3c, 0x51, 0x9b, 0x3a, 0x5f, 0x5d,
            0x4a, 0x4a, 0x0b, 0x27, 0x76, 0x25, 0xc9, 0xba, 0xc8, 0x46, 0xc7, 0xda, 0xe4, 0x46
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
      0xb4,
      0xc7,
      0x7b,
      0x00,
      0x9b,
      0xe0,
      0x03,
      0x42,
      0x61,
      0xbc,
      0x55,
      0x9f,
      0x78,
      0x5b,
      0x93,
      0x0f
    ] => Some((
      2183,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x82, 0x80, 0x72, 0x52, 0x18, 0x4b, 0x9b, 0x27, 0x50, 0x8f, 0x2e, 0x70, 0xf4, 0x9d, 0xd1, 0xac, 0xc2, 0x1b,
            0x62, 0xf4, 0xb7, 0xfd, 0x9b, 0xf5, 0x92, 0x07, 0x2d, 0x36, 0x10, 0x7c, 0xd5, 0x7f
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
      0x57,
      0x86,
      0x4f,
      0xc4,
      0x09,
      0x02,
      0x67,
      0x4b,
      0xcb,
      0xcd,
      0xdc,
      0x8c,
      0x62,
      0xb2,
      0xcf,
      0xe5
    ] => Some((
      2184,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x88, 0x5c, 0x5d, 0x54, 0xb3, 0xd4, 0xc9, 0x1d, 0x3b, 0x06, 0x14, 0x39, 0xcd, 0x96, 0x76, 0xfe, 0xf8, 0x26,
            0xfd, 0x07, 0xe9, 0xe5, 0x51, 0x35, 0x11, 0xef, 0xd2, 0x86, 0x72, 0xe5, 0x7a, 0x02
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
      0xde,
      0x5b,
      0x79,
      0xa4,
      0x34,
      0x38,
      0x69,
      0x9e,
      0x1b,
      0x59,
      0xa2,
      0xd3,
      0x8d,
      0x6c,
      0xbd,
      0x2d
    ] => Some((
      2185,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x25, 0x2d, 0xe8, 0x0e, 0xdd, 0xe6, 0x85, 0x31, 0xbb, 0x41, 0x37, 0xdf, 0xa2, 0x15, 0xca, 0x6e, 0x5d, 0xe0,
            0xb4, 0x77, 0x3c, 0xe9, 0xd9, 0xc7, 0x75, 0x5d, 0x34, 0x12, 0x16, 0x87, 0x98, 0x83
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
      0xe4,
      0x83,
      0x06,
      0xf4,
      0x4b,
      0x25,
      0x6a,
      0x87,
      0x56,
      0xf4,
      0xad,
      0x82,
      0x2d,
      0x5c,
      0xc8,
      0x10
    ] => Some((
      2186,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x98, 0xa2, 0x5c, 0xad, 0x14, 0xba, 0x58, 0x9c, 0xb6, 0xd9, 0x52, 0xa3, 0xfc, 0x03, 0xd4, 0xa6, 0x83, 0x12,
            0xd3, 0x28, 0x59, 0x09, 0xb9, 0x7f, 0xb3, 0xf4, 0xa7, 0x03, 0x26, 0x19, 0xdd, 0x10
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
      0x38,
      0x58,
      0x02,
      0x9a,
      0xa8,
      0x17,
      0xba,
      0x46,
      0x4d,
      0xaa,
      0x12,
      0x45,
      0x0b,
      0x4b,
      0x8c,
      0x31
    ] => Some((
      2187,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb4, 0x50, 0xbe, 0x76, 0xb8, 0x33, 0x9c, 0x2f, 0x8d, 0xfc, 0x89, 0xc5, 0xca, 0x1c, 0xf1, 0x6b, 0xd5, 0x7e,
            0x79, 0x8a, 0xb2, 0x97, 0x91, 0x88, 0x69, 0x1b, 0xa2, 0xee, 0x45, 0xbf, 0xb4, 0x04
          ]
        },
        argument_count: 1,
        result_kind: 9,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x2a,
      0x0b,
      0x44,
      0x37,
      0x6c,
      0x50,
      0x09,
      0x9a,
      0x3b,
      0xe3,
      0x82,
      0x95,
      0x86,
      0x2c,
      0xf8,
      0xdf
    ] => Some((
      2188,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x13, 0x0b, 0x2d, 0x61, 0x7d, 0x23, 0xa3, 0x57, 0x56, 0xb4, 0xb8, 0x9c, 0xed, 0xcf, 0xf4, 0xaa, 0x34, 0x15,
            0xd5, 0xd6, 0xbe, 0xe4, 0xe6, 0xe1, 0x35, 0x90, 0x69, 0xe4, 0xd2, 0x7d, 0xd8, 0x1f
          ]
        },
        argument_count: 1,
        result_kind: 9,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xd9,
      0x83,
      0x4c,
      0x4d,
      0x74,
      0xb5,
      0x95,
      0xf8,
      0x54,
      0xf0,
      0x87,
      0x08,
      0x85,
      0x63,
      0xe3,
      0x4f
    ] => Some((
      2189,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2d, 0x1a, 0xcd, 0x1c, 0x19, 0xe7, 0x04, 0x57, 0x82, 0x49, 0x3f, 0xe8, 0x43, 0xdd, 0xdc, 0xaa, 0x2e, 0x80,
            0x35, 0x41, 0xbc, 0x76, 0x85, 0x67, 0x69, 0x9b, 0x7c, 0x49, 0xf5, 0xb6, 0x50, 0x07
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
      0x77,
      0xc5,
      0x98,
      0xe1,
      0xb3,
      0xc0,
      0x00,
      0x52,
      0xcd,
      0xf8,
      0xfb,
      0x0a,
      0x30,
      0xc1,
      0xdd,
      0xdb
    ] => Some((
      2190,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xec, 0x31, 0xbf, 0xf0, 0xe2, 0xc2, 0xfc, 0x51, 0xaf, 0xb2, 0x04, 0x69, 0xb5, 0x6a, 0x9e, 0x08, 0xb3, 0x26,
            0x0a, 0xec, 0x96, 0xbc, 0xb3, 0x48, 0xf2, 0x0e, 0x06, 0x4b, 0xc7, 0xb2, 0xb5, 0xa0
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
      0xbd,
      0xec,
      0x7b,
      0xea,
      0x75,
      0x69,
      0x17,
      0xf0,
      0xdd,
      0x96,
      0xf6,
      0xa7,
      0x50,
      0xf1,
      0x55,
      0x2c
    ] => Some((
      2191,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc9, 0x56, 0x6c, 0x33, 0xbf, 0xf6, 0x0d, 0xc5, 0x8e, 0x5e, 0x4d, 0x5d, 0xfb, 0xe5, 0xd7, 0xae, 0x18, 0x9e,
            0x81, 0x66, 0x15, 0xfe, 0xbb, 0x07, 0x88, 0xed, 0x80, 0xb8, 0x55, 0x60, 0xbe, 0x9b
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
      0x0e,
      0x4b,
      0x61,
      0x58,
      0x99,
      0x14,
      0x1f,
      0x41,
      0xb2,
      0x93,
      0xc8,
      0x47,
      0x49,
      0x09,
      0x7e
    ] => Some((
      2192,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x34, 0x29, 0x02, 0x59, 0x66, 0x58, 0xea, 0x0c, 0x38, 0x55, 0xd9, 0x5d, 0x6c, 0xcd, 0xba, 0x69, 0x4f, 0x33,
            0xb2, 0x57, 0xd7, 0x87, 0x64, 0xb9, 0x9c, 0x8c, 0x24, 0x79, 0x3b, 0xfe, 0xf1, 0x58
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
      0x0f,
      0x48,
      0x88,
      0x1e,
      0x07,
      0x65,
      0xa1,
      0xc2,
      0x08,
      0x7e,
      0x13,
      0x67,
      0x25,
      0x71,
      0x33,
      0xac
    ] => Some((
      2193,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x63, 0x2a, 0xad, 0x8a, 0x56, 0x4c, 0xd5, 0x32, 0x9e, 0xda, 0x02, 0x0f, 0x16, 0x90, 0x47, 0x21, 0x09, 0x14,
            0xfd, 0x5b, 0xca, 0x81, 0x5a, 0x05, 0x2e, 0x04, 0xf4, 0xc7, 0x9c, 0x5a, 0x32, 0x1d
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
      0x27,
      0x61,
      0x4a,
      0x49,
      0xeb,
      0x2c,
      0x7f,
      0x74,
      0x3f,
      0xf8,
      0xb7,
      0x12,
      0x8e,
      0x07,
      0xdf,
      0x24
    ] => Some((
      2194,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x31, 0xb7, 0x31, 0x93, 0xbc, 0x39, 0x9f, 0x2e, 0x0a, 0x33, 0x55, 0x8c, 0xc1, 0x83, 0x61, 0x43, 0xd0, 0x3e,
            0x55, 0x4d, 0x3d, 0xf0, 0x2e, 0x1b, 0x98, 0xb9, 0xb2, 0x1d, 0x8c, 0x8f, 0xed, 0xed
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
      0xf9,
      0x7f,
      0xcf,
      0xce,
      0xd0,
      0x08,
      0x4a,
      0xcb,
      0xe8,
      0x3f,
      0x70,
      0x53,
      0x7d,
      0x8e,
      0xb4,
      0xb6
    ] => Some((
      2195,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xee, 0xb3, 0xf9, 0x79, 0xa8, 0x78, 0xd1, 0xf7, 0x16, 0xe9, 0xe0, 0xcc, 0x11, 0x92, 0x72, 0xe6, 0xb1, 0x04,
            0xc0, 0x33, 0x36, 0xc6, 0x1c, 0x85, 0x1e, 0x03, 0x51, 0xa4, 0xc1, 0x23, 0xc0, 0x39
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
      0x21,
      0xab,
      0x73,
      0x7e,
      0xe2,
      0x21,
      0x5b,
      0xfa,
      0xa2,
      0x65,
      0x8a,
      0x23,
      0xba,
      0x8f,
      0xd7,
      0x32
    ] => Some((
      2196,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd9, 0x64, 0x37, 0xf4, 0xc7, 0x33, 0xc6, 0x14, 0xaa, 0xb4, 0x8e, 0xce, 0xe8, 0x22, 0x6a, 0x0d, 0xb3, 0x3d,
            0xa0, 0xb7, 0xf9, 0xd9, 0xd9, 0x58, 0x76, 0x33, 0x9b, 0xc4, 0x05, 0x81, 0x9a, 0x76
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
      0xfc,
      0x1d,
      0x06,
      0xde,
      0xb6,
      0x75,
      0xea,
      0x90,
      0x9f,
      0x44,
      0x20,
      0x44,
      0xf1,
      0xe8,
      0xf5,
      0xba
    ] => Some((
      2197,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6e, 0xe0, 0x47, 0x4a, 0xa7, 0x92, 0xc7, 0xe4, 0xc7, 0xc5, 0x1a, 0xda, 0x8a, 0xc0, 0x92, 0x87, 0x4f, 0x33,
            0xe6, 0xf9, 0x82, 0x3f, 0x84, 0x5f, 0x35, 0xa8, 0xa4, 0x78, 0xb7, 0x61, 0x2d, 0xc0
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
      0xad,
      0x5b,
      0xb4,
      0xbe,
      0xc9,
      0xdd,
      0x12,
      0xda,
      0x58,
      0x8c,
      0xfb,
      0xea,
      0x45,
      0x00,
      0x52,
      0x32
    ] => Some((
      2198,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x44, 0xff, 0x9d, 0x57, 0xfc, 0x85, 0xba, 0x0d, 0xb8, 0x95, 0x3d, 0x74, 0x40, 0x50, 0x72, 0xa6, 0x0e, 0x8b,
            0x59, 0x0f, 0x55, 0x18, 0x4c, 0x7f, 0x0a, 0x17, 0x54, 0x21, 0xf2, 0x05, 0x12, 0x50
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
      0xf9,
      0xae,
      0x72,
      0x6c,
      0x70,
      0x8f,
      0x08,
      0xcb,
      0x30,
      0x76,
      0x8f,
      0xdb,
      0x71,
      0xca,
      0xe3,
      0x74
    ] => Some((
      2199,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x94, 0x7f, 0x13, 0xb6, 0x30, 0x4c, 0xba, 0x10, 0xc3, 0x33, 0x18, 0xbc, 0x19, 0xf9, 0x57, 0x7c, 0x00, 0x4c,
            0x42, 0x80, 0x61, 0x4f, 0xda, 0x48, 0xb2, 0xbf, 0xb0, 0x02, 0x14, 0xe9, 0xc8, 0xb8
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
      0xaf,
      0x45,
      0xa2,
      0x4a,
      0xb3,
      0x02,
      0x35,
      0xd6,
      0x6a,
      0x80,
      0xc8,
      0x0e,
      0xe9,
      0xa6,
      0xfe,
      0xc9
    ] => Some((
      2200,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x31, 0x5e, 0x7b, 0xcc, 0x48, 0x6d, 0x41, 0x09, 0xa5, 0x38, 0x38, 0x8a, 0x12, 0x84, 0x78, 0x09, 0x7a, 0x56,
            0xae, 0xbd, 0x4a, 0x5b, 0xd2, 0x9e, 0xe9, 0xff, 0xf3, 0x18, 0xb4, 0xab, 0x9e, 0x65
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
      0x8d,
      0x85,
      0xd0,
      0x2b,
      0x44,
      0x8c,
      0x52,
      0x73,
      0x1c,
      0xfd,
      0xf8,
      0x04,
      0x79,
      0x5c,
      0xee,
      0x65
    ] => Some((
      2201,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe6, 0xad, 0x78, 0x8e, 0x89, 0xcf, 0x24, 0x45, 0x39, 0x9d, 0x7b, 0x9c, 0x88, 0x98, 0x92, 0x16, 0x1a, 0xb3,
            0x97, 0xa6, 0x6d, 0xd6, 0xdf, 0x40, 0xce, 0x24, 0xc6, 0xbf, 0x80, 0x0c, 0xa9, 0xb6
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
      0x56,
      0xf3,
      0x49,
      0xdc,
      0xc3,
      0xc6,
      0x89,
      0x13,
      0x89,
      0xd3,
      0xbc,
      0xb5,
      0xc9,
      0x3a,
      0x61,
      0x1a
    ] => Some((
      2202,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x94, 0x05, 0x77, 0x2b, 0x18, 0x67, 0x67, 0x29, 0xd7, 0x9c, 0xbc, 0x17, 0x5d, 0x12, 0x92, 0x36, 0x60, 0x0a,
            0x56, 0xb7, 0xe6, 0xcd, 0x2c, 0xa0, 0x6c, 0x52, 0x47, 0x28, 0x81, 0x75, 0x33, 0x7c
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
      0xaf,
      0x4c,
      0xc9,
      0x90,
      0x8f,
      0x01,
      0x17,
      0x80,
      0x78,
      0x48,
      0xaf,
      0x9c,
      0xd5,
      0x84,
      0x22,
      0xfc
    ] => Some((
      2203,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe7, 0x73, 0x4a, 0x34, 0x2e, 0x57, 0x20, 0xbc, 0x08, 0x03, 0xb5, 0x8e, 0xb2, 0x6d, 0x07, 0xd5, 0x8e, 0xfe,
            0x8c, 0x87, 0x88, 0xbf, 0x02, 0x08, 0xc0, 0x82, 0x3c, 0x73, 0x3f, 0x5a, 0x21, 0x64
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
      0x3e,
      0x96,
      0x20,
      0xc3,
      0xde,
      0x74,
      0x77,
      0x29,
      0xd8,
      0xa8,
      0x48,
      0x00,
      0x6d,
      0x79,
      0xc3,
      0x83
    ] => Some((
      2204,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x02, 0xd1, 0x33, 0xac, 0x9c, 0xec, 0xae, 0xab, 0xbd, 0x30, 0x61, 0x50, 0x35, 0xaa, 0x1b, 0xb1, 0xf7, 0x34,
            0x12, 0x8b, 0x39, 0x21, 0x05, 0x5e, 0xa6, 0x89, 0x58, 0xa2, 0x64, 0xe0, 0x4f, 0xd9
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
      0xeb,
      0xc1,
      0x7f,
      0xc5,
      0x60,
      0xab,
      0x58,
      0x76,
      0x34,
      0x13,
      0x74,
      0xca,
      0xe1,
      0xa3,
      0xba,
      0xc9
    ] => Some((
      2205,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x24, 0x50, 0x3e, 0x92, 0x6a, 0x9c, 0x13, 0x04, 0xc4, 0xb8, 0x8b, 0x0b, 0x43, 0x0f, 0x17, 0xaa, 0x9a, 0xd1,
            0xa1, 0x5c, 0xb7, 0xbc, 0xca, 0x79, 0xda, 0xf9, 0x7b, 0x2d, 0xe6, 0x85, 0xdb, 0xfb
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
      0x7a,
      0x63,
      0x8a,
      0xd3,
      0x6b,
      0x5b,
      0x70,
      0x5e,
      0x63,
      0xfc,
      0xf1,
      0xce,
      0xf2,
      0x1b,
      0x79,
      0xdf
    ] => Some((
      2206,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x19, 0x39, 0xe4, 0xe0, 0x74, 0x75, 0x37, 0xd4, 0x63, 0xaa, 0xda, 0x90, 0xf3, 0x55, 0xb3, 0x99, 0xc8, 0x3c,
            0x38, 0x63, 0xf6, 0x1e, 0xc6, 0x43, 0x4f, 0x7b, 0x07, 0xdd, 0x6a, 0xad, 0x5f, 0x6b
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
      0x73,
      0x0b,
      0xd4,
      0x1b,
      0x3c,
      0xbc,
      0x0c,
      0xaa,
      0x0f,
      0x44,
      0x90,
      0xdf,
      0x61,
      0xbe,
      0x93,
      0x06
    ] => Some((
      2207,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xee, 0x36, 0x61, 0x7a, 0x85, 0x5f, 0x78, 0xbe, 0xa5, 0xaf, 0xe8, 0x48, 0xe0, 0xc8, 0xd1, 0x5c, 0x84, 0xb9,
            0x2a, 0x27, 0x3c, 0x52, 0x7f, 0x20, 0x74, 0xa4, 0xaf, 0x20, 0xc8, 0xdc, 0xbf, 0x94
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
    2176 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::excel::ExcelSheetWaiter::enqueue_row_lookup_af4e5bf1a2(
        receiver as *mut crate::native::common::component::excel::ExcelSheetWaiter,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2177 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::excel::ExcelSheetWaiter::prepare_f8044f547e(
        receiver as *mut crate::native::common::component::excel::ExcelSheetWaiter,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2178 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::excel::ExcelSheetWaiter::reset_99ffd796ce(
        receiver as *mut crate::native::common::component::excel::ExcelSheetWaiter,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2179 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::excel::ExcelSheetWaiter::set_row_descriptor_ffed31ec58(
        receiver as *mut crate::native::common::component::excel::ExcelSheetWaiter,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::excel::ExcelRowDescriptor
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2180 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::excel::ExcelSheetWaiter::set_sheet_index_fab37a9ee3(
        receiver as *mut crate::native::common::component::excel::ExcelSheetWaiter,
        context,
        (check(args, 0, 8, 64)?) as i64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2181 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::excel::LinkList_ee793e6c::dtor_1b10b7acc8(
        receiver as *mut crate::native::common::component::excel::LinkList_ee793e6c,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2182 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::configuration::ConfigBase::get_config_option_44857b4841(
        receiver as *mut crate::native::common::configuration::ConfigBase,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2183 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::lua::LuaThread::resume_with_bool_b4c77b009b(
        receiver as *mut crate::native::common::lua::LuaThread,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    2184 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::math::QuantizedTransform::dequantize_57864fc409(
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::math::QuantizedTransform,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::graphics::Transform
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2185 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::math::QuantizedTransform::dequantize_rotation_de5b79a434(
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::math::QuantizedTransform,
        (check(args, 1, 11, 8)?) as *mut crate::native::common::math::Quaternion
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2186 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::math::QuantizedTransform::quantize_e48306f44b(
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::math::QuantizedTransform,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::graphics::Transform
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2187 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::math::QuantizedValue::dequantize_angle_value_3858029aa8(
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    2188 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::math::QuantizedValue::dequantize_position_value_2a0b44376c(
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    2189 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::completion::CategoryData::ctor_d9834c4d74(
        receiver as *mut crate::native::component::completion::CategoryData,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2190 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::completion::CategoryData::sort_entries_77c598e1b3(
        receiver as *mut crate::native::component::completion::CategoryData,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2191 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::completion::CompletionModule::clear_completion_data_bdec7bea75(
        receiver as *mut crate::native::component::completion::CompletionModule,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2192 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::completion::CompletionModule::get_selection_0c0e4b6158(
        receiver as *mut crate::native::component::completion::CompletionModule,
        context,
        (check(args, 0, 11, 8)?)
          as *mut crate::native::component::completion::category_data_members::CompletionDataStruct,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 3, 11, 8)?) as *mut crate::native::client::system::string::Utf8String
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    2193 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::completion::CompletionModule::update_0f48881e07(
        receiver as *mut crate::native::component::completion::CompletionModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 2, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 3, 11, 8)?) as isize
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2194 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::excel::ExcelModuleInterface::get_language_27614a49eb(
        receiver as *mut crate::native::component::excel::ExcelModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2195 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::excel::ExcelPage::contains_row_id_f97fcfced0(
        receiver as *mut crate::native::component::excel::ExcelPage,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::excel::ExcelRowDescriptor
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2196 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::excel::ExcelRow::get_column_ptr_21ab737ee2(
        receiver as *mut crate::native::component::excel::ExcelRow,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2197 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::excel::ExcelRow::is_column_rsv_fc1d06deb6(
        receiver as *mut crate::native::component::excel::ExcelRow,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2198 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::excel::ExcelRow::resolve_string_column_indirection_ad5bb4bec9(
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2199 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::excel::ExcelRowDescriptor::assign_individual_f9ae726c70(
        receiver as *mut crate::native::component::excel::ExcelRowDescriptor,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut i16,
        (check(args, 2, 4, 16)?) as i16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2200 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::excel::IExcelPageRowResolver::clear_af45a24ab3(
        receiver as *mut crate::native::component::excel::IExcelPageRowResolver,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2201 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::excel::IExcelPageRowResolver::dtor_8d85d02b44(
        receiver as *mut crate::native::component::excel::IExcelPageRowResolver,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2202 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::excel::IExcelPageRowResolver::get_allocated_row_count_56f349dcc3(
        receiver as *mut crate::native::component::excel::IExcelPageRowResolver,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    2203 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::excel::IExcelPageRowResolver::get_row_by_descriptor_af4cc9908f(
        receiver as *mut crate::native::component::excel::IExcelPageRowResolver,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::excel::ExcelRowDescriptor
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2204 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::excel::IExcelPageRowResolver::get_row_by_index_3e9620c3de(
        receiver as *mut crate::native::component::excel::IExcelPageRowResolver,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::excel::ExcelRowDescriptor
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2205 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::excel::IExcelPageRowResolver::set_desired_capacity_ebc17fc560(
        receiver as *mut crate::native::component::excel::IExcelPageRowResolver,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2206 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::excel::IExcelPageRowResolver::store_row_7a638ad36b(
        receiver as *mut crate::native::component::excel::IExcelPageRowResolver,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::excel::ExcelRowDescriptor,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::excel::ExcelRow
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2207 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::excel::IExcelRowWrapper::dec_ref_730bd41b3c(
        receiver as *mut crate::native::component::excel::IExcelRowWrapper,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
