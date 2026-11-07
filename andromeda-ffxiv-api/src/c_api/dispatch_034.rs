use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xf4,
      0xe1,
      0x55,
      0xb5,
      0x88,
      0x75,
      0x36,
      0x61,
      0x82,
      0x8f,
      0x54,
      0xb2,
      0xdd,
      0x3e,
      0x98,
      0x27
    ] => Some((
      1088,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x00, 0x61, 0xc5, 0x65, 0x03, 0x08, 0xd6, 0x6d, 0x27, 0x2f, 0xdc, 0x2a, 0xd4, 0x87, 0x95, 0x03, 0xdb, 0x64,
            0xff, 0x36, 0xba, 0x06, 0xf3, 0x86, 0xca, 0x7a, 0x06, 0xa2, 0x5b, 0x81, 0xa3, 0x42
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
      0x50,
      0x6d,
      0x78,
      0x95,
      0x4a,
      0xe1,
      0xcd,
      0x9c,
      0xb4,
      0x48,
      0x5f,
      0x4b,
      0x66,
      0xa6,
      0xeb,
      0xe1
    ] => Some((
      1089,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3d, 0x7c, 0x61, 0x2d, 0x99, 0x11, 0x6c, 0xc5, 0xdb, 0x9d, 0x0a, 0x7c, 0x08, 0x80, 0x10, 0x0f, 0x5f, 0x5d,
            0xc9, 0xe6, 0x0d, 0x4f, 0xa2, 0x23, 0x46, 0x79, 0x41, 0xbc, 0xb5, 0x7a, 0x51, 0x6f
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
      0x6e,
      0x92,
      0xf4,
      0xc6,
      0x8b,
      0x2c,
      0x14,
      0xd3,
      0xca,
      0x80,
      0x4b,
      0x12,
      0x42,
      0x3a,
      0xa0,
      0xd1
    ] => Some((
      1090,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcc, 0x20, 0xae, 0x23, 0x87, 0xae, 0x05, 0x4f, 0x65, 0x03, 0xdf, 0xb7, 0xd7, 0x39, 0x14, 0x5c, 0x67, 0x95,
            0x4e, 0xf5, 0x6b, 0xac, 0x0d, 0x6a, 0xcb, 0x98, 0x8f, 0x37, 0x61, 0xb2, 0x1b, 0x64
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
      0x3c,
      0xd0,
      0xb0,
      0x9d,
      0xe6,
      0x7c,
      0x4a,
      0x0d,
      0x29,
      0xb0,
      0xd0,
      0x89,
      0xa4,
      0xbd,
      0x1d,
      0x6a
    ] => Some((
      1091,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfb, 0xe8, 0x3e, 0x04, 0xde, 0x74, 0xbc, 0x84, 0x70, 0xa9, 0xb8, 0x6b, 0x0e, 0x02, 0x9f, 0x10, 0x72, 0xbf,
            0xe9, 0x55, 0xc3, 0x94, 0x90, 0xc3, 0x5b, 0xe9, 0xb4, 0x3d, 0x80, 0xb9, 0x8e, 0xda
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
      0x36,
      0xa6,
      0x2d,
      0xdd,
      0xaf,
      0x72,
      0xf7,
      0xd7,
      0xbb,
      0x08,
      0x05,
      0x07,
      0x21,
      0xbb,
      0x42,
      0xbe
    ] => Some((
      1092,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xea, 0xaa, 0xaf, 0x3a, 0x4f, 0xfa, 0xcc, 0xe1, 0x97, 0xf1, 0xf3, 0xc0, 0xac, 0xee, 0xe9, 0x40, 0x63, 0x27,
            0x83, 0x8d, 0x6d, 0x05, 0x67, 0x85, 0xbc, 0x9c, 0x9d, 0xf3, 0xf2, 0x0a, 0x3b, 0x5b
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
      0xc9,
      0x24,
      0xc9,
      0x3a,
      0x52,
      0xde,
      0x1e,
      0x49,
      0xc6,
      0xab,
      0x51,
      0xbe,
      0x7b,
      0xb4,
      0x17,
      0xce
    ] => Some((
      1093,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0d, 0x9a, 0x07, 0x32, 0xe2, 0xc7, 0x69, 0xb0, 0xeb, 0xc0, 0xc0, 0x65, 0x1d, 0x76, 0x27, 0x24, 0x89, 0x3f,
            0x03, 0xd4, 0x8e, 0xdb, 0x39, 0xb7, 0xff, 0x10, 0x46, 0x4c, 0x97, 0xd8, 0x6f, 0xfc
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
      0xe9,
      0xfc,
      0xc0,
      0x3b,
      0xc2,
      0x06,
      0x7c,
      0x29,
      0xab,
      0x6a,
      0xe8,
      0x60,
      0x86,
      0x1a,
      0xba
    ] => Some((
      1094,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x78, 0xb9, 0xf7, 0xdf, 0xc6, 0xcb, 0x6f, 0x14, 0x1b, 0x5e, 0x7d, 0x10, 0x6b, 0xed, 0xee, 0x1b, 0x50, 0x85,
            0x6e, 0x31, 0x91, 0x85, 0xd1, 0x18, 0xe9, 0x9e, 0xcf, 0xda, 0x23, 0x51, 0xc7, 0xab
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
      0x77,
      0x1b,
      0x66,
      0x4a,
      0x6d,
      0xb1,
      0x89,
      0x13,
      0x61,
      0x32,
      0x0c,
      0xee,
      0x48,
      0x4c,
      0x83,
      0xb1
    ] => Some((
      1095,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x10, 0x1c, 0xf4, 0x7f, 0x1a, 0x43, 0x34, 0xa6, 0xed, 0x77, 0x37, 0x09, 0x62, 0x40, 0x26, 0x71, 0x21, 0x9f,
            0x57, 0xb5, 0x29, 0xea, 0xba, 0x9c, 0x2d, 0xb4, 0x54, 0x09, 0x63, 0x77, 0xfe, 0x76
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
      0x5c,
      0xed,
      0x91,
      0xb2,
      0x96,
      0x63,
      0x7a,
      0x44,
      0xa7,
      0x5d,
      0xfb,
      0xdc,
      0xb2,
      0xcf,
      0x4d,
      0x62
    ] => Some((
      1096,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd8, 0xb3, 0xe6, 0x10, 0x50, 0x34, 0x82, 0xdd, 0x57, 0xa2, 0x48, 0xed, 0x9d, 0xf1, 0x2a, 0x64, 0x33, 0x34,
            0xa3, 0xc3, 0x35, 0xad, 0xbe, 0xc6, 0xf3, 0x3e, 0x7e, 0x24, 0xb6, 0x81, 0xfd, 0x30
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
      0xdf,
      0x78,
      0x7c,
      0x71,
      0x47,
      0xb5,
      0xc2,
      0x8f,
      0xa6,
      0xc0,
      0xe6,
      0x50,
      0x81,
      0xce,
      0x0c,
      0xe8
    ] => Some((
      1097,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x45, 0xd4, 0xbc, 0x50, 0x30, 0x18, 0x16, 0x18, 0x16, 0x8d, 0x36, 0x6f, 0x3a, 0xbb, 0x23, 0x19, 0xac, 0x18,
            0x98, 0x0e, 0x98, 0xaf, 0x05, 0xfd, 0x5b, 0x29, 0xff, 0xf5, 0xe1, 0x66, 0x70, 0xe4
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
      0x54,
      0xc3,
      0x9a,
      0xe9,
      0x85,
      0x8a,
      0x56,
      0x98,
      0x0a,
      0xaa,
      0x73,
      0xe6,
      0xd7,
      0xd2,
      0x7b,
      0xbe
    ] => Some((
      1098,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2c, 0xd2, 0x6c, 0x92, 0xc5, 0x64, 0x22, 0x52, 0xce, 0xb9, 0xae, 0x99, 0x69, 0x12, 0x12, 0x2c, 0x5b, 0x2f,
            0x98, 0x29, 0x09, 0x9a, 0x63, 0x7e, 0x5e, 0x3f, 0x53, 0x68, 0xfa, 0x7b, 0x9c, 0x0c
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
      0xe1,
      0xac,
      0x12,
      0xaa,
      0x36,
      0xc2,
      0x1c,
      0x6b,
      0x06,
      0xbf,
      0x3f,
      0xd6,
      0x17,
      0x8f,
      0x1d,
      0xcd
    ] => Some((
      1099,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9a, 0x46, 0x72, 0x14, 0x84, 0x85, 0x98, 0xe1, 0xae, 0x45, 0xc4, 0xc2, 0x30, 0xe4, 0x8b, 0x38, 0x8c, 0x8c,
            0x98, 0x30, 0x1d, 0x64, 0x8e, 0x50, 0x67, 0x5f, 0x80, 0x7a, 0x02, 0xbd, 0x03, 0xd1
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
      0x78,
      0x71,
      0x10,
      0xb1,
      0x02,
      0xe3,
      0x8a,
      0xb3,
      0x9c,
      0xb8,
      0x4b,
      0xb7,
      0xf6,
      0xd8,
      0xfe,
      0x4f
    ] => Some((
      1100,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x52, 0x31, 0x5c, 0x7f, 0x9f, 0xf9, 0x80, 0x71, 0xd8, 0xb1, 0x95, 0xa3, 0xd1, 0x09, 0x00, 0x21, 0x44, 0xea,
            0xfa, 0xa7, 0xe9, 0x3e, 0x0d, 0x6b, 0xd6, 0x3e, 0x55, 0x58, 0xeb, 0x23, 0x6f, 0x68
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
      0x22,
      0x35,
      0x41,
      0x62,
      0x62,
      0x07,
      0xcf,
      0x64,
      0x3a,
      0x06,
      0xc1,
      0x39,
      0x2e,
      0x77,
      0x96,
      0x33
    ] => Some((
      1101,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8c, 0x5b, 0x8a, 0x54, 0xc6, 0x20, 0x18, 0x58, 0xf2, 0x32, 0x4c, 0xe0, 0x5f, 0xb9, 0x63, 0x5b, 0x83, 0x2b,
            0xfd, 0xb6, 0x80, 0xf3, 0x19, 0x0f, 0x59, 0xf1, 0xf0, 0xdf, 0x41, 0xed, 0x7f, 0xd8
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
      0x54,
      0x36,
      0xc0,
      0x50,
      0xac,
      0xa1,
      0x82,
      0xfb,
      0x8a,
      0x14,
      0xb6,
      0x5b,
      0x3e,
      0x3f,
      0xd3,
      0xf0
    ] => Some((
      1102,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbe, 0x05, 0x0e, 0xb5, 0x63, 0x92, 0xc3, 0x32, 0x5d, 0x71, 0x8a, 0xea, 0x35, 0xcb, 0x24, 0xf4, 0x7a, 0xf3,
            0x82, 0xee, 0xa9, 0xdb, 0xa1, 0x75, 0x1d, 0x64, 0x4d, 0x0e, 0x32, 0xf6, 0x1e, 0xb1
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
      0x9e,
      0xa8,
      0x9f,
      0x13,
      0xba,
      0xea,
      0x1c,
      0x39,
      0x68,
      0x2b,
      0x4d,
      0xe2,
      0x61,
      0xd6,
      0xa7
    ] => Some((
      1103,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcb, 0x74, 0xa3, 0x28, 0x00, 0x90, 0x81, 0xd0, 0x8a, 0x47, 0x0a, 0x24, 0x3f, 0x7d, 0x8b, 0x8d, 0xc0, 0x65,
            0xc6, 0xe6, 0xe5, 0x9f, 0x4f, 0xdb, 0x3b, 0xdf, 0x00, 0x81, 0x4f, 0x63, 0xd7, 0x24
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
      0xbe,
      0xc5,
      0x4e,
      0x34,
      0x7c,
      0x54,
      0x9f,
      0x51,
      0x76,
      0x4b,
      0xe4,
      0xf2,
      0x3f,
      0x5e,
      0x6a,
      0x5d
    ] => Some((
      1104,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xee, 0xc1, 0xfb, 0x6b, 0x3f, 0x59, 0x82, 0xe6, 0x41, 0x32, 0x20, 0x81, 0x58, 0x9d, 0x2c, 0x0d, 0xf1, 0x5f,
            0xd7, 0xad, 0xa6, 0xbe, 0xf3, 0x06, 0xc3, 0x09, 0x0a, 0x90, 0x3e, 0x04, 0x7a, 0x82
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
      0x07,
      0x7b,
      0x5f,
      0xca,
      0x1f,
      0x73,
      0x4c,
      0x96,
      0x37,
      0x8a,
      0xfa,
      0x51,
      0x19,
      0xb8,
      0x28,
      0x7e
    ] => Some((
      1105,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe6, 0xf8, 0x3e, 0x95, 0x77, 0x0c, 0xc6, 0x55, 0x49, 0xc5, 0xc8, 0x1d, 0xcb, 0x3d, 0xc9, 0xa2, 0x09, 0xf6,
            0xfa, 0x8b, 0xe9, 0xa9, 0x5f, 0xc2, 0xe2, 0x60, 0x4b, 0x23, 0x70, 0x5b, 0x67, 0x25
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
      0x7d,
      0x0f,
      0xc1,
      0x93,
      0xb8,
      0x58,
      0x76,
      0x2b,
      0x76,
      0x7b,
      0x09,
      0x8c,
      0x31,
      0x7a,
      0x73,
      0xaa
    ] => Some((
      1106,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x33, 0x21, 0x21, 0xe2, 0x10, 0xb4, 0x07, 0x84, 0x09, 0x32, 0xa5, 0xce, 0x19, 0x19, 0xc7, 0x33, 0xb0, 0x45,
            0xa4, 0xba, 0x09, 0xac, 0xa1, 0x2d, 0x86, 0x7e, 0xc5, 0xa7, 0x51, 0x97, 0x27, 0x8b
          ]
        },
        argument_count: 7,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x45,
      0x6a,
      0x1c,
      0xd4,
      0x85,
      0x12,
      0x4d,
      0xf3,
      0x1e,
      0x22,
      0x50,
      0xaf,
      0xfb,
      0x0f,
      0x3e,
      0xf7
    ] => Some((
      1107,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9f, 0xcc, 0x41, 0xd0, 0xf0, 0x44, 0x7d, 0xcd, 0x6f, 0xdb, 0x5d, 0x10, 0x03, 0x26, 0x02, 0x29, 0x85, 0xc6,
            0xef, 0xbe, 0x6b, 0x9f, 0xb6, 0x71, 0xe8, 0x5a, 0x27, 0x1c, 0x5e, 0x94, 0xef, 0x46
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
      0x4d,
      0x41,
      0x29,
      0x1a,
      0x8a,
      0x04,
      0x0f,
      0xd2,
      0x7b,
      0x72,
      0xa2,
      0x86,
      0x90,
      0x8e,
      0xa3,
      0x49
    ] => Some((
      1108,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2e, 0xc6, 0xd1, 0xd7, 0x22, 0x57, 0x51, 0x72, 0xd0, 0x35, 0x7a, 0xcb, 0x2e, 0x17, 0x9f, 0xbd, 0x6a, 0x2d,
            0x2e, 0x40, 0x58, 0xf0, 0x33, 0xfb, 0x63, 0x00, 0x42, 0xc5, 0x2d, 0x37, 0x20, 0x7f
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
      0x65,
      0x67,
      0x3e,
      0xbd,
      0xf9,
      0x05,
      0x18,
      0xdf,
      0x53,
      0x66,
      0x2c,
      0x31,
      0x85,
      0x69,
      0x66,
      0x1d
    ] => Some((
      1109,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcc, 0x3a, 0x75, 0x28, 0xee, 0xee, 0x1d, 0x43, 0x31, 0x9b, 0x1a, 0xb6, 0x37, 0x6e, 0x0b, 0xc3, 0x32, 0x34,
            0x8f, 0x0b, 0x28, 0xce, 0x84, 0x8e, 0x11, 0x59, 0x17, 0x33, 0x17, 0xcd, 0x11, 0xa9
          ]
        },
        argument_count: 3,
        result_kind: 0,
        flags: 1,
        reason: 1,
        marshal_status: AN_STATUS_UNSUPPORTED,
        reserved: 0
      }
    )),
    [
      0xc2,
      0xfc,
      0x6d,
      0xc7,
      0x26,
      0xa3,
      0x05,
      0xbf,
      0x5f,
      0x27,
      0x76,
      0x55,
      0x6b,
      0x12,
      0x9d,
      0xab
    ] => Some((
      1110,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbd, 0x7a, 0x54, 0x33, 0x63, 0x21, 0xcf, 0x65, 0xe8, 0x76, 0xa6, 0x4a, 0x95, 0xd6, 0xcd, 0x50, 0x77, 0x93,
            0xdb, 0x31, 0x6e, 0x7d, 0xf7, 0xcf, 0xe2, 0xe1, 0x1e, 0x14, 0x18, 0x0e, 0x12, 0xd8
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
      0xa9,
      0x35,
      0x37,
      0x49,
      0x6b,
      0x04,
      0xde,
      0x46,
      0xb7,
      0x50,
      0x6f,
      0x93,
      0x93,
      0x9f,
      0x71,
      0x1d
    ] => Some((
      1111,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0e, 0xd2, 0x49, 0x53, 0x1c, 0x85, 0xd8, 0xb1, 0xf9, 0xef, 0x3f, 0x3b, 0xda, 0x52, 0x56, 0x46, 0x13, 0x71,
            0x8e, 0x6a, 0xc4, 0x63, 0x17, 0xbc, 0x0d, 0x2a, 0xe3, 0x2b, 0x8c, 0x59, 0xc6, 0x7d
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
      0x28,
      0x60,
      0x33,
      0x68,
      0xd5,
      0x4d,
      0xd2,
      0x45,
      0x5d,
      0x7a,
      0x16,
      0xa3,
      0xd8,
      0x49,
      0x11,
      0x35
    ] => Some((
      1112,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcc, 0x78, 0xfa, 0x6c, 0x8b, 0xef, 0x2d, 0xb4, 0xf7, 0xd0, 0x41, 0x08, 0x16, 0xc8, 0x5e, 0x03, 0x2b, 0x4b,
            0xc5, 0x30, 0xbc, 0x0b, 0xe6, 0xf1, 0x53, 0x19, 0xf0, 0xd9, 0xd7, 0xe9, 0x6b, 0xbe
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
      0x4b,
      0x3a,
      0xe6,
      0xde,
      0x15,
      0x22,
      0xcc,
      0x2c,
      0x0c,
      0x91,
      0xbb,
      0x12,
      0x3f,
      0x86,
      0x9b,
      0xb6
    ] => Some((
      1113,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x27, 0x18, 0xaf, 0x99, 0xe9, 0xb1, 0xb6, 0x08, 0xa2, 0x2b, 0x8b, 0x5a, 0xae, 0xef, 0xb0, 0x03, 0x22, 0x8e,
            0x0e, 0xb9, 0x80, 0xb1, 0x03, 0x9f, 0x98, 0x2c, 0x19, 0x6b, 0x05, 0xde, 0xa6, 0xf7
          ]
        },
        argument_count: 5,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x34,
      0xaf,
      0x4d,
      0x45,
      0x66,
      0xd0,
      0x18,
      0x06,
      0xd2,
      0xc4,
      0xeb,
      0x7c,
      0xd7,
      0xfe,
      0xb8,
      0x97
    ] => Some((
      1114,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb1, 0xad, 0xfb, 0x4a, 0xb7, 0x06, 0xf5, 0x45, 0xc9, 0xab, 0x49, 0x7f, 0x30, 0x90, 0xed, 0x10, 0xc6, 0x07,
            0xa9, 0x6c, 0xfd, 0xd9, 0xfc, 0xf5, 0xd8, 0x66, 0x98, 0x36, 0x3a, 0x29, 0xef, 0xd3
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
      0x85,
      0x87,
      0x03,
      0x2f,
      0xd3,
      0xfb,
      0x35,
      0xe6,
      0x54,
      0xa7,
      0x43,
      0x64,
      0x7b,
      0x3a,
      0x01,
      0xe2
    ] => Some((
      1115,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xca, 0x4d, 0xfb, 0x3d, 0xc0, 0x34, 0x4c, 0x5c, 0x1f, 0x47, 0x2e, 0x89, 0x6c, 0x47, 0x8f, 0x79, 0x4a, 0x37,
            0xb1, 0xf8, 0x2f, 0x42, 0xe3, 0x54, 0x2c, 0x49, 0x70, 0x32, 0xbb, 0x44, 0xdb, 0x6c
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
      0x75,
      0x56,
      0x6d,
      0xd8,
      0x28,
      0x82,
      0x38,
      0xc6,
      0xd0,
      0x0b,
      0x55,
      0x91,
      0x60,
      0x4e,
      0x6b,
      0x74
    ] => Some((
      1116,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe9, 0x7f, 0xa1, 0x61, 0x61, 0x54, 0x8e, 0x8b, 0x56, 0x6d, 0xe6, 0x3e, 0x7d, 0x75, 0x95, 0x6c, 0xf1, 0x0c,
            0xdf, 0xb6, 0x1b, 0xb2, 0x29, 0x37, 0xcb, 0x24, 0xc6, 0x2a, 0x2a, 0x0d, 0xa4, 0x3c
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
      0x1a,
      0xd1,
      0xce,
      0xd1,
      0xae,
      0x8c,
      0xf6,
      0x61,
      0xa7,
      0x4f,
      0xeb,
      0x7c,
      0xf4,
      0xde,
      0x5d,
      0xba
    ] => Some((
      1117,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x31, 0x65, 0x82, 0xc0, 0x2b, 0x24, 0x15, 0xd0, 0x70, 0x34, 0xe4, 0x0d, 0xd7, 0x1f, 0x5d, 0x4b, 0x96, 0x68,
            0xfc, 0x21, 0x30, 0xe4, 0xba, 0x37, 0x4e, 0xc6, 0x69, 0x22, 0x96, 0x90, 0x23, 0xa1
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
      0x7c,
      0x67,
      0xf6,
      0x36,
      0xf2,
      0xb3,
      0x48,
      0xa2,
      0x4f,
      0xeb,
      0xce,
      0x76,
      0xe6,
      0x9c,
      0x7e,
      0x23
    ] => Some((
      1118,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x38, 0x3f, 0xee, 0xcf, 0xe0, 0x24, 0x2a, 0x46, 0x42, 0x50, 0x44, 0x63, 0x5e, 0x47, 0xd3, 0xb8, 0x51, 0xc2,
            0x61, 0xe9, 0xf1, 0xa0, 0x7f, 0xfe, 0xec, 0x09, 0xfa, 0x9a, 0x68, 0xf8, 0x15, 0x25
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
      0xd3,
      0xdf,
      0x26,
      0xf5,
      0xd7,
      0xf7,
      0xa5,
      0xc1,
      0xba,
      0x4b,
      0x83,
      0xc0,
      0x66,
      0xd4,
      0x0c,
      0xe2
    ] => Some((
      1119,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x74, 0x57, 0xbf, 0x6a, 0xd9, 0xc9, 0x1a, 0x74, 0x7c, 0x34, 0xb7, 0xb2, 0x85, 0xe9, 0x8d, 0xa9, 0x14, 0xa5,
            0x6c, 0x21, 0x94, 0x51, 0x05, 0xb5, 0xa6, 0x07, 0xb4, 0x4f, 0x6a, 0x37, 0x41, 0x55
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
    1088 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::set_layer_f4e155b588(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::layout_engine::layer::LayerManager
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1089 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::set_properties_506d78954a(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::layout_engine::FileLayerGroupInstance
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1090 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::set_rotation_impl_6e92f4c68b(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::interop::framework::Quaternion
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1091 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::set_scale_impl_3cd0b09de6(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::interop::framework::Vector3
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1092 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::set_transform_36a62dddaf(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::layout_engine::Transform
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1093 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::set_transform_impl_c924c93a52(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::layout_engine::Transform
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1094 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::set_translation_impl_25e9fcc03b(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::interop::framework::Vector3
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1095 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::update_collider_771b664a6d(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1096 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::want_to_be_active_5ced91b296(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1097 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::IManagerBase::deinitialize_df787c7147(
        receiver as *mut crate::native::client::layout_engine::IManagerBase,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1098 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::IManagerBase::dtor_54c39ae985(
        receiver as *mut crate::native::client::layout_engine::IManagerBase,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1099 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::IManagerBase::initialize_e1ac12aa36(
        receiver as *mut crate::native::client::layout_engine::IManagerBase,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1100 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::IManagerBase::update_787110b102(
        receiver as *mut crate::native::client::layout_engine::IManagerBase,
        context,
        (check(args, 0, 11, 8)?) as *mut f32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1101 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::layer::CharacterLayoutInstance::get_base_id_2235416262(
        receiver as *mut crate::native::client::layout_engine::layer::CharacterLayoutInstance,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    1102 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::layer::CharacterLayoutInstance::get_character_5436c050ac(
        receiver as *mut crate::native::client::layout_engine::layer::CharacterLayoutInstance,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1103 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::layer::CharacterLayoutInstance::get_name_id_759ea89f13(
        receiver as *mut crate::native::client::layout_engine::layer::CharacterLayoutInstance,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    1104 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::layer::CharacterLayoutInstance::get_object_index_bec54e347c(
        receiver as *mut crate::native::client::layout_engine::layer::CharacterLayoutInstance,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1105 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::layer::CharacterLayoutInstance::get_quantized_position_077b5fca1f(
        receiver as *mut crate::native::client::layout_engine::layer::CharacterLayoutInstance,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1106 => {
      if args.len() != 7 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::layer::LayerManager::create_timeline_instance_7d0fc193b8(
        receiver as *mut crate::native::client::layout_engine::layer::LayerManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 6, 32)?) as i32,
        (check(args, 3, 1, 8)?) as u8,
        (check(args, 4, 1, 8)?) as u8,
        (check(args, 5, 11, 8)?) as *mut crate::native::client::layout_engine::FileSceneTimeline,
        (check(args, 6, 11, 8)?) as *mut crate::native::client::system::scheduler::instance::LayoutSharedGroupObject
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1107 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::layer::TriggerBoxLayoutInstance::get_layer_mask_456a1cd485(
        receiver as *mut crate::native::client::layout_engine::layer::TriggerBoxLayoutInstance,
        context
      )
      .map(|result| value(7, result as u64))
      .map_err(status)
    }
    1108 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::LayoutManager::set_active_festivals_4d41291a8a(
        receiver as *mut crate::native::client::layout_engine::LayoutManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::game_main_members::Festival
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1109 => Err(AN_STATUS_UNSUPPORTED),
    1110 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::LayoutWorld::add_rsf_entry_c2fc6dc726(
        receiver as *mut crate::native::client::layout_engine::LayoutWorld,
        context,
        (check(args, 0, 7, 64)?) as u64,
        (check(args, 1, 11, 8)?) as *mut u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1111 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::layout_engine::LayoutWorld::instance_a93537496b(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    1112 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::LayoutWorld::resolve_rsf_entry_28603368d5(
        receiver as *mut crate::native::client::layout_engine::LayoutWorld,
        context,
        (check(args, 0, 7, 64)?) as u64
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1113 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::LayoutWorld::set_interior_fixture_4b3ae6de15(
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 4, 16)?) as i16,
        (check(args, 3, 6, 32)?) as i32,
        (check(args, 4, 2, 8)?) as i8
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1114 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::LayoutWorld::unload_prefetch_layout_34af4d4566(context)
        .map(|_| value(VALUE_VOID, 0))
        .map_err(status)
    }
    1115 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::node::ChildNodeContainer::apply_transforms_8587032fd3(
        receiver as *mut crate::native::client::layout_engine::node::ChildNodeContainer,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1116 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::node::ChildNodeContainer::dtor_75566dd828(
        receiver as *mut crate::native::client::layout_engine::node::ChildNodeContainer,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1117 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::node::ChildNodeContainer::set_colliders_active_1ad1ced1ae(
        receiver as *mut crate::native::client::layout_engine::node::ChildNodeContainer,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1118 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::node::ChildNodeInstance::dtor_7c67f636f2(
        receiver as *mut crate::native::client::layout_engine::node::ChildNodeInstance,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1119 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::OutdoorAreaLayoutData::set_fixture_d3df26f5d7(
        receiver as *mut crate::native::client::layout_engine::OutdoorAreaLayoutData,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
