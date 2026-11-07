use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x71,
      0x96,
      0x93,
      0xe2,
      0x2e,
      0x1c,
      0x4a,
      0xd2,
      0xc4,
      0x16,
      0x22,
      0xe2,
      0x31,
      0xf9,
      0xb5,
      0xc2
    ] => Some((
      1024,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd2, 0x36, 0xe7, 0xf0, 0x70, 0x0a, 0x24, 0xba, 0xcc, 0x33, 0xc9, 0xe5, 0xcd, 0x2f, 0xf9, 0x2d, 0x50, 0xa7,
            0x34, 0xcb, 0xc4, 0x2a, 0x83, 0x83, 0x24, 0x08, 0x6c, 0x0f, 0xaa, 0xd7, 0x10, 0x0c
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
      0x6a,
      0x77,
      0xb7,
      0x7e,
      0x7c,
      0x34,
      0x23,
      0x64,
      0xd2,
      0xb0,
      0x4c,
      0x1b,
      0xd0,
      0xd8,
      0x22,
      0x9b
    ] => Some((
      1025,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa6, 0x11, 0x8c, 0xfe, 0x20, 0xba, 0x91, 0xea, 0x0f, 0x11, 0x4d, 0xbf, 0x14, 0x7c, 0xf7, 0xa5, 0x22, 0x85,
            0x16, 0x8c, 0x37, 0x10, 0x9d, 0x44, 0x3f, 0x5e, 0xb6, 0x2e, 0xdc, 0x8f, 0x82, 0xbc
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
      0xbb,
      0xf5,
      0xdd,
      0xe8,
      0x14,
      0xc5,
      0x6f,
      0x84,
      0x6f,
      0x17,
      0xad,
      0x30,
      0xb9,
      0x99,
      0x78,
      0xa3
    ] => Some((
      1026,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbb, 0xea, 0x74, 0x3e, 0x1b, 0x8a, 0x94, 0x25, 0xa2, 0x0b, 0xc7, 0x86, 0x24, 0xb1, 0x46, 0x21, 0x94, 0xa3,
            0xa3, 0x40, 0xd2, 0x79, 0x81, 0xe4, 0xb7, 0xdf, 0x21, 0x31, 0x8c, 0x54, 0x16, 0x38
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
      0xd8,
      0x6c,
      0x29,
      0x22,
      0xa7,
      0x7f,
      0xe7,
      0xf6,
      0xde,
      0xbb,
      0xbd,
      0x81,
      0xf5,
      0x9c,
      0x17
    ] => Some((
      1027,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2b, 0x19, 0x9c, 0x50, 0x2f, 0x5d, 0xa2, 0x94, 0x01, 0x40, 0xab, 0x8f, 0x6c, 0x2a, 0x05, 0x53, 0x65, 0xd9,
            0x3b, 0x25, 0x54, 0x5b, 0x8e, 0xbf, 0x2e, 0xc6, 0x17, 0x5e, 0xe8, 0x7f, 0xb7, 0xc3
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
      0x5e,
      0x59,
      0xc4,
      0xc0,
      0xd0,
      0x18,
      0xef,
      0xc1,
      0x10,
      0xf0,
      0x5f,
      0xf1,
      0x38,
      0xe1,
      0x90,
      0x7e
    ] => Some((
      1028,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x86, 0xe2, 0x2c, 0x0a, 0x44, 0xf2, 0xbc, 0xcc, 0x96, 0x7b, 0x78, 0x3d, 0xab, 0x09, 0xc9, 0x9d, 0x5c, 0xc0,
            0x5a, 0x92, 0x17, 0xd8, 0xe2, 0xad, 0x67, 0x33, 0x0b, 0x23, 0x7e, 0x53, 0x20, 0xd5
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
      0x16,
      0xfa,
      0xf2,
      0xbc,
      0xe8,
      0xde,
      0xe6,
      0x97,
      0x75,
      0x95,
      0xc5,
      0xc6,
      0x9e,
      0x6a,
      0xe4,
      0x72
    ] => Some((
      1029,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa3, 0x9e, 0x68, 0x0a, 0xef, 0x46, 0x42, 0x85, 0xb5, 0x5f, 0x7a, 0x71, 0xbc, 0x4f, 0xc8, 0xd7, 0xbc, 0xf1,
            0x91, 0x86, 0x0a, 0x48, 0x7e, 0x18, 0x3d, 0xf5, 0x1a, 0x52, 0xa0, 0x4a, 0xfa, 0x12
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
      0xe0,
      0x44,
      0x4e,
      0x6f,
      0xe5,
      0x97,
      0x94,
      0xdb,
      0x98,
      0xea,
      0xe8,
      0x8c,
      0x89,
      0xc5,
      0x8d,
      0xb8
    ] => Some((
      1030,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe8, 0xd4, 0xca, 0x91, 0xfb, 0xf4, 0xa5, 0xcb, 0xe7, 0x68, 0xad, 0x66, 0xbd, 0x46, 0x05, 0x58, 0x3e, 0x20,
            0xc0, 0x67, 0x9c, 0x3d, 0xbc, 0xa5, 0x45, 0x2d, 0x73, 0x31, 0x6d, 0x16, 0xb1, 0x54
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
      0xdf,
      0xe1,
      0x2f,
      0x85,
      0x17,
      0xeb,
      0x15,
      0x1d,
      0x80,
      0x84,
      0x32,
      0x7d,
      0x28,
      0xea,
      0xba,
      0x1e
    ] => Some((
      1031,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdd, 0x8a, 0x91, 0x95, 0xc4, 0x23, 0xf0, 0xc8, 0xe9, 0x8a, 0x7f, 0x22, 0x40, 0x55, 0x8f, 0x24, 0x88, 0xb8,
            0x1b, 0xf7, 0xa3, 0x99, 0x50, 0x0e, 0x50, 0x71, 0x87, 0xc1, 0xd7, 0xdb, 0xdc, 0x24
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
      0x8a,
      0x74,
      0x7c,
      0xec,
      0x18,
      0x34,
      0x11,
      0x59,
      0x05,
      0xae,
      0x54,
      0x35,
      0x28,
      0x59,
      0x5b
    ] => Some((
      1032,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x86, 0x50, 0x2f, 0xeb, 0x33, 0xb6, 0x25, 0xbf, 0x88, 0x65, 0x3b, 0x25, 0x84, 0x79, 0x5e, 0x24, 0xf9, 0x3f,
            0x09, 0x50, 0x89, 0x7c, 0xd1, 0x76, 0xed, 0x20, 0xf4, 0x4b, 0xaf, 0x12, 0x08, 0x26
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
      0xa8,
      0x55,
      0xf6,
      0x56,
      0x8f,
      0x3a,
      0x54,
      0xea,
      0x74,
      0x38,
      0xcb,
      0x74,
      0x6c,
      0x03,
      0x59,
      0xbd
    ] => Some((
      1033,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x45, 0xc8, 0xa9, 0x33, 0xa4, 0x07, 0x1a, 0x33, 0xbc, 0x69, 0x36, 0xeb, 0xbd, 0x32, 0xbf, 0xbe, 0xab, 0x5d,
            0xf5, 0xf8, 0xbd, 0xf4, 0xed, 0x13, 0xbd, 0x45, 0x9f, 0x19, 0x8a, 0xea, 0x7a, 0x95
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
      0xfd,
      0x98,
      0x0b,
      0x33,
      0x92,
      0x53,
      0x4d,
      0x11,
      0xb9,
      0x3a,
      0x07,
      0x07,
      0xa0,
      0x25,
      0x55,
      0x74
    ] => Some((
      1034,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6e, 0x40, 0xb4, 0x80, 0x48, 0x88, 0x03, 0xba, 0xe7, 0x67, 0x7b, 0xa5, 0xec, 0xf3, 0x3e, 0x97, 0x95, 0x47,
            0x0d, 0x0d, 0x8a, 0x4e, 0xf4, 0xd8, 0x3b, 0x4d, 0x2c, 0x5e, 0x10, 0xf8, 0xdb, 0x22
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
      0x22,
      0xb0,
      0xe6,
      0x25,
      0x1a,
      0x8c,
      0x70,
      0xe4,
      0x21,
      0xc1,
      0xf6,
      0xee,
      0xf3,
      0xa1,
      0x96
    ] => Some((
      1035,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa9, 0x31, 0x6c, 0xce, 0x7b, 0x22, 0x20, 0x50, 0x24, 0x0b, 0xb4, 0x31, 0xa1, 0x1b, 0x28, 0xe0, 0x22, 0x5e,
            0xd0, 0xe6, 0x5d, 0x79, 0xe0, 0x83, 0x32, 0x98, 0xd0, 0x28, 0x3c, 0xd6, 0x07, 0xf0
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
      0xa2,
      0xbd,
      0x5c,
      0x67,
      0x93,
      0x65,
      0x9d,
      0xf0,
      0x0a,
      0x7e,
      0x7e,
      0x8f,
      0xd1,
      0xf2,
      0xc2,
      0xca
    ] => Some((
      1036,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x14, 0x8f, 0x0a, 0xff, 0x2d, 0x6d, 0x16, 0x36, 0x3e, 0x8c, 0xec, 0x5c, 0x4d, 0x1d, 0xb9, 0x46, 0x49, 0x8e,
            0x8f, 0x44, 0xbc, 0x9b, 0x3e, 0x28, 0x12, 0x35, 0xdf, 0x01, 0xcc, 0xf9, 0x0e, 0x69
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
      0xf7,
      0xe5,
      0x8b,
      0x74,
      0x6a,
      0x76,
      0x89,
      0x2a,
      0xa8,
      0xdb,
      0x25,
      0x9a,
      0x97,
      0x3c,
      0x1e,
      0xea
    ] => Some((
      1037,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x76, 0x40, 0xeb, 0xab, 0xb7, 0x79, 0x96, 0x06, 0xb5, 0x1d, 0xc7, 0x66, 0xbb, 0x3c, 0xc8, 0xfc, 0xad, 0x6a,
            0x25, 0x16, 0x22, 0x54, 0x00, 0xa8, 0xb6, 0x0b, 0xa4, 0x71, 0xa3, 0xf2, 0x41, 0x6c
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
      0x77,
      0x28,
      0x86,
      0xb0,
      0xd9,
      0xfe,
      0xb6,
      0x0e,
      0x91,
      0x18,
      0x41,
      0xfc,
      0xc2,
      0xe8,
      0xca,
      0x61
    ] => Some((
      1038,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2b, 0x86, 0xe0, 0x95, 0xba, 0x70, 0xe5, 0x28, 0x2b, 0x71, 0x70, 0x6f, 0xa0, 0xdf, 0x79, 0xd8, 0x41, 0x1c,
            0xb9, 0x2e, 0xbc, 0x94, 0xe6, 0x32, 0xee, 0x18, 0x3a, 0x9c, 0x31, 0x74, 0x03, 0x79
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
      0xf4,
      0x8b,
      0x34,
      0xc5,
      0xc8,
      0x45,
      0xa5,
      0xfd,
      0xd6,
      0x62,
      0x93,
      0x78,
      0xf1,
      0x31,
      0x35,
      0x43
    ] => Some((
      1039,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x35, 0x26, 0xb1, 0x09, 0xc9, 0x82, 0x38, 0x2c, 0x8b, 0x3f, 0xfa, 0xa7, 0x67, 0x68, 0x71, 0x87, 0x8a, 0x2d,
            0xaa, 0x87, 0x1a, 0xc2, 0x05, 0x83, 0x6b, 0x60, 0x17, 0x4e, 0x7c, 0x18, 0xe6, 0xf3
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
      0x31,
      0x2d,
      0x43,
      0x80,
      0xf4,
      0x74,
      0xb7,
      0x12,
      0x26,
      0x98,
      0x5a,
      0x5a,
      0x69,
      0xe6,
      0x3a,
      0x2d
    ] => Some((
      1040,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdc, 0xb4, 0xcf, 0x5d, 0x08, 0x11, 0x83, 0xff, 0x41, 0x40, 0x73, 0x4b, 0xac, 0x9e, 0x2e, 0x17, 0x97, 0xf4,
            0x2e, 0x1b, 0x3c, 0x1b, 0x92, 0xc1, 0x4d, 0x68, 0xca, 0x2f, 0x3f, 0xaf, 0x77, 0x90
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
      0xb3,
      0x1d,
      0x4d,
      0x43,
      0x41,
      0xf0,
      0xe9,
      0x0f,
      0x4b,
      0x22,
      0xed,
      0x2b,
      0xdc,
      0xf0,
      0x16,
      0xf8
    ] => Some((
      1041,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x92, 0x46, 0xce, 0xf4, 0x6a, 0x6b, 0x89, 0xf8, 0x77, 0xa8, 0x8a, 0xca, 0x28, 0xbf, 0x57, 0x32, 0x61, 0xdc,
            0x09, 0x32, 0xc8, 0x73, 0x7e, 0x08, 0x2a, 0xab, 0xf7, 0x95, 0xe4, 0xd2, 0x02, 0x5b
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
      0x33,
      0x04,
      0x71,
      0x05,
      0x65,
      0x02,
      0x1d,
      0x3c,
      0xbb,
      0xf2,
      0xf8,
      0xbf,
      0x5c,
      0x5c,
      0x8b,
      0xdc
    ] => Some((
      1042,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfd, 0x84, 0x07, 0x59, 0x85, 0x23, 0xda, 0xca, 0x47, 0x10, 0xa6, 0x50, 0x40, 0x13, 0xb3, 0x37, 0x85, 0xfc,
            0x23, 0xaa, 0xc1, 0x0d, 0x1d, 0x63, 0x3d, 0x2e, 0x64, 0xb4, 0x62, 0xc6, 0x36, 0x74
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
      0xce,
      0x2d,
      0x6c,
      0x95,
      0xa1,
      0x45,
      0x3b,
      0xb2,
      0x92,
      0xd6,
      0x6f,
      0x77,
      0x61,
      0x8a,
      0x39,
      0xfa
    ] => Some((
      1043,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x12, 0x35, 0x8c, 0xa1, 0xa0, 0xc0, 0x5c, 0x23, 0x46, 0x5e, 0x96, 0x05, 0x38, 0xf7, 0x91, 0x25, 0x17, 0x20,
            0x09, 0x7f, 0x13, 0xa8, 0x0b, 0x74, 0xb6, 0x30, 0x3f, 0xc6, 0x19, 0x76, 0x38, 0xf2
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
      0xf5,
      0x1c,
      0xd6,
      0x56,
      0x37,
      0x17,
      0x99,
      0x7b,
      0x5a,
      0x48,
      0x85,
      0xe6,
      0x5d,
      0xb9,
      0x59,
      0xd8
    ] => Some((
      1044,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd8, 0x44, 0xf2, 0xa2, 0x93, 0x54, 0xfd, 0x1a, 0x39, 0x82, 0x70, 0x81, 0x8b, 0xe4, 0xc2, 0x50, 0x94, 0x5f,
            0xe7, 0xa6, 0xcc, 0x6c, 0xd4, 0x00, 0x18, 0xae, 0xdd, 0xdf, 0x91, 0xd5, 0x42, 0xf9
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
      0xad,
      0xe5,
      0xb9,
      0x02,
      0x18,
      0xd6,
      0x5b,
      0xfc,
      0xd5,
      0x2e,
      0xa3,
      0x12,
      0x96,
      0xbf,
      0x5e,
      0x11
    ] => Some((
      1045,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe4, 0x25, 0xc5, 0x55, 0x24, 0x02, 0xd7, 0x1d, 0x80, 0xd0, 0xc3, 0x79, 0xe7, 0xe7, 0xce, 0x73, 0xa6, 0x22,
            0x3a, 0xa7, 0xd3, 0xe4, 0x72, 0x53, 0xae, 0xbf, 0xa9, 0x8b, 0xbc, 0xbf, 0x55, 0x2b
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
      0x3b,
      0x5c,
      0x47,
      0x25,
      0xbc,
      0x31,
      0x3c,
      0x7e,
      0x3a,
      0x69,
      0xa2,
      0x37,
      0xa7,
      0x9a,
      0xf0,
      0xdc
    ] => Some((
      1046,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x50, 0x41, 0xdf, 0x96, 0x86, 0xc8, 0x2d, 0x61, 0xf4, 0x2f, 0x69, 0x99, 0x64, 0xa8, 0xdb, 0x71, 0x7f, 0xa2,
            0xca, 0xd0, 0x63, 0x10, 0x90, 0xb3, 0x88, 0x28, 0xa3, 0x15, 0x2c, 0x0a, 0x46, 0xc3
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
      0x4f,
      0x19,
      0x39,
      0x28,
      0xb9,
      0x46,
      0x2a,
      0xf5,
      0xd2,
      0xd3,
      0x1c,
      0xba,
      0xa6,
      0xbf,
      0xc4,
      0xb7
    ] => Some((
      1047,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xaf, 0x9f, 0x6e, 0x70, 0xe2, 0x96, 0xb2, 0x61, 0x97, 0xde, 0xb5, 0x2d, 0xd4, 0xd5, 0x65, 0xea, 0x9f, 0x29,
            0x38, 0x80, 0x88, 0x0d, 0xf9, 0x69, 0xb5, 0x0c, 0xe2, 0x3a, 0x02, 0x5d, 0xa0, 0x0c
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
      0x20,
      0x51,
      0x21,
      0xd7,
      0x1c,
      0xde,
      0xe3,
      0xc5,
      0x4d,
      0xd5,
      0xbd,
      0xa3,
      0x74,
      0xf3,
      0x68,
      0x96
    ] => Some((
      1048,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbd, 0xfb, 0xa5, 0x4e, 0xb7, 0x4e, 0x10, 0xce, 0x70, 0x23, 0xaf, 0xe3, 0xf5, 0xd8, 0x62, 0xec, 0x83, 0x02,
            0x53, 0xe5, 0x3e, 0xda, 0xec, 0x7d, 0xd5, 0xc9, 0xe5, 0x55, 0x4f, 0x06, 0x4e, 0xc1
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
      0x07,
      0xa8,
      0xf9,
      0xfa,
      0x65,
      0x8a,
      0x66,
      0x96,
      0x53,
      0x01,
      0xd0,
      0xe6,
      0x3d,
      0x09,
      0x53,
      0xf1
    ] => Some((
      1049,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8b, 0x2a, 0x36, 0x59, 0x72, 0x7d, 0x18, 0xf7, 0xad, 0x9f, 0x1a, 0xf0, 0xe2, 0x27, 0x82, 0x9d, 0xec, 0x50,
            0xd4, 0x09, 0x2c, 0x0a, 0xa9, 0xc8, 0xde, 0x7f, 0x4b, 0x0a, 0x56, 0xf0, 0x16, 0xbd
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
      0x0b,
      0x50,
      0x31,
      0x4c,
      0x8f,
      0x59,
      0x39,
      0x9d,
      0x5f,
      0xa7,
      0xdc,
      0xa1,
      0xa9,
      0x69,
      0x18,
      0x2e
    ] => Some((
      1050,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x27, 0xcc, 0x49, 0xf9, 0x46, 0xca, 0x9b, 0x4d, 0x83, 0x45, 0xf6, 0x80, 0xaf, 0x65, 0x4e, 0x63, 0x96, 0x09,
            0x9c, 0x63, 0xcc, 0x8b, 0x3f, 0x82, 0xd3, 0xe3, 0x76, 0x9f, 0xa3, 0x27, 0x29, 0xab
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
      0x5f,
      0x15,
      0x2a,
      0xfc,
      0x91,
      0xa9,
      0x12,
      0x49,
      0x0b,
      0xe4,
      0xde,
      0x95,
      0xa7,
      0x2f,
      0x15,
      0x67
    ] => Some((
      1051,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x71, 0x9d, 0xe8, 0x04, 0x7c, 0x36, 0xe9, 0xd0, 0x23, 0xb2, 0xa7, 0xa9, 0xe4, 0x75, 0xe9, 0x32, 0x54, 0x7f,
            0x56, 0xd8, 0x6f, 0x1a, 0x83, 0x4c, 0xe9, 0x91, 0xa1, 0x4d, 0xb5, 0x6f, 0x11, 0x59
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
      0xe7,
      0xe7,
      0xaa,
      0x05,
      0x8e,
      0x29,
      0x8f,
      0x69,
      0xb9,
      0x98,
      0xee,
      0x72,
      0xc5,
      0xb3,
      0xc6,
      0x76
    ] => Some((
      1052,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x22, 0x22, 0xdc, 0x43, 0x7c, 0xe7, 0x70, 0x2c, 0xfb, 0x83, 0xaf, 0x82, 0x3f, 0x9e, 0xf4, 0x86, 0x8f, 0x22,
            0x26, 0x75, 0x7c, 0x17, 0x18, 0xf4, 0x94, 0x10, 0x57, 0x3d, 0x1d, 0x1c, 0x20, 0x40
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
      0x2d,
      0xac,
      0xae,
      0xdc,
      0x8a,
      0x4d,
      0xf3,
      0xc1,
      0x1f,
      0x73,
      0x23,
      0x54,
      0x66,
      0xff,
      0x53,
      0x9b
    ] => Some((
      1053,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x50, 0x00, 0xa4, 0x05, 0xc0, 0x32, 0x77, 0x83, 0x7e, 0x5a, 0x42, 0xe9, 0xd8, 0xac, 0x4d, 0xec, 0x8b, 0x90,
            0x3e, 0xdd, 0x7e, 0x4f, 0xf4, 0x00, 0xc6, 0xef, 0xa9, 0x3f, 0x57, 0x01, 0xa3, 0xd2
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
      0xb8,
      0x37,
      0x19,
      0xa9,
      0x2f,
      0x66,
      0x85,
      0x6a,
      0x30,
      0x57,
      0xcd,
      0x94,
      0xe8,
      0xe5,
      0x50,
      0xde
    ] => Some((
      1054,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x58, 0xba, 0xf2, 0xfd, 0xd4, 0x44, 0xbf, 0x08, 0x12, 0xac, 0x22, 0xc8, 0xdc, 0x4e, 0xa4, 0x93, 0xab, 0xfa,
            0xd8, 0xe8, 0x41, 0x0a, 0xee, 0x32, 0x08, 0x79, 0xa0, 0x74, 0x01, 0xa0, 0x33, 0x1c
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
      0xfa,
      0xba,
      0xcd,
      0x35,
      0x19,
      0x48,
      0x2d,
      0x24,
      0x15,
      0x04,
      0x48,
      0xe0,
      0x92,
      0x9e,
      0x2b,
      0x6b
    ] => Some((
      1055,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc9, 0xce, 0x94, 0x8b, 0x7b, 0xeb, 0x69, 0xbc, 0x21, 0xa6, 0x72, 0x25, 0xa6, 0x1b, 0x5c, 0xe3, 0xaf, 0xf1,
            0xc7, 0xbe, 0x49, 0x64, 0x51, 0x1c, 0x3a, 0x4f, 0x59, 0xb2, 0x20, 0xd9, 0x5f, 0x9c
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
    1024 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::graphics::scene::ResidentResourceManager::instance_719693e22e(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    1025 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::Terrain::create_terrain_plates_6a77b77e7c(
        receiver as *mut crate::native::client::graphics::scene::Terrain,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1026 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::Terrain::create_vertical_fog_plates_bbf5dde814(
        receiver as *mut crate::native::client::graphics::scene::Terrain,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1027 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::Terrain::create_water_plates_e8d86c2922(
        receiver as *mut crate::native::client::graphics::scene::Terrain,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1028 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::Terrain::load_grass_5e59c4c0d0(
        receiver as *mut crate::native::client::graphics::scene::Terrain,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1029 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::Terrain::load_tile_models_16faf2bce8(
        receiver as *mut crate::native::client::graphics::scene::Terrain,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1030 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::VfxObject::update_e0444e6fe5(
        receiver as *mut crate::native::client::graphics::scene::VfxObject,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32),
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1031 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::Weapon::create_dfe12f8517(
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::scene::WeaponCreateInfo
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1032 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::Weapon::ctor_458a747cec(
        receiver as *mut crate::native::client::graphics::scene::Weapon,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1033 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::Weapon::initialize_a855f6568f(
        receiver as *mut crate::native::client::graphics::scene::Weapon,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::scene::WeaponCreateInfo
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1034 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::graphics::scene::World::instance_fd980b3392(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    1035 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::Singleton::dtor_8022b0e625(
        receiver as *mut crate::native::client::graphics::Singleton,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1036 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::FileSceneTimelineDescription::get_c010_data_a2bd5c6793(
        receiver as *mut crate::native::client::layout_engine::FileSceneTimelineDescription,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1037 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::group::SGActionController::set_rotation_f7e58b746a(
        receiver as *mut crate::native::client::layout_engine::group::SGActionController,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::layout_engine::ILayoutInstance,
        (check(args, 1, 11, 8)?) as *mut crate::native::interop::framework::Quaternion
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1038 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::group::SGActionController::set_scale_772886b0d9(
        receiver as *mut crate::native::client::layout_engine::group::SGActionController,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::layout_engine::ILayoutInstance,
        (check(args, 1, 11, 8)?) as *mut crate::native::interop::framework::Vector3
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1039 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::group::SGActionController::set_transform_f48b34c5c8(
        receiver as *mut crate::native::client::layout_engine::group::SGActionController,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::layout_engine::ILayoutInstance,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::layout_engine::Transform
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1040 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::group::SGActionController::set_translation_312d4380f4(
        receiver as *mut crate::native::client::layout_engine::group::SGActionController,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::layout_engine::ILayoutInstance,
        (check(args, 1, 11, 8)?) as *mut crate::native::interop::framework::Vector3
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1041 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::group::SGActionController::tick_b31d4d4341(
        receiver as *mut crate::native::client::layout_engine::group::SGActionController,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1042 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::group::SGTransformActionController::load_from_file_3304710565(
        receiver as *mut crate::native::client::layout_engine::group::SGTransformActionController,
        context,
        (check(args, 0, 11, 8)?) as *mut u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1043 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::group::SharedGroupLayoutInstance::get_object_stain_color_by_index_ce2d6c95a1(context, (check(args, 0, 1, 8)?) as u8).map(|result| value(VALUE_ADDRESS, result as u64)).map_err(status)
    }
    1044 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::group::SharedGroupLayoutInstance::init_animation_handlers_f51cd65637(
        receiver as *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1045 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::group::SharedGroupLayoutInstance::init_timelines_ade5b90218(
        receiver as *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1046 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::group::SharedGroupLayoutInstance::is_timeline_index_valid_3b5c4725bc(
        receiver as *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1047 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::group::SharedGroupLayoutInstance::is_timeline_playing_4f193928b9(
        receiver as *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1048 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::group::SharedGroupLayoutInstance::play_timeline_205121d71c(
        receiver as *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1049 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::group::SharedGroupLayoutInstance::reapply_stain_07a8f9fa65(
        receiver as *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1050 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::group::SharedGroupLayoutInstance::stop_timeline_0b50314c8f(
        receiver as *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1051 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::group::TimeLineContainer::find_instance_by_sub_id_5f152afc91(
        receiver as *mut crate::native::client::layout_engine::group::TimeLineContainer,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1052 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::apply_stain_e7e7aa058e(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::ByteColor
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1053 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::create_primary_2dacaedc8a(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::layout_engine::Transform,
        (check(args, 1, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1054 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::create_secondary_b83719a92f(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1055 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::layout_engine::ILayoutInstance::deinit_fabacd3519(
        receiver as *mut crate::native::client::layout_engine::ILayoutInstance,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
