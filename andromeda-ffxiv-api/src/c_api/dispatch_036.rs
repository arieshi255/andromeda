use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x47,
      0x5a,
      0x34,
      0x09,
      0xd7,
      0xa3,
      0x1f,
      0xf9,
      0x34,
      0x0f,
      0xef,
      0x9d,
      0xc5,
      0x89,
      0xbd,
      0xfb
    ] => Some((
      1152,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0c, 0x87, 0x8a, 0x1d, 0xc4, 0x68, 0xf9, 0x5d, 0xe9, 0x3e, 0x63, 0x9c, 0xc6, 0x3e, 0x66, 0x4c, 0xeb, 0xc3,
            0x1d, 0xe6, 0x9d, 0x7e, 0xd3, 0xfb, 0xa4, 0x1a, 0x59, 0x54, 0x1c, 0x63, 0x73, 0x93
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
      0x9e,
      0xd3,
      0xad,
      0x4a,
      0xf0,
      0x6a,
      0x9e,
      0x68,
      0x36,
      0xf2,
      0x3c,
      0x5c,
      0x8e,
      0xef,
      0xb9
    ] => Some((
      1153,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3a, 0x2c, 0x18, 0x1c, 0x77, 0xcb, 0x75, 0x9b, 0xdd, 0xab, 0x5e, 0x97, 0x3e, 0x9d, 0x15, 0x6d, 0x53, 0x70,
            0xca, 0x30, 0x61, 0xe0, 0xf3, 0x89, 0x20, 0xcb, 0x10, 0x57, 0xdf, 0x7d, 0xc7, 0x99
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
      0x1d,
      0x9d,
      0x78,
      0x48,
      0xe1,
      0x44,
      0x7e,
      0xc7,
      0xf9,
      0x71,
      0x2f,
      0x0c,
      0x27,
      0xee,
      0x7f,
      0xda
    ] => Some((
      1154,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb1, 0x30, 0xf2, 0x3f, 0xc1, 0xdb, 0xb6, 0x46, 0xa1, 0x6b, 0x2b, 0x29, 0x7d, 0x29, 0xa2, 0x5a, 0x8a, 0x7d,
            0xda, 0x5d, 0x71, 0xf1, 0x49, 0xb0, 0x2d, 0x5c, 0x27, 0x6e, 0x3f, 0x76, 0x4e, 0x58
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
      0x4d,
      0x0a,
      0x2b,
      0x10,
      0xd9,
      0x61,
      0x7c,
      0xe9,
      0x07,
      0x19,
      0x7b,
      0xbf,
      0x66,
      0x6e,
      0xda,
      0x9c
    ] => Some((
      1155,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1b, 0x58, 0x0c, 0x0b, 0x6a, 0xcd, 0xc4, 0x56, 0x19, 0xbe, 0xcb, 0xd4, 0x38, 0x9d, 0x3d, 0x73, 0xfe, 0xea,
            0xc5, 0x59, 0x46, 0x82, 0x0d, 0xe7, 0x33, 0x65, 0xe0, 0xb5, 0x2e, 0x55, 0xdd, 0xb7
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
      0x6f,
      0x2f,
      0x4e,
      0x2a,
      0x37,
      0x4e,
      0x59,
      0xce,
      0xdf,
      0x0d,
      0xc7,
      0x28,
      0xb5,
      0x15,
      0x83,
      0x6e
    ] => Some((
      1156,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf9, 0x7d, 0x1a, 0xae, 0xa9, 0x80, 0xca, 0xd4, 0xd3, 0x37, 0x45, 0x30, 0xcd, 0x9a, 0xeb, 0xb7, 0xcd, 0x07,
            0xa0, 0xe3, 0xa0, 0x09, 0xf0, 0x46, 0xe8, 0x6d, 0x09, 0xe3, 0x80, 0x1e, 0xdb, 0xe4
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
      0xb3,
      0x84,
      0xb3,
      0x3f,
      0xbd,
      0x20,
      0xf4,
      0x12,
      0x7c,
      0x35,
      0x2e,
      0x7e,
      0x52,
      0xe2,
      0x8c,
      0x88
    ] => Some((
      1157,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1c, 0xf0, 0x0d, 0xfe, 0x7f, 0xf3, 0x1c, 0x57, 0x72, 0x30, 0x50, 0x8b, 0xab, 0xe1, 0xa0, 0x39, 0x1c, 0x95,
            0xa0, 0xb9, 0xf7, 0xb7, 0x62, 0x33, 0x04, 0xaf, 0xd0, 0xf0, 0xfb, 0x0f, 0xa3, 0x41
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
      0x6d,
      0xaf,
      0x87,
      0x69,
      0x99,
      0xda,
      0x3d,
      0xf7,
      0x74,
      0x96,
      0xd2,
      0x9e,
      0x0f,
      0x6d,
      0x68,
      0xf3
    ] => Some((
      1158,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x57, 0x0f, 0x95, 0x7c, 0x9f, 0x11, 0x70, 0x0b, 0xf4, 0xc3, 0xf3, 0x8f, 0x6c, 0xe1, 0xdd, 0x9e, 0xc0, 0x02,
            0x26, 0xd9, 0x98, 0x3e, 0x64, 0x35, 0xf2, 0xf4, 0xee, 0xa8, 0x00, 0xa1, 0x12, 0x9f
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
      0x80,
      0xd2,
      0xfd,
      0x99,
      0x40,
      0x76,
      0x53,
      0xb6,
      0x3c,
      0x6e,
      0xf8,
      0xaa,
      0xf8,
      0x5a,
      0xb4,
      0xc5
    ] => Some((
      1159,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb0, 0x08, 0xdf, 0x31, 0x06, 0xe3, 0x0e, 0xf5, 0x37, 0x30, 0x10, 0xd8, 0x1f, 0x57, 0xa9, 0x2a, 0x1b, 0x4a,
            0xea, 0x48, 0xd5, 0xd5, 0xb3, 0x5a, 0x8e, 0xcb, 0xf3, 0x75, 0xa7, 0x07, 0x3f, 0x7e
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
      0x5c,
      0x97,
      0xf8,
      0xe5,
      0x08,
      0x41,
      0xbb,
      0x04,
      0x2c,
      0xe7,
      0x9f,
      0x99,
      0x60,
      0x1d,
      0xf7,
      0xd6
    ] => Some((
      1160,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x57, 0x62, 0xb0, 0x98, 0xbb, 0x3d, 0x72, 0xc3, 0x65, 0x0d, 0xfb, 0xd1, 0x0d, 0xcd, 0x57, 0x9f, 0x28, 0x43,
            0x8e, 0x6a, 0xd4, 0xed, 0xf5, 0x29, 0xa9, 0x8d, 0x4a, 0xe4, 0x17, 0xdc, 0xc5, 0xd6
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
      0x00,
      0xbe,
      0x09,
      0x38,
      0xe8,
      0xa2,
      0x88,
      0x22,
      0x1e,
      0xf5,
      0xfb,
      0x4c,
      0x1b,
      0xae,
      0xd8,
      0x2e
    ] => Some((
      1161,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe8, 0x0a, 0x38, 0xd6, 0x64, 0x93, 0xb1, 0xe3, 0xee, 0xe2, 0x5f, 0xda, 0x70, 0x3c, 0x0c, 0xe0, 0xe4, 0x4b,
            0x7d, 0xc9, 0x12, 0x37, 0x6c, 0x63, 0x4f, 0x0f, 0xd1, 0x63, 0xf7, 0xf8, 0x1e, 0xa1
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
      0xeb,
      0xd1,
      0x94,
      0x3b,
      0xb7,
      0xe6,
      0x2c,
      0x44,
      0x24,
      0x7f,
      0x7f,
      0x66,
      0x03,
      0xb5,
      0xa0,
      0xec
    ] => Some((
      1162,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7e, 0xe3, 0x93, 0xa1, 0xc2, 0x8e, 0x4b, 0xe1, 0x11, 0x81, 0xc9, 0x41, 0x73, 0x05, 0x8a, 0xae, 0x29, 0xcd,
            0x7a, 0xf3, 0x81, 0x89, 0x0e, 0xd6, 0xa7, 0x7c, 0x6b, 0x8b, 0x34, 0xfe, 0xec, 0xbe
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
      0x99,
      0xc3,
      0x21,
      0x83,
      0xd6,
      0x2c,
      0xbc,
      0x88,
      0x1a,
      0xa4,
      0x56,
      0x67,
      0x4e,
      0x1f,
      0x22
    ] => Some((
      1163,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8a, 0xf9, 0x11, 0xe1, 0x4c, 0x47, 0x83, 0x3f, 0x1c, 0xf2, 0xfa, 0x7c, 0x05, 0xfb, 0x27, 0xd0, 0x71, 0x40,
            0x9b, 0x4f, 0xbf, 0xdd, 0xbf, 0x31, 0x0e, 0x22, 0x85, 0xd9, 0xec, 0x25, 0xed, 0x46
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
      0x09,
      0xac,
      0xba,
      0xf2,
      0xc0,
      0xcd,
      0x16,
      0x87,
      0x66,
      0xd7,
      0xd9,
      0xd4,
      0xf6,
      0xea,
      0x50,
      0xcb
    ] => Some((
      1164,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xab, 0x56, 0xed, 0x54, 0x65, 0xff, 0x14, 0xed, 0xbb, 0x53, 0x11, 0x88, 0x6f, 0x07, 0xa1, 0x89, 0x98, 0x26,
            0x9f, 0xe1, 0x66, 0x4d, 0xd1, 0x5a, 0x19, 0xeb, 0xc1, 0xc1, 0x4a, 0x88, 0x38, 0xe7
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
      0x84,
      0x33,
      0x76,
      0xbd,
      0xc2,
      0x5d,
      0xa8,
      0x5a,
      0xca,
      0xa7,
      0xc6,
      0xe1,
      0x98,
      0x41,
      0x83,
      0xbf
    ] => Some((
      1165,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x95, 0xcc, 0xad, 0x5c, 0xee, 0xcc, 0xed, 0xfc, 0x15, 0x80, 0xe9, 0x40, 0x2e, 0x1f, 0x75, 0xe4, 0x93, 0xe9,
            0xb1, 0xa0, 0xf2, 0x12, 0x40, 0xb3, 0x1b, 0x4d, 0xbe, 0xea, 0x2f, 0x26, 0xe2, 0x68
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
      0x04,
      0x0b,
      0xb1,
      0xed,
      0xa3,
      0xde,
      0x52,
      0x2b,
      0x77,
      0x5b,
      0x29,
      0x3f,
      0xdf,
      0x84,
      0xb3
    ] => Some((
      1166,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8e, 0x8a, 0xd5, 0x05, 0x6b, 0x2c, 0xf9, 0x3a, 0xf9, 0x23, 0xd8, 0x44, 0x0a, 0xec, 0x44, 0x95, 0x00, 0x63,
            0x19, 0xee, 0x50, 0x0f, 0x49, 0xd5, 0xec, 0xab, 0xb4, 0x96, 0xdf, 0x5a, 0x48, 0xd4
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
      0xf5,
      0x55,
      0xbd,
      0xfd,
      0x2b,
      0x9b,
      0x06,
      0xf2,
      0x79,
      0x57,
      0xda,
      0x40,
      0xe8,
      0xc6,
      0x81,
      0xac
    ] => Some((
      1167,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6d, 0xad, 0x8d, 0x84, 0xd3, 0x49, 0xd6, 0xae, 0xf2, 0x1d, 0x01, 0x21, 0xda, 0xb9, 0x0a, 0xdf, 0xe9, 0xce,
            0xa3, 0x0b, 0xd7, 0xcc, 0x81, 0x3f, 0x1c, 0x1d, 0x3f, 0x18, 0x17, 0x69, 0x59, 0x0d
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
      0xa4,
      0x56,
      0xf4,
      0x53,
      0xce,
      0x50,
      0x80,
      0x42,
      0x89,
      0x7b,
      0xc1,
      0xa4,
      0x63,
      0x13,
      0xd4,
      0x03
    ] => Some((
      1168,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2d, 0x45, 0xa3, 0xbe, 0x0e, 0x4e, 0x01, 0xb9, 0xf5, 0xde, 0x90, 0x20, 0x99, 0x2f, 0x36, 0x6c, 0x84, 0x20,
            0xae, 0xd2, 0x52, 0x80, 0x36, 0xc0, 0xaa, 0xa6, 0xdc, 0x6b, 0x94, 0x34, 0x3e, 0xa1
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
      0x45,
      0xb6,
      0x4c,
      0x61,
      0x52,
      0xc5,
      0xe6,
      0x1b,
      0x73,
      0x9b,
      0xde,
      0x22,
      0xee,
      0x56,
      0xcc,
      0x96
    ] => Some((
      1169,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7e, 0x02, 0x8e, 0x32, 0x13, 0xe4, 0xf6, 0xe0, 0xdb, 0x1b, 0x6e, 0xe9, 0x9c, 0xec, 0x7e, 0x12, 0xdc, 0x94,
            0x41, 0x93, 0x9b, 0xb0, 0x0b, 0x1a, 0x8f, 0xb0, 0x1d, 0x2a, 0xac, 0xde, 0x94, 0x39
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
      0x5f,
      0x1a,
      0xd8,
      0xc6,
      0x7b,
      0x93,
      0xee,
      0x23,
      0xd3,
      0x9d,
      0xd6,
      0x3e,
      0x0c,
      0x42,
      0xd0,
      0xc0
    ] => Some((
      1170,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x22, 0x44, 0xd8, 0x0f, 0x52, 0x73, 0x1c, 0x53, 0xa8, 0x56, 0x0c, 0xbd, 0x31, 0x90, 0x26, 0xcc, 0x32, 0x5d,
            0x92, 0xda, 0x8f, 0x83, 0xec, 0x8d, 0x66, 0xc2, 0xa2, 0xc7, 0xba, 0xf9, 0x5b, 0x83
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
      0x1c,
      0x65,
      0x85,
      0xa3,
      0x37,
      0x44,
      0x90,
      0x4a,
      0xba,
      0x16,
      0xa4,
      0xce,
      0xd5,
      0x8f,
      0xc2,
      0x82
    ] => Some((
      1171,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x30, 0x9b, 0x3e, 0xd3, 0x3d, 0xae, 0x55, 0x58, 0xd2, 0x9c, 0x19, 0x12, 0x0e, 0x8b, 0xc9, 0xda, 0xe8, 0xf8,
            0x4b, 0x08, 0x07, 0x0d, 0xa3, 0xef, 0xfc, 0x62, 0x8e, 0x3d, 0x46, 0xd0, 0xe1, 0x3f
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
      0x23,
      0x5a,
      0x76,
      0x27,
      0xd4,
      0xba,
      0xaa,
      0x77,
      0x7b,
      0x96,
      0xd4,
      0x2d,
      0x3d,
      0x7b,
      0x90,
      0x06
    ] => Some((
      1172,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf5, 0x0e, 0x91, 0x5f, 0xd4, 0xb6, 0x05, 0xfa, 0x9a, 0xcf, 0x0e, 0x0d, 0x27, 0x93, 0x35, 0x71, 0x88, 0x94,
            0x56, 0xf6, 0x47, 0xeb, 0x7f, 0x94, 0x79, 0x09, 0xe4, 0x30, 0x20, 0x0a, 0x83, 0xe1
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
      0xec,
      0xa7,
      0xbe,
      0xb9,
      0xec,
      0xcf,
      0x0e,
      0x4e,
      0x06,
      0x22,
      0xf0,
      0xa9,
      0x17,
      0x26,
      0x16,
      0xfa
    ] => Some((
      1173,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x15, 0x7a, 0x27, 0x91, 0x07, 0x39, 0x7e, 0x6f, 0xa0, 0xc5, 0x5e, 0x9a, 0xc4, 0x8e, 0x5f, 0x55, 0x7a, 0x55,
            0x1c, 0xc4, 0xd5, 0x03, 0x15, 0xe8, 0x14, 0x39, 0x51, 0xd6, 0x95, 0xca, 0xbc, 0xcb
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
      0xb2,
      0xb9,
      0xbb,
      0x57,
      0x48,
      0x29,
      0x96,
      0xcc,
      0x7c,
      0xbd,
      0x2b,
      0xe2,
      0x56,
      0x75,
      0xa0,
      0x88
    ] => Some((
      1174,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xef, 0x01, 0x30, 0x4e, 0x5a, 0x4c, 0x10, 0xc5, 0x24, 0x87, 0xae, 0xe8, 0x3e, 0xf1, 0x62, 0x4f, 0x10, 0x0b,
            0x1f, 0x13, 0xa3, 0x87, 0x5a, 0x77, 0x09, 0xdf, 0x19, 0x8a, 0x95, 0xbd, 0xe0, 0xc7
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
      0x44,
      0xad,
      0xab,
      0xe5,
      0xab,
      0x72,
      0x70,
      0x54,
      0xea,
      0x54,
      0x08,
      0xb0,
      0x07,
      0x26,
      0x38,
      0x1d
    ] => Some((
      1175,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x19, 0xcb, 0x8e, 0x34, 0x81, 0xe4, 0xe7, 0x58, 0x13, 0xd9, 0x9d, 0x56, 0x9b, 0x3b, 0xe4, 0xd1, 0x98, 0xd6,
            0x7b, 0xd7, 0x95, 0x9c, 0x53, 0xe2, 0xcd, 0x16, 0x99, 0x52, 0xb4, 0xcc, 0x4d, 0xec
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
      0x2f,
      0x32,
      0xca,
      0xf6,
      0xec,
      0xb4,
      0x34,
      0xdc,
      0xef,
      0x53,
      0x76,
      0x93,
      0xe6,
      0xd0,
      0xed,
      0xcd
    ] => Some((
      1176,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xde, 0x02, 0xed, 0x9b, 0xb5, 0xb8, 0xf1, 0x0a, 0xbd, 0xd4, 0xf2, 0xca, 0x34, 0x0b, 0xbb, 0x37, 0xfe, 0xf0,
            0xd8, 0xa7, 0x1e, 0xca, 0xa5, 0xbe, 0xa3, 0xac, 0xae, 0x14, 0xa7, 0x8f, 0xba, 0x11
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
      0x09,
      0x91,
      0x68,
      0x1f,
      0xfe,
      0x8f,
      0xbe,
      0x68,
      0x40,
      0x73,
      0x7c,
      0xab,
      0xf8,
      0x11,
      0x42,
      0x55
    ] => Some((
      1177,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x00, 0x8a, 0x2f, 0x19, 0x48, 0x01, 0x60, 0xac, 0xaa, 0x05, 0xac, 0x76, 0xa8, 0xdc, 0x5a, 0xcc, 0x2c, 0xeb,
            0xc8, 0x69, 0xec, 0xc6, 0xc7, 0xed, 0xdd, 0x77, 0xef, 0x03, 0x3f, 0xd9, 0x45, 0x9d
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
      0x7a,
      0x5a,
      0x21,
      0x8c,
      0x08,
      0x8d,
      0xd5,
      0x77,
      0xd3,
      0x34,
      0xf8,
      0xf0,
      0x49,
      0xd9,
      0x23,
      0x3c
    ] => Some((
      1178,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7b, 0xe5, 0x56, 0x5d, 0xb3, 0xe2, 0x76, 0xc0, 0x21, 0xa3, 0x45, 0x0c, 0xc5, 0x3a, 0x3d, 0xa2, 0x2b, 0xb7,
            0x84, 0x1a, 0xf0, 0x1f, 0xdd, 0x20, 0xaf, 0x6d, 0xbd, 0x4d, 0x33, 0x0e, 0x97, 0x9b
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
      0x23,
      0xbb,
      0x38,
      0x2e,
      0xce,
      0x8a,
      0x37,
      0xfc,
      0xd9,
      0x12,
      0x5d,
      0x26,
      0x93,
      0xa9,
      0x55,
      0x63
    ] => Some((
      1179,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6f, 0xe9, 0xae, 0xf2, 0x10, 0xd9, 0x8f, 0x64, 0x55, 0xfb, 0x00, 0xf3, 0x74, 0x73, 0x4a, 0x75, 0x8d, 0xd9,
            0x43, 0x0b, 0x68, 0xd3, 0x3d, 0xba, 0xe6, 0x83, 0x63, 0x7e, 0x91, 0x51, 0xaf, 0x2a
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
      0x4a,
      0x23,
      0xe6,
      0x1b,
      0x8a,
      0xd5,
      0xcd,
      0x9d,
      0x7d,
      0x3f,
      0xfe,
      0xd4,
      0x32,
      0xff,
      0xe7,
      0x4d
    ] => Some((
      1180,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6a, 0x3a, 0x3f, 0x00, 0x2b, 0x8d, 0xa7, 0x76, 0xe5, 0x21, 0xc3, 0x4d, 0xc3, 0x64, 0x1b, 0x00, 0x22, 0x14,
            0xf4, 0x7c, 0xae, 0x98, 0x14, 0xf1, 0xb9, 0x51, 0xf8, 0x30, 0x8e, 0x73, 0x2c, 0x48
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
      0x4b,
      0xf2,
      0x79,
      0xb0,
      0x2d,
      0x97,
      0xfa,
      0x73,
      0x05,
      0xb4,
      0x36,
      0xa0,
      0xdc,
      0x2f,
      0x02,
      0x43
    ] => Some((
      1181,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9c, 0x8a, 0x3b, 0xf6, 0x51, 0x64, 0x7a, 0x2e, 0x6a, 0xa4, 0x4c, 0x9a, 0x11, 0x1b, 0x32, 0x60, 0x9c, 0x9b,
            0x59, 0xd4, 0x42, 0x6c, 0x53, 0xcd, 0x25, 0xf1, 0x98, 0x91, 0x58, 0xa0, 0x3e, 0x25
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
      0xc1,
      0xf3,
      0x86,
      0xf8,
      0x83,
      0xa8,
      0xbf,
      0xe1,
      0x07,
      0x16,
      0x19,
      0xfc,
      0x72,
      0x95,
      0xaa,
      0x40
    ] => Some((
      1182,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9c, 0xb6, 0xac, 0x34, 0x1d, 0xac, 0xaf, 0x8b, 0x20, 0x87, 0x05, 0xda, 0xd3, 0x04, 0x8a, 0xce, 0xc7, 0xb3,
            0xa4, 0xc4, 0x3c, 0x9c, 0xfb, 0xc0, 0x60, 0xfe, 0xe8, 0xba, 0x50, 0x55, 0xe2, 0x69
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
      0xfe,
      0x06,
      0x5a,
      0x85,
      0xc9,
      0xbd,
      0x96,
      0xb7,
      0xd8,
      0x95,
      0x34,
      0x79,
      0xba,
      0x65,
      0x24,
      0x2c
    ] => Some((
      1183,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4e, 0x43, 0x56, 0xf9, 0xde, 0xf8, 0x86, 0x78, 0xf7, 0xf4, 0xbd, 0x07, 0xce, 0x8e, 0xea, 0xeb, 0x5f, 0xed,
            0x11, 0xdd, 0x47, 0x92, 0xd2, 0x1c, 0x5b, 0x40, 0x99, 0x6c, 0x44, 0x33, 0xc5, 0x70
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
    1152 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::ISoundData::get_is_positional_475a3409d7(
        receiver as *mut crate::native::client::sound::ISoundData,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1153 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::ISoundData::get_midi_note_369ed3ad4a(
        receiver as *mut crate::native::client::sound::ISoundData,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1154 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::ISoundData::get_position_x_1d9d7848e1(
        receiver as *mut crate::native::client::sound::ISoundData,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    1155 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::ISoundData::get_position_y_4d0a2b10d9(
        receiver as *mut crate::native::client::sound::ISoundData,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    1156 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::ISoundData::get_position_z_6f2f4e2a37(
        receiver as *mut crate::native::client::sound::ISoundData,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    1157 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::ISoundData::get_sound_controller_b384b33fbd(
        receiver as *mut crate::native::client::sound::ISoundData,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1158 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::ISoundData::get_sound_number_6daf876999(
        receiver as *mut crate::native::client::sound::ISoundData,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    1159 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::ISoundData::get_sound_resource_handle_80d2fd9940(
        receiver as *mut crate::native::client::sound::ISoundData,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1160 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::ISoundData::get_speed_5c97f8e508(
        receiver as *mut crate::native::client::sound::ISoundData,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    1161 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::ISoundData::get_volume_00be0938e8(
        receiver as *mut crate::native::client::sound::ISoundData,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    1162 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::ISoundData::is_playing_ebd1943bb7(
        receiver as *mut crate::native::client::sound::ISoundData,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1163 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::ISoundData::load_sound_resource_handle_5999c32183(
        receiver as *mut crate::native::client::sound::ISoundData,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::resource::handle::SoundResourceHandle
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1164 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::ISoundData::set_fade_in_duration_09acbaf2c0(
        receiver as *mut crate::native::client::sound::ISoundData,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1165 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::ISoundData::set_fade_in_enabled_843376bdc2(
        receiver as *mut crate::native::client::sound::ISoundData,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1166 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::ISoundData::set_is_loading_sound_resource_89040bb1ed(
        receiver as *mut crate::native::client::sound::ISoundData,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1167 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::ISoundData::set_position_f555bdfd2b(
        receiver as *mut crate::native::client::sound::ISoundData,
        context,
        (check_bool(args, 0)?) as u8,
        f32::from_bits((check(args, 1, 9, 32)?) as u32),
        f32::from_bits((check(args, 2, 9, 32)?) as u32),
        f32::from_bits((check(args, 3, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1168 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::ISoundData::set_sound_resource_handle_a456f453ce(
        receiver as *mut crate::native::client::sound::ISoundData,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::resource::handle::SoundResourceHandle
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1169 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::ISoundData::set_speed_45b64c6152(
        receiver as *mut crate::native::client::sound::ISoundData,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32),
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1170 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::ISoundData::set_volume_5f1ad8c67b(
        receiver as *mut crate::native::client::sound::ISoundData,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32),
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1171 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::ISoundData::stop_1c6585a337(
        receiver as *mut crate::native::client::sound::ISoundData,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1172 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::ISoundData::try_reset_235a7627d4(
        receiver as *mut crate::native::client::sound::ISoundData,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1173 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::ISoundData::update_eca7beb9ec(
        receiver as *mut crate::native::client::sound::ISoundData,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1174 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::SoundManager::acquire_sound_data_b2b9bb5748(
        receiver as *mut crate::native::client::sound::SoundManager,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1175 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::sound::SoundManager::instance_44adabe5ab(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    1176 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::SoundManager::play_layout_sound_2f32caf6ec(
        receiver as *mut crate::native::client::sound::SoundManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::resource::handle::SoundResourceHandle,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::sound::SoundLayoutOptions,
        (check(args, 2, 3, 16)?) as u16
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1177 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::SoundManager::release_sound_data_0991681ffe(
        receiver as *mut crate::native::client::sound::SoundManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::sound::SoundData
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1178 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::SoundManager::set_bgm_enabled_7a5a218c08(
        receiver as *mut crate::native::client::sound::SoundManager,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1179 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::SoundManager::set_environment_enabled_23bb382ece(
        receiver as *mut crate::native::client::sound::SoundManager,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1180 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::SoundManager::set_master_enabled_4a23e61b8a(
        receiver as *mut crate::native::client::sound::SoundManager,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1181 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::SoundManager::set_perfom_enabled_4bf279b02d(
        receiver as *mut crate::native::client::sound::SoundManager,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1182 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::SoundManager::set_sound_effects_enabled_c1f386f883(
        receiver as *mut crate::native::client::sound::SoundManager,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1183 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::SoundManager::set_system_enabled_fe065a85c9(
        receiver as *mut crate::native::client::sound::SoundManager,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
