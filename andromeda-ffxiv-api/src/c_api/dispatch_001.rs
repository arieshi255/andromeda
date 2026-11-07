use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xb8,
      0x0c,
      0x83,
      0x77,
      0x44,
      0x17,
      0x30,
      0x11,
      0xf2,
      0x06,
      0x78,
      0x81,
      0x9e,
      0x7d,
      0xee,
      0xca
    ] => Some((
      32,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbd, 0x65, 0x08, 0x34, 0x5e, 0x51, 0x4b, 0x52, 0xe2, 0xbd, 0x89, 0xa2, 0x97, 0x9b, 0x7d, 0x57, 0xb0, 0x41,
            0xa3, 0x31, 0xee, 0x3d, 0x7a, 0x3c, 0xcf, 0x7d, 0x14, 0xc9, 0xb8, 0xa7, 0x01, 0x6c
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
      0x85,
      0x52,
      0x8c,
      0xb4,
      0x3f,
      0x8f,
      0x1b,
      0x9a,
      0xad,
      0x69,
      0x18,
      0xa8,
      0x11,
      0x56,
      0x20
    ] => Some((
      33,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc2, 0xa1, 0x6c, 0x47, 0x79, 0xfb, 0xec, 0xfb, 0xe3, 0xf9, 0x08, 0x99, 0xce, 0x8f, 0x11, 0x3c, 0xa5, 0x0b,
            0xea, 0x6f, 0x42, 0xf6, 0x89, 0xb4, 0x1f, 0x1d, 0x99, 0xa2, 0xcf, 0x19, 0xb3, 0xd5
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
      0x68,
      0x9d,
      0x12,
      0x13,
      0x09,
      0x19,
      0xc4,
      0x81,
      0x41,
      0xb3,
      0xeb,
      0xba,
      0x6f,
      0x7f,
      0x89,
      0x02
    ] => Some((
      34,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x87, 0x1a, 0x07, 0x4f, 0x59, 0x9a, 0xe6, 0xb4, 0xfc, 0x19, 0x9a, 0x23, 0x0e, 0x15, 0x6c, 0xd4, 0x56, 0x6c,
            0xae, 0x58, 0x4e, 0x0c, 0x86, 0x42, 0xbe, 0x9d, 0x0b, 0x06, 0x1a, 0x91, 0x0e, 0xad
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
      0xda,
      0xf7,
      0xc2,
      0x88,
      0x9c,
      0x01,
      0x08,
      0xf6,
      0xc2,
      0xc1,
      0xac,
      0x61,
      0x86,
      0x26,
      0xf7,
      0x4c
    ] => Some((
      35,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc0, 0xbd, 0x93, 0x5f, 0xd1, 0xa2, 0x6c, 0x8a, 0xb2, 0x75, 0x16, 0x41, 0x50, 0x49, 0x08, 0xe4, 0x40, 0x99,
            0x9d, 0x39, 0xf3, 0x58, 0x88, 0x4f, 0x23, 0x7f, 0x61, 0x23, 0xd1, 0x16, 0x0f, 0x24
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
      0x5d,
      0x5c,
      0x17,
      0xe6,
      0xe1,
      0x13,
      0x7e,
      0x4a,
      0x2f,
      0x23,
      0x84,
      0x58,
      0x20,
      0xeb,
      0x2b
    ] => Some((
      36,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8d, 0x21, 0xb3, 0xc2, 0xe9, 0xb7, 0xa5, 0x62, 0xd9, 0x6a, 0x33, 0x31, 0xef, 0xbd, 0x48, 0xbd, 0x91, 0x71,
            0xac, 0xc2, 0x8e, 0x45, 0x7f, 0x2f, 0x15, 0x07, 0xd3, 0x82, 0xd3, 0x9f, 0x7d, 0x35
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
      0xb2,
      0xac,
      0x61,
      0xdd,
      0x9f,
      0xea,
      0x54,
      0x24,
      0x55,
      0x84,
      0x80,
      0x26,
      0xea,
      0x32,
      0x58,
      0x31
    ] => Some((
      37,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6d, 0xc4, 0x63, 0x6a, 0x5a, 0x4b, 0x79, 0x87, 0x75, 0x55, 0x96, 0xdb, 0xab, 0xbe, 0xb5, 0x06, 0x39, 0x31,
            0xd5, 0xc5, 0xa3, 0x34, 0xd1, 0xb2, 0x68, 0xfe, 0x46, 0x5f, 0xcd, 0x5d, 0x6f, 0x0d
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
      0xc9,
      0x1c,
      0xc2,
      0xe7,
      0xfa,
      0x00,
      0x4b,
      0x4e,
      0xc9,
      0x67,
      0xe9,
      0x2e,
      0x4c,
      0xf5,
      0xa1,
      0x89
    ] => Some((
      38,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd1, 0xcc, 0x2b, 0x78, 0x2a, 0xb6, 0xc7, 0x48, 0xce, 0x6e, 0x9d, 0x53, 0x64, 0x1e, 0x0e, 0xef, 0x83, 0xa7,
            0x9d, 0xc8, 0x3b, 0x41, 0x9c, 0x86, 0x3d, 0x1b, 0x82, 0x8a, 0x4a, 0x60, 0xca, 0x60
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
      0x59,
      0x73,
      0x53,
      0x56,
      0x13,
      0x7e,
      0x1a,
      0x8f,
      0xd2,
      0x94,
      0xd8,
      0x0a,
      0x90,
      0x13,
      0x8f,
      0xe4
    ] => Some((
      39,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa9, 0x6a, 0x88, 0xa0, 0xdf, 0x83, 0x07, 0x23, 0x8b, 0xce, 0x49, 0xdd, 0x1a, 0xd7, 0x15, 0x75, 0xf0, 0x42,
            0x45, 0x52, 0x7d, 0xd0, 0x35, 0x9a, 0xc3, 0xb7, 0xc1, 0x90, 0x84, 0xc4, 0x89, 0x0d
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
      0xb2,
      0x9c,
      0xae,
      0x3b,
      0x27,
      0x7e,
      0x3d,
      0xb5,
      0xf4,
      0x40,
      0x03,
      0xaf,
      0xbb,
      0x87,
      0x1e,
      0xa8
    ] => Some((
      40,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb6, 0x09, 0x57, 0xc3, 0x74, 0xbb, 0xec, 0xa9, 0x44, 0x46, 0x04, 0x6a, 0xfd, 0xbd, 0x52, 0x09, 0xcc, 0x04,
            0x5d, 0x1b, 0xde, 0x59, 0xbb, 0x12, 0xe7, 0xd7, 0xd4, 0xe7, 0x09, 0x19, 0x20, 0x98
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
      0x88,
      0x20,
      0xc3,
      0xa2,
      0x40,
      0xa4,
      0xaf,
      0x7d,
      0xb7,
      0xf5,
      0xb8,
      0xf1,
      0xfb,
      0xfc,
      0xd8,
      0xd2
    ] => Some((
      41,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd0, 0x09, 0xd1, 0x7e, 0xd1, 0xa4, 0xfe, 0xab, 0x6d, 0x2b, 0x59, 0x09, 0x3b, 0x80, 0xf0, 0xc8, 0xef, 0xd6,
            0x92, 0xcc, 0x70, 0x25, 0xb9, 0xb1, 0x9a, 0xec, 0xff, 0xa0, 0xfd, 0x4c, 0x50, 0xda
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
      0x97,
      0xd6,
      0x53,
      0xd4,
      0x20,
      0xc3,
      0x70,
      0x14,
      0xd5,
      0x75,
      0x03,
      0x41,
      0x99,
      0xf2,
      0x66,
      0x1c
    ] => Some((
      42,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdf, 0xf9, 0x6e, 0x71, 0x5a, 0x50, 0xa4, 0x52, 0x44, 0x0d, 0x8c, 0x7d, 0xa1, 0x2d, 0x71, 0xa7, 0xb0, 0x76,
            0x69, 0x64, 0x7f, 0xed, 0x85, 0x24, 0xb5, 0xd9, 0xd8, 0xa9, 0x42, 0xc7, 0x5a, 0xde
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
      0x37,
      0x64,
      0x2f,
      0x44,
      0x12,
      0x2d,
      0xf4,
      0x20,
      0x0d,
      0x25,
      0x72,
      0x56,
      0x03,
      0xcf,
      0x38
    ] => Some((
      43,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xee, 0xe3, 0x4d, 0xed, 0x82, 0x2d, 0x32, 0x2c, 0x96, 0x90, 0x91, 0x88, 0x62, 0xb9, 0x7c, 0xba, 0xc0, 0x6d,
            0x3b, 0x30, 0x32, 0x83, 0x09, 0x91, 0x73, 0x3b, 0x57, 0x92, 0xeb, 0xda, 0x01, 0xe8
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
      0x4f,
      0x86,
      0x84,
      0x5d,
      0x18,
      0xf7,
      0x09,
      0x3e,
      0x89,
      0x54,
      0xc3,
      0x42,
      0x2e,
      0x2f,
      0xbd,
      0xee
    ] => Some((
      44,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x36, 0x08, 0x4a, 0x66, 0xb0, 0x09, 0xa9, 0x7e, 0x2a, 0x5c, 0x2e, 0xe2, 0xbb, 0x11, 0x83, 0xfe, 0xb1, 0x50,
            0xc2, 0xd5, 0x8a, 0x76, 0x2c, 0x73, 0x59, 0x67, 0x69, 0x90, 0x92, 0xe0, 0xef, 0x59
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
      0x66,
      0xf0,
      0x98,
      0x57,
      0x1a,
      0x94,
      0x79,
      0x0f,
      0x49,
      0xbf,
      0x76,
      0x31,
      0x2c,
      0x37,
      0xbf,
      0x07
    ] => Some((
      45,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3b, 0xcb, 0xd2, 0xf5, 0x01, 0x8b, 0x24, 0xd9, 0x85, 0x5a, 0xcb, 0x7f, 0xa4, 0x72, 0x5e, 0x8d, 0xce, 0x6a,
            0x95, 0x91, 0x97, 0x05, 0x43, 0x23, 0x15, 0x77, 0x6b, 0x16, 0x03, 0xbf, 0xd7, 0x06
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
      0x77,
      0x43,
      0xd8,
      0x26,
      0xfa,
      0x63,
      0x52,
      0x4c,
      0x08,
      0x97,
      0x4c,
      0xb1,
      0x19,
      0x69,
      0xba,
      0x34
    ] => Some((
      46,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x89, 0x1a, 0x12, 0x27, 0x71, 0x47, 0x4e, 0x12, 0x5f, 0x4b, 0x20, 0xa7, 0xcd, 0x82, 0x3f, 0x20, 0x64, 0x09,
            0xae, 0x7f, 0x67, 0x19, 0x47, 0xf8, 0xf8, 0xd8, 0x06, 0x7c, 0xa5, 0x8f, 0xc5, 0x1a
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
      0x44,
      0x16,
      0xce,
      0x20,
      0x33,
      0x4b,
      0x22,
      0xda,
      0x7b,
      0x99,
      0xf4,
      0xa5,
      0x4c,
      0xdb,
      0xa8,
      0xc1
    ] => Some((
      47,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc5, 0xb0, 0x34, 0xf1, 0xbd, 0x9a, 0x91, 0xcd, 0x33, 0x26, 0xa2, 0x5b, 0x81, 0xaa, 0x44, 0x23, 0xe3, 0x9c,
            0x55, 0x1f, 0x83, 0x43, 0x1c, 0x1c, 0x60, 0x20, 0x28, 0x42, 0x95, 0x26, 0xae, 0xdb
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
      0x1c,
      0xee,
      0x47,
      0x28,
      0x59,
      0x06,
      0x74,
      0x6f,
      0x68,
      0x57,
      0x5b,
      0x84,
      0xb5,
      0xb9,
      0x07,
      0xb9
    ] => Some((
      48,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd7, 0xc7, 0xd9, 0xd4, 0x2d, 0x11, 0x0b, 0x89, 0xbf, 0xb3, 0x12, 0xda, 0x2c, 0x52, 0xec, 0xa8, 0xb1, 0x0d,
            0xa7, 0x8d, 0x9c, 0xad, 0x9f, 0x58, 0x74, 0x0a, 0x03, 0xce, 0x3f, 0x0a, 0xfc, 0xf2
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
      0x70,
      0xa5,
      0xa9,
      0x71,
      0x79,
      0xaa,
      0xc4,
      0xc3,
      0x6d,
      0xf1,
      0x2f,
      0xa2,
      0x46,
      0x37,
      0xaf,
      0x07
    ] => Some((
      49,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x57, 0x1c, 0x74, 0xdb, 0xe1, 0x19, 0x1f, 0xfb, 0x78, 0xb2, 0x22, 0x59, 0x4a, 0x75, 0x6c, 0x08, 0xbd, 0xa7,
            0x9d, 0x07, 0x84, 0x6c, 0xb9, 0xd6, 0xe7, 0x56, 0xab, 0xd5, 0x8c, 0x67, 0x68, 0x5c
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
      0xa4,
      0xaa,
      0x20,
      0x20,
      0x47,
      0x6e,
      0x76,
      0x3e,
      0x87,
      0xc0,
      0x26,
      0x6a,
      0x97,
      0x8f,
      0x69,
      0x6e
    ] => Some((
      50,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1c, 0xe2, 0x76, 0xe7, 0xd7, 0x99, 0xff, 0x76, 0x4d, 0x96, 0xc7, 0x81, 0xe2, 0xfe, 0x18, 0x01, 0xbb, 0x45,
            0x79, 0x8b, 0x0d, 0xf4, 0xa6, 0x34, 0xf5, 0xf9, 0x43, 0x7f, 0xa6, 0x04, 0x35, 0x17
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
      0x69,
      0x02,
      0xab,
      0xff,
      0xb8,
      0x48,
      0x95,
      0x9c,
      0x52,
      0x0e,
      0x40,
      0x21,
      0xb3,
      0x27,
      0x2c,
      0x79
    ] => Some((
      51,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x70, 0x7f, 0x8d, 0x46, 0x6b, 0xbf, 0xff, 0xbb, 0xef, 0xb2, 0x4d, 0x8b, 0xe3, 0x06, 0xe1, 0xb3, 0x7b, 0x5c,
            0x6a, 0xcf, 0xbb, 0x81, 0x53, 0x33, 0x0f, 0x25, 0x94, 0x25, 0x5e, 0x6b, 0xf5, 0x0e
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
      0x66,
      0x2b,
      0xa1,
      0xf4,
      0xbd,
      0x6d,
      0x6b,
      0xb1,
      0x99,
      0xd2,
      0xfe,
      0x7b,
      0x22,
      0x41,
      0x47,
      0x05
    ] => Some((
      52,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x53, 0x26, 0x4f, 0x33, 0xa1, 0x74, 0xe2, 0xc1, 0x90, 0xc4, 0xbf, 0x59, 0x03, 0xfe, 0xba, 0x41, 0x66, 0xe9,
            0xc1, 0x2a, 0x3a, 0xe6, 0xea, 0x6f, 0xb3, 0x1d, 0x1b, 0x39, 0x9f, 0xe1, 0xc0, 0x60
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
      0x20,
      0x50,
      0xa7,
      0x1a,
      0x12,
      0x96,
      0xac,
      0xeb,
      0xc9,
      0x62,
      0x16,
      0x5f,
      0xa2,
      0xa7,
      0x56,
      0x37
    ] => Some((
      53,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x36, 0x77, 0x87, 0x61, 0x85, 0x7d, 0x75, 0xc9, 0x0a, 0x85, 0x72, 0xb6, 0x08, 0x8a, 0x64, 0x85, 0x7f, 0xcf,
            0xa8, 0x0f, 0x8e, 0xff, 0x66, 0x8f, 0x9e, 0x33, 0x4f, 0x73, 0x8f, 0x80, 0x71, 0x4b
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
      0x7f,
      0xb3,
      0x31,
      0xa0,
      0x61,
      0x48,
      0x2f,
      0xaf,
      0x6d,
      0xb4,
      0xb6,
      0x5c,
      0x59,
      0xc9,
      0xcb,
      0x1b
    ] => Some((
      54,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9e, 0x8e, 0x10, 0x96, 0x22, 0x3d, 0xf0, 0x73, 0x2d, 0x14, 0x1f, 0xdb, 0x6a, 0x8c, 0xe0, 0x09, 0xc1, 0x17,
            0xd6, 0xbc, 0xf8, 0xb9, 0x4e, 0xdb, 0x0d, 0x8f, 0x97, 0x16, 0x79, 0x48, 0xd4, 0x8f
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
      0x22,
      0x3a,
      0x26,
      0x52,
      0xf0,
      0x56,
      0xfe,
      0xa4,
      0xbb,
      0x40,
      0xc9,
      0xd5,
      0x12,
      0x33,
      0x38,
      0x94
    ] => Some((
      55,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe7, 0x11, 0xbb, 0x53, 0x5b, 0x71, 0x7d, 0x63, 0x69, 0x32, 0x6f, 0x8e, 0xaf, 0x3c, 0x80, 0xf2, 0xc4, 0x53,
            0x91, 0x90, 0x22, 0x62, 0x9c, 0xbf, 0x01, 0x86, 0x05, 0x3a, 0x04, 0x4d, 0xa0, 0x89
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
      0x03,
      0x3e,
      0xc0,
      0x86,
      0x5c,
      0x70,
      0x36,
      0x72,
      0xb5,
      0xd2,
      0x23,
      0xa3,
      0x4b,
      0xfb,
      0x5e
    ] => Some((
      56,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x42, 0xdb, 0x79, 0x95, 0x81, 0x4a, 0xda, 0x89, 0xed, 0x3d, 0xe3, 0x6f, 0x9b, 0x11, 0xb2, 0xb2, 0xf4, 0x44,
            0x3b, 0xcf, 0x32, 0x2b, 0x1b, 0x38, 0xfb, 0xc7, 0x6b, 0xed, 0x62, 0xe8, 0xfb, 0x57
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
      0xf0,
      0xf1,
      0xcb,
      0x28,
      0x77,
      0x37,
      0x71,
      0xdb,
      0x8a,
      0x8c,
      0x4a,
      0x32,
      0xd7,
      0x72,
      0xc8,
      0x2a
    ] => Some((
      57,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x02, 0xe3, 0x39, 0x39, 0x37, 0x56, 0x09, 0xe9, 0x48, 0xdb, 0x1e, 0xbc, 0xe5, 0x32, 0x3f, 0x74, 0xaf, 0xc5,
            0x98, 0xf1, 0x14, 0xf8, 0x8e, 0x48, 0x49, 0xcb, 0xbb, 0xb1, 0x35, 0xda, 0xe9, 0xad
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
      0x33,
      0x71,
      0xce,
      0x31,
      0x5e,
      0x7a,
      0x93,
      0xbc,
      0xce,
      0xac,
      0xa2,
      0x2c,
      0x34,
      0xda,
      0x36,
      0x08
    ] => Some((
      58,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x89, 0x28, 0x0b, 0xc1, 0x2f, 0x63, 0x7e, 0x5d, 0x9c, 0x7d, 0xca, 0x16, 0xc1, 0x17, 0xf2, 0xf0, 0x27, 0x6b,
            0xe5, 0x81, 0x10, 0x16, 0xa9, 0xf6, 0xa7, 0xac, 0xf8, 0x26, 0x0b, 0x0f, 0x7f, 0x9f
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
      0x38,
      0x9b,
      0x3b,
      0xc4,
      0x9b,
      0xf2,
      0x93,
      0x8c,
      0x20,
      0xbc,
      0xdc,
      0x2b,
      0xf2,
      0x19,
      0xf0,
      0x6a
    ] => Some((
      59,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xac, 0xf8, 0xf9, 0x86, 0x7e, 0x3f, 0x94, 0xf2, 0xe4, 0xa6, 0xc8, 0x72, 0x99, 0x41, 0x13, 0x28, 0x19, 0x01,
            0x2e, 0x66, 0xce, 0xee, 0xd5, 0x9c, 0xf6, 0xb9, 0x42, 0xb1, 0xd9, 0xb2, 0xa1, 0x4a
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
      0x93,
      0xc6,
      0x23,
      0x93,
      0xce,
      0x1e,
      0x77,
      0x15,
      0xa1,
      0xa8,
      0x15,
      0x7d,
      0xdc,
      0x6e,
      0xd2
    ] => Some((
      60,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x54, 0x8d, 0x56, 0xe9, 0xb7, 0x13, 0x2c, 0x5b, 0x41, 0xf8, 0x1a, 0x32, 0x49, 0x58, 0x14, 0xe5, 0x84, 0xd4,
            0x65, 0x2d, 0x1d, 0x0e, 0xdb, 0x39, 0x76, 0xa6, 0x9e, 0x21, 0x75, 0xf6, 0x86, 0xfc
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
      0x4d,
      0x2b,
      0xfe,
      0x67,
      0x0d,
      0x1e,
      0x12,
      0xb9,
      0xe2,
      0x44,
      0x3b,
      0xa0,
      0xa2,
      0xd4,
      0x23
    ] => Some((
      61,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x64, 0xf6, 0x9a, 0x5e, 0x65, 0x5c, 0x68, 0x59, 0xa5, 0xd7, 0x57, 0xdd, 0xf5, 0xee, 0x44, 0x05, 0x3f, 0x86,
            0x20, 0x90, 0xe7, 0x95, 0x61, 0xda, 0xae, 0xe0, 0x6e, 0x3d, 0x1e, 0xd5, 0x0e, 0x8f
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
      0xa7,
      0xb0,
      0xa2,
      0x46,
      0x31,
      0x29,
      0xa7,
      0x8f,
      0x45,
      0x10,
      0x7c,
      0x8b,
      0xaa,
      0xa1,
      0x56,
      0x61
    ] => Some((
      62,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x27, 0xb1, 0x16, 0xfe, 0xc9, 0x1d, 0x9e, 0x9e, 0xf3, 0x4c, 0xe6, 0x4b, 0x52, 0xc5, 0x88, 0x85, 0x65, 0xe5,
            0xb9, 0xfb, 0x9a, 0xb4, 0x9e, 0xd3, 0x9a, 0xd3, 0xa4, 0xd3, 0xd8, 0x42, 0x6f, 0x18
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
      0x6d,
      0x79,
      0x64,
      0xf2,
      0x81,
      0xa7,
      0xab,
      0xd1,
      0x15,
      0x4a,
      0x09,
      0x4c,
      0xbb,
      0x11,
      0x12,
      0xb8
    ] => Some((
      63,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x20, 0x3d, 0xbb, 0x35, 0x43, 0xe4, 0xf7, 0xb1, 0xa2, 0x23, 0xd6, 0x44, 0x68, 0x2f, 0x64, 0xf2, 0x20, 0xc2,
            0xe9, 0x97, 0xb2, 0x54, 0xf8, 0x56, 0xf0, 0x75, 0xbf, 0xc6, 0xe7, 0xae, 0xb2, 0x80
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
    32 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::Camera::get_camera_target_object_b80c837744(
        receiver as *mut crate::native::client::game::Camera,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    33 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::Camera::get_input_delta_h_multiplier_1a85528cb4(
        receiver as *mut crate::native::client::game::Camera,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    34 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::Camera::get_input_delta_v_multiplier_689d121309(
        receiver as *mut crate::native::client::game::Camera,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    35 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::Camera::get_target_object_daf7c2889c(
        receiver as *mut crate::native::client::game::Camera,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    36 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::Camera::get_tilt_offset_445d5c17e6(
        receiver as *mut crate::native::client::game::Camera,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    37 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::Camera::get_zoom_mode_toggle_speed_multiplier_b2ac61dd9f(
        receiver as *mut crate::native::client::game::Camera,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    38 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::Camera::get_zoom_speed_c91cc2e7fa(
        receiver as *mut crate::native::client::game::Camera,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    39 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::Camera::load_config_options_5973535613(
        receiver as *mut crate::native::client::game::Camera,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    40 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::Camera::reset_config_options_b29cae3b27(
        receiver as *mut crate::native::client::game::Camera,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    41 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::Camera::save_config_options_8820c3a240(
        receiver as *mut crate::native::client::game::Camera,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    42 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::Camera::set_tilt_offset_97d653d420(
        receiver as *mut crate::native::client::game::Camera,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    43 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::Camera::update_tilt_offset_0937642f44(
        receiver as *mut crate::native::client::game::Camera,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    44 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::CameraBase::calculate_scene_camera_pitch_4f86845d18(
        receiver as *mut crate::native::client::game::CameraBase,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    45 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::CameraBase::calculate_scene_camera_yaw_66f098571a(
        receiver as *mut crate::native::client::game::CameraBase,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    46 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::CameraBase::reset_angles_7743d826fa(
        receiver as *mut crate::native::client::game::CameraBase,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    47 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::CameraBase::reset_angles2_4416ce2033(
        receiver as *mut crate::native::client::game::CameraBase,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    48 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::CameraBase::should_draw_game_object_1cee472859(
        receiver as *mut crate::native::client::game::CameraBase,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::object::GameObject,
        (check(args, 1, 11, 8)?) as *mut crate::native::common::math::Vector3,
        (check(args, 2, 11, 8)?) as *mut crate::native::common::math::Vector3
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    49 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::CameraBase::update_70a5a97179(
        receiver as *mut crate::native::client::game::CameraBase,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    50 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::CameraBase::update_state_a4aa202047(
        receiver as *mut crate::native::client::game::CameraBase,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    51 => {
      if args.len() != 6 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::ActionEffectHandler::receive_6902abffb8(
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::game::character::Character,
        (check(args, 2, 11, 8)?) as *mut crate::native::interop::framework::Vector3,
        (check(args, 3, 11, 8)?) as *mut crate::native::client::game::character::action_effect_handler_members::Header,
        (check(args, 4, 11, 8)?)
          as *mut crate::native::client::game::character::action_effect_handler_members::TargetEffects,
        (check(args, 5, 11, 8)?) as *mut crate::native::client::game::object::GameObjectId
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    52 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::BattleChara::ride_pillion_662ba1f4bd(
        receiver as *mut crate::native::client::game::character::BattleChara,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    53 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::Character::get_action_effect_handler_2050a71a12(
        receiver as *mut crate::native::client::game::character::Character,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    54 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::Character::get_cast_info2_7fb331a061(
        receiver as *mut crate::native::client::game::character::Character,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    55 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::Character::get_cast_info_223a2652f0(
        receiver as *mut crate::native::client::game::character::Character,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    56 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::Character::get_foray_info2_6d033ec086(
        receiver as *mut crate::native::client::game::character::Character,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    57 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::Character::get_foray_info_f0f1cb2877(
        receiver as *mut crate::native::client::game::character::Character,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    58 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::Character::get_parent_character_3371ce315e(
        receiver as *mut crate::native::client::game::character::Character,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    59 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::Character::get_screen_log_manager_389b3bc49b(
        receiver as *mut crate::native::client::game::character::Character,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    60 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::Character::get_status_manager2_fd93c62393(
        receiver as *mut crate::native::client::game::character::Character,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    61 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::Character::get_status_manager_5c4d2bfe67(
        receiver as *mut crate::native::client::game::character::Character,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    62 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::Character::has_status_a7b0a24631(
        receiver as *mut crate::native::client::game::character::Character,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    63 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::Character::is_in_pv_p_6d7964f281(
        receiver as *mut crate::native::client::game::character::Character,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
