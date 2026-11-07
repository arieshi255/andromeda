use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x2c,
      0xf2,
      0x31,
      0xa1,
      0x56,
      0x9f,
      0x6b,
      0x60,
      0x7e,
      0x90,
      0x13,
      0x8a,
      0x76,
      0x78,
      0x3f,
      0xe8
    ] => Some((
      1376,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf8, 0xa1, 0xc0, 0x18, 0x75, 0xee, 0xe8, 0x3a, 0x42, 0x95, 0x16, 0xe4, 0x15, 0x82, 0x05, 0x99, 0xf5, 0x15,
            0xd6, 0x2c, 0x6e, 0xbb, 0x00, 0x67, 0x69, 0x2e, 0x17, 0xf5, 0xfd, 0x6b, 0x7b, 0x13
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
      0x3e,
      0xab,
      0x5d,
      0xa7,
      0xf7,
      0xdc,
      0x05,
      0xfd,
      0x69,
      0x61,
      0x66,
      0xac,
      0xaa,
      0xb8,
      0xc9,
      0xe3
    ] => Some((
      1377,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x65, 0x99, 0xb0, 0xaa, 0xfe, 0x62, 0x5f, 0x8d, 0x09, 0x61, 0x39, 0x56, 0x3d, 0x5b, 0xc4, 0x8a, 0xb6, 0x14,
            0x5b, 0x0c, 0x0b, 0x51, 0x3e, 0xa4, 0xd2, 0xb3, 0xb9, 0xf4, 0xb7, 0xc9, 0x2d, 0x88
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
      0x5a,
      0x0f,
      0x98,
      0x1b,
      0xa6,
      0xa4,
      0xe7,
      0xcd,
      0x04,
      0x53,
      0x13,
      0xbb,
      0xd8,
      0x61,
      0x8d,
      0x7a
    ] => Some((
      1378,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf7, 0x6b, 0x63, 0xf7, 0x88, 0x11, 0x3d, 0xc9, 0x56, 0x27, 0x03, 0xa8, 0xf7, 0x8f, 0x31, 0x52, 0xbc, 0xd6,
            0xd7, 0xcd, 0xa6, 0xaf, 0x34, 0xd6, 0x4b, 0x7a, 0x96, 0x72, 0xe7, 0xd5, 0x32, 0xf5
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
      0x7d,
      0x03,
      0xb8,
      0x29,
      0x80,
      0xd6,
      0xa1,
      0x47,
      0x9e,
      0xff,
      0x43,
      0x23,
      0xe4,
      0x10,
      0xd2,
      0xcb
    ] => Some((
      1379,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xac, 0xfd, 0x99, 0x5c, 0x8b, 0x22, 0x8d, 0xc2, 0xf5, 0x29, 0x3a, 0xaf, 0x1f, 0x51, 0xed, 0x1a, 0x8c, 0xec,
            0x85, 0x0b, 0x33, 0xe3, 0x7b, 0x1c, 0x04, 0xb1, 0x85, 0xf3, 0xa7, 0xd1, 0x8d, 0x28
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
      0x6c,
      0xa7,
      0x6d,
      0x7b,
      0x1b,
      0x69,
      0x58,
      0xd2,
      0x03,
      0x5b,
      0xc1,
      0x0e,
      0xa5,
      0x29,
      0x94,
      0x02
    ] => Some((
      1380,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x86, 0xa7, 0x43, 0x54, 0xf2, 0xb2, 0xfc, 0x36, 0xce, 0xa1, 0x65, 0xfc, 0xd0, 0xca, 0xba, 0x78, 0xfa, 0xd0,
            0xa8, 0x48, 0xfb, 0x38, 0x06, 0x2c, 0x45, 0xa6, 0x9d, 0xd7, 0x22, 0xc6, 0x0e, 0x44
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
      0xf7,
      0x03,
      0x46,
      0x8c,
      0xe3,
      0xaf,
      0x31,
      0x24,
      0xfd,
      0x93,
      0x5d,
      0xc1,
      0xf9,
      0x61,
      0x2c
    ] => Some((
      1381,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x56, 0x79, 0xe6, 0x96, 0x2a, 0x2f, 0x1d, 0x11, 0xfb, 0x85, 0x62, 0x8a, 0xb1, 0xe1, 0x24, 0xc9, 0x54, 0x8b,
            0xd5, 0x88, 0xee, 0x99, 0x8d, 0xab, 0x55, 0x9f, 0x92, 0xb9, 0xb3, 0xdf, 0xb8, 0x96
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
      0x4b,
      0x32,
      0x00,
      0x7d,
      0xd9,
      0x6c,
      0xb4,
      0x10,
      0x8f,
      0xc4,
      0x0f,
      0x0b,
      0x15,
      0x33,
      0x6e,
      0x62
    ] => Some((
      1382,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf9, 0xff, 0xa9, 0xe1, 0xd3, 0x75, 0xc7, 0xa5, 0xce, 0x29, 0xed, 0x52, 0xde, 0xa8, 0x0b, 0x99, 0xfc, 0x04,
            0xe4, 0xa5, 0x44, 0x55, 0x76, 0x7a, 0x23, 0x9d, 0x27, 0x55, 0x9b, 0xe6, 0xc0, 0x23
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
      0x98,
      0xe2,
      0xcd,
      0xb9,
      0x1d,
      0xb2,
      0x80,
      0x97,
      0xaa,
      0xc8,
      0x7d,
      0x73,
      0x91,
      0x65,
      0x84,
      0xc1
    ] => Some((
      1383,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf2, 0x9e, 0x95, 0x2c, 0xa3, 0x5d, 0x25, 0x15, 0x78, 0xf8, 0x5f, 0x11, 0xfe, 0x6c, 0xba, 0xfa, 0x50, 0x8b,
            0x4c, 0x4a, 0x8d, 0xc7, 0x72, 0x2a, 0x3b, 0x4b, 0xa5, 0x86, 0xe9, 0x85, 0x7d, 0x01
          ]
        },
        argument_count: 5,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x97,
      0xc4,
      0xce,
      0x9a,
      0x9c,
      0xf8,
      0xf9,
      0x6f,
      0x3f,
      0x42,
      0xd8,
      0xf0,
      0xd6,
      0x9c,
      0x70,
      0x8a
    ] => Some((
      1384,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x48, 0x31, 0x3a, 0xa8, 0x10, 0x97, 0x0e, 0xa9, 0x5a, 0x99, 0x6f, 0x6f, 0xd2, 0xfd, 0x0e, 0x6d, 0x99, 0x12,
            0xb1, 0xfe, 0x25, 0x3a, 0xfb, 0x8f, 0x31, 0x1f, 0x1b, 0x28, 0x5a, 0xe2, 0x08, 0x62
          ]
        },
        argument_count: 5,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xcc,
      0xb1,
      0x7e,
      0x89,
      0x40,
      0xb3,
      0x22,
      0x15,
      0xeb,
      0xbb,
      0x27,
      0x73,
      0xf0,
      0x85,
      0x10,
      0xb3
    ] => Some((
      1385,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd8, 0x01, 0x90, 0xda, 0xc1, 0xca, 0xaa, 0x50, 0xb1, 0xc3, 0x71, 0x1f, 0x46, 0xce, 0xdc, 0x2a, 0xfd, 0xe8,
            0xc2, 0x2f, 0x57, 0x36, 0xb2, 0x18, 0xd6, 0xf9, 0xc6, 0x9b, 0x4e, 0x9b, 0xf2, 0x01
          ]
        },
        argument_count: 2,
        result_kind: 5,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x4a,
      0xe2,
      0x9c,
      0xab,
      0x24,
      0xd3,
      0x7f,
      0x2d,
      0xb1,
      0x51,
      0x6f,
      0x60,
      0xa8,
      0x4d,
      0x72,
      0x66
    ] => Some((
      1386,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1c, 0xcf, 0x21, 0xd1, 0x6f, 0xa0, 0xcd, 0x2a, 0xf3, 0x9e, 0x3b, 0x7a, 0xc7, 0xe3, 0x07, 0x5e, 0x6e, 0x9d,
            0x5f, 0x33, 0xec, 0x59, 0x2b, 0x2a, 0x79, 0x21, 0x85, 0xf7, 0x5b, 0x9c, 0xa3, 0x04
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
      0x10,
      0x3e,
      0x01,
      0x3f,
      0x5d,
      0x39,
      0xae,
      0x28,
      0x80,
      0x6d,
      0x92,
      0xef,
      0xaa,
      0xf7,
      0x7f,
      0xf7
    ] => Some((
      1387,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc8, 0xe3, 0x42, 0xfb, 0x53, 0xfc, 0xb8, 0xc8, 0x85, 0x4d, 0xbe, 0x20, 0xc6, 0xf3, 0x69, 0x22, 0xd8, 0xde,
            0x11, 0x16, 0xbb, 0x62, 0xaa, 0x8b, 0xf2, 0x81, 0x59, 0x40, 0x8e, 0x73, 0xb8, 0xf7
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
      0xee,
      0x17,
      0xf7,
      0xa5,
      0x3b,
      0xf5,
      0x84,
      0x29,
      0x9a,
      0x98,
      0xfd,
      0x49,
      0x36,
      0x3c,
      0x25,
      0x4b
    ] => Some((
      1388,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x29, 0xe9, 0xdd, 0x11, 0xcf, 0x35, 0xcd, 0x2d, 0x0e, 0xfe, 0xa0, 0x19, 0xdd, 0x05, 0x40, 0x7c, 0x1b, 0x84,
            0xbf, 0x04, 0xb5, 0xad, 0x55, 0x36, 0x0e, 0xbe, 0xca, 0x83, 0xe9, 0x20, 0x24, 0x2f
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
      0x04,
      0x5d,
      0x86,
      0x71,
      0x83,
      0x53,
      0x8e,
      0x53,
      0xc1,
      0x59,
      0xcf,
      0x84,
      0x7c,
      0x49,
      0x3d,
      0x05
    ] => Some((
      1389,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfd, 0x1d, 0x71, 0xc1, 0x7d, 0x9b, 0x09, 0xd6, 0x1f, 0x67, 0x14, 0x47, 0xf2, 0xcf, 0xf1, 0x2a, 0xe9, 0xc6,
            0x06, 0x64, 0x73, 0x55, 0x29, 0x37, 0xda, 0x50, 0x38, 0x33, 0x79, 0x0d, 0x19, 0xf9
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
      0x27,
      0xa6,
      0x5d,
      0x92,
      0xfc,
      0x2f,
      0x38,
      0x93,
      0xd5,
      0xe5,
      0x1e,
      0x64,
      0x8e,
      0xc7,
      0x99,
      0x5e
    ] => Some((
      1390,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x75, 0x6d, 0xab, 0xa7, 0xe8, 0xd0, 0x68, 0x75, 0xff, 0x7e, 0xb9, 0x28, 0x19, 0x69, 0x9e, 0xf3, 0xfb, 0x35,
            0x3a, 0x6e, 0x5f, 0x94, 0xd8, 0x41, 0x78, 0xd1, 0xe2, 0x9a, 0xa7, 0x9d, 0xd3, 0xbf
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
      0x71,
      0xea,
      0xb1,
      0x34,
      0xae,
      0x8e,
      0xae,
      0x51,
      0x5e,
      0x98,
      0x68,
      0x2d,
      0x93,
      0x77,
      0x8c,
      0xe7
    ] => Some((
      1391,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x16, 0x1a, 0x37, 0x9a, 0x4f, 0x91, 0x28, 0x15, 0x8a, 0xcb, 0x2f, 0x81, 0x2c, 0x3a, 0xa1, 0xaa, 0xb5, 0xdd,
            0x13, 0xd2, 0x7f, 0x6a, 0xa4, 0x3d, 0x52, 0x4d, 0x65, 0xc4, 0x54, 0xab, 0xe9, 0x82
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
      0xd5,
      0xea,
      0x74,
      0x29,
      0xa4,
      0x68,
      0x1c,
      0x56,
      0xfa,
      0x6d,
      0x63,
      0x67,
      0x55,
      0x5a,
      0x0c,
      0xab
    ] => Some((
      1392,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbf, 0x95, 0x5c, 0xb3, 0xf1, 0x2e, 0x50, 0x37, 0x96, 0x1c, 0xcf, 0x01, 0x63, 0xf8, 0xd5, 0x55, 0xe3, 0x22,
            0x74, 0x8c, 0x71, 0xd1, 0xa3, 0x2e, 0x7f, 0xb9, 0x0a, 0x60, 0x7a, 0xd5, 0x49, 0x3f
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
      0x5c,
      0xc0,
      0xa7,
      0xf4,
      0x0e,
      0x9e,
      0x7c,
      0x3b,
      0xba,
      0xe3,
      0x72,
      0xb2,
      0xd1,
      0x54,
      0x52,
      0xa1
    ] => Some((
      1393,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfe, 0x44, 0xc8, 0x19, 0xbc, 0x84, 0x47, 0xf8, 0xf3, 0x04, 0xa5, 0xf2, 0xea, 0xce, 0x09, 0x9c, 0xbe, 0x26,
            0xff, 0x3f, 0x10, 0x58, 0x82, 0x8c, 0x3f, 0x76, 0x0b, 0xb4, 0x72, 0x0c, 0x14, 0xac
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
      0x59,
      0x96,
      0xc0,
      0xac,
      0x53,
      0xd1,
      0xd6,
      0x2e,
      0x2b,
      0x41,
      0x07,
      0x60,
      0x06,
      0xd2,
      0x4c,
      0xab
    ] => Some((
      1394,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0e, 0xc3, 0x7e, 0xfd, 0xc0, 0x20, 0x3e, 0xd9, 0x80, 0xe4, 0x5f, 0x5e, 0x20, 0xf2, 0x31, 0x79, 0x07, 0x95,
            0x1d, 0xdd, 0xac, 0x2a, 0xfd, 0x77, 0xff, 0x25, 0xcc, 0x81, 0x02, 0x35, 0x50, 0xd4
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
      0x3c,
      0x63,
      0x62,
      0xce,
      0x13,
      0xde,
      0xad,
      0x1a,
      0xc8,
      0x92,
      0xe8,
      0xe3,
      0x48,
      0x79,
      0x52,
      0x7e
    ] => Some((
      1395,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7d, 0x76, 0xef, 0x87, 0x2d, 0x6d, 0x47, 0x2d, 0x9a, 0x0a, 0xb3, 0x37, 0xc6, 0x55, 0x98, 0xd0, 0x8e, 0x3a,
            0xc7, 0x80, 0x77, 0xd9, 0x2d, 0x15, 0x34, 0xb5, 0x56, 0x76, 0xd2, 0x96, 0xc4, 0x9d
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
      0x9b,
      0x86,
      0x07,
      0x51,
      0x37,
      0x59,
      0xad,
      0xc5,
      0xbd,
      0x59,
      0x34,
      0x14,
      0x47,
      0xda,
      0xcc,
      0xe7
    ] => Some((
      1396,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x38, 0xb1, 0x25, 0xcc, 0xe3, 0x5e, 0x73, 0x30, 0xcb, 0xb7, 0xd3, 0xd9, 0xf5, 0xc7, 0x50, 0xae, 0x6c, 0x81,
            0x2d, 0xc8, 0xf4, 0x64, 0x14, 0x0c, 0xb5, 0x57, 0x3c, 0x65, 0xa7, 0x82, 0x1b, 0xe0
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
      0x9b,
      0x86,
      0x18,
      0x70,
      0x06,
      0x88,
      0x13,
      0xa0,
      0xf2,
      0x2f,
      0x7d,
      0x90,
      0xbe,
      0x9c,
      0x0b
    ] => Some((
      1397,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3f, 0xff, 0x11, 0xa6, 0x1f, 0x95, 0xd8, 0xf6, 0x3e, 0xc6, 0xd7, 0x8c, 0x41, 0x95, 0x47, 0xea, 0x82, 0x80,
            0x34, 0x8e, 0xb2, 0x80, 0x79, 0x8b, 0x36, 0x97, 0x9f, 0x42, 0x06, 0x46, 0xbd, 0xb9
          ]
        },
        argument_count: 9,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x5a,
      0xa7,
      0xb5,
      0xb5,
      0x2c,
      0xbb,
      0x46,
      0x52,
      0x12,
      0xc5,
      0xac,
      0xe3,
      0x72,
      0xe8,
      0x41,
      0x2f
    ] => Some((
      1398,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2e, 0x3b, 0x67, 0xc8, 0xbb, 0x0c, 0xfd, 0x27, 0x7e, 0x9b, 0x57, 0xd1, 0x8a, 0xcd, 0x40, 0x7b, 0xae, 0xd8,
            0x8f, 0xb0, 0x40, 0xc2, 0x7b, 0xe1, 0x22, 0xfd, 0xa0, 0xf9, 0x07, 0x26, 0x2d, 0xff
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
      0x31,
      0xfb,
      0x2d,
      0xc7,
      0xf2,
      0xd8,
      0x76,
      0x5d,
      0x67,
      0xe4,
      0x03,
      0xae,
      0xbc,
      0x3f,
      0x7c,
      0xa2
    ] => Some((
      1399,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x26, 0xbc, 0x7c, 0x01, 0x3f, 0xca, 0x66, 0xda, 0xcd, 0x2c, 0xc6, 0xe1, 0x99, 0xff, 0x16, 0x9b, 0xeb, 0xe0,
            0x31, 0xf5, 0x8a, 0x51, 0x9a, 0xfc, 0x28, 0x0b, 0xd3, 0x40, 0x1a, 0x5e, 0x4f, 0x69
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
      0x3c,
      0x16,
      0xec,
      0xaa,
      0x4e,
      0x50,
      0x7c,
      0xab,
      0x2e,
      0x58,
      0xda,
      0xde,
      0x45,
      0xb3,
      0xf6
    ] => Some((
      1400,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xce, 0x27, 0x8c, 0x0e, 0x54, 0x8d, 0xc8, 0x5d, 0x91, 0xa4, 0x05, 0x5f, 0x24, 0xbe, 0x33, 0xbc, 0xdb, 0xd7,
            0xb8, 0x7c, 0xa9, 0x95, 0x0a, 0xd8, 0xc2, 0x7e, 0x43, 0x23, 0xe7, 0x6d, 0x84, 0x05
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
      0x27,
      0x56,
      0x38,
      0x2f,
      0x86,
      0xe7,
      0x8d,
      0xf6,
      0x04,
      0xc5,
      0xf1,
      0xd3,
      0xce,
      0x2a,
      0x28,
      0xd8
    ] => Some((
      1401,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x94, 0x39, 0xf6, 0x4f, 0xff, 0xba, 0x17, 0x96, 0x06, 0x87, 0xd5, 0x30, 0x2a, 0x83, 0xec, 0x66, 0xcb, 0x63,
            0x62, 0x37, 0x12, 0xab, 0x26, 0x1c, 0xa3, 0x40, 0x22, 0x03, 0x93, 0xbb, 0x75, 0xeb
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
      0x39,
      0x28,
      0xaf,
      0xb5,
      0x05,
      0x81,
      0x1f,
      0x1b,
      0x1c,
      0x75,
      0xe3,
      0x63,
      0xa6,
      0x3e,
      0xec,
      0xd6
    ] => Some((
      1402,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x96, 0xfd, 0xec, 0x7f, 0x6d, 0x5b, 0xa8, 0xf2, 0x91, 0x87, 0x91, 0x52, 0xbe, 0x96, 0xc9, 0x68, 0xc1, 0x27,
            0xb0, 0xce, 0xa8, 0xaf, 0x6e, 0x57, 0x09, 0x53, 0xd5, 0x92, 0x0c, 0x3b, 0x40, 0x6f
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
      0xd0,
      0x4c,
      0x64,
      0x94,
      0xf0,
      0x87,
      0x4d,
      0x22,
      0x9b,
      0xf9,
      0x83,
      0x93,
      0xa5,
      0x1c,
      0x3f,
      0x7d
    ] => Some((
      1403,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x24, 0x72, 0x75, 0x4f, 0x2f, 0x7d, 0xbb, 0x97, 0x07, 0x99, 0x6a, 0x92, 0xba, 0xa9, 0xaf, 0x50, 0xc1, 0x5d,
            0x09, 0xde, 0xf0, 0xb7, 0xda, 0x9b, 0xa6, 0x87, 0x47, 0xd8, 0x3c, 0x70, 0x41, 0x40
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
      0x8f,
      0xca,
      0x7f,
      0xd5,
      0xc7,
      0x52,
      0x5d,
      0x1e,
      0x74,
      0x65,
      0xe7,
      0x0e,
      0x51,
      0x6c,
      0xab,
      0x39
    ] => Some((
      1404,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x35, 0x5c, 0xec, 0xbf, 0x07, 0x41, 0xda, 0xe3, 0xd1, 0xe0, 0xab, 0xeb, 0x3c, 0x5c, 0x69, 0xbd, 0xb5, 0x26,
            0x8a, 0xb3, 0x34, 0x9a, 0x5b, 0xbf, 0x1c, 0xf6, 0x73, 0x75, 0x8e, 0xc3, 0x85, 0x37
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
      0xf1,
      0x32,
      0x2b,
      0x44,
      0xf4,
      0x7b,
      0xea,
      0xd0,
      0x32,
      0x71,
      0x75,
      0xa3,
      0x3a,
      0xfd,
      0xde,
      0x1f
    ] => Some((
      1405,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x68, 0x1c, 0x5f, 0x51, 0x86, 0xe5, 0x2f, 0x2c, 0x9e, 0xfc, 0xed, 0xf8, 0x64, 0x32, 0x59, 0x44, 0x0e, 0x13,
            0xf3, 0x5d, 0x2e, 0xca, 0x37, 0x73, 0x17, 0x33, 0x65, 0x06, 0x62, 0x58, 0x86, 0xc7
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
      0xa0,
      0x2d,
      0x72,
      0x81,
      0x8c,
      0x47,
      0x46,
      0x0c,
      0x5a,
      0x51,
      0x31,
      0x0d,
      0x05,
      0x28,
      0x97,
      0x42
    ] => Some((
      1406,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa9, 0x71, 0x10, 0x75, 0xa5, 0xbb, 0x7a, 0x6c, 0x01, 0x17, 0xba, 0x5d, 0x16, 0x54, 0xdb, 0xb0, 0x36, 0xbc,
            0x7f, 0x1c, 0x5c, 0xcc, 0xbc, 0x16, 0xa7, 0xa8, 0x0b, 0x20, 0x60, 0x6d, 0x03, 0xbb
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
      0x29,
      0x22,
      0x5c,
      0xa4,
      0xbd,
      0xf2,
      0x50,
      0x88,
      0x66,
      0xdb,
      0xb1,
      0x26,
      0x09,
      0x36,
      0x98
    ] => Some((
      1407,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc3, 0x3f, 0xe8, 0x6c, 0xc8, 0xd8, 0xd1, 0x1c, 0xf5, 0x89, 0x9f, 0x6f, 0xbe, 0xe4, 0xb2, 0x61, 0x87, 0x14,
            0x8c, 0x4c, 0xd5, 0x22, 0xe1, 0x31, 0x70, 0x22, 0xa5, 0x84, 0x5d, 0x1a, 0x96, 0xfa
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
    1376 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::string::Utf8String::to_upper_2cf231a156(
        receiver as *mut crate::native::client::system::string::Utf8String,
        context,
        (check_bool(args, 0)?) as u8,
        (check_bool(args, 1)?) as u8,
        (check_bool(args, 2)?) as u8,
        (check(args, 3, 11, 8)?) as *mut u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1377 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::threading::Thread::dtor_3eab5da7f7(
        receiver as *mut crate::native::client::system::threading::Thread,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1378 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::threading::Thread::request_stop_5a0f981ba6(
        receiver as *mut crate::native::client::system::threading::Thread,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1379 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::threading::Thread::run_7d03b82980(
        receiver as *mut crate::native::client::system::threading::Thread,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1380 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::system::threading::ThreadManager::instance_6ca76d7b1b(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    1381 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonAOZNotebook::set_tab_caf703468c(
        receiver as *mut crate::native::client::ui::AddonAOZNotebook,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1382 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonActionBarBase::pulse_action_bar_slot_4b32007dd9(
        receiver as *mut crate::native::client::ui::AddonActionBarBase,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1383 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonActionBarBase::show_tooltip_98e2cdb91d(
        receiver as *mut crate::native::client::ui::AddonActionBarBase,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkResNode,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::NumberArrayData,
        (check(args, 2, 11, 8)?) as *mut crate::native::component::gui::StringArrayData,
        (check(args, 3, 6, 32)?) as i32,
        (check(args, 4, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1384 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonActionBarBase::update_hotbar_slot_97c4ce9a9c(
        receiver as *mut crate::native::client::ui::AddonActionBarBase,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::ActionBarSlot,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::NumberArrayData,
        (check(args, 2, 11, 8)?) as *mut crate::native::component::gui::StringArrayData,
        (check(args, 3, 6, 32)?) as i32,
        (check(args, 4, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1385 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonActionCross::get_bar_target_ccb17e8940(
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut u8
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    1386 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonAetherCurrent::set_tab_4ae29cab24(
        receiver as *mut crate::native::client::ui::AddonAetherCurrent,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1387 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonArmouryBoard::next_tab_103e013f5d(
        receiver as *mut crate::native::client::ui::AddonArmouryBoard,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1388 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonArmouryBoard::previous_tab_ee17f7a53b(
        receiver as *mut crate::native::client::ui::AddonArmouryBoard,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1389 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonBuddy::set_tab_045d867183(
        receiver as *mut crate::native::client::ui::AddonBuddy,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1390 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonCharaSelectWorldServer::on_world_list_item_populate_27a65d92fc(
        receiver as *mut crate::native::client::ui::AddonCharaSelectWorldServer,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut *mut crate::native::component::gui::AtkResNode,
        (check(args, 2, 11, 8)?) as *mut crate::native::component::gui::AtkComponentListItemRenderer
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1391 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonCharacter::set_tab_71eab134ae(
        receiver as *mut crate::native::client::ui::AddonCharacter,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1392 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonCharacterClass::set_tab_d5ea7429a4(
        receiver as *mut crate::native::client::ui::AddonCharacterClass,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1393 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonChatLog::change_tab_5cc0a7f40e(
        receiver as *mut crate::native::client::ui::AddonChatLog,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1394 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonChatLog::is_zoomed_5996c0ac53(
        receiver as *mut crate::native::client::ui::AddonChatLog,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1395 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonContextMenu::on_menu_selected_3c6362ce13(
        receiver as *mut crate::native::client::ui::AddonContextMenu,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1396 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonFateProgress::set_tab_9b86075137(
        receiver as *mut crate::native::client::ui::AddonFateProgress,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::AtkEvent
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1397 => {
      if args.len() != 9 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonFlyText::add_fly_text_dd9b861870(
        receiver as *mut crate::native::client::ui::AddonFlyText,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 11, 8)?) as *mut crate::native::component::gui::NumberArrayData,
        (check(args, 3, 5, 32)?) as u32,
        (check(args, 4, 5, 32)?) as u32,
        (check(args, 5, 11, 8)?) as *mut crate::native::component::gui::StringArrayData,
        (check(args, 6, 5, 32)?) as u32,
        (check(args, 7, 5, 32)?) as u32,
        (check(args, 8, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1398 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonGSInfoEditDeck::set_selected_card_5aa7b5b52c(
        receiver as *mut crate::native::client::ui::AddonGSInfoEditDeck,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1399 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonGathering::notify_quick_gather_state_31fb2dc7f2(
        receiver as *mut crate::native::client::ui::AddonGathering,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1400 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonInventory::set_tab_403c16ecaa(
        receiver as *mut crate::native::client::ui::AddonInventory,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1401 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonInventoryBuddy::set_tab_2756382f86(
        receiver as *mut crate::native::client::ui::AddonInventoryBuddy,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1402 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonInventoryEvent::set_tab_3928afb505(
        receiver as *mut crate::native::client::ui::AddonInventoryEvent,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1403 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonInventoryExpansion::set_tab_d04c6494f0(
        receiver as *mut crate::native::client::ui::AddonInventoryExpansion,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1404 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonInventoryLarge::set_tab_8fca7fd5c7(
        receiver as *mut crate::native::client::ui::AddonInventoryLarge,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1405 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonInventoryRetainer::set_tab_f1322b44f4(
        receiver as *mut crate::native::client::ui::AddonInventoryRetainer,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1406 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonInventoryRetainerLarge::set_tab_a02d72818c(
        receiver as *mut crate::native::client::ui::AddonInventoryRetainerLarge,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1407 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonItemDetail::generate_item_tooltip_2a29225ca4(
        receiver as *mut crate::native::client::ui::AddonItemDetail,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::NumberArrayData,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::StringArrayData
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
