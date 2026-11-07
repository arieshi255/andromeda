use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xda,
      0x42,
      0xce,
      0x14,
      0x78,
      0xab,
      0x9a,
      0xbe,
      0xe7,
      0x16,
      0x91,
      0xf9,
      0x6a,
      0xa7,
      0xef,
      0x72
    ] => Some((
      2528,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x46, 0xad, 0xc7, 0xb6, 0x1f, 0xee, 0x7a, 0xce, 0x08, 0x05, 0x95, 0xd8, 0x4f, 0xae, 0x61, 0xee, 0x54, 0x67,
            0xfb, 0xa3, 0xcd, 0x17, 0x62, 0x5f, 0x23, 0x6a, 0xfe, 0x69, 0x31, 0xfd, 0x6c, 0x9c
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
      0x03,
      0xa1,
      0x90,
      0x03,
      0xfd,
      0x66,
      0x95,
      0xe0,
      0x6e,
      0x10,
      0x7d,
      0x60,
      0x01,
      0x53,
      0xec,
      0xbd
    ] => Some((
      2529,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x58, 0x62, 0x1f, 0xcf, 0x32, 0xaa, 0x99, 0x17, 0x38, 0x44, 0x1c, 0xb5, 0x63, 0x74, 0xc3, 0x0d, 0x10, 0xbd,
            0xa3, 0xc6, 0xfa, 0xc8, 0x6d, 0x94, 0xfd, 0xa4, 0xaa, 0x04, 0xbe, 0x23, 0x3c, 0xf9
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
      0x44,
      0x9b,
      0x30,
      0x21,
      0x04,
      0x6f,
      0xc8,
      0x39,
      0xef,
      0x8a,
      0xd7,
      0x89,
      0x15,
      0x3c,
      0x1d,
      0xa8
    ] => Some((
      2530,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa9, 0x18, 0x84, 0xf8, 0xe6, 0xf2, 0x8d, 0x12, 0x7b, 0xa2, 0x13, 0x3a, 0x6d, 0x99, 0xf5, 0x08, 0x76, 0x08,
            0x6c, 0xe9, 0x7c, 0x03, 0x65, 0x40, 0x7b, 0x3d, 0x53, 0x50, 0xf4, 0xb0, 0xe5, 0x1f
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
      0x2e,
      0xe9,
      0x7a,
      0xdd,
      0xc2,
      0x2b,
      0x2e,
      0xec,
      0x54,
      0x7c,
      0xf1,
      0x89,
      0xd1,
      0x3d,
      0xe3,
      0xb9
    ] => Some((
      2531,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd2, 0x3c, 0xe7, 0x3c, 0xa0, 0x05, 0xb3, 0xd6, 0x4d, 0xb2, 0x04, 0x66, 0xcf, 0x53, 0x34, 0x5b, 0x94, 0x11,
            0x9f, 0x53, 0x45, 0x81, 0x56, 0xbf, 0x0e, 0xe7, 0x23, 0x3d, 0x56, 0xef, 0xa6, 0xd6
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
      0xf6,
      0xb1,
      0x80,
      0xb4,
      0xdb,
      0x8b,
      0x64,
      0xf0,
      0xc1,
      0xed,
      0xdb,
      0xdd,
      0xa7,
      0x6d,
      0x82
    ] => Some((
      2532,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x47, 0x27, 0xb0, 0x68, 0x46, 0x3d, 0x38, 0xad, 0x7f, 0x7e, 0x7a, 0xd1, 0x87, 0xa5, 0xea, 0x2c, 0x88, 0xe2,
            0xcb, 0xaf, 0x12, 0x88, 0x32, 0x33, 0x7b, 0x35, 0xcd, 0x10, 0x74, 0xbc, 0x35, 0x81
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
      0x0a,
      0x31,
      0x59,
      0xdd,
      0x7e,
      0x03,
      0xeb,
      0x8b,
      0x32,
      0xfb,
      0xa2,
      0xd0,
      0xd5,
      0xf3,
      0x2d
    ] => Some((
      2533,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7e, 0xdb, 0x36, 0x94, 0x4c, 0xaf, 0xeb, 0xb3, 0x2f, 0x3f, 0x4f, 0x4c, 0xf9, 0x3f, 0x6f, 0x7f, 0x20, 0x27,
            0x3b, 0x09, 0x00, 0x40, 0x4a, 0x43, 0x3f, 0x69, 0xa4, 0x87, 0x4f, 0x18, 0xc5, 0xc8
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
      0xf5,
      0x44,
      0xfd,
      0x12,
      0x84,
      0x92,
      0x73,
      0xf5,
      0x0d,
      0xba,
      0xe8,
      0x7a,
      0x60,
      0xbf,
      0x81,
      0x1d
    ] => Some((
      2534,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x01, 0xd5, 0x1e, 0x83, 0x4f, 0xc6, 0xbc, 0x88, 0xf9, 0x42, 0x34, 0x9b, 0x28, 0x6e, 0xb5, 0xab, 0xc9, 0x66,
            0x5a, 0xa8, 0xe3, 0x97, 0x9c, 0x2f, 0xeb, 0xc9, 0x92, 0xa2, 0xed, 0x67, 0xce, 0x92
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
      0xc5,
      0x8d,
      0x98,
      0x44,
      0x02,
      0x25,
      0x2c,
      0x2e,
      0x7e,
      0xc7,
      0xc0,
      0x84,
      0x67,
      0x5a,
      0xd7,
      0x5f
    ] => Some((
      2535,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x31, 0x3b, 0xf5, 0x5d, 0xfb, 0xa7, 0x3e, 0x09, 0xda, 0x77, 0x31, 0x62, 0x21, 0x8b, 0x81, 0x82, 0x34, 0xbd,
            0x3f, 0xb2, 0x51, 0xa7, 0x07, 0x22, 0x05, 0xc6, 0x98, 0x21, 0x16, 0xdb, 0xd1, 0x9f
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
      0x0f,
      0xdd,
      0x6e,
      0xa1,
      0x51,
      0x0a,
      0xd1,
      0xbc,
      0xab,
      0x7b,
      0x98,
      0x3b,
      0xe5,
      0xac,
      0xdc,
      0x8b
    ] => Some((
      2536,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcf, 0x32, 0x50, 0xe8, 0x7d, 0x9c, 0xb6, 0x7e, 0x52, 0xf7, 0x0a, 0x01, 0xa1, 0x93, 0xd4, 0x31, 0xeb, 0xe9,
            0x51, 0x62, 0x04, 0x9c, 0x60, 0x67, 0x71, 0xf6, 0xff, 0x40, 0x0b, 0x12, 0x27, 0x86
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
      0x7d,
      0x70,
      0x4e,
      0xea,
      0x46,
      0xcf,
      0x10,
      0x4e,
      0xd3,
      0xf0,
      0x03,
      0x1c,
      0x55,
      0xb9,
      0xaa,
      0xdb
    ] => Some((
      2537,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfe, 0x35, 0x46, 0x1d, 0x80, 0x06, 0x61, 0xcd, 0xa5, 0xd6, 0xf4, 0x49, 0xcc, 0xe3, 0x84, 0x5e, 0x8b, 0x40,
            0xb9, 0x27, 0x16, 0x02, 0xc8, 0x04, 0x14, 0x0a, 0xfa, 0xf3, 0xea, 0x2c, 0x36, 0x04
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
      0x67,
      0x3c,
      0xb5,
      0x76,
      0xe5,
      0xff,
      0x8d,
      0x17,
      0x6e,
      0x02,
      0x54,
      0xf7,
      0x7f,
      0x8a,
      0xaf,
      0x7f
    ] => Some((
      2538,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x78, 0x48, 0x40, 0x3e, 0xc9, 0x5c, 0x67, 0x97, 0x22, 0xae, 0x73, 0xb5, 0x85, 0xa6, 0x15, 0x57, 0x15, 0x60,
            0x7d, 0xff, 0x62, 0xd8, 0x60, 0x54, 0xa0, 0x6a, 0xf8, 0xf7, 0xbd, 0x8e, 0x7e, 0xf8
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
      0x8c,
      0xac,
      0x63,
      0xf8,
      0x25,
      0xf6,
      0x06,
      0xa3,
      0xc4,
      0x44,
      0x87,
      0xc0,
      0xe1,
      0x28,
      0x23,
      0xbf
    ] => Some((
      2539,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6c, 0x43, 0xc8, 0xf4, 0x98, 0x3f, 0xea, 0xfd, 0x9d, 0x95, 0x4a, 0x8e, 0x54, 0xd4, 0x51, 0x89, 0xfa, 0xa7,
            0x91, 0x05, 0xf0, 0x8f, 0x52, 0x47, 0x2a, 0x3f, 0x81, 0xdb, 0x2a, 0x7f, 0x41, 0xfd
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
      0xc8,
      0x92,
      0x42,
      0x5c,
      0x0c,
      0x11,
      0x43,
      0xfd,
      0x75,
      0xf1,
      0x6c,
      0x34,
      0x1a,
      0xb7,
      0x03,
      0x90
    ] => Some((
      2540,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x41, 0x55, 0x33, 0xdd, 0x32, 0x41, 0x52, 0xdf, 0x18, 0xb0, 0x6b, 0x9b, 0x1d, 0xa2, 0x43, 0xd3, 0x6b, 0x6c,
            0x6b, 0x34, 0x05, 0x13, 0x60, 0x56, 0x74, 0x49, 0xd0, 0x40, 0x7b, 0x6f, 0xe0, 0x28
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
      0x15,
      0xb0,
      0x65,
      0x48,
      0x66,
      0xb5,
      0x14,
      0xb8,
      0xd7,
      0x78,
      0x2e,
      0x28,
      0x9e,
      0x35,
      0x35,
      0x66
    ] => Some((
      2541,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe3, 0xb9, 0x03, 0xdf, 0xa6, 0x87, 0x10, 0x3c, 0x80, 0x98, 0xfb, 0x25, 0x94, 0xf9, 0x10, 0x3b, 0x5b, 0x79,
            0x72, 0x3f, 0x19, 0xd3, 0x2f, 0x0d, 0x74, 0xf6, 0xef, 0xec, 0xac, 0xbc, 0x1f, 0x24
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
    [
      0x38,
      0x27,
      0xb1,
      0x1a,
      0x2a,
      0x3f,
      0x25,
      0xc0,
      0xb9,
      0xe5,
      0x13,
      0x9f,
      0x40,
      0xe1,
      0x8f,
      0x21
    ] => Some((
      2542,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe9, 0xf1, 0xff, 0x79, 0x11, 0x45, 0x15, 0xce, 0xfe, 0x8a, 0xdd, 0x5a, 0xa0, 0x67, 0x27, 0x50, 0x3b, 0x5c,
            0xbf, 0x66, 0xfb, 0xc4, 0x54, 0xca, 0xd0, 0xd5, 0x8a, 0xa4, 0x9b, 0x50, 0x49, 0xb4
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
      0x4c,
      0x27,
      0xdc,
      0x25,
      0x0a,
      0xfb,
      0x65,
      0xf4,
      0xce,
      0xc8,
      0xe9,
      0x67,
      0xae,
      0xba,
      0xb2,
      0x0d
    ] => Some((
      2543,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4a, 0xb7, 0x20, 0xac, 0xc8, 0x72, 0xdb, 0x3a, 0x66, 0xf7, 0xc2, 0xab, 0xf0, 0xf6, 0x52, 0x42, 0x95, 0x28,
            0x5a, 0xd2, 0xa2, 0x54, 0x1f, 0x53, 0x3d, 0x0b, 0x15, 0x96, 0x3e, 0x0c, 0x90, 0xcf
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
      0x54,
      0x8f,
      0xc6,
      0x0f,
      0x4d,
      0x5d,
      0x24,
      0xa6,
      0x97,
      0xb7,
      0xe0,
      0x36,
      0x81,
      0xcc,
      0xef,
      0xc6
    ] => Some((
      2544,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc3, 0x6c, 0x99, 0x13, 0x06, 0x13, 0x6d, 0xf6, 0x11, 0xe0, 0x7e, 0xad, 0xfc, 0x8b, 0x47, 0x45, 0xfb, 0x39,
            0x79, 0x6c, 0x09, 0xbe, 0xda, 0xc3, 0xf3, 0xd4, 0xb0, 0xb0, 0xc2, 0xe3, 0xe4, 0x37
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
      0xdf,
      0xc0,
      0x60,
      0x56,
      0xf6,
      0xe5,
      0x07,
      0xf9,
      0x09,
      0x25,
      0xdb,
      0x3c,
      0x63,
      0x04,
      0xd8,
      0x25
    ] => Some((
      2545,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbe, 0x0a, 0x4d, 0x1d, 0x0e, 0xe5, 0x2b, 0x15, 0x01, 0x2e, 0x18, 0x15, 0xb1, 0x0c, 0x47, 0xc4, 0xf0, 0xba,
            0xad, 0x6e, 0xd3, 0xe3, 0x31, 0xf3, 0xab, 0x75, 0x8c, 0xbd, 0xfb, 0x86, 0x8b, 0x43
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
      0xa3,
      0xd4,
      0x46,
      0xb9,
      0x48,
      0x07,
      0x57,
      0x72,
      0xed,
      0xab,
      0xf2,
      0x76,
      0x16,
      0xf2,
      0x6c
    ] => Some((
      2546,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc9, 0x4f, 0x77, 0x18, 0x7d, 0x48, 0xe7, 0x1d, 0x3e, 0x06, 0x74, 0x0d, 0xd9, 0xc3, 0xb5, 0xa7, 0x8f, 0x76,
            0x31, 0xd9, 0xfc, 0x1d, 0xe5, 0x6c, 0xe7, 0x3a, 0x4d, 0xf1, 0x28, 0xc3, 0x80, 0x5d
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
      0xc3,
      0xbb,
      0x41,
      0x8e,
      0x66,
      0xd5,
      0xc2,
      0xdd,
      0xf8,
      0x72,
      0x2d,
      0xc5,
      0x60,
      0x30,
      0x22,
      0x40
    ] => Some((
      2547,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4d, 0xf2, 0x23, 0xce, 0xb4, 0x96, 0x42, 0x90, 0xa1, 0x27, 0x14, 0x20, 0x4f, 0x82, 0xdb, 0x94, 0x0a, 0x53,
            0x80, 0xe0, 0xef, 0x78, 0x41, 0xfd, 0x9a, 0x7b, 0xed, 0x9a, 0xe1, 0x39, 0x01, 0xe4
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
      0x38,
      0x5d,
      0xb5,
      0x06,
      0x46,
      0xbe,
      0x12,
      0x0a,
      0xeb,
      0x78,
      0xc7,
      0x9e,
      0xd5,
      0x1d,
      0xf2,
      0x2e
    ] => Some((
      2548,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x73, 0xc0, 0x30, 0x70, 0xf9, 0xcf, 0x48, 0xad, 0xc4, 0x99, 0xa1, 0xe2, 0x36, 0x7a, 0x93, 0x7d, 0x6a, 0xd9,
            0x4c, 0x50, 0xab, 0x4b, 0xdd, 0xdd, 0x44, 0x03, 0x8f, 0x87, 0xaf, 0xe0, 0xdd, 0xb4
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
      0x92,
      0x7d,
      0x24,
      0x83,
      0x8c,
      0xcd,
      0x82,
      0xb3,
      0x25,
      0x0b,
      0xcd,
      0xba,
      0x4f,
      0xba,
      0xc6,
      0x45
    ] => Some((
      2549,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe3, 0xbd, 0xc7, 0x8f, 0xd8, 0x09, 0x1a, 0x30, 0xa4, 0xd6, 0xcf, 0xa2, 0x12, 0x61, 0x40, 0x26, 0x79, 0x16,
            0xdf, 0x23, 0x51, 0xa3, 0xad, 0x1e, 0x9d, 0xdb, 0x84, 0x7b, 0x18, 0x18, 0xbc, 0x9d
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
      0x71,
      0x94,
      0x0a,
      0x1a,
      0x72,
      0xe0,
      0xcb,
      0xef,
      0x69,
      0x7a,
      0xea,
      0x07,
      0xb2,
      0x98,
      0x02,
      0x8e
    ] => Some((
      2550,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x55, 0xbf, 0xbc, 0xef, 0xf3, 0xaf, 0xb1, 0xe6, 0xec, 0x6b, 0x45, 0x77, 0xe5, 0xa0, 0xb0, 0x51, 0x9d, 0xbf,
            0x81, 0x15, 0x93, 0x48, 0x39, 0x15, 0xa1, 0xe6, 0x03, 0x7d, 0x7b, 0x25, 0xb5, 0xb6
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
      0xcc,
      0x9e,
      0xe2,
      0xce,
      0x16,
      0x4a,
      0xbc,
      0x54,
      0xfc,
      0x67,
      0x87,
      0x48,
      0xd4,
      0x35,
      0xb3,
      0x9e
    ] => Some((
      2551,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf5, 0x4b, 0xe0, 0xc5, 0x06, 0x8d, 0xd5, 0xed, 0x10, 0x1b, 0xba, 0xd9, 0x13, 0xde, 0xe7, 0x63, 0x79, 0xe9,
            0x06, 0x06, 0x3e, 0xd9, 0x94, 0x8a, 0xd5, 0x18, 0x19, 0x25, 0xfd, 0x83, 0x63, 0xcd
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
      0x63,
      0x88,
      0xcf,
      0x9e,
      0x22,
      0x69,
      0xf6,
      0x9f,
      0xe9,
      0x9b,
      0x14,
      0xf7,
      0x47,
      0x2c,
      0x3a,
      0x28
    ] => Some((
      2552,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x58, 0x0c, 0x9e, 0x1a, 0x36, 0x8b, 0xac, 0xa1, 0xbb, 0x80, 0x96, 0x10, 0xf3, 0x7e, 0xda, 0x13, 0xd9, 0xd1,
            0x29, 0x62, 0x40, 0x4f, 0x71, 0xab, 0x21, 0xb5, 0xdb, 0xdc, 0x84, 0xb5, 0xa6, 0x76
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
      0xd9,
      0x1d,
      0xd7,
      0x90,
      0x23,
      0xcb,
      0x09,
      0x5b,
      0xd9,
      0xe7,
      0xa4,
      0xcd,
      0x5f,
      0x66,
      0x37,
      0x63
    ] => Some((
      2553,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xaf, 0x97, 0x7d, 0x69, 0xef, 0x69, 0x6e, 0x0a, 0x9b, 0x08, 0x65, 0xab, 0x77, 0x94, 0x05, 0x86, 0x06, 0xba,
            0x58, 0x30, 0x62, 0x74, 0x45, 0x94, 0x7c, 0x0e, 0x38, 0x80, 0x4a, 0x39, 0x90, 0x16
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
      0x59,
      0x0d,
      0x6f,
      0xe2,
      0x37,
      0xfd,
      0x8b,
      0x1c,
      0xff,
      0xf7,
      0x0f,
      0x26,
      0xcd,
      0x82,
      0x86,
      0xc3
    ] => Some((
      2554,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x93, 0x6b, 0x84, 0x6c, 0xc5, 0x62, 0x6f, 0xdf, 0xd2, 0xfb, 0xd4, 0x8a, 0x6e, 0xab, 0x43, 0xc8, 0x51, 0x87,
            0x2c, 0x04, 0x12, 0x99, 0x70, 0xf8, 0xa3, 0x35, 0x89, 0x63, 0x10, 0x4b, 0xf8, 0x06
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
      0x6a,
      0x49,
      0x0f,
      0x06,
      0x65,
      0x10,
      0x81,
      0x91,
      0xbd,
      0x94,
      0xf3,
      0x93,
      0x73,
      0x18,
      0x8f,
      0x81
    ] => Some((
      2555,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7c, 0x5e, 0xe8, 0xd8, 0x63, 0xb4, 0x3a, 0x62, 0x05, 0x9b, 0x50, 0xb7, 0x30, 0x58, 0xbf, 0xd9, 0x38, 0x8f,
            0x62, 0xa6, 0x3d, 0x4d, 0x56, 0xfc, 0x96, 0x35, 0xe9, 0x87, 0x38, 0x14, 0xd2, 0x99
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
      0x4d,
      0xe0,
      0x06,
      0x20,
      0xc0,
      0x5c,
      0x90,
      0x4d,
      0x42,
      0xf8,
      0x77,
      0xe8,
      0xec,
      0xa7,
      0x3f,
      0x9c
    ] => Some((
      2556,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x31, 0x43, 0x38, 0x87, 0x6e, 0x04, 0xcd, 0xda, 0x00, 0xa0, 0x24, 0x85, 0x81, 0x8e, 0x08, 0xc5, 0x2f, 0x5b,
            0x1f, 0xb1, 0x47, 0xc5, 0x0b, 0xed, 0x3c, 0x7f, 0xba, 0xad, 0x70, 0x4c, 0x16, 0xbf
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
      0x7f,
      0x3c,
      0x44,
      0xef,
      0x13,
      0x61,
      0x79,
      0x0f,
      0x01,
      0xbe,
      0x8f,
      0x1d,
      0xc3,
      0x16,
      0xe2,
      0xc0
    ] => Some((
      2557,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6b, 0x46, 0x96, 0x4b, 0xa9, 0x7e, 0x09, 0x38, 0xd6, 0xef, 0xc0, 0xf3, 0x1d, 0x53, 0xa2, 0xd1, 0xaa, 0xf4,
            0x89, 0xaa, 0xd7, 0x0d, 0x81, 0xb8, 0x24, 0xd8, 0xfd, 0xdb, 0x5d, 0x54, 0x9b, 0x97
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
      0xc3,
      0xf8,
      0xae,
      0x6c,
      0xe9,
      0x53,
      0xa7,
      0x6e,
      0xab,
      0xdc,
      0xab,
      0xd4,
      0xff,
      0x32,
      0x00,
      0xbb
    ] => Some((
      2558,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcc, 0x87, 0x4c, 0x63, 0x39, 0xc3, 0x50, 0xae, 0x8c, 0x8a, 0x1e, 0x8f, 0xbe, 0x35, 0xc3, 0x5d, 0xb2, 0xed,
            0xbf, 0xe9, 0xa5, 0x56, 0xfe, 0x9e, 0xa9, 0x27, 0xd5, 0xb8, 0x29, 0x2d, 0x60, 0x47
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
      0x50,
      0x60,
      0xdf,
      0xc8,
      0xec,
      0x7c,
      0xf8,
      0xd0,
      0x32,
      0x87,
      0x8e,
      0xf0,
      0x33,
      0x0a,
      0xc2,
      0x93
    ] => Some((
      2559,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x41, 0x94, 0xd2, 0x2c, 0x28, 0x70, 0x4b, 0xce, 0xd8, 0xec, 0x4b, 0xad, 0x34, 0xe4, 0x0c, 0xed, 0xb6, 0x4b,
            0xcb, 0xda, 0x30, 0x42, 0xff, 0x84, 0xa8, 0xbe, 0xef, 0x8f, 0x00, 0x9d, 0x02, 0x92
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
    2528 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::set_y_short_da42ce1478(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context,
        (check(args, 0, 4, 16)?) as i16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2529 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::toggle_visibility_03a19003fd(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2530 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::update_from_timeline_449b302104(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2531 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkServer::draw_2ee97addc2(
        receiver as *mut crate::native::component::gui::AtkServer,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2532 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkServer::dtor_d7f6b180b4(
        receiver as *mut crate::native::component::gui::AtkServer,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2533 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkServer::load_shaders_e90a3159dd(
        receiver as *mut crate::native::component::gui::AtkServer,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2534 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkServer::process_ui_commands_f544fd1284(
        receiver as *mut crate::native::component::gui::AtkServer,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2535 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkServer::process_ui_commands_alt_c58d984402(
        receiver as *mut crate::native::component::gui::AtkServer,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2536 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkServer::set_draw_state_0fdd6ea151(
        receiver as *mut crate::native::component::gui::AtkServer,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::atk_server_members::DrawState,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2537 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkSimpleTween::clear_7d704eea46(
        receiver as *mut crate::native::component::gui::AtkSimpleTween,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2538 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkSimpleTween::ctor_673cb576e5(
        receiver as *mut crate::native::component::gui::AtkSimpleTween,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2539 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkSimpleTween::dtor_8cac63f825(
        receiver as *mut crate::native::component::gui::AtkSimpleTween,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2540 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkSimpleTween::execute_c892425c0c(
        receiver as *mut crate::native::component::gui::AtkSimpleTween,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2541 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkSimpleTween::prepare_15b0654866(
        receiver as *mut crate::native::component::gui::AtkSimpleTween,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::AtkResNode,
        (check(args, 2, 11, 8)?) as *mut crate::native::component::gui::SimpleTweenValue,
        (check(args, 3, 5, 32)?) as u32,
        f32::from_bits((check(args, 4, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2542 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkSimpleTween::update_3827b11a2a(
        receiver as *mut crate::native::component::gui::AtkSimpleTween,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2543 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::atk_stage_members::FilterStruct::acquire_filter_4c27dc250a(
        receiver as *mut crate::native::component::gui::atk_stage_members::FilterStruct,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkUnitBase
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2544 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::atk_stage_members::FilterStruct::acquire_screen_frame_548fc60f4d(
        receiver as *mut crate::native::component::gui::atk_stage_members::FilterStruct,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2545 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::atk_stage_members::FilterStruct::acquire_system_filter_dfc06056f6(
        receiver as *mut crate::native::component::gui::atk_stage_members::FilterStruct,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2546 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::atk_stage_members::FilterStruct::can_addon_receive_input_a4a3d446b9(
        receiver as *mut crate::native::component::gui::atk_stage_members::FilterStruct,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkUnitBase
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2547 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::atk_stage_members::FilterStruct::clear_additional_filter_addon_c3bb418e66(
        receiver as *mut crate::native::component::gui::atk_stage_members::FilterStruct,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkUnitBase
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2548 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::atk_stage_members::FilterStruct::release_filter_385db50646(
        receiver as *mut crate::native::component::gui::atk_stage_members::FilterStruct,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkUnitBase
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2549 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::atk_stage_members::FilterStruct::release_screen_frame_927d24838c(
        receiver as *mut crate::native::component::gui::atk_stage_members::FilterStruct,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2550 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::atk_stage_members::FilterStruct::release_system_filter_71940a1a72(
        receiver as *mut crate::native::component::gui::atk_stage_members::FilterStruct,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2551 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::atk_stage_members::FilterStruct::set_additional_filter_addon_cc9ee2ce16(
        receiver as *mut crate::native::component::gui::atk_stage_members::FilterStruct,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkUnitBase
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2552 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::atk_text_input_members::AtkTextInputEventInterface::get_owner_node_6388cf9e22(
        receiver as *mut crate::native::component::gui::atk_text_input_members::AtkTextInputEventInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2553 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::atk_text_input_members::AtkTextInputEventInterface::update_text_selection_d91dd79023(receiver as *mut crate::native::component::gui::atk_text_input_members::AtkTextInputEventInterface, context, (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::atk_text_input_members::TextSelectionInfo).map(|_| value(VALUE_VOID, 0)).map_err(status)
    }
    2554 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkTextInput::open_completion_590d6fe237(
        receiver as *mut crate::native::component::gui::AtkTextInput,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2555 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkTextNode::apply_text_flow_6a490f0665(
        receiver as *mut crate::native::component::gui::AtkTextNode,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2556 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkTextNode::build_font_cache_4de00620c0(
        receiver as *mut crate::native::component::gui::AtkTextNode,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2557 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkTextNode::free_font_cache_7f3c44ef13(
        receiver as *mut crate::native::component::gui::AtkTextNode,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2558 => {
      if args.len() != 6 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkTextNode::get_text_draw_size_c3f8ae6ce9(
        receiver as *mut crate::native::component::gui::AtkTextNode,
        context,
        (check(args, 0, 11, 8)?) as *mut u16,
        (check(args, 1, 11, 8)?) as *mut u16,
        (check(args, 2, 11, 8)?) as *mut u8,
        (check(args, 3, 6, 32)?) as i32,
        (check(args, 4, 6, 32)?) as i32,
        (check_bool(args, 5)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2559 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkTextNode::resize_node_for_current_text_5060dfc8ec(
        receiver as *mut crate::native::component::gui::AtkTextNode,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
