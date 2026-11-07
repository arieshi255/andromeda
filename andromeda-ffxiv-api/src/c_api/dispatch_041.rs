use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xf9,
      0xf2,
      0x87,
      0xaa,
      0x95,
      0x48,
      0x9d,
      0xe5,
      0x6d,
      0x9e,
      0x10,
      0x32,
      0x34,
      0xe2,
      0xee,
      0xae
    ] => Some((
      1312,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd6, 0xd4, 0xb3, 0x44, 0x23, 0xf6, 0x53, 0x98, 0xb9, 0xd8, 0x16, 0x68, 0xd9, 0xab, 0x70, 0xab, 0x63, 0xbe,
            0x0c, 0x4a, 0x39, 0x3d, 0x0d, 0xbb, 0xdc, 0x4e, 0x4b, 0xe8, 0x6e, 0xda, 0xd0, 0xef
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
      0xc1,
      0xab,
      0xad,
      0x25,
      0x1b,
      0xce,
      0x52,
      0xfe,
      0x2f,
      0xb5,
      0x65,
      0xe7,
      0x80,
      0x29,
      0xf9,
      0x82
    ] => Some((
      1313,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc7, 0x6f, 0xa2, 0xf6, 0xba, 0xfe, 0xbf, 0x36, 0xf6, 0xf4, 0x52, 0xc8, 0x99, 0x04, 0xa3, 0xbf, 0x16, 0x8a,
            0x40, 0xfd, 0xf1, 0xa2, 0xe6, 0xfc, 0xf6, 0x05, 0xe5, 0x94, 0x88, 0xba, 0xd8, 0xcd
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
      0x65,
      0xba,
      0x7c,
      0xb5,
      0x07,
      0x41,
      0x1e,
      0xeb,
      0xa6,
      0x8f,
      0x90,
      0x25,
      0x3c,
      0x93,
      0xca,
      0xe1
    ] => Some((
      1314,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc9, 0xc6, 0xa2, 0xc5, 0xd9, 0x20, 0x79, 0xdd, 0xf9, 0x2c, 0xfc, 0xc3, 0xa1, 0xcc, 0x09, 0x0c, 0x14, 0xce,
            0x3c, 0x06, 0x6a, 0xeb, 0xb8, 0x0c, 0x2a, 0x09, 0x15, 0x7a, 0xfe, 0x62, 0x6b, 0xf6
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
      0xbf,
      0x7e,
      0xf1,
      0x03,
      0x76,
      0x98,
      0x8a,
      0x0c,
      0xc0,
      0x8e,
      0x59,
      0x7f,
      0x6a,
      0xec,
      0x8e,
      0xbb
    ] => Some((
      1315,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x99, 0xf6, 0xd2, 0xd9, 0xe7, 0x5b, 0x49, 0x16, 0x58, 0x01, 0x96, 0x3d, 0xa0, 0x22, 0x3f, 0x13, 0x66, 0xa7,
            0xcb, 0xfe, 0x45, 0x19, 0x5c, 0x49, 0xa9, 0xa5, 0x7f, 0xd3, 0xa7, 0x0e, 0xea, 0x75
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
      0xdc,
      0x16,
      0xf4,
      0x6d,
      0xf2,
      0xc1,
      0x2a,
      0x08,
      0xa3,
      0x5c,
      0x61,
      0x86,
      0x26,
      0x4a,
      0x86,
      0x10
    ] => Some((
      1316,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x20, 0x21, 0x7a, 0x78, 0xe9, 0x3f, 0xb4, 0x1c, 0xb6, 0x05, 0xe3, 0x93, 0x64, 0x36, 0x4f, 0x81, 0x98, 0x13,
            0x1d, 0x7f, 0x94, 0xa2, 0x06, 0xe6, 0x59, 0x9e, 0x21, 0x27, 0xda, 0x9c, 0x42, 0xef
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
      0x09,
      0x05,
      0x10,
      0x35,
      0x14,
      0x31,
      0xcc,
      0x08,
      0xec,
      0xc3,
      0x30,
      0xe8,
      0x1e,
      0x0e,
      0x40,
      0x8d
    ] => Some((
      1317,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0a, 0xe9, 0x60, 0xa3, 0xe2, 0x72, 0xb4, 0xa3, 0xe4, 0x77, 0x42, 0x98, 0xad, 0x60, 0xe4, 0xb0, 0xf5, 0x8a,
            0xd5, 0xa2, 0xb6, 0xa7, 0x71, 0xe3, 0x29, 0x90, 0x2f, 0x8f, 0xf4, 0x53, 0x8f, 0x5c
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
      0x8c,
      0x49,
      0x11,
      0xc3,
      0x8d,
      0x42,
      0x62,
      0xa1,
      0x2c,
      0x8a,
      0xfb,
      0x18,
      0xa8,
      0x2f,
      0xdb,
      0xf4
    ] => Some((
      1318,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2d, 0x32, 0xce, 0x72, 0xbe, 0x59, 0xb9, 0x4f, 0xb9, 0x2c, 0x08, 0xfe, 0x29, 0x9e, 0x27, 0x20, 0xb9, 0xa2,
            0x89, 0x72, 0x50, 0xe1, 0x63, 0xb1, 0x16, 0x0e, 0xfd, 0xb2, 0x63, 0xe6, 0x23, 0xeb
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
      0x62,
      0x46,
      0x70,
      0xd7,
      0x0b,
      0xd8,
      0xc4,
      0x39,
      0x61,
      0x5d,
      0xbf,
      0x44,
      0x2c,
      0x3f,
      0x72,
      0x86
    ] => Some((
      1319,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbd, 0x93, 0x6a, 0x71, 0xca, 0xf0, 0xe0, 0xa8, 0xc4, 0x36, 0x58, 0x62, 0xdb, 0x88, 0xbf, 0x97, 0x73, 0x9b,
            0x9b, 0x58, 0x1f, 0x7d, 0x30, 0x3c, 0xa6, 0xe7, 0x84, 0x6d, 0x6c, 0xf5, 0x18, 0x12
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
      0x86,
      0x55,
      0x00,
      0x05,
      0xa3,
      0xc3,
      0x29,
      0xab,
      0x80,
      0x18,
      0x98,
      0xe6,
      0xa6,
      0xe4,
      0x99,
      0x41
    ] => Some((
      1320,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc0, 0xcb, 0xd7, 0xc5, 0x86, 0xfd, 0x30, 0x97, 0xdf, 0x89, 0x27, 0x5e, 0x23, 0xe3, 0x1e, 0x12, 0xaf, 0x2f,
            0x56, 0x63, 0x0e, 0x12, 0x43, 0x94, 0xb6, 0x2f, 0xd8, 0x99, 0xb4, 0x75, 0xba, 0x3f
          ]
        },
        argument_count: 0,
        result_kind: 9,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x4b,
      0x78,
      0xf2,
      0x63,
      0xfc,
      0xff,
      0xff,
      0x9c,
      0xa6,
      0x44,
      0x50,
      0x30,
      0x16,
      0xc1,
      0x2d,
      0x0e
    ] => Some((
      1321,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x47, 0xda, 0xe7, 0xd1, 0x3e, 0x88, 0xc4, 0x03, 0x87, 0x3a, 0xce, 0x77, 0x80, 0xe2, 0x27, 0x2e, 0x80, 0x84,
            0xfc, 0x4c, 0xfe, 0x7d, 0x68, 0x1f, 0x1f, 0xdc, 0x27, 0xa2, 0xdf, 0xcb, 0xba, 0x8d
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
      0x81,
      0x7a,
      0xdc,
      0x0a,
      0xb3,
      0x11,
      0x89,
      0x41,
      0x91,
      0x2c,
      0xc5,
      0x47,
      0x36,
      0x2c,
      0xde,
      0x6a
    ] => Some((
      1322,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x66, 0xce, 0xef, 0xce, 0xf7, 0x74, 0x9e, 0x87, 0xe3, 0xa8, 0xe6, 0x7e, 0xfd, 0x77, 0xb5, 0x9f, 0xc3, 0xc9,
            0x7c, 0xbb, 0xda, 0x63, 0xea, 0x7b, 0xf2, 0x4c, 0x33, 0xd1, 0x5c, 0x21, 0x76, 0x54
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
      0xd7,
      0x37,
      0xf6,
      0x70,
      0x35,
      0xae,
      0x32,
      0x08,
      0x06,
      0x42,
      0x5c,
      0x9e,
      0x14,
      0xe3,
      0x21,
      0x64
    ] => Some((
      1323,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xeb, 0x2a, 0xc4, 0x08, 0x3f, 0xe9, 0xb4, 0x6c, 0xc4, 0x82, 0xb6, 0x56, 0xdb, 0xc2, 0x3e, 0x27, 0x14, 0x4e,
            0x64, 0xb4, 0x92, 0xea, 0x27, 0x70, 0x9f, 0xad, 0x09, 0xc6, 0xea, 0x3b, 0x2f, 0xa8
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
      0xed,
      0x82,
      0x85,
      0x61,
      0x9d,
      0xb2,
      0x70,
      0x82,
      0x5b,
      0xfb,
      0x2c,
      0xb6,
      0xc5,
      0x57,
      0xfc,
      0xf5
    ] => Some((
      1324,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x28, 0xce, 0xc4, 0x2d, 0xbd, 0x11, 0xa2, 0xe8, 0x19, 0x9c, 0x3d, 0x7b, 0x9f, 0x9e, 0x61, 0x32, 0x40, 0xf3,
            0xba, 0xdf, 0x10, 0x07, 0xd2, 0xd8, 0xf2, 0x07, 0xef, 0xfd, 0x4e, 0x4d, 0x6b, 0x9d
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
      0xdb,
      0x81,
      0x66,
      0xec,
      0xfd,
      0xfa,
      0x5d,
      0x17,
      0x65,
      0x46,
      0xac,
      0x85,
      0xad,
      0x67,
      0xd4
    ] => Some((
      1325,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc2, 0xc3, 0xd9, 0xd9, 0xd7, 0x8b, 0x5f, 0x0a, 0x4d, 0x07, 0x7d, 0xac, 0x6d, 0xd3, 0x31, 0x28, 0x98, 0x9a,
            0xad, 0xac, 0xc3, 0xe2, 0xdc, 0x46, 0xac, 0xf0, 0x1c, 0xab, 0xa9, 0xf5, 0x62, 0x8d
          ]
        },
        argument_count: 0,
        result_kind: 9,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xc2,
      0x60,
      0x5c,
      0x2a,
      0x5b,
      0x66,
      0xfa,
      0x9d,
      0xf4,
      0x1c,
      0x35,
      0x7a,
      0xce,
      0xe5,
      0x89,
      0x37
    ] => Some((
      1326,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb7, 0x98, 0x17, 0xbf, 0xf4, 0x7f, 0xd9, 0x86, 0x3b, 0xcb, 0x7d, 0xc6, 0x10, 0xf5, 0x45, 0x55, 0xd5, 0xf0,
            0xcd, 0xe9, 0x86, 0x8c, 0x9b, 0x3d, 0x0a, 0xbc, 0xbf, 0xdd, 0xb5, 0x9a, 0xcf, 0xee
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
      0x9b,
      0x01,
      0xa1,
      0x7c,
      0xeb,
      0x83,
      0xd8,
      0x67,
      0x02,
      0x22,
      0x22,
      0x2d,
      0x2c,
      0x66,
      0x5f,
      0xef
    ] => Some((
      1327,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa9, 0xf5, 0x82, 0x54, 0xb5, 0x09, 0x82, 0xc9, 0xaa, 0x79, 0xd7, 0xa8, 0xaa, 0xa5, 0x95, 0x3c, 0xd7, 0xc0,
            0x7f, 0x4f, 0x15, 0x4f, 0x40, 0x3a, 0xf1, 0x0d, 0xdd, 0x6e, 0xb3, 0xef, 0xfc, 0x30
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
      0xe5,
      0x7b,
      0x19,
      0xd2,
      0xb2,
      0x12,
      0x42,
      0x5e,
      0xce,
      0x1f,
      0x21,
      0xb4,
      0x1f,
      0x21,
      0x5c,
      0x56
    ] => Some((
      1328,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x51, 0x48, 0xd3, 0x2c, 0xc4, 0x7c, 0x4c, 0x3e, 0x4f, 0x75, 0x60, 0xca, 0x11, 0x5d, 0xc1, 0xcc, 0x7c, 0x93,
            0x03, 0xb7, 0xe6, 0xb8, 0x82, 0xc0, 0x75, 0xd4, 0x55, 0xcd, 0x71, 0x19, 0xfd, 0x89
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
      0x98,
      0xb9,
      0x6b,
      0x02,
      0xd1,
      0x0e,
      0xa3,
      0x47,
      0x06,
      0x48,
      0xf8,
      0xbc,
      0xf5,
      0x0c,
      0x3b,
      0xcf
    ] => Some((
      1329,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc6, 0x90, 0x39, 0x9d, 0x2c, 0xc9, 0xa9, 0xf7, 0xe4, 0xaf, 0x33, 0x98, 0xa7, 0x26, 0x10, 0x9b, 0x4f, 0x3f,
            0x36, 0x7f, 0x9e, 0x4b, 0x55, 0x54, 0x1f, 0x59, 0x81, 0x83, 0xc5, 0x52, 0xfe, 0xab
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
      0xd9,
      0x09,
      0x45,
      0x41,
      0x7e,
      0xfe,
      0x2e,
      0x98,
      0x3c,
      0xc3,
      0xe6,
      0x22,
      0x98,
      0xa4,
      0x77,
      0x76
    ] => Some((
      1330,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf5, 0xa1, 0x44, 0xd4, 0x40, 0x24, 0x48, 0x52, 0x00, 0x29, 0x5b, 0x7f, 0x2a, 0xf0, 0xc5, 0x2e, 0x57, 0x4a,
            0x4a, 0x34, 0xce, 0xb6, 0x51, 0x4a, 0xc3, 0x91, 0xff, 0xfb, 0xb7, 0x3a, 0x54, 0x64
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
      0xc7,
      0x1e,
      0x04,
      0x95,
      0xef,
      0x8e,
      0x2c,
      0xdc,
      0xee,
      0x1e,
      0x0e,
      0xf7,
      0x0d,
      0xd3,
      0xc3
    ] => Some((
      1331,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc9, 0xab, 0x54, 0x77, 0xc1, 0x1e, 0x9a, 0xaa, 0x66, 0xae, 0xbf, 0x0c, 0x77, 0xa2, 0x35, 0x54, 0x0f, 0xc3,
            0x8a, 0x93, 0xb2, 0x31, 0x0b, 0x1d, 0xee, 0x93, 0x25, 0x7c, 0xfa, 0xcb, 0x1e, 0x65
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
      0xba,
      0x80,
      0x20,
      0x54,
      0x43,
      0x81,
      0xa1,
      0xfe,
      0xfe,
      0x3c,
      0xd0,
      0xda,
      0xde,
      0x9d,
      0x8f,
      0x13
    ] => Some((
      1332,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x03, 0xfc, 0xf2, 0x9c, 0xa3, 0x93, 0x69, 0xc1, 0xc5, 0x8f, 0x39, 0x89, 0xb7, 0x30, 0x37, 0x1a, 0xcf, 0x71,
            0x2a, 0xc4, 0xf2, 0x45, 0xca, 0x07, 0x11, 0x6b, 0x39, 0x2e, 0x82, 0x03, 0xc0, 0x1c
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
      0x6f,
      0x5c,
      0xef,
      0x5d,
      0x5e,
      0x5b,
      0x4c,
      0xee,
      0xcd,
      0x2f,
      0xc3,
      0x81,
      0x6b,
      0x05,
      0xce,
      0x59
    ] => Some((
      1333,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfb, 0x66, 0x81, 0xee, 0x44, 0xd4, 0xfb, 0xca, 0x89, 0x45, 0x0a, 0xe5, 0xa2, 0x70, 0xfb, 0x11, 0xc4, 0xee,
            0x17, 0x3f, 0x4c, 0x33, 0xd9, 0x68, 0xd2, 0xfb, 0xef, 0x10, 0xad, 0x36, 0x09, 0xd2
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
      0x19,
      0x91,
      0xfe,
      0xcf,
      0x5a,
      0x57,
      0x1e,
      0x3e,
      0x98,
      0xe5,
      0x12,
      0xa1,
      0x72,
      0x10,
      0xcf,
      0xb1
    ] => Some((
      1334,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x45, 0x79, 0x05, 0x16, 0xc7, 0xa0, 0x23, 0xe8, 0xd8, 0xb6, 0x6e, 0xf7, 0xb0, 0x52, 0x63, 0x98, 0x3f, 0x0f,
            0x2d, 0x84, 0x9c, 0xac, 0x99, 0xa2, 0xf1, 0x4b, 0xe3, 0xfa, 0x65, 0x64, 0x4d, 0x1a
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
      0x4a,
      0x82,
      0x8d,
      0x0e,
      0x4b,
      0xa9,
      0xe4,
      0xa4,
      0xe7,
      0xb0,
      0x1f,
      0xc4,
      0xb4,
      0x91,
      0xdd,
      0x16
    ] => Some((
      1335,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7e, 0x87, 0xfa, 0x21, 0x4c, 0x5b, 0x7b, 0x7a, 0xe5, 0xc6, 0x8f, 0x7e, 0x10, 0xe7, 0x07, 0xad, 0xd1, 0xba,
            0xf1, 0x73, 0x2a, 0xfc, 0xd1, 0xb4, 0xfe, 0x7b, 0xdd, 0x18, 0x51, 0x6c, 0xfc, 0xe2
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
      0xde,
      0xdd,
      0x40,
      0x6c,
      0xb2,
      0xf0,
      0xd2,
      0x97,
      0x0a,
      0x9b,
      0x1b,
      0x44,
      0x9a,
      0x59,
      0x83,
      0x0d
    ] => Some((
      1336,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0a, 0x1a, 0x3e, 0xd3, 0x19, 0x92, 0xeb, 0x46, 0x0e, 0x0b, 0xd5, 0x5f, 0x94, 0x23, 0xf7, 0x9c, 0x2e, 0x83,
            0xd8, 0x1d, 0x92, 0x29, 0xe2, 0xef, 0x2d, 0x25, 0x61, 0x4d, 0xf3, 0x14, 0xe0, 0x78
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
      0x73,
      0x41,
      0x18,
      0x41,
      0x08,
      0x74,
      0xc7,
      0xc3,
      0x82,
      0x83,
      0x4e,
      0x9d,
      0x11,
      0xad,
      0x77,
      0x08
    ] => Some((
      1337,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcb, 0x83, 0x2d, 0xc2, 0x52, 0x55, 0x79, 0xe5, 0xae, 0xc2, 0xad, 0x51, 0xf0, 0xbb, 0xee, 0x72, 0x26, 0x0c,
            0x49, 0xfb, 0xd3, 0x06, 0x1b, 0x6b, 0x71, 0xb3, 0xb4, 0x58, 0xca, 0x7f, 0x55, 0xde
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
      0xf7,
      0x6c,
      0x7c,
      0x30,
      0x60,
      0x59,
      0x4e,
      0x60,
      0xc2,
      0x1f,
      0xa4,
      0x4e,
      0x41,
      0x01,
      0xae,
      0xe3
    ] => Some((
      1338,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xaa, 0x60, 0xee, 0xc0, 0x84, 0x5d, 0x9b, 0xbb, 0x01, 0x7d, 0xf8, 0x30, 0x41, 0x33, 0x3e, 0xe0, 0xbe, 0xd5,
            0x89, 0xc2, 0x46, 0x62, 0x08, 0xbd, 0x3e, 0x7c, 0xd1, 0x2a, 0xe1, 0x18, 0xcb, 0x98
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
      0xdd,
      0xa2,
      0xc0,
      0x45,
      0x32,
      0x3d,
      0x3d,
      0x66,
      0x8f,
      0xef,
      0x20,
      0xb3,
      0xb2,
      0x03,
      0x0c,
      0x84
    ] => Some((
      1339,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x98, 0x27, 0x5a, 0xc6, 0xd9, 0x1c, 0xbe, 0xa8, 0x2f, 0x0c, 0x58, 0xa4, 0x83, 0x51, 0x15, 0xc5, 0x56, 0xe7,
            0x6d, 0x84, 0x15, 0xc7, 0x9c, 0x70, 0x77, 0x22, 0x8d, 0x2a, 0x33, 0x60, 0xa4, 0xdb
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
      0x29,
      0x78,
      0xaf,
      0x6b,
      0x2e,
      0xf3,
      0xc4,
      0x08,
      0x47,
      0x24,
      0x04,
      0x5c,
      0x03,
      0x5a,
      0xa5,
      0x47
    ] => Some((
      1340,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x61, 0x65, 0xf1, 0xdc, 0x10, 0x1e, 0x8f, 0x88, 0x96, 0xc8, 0x8f, 0x7d, 0x5c, 0xc0, 0xbf, 0x7a, 0x0f, 0x05,
            0x20, 0xe9, 0xf8, 0xe5, 0xe3, 0x59, 0x93, 0x51, 0x68, 0x75, 0x73, 0xf8, 0xcf, 0xe9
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
      0xd3,
      0xd2,
      0x8a,
      0xea,
      0xa6,
      0xb6,
      0x0e,
      0xc9,
      0xbc,
      0xcb,
      0xe1,
      0x99,
      0xf0,
      0x0b,
      0x5b,
      0x3b
    ] => Some((
      1341,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xae, 0x11, 0xb8, 0xfc, 0xc0, 0xe1, 0xb3, 0x32, 0xf5, 0x7e, 0xf8, 0xd9, 0xa1, 0x9b, 0x41, 0x71, 0x98, 0xbd,
            0xf5, 0xfc, 0xde, 0x7c, 0x92, 0xdb, 0x3f, 0x0b, 0x89, 0x95, 0x04, 0xe0, 0xc3, 0xde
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
      0xfd,
      0x6f,
      0x69,
      0x6c,
      0x10,
      0x84,
      0x8d,
      0x11,
      0x44,
      0x3e,
      0x20,
      0x3b,
      0xce,
      0x70,
      0x0d
    ] => Some((
      1342,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x24, 0x2f, 0x21, 0x1b, 0xdc, 0x64, 0x60, 0x5d, 0x05, 0xef, 0x7f, 0x83, 0x33, 0xfc, 0x36, 0xb7, 0xd2, 0x36,
            0xab, 0xff, 0xee, 0x64, 0x06, 0xcd, 0x3e, 0x00, 0xd7, 0x1e, 0x16, 0xa7, 0x74, 0x4d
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
      0xd7,
      0x6d,
      0x76,
      0x0a,
      0x6a,
      0x25,
      0x2e,
      0x7d,
      0x14,
      0x0a,
      0xfe,
      0xcf,
      0x91,
      0xf8,
      0x9d,
      0x29
    ] => Some((
      1343,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd2, 0xad, 0x47, 0x27, 0xe9, 0xf5, 0xe4, 0x2e, 0x18, 0xc1, 0x10, 0xf8, 0x64, 0xce, 0xdd, 0x77, 0x3c, 0x70,
            0xaf, 0x51, 0xdb, 0x3a, 0xf2, 0xc9, 0x80, 0x90, 0x7d, 0x32, 0x0e, 0xd2, 0x0b, 0xd3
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
    1312 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::handle::ResourceHandle::get_length_f9f287aa95(
        receiver as *mut crate::native::client::system::resource::handle::ResourceHandle,
        context
      )
      .map(|result| value(7, result as u64))
      .map_err(status)
    }
    1313 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::handle::ResourceHandle::get_user_data_c1abad251b(
        receiver as *mut crate::native::client::system::resource::handle::ResourceHandle,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    1314 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::handle::ResourceHandle::inc_ref_65ba7cb507(
        receiver as *mut crate::native::client::system::resource::handle::ResourceHandle,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1315 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::handle::ResourceHandle::load_bf7ef10376(
        receiver as *mut crate::native::client::system::resource::handle::ResourceHandle,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    1316 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::handle::ResourceHandle::load_dependent_resources_dc16f46df2(
        receiver as *mut crate::native::client::system::resource::handle::ResourceHandle,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    1317 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::handle::ResourceHandle::load_into_kernel_0905103514(
        receiver as *mut crate::native::client::system::resource::handle::ResourceHandle,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1318 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::handle::ResourceHandle::read_8c4911c38d(
        receiver as *mut crate::native::client::system::resource::handle::ResourceHandle,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::file::FileDescriptor,
        (check_bool(args, 1)?) as u8
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    1319 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::handle::ResourceHandle::reread_624670d70b(
        receiver as *mut crate::native::client::system::resource::handle::ResourceHandle,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::file::FileDescriptor,
        (check_bool(args, 1)?) as u8
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    1320 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::handle::TerrainResourceHandle::get_clip_distance_86550005a3(
        receiver as *mut crate::native::client::system::resource::handle::TerrainResourceHandle,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    1321 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::handle::TerrainResourceHandle::get_file_version_4b78f263fc(
        receiver as *mut crate::native::client::system::resource::handle::TerrainResourceHandle,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    1322 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::handle::TerrainResourceHandle::get_tile_coordinate_array_817adc0ab3(
        receiver as *mut crate::native::client::system::resource::handle::TerrainResourceHandle,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1323 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::handle::TerrainResourceHandle::get_tile_count_d737f67035(
        receiver as *mut crate::native::client::system::resource::handle::TerrainResourceHandle,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    1324 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::handle::TerrainResourceHandle::get_tile_width_ed8285619d(
        receiver as *mut crate::native::client::system::resource::handle::TerrainResourceHandle,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    1325 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::handle::TerrainResourceHandle::get_unk10_d5db8166ec(
        receiver as *mut crate::native::client::system::resource::handle::TerrainResourceHandle,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    1326 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::ResourceEventListener::dtor_c2605c2a5b(
        receiver as *mut crate::native::client::system::resource::ResourceEventListener,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1327 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::ResourceEventListener::load_9b01a17ceb(
        receiver as *mut crate::native::client::system::resource::ResourceEventListener,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::resource::handle::ResourceHandle
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1328 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::resource::ResourceGraph::find_resource_handle_e57b19d2b2(
        receiver as *mut crate::native::client::system::resource::ResourceGraph,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::resource::ResourceCategory,
        (check(args, 1, 11, 8)?) as *mut u32,
        (check(args, 2, 11, 8)?) as *mut u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1329 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::system::resource::ResourceManager::instance_98b96b02d1(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    1330 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::scheduler::ActionTimelineManager::add_layout_timeline_object_d90945417e(
        receiver as *mut crate::native::client::system::scheduler::ActionTimelineManager,
        context,
        (check(args, 0, 11, 8)?) as *mut *mut crate::native::client::system::scheduler::SchedulerInstanceObject,
        (check(args, 1, 11, 8)?) as *mut core::ffi::c_void,
        (check(args, 2, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1331 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::scheduler::ActionTimelineManager::insert_timeline_group_2ec71e0495(
        receiver as *mut crate::native::client::system::scheduler::ActionTimelineManager,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1332 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::system::scheduler::ActionTimelineManager::instance_ba80205443(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    1333 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::scheduler::ActionTimelineManager::preload_action_tmb_6f5cef5d5e(
        receiver as *mut crate::native::client::system::scheduler::ActionTimelineManager,
        context,
        (check(args, 0, 11, 8)?)
          as *mut crate::native::client::system::scheduler::action_timeline_manager_members::PreloadActionTmbInfo
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1334 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::scheduler::base::SchedulerState::dtor_1991fecf5a(
        receiver as *mut crate::native::client::system::scheduler::base::SchedulerState,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1335 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::scheduler::base::SchedulerTimeline::get_owning_game_object_index_4a828d0e4b(
        receiver as *mut crate::native::client::system::scheduler::base::SchedulerTimeline,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1336 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::scheduler::base::SchedulerTimeline::load_timeline_resources_dedd406cb2(
        receiver as *mut crate::native::client::system::scheduler::base::SchedulerTimeline,
        context
      )
      .map(|result| value(7, result as u64))
      .map_err(status)
    }
    1337 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::scheduler::base::SchedulerTimeline::update_banner_7341184108(
        receiver as *mut crate::native::client::system::scheduler::base::SchedulerTimeline,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32),
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1338 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::scheduler::base::TimelineController::process_all_f76c7c3060(
        receiver as *mut crate::native::client::system::scheduler::base::TimelineController,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1339 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::scheduler::clip::BaseClip::event10_dda2c04532(
        receiver as *mut crate::native::client::system::scheduler::clip::BaseClip,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1340 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::scheduler::clip::BaseClip::event15_2978af6b2e(
        receiver as *mut crate::native::client::system::scheduler::clip::BaseClip,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1341 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::scheduler::clip::BaseClip::event16_d3d28aeaa6(
        receiver as *mut crate::native::client::system::scheduler::clip::BaseClip,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1342 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::scheduler::clip::BaseClip::is_finished_dffd6f696c(
        receiver as *mut crate::native::client::system::scheduler::clip::BaseClip,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1343 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::scheduler::clip::BaseClip::process_event_d76d760a6a(
        receiver as *mut crate::native::client::system::scheduler::clip::BaseClip,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
