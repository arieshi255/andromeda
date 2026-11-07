use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xf9,
      0x8d,
      0x57,
      0x60,
      0xb2,
      0xa5,
      0xe1,
      0x56,
      0x7c,
      0xc4,
      0x5e,
      0xe8,
      0x66,
      0x89,
      0x91,
      0x6a
    ] => Some((
      2496,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xce, 0xb6, 0x08, 0x50, 0x27, 0xd0, 0x86, 0x58, 0xc5, 0x2f, 0xfd, 0x8b, 0x3d, 0xc6, 0x9c, 0x00, 0x66, 0x22,
            0xc6, 0xe5, 0x47, 0x95, 0x04, 0xa6, 0x97, 0xfb, 0x61, 0xb3, 0xb5, 0xe8, 0x6c, 0x28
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
      0x30,
      0xa3,
      0x27,
      0xb2,
      0x85,
      0x3a,
      0xb6,
      0x4c,
      0x44,
      0x08,
      0x61,
      0x18,
      0x38,
      0x9e,
      0x83,
      0x2e
    ] => Some((
      2497,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x64, 0x20, 0x09, 0x46, 0xf2, 0x41, 0xe0, 0x35, 0xd9, 0xc1, 0x23, 0xf8, 0x2d, 0xe9, 0xc9, 0xda, 0x06, 0x37,
            0x00, 0x6a, 0xd2, 0x42, 0xd3, 0xe8, 0xcc, 0xa5, 0x36, 0x7f, 0x91, 0x25, 0x92, 0xee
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
      0xa5,
      0xec,
      0x45,
      0x11,
      0x80,
      0xfa,
      0x43,
      0x8b,
      0x12,
      0xc5,
      0x0c,
      0xf4,
      0xd4,
      0x90,
      0x73,
      0x3d
    ] => Some((
      2498,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb7, 0x10, 0x03, 0xf6, 0xb1, 0xc1, 0xff, 0x55, 0x49, 0x64, 0x34, 0xe8, 0x83, 0x40, 0x70, 0xe3, 0xb4, 0xed,
            0x79, 0xc0, 0x6b, 0x00, 0x66, 0xb1, 0xe2, 0xbf, 0xf0, 0x96, 0x0b, 0x9a, 0x9e, 0x08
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
      0x0e,
      0xf6,
      0x65,
      0x37,
      0x30,
      0x60,
      0x8a,
      0xf0,
      0xde,
      0x72,
      0x49,
      0x55,
      0x83,
      0xb1,
      0x5e,
      0xa3
    ] => Some((
      2499,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x87, 0x6d, 0x46, 0xb2, 0x39, 0x23, 0x9e, 0xaa, 0x39, 0xa5, 0xe5, 0x87, 0x17, 0xa6, 0x1a, 0xe9, 0x3c, 0x71,
            0x3f, 0x24, 0x5b, 0x8c, 0x89, 0x97, 0xd7, 0xe2, 0x53, 0xfc, 0x2f, 0xad, 0x37, 0xe9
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
      0x95,
      0x7b,
      0xb4,
      0x21,
      0x5a,
      0x40,
      0x0d,
      0x67,
      0xc4,
      0x32,
      0xa1,
      0x5c,
      0xa5,
      0x27,
      0x29,
      0x0a
    ] => Some((
      2500,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe8, 0xeb, 0x53, 0xfd, 0x36, 0xaf, 0xff, 0x27, 0x4b, 0x01, 0xf1, 0xab, 0x17, 0x11, 0xf3, 0xef, 0x80, 0x29,
            0x07, 0xb4, 0x3c, 0xde, 0x0f, 0x3a, 0x7b, 0x90, 0xe7, 0xc0, 0x16, 0x26, 0x45, 0x1e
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
      0x5a,
      0xb5,
      0x35,
      0xe0,
      0x30,
      0xab,
      0x23,
      0x0f,
      0xf6,
      0xfe,
      0x12,
      0x0d,
      0x80,
      0x69,
      0x5b,
      0x55
    ] => Some((
      2501,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7e, 0x72, 0x10, 0xaf, 0xf4, 0x90, 0xd9, 0xa5, 0xb3, 0x7c, 0x7f, 0xb4, 0x39, 0x1d, 0x43, 0xc3, 0x4d, 0x24,
            0xda, 0xca, 0xa9, 0xa8, 0x8a, 0xb3, 0x8e, 0x24, 0xd9, 0x28, 0xa7, 0x5f, 0x2e, 0x36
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
      0x53,
      0x5a,
      0x6c,
      0x8b,
      0x6e,
      0x43,
      0xef,
      0xf3,
      0x1b,
      0x02,
      0xe3,
      0x99,
      0xd8,
      0xd1,
      0x24,
      0xc9
    ] => Some((
      2502,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe8, 0x53, 0x6a, 0x62, 0xfa, 0xac, 0x16, 0x09, 0x98, 0x7c, 0xb8, 0x60, 0x5d, 0x31, 0xf7, 0xbb, 0xb5, 0xcd,
            0x73, 0x5e, 0xfd, 0x6c, 0xdf, 0x80, 0xdc, 0x4c, 0x4c, 0x09, 0x10, 0xe8, 0x8b, 0xdb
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
      0x37,
      0xfd,
      0x78,
      0xd9,
      0x3e,
      0xee,
      0x40,
      0x68,
      0x3b,
      0x96,
      0x7d,
      0x9c,
      0x13,
      0x66,
      0x89,
      0x7b
    ] => Some((
      2503,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbe, 0x5a, 0x35, 0x73, 0xb3, 0x79, 0x04, 0xd5, 0xdf, 0x0e, 0xbe, 0x72, 0xad, 0xd2, 0x9a, 0xe8, 0xb5, 0xe2,
            0xfe, 0x7c, 0xaf, 0xa9, 0x9f, 0xb8, 0xfe, 0x50, 0xb4, 0x13, 0x06, 0x3f, 0x02, 0xb8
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
      0x97,
      0x49,
      0x18,
      0x7d,
      0x96,
      0xfb,
      0x6d,
      0xf5,
      0x5b,
      0x92,
      0x0b,
      0x21,
      0x9a,
      0xcf,
      0x69,
      0x69
    ] => Some((
      2504,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbe, 0xb8, 0x30, 0x63, 0xa3, 0xf0, 0xab, 0x2a, 0x7c, 0xef, 0xe0, 0xb7, 0xf0, 0x8d, 0xcd, 0xb9, 0xc9, 0x5b,
            0xb7, 0x7b, 0x21, 0x92, 0xa8, 0x51, 0x2f, 0xf3, 0xea, 0x50, 0x61, 0x34, 0x50, 0xeb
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
      0xd4,
      0xe6,
      0xe6,
      0x60,
      0x70,
      0x52,
      0xef,
      0xe2,
      0xe8,
      0xbc,
      0x20,
      0xcb,
      0x5a,
      0x8d,
      0x0d,
      0x96
    ] => Some((
      2505,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xeb, 0x12, 0x64, 0x8b, 0x5f, 0x36, 0x29, 0xb9, 0x92, 0xc2, 0xcb, 0xc0, 0x75, 0x67, 0x47, 0xc0, 0x7d, 0xae,
            0xee, 0x4b, 0xb2, 0x0a, 0x5e, 0x0c, 0xb3, 0x26, 0x2e, 0x87, 0xea, 0xbd, 0xd7, 0x57
          ]
        },
        argument_count: 0,
        result_kind: 4,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x0e,
      0x61,
      0x1e,
      0xe2,
      0x2d,
      0x7e,
      0x17,
      0xe4,
      0x6b,
      0x2d,
      0xfb,
      0x66,
      0x48,
      0xa4,
      0x44,
      0xa3
    ] => Some((
      2506,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6f, 0x25, 0x16, 0x53, 0xfc, 0x6c, 0x4f, 0x2c, 0x87, 0x57, 0xad, 0xdc, 0x23, 0x61, 0xea, 0x0a, 0x62, 0x12,
            0x35, 0xbf, 0x6d, 0x52, 0xb3, 0x26, 0x00, 0x0d, 0x7c, 0x58, 0x2f, 0x3c, 0xbf, 0x22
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
      0x6a,
      0x02,
      0x71,
      0x9f,
      0xfa,
      0x23,
      0xdb,
      0x78,
      0x20,
      0xf6,
      0xe2,
      0x7f,
      0x2b,
      0xd3,
      0xbc,
      0x0e
    ] => Some((
      2507,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x08, 0x02, 0xf0, 0xd2, 0x6e, 0x15, 0x18, 0x20, 0xbb, 0xdc, 0xe6, 0x8e, 0x2e, 0xd5, 0xd3, 0xef, 0x78, 0xb0,
            0xdd, 0x74, 0x1a, 0xbd, 0x3c, 0x1f, 0x6c, 0xe9, 0x90, 0xb2, 0x44, 0x35, 0xf1, 0xc7
          ]
        },
        argument_count: 0,
        result_kind: 4,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x6d,
      0xa0,
      0xc3,
      0x10,
      0xed,
      0xaa,
      0x62,
      0xd0,
      0x46,
      0x17,
      0xec,
      0x6b,
      0x46,
      0xb8,
      0xc3,
      0xbb
    ] => Some((
      2508,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x78, 0x68, 0x0f, 0xbc, 0x43, 0xdb, 0x23, 0xab, 0xac, 0x5e, 0xd5, 0x74, 0xae, 0x49, 0xb0, 0x80, 0xa8, 0x37,
            0xa4, 0x9a, 0x8a, 0x4c, 0x4c, 0x6d, 0xb9, 0xd2, 0x87, 0x53, 0x88, 0x2f, 0xf0, 0x4f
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
      0x0a,
      0xff,
      0xf6,
      0x85,
      0x43,
      0x0a,
      0xfe,
      0xd5,
      0x3e,
      0xca,
      0x8a,
      0xc5,
      0x22,
      0x4f,
      0xbe,
      0x0c
    ] => Some((
      2509,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x97, 0x20, 0x84, 0x98, 0x74, 0x31, 0x71, 0x25, 0xfd, 0x41, 0x48, 0xff, 0x50, 0x5a, 0x4a, 0x7f, 0xd6, 0x0a,
            0x96, 0x2d, 0x29, 0x84, 0x9e, 0x99, 0xaa, 0xde, 0x13, 0xb0, 0x67, 0xce, 0x80, 0x86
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
      0x6e,
      0x29,
      0xdc,
      0x38,
      0xac,
      0x6a,
      0x96,
      0xcd,
      0x8e,
      0xfe,
      0xcc,
      0x97,
      0xde,
      0xcb,
      0x2e,
      0x74
    ] => Some((
      2510,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x02, 0xfe, 0xae, 0x4d, 0x09, 0x6e, 0x44, 0xa5, 0xed, 0x60, 0xe7, 0x7a, 0xc3, 0x97, 0x88, 0x20, 0x5d, 0xe0,
            0x1f, 0x10, 0x3a, 0x38, 0xe8, 0x61, 0xf1, 0xc2, 0x18, 0x18, 0xa0, 0x4f, 0xf8, 0xc2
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
      0x9d,
      0xb3,
      0x80,
      0x4f,
      0xc2,
      0x51,
      0x6e,
      0x32,
      0x80,
      0x1c,
      0x27,
      0x2a,
      0x58,
      0xb2,
      0xd8,
      0x80
    ] => Some((
      2511,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x99, 0xdf, 0xd9, 0xdc, 0x15, 0x67, 0x01, 0x9b, 0x87, 0xae, 0x04, 0x72, 0x13, 0xdf, 0x4c, 0x02, 0xf1, 0xa6,
            0x76, 0x5b, 0xb2, 0x2f, 0x18, 0xa6, 0x05, 0x5f, 0x29, 0xd6, 0xb2, 0x9e, 0x79, 0x6d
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
      0x28,
      0x88,
      0xba,
      0x81,
      0x90,
      0x0b,
      0x20,
      0x16,
      0xc3,
      0x67,
      0xfa,
      0x03,
      0xd1,
      0x7b,
      0x47,
      0x37
    ] => Some((
      2512,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x57, 0x20, 0x45, 0x1b, 0x45, 0x1a, 0x6a, 0xaf, 0x55, 0x7b, 0xa7, 0xaf, 0x47, 0xa3, 0xd9, 0xac, 0x4a, 0xd8,
            0x57, 0x78, 0xa6, 0x11, 0x71, 0xe5, 0x70, 0xcd, 0x60, 0x66, 0xb6, 0x27, 0xd8, 0x38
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
      0x78,
      0x4a,
      0x1c,
      0x28,
      0xe4,
      0xa6,
      0xc1,
      0x1a,
      0x47,
      0x90,
      0x93,
      0x4f,
      0x1d,
      0x5d,
      0x06,
      0x05
    ] => Some((
      2513,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf8, 0x10, 0x02, 0x24, 0x9d, 0xd0, 0x83, 0x62, 0xf9, 0x10, 0xda, 0x56, 0x4f, 0xfb, 0xff, 0xf0, 0x49, 0x91,
            0x4e, 0xaa, 0x7e, 0xf2, 0xd2, 0xcb, 0x1f, 0xdc, 0x86, 0xdf, 0x7f, 0x2b, 0xce, 0x9a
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
      0xf9,
      0x75,
      0x59,
      0x56,
      0xb3,
      0x8c,
      0x61,
      0x91,
      0x86,
      0x21,
      0x3f,
      0x93,
      0x5d,
      0x31,
      0x62,
      0xd0
    ] => Some((
      2514,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdd, 0x90, 0x52, 0xa4, 0x63, 0xa4, 0x34, 0x6c, 0x00, 0x4d, 0xe1, 0xa8, 0x9f, 0xf7, 0xc1, 0xe5, 0xad, 0xfa,
            0x15, 0x65, 0x4a, 0xed, 0x2f, 0xa6, 0x90, 0xb7, 0x6f, 0x72, 0x04, 0x36, 0x15, 0x6a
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
      0xe0,
      0x36,
      0x80,
      0xfa,
      0xac,
      0x05,
      0x8e,
      0x04,
      0xf6,
      0xd4,
      0xe9,
      0x52,
      0x14,
      0xb7,
      0x5e,
      0x2a
    ] => Some((
      2515,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x19, 0x29, 0x1b, 0xd7, 0x06, 0x62, 0xd3, 0x93, 0xd8, 0x6d, 0xd0, 0x2a, 0x0a, 0x26, 0x6c, 0x5e, 0x94, 0x75,
            0x50, 0x22, 0x4a, 0x57, 0x0d, 0x1a, 0x4e, 0xea, 0x7e, 0x59, 0xdd, 0xfe, 0xd7, 0x78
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
      0xe6,
      0x75,
      0xe4,
      0x90,
      0x92,
      0xd0,
      0x8b,
      0xde,
      0xd0,
      0x9e,
      0xf4,
      0x88,
      0x77,
      0x05,
      0xb5,
      0xc9
    ] => Some((
      2516,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x85, 0xdb, 0x0b, 0x51, 0x51, 0xdb, 0xd5, 0xaf, 0xa4, 0x04, 0x41, 0x17, 0xb0, 0x62, 0xd1, 0x42, 0xf8, 0xba,
            0x09, 0xc3, 0x23, 0xaf, 0x41, 0x9d, 0xdb, 0x5b, 0xcf, 0xc9, 0xd5, 0x81, 0xee, 0x53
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
      0xf3,
      0xf7,
      0xa6,
      0xa4,
      0x32,
      0x07,
      0x8a,
      0xa2,
      0x9b,
      0x12,
      0xc7,
      0x28,
      0xc2,
      0x69,
      0x76,
      0x84
    ] => Some((
      2517,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa9, 0x8f, 0x67, 0x11, 0x0c, 0xcd, 0xad, 0x8a, 0xd4, 0xcf, 0x45, 0x06, 0xe1, 0x3e, 0xe4, 0x40, 0x61, 0x4c,
            0xc5, 0x7a, 0x54, 0x9f, 0xb8, 0x96, 0x13, 0x93, 0xb2, 0x2b, 0xd3, 0x9b, 0x11, 0x5a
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
      0xc4,
      0xb7,
      0x7d,
      0xea,
      0x65,
      0xc5,
      0x74,
      0xf3,
      0xc8,
      0xf0,
      0x7c,
      0xb7,
      0xea,
      0x43,
      0x52,
      0x3c
    ] => Some((
      2518,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x67, 0xda, 0xd1, 0xe1, 0x02, 0x27, 0x52, 0x42, 0xd4, 0x45, 0x06, 0x5e, 0x71, 0x2e, 0x92, 0x4b, 0xe9, 0x43,
            0xfe, 0xc9, 0x80, 0xad, 0xbc, 0x63, 0x43, 0x13, 0xb9, 0x1e, 0xf4, 0xa8, 0x41, 0x1e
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
      0x65,
      0x19,
      0xc1,
      0x00,
      0x42,
      0x6f,
      0x8c,
      0xe3,
      0x41,
      0x85,
      0x3c,
      0x45,
      0xe3,
      0xfd,
      0x63
    ] => Some((
      2519,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x34, 0x41, 0xcc, 0xe6, 0x47, 0xed, 0x0d, 0x12, 0x72, 0xdd, 0x95, 0xb9, 0x4c, 0xc5, 0x1a, 0x41, 0x68, 0x88,
            0xb7, 0x96, 0xba, 0x05, 0xdc, 0x06, 0xf7, 0xe2, 0x0e, 0x3f, 0x1d, 0x5f, 0xfb, 0xde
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
      0xbb,
      0x63,
      0x2a,
      0xe2,
      0xde,
      0x24,
      0xde,
      0x0d,
      0x4b,
      0x32,
      0x40,
      0x8a,
      0x12,
      0x29,
      0xa9
    ] => Some((
      2520,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x98, 0xcb, 0x9f, 0xb8, 0x11, 0x49, 0xae, 0xa6, 0x5b, 0x70, 0x45, 0x2f, 0xf9, 0x64, 0x77, 0x8f, 0x81, 0x03,
            0x19, 0xa8, 0xe2, 0x11, 0x0f, 0x91, 0x6c, 0xdb, 0xe3, 0x10, 0x45, 0x10, 0x53, 0xec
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
      0x46,
      0x77,
      0x21,
      0x8e,
      0xae,
      0xbf,
      0x3e,
      0x35,
      0x4b,
      0xb0,
      0x3e,
      0xa0,
      0x4a,
      0x6b,
      0xdb,
      0x77
    ] => Some((
      2521,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x17, 0xa7, 0x7f, 0x96, 0x30, 0x8f, 0x9e, 0x12, 0x82, 0x8e, 0x95, 0x6c, 0x8e, 0x1d, 0x63, 0x78, 0x6f, 0xb3,
            0x83, 0xf2, 0xc9, 0xbe, 0xba, 0x59, 0x39, 0x86, 0x09, 0x5a, 0xee, 0x16, 0x2c, 0x4f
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
      0x96,
      0xbb,
      0x86,
      0x53,
      0x96,
      0xe1,
      0xe1,
      0x23,
      0x45,
      0x22,
      0x65,
      0xb3,
      0x72,
      0x24,
      0xfe,
      0x8d
    ] => Some((
      2522,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x90, 0xe2, 0xd3, 0x66, 0xc5, 0x28, 0x6a, 0xe1, 0x26, 0x49, 0x53, 0xd5, 0x8a, 0xd5, 0xea, 0x79, 0x01, 0xa8,
            0xc9, 0x1f, 0xcb, 0xe6, 0x3b, 0x12, 0x55, 0x5d, 0x58, 0xf6, 0xc8, 0xa4, 0xa8, 0x9b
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
      0x48,
      0xce,
      0x18,
      0xb9,
      0xa6,
      0x41,
      0xe5,
      0xd4,
      0x98,
      0x60,
      0x3b,
      0xe7,
      0x97,
      0x85,
      0xb2,
      0x6a
    ] => Some((
      2523,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x18, 0x80, 0x5f, 0x86, 0x7a, 0xdb, 0x95, 0x17, 0x87, 0xf8, 0xed, 0x89, 0x5e, 0xbd, 0xcd, 0x01, 0xf9, 0x8f,
            0x30, 0x16, 0x0a, 0x20, 0xf8, 0x04, 0x9b, 0xd8, 0x73, 0x72, 0xe4, 0xec, 0xd7, 0x59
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
      0x26,
      0x3d,
      0xe8,
      0x4f,
      0x77,
      0xe3,
      0x75,
      0x40,
      0xfe,
      0x6c,
      0x87,
      0xe2,
      0xf9,
      0xb1,
      0xf7,
      0x0f
    ] => Some((
      2524,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdc, 0xf9, 0x7a, 0x91, 0xb7, 0xeb, 0x60, 0x68, 0xae, 0x30, 0xce, 0xd6, 0xae, 0x52, 0x97, 0x55, 0x22, 0x00,
            0x0f, 0x00, 0x06, 0xef, 0x64, 0x63, 0xe6, 0x40, 0xe2, 0x3a, 0xaf, 0xd7, 0xb2, 0x93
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
      0x0c,
      0x52,
      0xf8,
      0x78,
      0xc6,
      0xc9,
      0x82,
      0x87,
      0x1b,
      0x85,
      0xdd,
      0x05,
      0x9b,
      0x15,
      0x7c,
      0xdd
    ] => Some((
      2525,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xeb, 0xdd, 0xe0, 0x3d, 0x85, 0x8e, 0x8d, 0xa6, 0x0f, 0xeb, 0x62, 0x77, 0x19, 0xe1, 0x9d, 0x86, 0x3a, 0x2c,
            0x3d, 0xdc, 0xe4, 0x78, 0xcd, 0x42, 0xae, 0x92, 0x43, 0xe0, 0xbe, 0x85, 0x17, 0x29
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
      0x95,
      0xcd,
      0x24,
      0x71,
      0x0c,
      0x8e,
      0xd3,
      0x5b,
      0x92,
      0x67,
      0x39,
      0x93,
      0xbd,
      0xdd,
      0x58,
      0xe8
    ] => Some((
      2526,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x23, 0xcb, 0xa6, 0xa5, 0x5d, 0xec, 0x94, 0x80, 0xe3, 0x72, 0x86, 0x64, 0x8b, 0x04, 0xee, 0x5e, 0x8e, 0xa3,
            0xd0, 0x4a, 0x77, 0xeb, 0xa2, 0x2c, 0x31, 0x6a, 0x9d, 0xf7, 0x1c, 0xd0, 0xdc, 0xf5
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
      0xdf,
      0x65,
      0xa5,
      0xfe,
      0x28,
      0x50,
      0x3e,
      0x11,
      0x3b,
      0xd7,
      0x94,
      0xce,
      0x01,
      0x69,
      0xae,
      0x3a
    ] => Some((
      2527,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb7, 0xe2, 0x32, 0xdf, 0x19, 0x4b, 0x20, 0x53, 0xae, 0xd6, 0x18, 0xb3, 0x92, 0x28, 0xdc, 0x57, 0x32, 0xec,
            0x41, 0xa9, 0x03, 0xfc, 0x29, 0xde, 0x39, 0xcb, 0x84, 0xd0, 0x19, 0x32, 0xa5, 0x70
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
    2496 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_priority_f98d5760b2(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    2497 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_rotation_degrees_30a327b285(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    2498 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_rotation_a5ec451180(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    2499 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_scale_0ef6653730(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context,
        (check(args, 0, 11, 8)?) as *mut f32,
        (check(args, 1, 11, 8)?) as *mut f32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2500 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_scale_x_957bb4215a(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    2501 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_scale_y_5ab535e030(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    2502 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_timeline_label_535a6c8b6e(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    2503 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_width_37fd78d93e(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    2504 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_x_float_9749187d96(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    2505 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_x_short_d4e6e66070(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(4, result as u64))
      .map_err(status)
    }
    2506 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_y_float_0e611ee22d(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    2507 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_y_short_6a02719ffa(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(4, result as u64))
      .map_err(status)
    }
    2508 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::is_animated_6da0c310ed(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2509 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::is_duplicated_node_0afff68543(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2510 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::is_visible_6e29dc38ac(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2511 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::remove_all_events_from_listener_9db3804fc2(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkEventListener
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2512 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::set_alpha_2888ba8190(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2513 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::set_height_784a1c28e4(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2514 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::set_origin_f9755956b3(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32),
        f32::from_bits((check(args, 1, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2515 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::set_position_float_e03680faac(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32),
        f32::from_bits((check(args, 1, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2516 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::set_position_short_e675e49092(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context,
        (check(args, 0, 4, 16)?) as i16,
        (check(args, 1, 4, 16)?) as i16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2517 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::set_priority_f3f7a6a432(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2518 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::set_rotation_c4b77dea65(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2519 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::set_rotation_degrees_2a6519c100(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2520 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::set_scale_b4bb632ae2(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32),
        f32::from_bits((check(args, 1, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2521 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::set_scale_x_4677218eae(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2522 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::set_scale_y_96bb865396(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2523 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::set_use_depth_based_priority_48ce18b9a6(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2524 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::set_width_263de84f77(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2525 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::set_x_float_0c52f878c6(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2526 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::set_x_short_95cd24710c(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context,
        (check(args, 0, 4, 16)?) as i16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2527 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::set_y_float_df65a5fe28(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
