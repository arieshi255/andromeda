use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x80,
      0x71,
      0x0d,
      0x24,
      0x32,
      0xe9,
      0x26,
      0xe9,
      0xe6,
      0x24,
      0xdf,
      0xcd,
      0x47,
      0xb4,
      0x13,
      0x5d
    ] => Some((
      1248,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x47, 0x42, 0x3e, 0x6b, 0xd8, 0xd2, 0xd8, 0x5f, 0xd9, 0xa5, 0x62, 0x5b, 0xac, 0x23, 0x0d, 0x6e, 0x4e, 0x74,
            0x44, 0x57, 0xa9, 0x6f, 0x54, 0x2f, 0xf6, 0xa5, 0xad, 0xb8, 0x0f, 0x30, 0x16, 0x19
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
      0x81,
      0x45,
      0x7e,
      0x5f,
      0x14,
      0x0b,
      0x08,
      0x4f,
      0x3f,
      0x36,
      0xb0,
      0xc3,
      0x70,
      0x93,
      0x51,
      0xe7
    ] => Some((
      1249,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x80, 0xff, 0xc6, 0xc6, 0x82, 0xcf, 0xc9, 0x54, 0x46, 0xeb, 0xea, 0xfc, 0xc0, 0x1a, 0x46, 0xea, 0xab, 0x3c,
            0xa3, 0x0c, 0x7c, 0xe2, 0x75, 0xc1, 0x25, 0xf5, 0xcc, 0x66, 0x7c, 0xfd, 0x1c, 0x9f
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
      0x89,
      0x3b,
      0x4d,
      0x44,
      0xe7,
      0x6c,
      0x8c,
      0x67,
      0xbd,
      0x29,
      0x95,
      0x6e,
      0xef,
      0x02,
      0x81,
      0xd2
    ] => Some((
      1250,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x42, 0x62, 0x01, 0xc3, 0x37, 0xb7, 0x9e, 0x28, 0x32, 0xd1, 0x3b, 0x75, 0x2f, 0x16, 0x8c, 0x29, 0x2f, 0x98,
            0x91, 0xe2, 0x91, 0xb2, 0x06, 0x81, 0x6a, 0xc7, 0x51, 0x9e, 0x2c, 0x38, 0xbe, 0x3e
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
      0x72,
      0xdb,
      0xc5,
      0x01,
      0x5c,
      0x08,
      0x43,
      0x53,
      0x9b,
      0x1f,
      0x75,
      0x6a,
      0x4e,
      0xd4,
      0x31,
      0xcc
    ] => Some((
      1251,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x21, 0x08, 0xed, 0x2b, 0x8d, 0x3d, 0x29, 0xc2, 0x11, 0x76, 0xd0, 0x7d, 0x22, 0xf1, 0x2b, 0x79, 0xe5, 0x4f,
            0x27, 0xee, 0x35, 0x1e, 0xa8, 0x8e, 0xec, 0x1f, 0xa3, 0x1b, 0xe0, 0xd2, 0x61, 0xb7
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
      0x49,
      0x7b,
      0xe0,
      0x75,
      0x84,
      0x86,
      0xc4,
      0x65,
      0xc4,
      0xe5,
      0x9a,
      0xa5,
      0x05,
      0xb1,
      0x77,
      0xe5
    ] => Some((
      1252,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x12, 0x89, 0x14, 0xbd, 0x47, 0xa9, 0xd7, 0xe7, 0x24, 0x05, 0xde, 0xc7, 0xe1, 0x33, 0x2f, 0xda, 0xf1, 0xb4,
            0x4a, 0x12, 0x2c, 0xa7, 0x15, 0xf8, 0x82, 0xf9, 0xf8, 0xca, 0x1c, 0x2e, 0x71, 0xf7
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
      0xef,
      0x55,
      0x47,
      0xde,
      0xe4,
      0xb9,
      0x56,
      0xad,
      0xc5,
      0x4a,
      0x1b,
      0x2a,
      0xc7,
      0x9d,
      0xd5,
      0xe0
    ] => Some((
      1253,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x62, 0x6f, 0x72, 0x7d, 0x3d, 0x2b, 0x2d, 0x67, 0x85, 0xff, 0x1d, 0x97, 0xcf, 0xe2, 0xc4, 0x84, 0x2b, 0x00,
            0x7f, 0x22, 0x14, 0xcf, 0xb2, 0x96, 0x6e, 0x89, 0xc8, 0xf1, 0x74, 0xe7, 0x22, 0x2b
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
      0x1f,
      0x99,
      0xad,
      0xc9,
      0x57,
      0x7d,
      0xdf,
      0xcc,
      0xcd,
      0x80,
      0x1a,
      0xdc,
      0x89,
      0xc9,
      0xee,
      0x35
    ] => Some((
      1254,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8f, 0x78, 0x22, 0x04, 0x67, 0x25, 0x15, 0x00, 0xe8, 0x4a, 0xd0, 0x61, 0x98, 0xac, 0x24, 0x95, 0xfc, 0x96,
            0xa4, 0xea, 0xc5, 0xa9, 0x91, 0x90, 0xb1, 0x54, 0x23, 0x53, 0xbe, 0x76, 0x48, 0xf4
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
      0xaf,
      0x6b,
      0x8c,
      0x2a,
      0x4f,
      0x16,
      0x2c,
      0x57,
      0x03,
      0x00,
      0x70,
      0xee,
      0x31,
      0xb2,
      0xf0,
      0xbf
    ] => Some((
      1255,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe7, 0xca, 0x8f, 0xe3, 0x3d, 0x08, 0x2e, 0x55, 0xfd, 0xdd, 0x4f, 0x9b, 0xda, 0xa6, 0x87, 0xef, 0x74, 0x12,
            0x15, 0x3c, 0xa9, 0x91, 0x5c, 0x93, 0xec, 0x33, 0x28, 0x55, 0x0f, 0xd1, 0x62, 0xe8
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
      0x39,
      0xfe,
      0x0a,
      0xc7,
      0x6d,
      0xaa,
      0x55,
      0x2d,
      0x7a,
      0x9b,
      0xdd,
      0xd6,
      0x3e,
      0x0d,
      0x4a,
      0x76
    ] => Some((
      1256,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xda, 0x4a, 0xf0, 0xfa, 0x9d, 0x4f, 0xd1, 0x7e, 0x50, 0xcb, 0xb1, 0xc9, 0x81, 0x5b, 0xe7, 0x36, 0x4d, 0xd3,
            0xe4, 0x3e, 0xea, 0x3a, 0x5f, 0x9d, 0x5f, 0xc3, 0xcc, 0xb3, 0xfb, 0x4c, 0xc1, 0x40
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
      0x35,
      0x04,
      0x15,
      0x62,
      0x51,
      0xd1,
      0x74,
      0x29,
      0x59,
      0x4c,
      0xc0,
      0x53,
      0x68,
      0x8f,
      0x48,
      0xf6
    ] => Some((
      1257,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4c, 0x53, 0x41, 0x4d, 0xad, 0xa7, 0x2f, 0x71, 0xa9, 0x1c, 0xf1, 0xb3, 0x62, 0x8c, 0xe2, 0xe5, 0x3c, 0x43,
            0x21, 0x52, 0x29, 0xe9, 0xc0, 0x57, 0xf7, 0x32, 0xca, 0x3d, 0x14, 0x1b, 0x98, 0x83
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
      0x86,
      0x1a,
      0xa7,
      0xd9,
      0x41,
      0x9b,
      0xaa,
      0xee,
      0x22,
      0x3e,
      0xe1,
      0xde,
      0xe8,
      0xfe,
      0x35,
      0x2c
    ] => Some((
      1258,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xef, 0x7e, 0xa7, 0x2a, 0x00, 0x6e, 0xdb, 0x54, 0x30, 0xf3, 0x6b, 0xe8, 0x90, 0x95, 0xe8, 0x4c, 0x03, 0xd3,
            0x00, 0x50, 0x1f, 0x1c, 0x67, 0xf4, 0x64, 0xb5, 0xf6, 0x18, 0x17, 0xf2, 0xbf, 0x6b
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
      0x9a,
      0x1e,
      0x35,
      0x29,
      0xcf,
      0xb5,
      0x9f,
      0x9a,
      0x7c,
      0xe3,
      0x05,
      0x1f,
      0x85,
      0x3e,
      0x25,
      0xc5
    ] => Some((
      1259,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x07, 0x6f, 0xed, 0x8c, 0xc9, 0xc6, 0xe8, 0x61, 0xe2, 0xec, 0x18, 0xeb, 0x87, 0x59, 0x89, 0x5f, 0x50, 0x35,
            0x94, 0xaf, 0x38, 0x09, 0xf1, 0x6d, 0x1a, 0xac, 0x30, 0x16, 0x31, 0x14, 0x92, 0xbc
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
      0xc1,
      0xf8,
      0x44,
      0x86,
      0x4a,
      0x11,
      0x0d,
      0x9f,
      0x24,
      0x7c,
      0x15,
      0x6e,
      0xe2,
      0x58,
      0x1d
    ] => Some((
      1260,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdb, 0xb7, 0x12, 0x2b, 0x53, 0x49, 0x65, 0x40, 0x6e, 0x79, 0xbe, 0x65, 0xf9, 0x49, 0x37, 0xd4, 0x88, 0xd4,
            0xad, 0x05, 0x6f, 0x83, 0x9e, 0x2e, 0xc2, 0xe6, 0x3c, 0xb9, 0x8d, 0x70, 0xde, 0xc8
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
      0xb7,
      0x83,
      0xcd,
      0xc1,
      0x66,
      0xb3,
      0x2d,
      0x95,
      0x13,
      0xf2,
      0xfd,
      0x7b,
      0xf5,
      0x64,
      0xe6,
      0x9a
    ] => Some((
      1261,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd0, 0xe2, 0x4a, 0x3d, 0x05, 0x56, 0x61, 0x1a, 0x47, 0xaf, 0xc2, 0x53, 0x70, 0xba, 0x1c, 0x48, 0xab, 0xb9,
            0x7c, 0x74, 0x1d, 0x2f, 0x75, 0xa8, 0x5a, 0xcf, 0x09, 0xb7, 0x66, 0xe9, 0x5d, 0x8d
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
      0x80,
      0x22,
      0x07,
      0x9d,
      0x38,
      0xc1,
      0x02,
      0xee,
      0x4d,
      0x2e,
      0x0e,
      0x28,
      0xf7,
      0xfd,
      0x40,
      0x2c
    ] => Some((
      1262,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5b, 0xc8, 0x9e, 0xba, 0x17, 0xd9, 0x4c, 0xb2, 0x22, 0xf4, 0xa8, 0x77, 0x2c, 0xc2, 0x5c, 0xad, 0xfd, 0x1b,
            0x60, 0xeb, 0xf9, 0xd1, 0x34, 0xae, 0x74, 0x29, 0x16, 0x88, 0x70, 0x93, 0xe9, 0xf8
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
      0xca,
      0x1a,
      0x12,
      0xa5,
      0x59,
      0xe6,
      0xe6,
      0x1f,
      0x57,
      0xbb,
      0x7d,
      0xc3,
      0x28,
      0xdc,
      0xd7,
      0x17
    ] => Some((
      1263,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x73, 0x4c, 0xb6, 0xf8, 0xbf, 0xe4, 0x70, 0xe4, 0x2b, 0xfc, 0xce, 0xd1, 0x18, 0xc3, 0x71, 0xca, 0xab, 0x9f,
            0x2c, 0x8d, 0xcb, 0x18, 0xe5, 0x27, 0x11, 0xb7, 0xc9, 0x69, 0x2e, 0xfd, 0x7c, 0x44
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
      0xea,
      0x2f,
      0x71,
      0x9a,
      0xb1,
      0x30,
      0x07,
      0xc4,
      0xc3,
      0x27,
      0x1b,
      0x48,
      0xfb,
      0x4b,
      0xcc,
      0x14
    ] => Some((
      1264,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa1, 0x88, 0xa4, 0xec, 0x81, 0x3b, 0x93, 0xfa, 0xed, 0xf3, 0x3a, 0xcb, 0x1a, 0xd5, 0xa2, 0x95, 0xb5, 0xbe,
            0xba, 0x29, 0x73, 0xd2, 0x3f, 0xaf, 0x06, 0x76, 0x35, 0x16, 0xd1, 0xe3, 0x51, 0xd5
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
      0x0e,
      0x74,
      0x84,
      0x1a,
      0xe2,
      0x7c,
      0x4d,
      0xff,
      0xdf,
      0x82,
      0xbe,
      0x6e,
      0xe2,
      0x59,
      0x32,
      0x51
    ] => Some((
      1265,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xaf, 0x32, 0x9f, 0x03, 0xa2, 0x73, 0xf6, 0x22, 0x2a, 0x6e, 0x13, 0x20, 0xad, 0xff, 0x47, 0x24, 0x08, 0x76,
            0x15, 0x47, 0xd6, 0x2e, 0x12, 0x46, 0x71, 0xcf, 0x20, 0x64, 0xf0, 0x57, 0xff, 0xbe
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
      0xab,
      0x7e,
      0x6e,
      0xfd,
      0xd7,
      0x0f,
      0x30,
      0x41,
      0x7c,
      0x0b,
      0x5f,
      0x0f,
      0xe3,
      0x53,
      0x74,
      0xb5
    ] => Some((
      1266,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x46, 0xb1, 0x4a, 0x89, 0x58, 0xfa, 0xe0, 0x09, 0xcd, 0x79, 0xbb, 0x0a, 0x00, 0x1e, 0xbd, 0x7c, 0x3e, 0x38,
            0xc6, 0x93, 0x3d, 0xa7, 0x09, 0xe7, 0xe5, 0x33, 0x18, 0x7f, 0x9c, 0x9e, 0xcb, 0xe1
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
      0x11,
      0x90,
      0x3a,
      0xfa,
      0xb8,
      0x21,
      0x97,
      0xb7,
      0x8f,
      0xa2,
      0x21,
      0x5b,
      0x76,
      0x61,
      0xba
    ] => Some((
      1267,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x78, 0xe2, 0x38, 0xdb, 0x38, 0xfb, 0x21, 0x81, 0xed, 0xd2, 0xdb, 0x94, 0xfb, 0x46, 0x1b, 0x66, 0xac, 0x3e,
            0x7c, 0xec, 0x53, 0xd8, 0x7b, 0xe1, 0x64, 0xca, 0x85, 0xf3, 0x78, 0xbe, 0xeb, 0x14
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
      0x73,
      0x5a,
      0xc2,
      0x72,
      0x3f,
      0x53,
      0x3d,
      0x64,
      0x08,
      0xc1,
      0xee,
      0xd7,
      0xe7,
      0x3a,
      0x33,
      0x35
    ] => Some((
      1268,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2c, 0x12, 0xa1, 0x9a, 0x6b, 0xe3, 0xbd, 0xa6, 0x61, 0xe2, 0xaa, 0x91, 0xad, 0x8b, 0x27, 0x27, 0x19, 0x30,
            0xcb, 0x2f, 0x49, 0xb8, 0xd4, 0xe0, 0x73, 0x02, 0x8b, 0x17, 0x13, 0x59, 0x64, 0xca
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
      0x68,
      0x5c,
      0xf1,
      0x6a,
      0x65,
      0xae,
      0xdc,
      0x0f,
      0xfe,
      0x1e,
      0x73,
      0x5f,
      0x4a,
      0xa4,
      0x8d,
      0x95
    ] => Some((
      1269,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc8, 0x4e, 0x74, 0x9e, 0x98, 0xa1, 0x7a, 0xd4, 0x59, 0x6b, 0x3e, 0x89, 0x47, 0x17, 0x0a, 0x8c, 0xb9, 0xc7,
            0x0f, 0xdb, 0x2a, 0x64, 0x26, 0xd0, 0x97, 0x76, 0xae, 0xd0, 0xe1, 0x59, 0x5b, 0xba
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
      0xed,
      0x47,
      0x39,
      0x9a,
      0x22,
      0x68,
      0x7a,
      0x49,
      0x0a,
      0x46,
      0x0c,
      0x76,
      0xed,
      0x7c,
      0xac,
      0xd6
    ] => Some((
      1270,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa2, 0x97, 0x1c, 0x8b, 0x78, 0x07, 0xde, 0x6a, 0x51, 0x7b, 0x8f, 0x7e, 0x93, 0x90, 0x76, 0x16, 0x26, 0x03,
            0x46, 0xba, 0xf4, 0x66, 0x0b, 0x05, 0x89, 0x36, 0xce, 0x10, 0x44, 0xb2, 0x6a, 0x5e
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
      0x78,
      0xfa,
      0x63,
      0x57,
      0x21,
      0x98,
      0x13,
      0x95,
      0x38,
      0xb0,
      0x8a,
      0xf3,
      0xd8,
      0xb4,
      0xba,
      0xba
    ] => Some((
      1271,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xda, 0xad, 0x56, 0xce, 0x42, 0xdc, 0x88, 0x06, 0x8c, 0xa4, 0x38, 0xa2, 0x1c, 0x65, 0x67, 0x1a, 0xe4, 0x17,
            0xd4, 0xb2, 0x90, 0x35, 0x2a, 0x6d, 0x3a, 0xdd, 0x26, 0x11, 0x12, 0x50, 0x01, 0x82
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
      0x88,
      0x5d,
      0x4c,
      0xff,
      0x63,
      0xbd,
      0x45,
      0x7c,
      0x47,
      0xd3,
      0xf4,
      0xca,
      0x2a,
      0x4c,
      0x32,
      0xb3
    ] => Some((
      1272,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x51, 0x28, 0x38, 0xde, 0xa4, 0x5b, 0x35, 0x7b, 0x39, 0xbb, 0x82, 0x49, 0x47, 0x4d, 0x2f, 0x3f, 0x1b, 0x68,
            0xf5, 0x49, 0x16, 0x53, 0x15, 0x39, 0x0d, 0x8f, 0xdc, 0x58, 0xcf, 0x2b, 0x5c, 0x72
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
      0x97,
      0xa4,
      0x3f,
      0x3e,
      0x48,
      0x29,
      0xb0,
      0x7f,
      0x9f,
      0x36,
      0xa3,
      0x9f,
      0x44,
      0xbc,
      0x74
    ] => Some((
      1273,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa8, 0x31, 0xf6, 0xd3, 0xac, 0x90, 0x8a, 0xfe, 0x15, 0x8e, 0x92, 0x9c, 0x65, 0x0f, 0x81, 0x67, 0xe2, 0x2d,
            0xbe, 0xad, 0x70, 0x4e, 0x77, 0x4c, 0xa8, 0x8e, 0x9a, 0xc0, 0x73, 0x68, 0x8e, 0xfd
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
      0xca,
      0xee,
      0x2a,
      0xc1,
      0x6b,
      0x9c,
      0x36,
      0xb0,
      0x1c,
      0x09,
      0xcf,
      0x6d,
      0xe5,
      0xf4,
      0x2b,
      0x8f
    ] => Some((
      1274,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4f, 0xf2, 0xad, 0x0b, 0xd6, 0xbf, 0xdc, 0x82, 0x61, 0x46, 0xfa, 0x44, 0xb1, 0xe9, 0x40, 0xa4, 0x4b, 0xa8,
            0xe7, 0xdb, 0x1a, 0x7c, 0xcc, 0x14, 0x1d, 0x44, 0xb2, 0x76, 0xcc, 0x16, 0x2d, 0xfa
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
      0x2a,
      0xf2,
      0xd2,
      0xec,
      0x78,
      0xff,
      0x33,
      0xd3,
      0xc5,
      0xbe,
      0xd9,
      0x4d,
      0xa5,
      0x98,
      0x86,
      0xc8
    ] => Some((
      1275,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x38, 0x6f, 0x36, 0xd6, 0xed, 0x37, 0x66, 0x59, 0x49, 0x76, 0xce, 0xda, 0x74, 0x8f, 0x2d, 0xb9, 0x8f, 0x25,
            0x27, 0xa8, 0xe4, 0x16, 0x48, 0x37, 0x48, 0xa5, 0x33, 0x66, 0x41, 0x61, 0x65, 0xeb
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
      0xa3,
      0x66,
      0xc3,
      0xf1,
      0x3b,
      0x29,
      0xf6,
      0x10,
      0xfa,
      0x09,
      0xf0,
      0xcd,
      0x83,
      0xba,
      0xb5,
      0xe7
    ] => Some((
      1276,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x03, 0xf6, 0x26, 0xad, 0x0b, 0x13, 0x4d, 0x0e, 0x28, 0xe3, 0xba, 0x01, 0x36, 0xe6, 0x82, 0x19, 0xab, 0x64,
            0x4b, 0xff, 0x93, 0x29, 0x1b, 0x11, 0xba, 0x9b, 0xe6, 0xe2, 0xbb, 0x0e, 0x0c, 0xae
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
      0x28,
      0x95,
      0x88,
      0x0c,
      0x35,
      0xa2,
      0x92,
      0x45,
      0xbe,
      0x69,
      0xb3,
      0xaf,
      0x14,
      0x96,
      0x8b,
      0xbb
    ] => Some((
      1277,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfc, 0xc4, 0x6f, 0x83, 0xcf, 0x4c, 0xd0, 0x63, 0xd8, 0xa7, 0xc5, 0x34, 0xe6, 0xf5, 0xfd, 0xa1, 0xcb, 0xcf,
            0xb6, 0x47, 0xa6, 0x78, 0x1e, 0x78, 0xb3, 0x4a, 0xe1, 0xfa, 0x87, 0x2c, 0x56, 0x79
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
      0x38,
      0x49,
      0x1c,
      0x00,
      0xe5,
      0x40,
      0xc3,
      0xd1,
      0x36,
      0x1b,
      0x78,
      0x45,
      0x8e,
      0x4a,
      0x6d,
      0xbb
    ] => Some((
      1278,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x93, 0xc3, 0x64, 0x98, 0x90, 0xbe, 0xb0, 0xdb, 0xf8, 0xee, 0xc3, 0xa1, 0x67, 0x5d, 0xb3, 0xc9, 0x8f, 0x5f,
            0x54, 0xc0, 0x33, 0x2e, 0x5c, 0x29, 0xad, 0x00, 0xf3, 0x67, 0xe4, 0x42, 0x11, 0x15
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
      0x95,
      0x2d,
      0xab,
      0x9e,
      0xeb,
      0x29,
      0xa6,
      0x10,
      0x14,
      0x21,
      0x65,
      0x83,
      0x6d,
      0x5c,
      0xf4,
      0x59
    ] => Some((
      1279,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5f, 0xe4, 0x88, 0x9e, 0x27, 0xde, 0x57, 0xfa, 0xb3, 0x39, 0xa5, 0xed, 0xf0, 0x88, 0xe8, 0xa6, 0x01, 0x5b,
            0x4d, 0xbd, 0x04, 0x75, 0x4a, 0xd7, 0x74, 0x82, 0x6f, 0x11, 0x61, 0x1b, 0x10, 0xb3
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
    1248 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::PadDeviceInterface::clear_pad_data_80710d2432(
        receiver as *mut crate::native::client::system::input::PadDeviceInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1249 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::PadDeviceInterface::deinitialize_81457e5f14(
        receiver as *mut crate::native::client::system::input::PadDeviceInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1250 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::PadDeviceInterface::dtor_893b4d44e7(
        receiver as *mut crate::native::client::system::input::PadDeviceInterface,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1251 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::PadDeviceInterface::get_active_device_index_72dbc5015c(
        receiver as *mut crate::native::client::system::input::PadDeviceInterface,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1252 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::PadDeviceInterface::get_data_497be07584(
        receiver as *mut crate::native::client::system::input::PadDeviceInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1253 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::PadDeviceInterface::get_number_of_devices_ef5547dee4(
        receiver as *mut crate::native::client::system::input::PadDeviceInterface,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1254 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::PadDeviceInterface::get_pov_input_disabled_1f99adc957(
        receiver as *mut crate::native::client::system::input::PadDeviceInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1255 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::PadDeviceInterface::initialize_af6b8c2a4f(
        receiver as *mut crate::native::client::system::input::PadDeviceInterface,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::configuration::SystemConfig,
        (check_bool(args, 1)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1256 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::PadDeviceInterface::is_dual_sense_39fe0ac76d(
        receiver as *mut crate::native::client::system::input::PadDeviceInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1257 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::PadDeviceInterface::is_dual_shock4_3504156251(
        receiver as *mut crate::native::client::system::input::PadDeviceInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1258 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::PadDeviceInterface::load_input_mapping_861aa7d941(
        receiver as *mut crate::native::client::system::input::PadDeviceInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1259 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::PadDeviceInterface::poll_9a1e3529cf(
        receiver as *mut crate::native::client::system::input::PadDeviceInterface,
        context
      )
      .map(|result| value(11, result as u64))
      .map_err(status)
    }
    1260 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::PadDeviceInterface::reset_input_mapping_86c1f84486(
        receiver as *mut crate::native::client::system::input::PadDeviceInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1261 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::PadDeviceInterface::set_active_device_b783cdc166(
        receiver as *mut crate::native::client::system::input::PadDeviceInterface,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1262 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::PadDeviceInterface::set_pov_input_disabled_8022079d38(
        receiver as *mut crate::native::client::system::input::PadDeviceInterface,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1263 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::PadDeviceInterface::set_vibration_ca1a12a559(
        receiver as *mut crate::native::client::system::input::PadDeviceInterface,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1264 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::PadDeviceInterface::update_ea2f719ab1(
        receiver as *mut crate::native::client::system::input::PadDeviceInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1265 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::SoftKeyboardDeviceInterface::close_soft_keyboard_0e74841ae2(
        receiver as *mut crate::native::client::system::input::SoftKeyboardDeviceInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1266 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::SoftKeyboardDeviceInterface::disable_ab7e6efdd7(
        receiver as *mut crate::native::client::system::input::SoftKeyboardDeviceInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1267 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::SoftKeyboardDeviceInterface::dtor_d211903afa(
        receiver as *mut crate::native::client::system::input::SoftKeyboardDeviceInterface,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1268 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::SoftKeyboardDeviceInterface::dump_input_735ac2723f(
        receiver as *mut crate::native::client::system::input::SoftKeyboardDeviceInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1269 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::SoftKeyboardDeviceInterface::enable_685cf16a65(
        receiver as *mut crate::native::client::system::input::SoftKeyboardDeviceInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1270 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::SoftKeyboardDeviceInterface::is_enabled_ed47399a22(
        receiver as *mut crate::native::client::system::input::SoftKeyboardDeviceInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1271 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::SoftKeyboardDeviceInterface::is_soft_keyboard_open_78fa635721(
        receiver as *mut crate::native::client::system::input::SoftKeyboardDeviceInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1272 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::SoftKeyboardDeviceInterface::open_soft_keyboard_885d4cff63(receiver as *mut crate::native::client::system::input::SoftKeyboardDeviceInterface, context, (check(args, 0, 11, 8)?) as *mut crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardInputInterface).map(|result| result as u64).map_err(status).and_then(bool_result)
    }
    1273 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardInputInterface::dtor_7297a43f3e(receiver as *mut crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardInputInterface, context, (check(args, 0, 1, 8)?) as u8).map(|result| value(VALUE_ADDRESS, result as u64)).map_err(status)
    }
    1274 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardInputInterface::get_input_max_length_caee2ac16b(receiver as *mut crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardInputInterface, context).map(|result| value(5, result as u64)).map_err(status)
    }
    1275 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardInputInterface::write_string_2af2d2ec78(receiver as *mut crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardInputInterface, context, (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String).map(|_| value(VALUE_VOID, 0)).map_err(status)
    }
    1276 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::memory::IMemoryModule::aligned_malloc_a366c3f13b(
        receiver as *mut crate::native::client::system::memory::IMemoryModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::memory::IMemorySpace,
        (check(args, 1, 7, 64)?) as u64,
        (check(args, 2, 7, 64)?) as u64
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1277 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::memory::IMemoryModule::aligned_malloc2_2895880c35(
        receiver as *mut crate::native::client::system::memory::IMemoryModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::memory::IMemorySpace,
        (check(args, 1, 7, 64)?) as u64,
        (check(args, 2, 7, 64)?) as u64,
        (check(args, 3, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1278 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::memory::IMemoryModule::aligned_realloc_38491c00e5(
        receiver as *mut crate::native::client::system::memory::IMemoryModule,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void,
        (check(args, 1, 7, 64)?) as u64,
        (check(args, 2, 7, 64)?) as u64
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1279 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::memory::IMemoryModule::dtor_952dab9eeb(
        receiver as *mut crate::native::client::system::memory::IMemoryModule,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
