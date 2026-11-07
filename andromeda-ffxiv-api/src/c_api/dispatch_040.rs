use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xf6,
      0x43,
      0xed,
      0x3d,
      0x86,
      0x3f,
      0x98,
      0xba,
      0x37,
      0x75,
      0x14,
      0x48,
      0x79,
      0x63,
      0x82,
      0x5d
    ] => Some((
      1280,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdf, 0xdd, 0xa2, 0x63, 0xda, 0x3a, 0x9b, 0x44, 0x2f, 0x1c, 0x19, 0x9a, 0x54, 0xcd, 0xf3, 0xb9, 0x02, 0xa7,
            0xf0, 0x85, 0x49, 0x36, 0x1d, 0x93, 0xaf, 0x74, 0x0b, 0xe3, 0x73, 0xf1, 0xde, 0x77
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
      0xff,
      0x9a,
      0xd0,
      0x4a,
      0x35,
      0x1b,
      0xe4,
      0x52,
      0x36,
      0xdd,
      0x01,
      0x8e,
      0x81,
      0xfe,
      0x8a,
      0x2d
    ] => Some((
      1281,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3b, 0x4a, 0xe7, 0xd3, 0x73, 0xcb, 0x83, 0x4e, 0xfa, 0x8f, 0x3d, 0x29, 0x8c, 0x02, 0x5f, 0x22, 0x59, 0x24,
            0x9b, 0x9f, 0xfc, 0xdb, 0xc9, 0x4f, 0x1b, 0x88, 0xdf, 0x4d, 0xd7, 0x58, 0xa9, 0x98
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
      0x89,
      0xd2,
      0x2f,
      0x02,
      0xac,
      0x14,
      0xf7,
      0x26,
      0x29,
      0xdb,
      0x71,
      0xbe,
      0xd6,
      0xfb,
      0x66,
      0x13
    ] => Some((
      1282,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1d, 0xe6, 0x22, 0xdf, 0x21, 0xc5, 0x0f, 0xa0, 0x9b, 0xef, 0xa4, 0x70, 0x1e, 0xdc, 0x88, 0xae, 0x4a, 0x3b,
            0x27, 0x1e, 0xb6, 0x4d, 0xe0, 0x08, 0x0a, 0xab, 0x75, 0x92, 0xb7, 0x4c, 0x66, 0x24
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
      0x99,
      0xf9,
      0x7f,
      0xb6,
      0xdb,
      0x74,
      0x76,
      0x29,
      0x67,
      0xa7,
      0xb4,
      0xa7,
      0xa3,
      0xa8,
      0x49,
      0x7f
    ] => Some((
      1283,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x81, 0x92, 0xad, 0xaa, 0x39, 0x90, 0x58, 0x23, 0x97, 0x15, 0x8e, 0x7b, 0xb4, 0xa6, 0x20, 0x79, 0x5e, 0xd8,
            0x6d, 0x26, 0xd7, 0x9c, 0x4b, 0x00, 0xaa, 0xc8, 0x44, 0xae, 0x5e, 0x00, 0xcb, 0x90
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
      0xef,
      0x75,
      0xae,
      0xf6,
      0xff,
      0x9f,
      0xfa,
      0x03,
      0x15,
      0xa8,
      0x89,
      0x90,
      0xf5,
      0xaf,
      0xf2,
      0x51
    ] => Some((
      1284,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x66, 0xa9, 0x6b, 0x96, 0x4e, 0x0a, 0x52, 0x2c, 0x48, 0x89, 0x01, 0x6f, 0x22, 0x1a, 0xc8, 0x61, 0x22, 0x48,
            0xea, 0x29, 0x94, 0x19, 0xa7, 0x68, 0xa9, 0xa3, 0xf9, 0x03, 0xc2, 0x6d, 0x1d, 0x3d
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
      0x9e,
      0x00,
      0x2d,
      0x02,
      0x55,
      0x1f,
      0x0b,
      0xe2,
      0x86,
      0x25,
      0x3a,
      0x60,
      0x19,
      0x5f,
      0x6f,
      0xb9
    ] => Some((
      1285,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x47, 0xe7, 0xe8, 0x01, 0x9e, 0x85, 0x68, 0x55, 0xf4, 0xdb, 0x68, 0x5d, 0x9c, 0x09, 0xdf, 0xe5, 0x72, 0xed,
            0x34, 0x62, 0xa0, 0xc4, 0x9c, 0x4e, 0xb0, 0xa4, 0x97, 0x9c, 0xb2, 0x6e, 0x16, 0xda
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
      0x1d,
      0x6e,
      0x58,
      0x57,
      0x97,
      0x24,
      0xed,
      0x79,
      0x45,
      0xa8,
      0x72,
      0xd2,
      0x26,
      0x66,
      0xc0,
      0x75
    ] => Some((
      1286,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x93, 0x0a, 0x51, 0x7b, 0x41, 0x09, 0x60, 0xe6, 0x18, 0x13, 0x78, 0xe7, 0x62, 0x33, 0x08, 0xcc, 0x7a, 0xe8,
            0x5b, 0xe9, 0xd5, 0x0b, 0xcc, 0x15, 0x73, 0x04, 0x2f, 0x09, 0xee, 0x91, 0x79, 0xa1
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
      0xdb,
      0x8f,
      0xa7,
      0x36,
      0x49,
      0x1a,
      0x6f,
      0xb1,
      0x57,
      0x71,
      0x22,
      0x86,
      0xf1,
      0xb5,
      0xd7,
      0xae
    ] => Some((
      1287,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x61, 0x2a, 0x23, 0x08, 0xd5, 0x14, 0xd5, 0xf6, 0x3a, 0xa4, 0x48, 0x4e, 0x33, 0x2e, 0x05, 0xa1, 0x0b, 0x89,
            0x26, 0x27, 0x63, 0x6a, 0xb6, 0x46, 0x85, 0x7a, 0x74, 0x19, 0xed, 0xef, 0xc7, 0xac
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
      0x52,
      0x72,
      0x7d,
      0x9a,
      0x57,
      0xd0,
      0x0d,
      0xee,
      0x47,
      0xf2,
      0xa6,
      0xd6,
      0x8a,
      0x79,
      0x58,
      0x41
    ] => Some((
      1288,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x23, 0x7c, 0x5c, 0x1d, 0x9d, 0xcb, 0x50, 0xe1, 0x29, 0x73, 0xdb, 0x54, 0x2a, 0x41, 0x2b, 0x42, 0xc0, 0x2d,
            0x7f, 0xcc, 0x9c, 0x87, 0x79, 0x72, 0x6d, 0x09, 0xac, 0xc1, 0x70, 0x8b, 0x17, 0x12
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
      0x27,
      0xa9,
      0x42,
      0x06,
      0x92,
      0x5c,
      0xa9,
      0xf9,
      0x57,
      0x7d,
      0xb9,
      0x8c,
      0xdb,
      0xfc,
      0x53,
      0x60
    ] => Some((
      1289,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd3, 0x32, 0x10, 0xe9, 0xf2, 0xe9, 0xfd, 0xa6, 0xcc, 0x1b, 0x75, 0x3c, 0xad, 0x87, 0xa6, 0xda, 0x3d, 0x2e,
            0x2c, 0x21, 0xd2, 0x93, 0x50, 0x72, 0x17, 0xc8, 0x61, 0x59, 0x51, 0x6e, 0xd3, 0x8e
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
      0x8b,
      0xf3,
      0x8f,
      0x8b,
      0x9e,
      0xea,
      0xf0,
      0x89,
      0x15,
      0xd6,
      0x7c,
      0xed,
      0x15,
      0x51,
      0x07,
      0x0d
    ] => Some((
      1290,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4c, 0x94, 0x6a, 0x1e, 0x9b, 0xb7, 0x83, 0xa4, 0x37, 0xe6, 0xdb, 0xb7, 0xcb, 0x53, 0x02, 0xdd, 0x97, 0x9a,
            0x8a, 0xf5, 0xe2, 0x5e, 0xab, 0x6c, 0x8e, 0x34, 0xf2, 0xc6, 0x7c, 0xe9, 0x19, 0x0c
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
      0xa7,
      0x52,
      0x1f,
      0xec,
      0x2a,
      0xfa,
      0x5c,
      0xe0,
      0x3e,
      0xc9,
      0xd3,
      0x68,
      0x36,
      0x98,
      0x21,
      0x5c
    ] => Some((
      1291,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x91, 0x8f, 0x08, 0x6c, 0x43, 0x61, 0x40, 0x8e, 0xbf, 0xf5, 0x6c, 0x42, 0xa0, 0x7c, 0x95, 0xb5, 0x8c, 0x1f,
            0xfb, 0xbb, 0xd2, 0x3b, 0xfd, 0xe8, 0x15, 0xc0, 0x59, 0x5d, 0x16, 0xbd, 0xda, 0xda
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
      0x59,
      0x3c,
      0xab,
      0x33,
      0xc8,
      0xa3,
      0xc1,
      0x2b,
      0xb7,
      0x3d,
      0xe4,
      0x3b,
      0x5b,
      0x6b,
      0x36,
      0xc9
    ] => Some((
      1292,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xec, 0x64, 0x02, 0x7f, 0x2e, 0xcb, 0xbf, 0x2c, 0x4a, 0xe4, 0x1b, 0xbd, 0x96, 0x05, 0xa0, 0x25, 0xb6, 0xa1,
            0xc6, 0x65, 0x87, 0x5b, 0xe2, 0xd1, 0x42, 0xd2, 0x46, 0xed, 0x07, 0x7e, 0xf9, 0x3a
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
      0x0a,
      0xb9,
      0x92,
      0x68,
      0x22,
      0x7d,
      0x8a,
      0x41,
      0x83,
      0x24,
      0x18,
      0x66,
      0xd3,
      0x5b,
      0x8d,
      0x61
    ] => Some((
      1293,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x39, 0x59, 0x4d, 0x6f, 0xb0, 0x00, 0xa9, 0x38, 0xfc, 0xf5, 0x02, 0x10, 0x18, 0xd5, 0x07, 0x9e, 0x99, 0xe2,
            0xa2, 0x9a, 0xd2, 0x92, 0x2e, 0x7d, 0x65, 0xdf, 0xd2, 0x4a, 0x55, 0xe9, 0x3d, 0x44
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
      0xf7,
      0xb2,
      0x60,
      0xcb,
      0xa3,
      0x7b,
      0x3e,
      0x43,
      0xfe,
      0x76,
      0x3d,
      0x41,
      0x50,
      0x86,
      0x9f,
      0x17
    ] => Some((
      1294,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc3, 0x1d, 0xe1, 0xe3, 0x94, 0xd3, 0x12, 0x75, 0xa1, 0xcb, 0xda, 0x74, 0x44, 0xfe, 0xb2, 0x38, 0x1f, 0x77,
            0x16, 0x0c, 0x43, 0x25, 0xba, 0x9d, 0x64, 0x66, 0x8d, 0xd3, 0xb3, 0x84, 0xb2, 0x43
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
      0x98,
      0xcc,
      0x25,
      0x87,
      0x6c,
      0x22,
      0x89,
      0x85,
      0x70,
      0xd3,
      0xc4,
      0x45,
      0xcf,
      0x76,
      0xa1,
      0xe2
    ] => Some((
      1295,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x09, 0x72, 0x5c, 0x9b, 0xbe, 0x97, 0x26, 0x4d, 0x31, 0xdb, 0xe3, 0x44, 0x1e, 0xad, 0xe7, 0x5e, 0x5c, 0xfd,
            0xa0, 0xfe, 0x73, 0x36, 0x30, 0xeb, 0xa3, 0x2e, 0x77, 0x30, 0xbb, 0x92, 0x2b, 0x3f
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
      0x25,
      0x4b,
      0xef,
      0x74,
      0x26,
      0x9c,
      0x90,
      0xd9,
      0x13,
      0x66,
      0xaa,
      0x18,
      0x8f,
      0x85,
      0xf5,
      0x5a
    ] => Some((
      1296,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbb, 0xcb, 0xd1, 0x89, 0x03, 0x99, 0x14, 0x20, 0x79, 0xf6, 0x2f, 0x64, 0x1c, 0x2d, 0x82, 0x2c, 0x6e, 0x3e,
            0x57, 0xe6, 0x52, 0xd5, 0xcf, 0x7d, 0xc2, 0x60, 0x8e, 0xb3, 0x17, 0x2d, 0xf3, 0xec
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
      0xc6,
      0x61,
      0x73,
      0x0b,
      0xf1,
      0x3d,
      0x37,
      0x25,
      0xa8,
      0xa5,
      0x66,
      0xb6,
      0x38,
      0x92,
      0x3b,
      0x39
    ] => Some((
      1297,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x59, 0x75, 0x62, 0x4f, 0xab, 0x00, 0x16, 0xf3, 0x68, 0x4c, 0x21, 0xab, 0x64, 0x00, 0x1b, 0xca, 0x88, 0x19,
            0x81, 0x01, 0x82, 0xc3, 0xa5, 0x07, 0x3c, 0x12, 0xa5, 0x6c, 0x8a, 0x64, 0xe2, 0x9a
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
      0xfe,
      0x39,
      0x8e,
      0xf4,
      0x5f,
      0x11,
      0xd3,
      0x10,
      0xab,
      0x3f,
      0xa4,
      0x2b,
      0xc5,
      0x1a,
      0x6a,
      0xcc
    ] => Some((
      1298,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x29, 0xfe, 0x98, 0x17, 0x5e, 0xf7, 0xf2, 0x3e, 0x3e, 0x46, 0xcf, 0x25, 0xf0, 0x9c, 0x7e, 0x7e, 0x0b, 0x09,
            0x94, 0x26, 0x9f, 0x7c, 0x68, 0x28, 0x10, 0xb9, 0x16, 0x98, 0x24, 0x90, 0x80, 0x37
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
      0x93,
      0x92,
      0x08,
      0xc7,
      0x0d,
      0x43,
      0x47,
      0x6a,
      0x01,
      0x3d,
      0x24,
      0xfe,
      0x64,
      0x54,
      0xa4
    ] => Some((
      1299,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x72, 0xa8, 0xf6, 0x98, 0x4a, 0x12, 0xfe, 0x0c, 0x7c, 0xd5, 0xc1, 0x7b, 0x95, 0x0f, 0x9a, 0xa5, 0x81, 0xd6,
            0x4b, 0x39, 0x2a, 0x0b, 0xf5, 0x55, 0x9c, 0xcc, 0x66, 0x12, 0xa8, 0x05, 0x8a, 0xdd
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
      0xc3,
      0xbe,
      0xe0,
      0x97,
      0xf1,
      0x18,
      0xf8,
      0xaa,
      0x8e,
      0xf2,
      0xda,
      0x92,
      0x8c,
      0xc1,
      0x8d,
      0xee
    ] => Some((
      1300,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xde, 0x38, 0x50, 0x46, 0xd2, 0x87, 0x4e, 0x8b, 0x78, 0xde, 0x7b, 0x7c, 0x20, 0x11, 0x90, 0x07, 0x41, 0x1c,
            0x76, 0x6c, 0x7c, 0xf1, 0x4d, 0x67, 0x33, 0xa1, 0xe9, 0x6a, 0x35, 0x18, 0x7d, 0xf0
          ]
        },
        argument_count: 2,
        result_kind: 1,
        flags: 1,
        reason: 1,
        marshal_status: AN_STATUS_UNSUPPORTED,
        reserved: 0
      }
    )),
    [
      0x55,
      0x7b,
      0xd8,
      0x17,
      0x4c,
      0xdb,
      0x76,
      0x85,
      0xef,
      0x76,
      0xb4,
      0xbb,
      0x4d,
      0x9c,
      0x0b,
      0xc7
    ] => Some((
      1301,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x89, 0x25, 0xe4, 0x44, 0x57, 0x3c, 0x8e, 0xf3, 0x57, 0x45, 0x62, 0x48, 0x90, 0x5a, 0x2f, 0x85, 0x7d, 0x03,
            0x3a, 0xb6, 0x82, 0x70, 0xf1, 0x0b, 0xb9, 0x15, 0x42, 0xa5, 0xc4, 0x27, 0x7a, 0x3e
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
      0x5f,
      0x8f,
      0xfd,
      0xb5,
      0x0d,
      0xcb,
      0x82,
      0x9d,
      0x3a,
      0x78,
      0x61,
      0x11,
      0x08,
      0x41,
      0x24,
      0xcc
    ] => Some((
      1302,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6f, 0x1b, 0xb5, 0x62, 0x15, 0x1b, 0x32, 0x7e, 0xe0, 0x38, 0x17, 0x3b, 0x20, 0x9c, 0x1e, 0x9f, 0x40, 0xec,
            0x54, 0xca, 0x64, 0x32, 0xd9, 0x72, 0xf2, 0x0d, 0xe7, 0x62, 0x69, 0x86, 0xf8, 0x29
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
      0x87,
      0x97,
      0x92,
      0x75,
      0x7a,
      0x83,
      0x40,
      0x4f,
      0x65,
      0x33,
      0x0b,
      0x77,
      0x5f,
      0x74,
      0x1f,
      0x94
    ] => Some((
      1303,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5c, 0xf4, 0xe8, 0x86, 0x50, 0x6f, 0xfc, 0xd4, 0x17, 0x78, 0x27, 0xeb, 0x11, 0xa9, 0x22, 0xd0, 0x1b, 0x63,
            0x60, 0x8b, 0x4d, 0xac, 0x15, 0x09, 0x9a, 0x1d, 0x5b, 0x53, 0x0e, 0xd6, 0x28, 0x5e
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
      0xdf,
      0x02,
      0xa5,
      0xca,
      0x6c,
      0xcd,
      0xf2,
      0xf0,
      0x5d,
      0x6e,
      0x53,
      0x39,
      0x73,
      0x46,
      0x32
    ] => Some((
      1304,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6d, 0xb5, 0x60, 0x11, 0x61, 0x8e, 0xa2, 0x09, 0x15, 0xe3, 0x81, 0x33, 0xee, 0xbe, 0xad, 0x59, 0xb2, 0xd8,
            0x62, 0x67, 0xcf, 0x77, 0xfa, 0x86, 0x4f, 0x0f, 0x38, 0x4b, 0x05, 0x3a, 0x99, 0x87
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
      0xd4,
      0xfa,
      0x9b,
      0x91,
      0x92,
      0xf0,
      0xaa,
      0x3f,
      0x78,
      0x92,
      0xa6,
      0x0a,
      0x29,
      0x8b,
      0x4f,
      0x43
    ] => Some((
      1305,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1a, 0x07, 0x08, 0xdf, 0x89, 0x79, 0xca, 0xcd, 0xa8, 0x63, 0xf3, 0xa8, 0xb8, 0xce, 0x33, 0x4c, 0x7d, 0xfd,
            0xb2, 0x8b, 0xe4, 0x8d, 0xca, 0x3d, 0xc7, 0x0e, 0x4e, 0x11, 0x86, 0x8f, 0x0a, 0x4c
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
      0x72,
      0x6e,
      0x16,
      0x91,
      0xfc,
      0xba,
      0x0e,
      0xec,
      0x3f,
      0x59,
      0xb1,
      0xe4,
      0x3f,
      0x80,
      0xba,
      0xea
    ] => Some((
      1306,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2c, 0x83, 0xa2, 0xf9, 0xf9, 0xa4, 0x45, 0xfc, 0x18, 0xc9, 0x00, 0x98, 0xd2, 0x1b, 0xe4, 0xd6, 0xfd, 0x26,
            0x78, 0xd0, 0xe0, 0x8d, 0x86, 0xe8, 0xac, 0x36, 0xd2, 0x6f, 0x66, 0xb9, 0x7b, 0x8d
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
      0x09,
      0x1e,
      0x36,
      0xc8,
      0x6e,
      0xdd,
      0xd6,
      0x80,
      0x61,
      0x57,
      0x24,
      0x7c,
      0x1b,
      0x47,
      0xee,
      0x19
    ] => Some((
      1307,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6e, 0x4c, 0x53, 0x3f, 0x62, 0x12, 0x92, 0x67, 0x8d, 0x11, 0xf3, 0xf0, 0xa6, 0xd4, 0x5c, 0x4d, 0x06, 0xbc,
            0x31, 0x71, 0xd9, 0xa9, 0xa6, 0xdc, 0x5c, 0x12, 0x05, 0x43, 0x11, 0x97, 0x79, 0x55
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
      0x36,
      0xdd,
      0xfb,
      0x6c,
      0x13,
      0x11,
      0x14,
      0xa9,
      0x7f,
      0x74,
      0xe3,
      0xc4,
      0x31,
      0xed,
      0x0d,
      0xef
    ] => Some((
      1308,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x04, 0x6e, 0x26, 0x11, 0xe1, 0x06, 0x9e, 0xff, 0x2e, 0x35, 0x1a, 0x24, 0x45, 0x6e, 0x3f, 0xd0, 0xbe, 0x83,
            0xbd, 0x6d, 0xd0, 0x1b, 0x8b, 0xdb, 0x1b, 0xd8, 0x54, 0x6d, 0x7a, 0x92, 0x7b, 0x32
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
      0xb2,
      0x1f,
      0x9a,
      0xb4,
      0xb2,
      0x86,
      0x09,
      0xc2,
      0xc0,
      0x6e,
      0xdb,
      0xf6,
      0xe0,
      0x6e,
      0x23,
      0xf7
    ] => Some((
      1309,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xee, 0xe7, 0x31, 0x09, 0x77, 0xc1, 0x3d, 0xb9, 0xe3, 0xaa, 0x4a, 0xf8, 0x53, 0x19, 0x49, 0xf4, 0xab, 0xda,
            0x49, 0xb7, 0x33, 0x84, 0xc7, 0x41, 0xe1, 0x7b, 0x9e, 0x23, 0xee, 0xc5, 0x83, 0x7e
          ]
        },
        argument_count: 0,
        result_kind: 7,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x2c,
      0xc1,
      0xb2,
      0xbb,
      0x26,
      0xda,
      0x99,
      0x8d,
      0x82,
      0x78,
      0x25,
      0xc0,
      0xec,
      0x8c,
      0xcf,
      0x0f
    ] => Some((
      1310,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x44, 0x91, 0xc6, 0xdc, 0x41, 0x15, 0x22, 0xb9, 0xf9, 0xbe, 0x54, 0x7b, 0x56, 0x62, 0x84, 0xf8, 0x78, 0x83,
            0x14, 0xb6, 0xc5, 0xfc, 0xa5, 0x4c, 0x02, 0x92, 0x70, 0x53, 0xa4, 0x9e, 0xeb, 0xc8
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
      0xa0,
      0xa1,
      0xd1,
      0x75,
      0x27,
      0x81,
      0xb2,
      0x62,
      0xa9,
      0xfd,
      0x02,
      0xcc,
      0x5f,
      0xe4,
      0x36,
      0x5c
    ] => Some((
      1311,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3f, 0x43, 0x43, 0x2d, 0x1a, 0x48, 0xd5, 0x58, 0x14, 0xa7, 0xb6, 0x10, 0x9a, 0x78, 0xe8, 0x76, 0x41, 0xbc,
            0xf1, 0x1f, 0x03, 0x7b, 0x87, 0x8e, 0x1e, 0x5b, 0xf8, 0x37, 0x49, 0x48, 0x53, 0x7f
          ]
        },
        argument_count: 0,
        result_kind: 7,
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
    1280 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::memory::IMemoryModule::free_f643ed3d86(
        receiver as *mut crate::native::client::system::memory::IMemoryModule,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1281 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::memory::IMemorySpace::aligned_free_ff9ad04a35(
        receiver as *mut crate::native::client::system::memory::IMemorySpace,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1282 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::memory::IMemorySpace::aligned_malloc_89d22f02ac(
        receiver as *mut crate::native::client::system::memory::IMemorySpace,
        context,
        (check(args, 0, 7, 64)?) as u64,
        (check(args, 1, 7, 64)?) as u64
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1283 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::memory::IMemorySpace::aligned_realloc_99f97fb6db(
        receiver as *mut crate::native::client::system::memory::IMemorySpace,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void,
        (check(args, 1, 7, 64)?) as u64,
        (check(args, 2, 7, 64)?) as u64
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1284 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::memory::IMemorySpace::create_memory_spaces_ef75aef6ff(context)
        .map(|_| value(VALUE_VOID, 0))
        .map_err(status)
    }
    1285 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::memory::IMemorySpace::dtor_9e002d0255(
        receiver as *mut crate::native::client::system::memory::IMemorySpace,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1286 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::memory::IMemorySpace::free_1d6e585797(
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void,
        (check(args, 1, 7, 64)?) as u64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1287 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::memory::IMemorySpace::get_animation_space_db8fa73649(context)
        .map(|result| value(VALUE_ADDRESS, result as u64))
        .map_err(status)
    }
    1288 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::memory::IMemorySpace::get_apricot_space_52727d9a57(context)
        .map(|result| value(VALUE_ADDRESS, result as u64))
        .map_err(status)
    }
    1289 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::memory::IMemorySpace::get_default_space_27a9420692(context)
        .map(|result| value(VALUE_ADDRESS, result as u64))
        .map_err(status)
    }
    1290 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::memory::IMemorySpace::get_memory_module_8bf38f8b9e(
        receiver as *mut crate::native::client::system::memory::IMemorySpace,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1291 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::memory::IMemorySpace::get_sound_space_a7521fec2a(context)
        .map(|result| value(VALUE_ADDRESS, result as u64))
        .map_err(status)
    }
    1292 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::memory::IMemorySpace::get_ui_space_593cab33c8(context)
        .map(|result| value(VALUE_ADDRESS, result as u64))
        .map_err(status)
    }
    1293 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::memory::IMemorySpace::malloc_0ab9926822(
        receiver as *mut crate::native::client::system::memory::IMemorySpace,
        context,
        (check(args, 0, 7, 64)?) as u64,
        (check(args, 1, 7, 64)?) as u64
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1294 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::memory::IMemorySpace::memset_f7b260cba3(
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 7, 64)?) as u64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1295 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::memory::IMemorySpace::static_aligned_free_98cc25876c(
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1296 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::memory::IMemorySpace::static_aligned_malloc_254bef7426(
        context,
        (check(args, 0, 7, 64)?) as u64,
        (check(args, 1, 7, 64)?) as u64
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1297 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::memory::MemoryPool::alloc_c661730bf1(context, (check(args, 0, 7, 64)?) as u64)
        .map(|result| value(VALUE_ADDRESS, result as u64))
        .map_err(status)
    }
    1298 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::memory::MemoryPool::free_fe398ef45f(
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1299 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::system::photo::ScreenShot::instance_15939208c7(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    1300 => Err(AN_STATUS_UNSUPPORTED),
    1301 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::handle::MaterialResourceHandle::load_shpk_files_557bd8174c(
        receiver as *mut crate::native::client::system::resource::handle::MaterialResourceHandle,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    1302 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::handle::MaterialResourceHandle::load_tex_files_5f8ffdb50d(
        receiver as *mut crate::native::client::system::resource::handle::MaterialResourceHandle,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    1303 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::handle::MaterialResourceHandle::prepare_color_table_879792757a(
        receiver as *mut crate::native::client::system::resource::handle::MaterialResourceHandle,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1304 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::handle::MaterialResourceHandle::read_staining_template_48df02a5ca(
        receiver as *mut crate::native::client::system::resource::handle::MaterialResourceHandle,
        context,
        (check(args, 0, 11, 8)?) as *mut u16,
        (check(args, 1, 1, 8)?) as u8,
        (check(args, 2, 11, 8)?) as *mut crate::native::interop::framework::Half,
        (check(args, 3, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1305 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::handle::ModelResourceHandle::load_materials_d4fa9b9192(
        receiver as *mut crate::native::client::system::resource::handle::ModelResourceHandle,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1306 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::handle::ResourceHandle::close_726e1691fc(
        receiver as *mut crate::native::client::system::resource::handle::ResourceHandle,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1307 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::handle::ResourceHandle::dec_ref_091e36c86e(
        receiver as *mut crate::native::client::system::resource::handle::ResourceHandle,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1308 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::handle::ResourceHandle::finish_load_36ddfb6c13(
        receiver as *mut crate::native::client::system::resource::handle::ResourceHandle,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::file::FileDescriptor,
        (check(args, 1, 1, 8)?) as u8,
        (check(args, 2, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1309 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::handle::ResourceHandle::get_blob_alignment_b21f9ab4b2(
        receiver as *mut crate::native::client::system::resource::handle::ResourceHandle,
        context
      )
      .map(|result| value(7, result as u64))
      .map_err(status)
    }
    1310 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::handle::ResourceHandle::get_data_2cc1b2bb26(
        receiver as *mut crate::native::client::system::resource::handle::ResourceHandle,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1311 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::handle::ResourceHandle::get_handle_size_a0a1d17527(
        receiver as *mut crate::native::client::system::resource::handle::ResourceHandle,
        context
      )
      .map(|result| value(7, result as u64))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
