use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xff,
      0x7f,
      0x09,
      0xec,
      0xa0,
      0xd4,
      0x9c,
      0xae,
      0xae,
      0xcd,
      0xcc,
      0x6c,
      0x39,
      0x25,
      0x9d,
      0xb1
    ] => Some((
      2048,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe1, 0xef, 0x0c, 0xdd, 0xb8, 0x22, 0x99, 0x9f, 0x2e, 0x93, 0x6b, 0xe9, 0x5f, 0x38, 0xbd, 0x1c, 0xe1, 0x05,
            0xc3, 0x0d, 0xb6, 0x73, 0xe1, 0xa4, 0x7d, 0xce, 0x59, 0xd8, 0x78, 0xce, 0x48, 0x5c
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
      0x6b,
      0x29,
      0xf1,
      0xc4,
      0xcd,
      0x80,
      0x8d,
      0x63,
      0x07,
      0xa3,
      0xe0,
      0x3b,
      0xb1,
      0x4f,
      0x6c,
      0x95
    ] => Some((
      2049,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x98, 0xe9, 0xf0, 0x4d, 0x45, 0x49, 0x5b, 0x63, 0x1c, 0xe7, 0xe9, 0x9c, 0xfc, 0xc3, 0xad, 0x33, 0x95, 0xfa,
            0x2e, 0x0b, 0x93, 0x12, 0x5d, 0x42, 0x94, 0x4e, 0xc4, 0x4b, 0x55, 0x77, 0x96, 0x80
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
      0x4e,
      0x1b,
      0x1f,
      0x2e,
      0xc4,
      0x2b,
      0xc7,
      0xae,
      0x42,
      0xda,
      0x4f,
      0x8a,
      0xe9,
      0x3f,
      0xfc
    ] => Some((
      2050,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4d, 0x78, 0xb0, 0xaa, 0xb7, 0x67, 0x99, 0x58, 0xd5, 0xed, 0x4b, 0xc8, 0x38, 0x4d, 0x94, 0xea, 0x19, 0xb3,
            0x5f, 0x86, 0x75, 0xa3, 0xdc, 0x3a, 0x83, 0x52, 0x7f, 0xd7, 0x10, 0x67, 0xae, 0x43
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
      0xf1,
      0xd7,
      0xc2,
      0xee,
      0x36,
      0x16,
      0x66,
      0xdf,
      0x48,
      0x79,
      0x3e,
      0x90,
      0x38,
      0xdc,
      0x93
    ] => Some((
      2051,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xad, 0xae, 0x2c, 0xfe, 0xef, 0x16, 0x72, 0x6a, 0xa8, 0x88, 0x7c, 0xfa, 0x6d, 0x10, 0x98, 0xf7, 0x29, 0xaa,
            0xeb, 0xd5, 0xf7, 0x67, 0xd7, 0x3a, 0xc0, 0x2d, 0x97, 0xe8, 0x0f, 0xb3, 0x50, 0x39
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
      0x51,
      0xf8,
      0x8d,
      0x55,
      0x38,
      0xe1,
      0x69,
      0x6d,
      0x78,
      0x24,
      0xa9,
      0xf1,
      0x18,
      0xb2,
      0xd5,
      0x82
    ] => Some((
      2052,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6f, 0x73, 0x23, 0x92, 0x2c, 0x51, 0xd8, 0x9f, 0xc8, 0x95, 0x89, 0xfe, 0x8e, 0x20, 0x6e, 0x42, 0x1c, 0x5a,
            0xf6, 0x22, 0xc2, 0x7e, 0xad, 0x42, 0x1f, 0xb9, 0xd7, 0x80, 0x7d, 0xbb, 0xff, 0xbc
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
      0x0e,
      0x3b,
      0x2a,
      0x89,
      0x4d,
      0xc6,
      0xab,
      0xff,
      0xfc,
      0x1c,
      0x1e,
      0x12,
      0x76,
      0xdb,
      0x43,
      0x81
    ] => Some((
      2053,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x78, 0xb5, 0xfc, 0xa0, 0xf9, 0x66, 0x08, 0xc6, 0xd2, 0x36, 0xe8, 0x1a, 0xb9, 0xa7, 0x51, 0x0b, 0x95, 0xd1,
            0x9a, 0x40, 0x1b, 0xb8, 0xf2, 0xc3, 0x53, 0xa4, 0x5a, 0x84, 0x2d, 0xc0, 0x8d, 0xa9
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
      0x1d,
      0x60,
      0xe0,
      0xff,
      0x21,
      0xd6,
      0x25,
      0x84,
      0x59,
      0xca,
      0xfe,
      0xe7,
      0xbf,
      0x2e,
      0x8d,
      0x5f
    ] => Some((
      2054,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x60, 0x96, 0x0e, 0x96, 0x7a, 0x0c, 0x7d, 0x82, 0xb3, 0x5a, 0xb1, 0xd4, 0xf2, 0xcc, 0xc7, 0xbc, 0xeb, 0x61,
            0x23, 0xd3, 0x0d, 0x08, 0xf2, 0x6c, 0x8f, 0xfc, 0x5d, 0x86, 0xad, 0xb1, 0xa1, 0x8e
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
      0xc1,
      0x00,
      0xb0,
      0xa7,
      0x83,
      0x5e,
      0x99,
      0xff,
      0x36,
      0xed,
      0xf7,
      0x5d,
      0x7b,
      0x2a,
      0x09,
      0xf5
    ] => Some((
      2055,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9c, 0xc2, 0xa5, 0xd3, 0x14, 0x88, 0x36, 0x1e, 0xab, 0xcd, 0x19, 0x67, 0x95, 0x85, 0x6f, 0x24, 0xfd, 0xb2,
            0x1b, 0x46, 0xe6, 0x51, 0xae, 0x6a, 0xeb, 0xff, 0x5f, 0x79, 0x59, 0x7e, 0xbc, 0x94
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
      0x24,
      0x8a,
      0xdf,
      0x32,
      0xb7,
      0xef,
      0xad,
      0x4f,
      0x15,
      0x8a,
      0x89,
      0x97,
      0x67,
      0xb5,
      0xa7,
      0x11
    ] => Some((
      2056,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x71, 0x07, 0x0b, 0xc3, 0x48, 0xd2, 0xf8, 0xb5, 0x43, 0x0d, 0x45, 0xa2, 0xb7, 0xb0, 0x29, 0x45, 0x11, 0x6f,
            0x80, 0x5e, 0x93, 0x95, 0x82, 0xed, 0x61, 0xa3, 0xbf, 0xdb, 0x8e, 0xd8, 0x8f, 0xeb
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
      0x83,
      0x7e,
      0xb5,
      0x2d,
      0xb9,
      0x6c,
      0xdb,
      0x18,
      0x33,
      0x91,
      0x0d,
      0x9e,
      0x8a,
      0xdd,
      0x95,
      0x6c
    ] => Some((
      2057,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcd, 0x07, 0x54, 0x6d, 0xf9, 0xa5, 0x3a, 0x72, 0xf5, 0x74, 0xfa, 0x72, 0xe6, 0xa9, 0xdc, 0x8a, 0xf8, 0xda,
            0x0f, 0xbd, 0x5f, 0xe8, 0xf5, 0x8b, 0xc8, 0xc9, 0xe1, 0xc8, 0x70, 0xf3, 0xe5, 0x96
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
      0x31,
      0x9d,
      0x28,
      0x48,
      0x05,
      0xd3,
      0xe6,
      0xd1,
      0x52,
      0xad,
      0x27,
      0x97,
      0xe6,
      0xc0,
      0x7c,
      0xa2
    ] => Some((
      2058,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x86, 0x63, 0xcb, 0x13, 0xd5, 0x44, 0x8a, 0x64, 0x88, 0xcf, 0x28, 0xc0, 0xf4, 0xea, 0xc9, 0xa9, 0x5b, 0x85,
            0xbb, 0xa1, 0xe8, 0xd6, 0x58, 0x57, 0xa1, 0x7c, 0xa7, 0x62, 0x9a, 0xa1, 0x4e, 0xcd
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
      0xb6,
      0x97,
      0xca,
      0x33,
      0x89,
      0x9f,
      0x6f,
      0x34,
      0x0b,
      0x5c,
      0x73,
      0xef,
      0x6a,
      0x2c,
      0x3a,
      0x79
    ] => Some((
      2059,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4f, 0xdd, 0x89, 0x02, 0x32, 0x1b, 0x99, 0x30, 0xbe, 0x80, 0x3c, 0x30, 0x18, 0x64, 0xb4, 0x56, 0xcb, 0xc2,
            0x14, 0x4a, 0x66, 0x91, 0xef, 0x20, 0x24, 0x35, 0xed, 0x2e, 0x51, 0x0c, 0xda, 0xc7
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
      0x54,
      0x4a,
      0xa1,
      0x28,
      0x62,
      0x5f,
      0x6b,
      0x95,
      0xb9,
      0xb3,
      0x7e,
      0x1f,
      0xb3,
      0x6f,
      0x3e,
      0x52
    ] => Some((
      2060,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe4, 0x96, 0x99, 0xac, 0x7e, 0xdb, 0x1a, 0x08, 0xba, 0xf5, 0x4c, 0x50, 0xf6, 0x0e, 0x40, 0x9c, 0x57, 0xe9,
            0x46, 0x5a, 0x52, 0xd0, 0xe4, 0xce, 0x1c, 0xd1, 0x35, 0x9f, 0x08, 0x2f, 0x8d, 0xde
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
      0x6c,
      0x63,
      0x2c,
      0x50,
      0x93,
      0x63,
      0x5d,
      0xf8,
      0xb4,
      0xaa,
      0x2e,
      0x59,
      0x30,
      0xf6,
      0xc0,
      0xa9
    ] => Some((
      2061,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x85, 0x28, 0x07, 0x68, 0x30, 0xec, 0x65, 0xc6, 0x64, 0xf4, 0x2c, 0xb8, 0x02, 0x04, 0xd1, 0x97, 0xb9, 0xd5,
            0x54, 0x18, 0x86, 0xa8, 0xf3, 0x56, 0xf8, 0xff, 0x16, 0x21, 0x8e, 0x71, 0x5f, 0xbe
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
      0x43,
      0x99,
      0x45,
      0xb4,
      0x6d,
      0xb9,
      0x5a,
      0xa3,
      0xf0,
      0xe2,
      0x64,
      0xcd,
      0x50,
      0xcf,
      0x69,
      0xe3
    ] => Some((
      2062,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbe, 0xf7, 0x1a, 0x1b, 0xdc, 0x90, 0x23, 0x8f, 0x6e, 0x6b, 0x90, 0x38, 0x36, 0x75, 0xa8, 0xf0, 0xb2, 0x1a,
            0x8b, 0x71, 0xfa, 0x40, 0x26, 0x4d, 0x69, 0xca, 0xdc, 0x65, 0x5e, 0xbd, 0xd4, 0xf5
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
      0x77,
      0x95,
      0x40,
      0x96,
      0x85,
      0xdf,
      0xdf,
      0x12,
      0xdd,
      0xa1,
      0x48,
      0xf3,
      0xeb,
      0xb2,
      0xd2,
      0xcf
    ] => Some((
      2063,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x91, 0x2e, 0x79, 0x7c, 0x0b, 0x3e, 0x32, 0xfd, 0xc6, 0xfa, 0x24, 0x74, 0xd2, 0x79, 0x01, 0xbd, 0x85, 0x31,
            0x1a, 0xe7, 0x7f, 0xf4, 0xc8, 0x80, 0xd7, 0x92, 0xeb, 0x46, 0x97, 0x03, 0x73, 0x6a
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
      0x6b,
      0x98,
      0x6b,
      0x1c,
      0x3a,
      0x53,
      0x9e,
      0x34,
      0x2d,
      0x15,
      0x03,
      0x17,
      0xe2,
      0x80,
      0xa9,
      0x59
    ] => Some((
      2064,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x00, 0x6b, 0x66, 0xf8, 0x33, 0x97, 0xeb, 0x5b, 0x65, 0x0e, 0x80, 0x15, 0x2b, 0x85, 0x20, 0xf6, 0xc0, 0x30,
            0x15, 0x5f, 0x80, 0xa9, 0x1c, 0xc2, 0x08, 0x32, 0xf4, 0xc8, 0x27, 0x5d, 0xe3, 0xcf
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
      0x5e,
      0xeb,
      0xd1,
      0xbb,
      0x83,
      0xc2,
      0xd0,
      0x4e,
      0x61,
      0xae,
      0xe6,
      0xe6,
      0x31,
      0xb9,
      0x01,
      0xdb
    ] => Some((
      2065,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x85, 0xf6, 0xf3, 0xa2, 0x7f, 0xbd, 0xd4, 0x83, 0x51, 0x71, 0x65, 0x62, 0xfe, 0x6b, 0x69, 0xf2, 0x8e, 0xdc,
            0x88, 0x85, 0x91, 0x6c, 0x5f, 0xf9, 0xb4, 0x42, 0xd0, 0x7c, 0x2f, 0x42, 0x53, 0xd7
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
      0xfd,
      0x23,
      0x8b,
      0x88,
      0xf3,
      0xca,
      0xfd,
      0x41,
      0x30,
      0x63,
      0x06,
      0x67,
      0xb5,
      0x6b,
      0x44,
      0x3c
    ] => Some((
      2066,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x43, 0x8d, 0x93, 0xbd, 0x28, 0xf6, 0x43, 0x9e, 0x54, 0xea, 0xb7, 0x6a, 0x8d, 0xf4, 0x3f, 0xf9, 0xf1, 0xf7,
            0x06, 0xa5, 0x56, 0xbf, 0xf0, 0x20, 0x1a, 0xf0, 0x6c, 0xe0, 0x58, 0x11, 0x9c, 0x5d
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
      0xed,
      0xe9,
      0x81,
      0x04,
      0xc3,
      0x0e,
      0x2d,
      0x72,
      0x9f,
      0x79,
      0x0a,
      0x19,
      0x80,
      0xf9,
      0x1c,
      0xa0
    ] => Some((
      2067,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x10, 0x4d, 0xee, 0x1f, 0xb1, 0x9e, 0xb5, 0x72, 0x7b, 0xb1, 0x2d, 0x4e, 0x08, 0x63, 0x0d, 0x0b, 0xf9, 0x07,
            0x4d, 0xe0, 0x04, 0x33, 0x0e, 0x8d, 0xe0, 0x48, 0x50, 0xe0, 0xfe, 0x7d, 0xed, 0xd2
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
      0x23,
      0x4b,
      0x21,
      0x52,
      0x25,
      0x6c,
      0x01,
      0xa2,
      0x9d,
      0x78,
      0x8b,
      0x74,
      0x0e,
      0x07,
      0x4b,
      0x50
    ] => Some((
      2068,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf5, 0x9c, 0x0c, 0x33, 0xf4, 0x2e, 0x13, 0x65, 0x21, 0x3e, 0x7f, 0x5f, 0xea, 0x05, 0xfe, 0x97, 0x97, 0xe6,
            0xfa, 0x6f, 0x82, 0x65, 0x5a, 0xab, 0x48, 0x80, 0x54, 0x87, 0xba, 0xd5, 0x26, 0xbd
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
      0x30,
      0x17,
      0xdb,
      0x63,
      0x23,
      0xf7,
      0x82,
      0x4f,
      0xf5,
      0x74,
      0x9b,
      0x1f,
      0xb0,
      0x35,
      0xe6
    ] => Some((
      2069,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xca, 0xa8, 0x02, 0xb3, 0x10, 0xec, 0x4c, 0xf9, 0x17, 0x89, 0xe2, 0xff, 0xce, 0x7f, 0x4d, 0x95, 0x26, 0x83,
            0xa0, 0x15, 0xfc, 0x4b, 0xcf, 0x44, 0x54, 0x93, 0xee, 0x81, 0xd1, 0x61, 0x77, 0xe5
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
      0x75,
      0x71,
      0xf5,
      0xb3,
      0x30,
      0x27,
      0x00,
      0xad,
      0xd9,
      0xe5,
      0x42,
      0xd7,
      0x6b,
      0xa2,
      0x69,
      0xba
    ] => Some((
      2070,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x87, 0x8b, 0xed, 0x2a, 0x98, 0x6c, 0xab, 0xb1, 0x17, 0x77, 0x36, 0x36, 0xf8, 0xec, 0xa1, 0x45, 0x1d, 0xcd,
            0xb9, 0x87, 0xe5, 0xa6, 0x51, 0x28, 0xa0, 0xa7, 0x91, 0x5a, 0xbd, 0x8c, 0xc9, 0xe4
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
      0xcc,
      0xdf,
      0x32,
      0x48,
      0x1f,
      0xeb,
      0xf2,
      0x7f,
      0x86,
      0x56,
      0x8d,
      0x89,
      0xfb,
      0xf0,
      0x69,
      0x6f
    ] => Some((
      2071,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x91, 0xe5, 0x19, 0xa9, 0x6d, 0x49, 0xa1, 0x72, 0xcb, 0xa9, 0x3f, 0x38, 0xf1, 0x1a, 0xa4, 0x32, 0x02, 0x94,
            0x54, 0x82, 0xb8, 0x5b, 0x6e, 0x60, 0xab, 0xb2, 0xf3, 0x91, 0x8b, 0xcd, 0x8d, 0xcf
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
      0xdd,
      0x26,
      0xe0,
      0xb8,
      0x7f,
      0x82,
      0x26,
      0x21,
      0x4f,
      0x23,
      0xb6,
      0x70,
      0x9e,
      0xd1,
      0xae,
      0xfe
    ] => Some((
      2072,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x69, 0xba, 0xa2, 0x0d, 0xb4, 0x41, 0x84, 0xa6, 0xb5, 0xf3, 0x15, 0xc8, 0x51, 0x04, 0x40, 0xb6, 0x43, 0xb8,
            0x87, 0x72, 0x56, 0x5a, 0xe2, 0x44, 0xaf, 0xc3, 0x81, 0x60, 0x0e, 0x92, 0xac, 0x29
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
      0x4e,
      0x59,
      0x44,
      0xd8,
      0xfa,
      0xd2,
      0x24,
      0x8b,
      0x23,
      0xd9,
      0x55,
      0xcf,
      0xdd,
      0xe1,
      0x36,
      0x69
    ] => Some((
      2073,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0b, 0xbb, 0x04, 0xe2, 0xa1, 0x71, 0x8e, 0x12, 0x28, 0x12, 0xea, 0x3c, 0xd8, 0x8c, 0xca, 0x88, 0xa3, 0x6a,
            0xaa, 0xf8, 0x04, 0xd3, 0x0d, 0x5a, 0x2c, 0xe8, 0xfc, 0x17, 0xd6, 0xe0, 0x92, 0xdf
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
      0x53,
      0x1c,
      0x83,
      0x62,
      0x8e,
      0x96,
      0x0c,
      0x59,
      0xe4,
      0x18,
      0x7d,
      0x7c,
      0x86,
      0xcc,
      0x8f
    ] => Some((
      2074,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x95, 0x44, 0x24, 0x4a, 0xc5, 0xfa, 0xda, 0xe6, 0x1f, 0xba, 0x42, 0x7f, 0xbc, 0x31, 0x7f, 0xa6, 0x97, 0x93,
            0x98, 0x36, 0x61, 0xa9, 0x66, 0x84, 0xc9, 0xca, 0xd7, 0x5e, 0x34, 0xf9, 0x05, 0x5f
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
      0xe6,
      0x83,
      0xa2,
      0x38,
      0xa9,
      0x0d,
      0x69,
      0x59,
      0x2b,
      0x93,
      0x68,
      0x3c,
      0xdb,
      0x8c,
      0x6c,
      0x86
    ] => Some((
      2075,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb2, 0x74, 0x33, 0x0d, 0xa7, 0x63, 0xa3, 0x15, 0x9c, 0xc8, 0xb4, 0x5e, 0x08, 0x52, 0x44, 0xe5, 0x0f, 0xfb,
            0x5a, 0x16, 0xd4, 0x4d, 0xef, 0x5f, 0xad, 0x5f, 0xda, 0x4e, 0xe1, 0x01, 0x2b, 0x3a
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
      0x1a,
      0x98,
      0xf6,
      0x6e,
      0x13,
      0x1a,
      0x1f,
      0x3c,
      0xa2,
      0x3c,
      0xb4,
      0x55,
      0xc7,
      0xaf,
      0xa5,
      0x33
    ] => Some((
      2076,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x03, 0xf3, 0xf3, 0x85, 0x2d, 0x40, 0x03, 0x91, 0x8b, 0xb0, 0x6e, 0xd0, 0x75, 0xbb, 0xd3, 0xe7, 0xf6, 0x24,
            0xac, 0xe6, 0x63, 0x6e, 0x1c, 0x2d, 0x7c, 0xd4, 0xe8, 0x6c, 0x1b, 0xbe, 0xc3, 0x2f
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
      0x47,
      0x42,
      0xda,
      0xe0,
      0xe5,
      0x6b,
      0x7c,
      0xcd,
      0xac,
      0x97,
      0xb5,
      0xcf,
      0x1c,
      0xd1,
      0xe3,
      0x79
    ] => Some((
      2077,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xba, 0xb7, 0x3a, 0x75, 0x98, 0xf5, 0x6e, 0xdb, 0x12, 0x8f, 0x53, 0x5d, 0x92, 0x58, 0x8f, 0xfd, 0xf4, 0x3f,
            0xf8, 0x3c, 0x6a, 0x52, 0x0b, 0x66, 0xcd, 0xd8, 0xa3, 0x4d, 0x1a, 0x25, 0x1d, 0xa6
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
      0x4f,
      0xab,
      0xb0,
      0x68,
      0x9c,
      0xd7,
      0xfb,
      0xf2,
      0x91,
      0x01,
      0x05,
      0xea,
      0xc0,
      0xb5,
      0x55,
      0xe9
    ] => Some((
      2078,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x81, 0xcc, 0x6f, 0x7f, 0x89, 0x28, 0xd2, 0x91, 0xbd, 0xd6, 0x26, 0xfe, 0x63, 0xe2, 0xc3, 0x9c, 0xc7, 0xaa,
            0xc2, 0x7f, 0x3f, 0x5f, 0x63, 0xab, 0x1b, 0x7e, 0x28, 0x00, 0xd0, 0xcd, 0xae, 0x82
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
      0x20,
      0x01,
      0x0d,
      0x8e,
      0x3e,
      0x05,
      0x1b,
      0xd5,
      0x35,
      0x1d,
      0xd2,
      0xde,
      0x36,
      0xb5,
      0xa3,
      0x5e
    ] => Some((
      2079,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x99, 0x5f, 0xcd, 0x8c, 0xed, 0x77, 0x45, 0x36, 0xee, 0xb2, 0xdb, 0xe0, 0x1b, 0xec, 0x51, 0x28, 0xef, 0x06,
            0x9d, 0xc7, 0x9e, 0xcf, 0xc5, 0x9e, 0xe5, 0xf9, 0x5e, 0xaa, 0x74, 0x5c, 0x10, 0x67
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
    2048 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_mount_list_module_ff7f09eca0(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2049 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_myc_item_module_6b29f1c4cd(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2050 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_myc_note_module_af4e1b1f2e(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2051 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_ornament_list_module_27f1d7c2ee(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2052 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_party_role_list_module_51f88d5538(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2053 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_performance_module_0e3b2a894d(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2054 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_pronoun_module_1d60e0ff21(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2055 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_pvp_set_module_c100b0a783(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2056 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_quick_panel_module_248adf32b7(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2057 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_rapture_atk_module2_837eb52db9(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2058 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_rapture_atk_module_319d284805(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2059 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_rapture_gearset_module_b697ca3389(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2060 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_rapture_hotbar_module_544aa12862(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2061 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_rapture_log_module_6c632c5093(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2062 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_rapture_macro_module_439945b46d(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2063 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_rapture_shell_module_7795409685(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2064 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_rapture_text_module_6b986b1c3a(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2065 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_ready_check_module_5eebd1bb83(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2066 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_recipe_favorite_module_fd238b88f3(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2067 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_recommend_equip_module_ede98104c3(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2068 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_retainer_comment_module_234b215225(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2069 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_retainer_task_data_module_a03017db63(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2070 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_teleport_history_module_7571f5b330(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2071 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_term_filter_module_ccdf32481f(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2072 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_tofu_module_dd26e0b87f(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2073 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_ui3d_module_4e5944d8fa(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2074 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_ui_input_data_74531c8362(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2075 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_ui_input_module_e683a238a9(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2076 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_ui_module_helpers_1a98f66e13(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2077 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_ui_data_module_4742dae0e5(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2078 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_ui_save_pack_module_4fabb0689c(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2079 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_vvd_action_module_20010d8e3e(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
