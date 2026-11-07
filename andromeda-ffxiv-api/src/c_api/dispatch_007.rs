use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xa3,
      0xfd,
      0x45,
      0x7a,
      0xb0,
      0xc0,
      0xd8,
      0xbd,
      0xba,
      0x59,
      0x24,
      0x23,
      0x17,
      0x43,
      0xb5,
      0x14
    ] => Some((
      224,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xff, 0x74, 0x06, 0x78, 0xe1, 0x3d, 0xe4, 0x72, 0xb4, 0x34, 0x71, 0x6a, 0xa2, 0xfa, 0xd1, 0x75, 0x1f, 0xf7,
            0x58, 0xb6, 0xb7, 0x31, 0x54, 0x14, 0xf2, 0x08, 0x69, 0x0f, 0x95, 0xc8, 0xdf, 0x57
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
      0x0c,
      0xdd,
      0xee,
      0x80,
      0xba,
      0x80,
      0xe9,
      0xa8,
      0xb7,
      0x32,
      0xfa,
      0xb3,
      0x5e,
      0x83,
      0x12,
      0x6f
    ] => Some((
      225,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd9, 0xf2, 0xb3, 0x1a, 0x54, 0xa2, 0x58, 0x28, 0x0b, 0x19, 0xb7, 0x70, 0x68, 0x6b, 0xbb, 0x7a, 0xba, 0x15,
            0x0c, 0xdf, 0xc6, 0xce, 0x2f, 0x75, 0x17, 0x7b, 0xc5, 0x6e, 0x46, 0xb4, 0xa8, 0xdf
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
      0xa1,
      0x94,
      0x3b,
      0x5c,
      0x9d,
      0x1c,
      0xd4,
      0x01,
      0xcb,
      0x1d,
      0x94,
      0x54,
      0x54,
      0x0e,
      0x2d,
      0x1c
    ] => Some((
      226,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8d, 0x94, 0xc3, 0x9b, 0x92, 0x34, 0x5a, 0x01, 0xc2, 0x3f, 0xe0, 0x7c, 0xf7, 0xbe, 0xb3, 0x2b, 0x30, 0x1f,
            0x8d, 0x97, 0xc8, 0x6c, 0x2d, 0x98, 0x2e, 0x50, 0x00, 0xc2, 0x67, 0x87, 0xdf, 0x43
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
      0xb5,
      0xa7,
      0xcb,
      0xc0,
      0xaa,
      0xcf,
      0xf5,
      0xb2,
      0x65,
      0xf8,
      0x1a,
      0x36,
      0xf8,
      0xc2,
      0x50,
      0xf4
    ] => Some((
      227,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x16, 0x0d, 0x54, 0x04, 0x3d, 0x27, 0x14, 0x78, 0x52, 0x0d, 0xaa, 0xb3, 0x9c, 0x2a, 0xc3, 0x95, 0x1d, 0x05,
            0x23, 0xe7, 0x10, 0xd5, 0x9a, 0xab, 0x5c, 0x06, 0xa0, 0xd7, 0x61, 0x5c, 0x61, 0x1d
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
      0x5e,
      0xc0,
      0xc1,
      0x1a,
      0xf0,
      0x3f,
      0x12,
      0x2e,
      0xe4,
      0xb7,
      0x6a,
      0x3a,
      0xb5,
      0x6d,
      0x9d,
      0x8d
    ] => Some((
      228,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x32, 0x7f, 0x2e, 0x19, 0x5d, 0x3d, 0x07, 0x81, 0x43, 0x40, 0xb4, 0x96, 0x0b, 0xa8, 0xba, 0x64, 0x39, 0xbe,
            0x7e, 0x74, 0xa9, 0xc1, 0x2d, 0x3a, 0x60, 0xdf, 0xda, 0x3e, 0x86, 0x2f, 0x19, 0xf0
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
      0x28,
      0xe5,
      0x13,
      0x33,
      0x43,
      0xdc,
      0xcb,
      0x9e,
      0xe7,
      0x2a,
      0x64,
      0xec,
      0x8b,
      0x9b,
      0xa4,
      0x34
    ] => Some((
      229,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd1, 0x34, 0xff, 0xe2, 0xc6, 0x3c, 0x70, 0x5b, 0x51, 0x07, 0x02, 0x9d, 0x9b, 0xc1, 0x98, 0x8a, 0xf7, 0x2f,
            0xf0, 0x4c, 0x7f, 0x36, 0xd1, 0x03, 0x5f, 0x7a, 0xb7, 0x4b, 0x08, 0xbc, 0x3f, 0xbc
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
      0x0e,
      0x8b,
      0x8d,
      0x9a,
      0x7c,
      0xd5,
      0xb6,
      0x8d,
      0x59,
      0x4a,
      0xc7,
      0x11,
      0xb2,
      0xde,
      0xa7,
      0xef
    ] => Some((
      230,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf3, 0x77, 0x66, 0xdc, 0x41, 0x63, 0xae, 0xc7, 0x6c, 0x79, 0x77, 0xb2, 0xee, 0x9b, 0x7f, 0x8e, 0x54, 0xab,
            0x56, 0xeb, 0x28, 0x32, 0x01, 0x17, 0x2c, 0xb6, 0xe2, 0xf5, 0x53, 0xbd, 0x76, 0x07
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
      0xe5,
      0x7e,
      0xd3,
      0x3d,
      0x5b,
      0x04,
      0x75,
      0x39,
      0x94,
      0xa0,
      0xee,
      0xed,
      0xf2,
      0x19,
      0x5c,
      0xd0
    ] => Some((
      231,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x53, 0x04, 0xf9, 0x49, 0xda, 0x6e, 0xb0, 0x3b, 0x72, 0xe1, 0x42, 0x1b, 0x6f, 0x1b, 0x01, 0x85, 0x27, 0x0f,
            0x65, 0xe0, 0xda, 0x58, 0x1b, 0x63, 0x81, 0xaa, 0x1c, 0x2e, 0x36, 0xda, 0x23, 0x14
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
      0x52,
      0x0f,
      0xe6,
      0x15,
      0x83,
      0x6c,
      0xbe,
      0x63,
      0xa6,
      0x77,
      0x75,
      0xe5,
      0xbe,
      0x05,
      0x55,
      0x73
    ] => Some((
      232,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2c, 0xd0, 0xa2, 0x60, 0xda, 0x01, 0xf1, 0x08, 0x88, 0x96, 0x6e, 0x76, 0xb8, 0x95, 0x7e, 0xf2, 0x96, 0xa2,
            0xae, 0x5f, 0x68, 0x30, 0xd8, 0x57, 0xef, 0xbf, 0xbc, 0x7f, 0xf1, 0x6c, 0xc3, 0xdb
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
      0xb9,
      0xff,
      0xa2,
      0x6d,
      0xb6,
      0xb3,
      0x2e,
      0xaf,
      0x5a,
      0x38,
      0x93,
      0xaf,
      0xd3,
      0xee,
      0x58,
      0xac
    ] => Some((
      233,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf4, 0xd5, 0xf7, 0xf0, 0x8a, 0x9c, 0x58, 0xe8, 0x8d, 0xa0, 0xb9, 0x13, 0xb0, 0xea, 0xf3, 0x63, 0x9f, 0x1b,
            0x81, 0xd7, 0x87, 0xb5, 0x3b, 0xbb, 0x0e, 0xee, 0x36, 0x7c, 0x88, 0x3d, 0x9a, 0xb7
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
      0x14,
      0xb9,
      0x76,
      0xf5,
      0xc5,
      0xf3,
      0xec,
      0x5d,
      0x71,
      0x04,
      0xb9,
      0xec,
      0xbc,
      0xd1,
      0xad,
      0xa5
    ] => Some((
      234,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x44, 0x9f, 0xd0, 0xac, 0x84, 0x9d, 0x2b, 0x79, 0x4e, 0x41, 0x01, 0xff, 0x31, 0x19, 0xed, 0x57, 0xcf, 0x00,
            0x20, 0x3e, 0xe7, 0x5b, 0x07, 0x88, 0x88, 0x78, 0xdb, 0xba, 0xdc, 0xf8, 0x81, 0x71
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
      0xe9,
      0xd8,
      0x97,
      0x57,
      0x7e,
      0xe6,
      0xfe,
      0x71,
      0xde,
      0x47,
      0x21,
      0x7c,
      0x10,
      0x84,
      0x57,
      0x3e
    ] => Some((
      235,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x87, 0xa5, 0xdf, 0x1a, 0xd8, 0x0a, 0x7a, 0x01, 0xf5, 0x2b, 0x0a, 0x43, 0xf7, 0x01, 0x94, 0xee, 0xb9, 0xa5,
            0xff, 0x04, 0xbe, 0xa8, 0x93, 0xfe, 0x6e, 0x9c, 0xcd, 0x62, 0x05, 0x49, 0x4d, 0x48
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
      0x06,
      0x69,
      0x65,
      0x0b,
      0xe9,
      0xc9,
      0x74,
      0x3d,
      0x01,
      0xb6,
      0x1e,
      0x70,
      0xfe,
      0xe6,
      0xea,
      0x63
    ] => Some((
      236,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd1, 0xdf, 0x53, 0x04, 0x6c, 0x89, 0xb2, 0x17, 0xe0, 0x38, 0x84, 0x54, 0x81, 0xdf, 0xe9, 0xdb, 0xee, 0x1a,
            0xdb, 0x6b, 0xb1, 0x73, 0x1c, 0xb2, 0x99, 0xf0, 0xe6, 0xab, 0xd7, 0x76, 0x44, 0xc3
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
      0xd8,
      0xb8,
      0x1c,
      0x61,
      0xb4,
      0x68,
      0xc5,
      0xf1,
      0x02,
      0x1d,
      0xb2,
      0xfa,
      0xc0,
      0x04,
      0xc1,
      0x11
    ] => Some((
      237,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe0, 0x30, 0xa9, 0x68, 0x2c, 0xd6, 0x97, 0x6e, 0x8a, 0x88, 0xca, 0xc6, 0x97, 0xb2, 0x31, 0xb6, 0xd1, 0x17,
            0x4b, 0x08, 0xdb, 0x87, 0x5d, 0x2b, 0x08, 0x13, 0xd2, 0x08, 0xe4, 0x92, 0xd0, 0xa0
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
      0x42,
      0xee,
      0xd8,
      0x77,
      0xe8,
      0x3c,
      0xcf,
      0x79,
      0xaf,
      0xa9,
      0x80,
      0x99,
      0x85,
      0xe4,
      0xa2,
      0x23
    ] => Some((
      238,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x93, 0x1e, 0x01, 0x30, 0xe9, 0xd0, 0xdc, 0xda, 0x8a, 0x51, 0xb2, 0xac, 0xfa, 0x5c, 0x20, 0xcd, 0x5b, 0xdf,
            0xa5, 0xb0, 0xc6, 0xf1, 0x45, 0xad, 0x2c, 0x79, 0x6f, 0x2f, 0xdf, 0x55, 0x82, 0xfa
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
      0x96,
      0xd2,
      0x4e,
      0x94,
      0xb4,
      0x8f,
      0x8f,
      0x8d,
      0x88,
      0xca,
      0xf4,
      0xcc,
      0x98,
      0x80,
      0xe6,
      0xbd
    ] => Some((
      239,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc8, 0xa5, 0x77, 0x18, 0x31, 0x4d, 0xf1, 0xef, 0x52, 0xdd, 0xf1, 0xc7, 0x7e, 0xfc, 0x8c, 0xde, 0xe7, 0x9a,
            0x9d, 0x2a, 0x57, 0x75, 0xbe, 0x6e, 0x27, 0x13, 0xd0, 0xab, 0xb0, 0x95, 0xec, 0xbd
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
      0xaf,
      0x53,
      0x8e,
      0xaf,
      0x16,
      0x06,
      0xcb,
      0x38,
      0x13,
      0x12,
      0x8e,
      0xb2,
      0xab,
      0x1c,
      0x88,
      0x0a
    ] => Some((
      240,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x57, 0x6d, 0x7a, 0xb0, 0x89, 0x4a, 0xad, 0x9f, 0xf6, 0xda, 0xa2, 0xa1, 0x9f, 0xed, 0x27, 0x51, 0xa6, 0xd4,
            0xb0, 0x48, 0x3f, 0x55, 0x2e, 0xab, 0x1b, 0x88, 0xcc, 0x21, 0xe1, 0x07, 0x2f, 0x29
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
      0x72,
      0x51,
      0x17,
      0xc5,
      0xfa,
      0x64,
      0x3f,
      0x2a,
      0xca,
      0x98,
      0x1d,
      0xca,
      0xed,
      0xca,
      0x68,
      0x3d
    ] => Some((
      241,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x08, 0xb1, 0x0e, 0x07, 0xdd, 0x31, 0xfb, 0x2f, 0x40, 0xac, 0xe5, 0x1c, 0xae, 0xac, 0x24, 0x46, 0x10, 0x6e,
            0xab, 0xb9, 0xe2, 0xd9, 0x52, 0xc2, 0x73, 0x3f, 0xa0, 0xde, 0x4d, 0x21, 0xa5, 0x8d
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
      0xf9,
      0xfb,
      0xe6,
      0x14,
      0x86,
      0xcb,
      0x17,
      0x53,
      0x8c,
      0xd4,
      0x00,
      0xd4,
      0x47,
      0x2b,
      0x7d,
      0x30
    ] => Some((
      242,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbe, 0x40, 0x09, 0xe0, 0xb7, 0xa7, 0xdb, 0x09, 0x0e, 0x98, 0x52, 0x6a, 0xe5, 0x51, 0x21, 0x49, 0xb1, 0x91,
            0x5d, 0xa2, 0xf1, 0x87, 0x5b, 0x7c, 0x94, 0xb0, 0x78, 0x78, 0xb8, 0xc6, 0x9b, 0x37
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
      0x7b,
      0x9f,
      0xca,
      0xaa,
      0xf7,
      0x0b,
      0x85,
      0x7d,
      0x55,
      0x15,
      0xe9,
      0x42,
      0xb4,
      0x28,
      0xb1,
      0x73
    ] => Some((
      243,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8c, 0x71, 0x21, 0xce, 0x56, 0x78, 0xba, 0x23, 0xaf, 0x90, 0xc3, 0xb5, 0x79, 0x47, 0xf9, 0x72, 0x72, 0x57,
            0x9f, 0xc5, 0xb5, 0x57, 0xc0, 0x65, 0x70, 0xc5, 0xcb, 0xb2, 0x6b, 0xd5, 0x2c, 0xd0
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
      0xdd,
      0x35,
      0x81,
      0x80,
      0xbb,
      0xf7,
      0xd9,
      0xfb,
      0x15,
      0x4c,
      0x75,
      0x5b,
      0xa9,
      0x39,
      0x8d,
      0x05
    ] => Some((
      244,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x71, 0x94, 0xbf, 0x87, 0x7e, 0xab, 0xc8, 0x0b, 0xf7, 0x2e, 0x70, 0xbf, 0x67, 0xed, 0x3b, 0x4c, 0x09, 0x7c,
            0x19, 0xd4, 0xb0, 0x90, 0x35, 0xa8, 0x57, 0x3d, 0x7b, 0x74, 0x0a, 0xd4, 0x60, 0x89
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
      0x27,
      0x37,
      0xaf,
      0xe7,
      0x81,
      0xdd,
      0x17,
      0xc9,
      0xcd,
      0x09,
      0xd6,
      0x55,
      0xe6,
      0x27,
      0x77,
      0xfa
    ] => Some((
      245,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xca, 0x49, 0xf3, 0x9d, 0x9d, 0x6e, 0xb3, 0xea, 0xa0, 0x70, 0xb9, 0xc5, 0xe7, 0x17, 0x21, 0x4b, 0x1a, 0xc6,
            0x8a, 0x75, 0x5c, 0x4e, 0x90, 0x99, 0x15, 0xa2, 0xe0, 0x81, 0x02, 0x2e, 0xb3, 0x21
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
      0x56,
      0xc9,
      0x03,
      0xf5,
      0x9c,
      0x2f,
      0x4a,
      0x2c,
      0x96,
      0x68,
      0x3c,
      0xa8,
      0xdf,
      0x5e,
      0x7a,
      0x68
    ] => Some((
      246,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x39, 0xff, 0x6f, 0xf2, 0x7f, 0xc8, 0x6e, 0xcf, 0x73, 0x11, 0xe6, 0x2f, 0x2e, 0xb3, 0xaf, 0xff, 0x1e, 0x1f,
            0xf7, 0x3b, 0xb0, 0xac, 0x99, 0xaf, 0xac, 0x0d, 0xe1, 0x70, 0x8b, 0x57, 0x52, 0xb2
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
      0x21,
      0xee,
      0xec,
      0x6e,
      0x22,
      0x89,
      0x41,
      0x71,
      0xfe,
      0x9c,
      0x6b,
      0x9c,
      0x6a,
      0x6a,
      0xc2,
      0xb9
    ] => Some((
      247,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x92, 0xc8, 0x68, 0xec, 0x0d, 0x56, 0xac, 0x1d, 0x97, 0xc7, 0xc7, 0x9f, 0xdb, 0xe5, 0xdd, 0x8c, 0xee, 0x37,
            0xb9, 0xb6, 0x0f, 0x24, 0xda, 0x52, 0x6e, 0x6b, 0x37, 0x4d, 0xe0, 0xcf, 0x1e, 0x9c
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
      0xa0,
      0x49,
      0xb4,
      0xc4,
      0xa6,
      0xdb,
      0x7f,
      0xc3,
      0x83,
      0xc3,
      0xbd,
      0xb2,
      0x73,
      0x33,
      0x75,
      0x4a
    ] => Some((
      248,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa5, 0x28, 0x9b, 0xca, 0xa2, 0x67, 0x60, 0x88, 0xda, 0x0a, 0xcc, 0x17, 0xe4, 0x83, 0x4a, 0xa1, 0x87, 0x99,
            0x5e, 0x7f, 0xc8, 0x03, 0xd0, 0x10, 0xc3, 0x1c, 0xb9, 0xc3, 0x56, 0xfa, 0xb5, 0xdc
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
      0x6c,
      0x93,
      0xeb,
      0xc2,
      0x4c,
      0xe7,
      0x8c,
      0xd3,
      0x4e,
      0xca,
      0x3c,
      0xf9,
      0xbd,
      0xd1,
      0xaf,
      0x0a
    ] => Some((
      249,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf2, 0xa8, 0x36, 0x54, 0x6e, 0xa7, 0x8b, 0x1e, 0xfb, 0xb5, 0xec, 0xda, 0x24, 0x3c, 0xee, 0x5d, 0xc5, 0xa4,
            0x0c, 0xfb, 0x85, 0x60, 0x4d, 0xd6, 0xa0, 0x8f, 0x88, 0x16, 0x22, 0x59, 0x18, 0xea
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
      0xaf,
      0xef,
      0xdd,
      0x40,
      0x67,
      0xa5,
      0x5f,
      0xe3,
      0xa3,
      0x78,
      0x73,
      0xd0,
      0x9f,
      0x64,
      0x56,
      0x0e
    ] => Some((
      250,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x39, 0xa4, 0x2f, 0x94, 0xb6, 0x66, 0x72, 0x26, 0x95, 0xa4, 0x7f, 0x3b, 0xfa, 0x3e, 0xc6, 0x5d, 0xdc, 0xfb,
            0x3e, 0x1a, 0xa5, 0x44, 0x58, 0x38, 0x3d, 0x95, 0x76, 0xcf, 0xeb, 0xab, 0x55, 0x9a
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
      0xc3,
      0x61,
      0xa8,
      0x0f,
      0xfe,
      0x77,
      0x0d,
      0xfb,
      0xb8,
      0x72,
      0x9d,
      0x36,
      0x03,
      0x6b,
      0x7d
    ] => Some((
      251,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x30, 0xf1, 0xd4, 0xd2, 0x3d, 0xea, 0x23, 0xc8, 0x09, 0x8a, 0x14, 0x0e, 0x96, 0x99, 0xda, 0xac, 0xd5, 0x11,
            0xa8, 0x3e, 0x01, 0xff, 0x38, 0x6b, 0xc9, 0xff, 0xf5, 0xab, 0x74, 0x6b, 0xa7, 0x62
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
      0x8a,
      0x90,
      0x11,
      0x77,
      0xc6,
      0xf5,
      0x7f,
      0x1e,
      0x20,
      0xa7,
      0x09,
      0xbf,
      0x04,
      0xd7,
      0x70
    ] => Some((
      252,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x87, 0x9d, 0x56, 0xf8, 0xf3, 0xcb, 0xb6, 0xae, 0x75, 0x38, 0xdb, 0x01, 0xe6, 0x1f, 0x17, 0x5e, 0x4e, 0x2b,
            0x03, 0x0a, 0x71, 0x7b, 0xf6, 0x0d, 0xc8, 0xca, 0xd7, 0x8a, 0xd7, 0x25, 0x41, 0xdf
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
      0x1f,
      0x78,
      0xd5,
      0x52,
      0x35,
      0x6f,
      0xe0,
      0x6e,
      0x87,
      0xd6,
      0x60,
      0xc5,
      0x12,
      0x1d,
      0x18,
      0x66
    ] => Some((
      253,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa3, 0x8b, 0x0a, 0x29, 0x6e, 0xbf, 0x91, 0xe8, 0xf5, 0x57, 0x3e, 0x36, 0x1d, 0x67, 0x95, 0xeb, 0xc6, 0x86,
            0x46, 0xa2, 0xd9, 0x6a, 0x20, 0x63, 0xd8, 0x63, 0x19, 0x9d, 0xc4, 0x8e, 0x54, 0xa9
          ]
        },
        argument_count: 6,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x20,
      0x44,
      0xd0,
      0xd4,
      0x22,
      0xb7,
      0x58,
      0x96,
      0x2f,
      0xca,
      0xfd,
      0x25,
      0x23,
      0xd3,
      0x42,
      0x25
    ] => Some((
      254,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf7, 0x2d, 0x58, 0x99, 0x3b, 0x7b, 0x64, 0xa5, 0x06, 0xed, 0xb2, 0xb0, 0x90, 0xc4, 0x74, 0x3b, 0xbd, 0x1c,
            0x98, 0xa4, 0xd2, 0x0e, 0xc9, 0xd4, 0xf9, 0x56, 0xb2, 0xbc, 0xaf, 0xed, 0x4a, 0x2e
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
      0x55,
      0xce,
      0x4b,
      0xd6,
      0xb2,
      0x35,
      0x15,
      0x47,
      0x94,
      0x67,
      0x1c,
      0x5d,
      0x9c,
      0xc7,
      0xae,
      0xa6
    ] => Some((
      255,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x20, 0xb1, 0x74, 0x2b, 0x48, 0x3a, 0x6e, 0x4c, 0x91, 0xb5, 0xef, 0x22, 0x71, 0xc3, 0x6c, 0x10, 0x1e, 0x1d,
            0x8a, 0xcf, 0x8d, 0xb6, 0xd5, 0xc1, 0xd4, 0xaf, 0x46, 0xb7, 0xf7, 0x50, 0x6a, 0x6a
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
    224 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::update_timelines_by_bitmask_a3fd457ab0(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::object::GameObject,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 5, 32)?) as u32,
        (check(args, 3, 7, 64)?) as u64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    225 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::event::EventHandlerSelector::instance_0cddee80ba(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    226 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventSceneModuleTaskManager::add_group_pose_task_a1943b5c9d(
        receiver as *mut crate::native::client::game::event::EventSceneModuleTaskManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::event::EventSceneTaskInterface
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    227 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventSceneModuleTaskManager::add_task_b5a7cbc0aa(
        receiver as *mut crate::native::client::game::event::EventSceneModuleTaskManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::event::EventSceneTaskInterface
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    228 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::FishingEventHandler::play_animation_5ec0c11af0(
        receiver as *mut crate::native::client::game::event::FishingEventHandler,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::character::Character,
        (check(args, 1, 3, 16)?) as u16,
        (check(args, 2, 7, 64)?) as u64
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    229 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::FormatStringCallbackInterface::dtor_28e5133343(
        receiver as *mut crate::native::client::game::event::FormatStringCallbackInterface,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    230 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::FormatStringCallbackInterface::handle_callback_0e8b8d9a7c(
        receiver as *mut crate::native::client::game::event::FormatStringCallbackInterface,
        context,
        (check_bool(args, 0)?) as u8,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 2, 7, 64)?) as u64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    231 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::GatheringEventHandler::setup_e57ed33d5b(
        receiver as *mut crate::native::client::game::event::GatheringEventHandler,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut core::ffi::c_void,
        (check(args, 2, 11, 8)?) as *mut crate::native::client::game::object::GatheringPointObject
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    232 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::begin_agent_game_520fe61583(
        receiver as *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    233 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::clear_event_scene_tasks_b9ffa26db6(
        receiver as *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    234 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::close_game_ui_14b976f5c5(
        receiver as *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    235 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::create_e9d897577e(
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    236 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::ctor_0669650be9(
        receiver as *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    237 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::finalize_game_d8b81c61b4(
        receiver as *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    238 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::finalizer_42eed877e8(
        receiver as *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    239 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::get_or_create_director_todo_96d24e94b4(
        receiver as *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    240 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::on_excel_sheet_loaded_af538eaf16(
        receiver as *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void,
        (check(args, 1, 11, 8)?) as *mut *mut *mut core::ffi::c_void,
        (check(args, 2, 7, 64)?) as u64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    241 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::open_game_ui_725117c5fa(
        receiver as *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    242 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::pause_timer_f9fbe61486(
        receiver as *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    243 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::prepare_next_round_7b9fcaaaf7(
        receiver as *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    244 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::reset_agent_and_shared_timelines_dd358180bb(receiver as *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler, context).map(|_| value(VALUE_VOID, 0)).map_err(status)
    }
    245 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::reset_agent_states_except_2737afe781(
        receiver as *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    246 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::send_agent_phase_message_56c903f59c(
        receiver as *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    247 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::send_agent_result_update_21eeec6e22(
        receiver as *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    248 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::send_machine_action_a049b4c4a6(
        receiver as *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    249 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::set_progress_6c93ebc24c(
        receiver as *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    250 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::show_balloon_message_afefdd4067(
        receiver as *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    251 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::show_round_result_e5c361a80f(
        receiver as *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    252 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::start_game_ea8a901177(
        receiver as *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    253 => {
      if args.len() != 6 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::update_agent_and_director_todo_1f78d55235(receiver as *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler, context, (check(args, 0, 6, 32)?) as i32, (check(args, 1, 6, 32)?) as i32, (check(args, 2, 6, 32)?) as i32, (check(args, 3, 6, 32)?) as i32, (check(args, 4, 6, 32)?) as i32, (check(args, 5, 6, 32)?) as i32).map(|_| value(VALUE_VOID, 0)).map_err(status)
    }
    254 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::ListenItemCallbackInterface::dtor_2044d0d422(
        receiver as *mut crate::native::client::game::event::ListenItemCallbackInterface,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    255 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::QuestEventHandler::get_todo_args_55ce4bd6b2(
        receiver as *mut crate::native::client::game::event::QuestEventHandler,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::character::BattleChara,
        (check(args, 1, 1, 8)?) as u8,
        (check(args, 2, 11, 8)?) as *mut u32,
        (check(args, 3, 11, 8)?) as *mut u32,
        (check(args, 4, 11, 8)?) as *mut u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
