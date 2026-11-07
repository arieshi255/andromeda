use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xe6,
      0xe8,
      0x4c,
      0xee,
      0x59,
      0xbf,
      0xfd,
      0x0b,
      0x22,
      0x91,
      0xbf,
      0x00,
      0x93,
      0xd4,
      0xa0,
      0x2a
    ] => Some((
      1696,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x28, 0x56, 0xad, 0x9d, 0x51, 0x5a, 0x66, 0xb6, 0x9d, 0x80, 0x67, 0x2b, 0xc1, 0xa4, 0x78, 0xf0, 0xf5, 0x39,
            0x51, 0xf0, 0x64, 0xf1, 0x07, 0xa2, 0xd6, 0x9a, 0x4d, 0x94, 0xae, 0xfb, 0x02, 0xe4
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
      0x99,
      0x31,
      0x1c,
      0x61,
      0x9e,
      0x07,
      0xc9,
      0x97,
      0x40,
      0x95,
      0x5b,
      0x5e,
      0x64,
      0xd7,
      0xf1,
      0x4a
    ] => Some((
      1697,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4e, 0x7d, 0x69, 0x68, 0xda, 0x71, 0x33, 0xa7, 0x2e, 0xa1, 0x70, 0xe3, 0xd9, 0x75, 0x3f, 0xf4, 0xac, 0xf6,
            0xf8, 0x84, 0x36, 0x3e, 0xa2, 0xdd, 0x60, 0x38, 0x8e, 0xad, 0x57, 0x5d, 0x91, 0x6a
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
      0xbe,
      0xa0,
      0xd1,
      0x33,
      0x1b,
      0x2f,
      0xeb,
      0x22,
      0x5c,
      0x73,
      0x56,
      0xbe,
      0x3a,
      0x02,
      0xba,
      0x2c
    ] => Some((
      1698,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf8, 0x82, 0x1e, 0xe9, 0xbc, 0xad, 0x36, 0xf4, 0x54, 0xbd, 0x55, 0x78, 0xa7, 0x5a, 0x27, 0xf3, 0xbb, 0xdb,
            0xb3, 0x88, 0xc9, 0x66, 0xa5, 0x05, 0xc1, 0x00, 0x46, 0xbb, 0xee, 0xc9, 0x98, 0x97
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
      0x4e,
      0x8d,
      0x68,
      0x1a,
      0xd9,
      0x91,
      0xde,
      0x8d,
      0xc0,
      0x8c,
      0x60,
      0xef,
      0x4b,
      0xdc,
      0x42,
      0xbf
    ] => Some((
      1699,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x71, 0x65, 0xc1, 0x14, 0x8a, 0xa0, 0xc6, 0x19, 0xbe, 0xd7, 0x78, 0x4e, 0xe9, 0x46, 0x55, 0xe7, 0x12, 0x6b,
            0x08, 0xc2, 0xa8, 0xc6, 0xe1, 0x59, 0xc8, 0xc5, 0xc1, 0xa5, 0xb2, 0x1c, 0x35, 0xda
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
      0xa7,
      0xed,
      0x27,
      0x2c,
      0x29,
      0x59,
      0x83,
      0x57,
      0xe5,
      0x9a,
      0x59,
      0xed,
      0x2f,
      0x00,
      0x7f,
      0x3b
    ] => Some((
      1700,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe7, 0xdf, 0x89, 0x8f, 0x52, 0xd7, 0xd7, 0x01, 0x0e, 0xe2, 0x6c, 0x7c, 0x60, 0xbf, 0xaf, 0x29, 0xa0, 0xbb,
            0x3d, 0x00, 0x4b, 0x17, 0x1b, 0x94, 0x80, 0xba, 0xbb, 0xea, 0x3d, 0x45, 0x18, 0x91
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
      0x58,
      0x4c,
      0x85,
      0x57,
      0xde,
      0x3a,
      0x87,
      0x86,
      0x31,
      0xa1,
      0xda,
      0x9e,
      0xff,
      0x41,
      0xc0,
      0x3a
    ] => Some((
      1701,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6e, 0xb3, 0xc5, 0x99, 0xa0, 0xf3, 0x21, 0xa4, 0x08, 0x59, 0x31, 0x4a, 0x7b, 0xd3, 0x2d, 0x2f, 0xe6, 0x8a,
            0x87, 0x56, 0xd5, 0x45, 0xf6, 0xc2, 0xf9, 0x36, 0xad, 0xb2, 0xe3, 0x26, 0xd7, 0xce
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
      0x63,
      0x46,
      0x6b,
      0x12,
      0x30,
      0xba,
      0xf5,
      0x5c,
      0x59,
      0x66,
      0xeb,
      0x58,
      0x47,
      0xa1,
      0x20,
      0x44
    ] => Some((
      1702,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x60, 0x10, 0x6e, 0x94, 0x4f, 0x0f, 0xa7, 0x2b, 0xfc, 0xc4, 0xa9, 0x6f, 0xc7, 0x1e, 0xde, 0xf1, 0xbc, 0x15,
            0xb9, 0x7a, 0xe2, 0x0a, 0xd9, 0x2e, 0x66, 0x9e, 0x91, 0xb2, 0xc5, 0xf2, 0x00, 0xf1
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
      0xb8,
      0x04,
      0x33,
      0xb3,
      0x26,
      0x56,
      0x95,
      0x8b,
      0xc1,
      0x08,
      0x44,
      0xe9,
      0x95,
      0x56,
      0x16,
      0x30
    ] => Some((
      1703,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x55, 0x5c, 0x52, 0x15, 0x17, 0x17, 0x94, 0x5c, 0xc4, 0x0b, 0x77, 0x1b, 0x26, 0x17, 0x84, 0x0d, 0x6c, 0xd3,
            0xcc, 0x90, 0x40, 0x0a, 0xd4, 0xba, 0x0b, 0x25, 0x21, 0x1d, 0x54, 0x02, 0x65, 0x54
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
      0xb5,
      0x94,
      0x2c,
      0x56,
      0xe5,
      0x1e,
      0xf4,
      0xee,
      0xaf,
      0xd8,
      0x39,
      0xea,
      0xf9,
      0x9c,
      0x39,
      0x67
    ] => Some((
      1704,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x16, 0x80, 0xce, 0xf1, 0x27, 0x6b, 0x32, 0x86, 0x7b, 0x16, 0x99, 0x73, 0xac, 0x2f, 0x9e, 0x10, 0x3e, 0xca,
            0xa5, 0x40, 0xb5, 0x38, 0x09, 0xd8, 0xad, 0xdb, 0x9e, 0x4b, 0x42, 0xe2, 0xaf, 0x84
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
      0xb7,
      0x8e,
      0xf8,
      0xff,
      0xfb,
      0xa5,
      0x3d,
      0xcf,
      0x8e,
      0xe9,
      0xcc,
      0xfc,
      0x1b,
      0xab,
      0x83,
      0xc8
    ] => Some((
      1705,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x92, 0xa5, 0x08, 0x9f, 0x29, 0xda, 0xc5, 0x2e, 0xfe, 0xed, 0x41, 0x0b, 0xf4, 0xe0, 0xdb, 0xdf, 0x8c, 0x3a,
            0xbd, 0x5d, 0x4d, 0xd6, 0x46, 0xc7, 0xd4, 0x91, 0x6a, 0x74, 0xa9, 0x1b, 0x76, 0xab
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
      0xe8,
      0x69,
      0x9a,
      0xf1,
      0x4b,
      0x2e,
      0xd5,
      0xd0,
      0xa1,
      0x94,
      0x02,
      0x50,
      0xf4,
      0x7c,
      0xf8,
      0x9f
    ] => Some((
      1706,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x00, 0xc5, 0x92, 0xa2, 0x65, 0xe2, 0x57, 0x8b, 0x12, 0x05, 0x0b, 0xd5, 0x6a, 0xe7, 0x0b, 0x7b, 0x00, 0x99,
            0x70, 0xea, 0x50, 0xb9, 0xa3, 0x66, 0x15, 0x12, 0x16, 0xa4, 0xb9, 0x8a, 0xdb, 0xff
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
      0xb0,
      0xfe,
      0xdd,
      0x95,
      0xd5,
      0xdf,
      0x25,
      0x8e,
      0x4c,
      0xfa,
      0xa9,
      0xce,
      0x93,
      0xad,
      0x0e,
      0xa6
    ] => Some((
      1707,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x70, 0xd3, 0xe1, 0xd0, 0x66, 0x10, 0x80, 0x68, 0xde, 0x04, 0x15, 0x31, 0x6d, 0xfe, 0xc2, 0x73, 0xb1, 0x0c,
            0xd9, 0xa9, 0x46, 0x66, 0x61, 0xa4, 0xee, 0xcf, 0x83, 0x5d, 0x63, 0x98, 0x78, 0x69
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
      0x67,
      0xc0,
      0xb5,
      0x28,
      0x65,
      0xca,
      0xea,
      0xdc,
      0x94,
      0xb2,
      0xed,
      0x34,
      0xe5,
      0x2f,
      0x5c,
      0x78
    ] => Some((
      1708,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x88, 0xec, 0xe3, 0x74, 0x2c, 0x6a, 0x6e, 0x57, 0xc1, 0xd6, 0xd9, 0xde, 0x3c, 0xbe, 0xce, 0x80, 0x78, 0xb3,
            0x51, 0xc2, 0x34, 0x46, 0x94, 0x4c, 0x2c, 0x0f, 0x50, 0xfe, 0xa4, 0x57, 0xe9, 0xb7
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
      0xad,
      0xf7,
      0xc8,
      0x57,
      0x09,
      0x81,
      0x77,
      0x13,
      0x31,
      0x02,
      0xd0,
      0x7a,
      0xbd,
      0x03,
      0x69,
      0x3a
    ] => Some((
      1709,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x22, 0x34, 0xfe, 0x81, 0x17, 0xfd, 0x52, 0xb2, 0xa1, 0x39, 0x7a, 0xe0, 0x88, 0x4e, 0xc0, 0x6a, 0x95, 0x7a,
            0x85, 0x6c, 0x9c, 0x4d, 0xb0, 0xdf, 0xc7, 0xbe, 0x0b, 0x66, 0xf7, 0x70, 0xa3, 0xd6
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
      0x5e,
      0x40,
      0x9d,
      0xca,
      0x66,
      0x7d,
      0x4e,
      0xd5,
      0x44,
      0xfb,
      0x70,
      0x40,
      0xa1,
      0x5b,
      0x31,
      0x33
    ] => Some((
      1710,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9d, 0xa7, 0x8e, 0xc0, 0xfb, 0x9c, 0x0c, 0xd6, 0x7a, 0xe3, 0x0f, 0x46, 0xc2, 0x5f, 0xa1, 0xda, 0x67, 0x49,
            0x96, 0xd1, 0xe3, 0xcb, 0x3b, 0xc7, 0x6f, 0x05, 0x2f, 0x0e, 0x66, 0x5e, 0xaa, 0x29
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
      0xd4,
      0x69,
      0x73,
      0xbc,
      0x60,
      0x61,
      0x58,
      0x27,
      0xc0,
      0xd9,
      0x49,
      0x0c,
      0xec,
      0x33,
      0x3c
    ] => Some((
      1711,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfd, 0xdc, 0x73, 0x59, 0xe4, 0x15, 0x2e, 0x2c, 0x9d, 0x15, 0xcb, 0x7c, 0xf2, 0xf6, 0xf0, 0xee, 0xc7, 0x97,
            0x38, 0x1e, 0x6a, 0xe8, 0xfe, 0x1a, 0x47, 0xc4, 0x69, 0x1a, 0xa4, 0x47, 0x50, 0x2a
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
      0xd6,
      0x67,
      0x1d,
      0xcd,
      0x94,
      0x42,
      0x0d,
      0x55,
      0x11,
      0x1f,
      0xbe,
      0x21,
      0x78,
      0xc3,
      0x17,
      0xcb
    ] => Some((
      1712,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd3, 0xd7, 0x98, 0x00, 0xd7, 0x7c, 0xde, 0x1e, 0xaf, 0x52, 0x80, 0x5f, 0xd3, 0xc4, 0x84, 0x7a, 0x07, 0x70,
            0x3c, 0x70, 0x96, 0xc6, 0xdd, 0xb2, 0x0b, 0xfa, 0x7f, 0x3f, 0x98, 0x7d, 0x65, 0xc6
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
      0xa7,
      0x64,
      0xc5,
      0x0e,
      0x08,
      0xd9,
      0x60,
      0xb8,
      0x4b,
      0x51,
      0xb8,
      0xa3,
      0xfa,
      0xdf,
      0x7d,
      0x7a
    ] => Some((
      1713,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xee, 0x53, 0x01, 0x0e, 0xbb, 0x3a, 0x0f, 0x5e, 0x93, 0xf7, 0x86, 0xee, 0x04, 0x97, 0xdd, 0x88, 0x15, 0x66,
            0x90, 0xd0, 0x77, 0x50, 0x32, 0x53, 0x6a, 0xd1, 0xa7, 0xdf, 0xf9, 0x6f, 0xef, 0x29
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
      0xce,
      0x7a,
      0xeb,
      0xed,
      0x5f,
      0x0f,
      0x92,
      0x8d,
      0xe0,
      0x52,
      0x33,
      0x6b,
      0xdc,
      0x3b,
      0x7c,
      0x4e
    ] => Some((
      1714,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x87, 0xa1, 0xf9, 0xc1, 0xd0, 0x65, 0x23, 0xd6, 0xa6, 0x9e, 0xb3, 0x26, 0xaa, 0xcc, 0xe2, 0xf3, 0x5f, 0x0b,
            0xd6, 0x60, 0x78, 0x00, 0x7c, 0xf0, 0x11, 0xdb, 0xe3, 0x4c, 0x57, 0x3e, 0xdc, 0xe1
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
      0xba,
      0x6a,
      0xba,
      0xad,
      0xfd,
      0x3d,
      0xfc,
      0x29,
      0x91,
      0x12,
      0x5e,
      0x55,
      0x06,
      0xeb,
      0x55,
      0xe1
    ] => Some((
      1715,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdd, 0x18, 0xbd, 0x92, 0x08, 0x54, 0x79, 0xf2, 0x0d, 0xe8, 0xf5, 0x16, 0x15, 0xe4, 0xc5, 0xfb, 0x93, 0xf0,
            0x00, 0xb1, 0x0b, 0xd8, 0x78, 0xc3, 0xa6, 0xe0, 0x92, 0x19, 0xdd, 0xb3, 0x61, 0xe5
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
      0xae,
      0xd9,
      0x37,
      0x33,
      0x7e,
      0x36,
      0xd6,
      0x01,
      0x05,
      0x2e,
      0x71,
      0x44,
      0x7c,
      0xca,
      0xeb,
      0x95
    ] => Some((
      1716,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcc, 0x9a, 0xbe, 0x25, 0x33, 0xb5, 0x0a, 0xf1, 0xae, 0xad, 0x48, 0x30, 0xae, 0x35, 0x7b, 0xa6, 0xd3, 0xbb,
            0xa0, 0x61, 0xcc, 0x07, 0xd7, 0x36, 0x3b, 0x07, 0xac, 0x55, 0xe3, 0xa6, 0xd9, 0xed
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
      0xc3,
      0x80,
      0x16,
      0xb4,
      0x35,
      0xbb,
      0x9f,
      0x4e,
      0xf4,
      0x79,
      0x5d,
      0x1c,
      0xb5,
      0x77,
      0x9c,
      0xec
    ] => Some((
      1717,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x14, 0xe0, 0x6d, 0xb0, 0x49, 0x87, 0xe5, 0x48, 0x3e, 0x9e, 0x26, 0xa6, 0xc8, 0x79, 0x3e, 0x77, 0xb0, 0x7b,
            0xa2, 0x0e, 0xee, 0x0c, 0x8e, 0x8a, 0xdd, 0xb1, 0x2b, 0x07, 0xb3, 0x1d, 0x05, 0xf2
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
      0x67,
      0xc2,
      0x40,
      0x2a,
      0x1f,
      0xdd,
      0x9b,
      0xd4,
      0xd2,
      0x6d,
      0xf2,
      0x7c,
      0x3d,
      0x6b,
      0xa2,
      0x1c
    ] => Some((
      1718,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4d, 0x5c, 0x36, 0xca, 0xf8, 0xdc, 0x94, 0x28, 0x41, 0x2f, 0xf2, 0xd0, 0x2a, 0x8a, 0xc3, 0xa7, 0x89, 0x65,
            0x0a, 0xa7, 0x3f, 0x07, 0xfe, 0x59, 0xf0, 0x04, 0x08, 0x76, 0x34, 0x27, 0x6c, 0xa1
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
      0x59,
      0xc4,
      0x38,
      0x34,
      0x61,
      0xd8,
      0xce,
      0xbe,
      0xe1,
      0xf7,
      0x50,
      0xd9,
      0x42,
      0x20,
      0xff,
      0x16
    ] => Some((
      1719,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x22, 0x5c, 0x96, 0x36, 0xaa, 0x52, 0xab, 0x44, 0x22, 0xf9, 0xce, 0x88, 0xfb, 0x28, 0xe7, 0x85, 0xe4, 0xfe,
            0xc8, 0x90, 0x3c, 0xcc, 0x98, 0xd2, 0xc3, 0x2b, 0x29, 0xad, 0x72, 0x29, 0x1b, 0x77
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
      0xb4,
      0x3a,
      0x57,
      0x26,
      0x60,
      0x97,
      0x3f,
      0x88,
      0x3f,
      0x37,
      0x49,
      0x94,
      0x4d,
      0x2a,
      0x35,
      0xed
    ] => Some((
      1720,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe3, 0x19, 0xdd, 0xe5, 0xd9, 0x15, 0x18, 0x1b, 0xf8, 0x16, 0xa2, 0xe3, 0x9d, 0xd4, 0xa1, 0x7d, 0x5b, 0x6e,
            0x79, 0x3a, 0x76, 0x8d, 0xc3, 0x8f, 0x33, 0x29, 0x90, 0x4a, 0x22, 0x44, 0x13, 0xfa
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
      0x8f,
      0xb5,
      0x75,
      0xee,
      0xb0,
      0x73,
      0xd2,
      0xbf,
      0x8b,
      0xce,
      0x96,
      0xf8,
      0x52,
      0x29,
      0x1f,
      0x47
    ] => Some((
      1721,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa4, 0x96, 0xb5, 0x48, 0x30, 0x75, 0xad, 0x64, 0x61, 0x2c, 0x9a, 0x26, 0x34, 0xb0, 0x01, 0x72, 0xf8, 0x78,
            0x6e, 0x65, 0xbe, 0xc1, 0x03, 0x27, 0x71, 0x64, 0x23, 0x83, 0xf3, 0x4a, 0xe2, 0x08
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
      0x30,
      0x71,
      0x69,
      0x33,
      0xa7,
      0x54,
      0x1d,
      0xfe,
      0x96,
      0xe8,
      0xf7,
      0x20,
      0xea,
      0x59,
      0x37,
      0x78
    ] => Some((
      1722,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x97, 0x9a, 0xf1, 0x9d, 0x7a, 0x31, 0xbb, 0x5c, 0xed, 0xff, 0xf9, 0xb6, 0x7c, 0x53, 0x92, 0xfd, 0xa1, 0xf4,
            0xe4, 0x35, 0xb1, 0x72, 0x39, 0x3c, 0x8d, 0xb4, 0x3a, 0xe0, 0x10, 0x94, 0x06, 0x0b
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
      0x7a,
      0x44,
      0xa9,
      0xf7,
      0x51,
      0xfe,
      0x99,
      0xad,
      0xbc,
      0x75,
      0x37,
      0xe0,
      0x8f,
      0x8d,
      0x2e,
      0xfd
    ] => Some((
      1723,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2e, 0x77, 0xc7, 0xc6, 0x51, 0xbc, 0xd0, 0x33, 0xcd, 0x55, 0x62, 0x54, 0x1e, 0xfd, 0x3f, 0x8b, 0x22, 0xe5,
            0x6e, 0x81, 0x11, 0x7d, 0xd5, 0xa0, 0xef, 0x82, 0x67, 0x48, 0xc2, 0x51, 0x6f, 0x5c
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
      0x3a,
      0xa6,
      0x8c,
      0x0f,
      0x92,
      0xcc,
      0xf2,
      0x44,
      0x91,
      0xa8,
      0x23,
      0xf4,
      0xb8,
      0x98,
      0xc9,
      0xe9
    ] => Some((
      1724,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5f, 0x32, 0x62, 0x08, 0x23, 0x67, 0x12, 0x4f, 0x86, 0x6c, 0x94, 0xa5, 0x7d, 0xf6, 0xc4, 0x68, 0x70, 0x88,
            0x19, 0xc8, 0xd2, 0x1c, 0x51, 0xc5, 0x92, 0x21, 0x79, 0x92, 0xc1, 0xa6, 0x64, 0x30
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
      0xd3,
      0xbf,
      0xe6,
      0x1a,
      0x77,
      0xde,
      0x69,
      0xb9,
      0x03,
      0x5b,
      0x3d,
      0x38,
      0x1d,
      0x67,
      0x97,
      0x41
    ] => Some((
      1725,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9f, 0x51, 0x87, 0x16, 0xb0, 0xfb, 0x9e, 0xc3, 0xba, 0x73, 0x51, 0x24, 0x1c, 0xf3, 0x3f, 0x8a, 0xff, 0x10,
            0xcf, 0xa0, 0x55, 0xbd, 0x21, 0x27, 0xe8, 0x1d, 0xc3, 0x11, 0x1c, 0x73, 0x01, 0x05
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
      0xac,
      0x9c,
      0xbd,
      0xb3,
      0xde,
      0xb8,
      0x15,
      0x0a,
      0x75,
      0xd6,
      0xe8,
      0xc3,
      0x18,
      0x7e,
      0x27,
      0x93
    ] => Some((
      1726,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x97, 0x01, 0x1b, 0xb3, 0xac, 0xfc, 0x85, 0xf2, 0x3e, 0x8b, 0xd7, 0x39, 0x8d, 0x9b, 0x16, 0x2c, 0x41, 0x1b,
            0x0f, 0x22, 0x98, 0x10, 0x34, 0xd9, 0x73, 0xe4, 0xf2, 0xd1, 0x1b, 0xf7, 0xfe, 0x00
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
      0x1d,
      0xb6,
      0x3c,
      0x4b,
      0x7d,
      0x31,
      0x69,
      0x7a,
      0x9a,
      0xac,
      0x06,
      0x13,
      0x9a,
      0xb5,
      0xdc,
      0xe3
    ] => Some((
      1727,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6c, 0x08, 0xee, 0x6b, 0x4e, 0x5e, 0x67, 0x4b, 0x3f, 0x04, 0xde, 0x6f, 0x62, 0x63, 0xf4, 0x85, 0x1b, 0xa1,
            0x13, 0x04, 0x78, 0x9c, 0x16, 0x25, 0x56, 0xaf, 0x0f, 0xfc, 0xa7, 0x93, 0x6b, 0x9d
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
    1696 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyDetail::send_update_data_e6e84cee59(
        receiver as *mut crate::native::client::ui::info::InfoProxyDetail,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::info::info_proxy_detail_members::DetailUpdateData
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1697 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyDetail::set_update_class_job_id_99311c619e(
        receiver as *mut crate::native::client::ui::info::InfoProxyDetail,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1698 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyDetail::set_update_looking_for_party_class_job_id_mask_bea0d1331b(
        receiver as *mut crate::native::client::ui::info::InfoProxyDetail,
        context,
        (check(args, 0, 7, 64)?) as u64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1699 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyFreeCompany::request_data_for_character_4e8d681ad9(
        receiver as *mut crate::native::client::ui::info::InfoProxyFreeCompany,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1700 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyInterface::add_data_a7ed272c29(
        receiver as *mut crate::native::client::ui::info::InfoProxyInterface,
        context,
        (check(args, 0, 11, 8)?) as isize,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|result| value(11, result as u64))
      .map_err(status)
    }
    1701 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyInterface::clear_list_data_584c8557de(
        receiver as *mut crate::native::client::ui::info::InfoProxyInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1702 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyInterface::end_request_63466b1230(
        receiver as *mut crate::native::client::ui::info::InfoProxyInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1703 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyInterface::get_entry_count_b80433b326(
        receiver as *mut crate::native::client::ui::info::InfoProxyInterface,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    1704 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyInterface::handle_zone_init_packet_b5942c56e5(
        receiver as *mut crate::native::client::ui::info::InfoProxyInterface,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::network::ZoneInitPacket
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1705 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyInterface::request_data_b78ef8fffb(
        receiver as *mut crate::native::client::ui::info::InfoProxyInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1706 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyLetter::delete_letter_e8699af14b(
        receiver as *mut crate::native::client::ui::info::InfoProxyLetter,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1707 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyLetter::request_reward_delivery_b0fedd95d5(
        receiver as *mut crate::native::client::ui::info::InfoProxyLetter,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1708 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyLetter::take_attachments_67c0b52865(
        receiver as *mut crate::native::client::ui::info::InfoProxyLetter,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1709 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyLinkshell::get_linkshell_info_adf7c85709(
        receiver as *mut crate::native::client::ui::info::InfoProxyLinkshell,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1710 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyNoviceNetwork::leave_5e409dca66(context)
        .map(|_| value(VALUE_VOID, 0))
        .map_err(status)
    }
    1711 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyNoviceNetwork::send_join_request_d2d46973bc(
        receiver as *mut crate::native::client::ui::info::InfoProxyNoviceNetwork,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1712 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyPageInterface::add_page_d6671dcd94(
        receiver as *mut crate::native::client::ui::info::InfoProxyPageInterface,
        context,
        (check(args, 0, 11, 8)?) as isize
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1713 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyPartyInvite::invite_to_party_content_id_a764c50e08(
        receiver as *mut crate::native::client::ui::info::InfoProxyPartyInvite,
        context,
        (check(args, 0, 7, 64)?) as u64,
        (check(args, 1, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1714 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyPartyInvite::invite_to_party_in_instance_by_content_id_ce7aebed5f(
        receiver as *mut crate::native::client::ui::info::InfoProxyPartyInvite,
        context,
        (check(args, 0, 7, 64)?) as u64
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1715 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyPartyInvite::invite_to_party_in_instance_by_entity_id_ba6abaadfd(
        receiver as *mut crate::native::client::ui::info::InfoProxyPartyInvite,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1716 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyPartyMember::change_order_aed937337e(
        receiver as *mut crate::native::client::ui::info::InfoProxyPartyMember,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32,
        (check_bool(args, 2)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1717 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyPartyMember::disband_party_c38016b435(
        receiver as *mut crate::native::client::ui::info::InfoProxyPartyMember,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1718 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyPartyMember::leave_party_67c2402a1f(
        receiver as *mut crate::native::client::ui::info::InfoProxyPartyMember,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1719 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::ListPanel::add_entry_59c4383461(
        receiver as *mut crate::native::client::ui::ListPanel,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::list_panel_members::ListPanelEntry
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1720 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::ListPanel::add_node_b43a572660(
        receiver as *mut crate::native::client::ui::ListPanel,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkResNode,
        (check(args, 1, 3, 16)?) as u16,
        (check(args, 2, 5, 32)?) as u32,
        (check(args, 3, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1721 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::ListPanel::clear_8fb575eeb0(
        receiver as *mut crate::native::client::ui::ListPanel,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1722 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::ListPanel::ctor_30716933a7(
        receiver as *mut crate::native::client::ui::ListPanel,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1723 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::ListPanel::dtor_7a44a9f751(
        receiver as *mut crate::native::client::ui::ListPanel,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1724 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::ListPanel::update_layout_3aa68c0f92(
        receiver as *mut crate::native::client::ui::ListPanel,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1725 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::LogViewer::handle_link_click_d3bfe61a77(
        receiver as *mut crate::native::client::ui::LogViewer,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::LinkData
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1726 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::AchievementListModule::add_to_watchlist_ac9cbdb3de(
        receiver as *mut crate::native::client::ui::misc::AchievementListModule,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1727 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::AchievementListModule::is_on_watchlist_1db63c4b7d(
        receiver as *mut crate::native::client::ui::misc::AchievementListModule,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
