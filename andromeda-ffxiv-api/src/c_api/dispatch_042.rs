use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x0c,
      0x4a,
      0xf3,
      0x03,
      0x9a,
      0xd3,
      0x23,
      0x35,
      0xe6,
      0x77,
      0xab,
      0xc0,
      0x4c,
      0x66,
      0xe3,
      0x56
    ] => Some((
      1344,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x98, 0x8c, 0x8c, 0x2b, 0xac, 0x45, 0xc8, 0x07, 0x16, 0x59, 0x45, 0xee, 0xe7, 0xd6, 0x82, 0xaa, 0x60, 0x70,
            0x80, 0x5c, 0xa5, 0x19, 0xae, 0xc7, 0x3b, 0x82, 0xb3, 0xa4, 0x59, 0x06, 0x63, 0x3e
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
      0x60,
      0x25,
      0x03,
      0x16,
      0x43,
      0xc9,
      0x51,
      0x54,
      0x86,
      0xf7,
      0x7e,
      0x8f,
      0xf9,
      0xe8,
      0x19,
      0x6a
    ] => Some((
      1345,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf2, 0xa9, 0x64, 0x77, 0xd9, 0x4b, 0xea, 0xf3, 0xeb, 0xbc, 0xb9, 0x26, 0xef, 0xf8, 0xbb, 0x65, 0xf2, 0xd5,
            0xdb, 0x87, 0xfe, 0x43, 0xb5, 0x6c, 0x2c, 0x3a, 0x3a, 0xe3, 0x84, 0x3a, 0x35, 0x6a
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
      0x80,
      0xf5,
      0xce,
      0x20,
      0x2c,
      0x55,
      0x3d,
      0xf5,
      0xa6,
      0x65,
      0x99,
      0xb6,
      0x48,
      0x8b,
      0xfc,
      0x11
    ] => Some((
      1346,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8c, 0x3c, 0x29, 0x18, 0x60, 0x30, 0x28, 0xbe, 0x1d, 0xb7, 0x08, 0xed, 0x53, 0x1b, 0xc0, 0x62, 0x98, 0xf9,
            0x39, 0xf6, 0xab, 0x98, 0x93, 0xc1, 0xed, 0xea, 0xb9, 0x8b, 0x04, 0x8d, 0xcf, 0x16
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
      0x7c,
      0x79,
      0x00,
      0x72,
      0x9d,
      0x82,
      0x5b,
      0x51,
      0x27,
      0xb4,
      0xc6,
      0x42,
      0x13,
      0x41,
      0x10,
      0x73
    ] => Some((
      1347,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa4, 0x03, 0xf5, 0x70, 0xca, 0x76, 0x2c, 0xd6, 0x45, 0xd4, 0x21, 0x5f, 0x09, 0x3a, 0xf3, 0xd8, 0xad, 0xcf,
            0xee, 0x85, 0x2f, 0x81, 0xc9, 0xe4, 0x82, 0xaf, 0x0c, 0x82, 0x89, 0x69, 0xe8, 0xae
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
      0x4f,
      0xb9,
      0x4b,
      0x3c,
      0x14,
      0x54,
      0x3f,
      0x99,
      0xd5,
      0x10,
      0x62,
      0xb7,
      0x44,
      0x27,
      0x73,
      0x0f
    ] => Some((
      1348,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x20, 0xd1, 0xff, 0x55, 0x9c, 0xd3, 0x17, 0xd1, 0x42, 0x2a, 0xf4, 0x77, 0x04, 0x8e, 0x74, 0x33, 0xfc, 0xb9,
            0x24, 0x21, 0x53, 0xc0, 0xe1, 0x32, 0xfa, 0x5c, 0x80, 0x63, 0x2d, 0xf7, 0xdf, 0xa7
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
      0x7b,
      0x0f,
      0xbb,
      0xe8,
      0xef,
      0x69,
      0x75,
      0x70,
      0x1b,
      0xd0,
      0x6c,
      0x70,
      0x44,
      0xee,
      0xd2
    ] => Some((
      1349,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x73, 0x3f, 0x65, 0xcc, 0xec, 0x5c, 0x00, 0xf4, 0x27, 0xd8, 0x17, 0xce, 0x07, 0x0e, 0xfe, 0xa2, 0xc5, 0x8f,
            0xc2, 0xe5, 0x0e, 0x62, 0xf5, 0x19, 0x2c, 0x56, 0xe9, 0xd1, 0x70, 0x38, 0x24, 0xf9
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
      0xaf,
      0xfb,
      0x00,
      0xc4,
      0xf0,
      0x0d,
      0x79,
      0xd8,
      0xeb,
      0xd8,
      0xad,
      0x86,
      0xfe,
      0x5e,
      0x51,
      0x68
    ] => Some((
      1350,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3e, 0x5e, 0xe6, 0x9d, 0x68, 0x69, 0x3d, 0xbe, 0x5d, 0x96, 0xc3, 0xa0, 0x06, 0x7b, 0x8d, 0x50, 0xe3, 0xbb,
            0x66, 0x4b, 0xd0, 0x13, 0x9e, 0xae, 0xc1, 0x3d, 0xd7, 0xe6, 0xe5, 0x5b, 0xec, 0x77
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
      0x9c,
      0xab,
      0xd4,
      0xf5,
      0xf3,
      0x56,
      0x5c,
      0x72,
      0xae,
      0x2d,
      0xf3,
      0x17,
      0xaf,
      0x93,
      0x8a,
      0x73
    ] => Some((
      1351,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x32, 0xb8, 0x52, 0xd7, 0x87, 0x76, 0x19, 0x70, 0xf0, 0x26, 0xee, 0x9d, 0xed, 0xec, 0xf8, 0xb2, 0xc2, 0xd5,
            0x29, 0x8b, 0x83, 0xed, 0xa8, 0xbd, 0xfa, 0x68, 0x06, 0x97, 0x41, 0x11, 0xb5, 0xa3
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
      0x35,
      0xe6,
      0xe8,
      0xcf,
      0xf0,
      0xcb,
      0x86,
      0xf5,
      0x84,
      0xfc,
      0x7c,
      0x0a,
      0xa8,
      0x45,
      0xb6,
      0x2b
    ] => Some((
      1352,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x24, 0xcc, 0x26, 0x93, 0x44, 0x82, 0xdf, 0xb5, 0x50, 0xa5, 0x97, 0x5d, 0x25, 0x10, 0xe5, 0x50, 0x31, 0x63,
            0x48, 0xa8, 0xe2, 0xe0, 0x5f, 0x44, 0xf4, 0xb4, 0x3d, 0x5b, 0x77, 0xbd, 0x30, 0x74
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
      0x67,
      0xb3,
      0xd7,
      0xa2,
      0xee,
      0x67,
      0xb7,
      0x11,
      0x64,
      0x0e,
      0x06,
      0x3e,
      0xc6,
      0xe7,
      0x2e,
      0xfd
    ] => Some((
      1353,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe8, 0x13, 0x83, 0xb2, 0x4e, 0x6f, 0x39, 0xe3, 0xa8, 0xf0, 0x12, 0x81, 0x50, 0x80, 0x1d, 0x92, 0x75, 0xe5,
            0x7d, 0x3e, 0xc1, 0x6b, 0xce, 0xed, 0xc1, 0xb0, 0xf9, 0x58, 0x49, 0x16, 0x3b, 0xfe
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
      0x0e,
      0x63,
      0x5c,
      0x9e,
      0xb8,
      0xfb,
      0xef,
      0x68,
      0x74,
      0x46,
      0xcd,
      0xb7,
      0xc4,
      0x1e,
      0xa4
    ] => Some((
      1354,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1d, 0x8d, 0xfe, 0x10, 0x50, 0x57, 0xd2, 0x18, 0xea, 0x0b, 0xce, 0x87, 0xc2, 0x50, 0xe7, 0x39, 0x91, 0x1a,
            0xe5, 0x4c, 0x66, 0x2b, 0xee, 0x71, 0x3a, 0xf6, 0x7c, 0xd2, 0x1c, 0x5f, 0x07, 0xc9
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
      0xd4,
      0x0a,
      0x22,
      0xd0,
      0x8e,
      0xab,
      0x18,
      0xe4,
      0x5c,
      0x4b,
      0x57,
      0x86,
      0xc3,
      0xf0,
      0xfd,
      0x4b
    ] => Some((
      1355,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb1, 0x50, 0x57, 0x33, 0x95, 0xdf, 0x2e, 0xa5, 0xb1, 0x0f, 0x9f, 0xdb, 0x72, 0x5a, 0xc9, 0x66, 0x24, 0x07,
            0x8d, 0x57, 0xd5, 0x72, 0x9b, 0x55, 0x6a, 0x82, 0x4f, 0xd9, 0x2c, 0x0c, 0xfd, 0xbf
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
      0x2e,
      0xe5,
      0x70,
      0xdb,
      0x3d,
      0x84,
      0x53,
      0x8b,
      0x61,
      0x80,
      0x90,
      0xc9,
      0x29,
      0xc6,
      0x6e,
      0x4b
    ] => Some((
      1356,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5d, 0xb0, 0x00, 0x71, 0xca, 0xe6, 0x3d, 0xc2, 0x25, 0x3f, 0x8a, 0x88, 0x8d, 0xf8, 0x29, 0xa4, 0xb2, 0xff,
            0x05, 0x2f, 0x83, 0x01, 0x39, 0xfa, 0xdc, 0xd4, 0x3e, 0x2f, 0xd8, 0x06, 0x95, 0x8b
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
      0x74,
      0x3b,
      0xb7,
      0x73,
      0x2e,
      0x78,
      0xfa,
      0x65,
      0x49,
      0xf3,
      0x29,
      0x3b,
      0xce,
      0x74,
      0xf6,
      0x47
    ] => Some((
      1357,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x50, 0xbf, 0x2f, 0x64, 0xda, 0x62, 0x04, 0xe8, 0xbb, 0x5f, 0xa8, 0x3d, 0xa2, 0x62, 0x5a, 0xc3, 0xee, 0xb6,
            0x6e, 0xea, 0x95, 0x85, 0x33, 0xe5, 0x99, 0xad, 0x76, 0xda, 0x27, 0x93, 0xa1, 0xac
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
      0x38,
      0x3a,
      0x5d,
      0xe8,
      0x58,
      0x5f,
      0x3e,
      0x97,
      0x04,
      0x04,
      0x9f,
      0x19,
      0xb5,
      0x09,
      0xa1,
      0xe6
    ] => Some((
      1358,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x05, 0x19, 0xa8, 0x36, 0xf9, 0x1f, 0xd4, 0xb6, 0xb1, 0x06, 0x7c, 0xe5, 0x76, 0x85, 0xdd, 0x1e, 0x5c, 0x83,
            0xa1, 0x1c, 0xa4, 0xaa, 0x5a, 0x8c, 0xfe, 0x2f, 0xf7, 0xf1, 0x99, 0xff, 0xae, 0x88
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
      0x46,
      0x83,
      0x9f,
      0xa3,
      0xd7,
      0xf3,
      0xbe,
      0xef,
      0xa3,
      0xa4,
      0x8b,
      0xdc,
      0x2e,
      0x66,
      0x1a,
      0xcd
    ] => Some((
      1359,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x01, 0x20, 0x6b, 0xde, 0x65, 0x7d, 0x8c, 0x95, 0x16, 0x61, 0x04, 0x6a, 0xdd, 0xa9, 0x93, 0xd7, 0xca, 0x29,
            0x46, 0xb0, 0x68, 0x07, 0xce, 0x14, 0x26, 0xbc, 0xb6, 0xa9, 0x8f, 0xf5, 0x65, 0x00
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
      0x40,
      0xbd,
      0xb3,
      0x57,
      0x5a,
      0xe2,
      0xd3,
      0x4b,
      0x3c,
      0x13,
      0x08,
      0x97,
      0xea,
      0xca,
      0xa9,
      0x63
    ] => Some((
      1360,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x22, 0xdc, 0x8b, 0xf6, 0x22, 0xbe, 0xaf, 0xb0, 0xea, 0x8e, 0xda, 0x96, 0x27, 0x9e, 0x7c, 0x81, 0x61, 0xd8,
            0xe9, 0x6b, 0x3f, 0xb6, 0xbb, 0x8c, 0x89, 0x42, 0x4d, 0x4e, 0xe9, 0x95, 0x10, 0x74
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
      0x2c,
      0x54,
      0x32,
      0x94,
      0x5d,
      0xee,
      0xd1,
      0x8d,
      0xe1,
      0x2a,
      0x71,
      0x76,
      0x9b,
      0x57,
      0x95,
      0xc2
    ] => Some((
      1361,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8d, 0x94, 0x0b, 0xbc, 0xad, 0xb1, 0x58, 0x28, 0x4b, 0x18, 0xdd, 0x7d, 0x42, 0x57, 0x3e, 0x8e, 0x3b, 0x37,
            0x83, 0x38, 0x54, 0x2e, 0x19, 0x10, 0x74, 0x65, 0xd9, 0xf3, 0xa8, 0x81, 0x7f, 0xe6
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
      0xbb,
      0x89,
      0x51,
      0x1d,
      0x77,
      0x5c,
      0xa1,
      0x97,
      0xfb,
      0xb6,
      0x29,
      0xd9,
      0xf7,
      0xa2,
      0xc7,
      0x04
    ] => Some((
      1362,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6d, 0x7b, 0x10, 0x71, 0x7a, 0xc8, 0xd9, 0x78, 0xfa, 0xc6, 0x25, 0x43, 0x06, 0x74, 0x96, 0xbe, 0xc7, 0xbb,
            0xb6, 0xa0, 0xb3, 0xf1, 0x8d, 0x78, 0xf0, 0xf0, 0x12, 0x94, 0x3d, 0x16, 0x14, 0xbe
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
      0x46,
      0x83,
      0x65,
      0x97,
      0x46,
      0x58,
      0x36,
      0xfd,
      0x97,
      0xb8,
      0xdd,
      0xe7,
      0x30,
      0x9b,
      0x51,
      0xd7
    ] => Some((
      1363,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb7, 0xcb, 0x73, 0x47, 0xc9, 0x91, 0x2b, 0xb9, 0xd6, 0x14, 0x11, 0xd4, 0xfc, 0x6a, 0x0e, 0x0a, 0x33, 0xc2,
            0xc5, 0x20, 0x8c, 0xb8, 0x2d, 0x1a, 0x23, 0x91, 0x19, 0x62, 0x5e, 0x1c, 0xba, 0x2d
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
      0x17,
      0x3e,
      0x5e,
      0x4a,
      0xb5,
      0x84,
      0xd5,
      0x04,
      0xa9,
      0xbf,
      0xb4,
      0xf1,
      0xc2,
      0x28,
      0xaf,
      0x12
    ] => Some((
      1364,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x69, 0x13, 0xe5, 0x38, 0xb1, 0x39, 0xad, 0x8f, 0x2c, 0x5c, 0x1d, 0x98, 0x69, 0xd3, 0x82, 0x96, 0xe4, 0x07,
            0x49, 0x7f, 0x21, 0xe4, 0x89, 0x0d, 0xa4, 0xa3, 0x57, 0xe4, 0x22, 0x1b, 0x7f, 0x6b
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
      0x96,
      0xd1,
      0x30,
      0xd3,
      0x51,
      0xf8,
      0xd2,
      0xec,
      0xdf,
      0x6e,
      0x62,
      0xaa,
      0x11,
      0xad,
      0xe3
    ] => Some((
      1365,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x08, 0x1d, 0xfd, 0x31, 0x5e, 0xd3, 0xab, 0xdd, 0xa3, 0xbf, 0x9e, 0xc6, 0xb0, 0x85, 0xc5, 0xf6, 0x5a, 0xcb,
            0x1e, 0x95, 0x63, 0x15, 0x3a, 0x67, 0xd5, 0x5b, 0x84, 0x2d, 0xd4, 0xbb, 0xd4, 0x25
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
      0x26,
      0xfb,
      0xae,
      0x4a,
      0xba,
      0xf1,
      0x3e,
      0x83,
      0x7b,
      0x87,
      0x11,
      0xd3,
      0x1b,
      0x82,
      0x37,
      0xed
    ] => Some((
      1366,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbc, 0x00, 0x7e, 0xa3, 0x23, 0xae, 0x3f, 0x39, 0x59, 0xbe, 0x53, 0xb5, 0xc6, 0xd4, 0x15, 0x98, 0xf5, 0x12,
            0x9e, 0x39, 0xb0, 0xe5, 0x30, 0x19, 0xd5, 0x06, 0x83, 0xb8, 0xe3, 0x43, 0x0b, 0x2b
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
      0x22,
      0xc9,
      0xad,
      0x33,
      0x18,
      0xeb,
      0x09,
      0x96,
      0xac,
      0x08,
      0xde,
      0xfe,
      0x29,
      0x9a,
      0xe3,
      0x74
    ] => Some((
      1367,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfe, 0xd1, 0xdb, 0x7e, 0xde, 0x22, 0xc6, 0xaa, 0xe7, 0x2c, 0x8d, 0x67, 0xc7, 0x8e, 0xed, 0x0c, 0x56, 0xb7,
            0x81, 0x70, 0x78, 0x9d, 0x1d, 0xeb, 0xc1, 0x43, 0x31, 0x34, 0xc7, 0x20, 0xe9, 0xfa
          ]
        },
        argument_count: 3,
        result_kind: 8,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xb3,
      0x95,
      0xdc,
      0xdd,
      0xe0,
      0x28,
      0x33,
      0x21,
      0x63,
      0xd1,
      0x7d,
      0xf6,
      0x20,
      0xba,
      0x46,
      0xdc
    ] => Some((
      1368,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8e, 0x46, 0x16, 0xe1, 0x9d, 0xed, 0xe2, 0x20, 0x0a, 0x06, 0x15, 0x21, 0x39, 0x52, 0xec, 0x03, 0xcb, 0xdc,
            0x14, 0x6e, 0xf1, 0x77, 0xca, 0xa4, 0x68, 0xd3, 0x6b, 0xcf, 0x14, 0x7b, 0xa4, 0xda
          ]
        },
        argument_count: 3,
        result_kind: 8,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xe3,
      0x83,
      0x8b,
      0xd1,
      0xdb,
      0xb0,
      0x0d,
      0xe9,
      0x8a,
      0x93,
      0x57,
      0xc4,
      0x2d,
      0x69,
      0x68,
      0xdc
    ] => Some((
      1369,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbe, 0xad, 0x41, 0x40, 0xd5, 0xe7, 0xa7, 0x37, 0x5f, 0x0b, 0xc3, 0x76, 0x99, 0x6a, 0xb8, 0x2b, 0x15, 0xe8,
            0x0b, 0x0e, 0xa2, 0xa4, 0x53, 0x75, 0xe2, 0x60, 0x92, 0x55, 0xa4, 0xcb, 0x1d, 0x5c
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
      0xa0,
      0x82,
      0x31,
      0xc5,
      0x32,
      0x2d,
      0xce,
      0xd0,
      0x35,
      0x3d,
      0xb2,
      0x19,
      0x49,
      0x62,
      0x14,
      0x35
    ] => Some((
      1370,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x36, 0x62, 0x95, 0x8f, 0x2d, 0x5d, 0x29, 0x9a, 0x90, 0x5a, 0xd8, 0xdd, 0x55, 0xba, 0x00, 0xca, 0x0b, 0xec,
            0x4e, 0x36, 0xec, 0xc8, 0xa6, 0x73, 0xed, 0x7a, 0x68, 0x8b, 0x88, 0xf1, 0xb2, 0xe9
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
      0x94,
      0xab,
      0x88,
      0x04,
      0x0f,
      0x03,
      0x7c,
      0x7a,
      0x70,
      0xd8,
      0x6b,
      0xec,
      0xf2,
      0xba,
      0xcc,
      0x83
    ] => Some((
      1371,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf7, 0x33, 0x12, 0xe9, 0x2f, 0x9f, 0xfd, 0x6f, 0x05, 0xb4, 0x1f, 0xac, 0x76, 0x8e, 0xe5, 0xa5, 0x07, 0xdc,
            0x3d, 0xc2, 0x87, 0x34, 0x16, 0xbc, 0xa8, 0xf1, 0xc1, 0x9a, 0x88, 0xff, 0x68, 0xf6
          ]
        },
        argument_count: 2,
        result_kind: 8,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x6a,
      0x09,
      0x97,
      0xad,
      0xf0,
      0x87,
      0x0e,
      0xda,
      0xff,
      0x64,
      0x4c,
      0x5d,
      0xdd,
      0x78,
      0x21,
      0xdf
    ] => Some((
      1372,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9f, 0xed, 0x94, 0x84, 0x15, 0x79, 0xc3, 0x29, 0x4d, 0xf7, 0xbb, 0x3e, 0x0c, 0xc4, 0xbe, 0x4c, 0xca, 0x61,
            0x35, 0xce, 0x05, 0xeb, 0xf3, 0x03, 0x67, 0x4f, 0x60, 0x20, 0x0d, 0xd0, 0x4d, 0x22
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
      0x1c,
      0x5e,
      0x8d,
      0x70,
      0x57,
      0x10,
      0x52,
      0xf1,
      0xe6,
      0x7a,
      0x62,
      0x4d,
      0x26,
      0x3d,
      0xf6,
      0x37
    ] => Some((
      1373,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0c, 0x3b, 0xbc, 0x25, 0xfb, 0xf3, 0xa0, 0x1f, 0xb5, 0xb5, 0xbb, 0xf6, 0x7f, 0x4b, 0xe7, 0xce, 0x92, 0x23,
            0xa0, 0xc6, 0x20, 0xc9, 0xdc, 0x49, 0x9d, 0xef, 0x39, 0xc3, 0x7b, 0x25, 0x08, 0x53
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
      0x9c,
      0x6b,
      0x1f,
      0x37,
      0xb1,
      0x29,
      0x55,
      0x03,
      0x9d,
      0xdb,
      0xcc,
      0x00,
      0x7a,
      0x57,
      0x89,
      0xae
    ] => Some((
      1374,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x97, 0xc4, 0xae, 0xdb, 0x81, 0x68, 0xbc, 0x4a, 0x65, 0x44, 0xe3, 0xbb, 0x60, 0x1b, 0xe0, 0x82, 0xf8, 0x4e,
            0xef, 0x26, 0x12, 0x00, 0x2f, 0x5d, 0x2f, 0xcc, 0x56, 0x53, 0xe6, 0x06, 0xaa, 0x8a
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
      0x7f,
      0x37,
      0xc0,
      0xdf,
      0x76,
      0xed,
      0x9f,
      0x9c,
      0x2d,
      0x40,
      0xc0,
      0xfa,
      0x12,
      0x49,
      0x4b,
      0xa5
    ] => Some((
      1375,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x51, 0xc6, 0x5c, 0x91, 0x6d, 0x3d, 0xb6, 0x84, 0xef, 0xcb, 0xae, 0x15, 0x34, 0x0e, 0x37, 0x41, 0x99, 0x8f,
            0x3a, 0x72, 0x4c, 0x73, 0x42, 0xf9, 0xca, 0x27, 0x8e, 0xfd, 0xa3, 0x13, 0xde, 0xe8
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
    1344 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::scheduler::clip::BaseClip::publish_0c4af3039a(
        receiver as *mut crate::native::client::system::scheduler::clip::BaseClip,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1345 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::scheduler::clip::BaseClip::resolve_text_6025031643(
        receiver as *mut crate::native::client::system::scheduler::clip::BaseClip,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1346 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::scheduler::clip::InstanceContentTextClip::open_or_update_talk_subtitle_80f5ce202c(
        receiver as *mut crate::native::client::system::scheduler::clip::InstanceContentTextClip,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::AtkValue,
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1347 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::scheduler::clip::InstanceContentTextClip::update_talk_subtitle_layout_7c7900729d(
        receiver as *mut crate::native::client::system::scheduler::clip::InstanceContentTextClip,
        context,
        (check(args, 0, 11, 8)?) as *mut f32,
        (check(args, 1, 11, 8)?) as *mut f32,
        (check(args, 2, 11, 8)?) as *mut f32,
        (check(args, 3, 11, 8)?) as *mut f32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1348 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::scheduler::instance::LayoutReferenceObject::get_layout_instance1_4fb94b3c14(
        receiver as *mut crate::native::client::system::scheduler::instance::LayoutReferenceObject,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1349 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::scheduler::instance::LayoutReferenceObject::get_layout_instance2_de7b0fbbe8(
        receiver as *mut crate::native::client::system::scheduler::instance::LayoutReferenceObject,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1350 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::scheduler::instance::LayoutReferenceObject::get_parent_instance1_affb00c4f0(
        receiver as *mut crate::native::client::system::scheduler::instance::LayoutReferenceObject,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1351 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::scheduler::instance::LayoutReferenceObject::get_parent_instance2_9cabd4f5f3(
        receiver as *mut crate::native::client::system::scheduler::instance::LayoutReferenceObject,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1352 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::scheduler::instance::LayoutSharedGroupObject::insert_object_35e6e8cff0(
        receiver as *mut crate::native::client::system::scheduler::instance::LayoutSharedGroupObject,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::layout_engine::ILayoutInstance
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1353 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::scheduler::resource::SchedulerResource::get_resource_data_67b3d7a2ee(
        receiver as *mut crate::native::client::system::scheduler::resource::SchedulerResource,
        context,
        (check(args, 0, 11, 8)?) as *mut u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1354 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::system::scheduler::resource::SchedulerResourceManagement::instance_f90e635c9e(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    1355 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::scheduler::ScheduleManagement::create_cut_scene_controller_d40a22d08e(
        receiver as *mut crate::native::client::system::scheduler::ScheduleManagement,
        context,
        (check(args, 0, 11, 8)?) as *mut u8,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1356 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::system::scheduler::ScheduleManagement::instance_2ee570db3d(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    1357 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::scheduler::ScheduleManagement::is_cut_scene_playing_743bb7732e(
        receiver as *mut crate::native::client::system::scheduler::ScheduleManagement,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1358 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::system::streaming::StreamingPlayer::instance_383a5de858(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    1359 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::string::Utf8String::clear_46839fa3d7(
        receiver as *mut crate::native::client::system::string::Utf8String,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1360 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::string::Utf8String::concat_40bdb3575a(
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 2, 11, 8)?) as *mut crate::native::client::system::string::Utf8String
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1361 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::string::Utf8String::copy_2c5432945d(
        receiver as *mut crate::native::client::system::string::Utf8String,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1362 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::string::Utf8String::copy_sub_str_to_bb89511d77(
        receiver as *mut crate::native::client::system::string::Utf8String,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 1, 7, 64)?) as u64,
        (check(args, 2, 8, 64)?) as i64
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1363 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::string::Utf8String::ctor__from_sequence_4683659746(
        receiver as *mut crate::native::client::system::string::Utf8String,
        context,
        (check(args, 0, 11, 8)?) as *mut u8,
        (check(args, 1, 11, 8)?) as usize
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1364 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::string::Utf8String::ctor_173e5e4ab5(
        receiver as *mut crate::native::client::system::string::Utf8String,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1365 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::string::Utf8String::dtor_4996d130d3(
        receiver as *mut crate::native::client::system::string::Utf8String,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1366 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::string::Utf8String::equal_to_26fbae4aba(
        receiver as *mut crate::native::client::system::string::Utf8String,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1367 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::string::Utf8String::find_first_of_22c9ad3318(
        receiver as *mut crate::native::client::system::string::Utf8String,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 1, 7, 64)?) as u64,
        (check_bool(args, 2)?) as u8
      )
      .map(|result| value(8, result as u64))
      .map_err(status)
    }
    1368 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::string::Utf8String::find_last_of_b395dcdde0(
        receiver as *mut crate::native::client::system::string::Utf8String,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 1, 7, 64)?) as u64,
        (check_bool(args, 2)?) as u8
      )
      .map(|result| value(8, result as u64))
      .map_err(status)
    }
    1369 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::string::Utf8String::get_char_at_e3838bd1db(
        receiver as *mut crate::native::client::system::string::Utf8String,
        context,
        (check(args, 0, 7, 64)?) as u64
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    1370 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::string::Utf8String::get_parts_a08231c532(
        receiver as *mut crate::native::client::system::string::Utf8String,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1371 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::string::Utf8String::index_of_94ab88040f(
        receiver as *mut crate::native::client::system::string::Utf8String,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 1, 7, 64)?) as u64
      )
      .map(|result| value(8, result as u64))
      .map_err(status)
    }
    1372 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::string::Utf8String::replace_6a0997adf0(
        receiver as *mut crate::native::client::system::string::Utf8String,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::system::string::Utf8String
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1373 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::string::Utf8String::sub_str_1c5e8d7057(
        receiver as *mut crate::native::client::system::string::Utf8String,
        context,
        (check(args, 0, 11, 8)?) as isize,
        (check(args, 1, 7, 64)?) as u64,
        (check(args, 2, 8, 64)?) as i64
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1374 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::string::Utf8String::to_integer_9c6b1f37b1(
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1375 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::string::Utf8String::to_lower_7f37c0df76(
        receiver as *mut crate::native::client::system::string::Utf8String,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
