use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x3f,
      0x00,
      0x4a,
      0x2c,
      0x61,
      0x37,
      0x30,
      0x7e,
      0x56,
      0xb5,
      0xd0,
      0x5e,
      0x1a,
      0x39,
      0x84,
      0x38
    ] => Some((
      2464,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc9, 0x48, 0xfa, 0x50, 0x2f, 0x1b, 0xd2, 0x97, 0x06, 0x1c, 0x92, 0xcf, 0x7e, 0xa8, 0x46, 0x95, 0x57, 0xec,
            0xb1, 0x96, 0x40, 0x18, 0xd6, 0x5d, 0xff, 0x39, 0x94, 0x5e, 0xfd, 0xe4, 0x81, 0xae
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
      0xdb,
      0xa1,
      0xf7,
      0xde,
      0x71,
      0xa2,
      0xab,
      0xee,
      0x0f,
      0x1e,
      0x2d,
      0xcd,
      0x1f,
      0xc1,
      0x8b,
      0x7c
    ] => Some((
      2465,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1f, 0x74, 0xeb, 0x9b, 0x7e, 0x15, 0x39, 0x4b, 0xea, 0xd4, 0xe8, 0x85, 0xd1, 0x4a, 0x8a, 0x32, 0xdd, 0xdb,
            0xc0, 0x4f, 0xcd, 0xc7, 0xab, 0x97, 0x96, 0x3b, 0x17, 0x2b, 0x3f, 0xa6, 0x75, 0x47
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
      0x32,
      0x33,
      0x82,
      0xb4,
      0xf7,
      0xdc,
      0x97,
      0x39,
      0x6a,
      0x7d,
      0x7e,
      0x56,
      0xaa,
      0x9f,
      0x35,
      0xfc
    ] => Some((
      2466,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x02, 0x39, 0x18, 0x42, 0xbb, 0x32, 0x48, 0x38, 0x65, 0xe3, 0xf2, 0xd4, 0xd9, 0x9c, 0x04, 0xb1, 0xa5, 0xf9,
            0x2c, 0xa3, 0x25, 0xe0, 0x22, 0xa3, 0xee, 0xb8, 0xa9, 0x2f, 0x66, 0x99, 0xf0, 0x66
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
      0x80,
      0x74,
      0x6a,
      0x4c,
      0xa2,
      0x60,
      0xd3,
      0x82,
      0x42,
      0xae,
      0x6c,
      0x7f,
      0xd2,
      0x22,
      0x0d,
      0x6f
    ] => Some((
      2467,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdc, 0x78, 0x7e, 0xcf, 0x90, 0xfe, 0xf4, 0x62, 0x7e, 0x32, 0x65, 0xaa, 0xfa, 0x20, 0xd0, 0xd3, 0xce, 0x45,
            0xad, 0x2a, 0x1c, 0xb2, 0x82, 0xf9, 0xde, 0x8e, 0x18, 0x6f, 0xad, 0xba, 0x85, 0x41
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
      0x4d,
      0xd8,
      0x02,
      0x51,
      0xa8,
      0x4a,
      0x30,
      0xb2,
      0x1a,
      0xa8,
      0xf6,
      0xed,
      0x8b,
      0xa5,
      0x4b,
      0x52
    ] => Some((
      2468,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x97, 0x32, 0xe2, 0x99, 0x74, 0x63, 0x8e, 0x3c, 0xb2, 0x6a, 0xca, 0x30, 0x2a, 0x06, 0x60, 0xb0, 0x67, 0xf8,
            0xba, 0xc6, 0xaf, 0x77, 0x8d, 0xcb, 0x63, 0x7b, 0x6d, 0xd0, 0x49, 0x2f, 0xe2, 0xbc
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
      0xc7,
      0xf1,
      0x5a,
      0x0d,
      0x3f,
      0x98,
      0x8a,
      0x4d,
      0x44,
      0x9d,
      0xd1,
      0xd4,
      0xa6,
      0x47,
      0xc3,
      0xac
    ] => Some((
      2469,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbd, 0x12, 0xc3, 0xb8, 0xca, 0x0b, 0xb6, 0xe9, 0x3a, 0xf2, 0xcc, 0x34, 0xb6, 0xe9, 0x86, 0x7b, 0x7a, 0x86,
            0xf6, 0x7f, 0xdc, 0x06, 0xf6, 0x77, 0x0f, 0x14, 0x28, 0x6a, 0x21, 0x89, 0x26, 0x9b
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
      0x48,
      0x3a,
      0x65,
      0xfb,
      0xa6,
      0x89,
      0x57,
      0xed,
      0xf6,
      0xe5,
      0x46,
      0xfd,
      0xa5,
      0x55,
      0x9f,
      0xd0
    ] => Some((
      2470,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x16, 0x7f, 0xd2, 0x21, 0x2a, 0xc9, 0xe4, 0xaa, 0xf9, 0x04, 0x4d, 0xd3, 0xe8, 0x54, 0x97, 0x95, 0x13, 0x8b,
            0x70, 0x57, 0x80, 0xd7, 0x46, 0x22, 0x12, 0xaa, 0xdd, 0x30, 0x73, 0x9c, 0x0d, 0x93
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
      0x10,
      0xc1,
      0x07,
      0xb3,
      0x54,
      0x30,
      0x21,
      0x3d,
      0xb6,
      0x2a,
      0x0d,
      0x1a,
      0x59,
      0x60,
      0xa4,
      0x6c
    ] => Some((
      2471,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0e, 0x48, 0x82, 0x77, 0x56, 0x34, 0x49, 0x5e, 0x81, 0x78, 0x8c, 0xd7, 0xcc, 0xc3, 0x8a, 0x13, 0x70, 0x7a,
            0x1e, 0xb5, 0x5b, 0x62, 0x7c, 0xa7, 0xce, 0xca, 0x51, 0xcd, 0x7a, 0x42, 0x26, 0xe0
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
      0x53,
      0x90,
      0xce,
      0x80,
      0xf1,
      0xf3,
      0xa5,
      0x83,
      0x15,
      0x26,
      0x80,
      0x2b,
      0x32,
      0x36,
      0x4d,
      0x53
    ] => Some((
      2472,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xec, 0x1a, 0xce, 0xf8, 0x1c, 0xcb, 0x69, 0x56, 0xf0, 0x00, 0x6d, 0x58, 0x43, 0xfd, 0x4d, 0xad, 0xd2, 0x62,
            0x41, 0x44, 0x1b, 0xbf, 0xc6, 0x12, 0xab, 0x52, 0x0c, 0x41, 0x46, 0x5f, 0x10, 0x1b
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
      0xec,
      0xa6,
      0x2b,
      0x3e,
      0x1f,
      0x18,
      0x77,
      0x60,
      0xbc,
      0x12,
      0x4c,
      0x2d,
      0xdb,
      0xfa,
      0x73,
      0x8e
    ] => Some((
      2473,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb3, 0xe8, 0x37, 0x89, 0x85, 0x7e, 0xdf, 0x2f, 0x68, 0x4c, 0xbd, 0x6f, 0xad, 0xa3, 0xda, 0x70, 0xfb, 0xf4,
            0x11, 0x9c, 0x4a, 0xa8, 0xb0, 0xf6, 0x4e, 0xb1, 0x9f, 0x7f, 0xf5, 0xaa, 0x5b, 0x97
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
      0xe4,
      0xb7,
      0xe6,
      0x44,
      0xd1,
      0xaf,
      0x02,
      0x49,
      0x28,
      0x21,
      0x72,
      0xa3,
      0xd5,
      0x7f,
      0x12
    ] => Some((
      2474,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc3, 0x7c, 0x34, 0xae, 0x55, 0x7d, 0x98, 0x90, 0xe9, 0x6a, 0x36, 0x7f, 0xc3, 0x4d, 0x8f, 0x6b, 0x0d, 0x33,
            0xfd, 0x34, 0x1e, 0xd3, 0xd6, 0x1e, 0xec, 0xfe, 0x5a, 0xe9, 0x6d, 0xbd, 0x09, 0xba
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
      0x6e,
      0x3f,
      0x85,
      0x31,
      0x54,
      0xd7,
      0x87,
      0x7e,
      0xfe,
      0x19,
      0x33,
      0xee,
      0x34,
      0x33,
      0xa1,
      0xa6
    ] => Some((
      2475,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3f, 0xe0, 0x84, 0x5d, 0x30, 0xd6, 0x36, 0xb6, 0x1b, 0x01, 0x2f, 0x2b, 0xc1, 0x7e, 0x56, 0x41, 0x8c, 0x31,
            0x96, 0xf9, 0xeb, 0x96, 0x2f, 0x61, 0x49, 0x22, 0x9c, 0x11, 0x74, 0xe9, 0x0a, 0x60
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
      0xcb,
      0x10,
      0xcd,
      0xf9,
      0xe0,
      0x13,
      0x28,
      0xac,
      0xe5,
      0x56,
      0xe5,
      0x54,
      0x80,
      0x49,
      0x5a,
      0x13
    ] => Some((
      2476,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x69, 0x33, 0xb7, 0xe9, 0x28, 0xc8, 0x5c, 0xf2, 0x19, 0xdc, 0xbe, 0x92, 0x16, 0xa5, 0xca, 0xc3, 0x8e, 0x3a,
            0x5b, 0x85, 0x4c, 0x27, 0x14, 0xdf, 0x83, 0x93, 0x50, 0x2a, 0x16, 0x8d, 0x7d, 0x56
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
      0x21,
      0x31,
      0xaf,
      0xc4,
      0xec,
      0x1c,
      0x6c,
      0x7c,
      0x06,
      0xe9,
      0xe6,
      0x8d,
      0xe7,
      0xbd,
      0x69,
      0xeb
    ] => Some((
      2477,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xef, 0x7a, 0x1b, 0x49, 0x0a, 0x22, 0x6c, 0xbb, 0xdb, 0xe9, 0x4d, 0xac, 0x22, 0xd9, 0xe9, 0xd6, 0x38, 0x50,
            0x3a, 0x8e, 0xf5, 0xab, 0x4a, 0x47, 0x1f, 0x6b, 0xa9, 0x7a, 0x2c, 0x53, 0x55, 0x5d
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
      0x84,
      0x97,
      0xb7,
      0xac,
      0x75,
      0x60,
      0x8e,
      0xd2,
      0x32,
      0x6d,
      0x7a,
      0x6e,
      0xc0,
      0x26,
      0xbb,
      0x66
    ] => Some((
      2478,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfa, 0x0b, 0x4c, 0x99, 0x8e, 0xa4, 0xbc, 0x52, 0x62, 0xc4, 0x8e, 0x8e, 0xcd, 0x47, 0x95, 0xb1, 0x69, 0x88,
            0x9c, 0xcd, 0x10, 0x1d, 0xd4, 0x74, 0xac, 0x57, 0x49, 0x59, 0x31, 0x6f, 0x1f, 0x4f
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
      0xee,
      0x1f,
      0x6b,
      0xf5,
      0x82,
      0xba,
      0xd9,
      0x53,
      0xa0,
      0x91,
      0xb7,
      0xd7,
      0x94,
      0xc7,
      0x21,
      0xcd
    ] => Some((
      2479,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd0, 0xec, 0x82, 0x32, 0xeb, 0x54, 0x20, 0xa0, 0xbf, 0x0e, 0x6d, 0x3d, 0xdb, 0xa0, 0x4c, 0xd9, 0xbf, 0x9f,
            0x05, 0x32, 0xba, 0x75, 0x8a, 0x6a, 0x60, 0x9a, 0xe8, 0xfa, 0x17, 0x8f, 0x39, 0xc3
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
      0xa3,
      0xa4,
      0x6e,
      0x28,
      0xac,
      0x26,
      0x53,
      0x4d,
      0x12,
      0xc0,
      0xff,
      0xc6,
      0xdd,
      0x2b,
      0x47,
      0x4b
    ] => Some((
      2480,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3c, 0xde, 0x14, 0xfc, 0x89, 0x81, 0x05, 0xde, 0x0b, 0xdb, 0x6a, 0x9a, 0x8f, 0xd8, 0xba, 0x98, 0x0a, 0x88,
            0x84, 0x66, 0x33, 0xea, 0xa4, 0x21, 0xc8, 0x0d, 0x32, 0x74, 0x57, 0x20, 0xde, 0x15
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
      0x88,
      0x49,
      0x7b,
      0xb4,
      0x46,
      0xe5,
      0xd7,
      0x46,
      0xe5,
      0xc9,
      0x72,
      0xbc,
      0x53,
      0x30,
      0xcd,
      0x51
    ] => Some((
      2481,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x04, 0x14, 0x95, 0x90, 0xf5, 0x0e, 0x14, 0xef, 0x9e, 0x95, 0x55, 0x89, 0xb3, 0x58, 0xb1, 0x36, 0x20, 0xf4,
            0x64, 0xc3, 0xed, 0xbf, 0xd4, 0x44, 0xfd, 0x13, 0x12, 0x67, 0xbd, 0x05, 0x84, 0x5f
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
      0x89,
      0x41,
      0x20,
      0x08,
      0x11,
      0x14,
      0xb4,
      0xd8,
      0xe7,
      0x5e,
      0x35,
      0x99,
      0x8e,
      0xda,
      0xb9,
      0x66
    ] => Some((
      2482,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xeb, 0xfb, 0x7e, 0x9e, 0xe3, 0x33, 0x7a, 0xde, 0x55, 0xe8, 0xee, 0xe8, 0xdd, 0xa6, 0xbb, 0x1f, 0x69, 0xa7,
            0xab, 0xa4, 0x70, 0x39, 0x7b, 0x58, 0xed, 0x09, 0x0a, 0xda, 0xab, 0xd4, 0x0e, 0x14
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
      0x08,
      0x69,
      0x0e,
      0xf7,
      0x7c,
      0xbb,
      0x33,
      0x8b,
      0xd0,
      0xdb,
      0x11,
      0x2d,
      0x29,
      0x96,
      0x3f
    ] => Some((
      2483,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6c, 0x8c, 0x0e, 0x2b, 0x5a, 0x80, 0xc2, 0x04, 0x66, 0xe7, 0x22, 0x1c, 0x4a, 0xb4, 0x5e, 0x90, 0x3a, 0x77,
            0x64, 0x67, 0x70, 0xd2, 0xe8, 0x1d, 0x4c, 0x1a, 0x57, 0x55, 0x09, 0xa5, 0xb2, 0xd4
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
      0x0d,
      0xfc,
      0x3d,
      0x61,
      0x2a,
      0xf5,
      0x1c,
      0x58,
      0xf3,
      0x29,
      0x28,
      0x83,
      0x3d,
      0x30,
      0x58,
      0xc7
    ] => Some((
      2484,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x95, 0x81, 0xa8, 0x12, 0x72, 0x2a, 0x25, 0xab, 0xfd, 0x0d, 0x2d, 0xfa, 0x8c, 0x30, 0x34, 0xa1, 0x7c, 0x84,
            0x24, 0x4a, 0xdb, 0xa9, 0x6f, 0x8a, 0x60, 0x00, 0xe4, 0x2f, 0x9a, 0xb6, 0x9b, 0x94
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
      0x2b,
      0xf6,
      0x6e,
      0x19,
      0x04,
      0x88,
      0xdc,
      0xc9,
      0x6a,
      0xc7,
      0xea,
      0x47,
      0x65,
      0x02,
      0x93,
      0x72
    ] => Some((
      2485,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3e, 0x2e, 0x5b, 0x13, 0x1c, 0xbd, 0x0b, 0x7c, 0xf9, 0x50, 0xdb, 0x94, 0xc6, 0x9f, 0xab, 0xfe, 0x74, 0x37,
            0xc7, 0x1e, 0x27, 0x89, 0xba, 0x1b, 0x31, 0xf3, 0xdf, 0x60, 0xf8, 0x6b, 0xec, 0x00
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
      0xe7,
      0x40,
      0xe8,
      0x68,
      0x88,
      0x80,
      0x77,
      0xf5,
      0xeb,
      0x45,
      0x09,
      0x42,
      0xa5,
      0xb7,
      0xa3,
      0xd8
    ] => Some((
      2486,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6f, 0x6c, 0xbe, 0xc4, 0xff, 0x3d, 0x1b, 0x83, 0xbc, 0x4c, 0x03, 0x45, 0x5b, 0x47, 0x90, 0x7f, 0xf3, 0xbc,
            0xfd, 0x89, 0x9e, 0x3c, 0x9d, 0xdd, 0x03, 0x05, 0x41, 0x08, 0x08, 0xeb, 0xd3, 0x95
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
      0xa9,
      0x3a,
      0xc4,
      0x5f,
      0xc5,
      0xd3,
      0xd4,
      0x58,
      0x0c,
      0x50,
      0x2d,
      0x54,
      0x07,
      0xb1,
      0xd2,
      0x28
    ] => Some((
      2487,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc7, 0x60, 0x0a, 0x1a, 0xfe, 0xfb, 0xc5, 0x99, 0x57, 0x51, 0x49, 0xda, 0xd0, 0x56, 0x89, 0xe0, 0x84, 0x58,
            0xf0, 0x9f, 0xda, 0x53, 0xe8, 0xc9, 0x0d, 0x90, 0x86, 0x90, 0x51, 0xfe, 0xd8, 0x78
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
      0x49,
      0xd7,
      0x0e,
      0x6b,
      0xd1,
      0x1f,
      0xb7,
      0xeb,
      0x59,
      0xbf,
      0x1b,
      0x8e,
      0x59,
      0x31,
      0x17,
      0x69
    ] => Some((
      2488,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x82, 0xe5, 0x9d, 0x50, 0x49, 0xd3, 0xca, 0x71, 0xc3, 0x9a, 0xd7, 0x64, 0x06, 0x70, 0x51, 0x3e, 0x4d, 0x63,
            0x66, 0xd2, 0xeb, 0xc6, 0x6d, 0xa3, 0x77, 0xb1, 0x95, 0x25, 0xb1, 0xf5, 0xb1, 0x1d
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
      0xf9,
      0x98,
      0xef,
      0x0d,
      0xb1,
      0xfa,
      0xe2,
      0x34,
      0x1d,
      0xa7,
      0x48,
      0x01,
      0x47,
      0x2c,
      0xd6,
      0x31
    ] => Some((
      2489,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x24, 0x2f, 0xa6, 0xd6, 0xf9, 0x21, 0x31, 0x97, 0x8f, 0x4e, 0x39, 0x81, 0xac, 0x78, 0x4a, 0x28, 0x07, 0x9c,
            0x13, 0xe9, 0x48, 0x91, 0xc5, 0xd0, 0xbd, 0x0c, 0xff, 0x64, 0x16, 0x82, 0x92, 0x98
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
      0x3f,
      0x7c,
      0xae,
      0x99,
      0x21,
      0xc0,
      0x53,
      0x70,
      0x95,
      0x8a,
      0xce,
      0xaf,
      0x04,
      0xfd,
      0xd0
    ] => Some((
      2490,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x06, 0x55, 0x50, 0x61, 0xfb, 0x3f, 0x38, 0x7b, 0x98, 0x8a, 0x96, 0x2e, 0xa7, 0x48, 0xf8, 0xa0, 0x42, 0x71,
            0x6e, 0x3b, 0x4f, 0x02, 0x96, 0x2b, 0xba, 0xbc, 0xd2, 0x7c, 0xda, 0xd0, 0x6a, 0x4b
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
      0x22,
      0x42,
      0x59,
      0xb6,
      0x03,
      0xab,
      0x53,
      0x5d,
      0x6e,
      0x9c,
      0xf3,
      0xd1,
      0x0b,
      0xa9,
      0x74,
      0x39
    ] => Some((
      2491,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x38, 0xc5, 0x3e, 0x56, 0x31, 0xe2, 0xe6, 0x48, 0xad, 0x9d, 0x29, 0xff, 0x80, 0x7b, 0x08, 0x7a, 0xf6, 0x9f,
            0x98, 0xcb, 0xea, 0x47, 0xa1, 0x85, 0x64, 0xf6, 0x99, 0xa3, 0x4b, 0x2b, 0x17, 0x7c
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
      0xf3,
      0xea,
      0x00,
      0x27,
      0x21,
      0x8c,
      0x43,
      0x57,
      0xef,
      0x76,
      0xb8,
      0x95,
      0x17,
      0xe0,
      0xb4,
      0xaf
    ] => Some((
      2492,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfa, 0x97, 0x34, 0x78, 0xc0, 0x37, 0xd5, 0x9d, 0xb0, 0x69, 0x32, 0x58, 0x73, 0x8b, 0xef, 0xe6, 0x0d, 0xd7,
            0x25, 0x29, 0x76, 0x5a, 0xd6, 0xbe, 0x49, 0x89, 0xc5, 0x91, 0x01, 0xa7, 0x1d, 0x29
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
      0x26,
      0xf7,
      0x33,
      0xa5,
      0x74,
      0x1a,
      0x45,
      0x14,
      0x91,
      0x58,
      0x8e,
      0x03,
      0x31,
      0x1c,
      0xf0,
      0x5d
    ] => Some((
      2493,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa6, 0x4f, 0xa8, 0x06, 0x0c, 0x23, 0xeb, 0x85, 0xed, 0xd5, 0xd3, 0xab, 0xbb, 0xd5, 0x55, 0x16, 0x8d, 0x6e,
            0x3d, 0x95, 0x37, 0x1a, 0x8d, 0x1d, 0x2a, 0x16, 0xbf, 0x95, 0xb7, 0xb6, 0xeb, 0xf7
          ]
        },
        argument_count: 0,
        result_kind: 3,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x3f,
      0xe2,
      0x74,
      0x03,
      0x2e,
      0x4b,
      0x28,
      0xd3,
      0xdd,
      0x10,
      0xc5,
      0xe0,
      0xa6,
      0xb3,
      0xb0,
      0xe2
    ] => Some((
      2494,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x02, 0x43, 0xf3, 0x0c, 0x6f, 0x77, 0xb4, 0x86, 0xdc, 0xc3, 0x29, 0x8b, 0xc0, 0x99, 0x44, 0xce, 0xe7, 0x5d,
            0x9b, 0x51, 0xbc, 0xe7, 0x06, 0xa4, 0x84, 0x12, 0xf6, 0x7b, 0xa2, 0x3c, 0xcf, 0x8d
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
      0x0e,
      0xb7,
      0x19,
      0xb2,
      0xe5,
      0x0d,
      0xac,
      0x9a,
      0x73,
      0xa9,
      0x22,
      0x2d,
      0x49,
      0x0c,
      0xab,
      0x16
    ] => Some((
      2495,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x86, 0x2b, 0xbd, 0xc3, 0x80, 0x49, 0xa5, 0xf7, 0x46, 0x29, 0xb4, 0x4c, 0xaf, 0x01, 0xff, 0x51, 0xf3, 0x14,
            0x14, 0x70, 0xa3, 0x5c, 0xe8, 0x7b, 0x78, 0xad, 0x6c, 0x45, 0x7d, 0xb3, 0xf2, 0xf2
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
    2464 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_component_gauge_bar_3f004a2c61(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2465 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_component_guild_leve_card_dba1f7de71(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2466 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_component_hold_button_323382b4f7(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2467 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_component_icon_text_80746a4ca2(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2468 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_component_icon_4dd80251a8(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2469 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_component_journal_canvas_c7f15a0d3f(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2470 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_component_list_item_renderer_483a65fba6(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2471 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_component_list_10c107b354(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2472 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_component_map_5390ce80f1(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2473 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_component_multipurpose_eca62b3e1f(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2474 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_component_node_24e4b7e644(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2475 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_component_numeric_input_6e3f853154(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2476 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_component_portrait_cb10cdf9e0(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2477 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_component_preview_2131afc4ec(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2478 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_component_radio_button_8497b7ac75(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2479 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_component_scroll_bar_ee1f6bf582(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2480 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_component_slider_a3a46e28ac(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2481 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_component_tab_88497bb446(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2482 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_component_text_input_8941200811(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2483 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_component_text_nine_grid_7a08690ef7(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2484 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_component_tree_list_0dfc3d612a(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2485 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_component_window_2bf66e1904(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2486 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_counter_node_e740e86888(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2487 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_image_node_a93ac45fc5(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2488 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_nine_grid_node_49d70e6bd1(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2489 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_text_node_f998ef0db1(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2490 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_base_node_id_693f7cae99(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    2491 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_bounds_224259b603(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::math::Bounds
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2492 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_component_f3ea002721(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2493 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_height_26f733a574(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    2494 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_position_float_3fe274032e(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context,
        (check(args, 0, 11, 8)?) as *mut f32,
        (check(args, 1, 11, 8)?) as *mut f32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2495 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_position_short_0eb719b2e5(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context,
        (check(args, 0, 11, 8)?) as *mut i16,
        (check(args, 1, 11, 8)?) as *mut i16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
