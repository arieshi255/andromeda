use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xdb,
      0x5d,
      0xd7,
      0xb2,
      0x71,
      0x0e,
      0x5a,
      0xa5,
      0xef,
      0x92,
      0x10,
      0x42,
      0x9b,
      0x1f,
      0xf8,
      0xb8
    ] => Some((
      1056,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x01, 0x88, 0x9c, 0x40, 0x66, 0x78, 0x10, 0x99, 0x5b, 0xe8, 0x15, 0x08, 0xd1, 0x8f, 0xd4, 0xdd, 0xfd, 0x89,
            0xc3, 0x1c, 0xef, 0xa7, 0xa3, 0x4e, 0xf6, 0xf7, 0x3c, 0x9b, 0xb1, 0x1d, 0x11, 0x4b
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
      0x54,
      0x79,
      0x7c,
      0xd1,
      0x45,
      0xe9,
      0x7d,
      0x02,
      0x08,
      0xdf,
      0xe2,
      0xf1,
      0x9e,
      0xa1,
      0xa3
    ] => Some((
      1057,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4f, 0x4d, 0x4d, 0xef, 0x00, 0x51, 0xd6, 0x08, 0xb6, 0x0b, 0x4b, 0x1f, 0xa3, 0x17, 0xf2, 0xc7, 0x3b, 0x2f,
            0x35, 0x6b, 0xe5, 0x5a, 0x2b, 0x6e, 0x42, 0x0b, 0x2d, 0x0b, 0x2e, 0x1c, 0x86, 0xc1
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
      0xac,
      0x90,
      0xc8,
      0x12,
      0xde,
      0x7c,
      0xa8,
      0xa3,
      0xcb,
      0xf2,
      0x28,
      0x16,
      0xe0,
      0xac,
      0x41,
      0xea
    ] => Some((
      1058,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfc, 0x8b, 0x5f, 0x57, 0x84, 0x38, 0xfd, 0x5c, 0xe3, 0x09, 0x61, 0xdb, 0xae, 0x94, 0x75, 0xd2, 0x7a, 0xa5,
            0xce, 0x45, 0x62, 0x17, 0x98, 0x99, 0x61, 0xe6, 0x5a, 0xeb, 0x97, 0x2f, 0xc6, 0xdd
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
      0x65,
      0x95,
      0xaf,
      0xca,
      0x7c,
      0xd8,
      0xff,
      0xd0,
      0x44,
      0x47,
      0xe0,
      0x7b,
      0x07,
      0x9d,
      0x6b,
      0x5d
    ] => Some((
      1059,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2b, 0x69, 0xb5, 0xc7, 0xf2, 0x60, 0x9f, 0x04, 0x89, 0x32, 0xfa, 0x7d, 0x4d, 0xe0, 0x01, 0x7b, 0x4a, 0xce,
            0xbf, 0x94, 0x7e, 0xe3, 0x85, 0xf5, 0xaf, 0x8e, 0x89, 0x9c, 0x75, 0x9e, 0xef, 0x2b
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
      0x45,
      0x95,
      0xa0,
      0x1b,
      0xaa,
      0x1d,
      0x12,
      0xc8,
      0x13,
      0x79,
      0x0c,
      0x69,
      0x3e,
      0x4b,
      0xd8,
      0xce
    ] => Some((
      1060,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x38, 0xef, 0xc3, 0xc8, 0xa3, 0x88, 0xc6, 0x34, 0x26, 0xbe, 0x93, 0xe9, 0x14, 0x87, 0xcf, 0xf2, 0xd2, 0x6c,
            0xa9, 0xce, 0x87, 0x24, 0x00, 0x68, 0xe9, 0x19, 0xca, 0xe4, 0x9b, 0x10, 0x13, 0xc0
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
      0xa9,
      0xf4,
      0xd7,
      0x78,
      0x48,
      0xad,
      0xb4,
      0x6c,
      0x4b,
      0xc8,
      0x82,
      0xa3,
      0x01,
      0x44,
      0xf9,
      0x88
    ] => Some((
      1061,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe9, 0xdb, 0x81, 0xf3, 0xd3, 0x2f, 0xa9, 0x03, 0x30, 0x5b, 0xc3, 0xe0, 0x78, 0x67, 0x57, 0x85, 0xc9, 0xfa,
            0x87, 0x3c, 0xf7, 0x84, 0x64, 0xd7, 0x2f, 0xca, 0x8e, 0xf4, 0xe9, 0xdb, 0xcc, 0xe0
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
      0x62,
      0x33,
      0xd5,
      0x88,
      0x88,
      0xdb,
      0xb1,
      0xac,
      0xfb,
      0x97,
      0xe2,
      0x4b,
      0x63,
      0x73,
      0xdb,
      0x62
    ] => Some((
      1062,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x39, 0xf1, 0xbf, 0x0e, 0x12, 0x29, 0x62, 0x34, 0x79, 0x6f, 0x8b, 0x72, 0x08, 0x20, 0x51, 0x7c, 0xc5, 0x09,
            0xc5, 0xf0, 0x1e, 0x58, 0x44, 0xa9, 0x5e, 0xaf, 0x2a, 0x17, 0x67, 0x87, 0x07, 0x43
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
      0xc8,
      0x69,
      0x53,
      0x7c,
      0x0d,
      0x08,
      0xaf,
      0xc9,
      0x0b,
      0x10,
      0x2c,
      0xb9,
      0x2a,
      0x39,
      0x5b,
      0x36
    ] => Some((
      1063,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0e, 0xff, 0xaf, 0x12, 0x60, 0x57, 0xac, 0x00, 0x22, 0x6b, 0x10, 0xe6, 0x2e, 0xd4, 0xe9, 0xb9, 0x78, 0xdb,
            0x7c, 0xce, 0x54, 0x76, 0x5a, 0xe8, 0x03, 0x09, 0x6f, 0x84, 0xe1, 0x05, 0x9e, 0x3c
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
      0x0d,
      0x3b,
      0xc4,
      0xb6,
      0x39,
      0x4b,
      0x3f,
      0x28,
      0x7d,
      0x52,
      0xc1,
      0xdb,
      0x13,
      0x1f,
      0x14
    ] => Some((
      1064,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x88, 0xbd, 0x9c, 0x57, 0x35, 0x48, 0x1a, 0x3f, 0x05, 0x2d, 0x5f, 0xf7, 0x44, 0xb5, 0xfa, 0x04, 0x31, 0x0b,
            0x4b, 0xda, 0xd4, 0xd7, 0x7a, 0x6e, 0x37, 0x80, 0x38, 0xc8, 0x2b, 0x7b, 0xa0, 0xf3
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
      0xe4,
      0xb7,
      0xfc,
      0x82,
      0xc9,
      0xea,
      0x05,
      0x2d,
      0x69,
      0x3e,
      0x02,
      0xa4,
      0xdf,
      0x1c,
      0x32,
      0xf1
    ] => Some((
      1065,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2d, 0xee, 0xdb, 0x46, 0xcf, 0xc0, 0x4b, 0x32, 0xf9, 0x2d, 0x0d, 0xc3, 0x52, 0x6e, 0xd5, 0x85, 0x82, 0xb3,
            0xb3, 0xec, 0x44, 0x2e, 0x9f, 0x53, 0xfd, 0xf1, 0xb7, 0xcb, 0xc4, 0x88, 0x59, 0xac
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
      0x29,
      0x32,
      0x14,
      0xd0,
      0xbe,
      0x45,
      0x5b,
      0x5d,
      0xcc,
      0xdc,
      0x23,
      0xc9,
      0x5f,
      0x6d,
      0xa6,
      0xfe
    ] => Some((
      1066,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x03, 0xd1, 0x08, 0x00, 0x67, 0xb8, 0x8e, 0x59, 0x3d, 0x38, 0x19, 0x39, 0xe6, 0x2e, 0x3a, 0xe3, 0x83, 0xb2,
            0x3f, 0x9f, 0x2c, 0xe6, 0x6e, 0xe2, 0x37, 0x26, 0x01, 0x93, 0x62, 0x1c, 0x5b, 0x9c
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
      0x35,
      0xf1,
      0x89,
      0xa5,
      0xd0,
      0xfb,
      0xda,
      0x95,
      0x36,
      0x0f,
      0xde,
      0x65,
      0x31,
      0xce,
      0x4d,
      0x88
    ] => Some((
      1067,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xee, 0xf2, 0xa2, 0x91, 0x78, 0x1d, 0xce, 0x70, 0xda, 0x40, 0x23, 0xf7, 0xc5, 0xea, 0xce, 0xe9, 0x0d, 0xf4,
            0x7a, 0xc4, 0xa6, 0x0c, 0x66, 0x96, 0x20, 0x78, 0xa9, 0xd3, 0x6c, 0x30, 0xfc, 0xdf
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
      0xc2,
      0x8d,
      0xd7,
      0x16,
      0xdd,
      0xc6,
      0x36,
      0xdb,
      0x30,
      0xdb,
      0x07,
      0xe4,
      0xce,
      0x07,
      0xbb,
      0xf6
    ] => Some((
      1068,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa3, 0x75, 0xa2, 0x0e, 0x29, 0x33, 0xd1, 0x55, 0xee, 0x96, 0xcd, 0x08, 0xe2, 0x6c, 0xda, 0x6e, 0x4f, 0xe5,
            0xa4, 0x2f, 0x61, 0x92, 0xa1, 0xdf, 0xed, 0x9a, 0x39, 0x4d, 0xdf, 0x19, 0xbf, 0x75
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
      0xff,
      0x08,
      0xd5,
      0x7f,
      0xe5,
      0x64,
      0x24,
      0xb9,
      0x96,
      0x84,
      0x75,
      0xeb,
      0xac,
      0x62,
      0x5d,
      0xb3
    ] => Some((
      1069,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa7, 0x08, 0x89, 0x69, 0x92, 0xd4, 0x86, 0xa5, 0x58, 0x23, 0x04, 0x80, 0x8e, 0x78, 0x3d, 0xef, 0xbd, 0x0c,
            0x31, 0x17, 0xfc, 0x18, 0x41, 0x72, 0x92, 0xc8, 0xbd, 0x11, 0x69, 0x9f, 0x0d, 0xce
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
      0x21,
      0x8c,
      0x50,
      0x33,
      0x9c,
      0xa1,
      0x25,
      0x9e,
      0x1d,
      0xac,
      0x52,
      0x78,
      0xdf,
      0x32,
      0xd0,
      0x49
    ] => Some((
      1070,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcd, 0xbe, 0x98, 0xc0, 0x91, 0xc5, 0xc1, 0xab, 0x45, 0x21, 0x89, 0xd5, 0xf9, 0xbf, 0xee, 0x9f, 0x4b, 0x9b,
            0xfc, 0x04, 0x13, 0x08, 0xe3, 0x30, 0xe1, 0xcc, 0xfc, 0xa3, 0x41, 0x1c, 0xd7, 0x66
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
      0xe7,
      0xd5,
      0x30,
      0x2b,
      0xe2,
      0x2c,
      0xf7,
      0xf9,
      0x96,
      0x67,
      0xcc,
      0xa2,
      0xca,
      0xf1,
      0xb5
    ] => Some((
      1071,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x31, 0x25, 0x9b, 0x4e, 0x36, 0xc2, 0xea, 0xc9, 0x9f, 0xe9, 0x9f, 0x27, 0x15, 0xe9, 0x97, 0x48, 0x07, 0x97,
            0x20, 0xcf, 0xb2, 0x3b, 0xb8, 0xdd, 0x2f, 0xdb, 0xc3, 0x16, 0x3f, 0x8c, 0xf6, 0x69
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
      0x36,
      0x28,
      0x84,
      0x78,
      0x4f,
      0x0a,
      0x5f,
      0xd1,
      0xdf,
      0x6d,
      0x6b,
      0xc1,
      0xfa,
      0x5c,
      0x38,
      0xa8
    ] => Some((
      1072,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x21, 0x0e, 0xe8, 0x48, 0x11, 0x97, 0x70, 0xc0, 0x20, 0xc5, 0xa2, 0x99, 0x60, 0xc6, 0x35, 0x6a, 0xa4, 0xca,
            0xb6, 0xf2, 0xbd, 0x51, 0xdf, 0xb0, 0xae, 0x97, 0x3c, 0x21, 0x59, 0x58, 0xb7, 0x30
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
      0xb6,
      0x5e,
      0x80,
      0x66,
      0xcf,
      0xeb,
      0x76,
      0xa5,
      0xff,
      0xfa,
      0xf7,
      0xb7,
      0x40,
      0xee,
      0xde,
      0x8b
    ] => Some((
      1073,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x14, 0x68, 0xbe, 0xba, 0x2f, 0x2f, 0x4b, 0xf0, 0xda, 0x09, 0x9d, 0x11, 0x2e, 0xba, 0x72, 0x4b, 0x5a, 0xab,
            0xcb, 0x41, 0x16, 0x46, 0xae, 0x46, 0xc4, 0xaf, 0xfc, 0x01, 0x3d, 0x97, 0xff, 0x0c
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
      0xe9,
      0x11,
      0xd7,
      0x7b,
      0xee,
      0xdc,
      0x76,
      0x41,
      0xd2,
      0xee,
      0xee,
      0x3a,
      0x96,
      0xe8,
      0x13,
      0xf4
    ] => Some((
      1074,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xde, 0xea, 0x8f, 0xbc, 0x97, 0xb7, 0xb1, 0xdc, 0xe0, 0x77, 0xc2, 0x0a, 0xfc, 0x52, 0x38, 0x95, 0xa0, 0x2e,
            0x7c, 0x39, 0x87, 0x87, 0x1e, 0xff, 0xd9, 0x9b, 0x33, 0x90, 0x84, 0xdb, 0x49, 0xaf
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
      0x55,
      0xc9,
      0x08,
      0x82,
      0x87,
      0xe0,
      0xfc,
      0x68,
      0xb3,
      0x87,
      0xe6,
      0xf3,
      0xee,
      0x5a,
      0x1d,
      0xcf
    ] => Some((
      1075,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x54, 0x70, 0xd6, 0x5b, 0x1a, 0xab, 0x18, 0xff, 0x8e, 0x97, 0x60, 0x2d, 0xda, 0xba, 0x35, 0x6a, 0x2b, 0xf2,
            0x3c, 0xa6, 0x6e, 0x2a, 0xa5, 0xed, 0x20, 0xe9, 0x3e, 0x21, 0xcb, 0xf0, 0x30, 0x10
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
      0x44,
      0xe1,
      0xdc,
      0xb9,
      0xa8,
      0x4d,
      0xf8,
      0x43,
      0x86,
      0xc8,
      0x36,
      0x5e,
      0x03,
      0xe0,
      0x1c,
      0xcb
    ] => Some((
      1076,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x84, 0xdc, 0x93, 0xb9, 0x14, 0xa8, 0xa3, 0x2b, 0xb1, 0xb3, 0x3e, 0x2d, 0xa9, 0xe3, 0xdc, 0x91, 0xfb, 0x3f,
            0xa1, 0xcb, 0x75, 0xb2, 0x7b, 0x69, 0xa3, 0x20, 0x1a, 0xef, 0xf9, 0xa6, 0xbc, 0xd1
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
      0x69,
      0xda,
      0x98,
      0x0e,
      0x99,
      0x7f,
      0xc1,
      0xa7,
      0xf6,
      0x03,
      0x63,
      0xa3,
      0x14,
      0x97,
      0x77,
      0x6d
    ] => Some((
      1077,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf6, 0x4b, 0x32, 0x10, 0x32, 0x6e, 0x57, 0x79, 0xa1, 0x97, 0xcc, 0xe5, 0x6f, 0x74, 0x21, 0xf4, 0xf3, 0x69,
            0x56, 0x80, 0x8b, 0xbb, 0x4c, 0x78, 0x14, 0x38, 0x8d, 0x3b, 0x2e, 0x2b, 0x92, 0x94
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
      0xf8,
      0x19,
      0xc0,
      0x0e,
      0xc7,
      0xd9,
      0xbc,
      0xe6,
      0x21,
      0x55,
      0xbc,
      0x77,
      0x7a,
      0x08,
      0x86,
      0x96
    ] => Some((
      1078,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1d, 0x54, 0xaa, 0xf9, 0x36, 0x8b, 0xfa, 0xe4, 0x97, 0x31, 0x43, 0xa2, 0x14, 0x9d, 0xce, 0xac, 0x1b, 0x88,
            0x06, 0xcb, 0xea, 0x48, 0x24, 0x9c, 0x44, 0xfb, 0xf8, 0x5a, 0xa4, 0xda, 0x1e, 0x16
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
      0x34,
      0x27,
      0x1c,
      0xa9,
      0xc2,
      0xb4,
      0x2f,
      0x57,
      0xab,
      0xa9,
      0xea,
      0xa8,
      0x9b,
      0x22,
      0x3f,
      0xa4
    ] => Some((
      1079,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4c, 0x07, 0x80, 0x2a, 0xb4, 0xa0, 0x6e, 0xf7, 0xb1, 0x92, 0x49, 0x65, 0x9f, 0x82, 0xa7, 0x67, 0xc4, 0x3d,
            0x8e, 0x6b, 0x34, 0xcf, 0x54, 0xa1, 0x28, 0xc0, 0x0a, 0xce, 0xb1, 0x46, 0xe4, 0x78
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
      0x78,
      0xe0,
      0xc6,
      0x3f,
      0x1b,
      0xf5,
      0xe3,
      0x48,
      0x90,
      0x46,
      0x63,
      0xd2,
      0xfc,
      0x37,
      0xe0,
      0x7d
    ] => Some((
      1080,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb4, 0xa9, 0x4e, 0x6e, 0x97, 0x40, 0x5c, 0xd4, 0x8f, 0x59, 0x07, 0x52, 0x22, 0x69, 0x3a, 0x6b, 0xf0, 0xb5,
            0x1d, 0x48, 0xe8, 0x75, 0x6a, 0x7b, 0x04, 0xc6, 0xbd, 0xd2, 0xd6, 0x58, 0x0f, 0x81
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
      0x17,
      0x53,
      0xea,
      0xb8,
      0x2b,
      0xd0,
      0x4f,
      0xa7,
      0xe9,
      0xf8,
      0xc8,
      0x97,
      0xde,
      0x4c,
      0x22,
      0x85
    ] => Some((
      1081,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb7, 0x16, 0xe9, 0x8b, 0xce, 0x6b, 0xab, 0xec, 0x40, 0x17, 0xe7, 0x62, 0x28, 0x88, 0xc7, 0x2b, 0xf5, 0xf5,
            0x0e, 0x09, 0x06, 0x21, 0x22, 0xa0, 0x52, 0x34, 0x3c, 0x76, 0x77, 0x6c, 0x9b, 0x7a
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
      0x5b,
      0x5c,
      0x6e,
      0xee,
      0x56,
      0x00,
      0x5c,
      0x7c,
      0xac,
      0xf5,
      0x06,
      0x6f,
      0x89,
      0x2e,
      0x8b,
      0x90
    ] => Some((
      1082,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb2, 0x5c, 0xa6, 0xee, 0x2c, 0x3a, 0xfb, 0xd8, 0xf4, 0x48, 0xf4, 0xee, 0x9b, 0x6a, 0x49, 0x4c, 0xa2, 0xb7,
            0x56, 0xde, 0xc3, 0x03, 0x70, 0x07, 0x4a, 0xf3, 0x0d, 0x96, 0x08, 0x5d, 0x30, 0xeb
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
      0xf7,
      0x27,
      0x68,
      0x77,
      0xa6,
      0x64,
      0x2e,
      0x87,
      0x5b,
      0xe7,
      0x5c,
      0xf5,
      0xed,
      0xef,
      0x1e,
      0xc7
    ] => Some((
      1083,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8e, 0x02, 0xb5, 0x4e, 0xfe, 0x39, 0x07, 0x64, 0x09, 0x8c, 0x7b, 0x86, 0xf4, 0x2d, 0xb1, 0xe7, 0x47, 0x3e,
            0x70, 0x1d, 0xd1, 0xf5, 0x81, 0xd6, 0xcf, 0xeb, 0x0d, 0xac, 0xd0, 0x6a, 0x8f, 0xdf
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
      0xd1,
      0xfa,
      0x49,
      0x9e,
      0x9c,
      0x11,
      0x1c,
      0x3e,
      0x89,
      0xaf,
      0xc1,
      0xf9,
      0x65,
      0xbe,
      0xea,
      0x00
    ] => Some((
      1084,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa4, 0xc1, 0x25, 0x72, 0x98, 0x66, 0x24, 0xc7, 0x53, 0xec, 0xfe, 0x91, 0xbf, 0x90, 0xf1, 0xe4, 0x39, 0x43,
            0x58, 0xd2, 0xe3, 0x7b, 0x6f, 0xd7, 0xdf, 0x3a, 0xc3, 0x08, 0x82, 0xec, 0x44, 0x16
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
      0xeb,
      0x4a,
      0x39,
      0x86,
      0x84,
      0xbd,
      0x47,
      0xa2,
      0x2e,
      0x01,
      0xff,
      0xdf,
      0x30,
      0xe2,
      0xed
    ] => Some((
      1085,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe0, 0x8d, 0x3d, 0x7a, 0x79, 0xc3, 0x32, 0x8e, 0xc9, 0x1d, 0x77, 0x1c, 0x28, 0xac, 0x5a, 0x69, 0x7f, 0x4c,
            0x9e, 0x96, 0xba, 0x25, 0x10, 0x41, 0x4a, 0xad, 0xd2, 0x9b, 0x93, 0xa8, 0x26, 0xb9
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
      0x35,
      0x31,
      0x1e,
      0x7a,
      0xc9,
      0x1b,
      0x4c,
      0xf2,
      0xa0,
      0x9c,
      0x98,
      0x9a,
      0x50,
      0x3a,
      0xdd,
      0x1c
    ] => Some((
      1086,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x68, 0x11, 0x43, 0xdb, 0x67, 0x36, 0xee, 0x9f, 0x94, 0x3d, 0xfc, 0x57, 0xa2, 0x7c, 0xf8, 0xb1, 0xc2, 0x51,
            0x6b, 0xa2, 0x58, 0x8b, 0x64, 0xba, 0x78, 0x7e, 0x31, 0x98, 0x42, 0xab, 0x5a, 0x71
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
      0xb6,
      0x68,
      0x6e,
      0x65,
      0x53,
      0xf7,
      0x55,
      0x1a,
      0xcf,
      0x01,
      0x2f,
      0x86,
      0xcb,
      0xe3,
      0x87,
      0xec
    ] => Some((
      1087,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe6, 0xc2, 0x39, 0xb9, 0xb9, 0x6d, 0x58, 0xa6, 0x1b, 0x0b, 0x87, 0xf4, 0x08, 0xa3, 0x27, 0x69, 0xa9, 0x23,
            0x4f, 0x42, 0x71, 0x34, 0x1f, 0x4b, 0xda, 0xe5, 0x89, 0x61, 0xb6, 0x05, 0x16, 0xf0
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
    1056 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::destroy_primary_db5dd7b271(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1057 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::destroy_secondary_ea54797cd1(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1058 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::dtor_ac90c812de(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1059 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::get_axis_aligned_bounds_impl_6595afca7c(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::math::AxisAlignedBounds
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1060 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::get_bounding_sphere_impl_4595a01baa(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::interop::framework::Vector4
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1061 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::get_collider2_a9f4d77848(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1062 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::get_collider_6233d58888(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1063 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::get_color_c869537c0d(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::interop::framework::Vector4
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1064 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::get_graphics2_870d3bc4b6(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1065 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::get_graphics_e4b7fc82c9(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1066 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::get_oriented_bounds_impl_293214d0be(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::math::OrientedBounds
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1067 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::get_rotation_35f189a5d0(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::interop::framework::Quaternion
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1068 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::get_rotation_impl_c28dd716dd(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1069 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::get_scale_ff08d57fe5(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::interop::framework::Vector3
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1070 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::get_scale_impl_218c50339c(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1071 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::get_size_of_ede7d5302b(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1072 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::get_sphere_bounds_362884784f(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::math::SphereBounds
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1073 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::get_transform_b65e8066cf(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::layout_engine::Transform
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1074 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::get_transform_impl_e911d77bee(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1075 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::get_translation_55c9088287(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::interop::framework::Vector3
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1076 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::get_translation_impl_44e1dcb9a8(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1077 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::have_primary_69da980e99(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1078 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::have_secondary_f819c00ec7(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1079 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::init_34271ca9c2(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void,
        (check(args, 1, 11, 8)?) as *mut u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1080 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::is_collider_active_78e0c63f1b(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1081 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::is_collider_loaded_1753eab82b(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1082 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::is_primary_loaded_5b5c6eee56(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1083 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::is_primary_ready_f7276877a6(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1084 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::set_active_d1fa499e9c(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1085 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::set_collider_active_6ceb4a3986(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1086 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::set_color_35311e7ac9(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::interop::framework::Vector4
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1087 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::set_graphics_b6686e6553(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::scene::Object,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::layout_engine::Transform
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
