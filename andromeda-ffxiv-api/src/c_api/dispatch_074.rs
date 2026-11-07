use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x98,
      0x49,
      0x19,
      0x2b,
      0x74,
      0x59,
      0xba,
      0xd0,
      0xf1,
      0x50,
      0xb5,
      0xbd,
      0x67,
      0x0d,
      0xa8,
      0x63
    ] => Some((
      2368,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xaa, 0xe4, 0x7b, 0x6e, 0x08, 0xb9, 0xd3, 0x2f, 0xde, 0xf8, 0xe6, 0xff, 0x02, 0xc8, 0x0a, 0x10, 0x8e, 0x77,
            0xaa, 0xa7, 0xa4, 0xf7, 0xe7, 0x09, 0x1c, 0xf4, 0x02, 0xc0, 0x0d, 0x18, 0xc9, 0x82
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
      0xb8,
      0x63,
      0xbb,
      0xf2,
      0xce,
      0x35,
      0x54,
      0x79,
      0x45,
      0x28,
      0x29,
      0xc0,
      0x68,
      0xcf,
      0xa9,
      0x1a
    ] => Some((
      2369,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9d, 0x2b, 0x28, 0xf4, 0xc5, 0x16, 0x65, 0x80, 0xeb, 0xb4, 0xb4, 0x5f, 0x13, 0x2f, 0x08, 0x90, 0x14, 0xf9,
            0xec, 0x0d, 0xb6, 0x8e, 0x84, 0xe9, 0xe7, 0xef, 0x93, 0xa8, 0x10, 0x59, 0x29, 0x36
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
      0xe3,
      0xee,
      0xeb,
      0x09,
      0x80,
      0x7e,
      0x31,
      0x6a,
      0xb8,
      0x8e,
      0x4e,
      0xe6,
      0x4b,
      0x12,
      0x2d,
      0xa2
    ] => Some((
      2370,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa8, 0xd3, 0x7f, 0x1a, 0xae, 0x02, 0x72, 0x8a, 0x6a, 0xe5, 0xbc, 0xc7, 0xd7, 0x73, 0x9b, 0x46, 0x0b, 0x7b,
            0x67, 0x46, 0xd0, 0xe2, 0x7c, 0x33, 0xfa, 0x95, 0x9e, 0xa9, 0x53, 0x72, 0x37, 0xc3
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
      0x91,
      0x14,
      0x3e,
      0x3b,
      0x8b,
      0x1a,
      0x41,
      0xa5,
      0xf1,
      0x89,
      0xc8,
      0x91,
      0x57,
      0xa8,
      0x92,
      0xf2
    ] => Some((
      2371,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1c, 0x56, 0xa9, 0xec, 0xf1, 0x3c, 0xd1, 0x01, 0x80, 0xa9, 0xa3, 0xc6, 0xe0, 0x70, 0x99, 0xca, 0xd0, 0x90,
            0x0c, 0xb6, 0x29, 0x74, 0x51, 0x85, 0xf1, 0xef, 0x65, 0x60, 0xf0, 0xbe, 0xd9, 0x39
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
      0x4b,
      0xcf,
      0x09,
      0x44,
      0x78,
      0xc8,
      0xb8,
      0xfc,
      0x12,
      0x0d,
      0x9b,
      0x75,
      0x2f,
      0x3c,
      0x55
    ] => Some((
      2372,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x94, 0x45, 0xcc, 0xad, 0xcc, 0xd1, 0xe9, 0x98, 0x68, 0x55, 0x0c, 0x51, 0x46, 0xdb, 0x7d, 0xc2, 0x95, 0x7c,
            0xbb, 0xd0, 0xfe, 0x8b, 0x7b, 0xc6, 0x5c, 0x91, 0x1d, 0xd4, 0xc2, 0x11, 0x47, 0xd5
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
      0xbf,
      0xa5,
      0xc5,
      0xf8,
      0x51,
      0x0a,
      0xaf,
      0xd5,
      0x58,
      0xc3,
      0xf2,
      0x07,
      0x6f,
      0x90,
      0x70,
      0x78
    ] => Some((
      2373,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xad, 0xd2, 0xf2, 0x3f, 0x54, 0x64, 0xdf, 0xfd, 0x08, 0x5c, 0xf3, 0x36, 0xe8, 0x6a, 0xeb, 0x8e, 0xc6, 0xed,
            0xf9, 0x10, 0xa2, 0x52, 0x75, 0xd1, 0x02, 0x16, 0x53, 0xd3, 0x51, 0xd2, 0x4d, 0xd5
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
      0xae,
      0xeb,
      0x25,
      0x2d,
      0x79,
      0x11,
      0x15,
      0x45,
      0x82,
      0xd5,
      0x99,
      0x73,
      0x08,
      0x56,
      0xdb,
      0x99
    ] => Some((
      2374,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7f, 0xa5, 0x05, 0x63, 0xc9, 0xc9, 0xac, 0x53, 0x78, 0xfc, 0x51, 0x39, 0x0d, 0x7d, 0x13, 0x6e, 0x45, 0x3c,
            0x4f, 0x7e, 0xd3, 0xc8, 0xc2, 0x79, 0x55, 0xcb, 0x76, 0xe1, 0x23, 0x83, 0xee, 0x99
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
      0xf6,
      0xf1,
      0x1d,
      0x5a,
      0xb0,
      0xd0,
      0xca,
      0x08,
      0x08,
      0xc4,
      0x9e,
      0x05,
      0x58,
      0xdb,
      0x60,
      0xf5
    ] => Some((
      2375,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb8, 0xb8, 0x68, 0xdc, 0x85, 0x65, 0x3b, 0x01, 0x84, 0xc6, 0x9f, 0x98, 0x16, 0x10, 0x56, 0xfe, 0xed, 0x2d,
            0x9a, 0xfa, 0x6f, 0xab, 0x96, 0xe3, 0xc3, 0x6a, 0x77, 0xae, 0xcc, 0xd0, 0x06, 0x73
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
      0x7b,
      0xd6,
      0x30,
      0xe8,
      0xcf,
      0x66,
      0x3b,
      0x56,
      0x40,
      0x35,
      0xfe,
      0x89,
      0x75,
      0x7a,
      0x5e,
      0xf7
    ] => Some((
      2376,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x10, 0x0e, 0x68, 0x5c, 0xa9, 0x91, 0x99, 0xfc, 0xcc, 0xbb, 0x87, 0x60, 0x8f, 0x29, 0x5b, 0xcd, 0x41, 0x0b,
            0x29, 0x8b, 0x26, 0xeb, 0xf9, 0x39, 0x75, 0x6a, 0xa0, 0xcd, 0x41, 0x17, 0x42, 0x3e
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
      0x97,
      0x45,
      0xce,
      0xa8,
      0x96,
      0x13,
      0x5e,
      0x0f,
      0x72,
      0xb8,
      0x6a,
      0x71,
      0x11,
      0x89,
      0xf3,
      0x84
    ] => Some((
      2377,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4e, 0xad, 0xf3, 0x0e, 0x4e, 0x62, 0x98, 0x6c, 0xc6, 0xb4, 0xe1, 0xc0, 0xd2, 0xe3, 0xec, 0xf9, 0x6a, 0x68,
            0xbc, 0x6d, 0xc9, 0x0f, 0x89, 0x79, 0x57, 0x1e, 0xb5, 0x67, 0x85, 0xd8, 0x18, 0x31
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
      0x60,
      0x24,
      0x98,
      0xbc,
      0xe0,
      0xb4,
      0xe9,
      0xf7,
      0xbf,
      0x88,
      0xc8,
      0xf5,
      0xfc,
      0x77,
      0x85,
      0x36
    ] => Some((
      2378,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x68, 0xaa, 0xf5, 0x71, 0x47, 0x15, 0xce, 0x14, 0x66, 0x25, 0xc9, 0x09, 0x59, 0x6c, 0x8f, 0x7e, 0xaf, 0xb8,
            0xd0, 0x9b, 0xc9, 0x76, 0x43, 0x11, 0x20, 0xf1, 0x2d, 0x99, 0x4d, 0x96, 0x2c, 0x93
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
      0x11,
      0x7b,
      0x78,
      0x8d,
      0xc7,
      0x34,
      0xef,
      0xed,
      0x76,
      0x44,
      0x1d,
      0x4b,
      0xf4,
      0x67,
      0xa9,
      0x4c
    ] => Some((
      2379,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2a, 0x60, 0x28, 0xee, 0x29, 0xb8, 0x4d, 0x5a, 0x52, 0xc7, 0xe7, 0xe3, 0x37, 0x7c, 0x50, 0x6b, 0xa3, 0x26,
            0x20, 0x2b, 0xca, 0x14, 0x0e, 0x75, 0xed, 0x4a, 0x8b, 0xf4, 0xc9, 0xcf, 0x48, 0xd6
          ]
        },
        argument_count: 8,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x2a,
      0xb1,
      0x0c,
      0x54,
      0x58,
      0xad,
      0x25,
      0x1c,
      0x52,
      0x3f,
      0xe4,
      0x96,
      0xcf,
      0x90,
      0x45,
      0x0e
    ] => Some((
      2380,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x68, 0x19, 0x59, 0x30, 0xaa, 0x3b, 0xfb, 0xed, 0xbb, 0xe2, 0x6d, 0x5c, 0x1b, 0x23, 0xa5, 0x35, 0xcd, 0x0a,
            0xf4, 0x91, 0xc7, 0x25, 0xd8, 0x6f, 0xa7, 0xe8, 0xa5, 0x35, 0xa0, 0x4a, 0xa3, 0xf5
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
      0x00,
      0x7b,
      0xbe,
      0xe8,
      0xee,
      0xdc,
      0x1f,
      0x4f,
      0x58,
      0x22,
      0xed,
      0xf4,
      0xc5,
      0x16,
      0xcd,
      0xf6
    ] => Some((
      2381,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x33, 0xa8, 0x62, 0x52, 0x6e, 0x95, 0x34, 0xaa, 0x24, 0x68, 0x98, 0x28, 0xc1, 0x33, 0x0a, 0x7f, 0x0b, 0x5e,
            0x97, 0xac, 0x37, 0x3d, 0x05, 0xd3, 0x05, 0x98, 0xdb, 0x41, 0xe5, 0xb1, 0x6b, 0x1d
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
      0x82,
      0xea,
      0xba,
      0x7a,
      0xc2,
      0x3b,
      0x65,
      0x57,
      0x34,
      0x84,
      0x43,
      0xe3,
      0x65,
      0x96,
      0x55
    ] => Some((
      2382,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x84, 0x56, 0x2b, 0xdf, 0x1a, 0x78, 0xbd, 0x93, 0x5a, 0xe3, 0x26, 0xe9, 0x4f, 0x87, 0xdf, 0xdf, 0x36, 0x01,
            0x5e, 0xf2, 0x63, 0x89, 0x5b, 0xa3, 0x70, 0xc9, 0xa8, 0xb3, 0xf7, 0x1f, 0x78, 0xb5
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
      0x4f,
      0x82,
      0x88,
      0xc2,
      0x3b,
      0x83,
      0xd3,
      0x20,
      0x29,
      0x35,
      0xed,
      0x71,
      0x98,
      0xbc,
      0xa3,
      0xf1
    ] => Some((
      2383,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x27, 0xc2, 0xfa, 0x57, 0x3b, 0xb1, 0xaa, 0xac, 0x7b, 0x18, 0xfa, 0xaf, 0x80, 0xad, 0x19, 0x83, 0x4f, 0x92,
            0x41, 0xb6, 0x9c, 0xf3, 0x32, 0xdc, 0x04, 0x53, 0x53, 0x18, 0xda, 0xc4, 0xc4, 0x9d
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
      0xc7,
      0x8d,
      0x6b,
      0x31,
      0x2d,
      0x98,
      0xbc,
      0x57,
      0x3c,
      0xd8,
      0x14,
      0x14,
      0x60,
      0xd7,
      0x53,
      0x13
    ] => Some((
      2384,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3d, 0xcf, 0xad, 0x0c, 0x14, 0x80, 0x32, 0x5d, 0x94, 0x8f, 0x08, 0x1c, 0x11, 0x7e, 0xba, 0xbe, 0x70, 0x50,
            0xf9, 0x99, 0x8d, 0x9f, 0xd9, 0x4f, 0x0c, 0x55, 0x3d, 0x44, 0xcd, 0x91, 0xf2, 0x84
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
      0xd7,
      0xcf,
      0x29,
      0xf6,
      0xa1,
      0x84,
      0xc0,
      0x84,
      0x1d,
      0xe8,
      0xae,
      0x8b,
      0x6e,
      0xce,
      0xab,
      0xeb
    ] => Some((
      2385,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xab, 0x49, 0x4c, 0xc5, 0x43, 0x88, 0x1c, 0xe6, 0x24, 0x56, 0x2a, 0x2b, 0x32, 0x96, 0x3d, 0x8f, 0xb9, 0xc3,
            0x55, 0xb1, 0x6d, 0xbc, 0x0c, 0x04, 0xbb, 0x58, 0x24, 0x57, 0x4d, 0x96, 0x5a, 0x7f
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
      0xc6,
      0xe0,
      0xdf,
      0x49,
      0x39,
      0x07,
      0x11,
      0xa7,
      0x38,
      0xa8,
      0x6b,
      0x51,
      0x50,
      0x24,
      0x44,
      0x13
    ] => Some((
      2386,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb7, 0xc6, 0x69, 0x7d, 0xa4, 0x78, 0x18, 0x33, 0xbf, 0x88, 0x6b, 0xe3, 0x2f, 0xd2, 0x8e, 0x3a, 0x94, 0x60,
            0xda, 0x9f, 0xa9, 0xe9, 0x71, 0xb8, 0xdb, 0xf3, 0x61, 0x0e, 0xd4, 0x79, 0x91, 0x85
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
      0x37,
      0xe8,
      0x7a,
      0xe2,
      0xc2,
      0x7f,
      0xe4,
      0x17,
      0x5c,
      0xec,
      0x05,
      0x73,
      0x0c,
      0xf5,
      0xa7,
      0x91
    ] => Some((
      2387,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x36, 0xf7, 0xd7, 0xa0, 0xe9, 0xe4, 0x75, 0x24, 0x7f, 0x51, 0xa1, 0x07, 0xe1, 0xad, 0x7f, 0x16, 0x25, 0xd8,
            0xcc, 0xd7, 0x43, 0x3b, 0x5d, 0xc0, 0xc4, 0xb0, 0xab, 0x82, 0x34, 0x44, 0x09, 0x52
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
      0x60,
      0xd8,
      0x6f,
      0x37,
      0x5e,
      0xdb,
      0x9c,
      0x6f,
      0xb5,
      0x8f,
      0xc3,
      0x18,
      0x92,
      0x1c,
      0xbc,
      0xcf
    ] => Some((
      2388,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x59, 0x11, 0xb9, 0x9c, 0x2e, 0xa3, 0x49, 0xf5, 0xf4, 0xdf, 0x9e, 0x62, 0xdd, 0x94, 0x5a, 0xed, 0x44, 0xf3,
            0xe7, 0xc7, 0xd0, 0xc4, 0xcd, 0x2f, 0xd2, 0x24, 0x48, 0xe4, 0x76, 0x79, 0x27, 0x80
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
      0x53,
      0x45,
      0x6c,
      0xfc,
      0xfd,
      0xd6,
      0x3b,
      0x32,
      0x15,
      0xa1,
      0xb9,
      0x94,
      0xd2,
      0x8c,
      0xd2
    ] => Some((
      2389,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb1, 0x76, 0x3d, 0x76, 0xaf, 0xd2, 0x31, 0xe7, 0x62, 0x90, 0xe4, 0xb8, 0xe2, 0xe9, 0xbd, 0x04, 0xea, 0xcc,
            0xa4, 0x59, 0x93, 0x59, 0x7d, 0xdf, 0xac, 0xf7, 0x7a, 0xa6, 0xd2, 0x72, 0xa1, 0x7e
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
      0x1e,
      0x0e,
      0x41,
      0x64,
      0xce,
      0x85,
      0x82,
      0x79,
      0xc7,
      0xc5,
      0x38,
      0xd2,
      0x47,
      0x73,
      0x35,
      0x10
    ] => Some((
      2390,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x39, 0x07, 0x19, 0xab, 0x7e, 0x08, 0xbe, 0x00, 0x95, 0x32, 0x28, 0xfc, 0x5e, 0xbf, 0xa1, 0x5e, 0x31, 0x07,
            0xa3, 0x68, 0x7a, 0x97, 0xea, 0xaf, 0xed, 0x9b, 0x20, 0x6a, 0x3e, 0xa7, 0x37, 0x61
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
      0x6f,
      0xa7,
      0x5d,
      0x8d,
      0xe6,
      0x04,
      0x78,
      0x1d,
      0x37,
      0xe2,
      0x57,
      0xdb,
      0x63,
      0x2b,
      0xc9,
      0x74
    ] => Some((
      2391,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x16, 0xd6, 0x9e, 0x85, 0x91, 0x4e, 0x4c, 0x3c, 0x25, 0x1d, 0x89, 0x40, 0x1d, 0x6c, 0x73, 0xc5, 0x68, 0x2e,
            0x9f, 0x7b, 0x72, 0xf8, 0x32, 0x3a, 0xc3, 0x97, 0xb9, 0x9e, 0xae, 0x48, 0x2e, 0x5d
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
      0x78,
      0xf8,
      0xed,
      0xf2,
      0xf0,
      0xe3,
      0xd2,
      0xb5,
      0xde,
      0x4d,
      0x98,
      0xff,
      0x31,
      0xad,
      0xa4
    ] => Some((
      2392,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1e, 0x51, 0x65, 0xe5, 0x34, 0xa7, 0x47, 0x73, 0x88, 0xf6, 0x4f, 0xf6, 0x14, 0x31, 0xa8, 0xc1, 0xf4, 0x96,
            0x64, 0x71, 0xac, 0x11, 0xb8, 0x04, 0xe7, 0x15, 0x0e, 0x3e, 0x3e, 0xf6, 0x10, 0x90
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
      0x9a,
      0x24,
      0xf4,
      0xe3,
      0x9c,
      0xf4,
      0x0c,
      0x13,
      0xc2,
      0x58,
      0xf4,
      0x5e,
      0xb6,
      0x44,
      0x91,
      0xc7
    ] => Some((
      2393,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xca, 0x95, 0xfc, 0xd5, 0x7c, 0x2f, 0xf1, 0x62, 0x49, 0x16, 0x8c, 0x80, 0x4b, 0xfd, 0xe3, 0x0c, 0x3c, 0xf5,
            0x92, 0x6b, 0xcf, 0x81, 0xdc, 0xea, 0x08, 0xb6, 0x56, 0xad, 0x55, 0xbc, 0x14, 0x1e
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
      0x0f,
      0xcf,
      0x3e,
      0x48,
      0x85,
      0xc0,
      0x97,
      0xd8,
      0x64,
      0x35,
      0xbd,
      0x43,
      0xb6,
      0xcd,
      0x8a
    ] => Some((
      2394,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x58, 0x17, 0xff, 0x58, 0xa4, 0x75, 0x63, 0xda, 0xb5, 0x6c, 0xa1, 0xf9, 0x61, 0x7d, 0x3b, 0xe8, 0x52, 0xf5,
            0x06, 0xdc, 0x0b, 0x13, 0x1c, 0x42, 0x78, 0x57, 0x49, 0x57, 0x3e, 0x27, 0x3b, 0x09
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
      0xa7,
      0x93,
      0x68,
      0x62,
      0xe3,
      0xcb,
      0x48,
      0xc0,
      0x05,
      0x98,
      0xf8,
      0x9b,
      0x71,
      0x16,
      0xd2,
      0xb6
    ] => Some((
      2395,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdc, 0x43, 0x23, 0xc0, 0x70, 0x79, 0x89, 0x04, 0x68, 0x1f, 0xe2, 0x92, 0x8c, 0xaa, 0x0f, 0xdf, 0xc7, 0x1f,
            0x3b, 0xd6, 0x97, 0x7b, 0x66, 0x72, 0xda, 0xde, 0xc6, 0xcf, 0x62, 0xc6, 0xb7, 0x3f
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
      0x98,
      0x04,
      0x92,
      0xe0,
      0x26,
      0x5d,
      0xe0,
      0xec,
      0xea,
      0xe4,
      0xff,
      0x41,
      0xf2,
      0xef,
      0xb1
    ] => Some((
      2396,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x75, 0xaa, 0x02, 0xba, 0x10, 0xbc, 0x0c, 0xac, 0xf4, 0x68, 0x76, 0x00, 0x26, 0xdf, 0x4d, 0x76, 0x82, 0x96,
            0xed, 0x14, 0xe4, 0x88, 0x12, 0x5e, 0x4f, 0xb3, 0xe5, 0x5c, 0x11, 0x76, 0x89, 0x74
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
      0xe6,
      0x19,
      0xd1,
      0xd3,
      0x62,
      0x97,
      0x75,
      0xcb,
      0xdb,
      0x68,
      0x06,
      0x5c,
      0x33,
      0x74,
      0xa9,
      0xd4
    ] => Some((
      2397,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x35, 0x0a, 0x4e, 0xe2, 0x32, 0xf4, 0xcf, 0xa2, 0xb9, 0x7d, 0x2a, 0xcf, 0xc7, 0xd1, 0x71, 0x5c, 0xd7, 0x97,
            0x55, 0x86, 0xfa, 0x4c, 0x0a, 0xdd, 0x5e, 0xf5, 0x9e, 0x72, 0x55, 0x19, 0x67, 0xc4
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
      0x74,
      0x7e,
      0xe3,
      0xd7,
      0x2b,
      0x44,
      0x69,
      0xd3,
      0xe7,
      0x7b,
      0x0d,
      0xc8,
      0x3f,
      0x1b,
      0x4b,
      0x8d
    ] => Some((
      2398,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x06, 0x8a, 0x83, 0xab, 0x45, 0x74, 0x04, 0xf1, 0xe2, 0x41, 0x2c, 0xa6, 0x52, 0x67, 0x5a, 0xc0, 0xd8, 0x64,
            0xf0, 0x67, 0xa4, 0x77, 0x21, 0x1e, 0x15, 0xd7, 0xd5, 0x04, 0xb3, 0xfa, 0xba, 0x02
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
      0x4d,
      0xe6,
      0x4f,
      0x9b,
      0xc7,
      0x15,
      0x67,
      0x55,
      0xc4,
      0x03,
      0x13,
      0xe4,
      0x83,
      0x40,
      0xf1,
      0xd0
    ] => Some((
      2399,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb5, 0x9d, 0x87, 0x3d, 0xee, 0x9e, 0xa0, 0x28, 0xc9, 0x4d, 0xb0, 0x1e, 0x01, 0x01, 0xab, 0x84, 0x5b, 0x14,
            0xca, 0x96, 0x01, 0xb5, 0xfa, 0xcc, 0x76, 0xa2, 0xbd, 0x19, 0xb7, 0x11, 0xa6, 0x49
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
    2368 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentTextInput::toggle_symbol_input_9849192b74(
        receiver as *mut crate::native::component::gui::AtkComponentTextInput,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2369 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentTextInput::toggle_upper_case_b863bbf2ce(
        receiver as *mut crate::native::component::gui::AtkComponentTextInput,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2370 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentTextInput::update_character_count_e3eeeb0980(
        receiver as *mut crate::native::component::gui::AtkComponentTextInput,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2371 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentTextNineGrid::ctor_91143e3b8b(
        receiver as *mut crate::native::component::gui::AtkComponentTextNineGrid,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2372 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentTreeList::calculate_visible_item_height_and_count_284bcf0944(
        receiver as *mut crate::native::component::gui::AtkComponentTreeList,
        context,
        (check(args, 0, 11, 8)?) as *mut u32,
        (check(args, 1, 11, 8)?) as *mut u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2373 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentTreeList::create_item_bfa5c5f851(
        receiver as *mut crate::native::component::gui::AtkComponentTreeList,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2374 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentTreeList::ctor_aeeb252d79(
        receiver as *mut crate::native::component::gui::AtkComponentTreeList,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2375 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentTreeList::expand_group_exclusively_f6f11d5ab0(
        receiver as *mut crate::native::component::gui::AtkComponentTreeList,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkComponentTreeListItem,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2376 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentTreeList::find_item_group_7bd630e8cf(
        receiver as *mut crate::native::component::gui::AtkComponentTreeList,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkComponentTreeListItem
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2377 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentTreeList::get_item_9745cea896(
        receiver as *mut crate::native::component::gui::AtkComponentTreeList,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2378 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentTreeList::is_item_section_header_602498bce0(
        receiver as *mut crate::native::component::gui::AtkComponentTreeList,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2379 => {
      if args.len() != 8 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentTreeList::load_atk_values_117b788dc7(
        receiver as *mut crate::native::component::gui::AtkComponentTreeList,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::AtkValue,
        (check(args, 2, 6, 32)?) as i32,
        (check(args, 3, 6, 32)?) as i32,
        (check(args, 4, 6, 32)?) as i32,
        (check(args, 5, 6, 32)?) as i32,
        (check(args, 6, 6, 32)?) as i32,
        (check(args, 7, 11, 8)?) as *mut crate::native::component::gui::ListComponentCallBackInterface
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2380 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentWindow::ctor_2ab10c5458(
        receiver as *mut crate::native::component::gui::AtkComponentWindow,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2381 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkCounterNode::set_number_007bbee8ee(
        receiver as *mut crate::native::component::gui::AtkCounterNode,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2382 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkCounterNode::update_width_2682eaba7a(
        receiver as *mut crate::native::component::gui::AtkCounterNode,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2383 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkCursor::hide_4f8288c23b(
        receiver as *mut crate::native::component::gui::AtkCursor,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2384 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkCursor::set_visible_c78d6b312d(
        receiver as *mut crate::native::component::gui::AtkCursor,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2385 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkCursor::show_d7cf29f6a1(
        receiver as *mut crate::native::component::gui::AtkCursor,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2386 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkDragDropInterface::cancel_c6e0df4939(
        receiver as *mut crate::native::component::gui::AtkDragDropInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2387 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkDragDropInterface::get_active_node_37e87ae2c2(
        receiver as *mut crate::native::component::gui::AtkDragDropInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2388 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkDragDropInterface::get_component_node_60d86f375e(
        receiver as *mut crate::native::component::gui::AtkDragDropInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2389 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkDragDropInterface::get_component_a053456cfc(
        receiver as *mut crate::native::component::gui::AtkDragDropInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2390 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkDragDropInterface::get_payload_container_1e0e4164ce(
        receiver as *mut crate::native::component::gui::AtkDragDropInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2391 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkDragDropInterface::get_screen_position_6fa75d8de6(
        receiver as *mut crate::native::component::gui::AtkDragDropInterface,
        context,
        (check(args, 0, 11, 8)?) as *mut f32,
        (check(args, 1, 11, 8)?) as *mut f32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2392 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkDragDropInterface::handle_mouse_up_event_5f78f8edf2(
        receiver as *mut crate::native::component::gui::AtkDragDropInterface,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::atk_event_data_members::AtkMouseData
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2393 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkDragDropInterface::set_component_node_9a24f4e39c(
        receiver as *mut crate::native::component::gui::AtkDragDropInterface,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkComponentNode
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2394 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkDragDropManager::cancel_drag_drop_560fcf3e48(
        receiver as *mut crate::native::component::gui::AtkDragDropManager,
        context,
        (check_bool(args, 0)?) as u8,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2395 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkDragDropManager::end_drag_drop_a7936862e3(
        receiver as *mut crate::native::component::gui::AtkDragDropManager,
        context,
        (check_bool(args, 0)?) as u8,
        (check_bool(args, 1)?) as u8,
        (check(args, 2, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2396 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkDragDropManager::start_drag_drop_a5980492e0(
        receiver as *mut crate::native::component::gui::AtkDragDropManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkDragDropInterface,
        (check(args, 1, 4, 16)?) as i16,
        (check(args, 2, 4, 16)?) as i16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2397 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkDragDropPayloadContainer::clear_e619d1d362(
        receiver as *mut crate::native::component::gui::AtkDragDropPayloadContainer,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2398 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkEvent::set_event_is_handled_747ee3d72b(
        receiver as *mut crate::native::component::gui::AtkEvent,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2399 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkEventDispatcher::dispatch_event_4de64f9bc7(
        receiver as *mut crate::native::component::gui::AtkEventDispatcher,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::atk_event_dispatcher_members::Event
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
