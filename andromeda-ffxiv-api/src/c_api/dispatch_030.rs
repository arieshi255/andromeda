use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x4e,
      0xef,
      0xeb,
      0xb2,
      0x18,
      0x79,
      0x0a,
      0xed,
      0x0c,
      0x4d,
      0x27,
      0x62,
      0xd4,
      0xe6,
      0xf5,
      0x01
    ] => Some((
      960,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd7, 0xa7, 0xeb, 0x44, 0x0a, 0x07, 0x78, 0x36, 0x08, 0xdb, 0x4c, 0x89, 0x55, 0x28, 0xfb, 0x11, 0xdc, 0x74,
            0xbf, 0xdc, 0xed, 0x2f, 0x45, 0xb7, 0x54, 0x5b, 0x9c, 0x0a, 0x4a, 0x22, 0xf0, 0x03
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
      0xa5,
      0x04,
      0xe1,
      0x91,
      0x9c,
      0x15,
      0x8f,
      0xd5,
      0xeb,
      0xbb,
      0x34,
      0xbc,
      0x1e,
      0x53,
      0xbf,
      0x8a
    ] => Some((
      961,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x88, 0xff, 0x57, 0x5a, 0x46, 0xbd, 0x86, 0xbf, 0x26, 0x61, 0xfc, 0xa3, 0x1d, 0x49, 0x4f, 0x05, 0x30, 0xec,
            0x37, 0x77, 0x29, 0xbf, 0x29, 0x7a, 0x09, 0x2b, 0x6f, 0xa3, 0x2f, 0x14, 0x5f, 0x0a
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
      0x6a,
      0x91,
      0x18,
      0xe1,
      0x22,
      0x83,
      0xcc,
      0xaf,
      0x62,
      0x4e,
      0x4e,
      0xd2,
      0x03,
      0x8d,
      0xfc,
      0x38
    ] => Some((
      962,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x41, 0x20, 0x31, 0xc1, 0xb4, 0x96, 0x5e, 0xf7, 0x97, 0xab, 0x91, 0x0f, 0x52, 0xa2, 0x04, 0x24, 0xdc, 0x23,
            0x81, 0x13, 0x3d, 0x91, 0xef, 0xe7, 0x86, 0x5d, 0x51, 0xa8, 0x9a, 0x37, 0x9b, 0x14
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
      0xef,
      0x5b,
      0xfd,
      0xed,
      0x31,
      0x2a,
      0xfb,
      0x8b,
      0x7a,
      0xe9,
      0x30,
      0xcc,
      0x45,
      0x10,
      0xe2,
      0x62
    ] => Some((
      963,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa5, 0xe3, 0x76, 0x5d, 0x3a, 0x31, 0x54, 0xd2, 0x32, 0x0e, 0xeb, 0x10, 0xa4, 0x29, 0xae, 0x1a, 0x8b, 0x0c,
            0x6f, 0xbc, 0xd7, 0xdd, 0xdc, 0x5c, 0xee, 0x96, 0x2b, 0x6f, 0x35, 0xe0, 0xac, 0x22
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
      0xb2,
      0x76,
      0x12,
      0x19,
      0xa6,
      0xe3,
      0x32,
      0x23,
      0x87,
      0x34,
      0xc3,
      0x75,
      0xf6,
      0x34,
      0x6b,
      0x7d
    ] => Some((
      964,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbf, 0xcc, 0xc8, 0x6d, 0xe6, 0xc5, 0x26, 0x39, 0xb2, 0x71, 0x33, 0x6d, 0xc2, 0x04, 0x0d, 0xc7, 0x90, 0xf1,
            0xc2, 0xb9, 0x7b, 0x56, 0xd6, 0x76, 0x01, 0xca, 0x3e, 0xab, 0x83, 0x5a, 0xd2, 0x75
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
      0xc0,
      0x92,
      0x5a,
      0x2e,
      0xef,
      0xa7,
      0xe1,
      0x06,
      0x56,
      0xbf,
      0x3e,
      0x67,
      0x39,
      0xc3,
      0x66,
      0x5d
    ] => Some((
      965,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa5, 0xa5, 0x13, 0x8a, 0x9a, 0x1e, 0xed, 0x8e, 0x24, 0xa0, 0x30, 0xa6, 0x76, 0xd6, 0xad, 0xa6, 0x93, 0xb2,
            0x9e, 0x3a, 0x88, 0x0a, 0x69, 0xec, 0xbf, 0x2c, 0xec, 0xc1, 0x74, 0x89, 0x0d, 0xfd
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
      0xc8,
      0x3f,
      0xd4,
      0x79,
      0xed,
      0xec,
      0xdd,
      0xb0,
      0x39,
      0xae,
      0x04,
      0x8a,
      0xce,
      0x24,
      0x43,
      0x85
    ] => Some((
      966,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdf, 0x80, 0xa9, 0x7b, 0x25, 0xf8, 0x7e, 0xa3, 0x86, 0x10, 0xec, 0x86, 0xaf, 0xf7, 0x37, 0x20, 0xc9, 0x53,
            0xc5, 0xd7, 0xc5, 0xfd, 0xdf, 0xc1, 0xb7, 0x31, 0xcb, 0x61, 0xf1, 0x1a, 0xcd, 0x80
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
      0xed,
      0xb8,
      0x08,
      0x77,
      0xa9,
      0xa3,
      0x01,
      0x3d,
      0xcf,
      0x1a,
      0x79,
      0x06,
      0x11,
      0x72,
      0x13
    ] => Some((
      967,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd6, 0x01, 0xf6, 0x5e, 0xb6, 0xe8, 0x19, 0x87, 0x46, 0x3a, 0x68, 0x5d, 0x75, 0xfa, 0x7c, 0xe3, 0xbc, 0x99,
            0x07, 0x9e, 0xfc, 0x49, 0x24, 0x5a, 0xb3, 0x8c, 0x5c, 0xd5, 0xc2, 0x1d, 0xfa, 0x14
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
      0x00,
      0xd4,
      0x50,
      0xd7,
      0xf6,
      0x4c,
      0x9a,
      0xd1,
      0xbe,
      0x52,
      0x36,
      0xb5,
      0xe0,
      0xce,
      0x73,
      0xdd
    ] => Some((
      968,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x35, 0xd4, 0x1e, 0xfd, 0x67, 0x11, 0x51, 0x42, 0xe4, 0x22, 0x7e, 0x64, 0xa9, 0x1e, 0xc6, 0x7d, 0xb1, 0xa0,
            0x0e, 0x33, 0x95, 0x71, 0xce, 0xa8, 0x27, 0x99, 0x32, 0xbc, 0x58, 0x42, 0x81, 0x46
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
      0x09,
      0x47,
      0x1c,
      0x71,
      0xc8,
      0xaa,
      0xe0,
      0xe7,
      0x01,
      0x4d,
      0x14,
      0x2d,
      0x54,
      0xfe,
      0x47,
      0x5a
    ] => Some((
      969,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x70, 0x8c, 0x14, 0x24, 0x7b, 0x60, 0xff, 0xff, 0x13, 0x6a, 0xa2, 0x6d, 0xa4, 0x6c, 0x06, 0x19, 0x4a, 0xfc,
            0xdb, 0x53, 0x42, 0xed, 0x45, 0xc4, 0x82, 0xd1, 0xa7, 0xb5, 0xbb, 0x77, 0x15, 0xf8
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
      0x5a,
      0xe5,
      0xe1,
      0x26,
      0x81,
      0x9b,
      0x9a,
      0xc8,
      0xbd,
      0xea,
      0xf6,
      0xe8,
      0x37,
      0x33,
      0x46,
      0xe2
    ] => Some((
      970,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x49, 0x01, 0xa6, 0x69, 0xa6, 0x74, 0x65, 0x7d, 0xb0, 0x33, 0x0b, 0x98, 0x82, 0xb8, 0xe2, 0x0f, 0xa7, 0xbf,
            0x7e, 0x12, 0x73, 0x35, 0x00, 0xda, 0xb0, 0x6a, 0x8b, 0xad, 0x2a, 0x2e, 0x5f, 0x15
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
      0xda,
      0x23,
      0x29,
      0x1b,
      0x08,
      0xd3,
      0xbf,
      0xa7,
      0x63,
      0xa4,
      0xa9,
      0x7d,
      0x2e,
      0x57,
      0x5d,
      0x78
    ] => Some((
      971,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9d, 0x8a, 0xd9, 0x9f, 0x56, 0x60, 0x7b, 0x1d, 0xf3, 0x11, 0xf3, 0x21, 0x32, 0x4b, 0x51, 0x64, 0xa8, 0x31,
            0x68, 0xf0, 0x9d, 0x7b, 0xb3, 0x7f, 0x0c, 0x12, 0x7f, 0xee, 0xc9, 0xeb, 0xd1, 0xf4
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
      0x6a,
      0xdb,
      0x9b,
      0x36,
      0x3f,
      0xac,
      0x2b,
      0x43,
      0xa3,
      0x2a,
      0x98,
      0x21,
      0xec,
      0x19,
      0x77,
      0x8d
    ] => Some((
      972,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa3, 0xfe, 0x51, 0xbd, 0x94, 0x2d, 0x88, 0x49, 0xd0, 0x01, 0xd6, 0x92, 0xb5, 0x34, 0xf9, 0x04, 0x53, 0xb0,
            0x78, 0x9b, 0xca, 0x8f, 0x63, 0x7c, 0x2b, 0x9e, 0x31, 0x13, 0x43, 0xbd, 0xf4, 0xba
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
      0x0a,
      0x5a,
      0xee,
      0xe6,
      0xd4,
      0x15,
      0x24,
      0xba,
      0xc1,
      0x12,
      0x2d,
      0xdf,
      0x56,
      0x42,
      0xbd,
      0x49
    ] => Some((
      973,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7d, 0x5c, 0xcf, 0x98, 0xb6, 0x2b, 0xcd, 0xb1, 0x15, 0xd5, 0x18, 0xc9, 0xa6, 0xcc, 0x6e, 0xe3, 0x58, 0xb6,
            0x0c, 0x90, 0x26, 0x8c, 0x3a, 0x2f, 0x0d, 0x6b, 0xe0, 0xf9, 0x8c, 0xa3, 0xb0, 0xd8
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
      0xa2,
      0x77,
      0x8e,
      0x57,
      0x7b,
      0xa4,
      0x40,
      0xb5,
      0x5f,
      0x78,
      0xa8,
      0x1c,
      0xb9,
      0x02,
      0x4c,
      0x0a
    ] => Some((
      974,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe1, 0xed, 0xcf, 0x03, 0xe3, 0xdc, 0xc5, 0xc6, 0xab, 0x60, 0x21, 0x49, 0x72, 0x90, 0x8f, 0x16, 0x23, 0x96,
            0xa4, 0x6d, 0x9e, 0x6e, 0xe3, 0xc9, 0xfc, 0x1c, 0xdd, 0x72, 0xa7, 0x62, 0xe9, 0x03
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
      0xc3,
      0xf0,
      0x29,
      0xbb,
      0xbc,
      0xe1,
      0x9f,
      0x0c,
      0xa2,
      0xea,
      0x0a,
      0x13,
      0x10,
      0x90,
      0xdb,
      0x01
    ] => Some((
      975,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x75, 0x05, 0x24, 0x73, 0x4b, 0x97, 0x0b, 0x3e, 0xec, 0xaa, 0xf1, 0x8f, 0x60, 0x1a, 0x0f, 0xc3, 0x10, 0xd5,
            0x71, 0xe0, 0x25, 0xdf, 0xac, 0x64, 0x29, 0xfb, 0x22, 0x2e, 0x36, 0xdf, 0xd3, 0x55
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
      0x4c,
      0x17,
      0x16,
      0xb4,
      0x68,
      0x52,
      0x0a,
      0x36,
      0x46,
      0x68,
      0x1d,
      0x72,
      0xd0,
      0xca,
      0x9b,
      0x9d
    ] => Some((
      976,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x26, 0x3b, 0x24, 0xee, 0x8c, 0xdd, 0x58, 0x1b, 0x10, 0x18, 0x94, 0xef, 0x35, 0x6a, 0x66, 0x50, 0x69, 0x74,
            0x18, 0xfd, 0xef, 0x96, 0x73, 0x70, 0x35, 0xbf, 0x21, 0xaf, 0x2c, 0x96, 0x94, 0xa7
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
      0x41,
      0x1d,
      0x6f,
      0x98,
      0x73,
      0x0e,
      0xab,
      0x54,
      0xea,
      0xca,
      0xf5,
      0x4f,
      0xc7,
      0xde,
      0xde,
      0x94
    ] => Some((
      977,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb4, 0xcc, 0xf3, 0x49, 0xe8, 0x55, 0x8e, 0x71, 0x98, 0xaf, 0x4d, 0x20, 0x5c, 0x58, 0x0e, 0xc5, 0x99, 0x18,
            0xdc, 0x33, 0xe3, 0x1c, 0x99, 0xc3, 0x55, 0x8f, 0x82, 0x6f, 0x36, 0x9b, 0x4e, 0xd3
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
      0x82,
      0x56,
      0xed,
      0x90,
      0xa1,
      0x25,
      0xd7,
      0xd9,
      0x21,
      0x80,
      0xfe,
      0x90,
      0x81,
      0x19,
      0xa0,
      0x6c
    ] => Some((
      978,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf2, 0xc1, 0x4c, 0x62, 0xdf, 0xe7, 0xbe, 0x63, 0x44, 0x90, 0x88, 0x2f, 0xa0, 0x14, 0x35, 0x14, 0xed, 0x1f,
            0x8c, 0xa4, 0x39, 0xde, 0x5e, 0x4b, 0x7f, 0x6a, 0xd9, 0x33, 0x28, 0xba, 0xfa, 0xe0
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
      0xba,
      0x05,
      0xa6,
      0x87,
      0xcc,
      0x8c,
      0x7f,
      0x9f,
      0x57,
      0xd8,
      0x83,
      0x5d,
      0x63,
      0xea,
      0x94,
      0xb2
    ] => Some((
      979,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc6, 0x14, 0x6d, 0xb4, 0xd1, 0xef, 0x70, 0x1e, 0xd2, 0xe8, 0x9e, 0x18, 0x01, 0x28, 0xc0, 0x0c, 0x68, 0x62,
            0x64, 0xd1, 0x5e, 0xf8, 0x0d, 0xe4, 0xfc, 0xaf, 0xa5, 0xd7, 0x5d, 0x51, 0x0b, 0x00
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
      0x61,
      0x30,
      0xf7,
      0x9a,
      0xb8,
      0x47,
      0x91,
      0x94,
      0x7d,
      0x24,
      0x20,
      0xdf,
      0x91,
      0x17,
      0x5f,
      0x22
    ] => Some((
      980,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2f, 0xdf, 0x3c, 0x38, 0xed, 0x9e, 0x3b, 0x91, 0x44, 0xc9, 0x5c, 0xb5, 0xd3, 0x21, 0xf6, 0x8e, 0xa2, 0x1a,
            0x89, 0xc4, 0xed, 0xb3, 0xd6, 0xc2, 0xf7, 0x8b, 0xee, 0xee, 0x0d, 0x6b, 0x16, 0x7e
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
      0x64,
      0x27,
      0x2c,
      0x06,
      0x37,
      0x30,
      0x01,
      0xe6,
      0x9c,
      0x49,
      0x2b,
      0x78,
      0x03,
      0x9f,
      0x0e,
      0xb9
    ] => Some((
      981,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa7, 0x2f, 0x0e, 0xde, 0xd7, 0x9d, 0x60, 0xaa, 0x52, 0x1d, 0xc6, 0x3c, 0xaa, 0x7e, 0xc1, 0xd6, 0xf0, 0x7e,
            0x10, 0x7f, 0x73, 0x4d, 0xd1, 0xa4, 0x3b, 0xbd, 0xc0, 0x0e, 0xad, 0x4d, 0xa2, 0x0f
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
      0x94,
      0x72,
      0x23,
      0x21,
      0xd3,
      0xab,
      0x4d,
      0xc4,
      0xaf,
      0xf7,
      0x8e,
      0x01,
      0x33,
      0x66,
      0x65,
      0x1b
    ] => Some((
      982,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x06, 0x98, 0xd7, 0x99, 0x9b, 0x06, 0xbb, 0x46, 0xc5, 0x04, 0x21, 0x09, 0x94, 0xfc, 0x71, 0x4f, 0xfe, 0x7f,
            0x94, 0xa7, 0x76, 0x78, 0x99, 0x73, 0xa0, 0x47, 0x67, 0x4b, 0x99, 0x23, 0x26, 0x9c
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
      0x87,
      0x8e,
      0x5a,
      0x5c,
      0x0f,
      0xae,
      0xcc,
      0xe9,
      0x14,
      0x1e,
      0x9c,
      0x72,
      0x8b,
      0xd2,
      0x01,
      0x03
    ] => Some((
      983,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1b, 0x45, 0x97, 0x65, 0x7b, 0xfa, 0xb5, 0x77, 0x94, 0x84, 0x36, 0xaa, 0x8b, 0xaf, 0x7a, 0x65, 0x6d, 0x34,
            0x23, 0xc5, 0x02, 0x41, 0x92, 0xf5, 0x55, 0x6b, 0xb3, 0x59, 0xbd, 0xc2, 0xc7, 0x23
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
      0x68,
      0x39,
      0x5d,
      0xcb,
      0x1a,
      0xa0,
      0xa2,
      0xdf,
      0xb8,
      0x8f,
      0xcb,
      0x14,
      0x99,
      0x17,
      0xa8,
      0x75
    ] => Some((
      984,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xec, 0xb8, 0x11, 0xe0, 0x82, 0xde, 0xb2, 0x72, 0x33, 0xe7, 0xd6, 0x82, 0x99, 0xb5, 0x40, 0xaf, 0x02, 0x2c,
            0x93, 0xaf, 0x8b, 0x5c, 0xbe, 0xd4, 0x58, 0x1f, 0xe3, 0xe3, 0x5a, 0x71, 0xa4, 0x28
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
      0x56,
      0x5d,
      0x22,
      0x4e,
      0x33,
      0x86,
      0x18,
      0xd0,
      0x3e,
      0xa3,
      0x3c,
      0x64,
      0x54,
      0x69,
      0x35,
      0xbe
    ] => Some((
      985,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe1, 0x99, 0x82, 0x10, 0x03, 0x58, 0x65, 0x3a, 0xdd, 0x61, 0x51, 0xef, 0x5c, 0x0f, 0x4a, 0x85, 0xcb, 0xb4,
            0x24, 0xa6, 0x21, 0x50, 0x9c, 0xbd, 0x45, 0x18, 0x2b, 0xdf, 0xc6, 0x59, 0x37, 0xf5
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
      0xf6,
      0xa7,
      0x53,
      0xdd,
      0xfe,
      0x0e,
      0xdd,
      0x4a,
      0x16,
      0x8c,
      0x20,
      0x9f,
      0x19,
      0xe8,
      0x84
    ] => Some((
      986,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf1, 0x4b, 0x1b, 0x10, 0x93, 0x6a, 0x01, 0x44, 0x42, 0x9f, 0xbc, 0x19, 0x0e, 0x34, 0x71, 0x6d, 0xde, 0x8f,
            0xcd, 0xab, 0xfc, 0x5f, 0x14, 0xcd, 0xc8, 0x90, 0xc4, 0x2c, 0x37, 0x3b, 0x32, 0x2a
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
      0xe5,
      0x5b,
      0xf0,
      0x92,
      0x8d,
      0x8b,
      0xae,
      0x84,
      0x92,
      0x5e,
      0xb3,
      0xfb,
      0xc2,
      0xeb,
      0x55,
      0x24
    ] => Some((
      987,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x58, 0x7f, 0x80, 0x91, 0x4e, 0x88, 0x13, 0x86, 0x51, 0x03, 0x8d, 0x4b, 0x6a, 0x33, 0x79, 0xb8, 0x2f, 0x16,
            0x5c, 0x5f, 0x0b, 0x27, 0xbf, 0x88, 0xda, 0xec, 0xa9, 0x4e, 0x99, 0x3f, 0x6a, 0xdb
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
      0x7c,
      0xf5,
      0xf2,
      0x7a,
      0xad,
      0x4c,
      0xd1,
      0x9a,
      0x87,
      0x5f,
      0xb4,
      0xd5,
      0xf9,
      0xb2,
      0x95,
      0x89
    ] => Some((
      988,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0b, 0x87, 0xf9, 0x8f, 0xe2, 0x40, 0x0e, 0xe9, 0xa4, 0xa6, 0x7f, 0xd7, 0x09, 0xff, 0x86, 0x80, 0xf2, 0x68,
            0x3d, 0x90, 0x24, 0x0f, 0x11, 0x62, 0xf9, 0xd3, 0x12, 0xce, 0x3e, 0xab, 0x69, 0x3e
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
      0xfd,
      0x90,
      0x2f,
      0xa2,
      0xe7,
      0xbf,
      0x85,
      0x07,
      0xfc,
      0x20,
      0x34,
      0xf1,
      0x35,
      0xc1,
      0x4b,
      0x23
    ] => Some((
      989,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x18, 0x5e, 0x26, 0x19, 0xd3, 0x94, 0x27, 0xeb, 0xd7, 0x41, 0xd7, 0xdb, 0x69, 0xca, 0xb2, 0x80, 0xe9, 0x73,
            0xd4, 0x50, 0x37, 0xe8, 0x97, 0xa1, 0x10, 0x33, 0x0b, 0x69, 0xb0, 0x6f, 0x9f, 0x7d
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
      0x47,
      0x2b,
      0xe4,
      0xf2,
      0x23,
      0x34,
      0x52,
      0x12,
      0xb1,
      0x94,
      0x46,
      0x63,
      0x00,
      0x45,
      0x89,
      0xa5
    ] => Some((
      990,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd6, 0x32, 0xf3, 0x8a, 0xaf, 0x12, 0xb4, 0x32, 0x4d, 0x40, 0xc7, 0x2b, 0x65, 0xc0, 0xa2, 0xd0, 0x74, 0xa9,
            0x65, 0x20, 0x0d, 0x19, 0x90, 0xf4, 0xee, 0xc6, 0x2c, 0x5f, 0xbc, 0x08, 0x1a, 0xcc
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
      0x1c,
      0x62,
      0x79,
      0x3f,
      0xfc,
      0x6c,
      0x06,
      0x70,
      0x7f,
      0xdc,
      0x0e,
      0xad,
      0x8b,
      0xe6,
      0x32,
      0xbd
    ] => Some((
      991,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x12, 0x79, 0x90, 0xd6, 0x29, 0xb9, 0x3a, 0x26, 0x16, 0xac, 0x0b, 0xad, 0x33, 0x14, 0xc6, 0x2f, 0xc7, 0x93,
            0xe5, 0x12, 0xb0, 0x5e, 0xe0, 0x9a, 0x21, 0xac, 0x10, 0x4e, 0x2b, 0xe2, 0xb9, 0x38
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
    960 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::render::SkeletonUpdater::sample_animations_4eefebb218(context, (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::render::Skeleton, f32::from_bits((check(args, 1, 9, 32)?) as u32), (check(args, 2, 11, 8)?) as *mut crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_sampleandblend_hkasampleblendjob).map(|_| value(VALUE_VOID, 0)).map_err(status)
    }
    961 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::render::TerrainPlate::compute_axis_aligned_bounds_a504e1919c(
        receiver as *mut crate::native::client::graphics::render::TerrainPlate,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::math::AxisAlignedBounds
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    962 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::render::VerticalFogPlate::compute_axis_aligned_bounds_6a9118e122(
        receiver as *mut crate::native::client::graphics::render::VerticalFogPlate,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::math::AxisAlignedBounds
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    963 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::render::WaterPlate::compute_axis_aligned_bounds_ef5bfded31(
        receiver as *mut crate::native::client::graphics::render::WaterPlate,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::math::AxisAlignedBounds
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    964 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::BgObject::reset_flags_b2761219a6(
        receiver as *mut crate::native::client::graphics::scene::BgObject,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    965 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::BgObjectStainBuffer::initialize_c0925a2eef(
        receiver as *mut crate::native::client::graphics::scene::BgObjectStainBuffer,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::resource::handle::ModelResourceHandle
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    966 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::Camera::screen_point_to_ray_c83fd479ed(
        receiver as *mut crate::native::client::graphics::scene::Camera,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::Ray,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    967 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::Camera::world_to_screen_point_95edb80877(
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::math::Vector2,
        (check(args, 1, 11, 8)?) as *mut crate::native::common::math::Vector3
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    968 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::graphics::scene::CameraManager::instance_00d450d7f6(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    969 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::CharacterBase::create_09471c71c8(
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::game::character::CustomizeData,
        (check(args, 2, 11, 8)?) as *mut crate::native::client::game::character::EquipmentModelId,
        (check(args, 3, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    970 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::CharacterBase::create_deformer_5ae5e12681(
        receiver as *mut crate::native::client::graphics::scene::CharacterBase,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(11, result as u64))
      .map_err(status)
    }
    971 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::CharacterBase::create_render_model_da23291b08(
        receiver as *mut crate::native::client::graphics::scene::CharacterBase,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::resource::handle::ModelResourceHandle,
        (check(args, 1, 11, 8)?) as isize
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    972 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::CharacterBase::destroy_6adb9b363f(
        receiver as *mut crate::native::client::graphics::scene::CharacterBase,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    973 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::CharacterBase::get_dye_for_slot_0a5aeee6d4(
        receiver as *mut crate::native::client::graphics::scene::CharacterBase,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    974 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::CharacterBase::get_equipment_slot_model_a2778e577b(
        receiver as *mut crate::native::client::graphics::scene::CharacterBase,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::character::EquipmentModelId,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    975 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::CharacterBase::get_glasses_slot_model_c3f029bbbc(
        receiver as *mut crate::native::client::graphics::scene::CharacterBase,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::character::EquipmentModelId,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    976 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::CharacterBase::is_free_company_crest_visible_on_slot_4c1716b468(
        receiver as *mut crate::native::client::graphics::scene::CharacterBase,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    977 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::CharacterBase::load_slot_411d6f9873(
        receiver as *mut crate::native::client::graphics::scene::CharacterBase,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    978 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::CharacterBase::on_render_material_8256ed90a1(
        receiver as *mut crate::native::client::graphics::scene::CharacterBase,
        context,
        (check(args, 0, 11, 8)?)
          as *mut crate::native::client::graphics::render::model_renderer_members::OnRenderMaterialParams
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    979 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::CharacterBase::on_render_model_ba05a687cc(
        receiver as *mut crate::native::client::graphics::scene::CharacterBase,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::render::Model
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    980 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::CharacterBase::populate_animations_from_staging_6130f79ab8(
        receiver as *mut crate::native::client::graphics::scene::CharacterBase,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    981 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::CharacterBase::set_equipment_slot_model_64272c0637(
        receiver as *mut crate::native::client::graphics::scene::CharacterBase,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::game::character::EquipmentModelId
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    982 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::CharacterBase::set_free_company_crest_94722321d3(
        receiver as *mut crate::native::client::graphics::scene::CharacterBase,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::kernel::Texture
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    983 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::CharacterBase::set_free_company_crest_visible_on_slot_878e5a5c0f(
        receiver as *mut crate::native::client::graphics::scene::CharacterBase,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    984 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::CharacterBase::set_glasses_slot_model_68395dcb1a(
        receiver as *mut crate::native::client::graphics::scene::CharacterBase,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::game::character::EquipmentModelId
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    985 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::CharacterBase::setup_slot_model_565d224e33(
        receiver as *mut crate::native::client::graphics::scene::CharacterBase,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(11, result as u64))
      .map_err(status)
    }
    986 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::graphics::scene::CharacterUtility::instance_9af6a753dd(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    987 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::Demihuman::ctor_e55bf0928d(
        receiver as *mut crate::native::client::graphics::scene::Demihuman,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    988 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::Demihuman::setup_from_data_7cf5f27aad(
        receiver as *mut crate::native::client::graphics::scene::Demihuman,
        context,
        (check(args, 0, 11, 8)?) as *mut u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    989 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::DrawObject::compute_axis_aligned_bounds_fd902fa2e7(
        receiver as *mut crate::native::client::graphics::scene::DrawObject,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::math::AxisAlignedBounds
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    990 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::DrawObject::compute_oriented_bounds_472be4f223(
        receiver as *mut crate::native::client::graphics::scene::DrawObject,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::math::OrientedBounds
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    991 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::DrawObject::compute_sphere_bounds_1c62793ffc(
        receiver as *mut crate::native::client::graphics::scene::DrawObject,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::math::SphereBounds
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
