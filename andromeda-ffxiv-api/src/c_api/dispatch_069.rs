use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x56,
      0xfe,
      0xf9,
      0xe9,
      0x6a,
      0x49,
      0x55,
      0x7e,
      0x3f,
      0x4a,
      0x3e,
      0x28,
      0x39,
      0xc2,
      0x98,
      0x35
    ] => Some((
      2208,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfe, 0x2e, 0x36, 0x2d, 0x74, 0x52, 0x35, 0x7a, 0xab, 0xa9, 0x75, 0x62, 0x86, 0x9c, 0x1b, 0x09, 0x69, 0xbe,
            0x42, 0x86, 0x92, 0xc9, 0x86, 0xd9, 0x98, 0xda, 0xca, 0x41, 0x9f, 0x22, 0xfa, 0xda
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
      0x9a,
      0xff,
      0x65,
      0x00,
      0x8e,
      0x9c,
      0x93,
      0xac,
      0x68,
      0x42,
      0xa0,
      0xee,
      0x35,
      0xb4,
      0x32,
      0x4e
    ] => Some((
      2209,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa2, 0x6e, 0xa8, 0x45, 0xfa, 0x12, 0xbc, 0x02, 0x23, 0xd5, 0x01, 0x47, 0xae, 0x56, 0xa8, 0xe4, 0xb4, 0x27,
            0x44, 0x4d, 0x7f, 0x8e, 0x34, 0x53, 0x79, 0xa8, 0xc9, 0xc4, 0x6a, 0xb1, 0x3e, 0x47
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
      0x03,
      0x6e,
      0xd4,
      0x33,
      0x26,
      0x8a,
      0x25,
      0x00,
      0x59,
      0x6b,
      0x01,
      0x5a,
      0x19,
      0xa2,
      0xf4,
      0x8b
    ] => Some((
      2210,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xae, 0x25, 0x02, 0x3e, 0xa0, 0x32, 0xdc, 0x89, 0x8a, 0x7e, 0xba, 0xf1, 0xd1, 0xa2, 0x32, 0xec, 0xad, 0x96,
            0xc5, 0x73, 0xa4, 0x77, 0x4c, 0xf3, 0x39, 0x0c, 0x77, 0x9e, 0x61, 0xdd, 0xaa, 0xf0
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
      0xc7,
      0x3d,
      0x99,
      0x05,
      0xaf,
      0x34,
      0xad,
      0x5b,
      0x21,
      0x86,
      0x9d,
      0x5b,
      0x7c,
      0x38,
      0xc6,
      0x33
    ] => Some((
      2211,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3d, 0xf0, 0xe9, 0xbb, 0x15, 0x48, 0x85, 0x27, 0x4e, 0x9d, 0x13, 0x1a, 0xa7, 0x98, 0x3a, 0xde, 0x4f, 0xbd,
            0xe8, 0x01, 0xef, 0x9f, 0x66, 0xa4, 0x4f, 0x29, 0xa9, 0xdb, 0x4d, 0x84, 0x02, 0xc5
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
      0xa8,
      0x84,
      0x62,
      0x3c,
      0x8f,
      0x2a,
      0xb2,
      0xcf,
      0x0c,
      0x13,
      0xf1,
      0x10,
      0x65,
      0x78,
      0x22,
      0x14
    ] => Some((
      2212,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2d, 0x8e, 0xb7, 0x42, 0x32, 0xd7, 0x62, 0x4c, 0x92, 0xd0, 0xf2, 0x2e, 0xf4, 0xae, 0xc5, 0x77, 0x71, 0x07,
            0xdb, 0xa5, 0x70, 0xd3, 0xec, 0x73, 0x71, 0x44, 0xda, 0xa4, 0x29, 0x5c, 0x52, 0xe0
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
      0xc7,
      0x3b,
      0x26,
      0x88,
      0x7e,
      0x77,
      0xd9,
      0x1a,
      0x37,
      0x9d,
      0x26,
      0xf5,
      0x92,
      0x39,
      0x8e,
      0x24
    ] => Some((
      2213,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x58, 0x1e, 0x20, 0xed, 0x77, 0x0f, 0xba, 0x30, 0x23, 0xfa, 0xa9, 0xd9, 0xdd, 0xde, 0xbf, 0x60, 0x1a, 0xcf,
            0x75, 0xe6, 0x77, 0x99, 0x17, 0x9a, 0x53, 0x94, 0x66, 0x7d, 0x13, 0x77, 0xc4, 0x2e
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
      0xe5,
      0xb0,
      0x95,
      0x9b,
      0x9e,
      0x12,
      0x41,
      0xac,
      0xb7,
      0x6f,
      0xb4,
      0xab,
      0x65,
      0xa8,
      0x68,
      0x42
    ] => Some((
      2214,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x33, 0x48, 0xff, 0xe5, 0xe3, 0x05, 0x9b, 0x75, 0x04, 0xc4, 0x90, 0x4e, 0x8a, 0x60, 0xeb, 0xec, 0x5f, 0x5b,
            0x3c, 0xf8, 0x14, 0x2f, 0x3b, 0x05, 0xf8, 0xe0, 0x61, 0xea, 0x1d, 0x89, 0x9e, 0x4d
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
      0x27,
      0xbf,
      0x5b,
      0x5b,
      0x93,
      0x72,
      0x7e,
      0x62,
      0xd1,
      0x9c,
      0x00,
      0x93,
      0xb1,
      0x16,
      0xdc,
      0xaa
    ] => Some((
      2215,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x50, 0x24, 0xdc, 0x02, 0xfc, 0xd6, 0xf1, 0xa6, 0xfc, 0x2e, 0x2c, 0x3a, 0xf1, 0x38, 0x9c, 0xa2, 0xa0, 0xc8,
            0xdd, 0x60, 0x3c, 0xb3, 0xe9, 0xfb, 0x5f, 0x9f, 0xfe, 0x45, 0x76, 0x69, 0xbf, 0xbf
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
      0x34,
      0xee,
      0xcf,
      0x3e,
      0xa1,
      0x3c,
      0xba,
      0x9d,
      0x75,
      0x1e,
      0x8d,
      0x1e,
      0x4f,
      0x24,
      0x3f,
      0x96
    ] => Some((
      2216,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x79, 0x58, 0xd9, 0x99, 0xaf, 0x90, 0xe1, 0xa1, 0x9c, 0x48, 0x67, 0x6c, 0xd5, 0xce, 0xca, 0x47, 0x8e, 0x7a,
            0x5f, 0xfd, 0xe1, 0xe4, 0xa5, 0x9f, 0x90, 0x01, 0x5b, 0x6e, 0x84, 0x56, 0x93, 0x80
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
      0xa9,
      0x3e,
      0xef,
      0x02,
      0x53,
      0x77,
      0x27,
      0x0f,
      0x9f,
      0x95,
      0xb7,
      0x93,
      0xdf,
      0x8d,
      0x56,
      0xa6
    ] => Some((
      2217,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x52, 0x1b, 0x4d, 0xe8, 0x25, 0xf6, 0xbb, 0xd7, 0xd4, 0x76, 0x8c, 0xbe, 0x87, 0x20, 0xec, 0x48, 0xdc, 0xe8,
            0xd1, 0xb6, 0x70, 0x98, 0x79, 0xeb, 0xe5, 0x7f, 0x3d, 0x1f, 0x52, 0x12, 0x33, 0x1b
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
      0x57,
      0x9a,
      0x0c,
      0x82,
      0xfd,
      0x15,
      0x8a,
      0x54,
      0x35,
      0xb4,
      0x90,
      0xe9,
      0x17,
      0x2e,
      0xe2,
      0xa3
    ] => Some((
      2218,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2d, 0x04, 0x70, 0x33, 0xdd, 0xcd, 0x9a, 0xf6, 0xa3, 0xd8, 0xba, 0x5e, 0x44, 0xb1, 0xbb, 0x77, 0x1c, 0x59,
            0x85, 0xa2, 0x13, 0x7b, 0xdc, 0x85, 0xe5, 0xe2, 0xe1, 0x56, 0x0e, 0xc2, 0x96, 0x05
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
      0x85,
      0x85,
      0xf0,
      0xa4,
      0x43,
      0xdc,
      0x39,
      0x2a,
      0xbe,
      0xce,
      0x93,
      0x11,
      0x50,
      0x79,
      0xb8,
      0x2b
    ] => Some((
      2219,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4b, 0x7b, 0x8e, 0x78, 0x8a, 0x84, 0xa2, 0x8d, 0xb0, 0x5f, 0xda, 0x88, 0x06, 0xcc, 0xfd, 0xc3, 0x96, 0x03,
            0x12, 0x16, 0xb8, 0x0f, 0x9c, 0x70, 0x8a, 0x2a, 0x5c, 0x95, 0x23, 0x7d, 0x7d, 0x06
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
      0xf1,
      0x80,
      0xf6,
      0x86,
      0x6b,
      0x41,
      0x91,
      0x62,
      0x7d,
      0x9b,
      0xae,
      0xe4,
      0xf7,
      0xbc,
      0x73,
      0xa2
    ] => Some((
      2220,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfb, 0xe0, 0x4e, 0x89, 0xd1, 0x85, 0x4f, 0x51, 0xfe, 0xc0, 0x1b, 0xd7, 0xa1, 0x63, 0x95, 0x07, 0xc1, 0x8f,
            0xb7, 0x5f, 0x03, 0xd2, 0x43, 0x9d, 0x27, 0xd5, 0xd8, 0x2c, 0x65, 0xf1, 0x0a, 0xd8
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
      0x27,
      0x55,
      0x0d,
      0x53,
      0x38,
      0x0f,
      0xc7,
      0x93,
      0x36,
      0x07,
      0x7c,
      0x19,
      0xb9,
      0x8b,
      0xbf,
      0x14
    ] => Some((
      2221,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd0, 0xa9, 0x83, 0x48, 0xf4, 0xe6, 0x34, 0xbb, 0x12, 0xa7, 0x34, 0x47, 0x77, 0x40, 0x38, 0x29, 0xc3, 0xe6,
            0x09, 0x09, 0xe3, 0x72, 0xc0, 0xda, 0x34, 0xd2, 0xdc, 0x88, 0x7a, 0xfd, 0x87, 0x3f
          ]
        },
        argument_count: 4,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x42,
      0x35,
      0x23,
      0x06,
      0x33,
      0x59,
      0xa3,
      0x53,
      0x92,
      0x9a,
      0xcb,
      0xf8,
      0x20,
      0x04,
      0x55,
      0xc5
    ] => Some((
      2222,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc6, 0xda, 0x3a, 0x52, 0x56, 0x7b, 0xca, 0x3d, 0xa8, 0x82, 0xc1, 0x39, 0xd0, 0x46, 0xab, 0xb1, 0xf9, 0x14,
            0x62, 0xbe, 0x7e, 0x54, 0xa9, 0x89, 0x46, 0xb0, 0x51, 0x53, 0x3c, 0x54, 0x31, 0x30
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
      0xa0,
      0x63,
      0x92,
      0xf2,
      0xad,
      0x5c,
      0x6a,
      0xef,
      0xa6,
      0xe7,
      0xbe,
      0x5b,
      0xed,
      0x59,
      0x02,
      0x0b
    ] => Some((
      2223,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc3, 0xb2, 0x6c, 0xc5, 0x56, 0x43, 0xcd, 0xb4, 0x78, 0xa7, 0x51, 0xa2, 0x9e, 0x12, 0x14, 0xba, 0x21, 0x57,
            0xe0, 0xdd, 0x6d, 0xbe, 0x75, 0x92, 0x11, 0xba, 0xcd, 0x9d, 0xeb, 0x07, 0xda, 0xcf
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
      0x3c,
      0x9b,
      0xc4,
      0x4e,
      0x0f,
      0x32,
      0x7d,
      0x29,
      0x96,
      0x3c,
      0x0d,
      0xcd,
      0x39,
      0x12,
      0x08,
      0x04
    ] => Some((
      2224,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcd, 0x9a, 0x79, 0x63, 0x08, 0x04, 0xfb, 0x76, 0x8a, 0x09, 0x54, 0xbc, 0x58, 0x8c, 0x62, 0x37, 0x89, 0xbd,
            0x65, 0x34, 0xfb, 0x5c, 0xbb, 0x8c, 0x2a, 0x9c, 0x78, 0x03, 0x9b, 0x86, 0x00, 0x0b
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
      0x3c,
      0xfc,
      0x43,
      0x55,
      0xb1,
      0x9f,
      0x1b,
      0xf4,
      0xc8,
      0x91,
      0x39,
      0x10,
      0xdb,
      0xd6,
      0x42,
      0x74
    ] => Some((
      2225,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf0, 0x2b, 0xf0, 0xb1, 0xfa, 0x9d, 0x4e, 0x20, 0x48, 0x0a, 0x21, 0xf6, 0x2c, 0x07, 0x28, 0xc0, 0xec, 0x6f,
            0xe6, 0x92, 0x12, 0xb2, 0x25, 0x5a, 0xe3, 0x05, 0x62, 0xf6, 0x2e, 0xb6, 0x24, 0x88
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
      0xf3,
      0x6b,
      0x26,
      0x8a,
      0x2e,
      0x25,
      0xb4,
      0x6d,
      0x94,
      0x8c,
      0x36,
      0x75,
      0x06,
      0x75,
      0xe8,
      0xd4
    ] => Some((
      2226,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x74, 0xb8, 0xc0, 0x54, 0xf1, 0xf9, 0x68, 0x92, 0x6c, 0xa5, 0x79, 0xde, 0xd8, 0x37, 0xba, 0x82, 0xc7, 0x6f,
            0x0c, 0x99, 0xc6, 0x9d, 0x7e, 0x2c, 0xd6, 0x2f, 0xbd, 0x30, 0x4a, 0x2f, 0x19, 0xc8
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
      0x69,
      0x29,
      0xa5,
      0x5d,
      0x0f,
      0xf8,
      0xf4,
      0x5c,
      0x87,
      0xd6,
      0x78,
      0xfe,
      0x69,
      0xf6,
      0xb9,
      0xa0
    ] => Some((
      2227,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xac, 0x41, 0xe5, 0xb2, 0x7e, 0x1d, 0x5a, 0x14, 0x9e, 0x9b, 0x83, 0xb6, 0x6b, 0x19, 0x6a, 0x45, 0xd9, 0x18,
            0xdd, 0x2a, 0xb5, 0xcc, 0xa4, 0x0b, 0x85, 0xb7, 0x80, 0xec, 0x9e, 0x01, 0x0f, 0xba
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
      0xd3,
      0xf7,
      0x10,
      0xc3,
      0x8c,
      0xae,
      0xc5,
      0x0b,
      0x28,
      0x29,
      0xd0,
      0x5d,
      0xeb,
      0x7d,
      0x35,
      0xa7
    ] => Some((
      2228,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe1, 0x0c, 0xdb, 0x10, 0x44, 0x6e, 0xaf, 0x05, 0xa2, 0x9f, 0xfd, 0x78, 0xe9, 0x72, 0xec, 0xde, 0x61, 0x4a,
            0x40, 0x69, 0xf7, 0xe9, 0xc2, 0x20, 0x8d, 0x5f, 0x22, 0x9b, 0x97, 0x96, 0x67, 0x82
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
      0x49,
      0x81,
      0x6d,
      0x00,
      0x43,
      0xab,
      0xa8,
      0xb1,
      0x8a,
      0xe4,
      0x93,
      0x9c,
      0xb5,
      0xda,
      0xad,
      0x98
    ] => Some((
      2229,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3a, 0x45, 0xd3, 0x43, 0x7b, 0x45, 0x36, 0xb0, 0xc9, 0x24, 0xef, 0xc6, 0x9c, 0x29, 0x65, 0x6b, 0xcb, 0x0f,
            0xa0, 0xe6, 0x58, 0x73, 0x87, 0x23, 0x8a, 0xd4, 0x4a, 0xc1, 0x52, 0x47, 0x08, 0xd0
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
      0xd2,
      0xed,
      0x1a,
      0x38,
      0xa7,
      0x6b,
      0xdd,
      0xc7,
      0x3e,
      0xca,
      0x7d,
      0x5e,
      0xe7,
      0x41,
      0xb8,
      0x76
    ] => Some((
      2230,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x75, 0x8c, 0x15, 0x86, 0x80, 0x61, 0x36, 0xb9, 0xeb, 0x0e, 0x31, 0x67, 0x5a, 0xa2, 0x4e, 0xe5, 0x35, 0xb7,
            0x36, 0x33, 0xcf, 0xa3, 0x6d, 0x00, 0x00, 0x88, 0xd5, 0xae, 0xe1, 0x95, 0x6f, 0x3d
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
      0xca,
      0x0d,
      0x91,
      0xd6,
      0x91,
      0x5d,
      0xbf,
      0x4b,
      0x2d,
      0x70,
      0x66,
      0x65,
      0x03,
      0xbc,
      0x27,
      0xf4
    ] => Some((
      2231,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x74, 0x44, 0x02, 0x31, 0x71, 0xfb, 0x35, 0xac, 0xc6, 0xe7, 0x9e, 0xc7, 0xf6, 0x3d, 0x19, 0x6b, 0x7e, 0x90,
            0xc6, 0xcd, 0x86, 0x83, 0xf8, 0x59, 0x29, 0x2c, 0x6d, 0x2d, 0xaf, 0x20, 0xe3, 0x2d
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
      0x48,
      0x01,
      0xb5,
      0xe0,
      0x11,
      0x9a,
      0xe6,
      0x57,
      0x19,
      0xcc,
      0x4b,
      0xba,
      0xce,
      0x19,
      0x22,
      0x2d
    ] => Some((
      2232,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x01, 0x83, 0x6f, 0x77, 0x64, 0xe4, 0x93, 0xfb, 0x32, 0xb1, 0xa9, 0xac, 0x9d, 0x50, 0xb9, 0x05, 0x47, 0x56,
            0xba, 0xbb, 0x0a, 0x70, 0xc8, 0xe3, 0x97, 0xc1, 0x34, 0x75, 0x12, 0x96, 0x0f, 0x1c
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
      0xdf,
      0x9d,
      0x22,
      0xe0,
      0x83,
      0x75,
      0x35,
      0x99,
      0xce,
      0x51,
      0x13,
      0x16,
      0xec,
      0xb0,
      0x8e,
      0x70
    ] => Some((
      2233,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbd, 0x6d, 0x6d, 0x99, 0xd0, 0xf8, 0xb7, 0xd7, 0x03, 0xe7, 0x01, 0x12, 0x60, 0x26, 0x4f, 0x47, 0x7e, 0xdf,
            0xaa, 0xb9, 0x2e, 0xc9, 0x87, 0x3b, 0x33, 0x11, 0x1e, 0x5f, 0x66, 0x59, 0x84, 0x5b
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
      0x2e,
      0x12,
      0xbb,
      0xd6,
      0xc1,
      0xa7,
      0xf3,
      0x36,
      0xb0,
      0xbd,
      0xf5,
      0x2e,
      0x44,
      0x97,
      0x1b,
      0x20
    ] => Some((
      2234,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0a, 0x93, 0x01, 0x5c, 0x4f, 0x55, 0x06, 0x4c, 0x3d, 0xa0, 0xa8, 0x74, 0xdb, 0xbe, 0xd4, 0x2f, 0x00, 0xb6,
            0x79, 0x05, 0xa5, 0x21, 0xec, 0xdc, 0x34, 0xf9, 0x77, 0xab, 0x43, 0xa9, 0x71, 0x94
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
      0x03,
      0xe8,
      0xc3,
      0x46,
      0x31,
      0xcb,
      0xc7,
      0xf6,
      0xea,
      0x28,
      0x6b,
      0x37,
      0x18,
      0x46,
      0x0c,
      0x8f
    ] => Some((
      2235,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xec, 0xac, 0xa5, 0xe1, 0x6a, 0xd8, 0xe6, 0xdd, 0xcc, 0x25, 0x14, 0x71, 0xff, 0x48, 0x19, 0xb8, 0x51, 0x29,
            0x8e, 0x31, 0x71, 0xc1, 0x5f, 0x40, 0xba, 0x30, 0x92, 0x91, 0xe1, 0x62, 0x65, 0xec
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
      0x17,
      0x53,
      0xcc,
      0x98,
      0xbe,
      0x42,
      0x58,
      0x44,
      0x34,
      0x53,
      0x33,
      0xa2,
      0x68,
      0x71,
      0x54,
      0x0b
    ] => Some((
      2236,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x47, 0x31, 0x3f, 0x10, 0xfd, 0xf8, 0xfa, 0x18, 0xf4, 0x48, 0x54, 0xc9, 0x7f, 0x88, 0x20, 0xda, 0xde, 0x8e,
            0x95, 0x99, 0xf9, 0xd7, 0xed, 0x65, 0xe4, 0xec, 0x26, 0x8a, 0xab, 0xc9, 0x61, 0x81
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
      0x3c,
      0xac,
      0x3e,
      0x82,
      0x51,
      0xfe,
      0x0f,
      0x33,
      0x0f,
      0x01,
      0x5a,
      0x43,
      0xbc,
      0x96,
      0x9c,
      0x58
    ] => Some((
      2237,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc6, 0xea, 0x6f, 0x5d, 0x38, 0xad, 0xf8, 0xd0, 0xd0, 0x78, 0xc2, 0x12, 0xd6, 0xf7, 0xd1, 0xca, 0x10, 0xd0,
            0xc6, 0x42, 0xde, 0xf7, 0x75, 0x8f, 0xa6, 0x2e, 0x51, 0xfa, 0x79, 0xe6, 0x80, 0x69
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
      0xd1,
      0x07,
      0x14,
      0x27,
      0x01,
      0xbd,
      0x44,
      0x8b,
      0x0b,
      0xfd,
      0xa2,
      0x60,
      0xc1,
      0xb8,
      0x70,
      0x0c
    ] => Some((
      2238,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x39, 0xe6, 0xf6, 0x1f, 0x3f, 0x78, 0xe9, 0x9f, 0x1f, 0xea, 0xc0, 0xc3, 0x5b, 0x72, 0xc6, 0xfd, 0xde, 0x84,
            0xee, 0xe7, 0x35, 0x53, 0xd0, 0xaa, 0xd8, 0xa8, 0xe0, 0xff, 0x86, 0xeb, 0xac, 0x6b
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
      0x02,
      0xd1,
      0x05,
      0x57,
      0x9b,
      0xc3,
      0xf3,
      0x48,
      0x8a,
      0xdf,
      0xeb,
      0x0b,
      0x66,
      0x70,
      0x31,
      0x05
    ] => Some((
      2239,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb4, 0x76, 0x72, 0x11, 0x15, 0x91, 0x3a, 0x9b, 0x23, 0x3a, 0x04, 0x1f, 0xd4, 0xb7, 0xa9, 0xf0, 0xf0, 0x3e,
            0x93, 0x7f, 0xd3, 0x79, 0x48, 0x62, 0x86, 0x9c, 0xd9, 0x52, 0xdc, 0x53, 0x19, 0x6c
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
    2208 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::excel::IExcelRowWrapper::dtor_56fef9e96a(
        receiver as *mut crate::native::component::excel::IExcelRowWrapper,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2209 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::exd::ExdModule::get_banner_condition_by_index_9aff65008e(
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2210 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::exd::ExdModule::get_banner_condition_unlock_state_036ed43326(
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    2211 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::exd::ExdModule::get_enabled_zone_shared_group_requirement_index_c73d9905af(
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    2212 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::exd::ExdModule::get_item_row_by_id_a884623c8f(context, (check(args, 0, 5, 32)?) as u32)
        .map(|result| value(VALUE_ADDRESS, result as u64))
        .map_err(status)
    }
    2213 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::exd::ExdModule::get_role_for_class_job_id_c73b26887e(
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    2214 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::exd::ExdModule::get_row_by_sheet_and_row_id_e5b0959b9e(
        receiver as *mut crate::native::component::exd::ExdModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::component::excel::ExcelSheet,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2215 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::exd::ExdModule::get_row_by_sheet_and_row_index_27bf5b5b93(
        receiver as *mut crate::native::component::exd::ExdModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::component::excel::ExcelSheet,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2216 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::exd::ExdModule::get_row_by_sheet_index_and_row_id_34eecf3ea1(
        receiver as *mut crate::native::component::exd::ExdModule,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2217 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::exd::ExdModule::get_row_by_sheet_index_and_row_index_a93eef0253(
        receiver as *mut crate::native::component::exd::ExdModule,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2218 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::exd::ExdModule::get_row_count_by_sheet_579a0c82fd(
        receiver as *mut crate::native::component::exd::ExdModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::component::excel::ExcelSheet
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    2219 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::exd::ExdModule::get_row_count_by_sheet_index_8585f0a443(
        receiver as *mut crate::native::component::exd::ExdModule,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    2220 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::exd::ExdModule::get_sheet_by_index_f180f6866b(
        receiver as *mut crate::native::component::exd::ExdModule,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2221 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::exd::ExdModule::is_column_rsv_27550d5338(
        receiver as *mut crate::native::component::exd::ExdModule,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 5, 32)?) as u32,
        (check(args, 3, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2222 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkArrayDataHolder::get_extend_array_data_4235230633(
        receiver as *mut crate::native::component::gui::AtkArrayDataHolder,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2223 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkArrayDataHolder::get_number_array_data_a06392f2ad(
        receiver as *mut crate::native::component::gui::AtkArrayDataHolder,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2224 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkArrayDataHolder::get_string_array_data_3c9bc44e0f(
        receiver as *mut crate::native::component::gui::AtkArrayDataHolder,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2225 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentBase::clear_cursor_navigation_info_3cfc4355b1(
        receiver as *mut crate::native::component::gui::AtkComponentBase,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2226 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentBase::copy_cursor_navigation_info_from_f36b268a2e(
        receiver as *mut crate::native::component::gui::AtkComponentBase,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkComponentBase
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2227 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentBase::ctor_6929a55d0f(
        receiver as *mut crate::native::component::gui::AtkComponentBase,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2228 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentBase::deinitialize_d3f710c38c(
        receiver as *mut crate::native::component::gui::AtkComponentBase,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2229 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentBase::draw_49816d0043(
        receiver as *mut crate::native::component::gui::AtkComponentBase,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2230 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentBase::get_atk_res_node_d2ed1a38a7(
        receiver as *mut crate::native::component::gui::AtkComponentBase,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2231 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentBase::get_collision_node_at_coords_ca0d91d691(
        receiver as *mut crate::native::component::gui::AtkComponentBase,
        context,
        (check(args, 0, 4, 16)?) as i16,
        (check(args, 1, 4, 16)?) as i16
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2232 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentBase::get_component_by_id_4801b5e011(
        receiver as *mut crate::native::component::gui::AtkComponentBase,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2233 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentBase::get_component_item_renderer_by_id_df9d22e083(
        receiver as *mut crate::native::component::gui::AtkComponentBase,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2234 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentBase::get_focus_node_2e12bbd6c1(
        receiver as *mut crate::native::component::gui::AtkComponentBase,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2235 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentBase::get_image_node_by_id_03e8c34631(
        receiver as *mut crate::native::component::gui::AtkComponentBase,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2236 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentBase::get_node_by_id_1753cc98be(
        receiver as *mut crate::native::component::gui::AtkComponentBase,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2237 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentBase::get_text_node_by_id_3cac3e8251(
        receiver as *mut crate::native::component::gui::AtkComponentBase,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2238 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentBase::get_uld_asset_by_image_node_id_d107142701(
        receiver as *mut crate::native::component::gui::AtkComponentBase,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2239 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentBase::initialize_02d105579b(
        receiver as *mut crate::native::component::gui::AtkComponentBase,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
