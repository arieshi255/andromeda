use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x00,
      0xc6,
      0xdd,
      0x59,
      0x6d,
      0xd4,
      0xaa,
      0x76,
      0xf6,
      0x7a,
      0x43,
      0x0e,
      0xd6,
      0xb2,
      0xb3,
      0x6d
    ] => Some((
      1728,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf4, 0x4e, 0xa2, 0xfa, 0x4c, 0xd7, 0x45, 0x00, 0x74, 0xcb, 0x6a, 0x75, 0xc1, 0xc0, 0x50, 0x9c, 0xb3, 0xe2,
            0x37, 0x9f, 0x01, 0x1d, 0x98, 0x78, 0x93, 0x15, 0x41, 0xc7, 0x50, 0xca, 0x4e, 0x06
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
      0xff,
      0x1f,
      0xfb,
      0x94,
      0xe9,
      0x9c,
      0x02,
      0x5d,
      0x8b,
      0x09,
      0x87,
      0x13,
      0x77,
      0x5d,
      0xcd
    ] => Some((
      1729,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7c, 0xff, 0x9d, 0xae, 0x63, 0x0d, 0x6a, 0xd6, 0x2f, 0x49, 0x67, 0x08, 0x00, 0x00, 0x39, 0x4c, 0x45, 0xd6,
            0x77, 0xba, 0xd1, 0x1e, 0x2b, 0xc5, 0xb7, 0x35, 0x8d, 0x3f, 0xa4, 0xd7, 0xa6, 0x4a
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
      0xc2,
      0x4f,
      0x07,
      0xcb,
      0x1e,
      0x83,
      0x19,
      0x3d,
      0x27,
      0xec,
      0xc0,
      0xa6,
      0x11,
      0x4a,
      0xd6,
      0x6c
    ] => Some((
      1730,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfb, 0x57, 0x17, 0x9a, 0x5a, 0xec, 0x8a, 0xc8, 0x8e, 0x3d, 0x71, 0x92, 0x01, 0xfb, 0xa3, 0xaa, 0x5c, 0xd9,
            0x64, 0x8a, 0xb1, 0x9e, 0x1a, 0x24, 0x84, 0xe9, 0x94, 0xe4, 0x6b, 0xcd, 0xab, 0x91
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
      0xa8,
      0xc3,
      0x99,
      0xe7,
      0x65,
      0x35,
      0x4d,
      0xcb,
      0x24,
      0x16,
      0x13,
      0xb6,
      0x74,
      0xdd,
      0x98,
      0xfd
    ] => Some((
      1731,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x35, 0xea, 0xd8, 0xe5, 0xae, 0xf8, 0x43, 0xaf, 0x8f, 0x24, 0x3a, 0xb4, 0x4d, 0x45, 0x38, 0xc6, 0xb6, 0xf9,
            0xb8, 0x9d, 0x04, 0x82, 0x75, 0xaa, 0x9f, 0xb2, 0xf1, 0xde, 0x02, 0x4d, 0x6b, 0x5c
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
      0x40,
      0xf4,
      0xe8,
      0xe2,
      0x37,
      0x8b,
      0x6d,
      0xb9,
      0xb2,
      0x1e,
      0x69,
      0x02,
      0x94,
      0x76,
      0xbf
    ] => Some((
      1732,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x42, 0x52, 0x2c, 0x1e, 0x0a, 0xfd, 0xa6, 0x40, 0xb3, 0x47, 0x71, 0x00, 0x2c, 0x5e, 0x6d, 0x4f, 0x1c, 0x98,
            0x7f, 0x0d, 0xa3, 0x97, 0x6c, 0x77, 0xa4, 0x17, 0x87, 0xda, 0xdb, 0x84, 0x8d, 0x1d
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
      0x71,
      0xc8,
      0x95,
      0x9d,
      0x89,
      0xea,
      0x48,
      0x94,
      0x62,
      0xea,
      0xb5,
      0x20,
      0x37,
      0xa9,
      0xbc,
      0x78
    ] => Some((
      1733,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x36, 0x17, 0x5c, 0x7c, 0xe2, 0x55, 0x5b, 0x2c, 0x26, 0xa1, 0x4b, 0xb2, 0x25, 0x10, 0x51, 0x91, 0x3c, 0x75,
            0xc3, 0x16, 0x77, 0x75, 0x98, 0xc6, 0xcd, 0x98, 0x9c, 0x20, 0xb8, 0x26, 0xaf, 0x16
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
      0x7d,
      0xbb,
      0x39,
      0xdb,
      0x3e,
      0x7d,
      0xb4,
      0xd6,
      0xd0,
      0xe9,
      0x16,
      0x85,
      0xe6,
      0x51,
      0x8d,
      0xfb
    ] => Some((
      1734,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x86, 0xe0, 0x1b, 0xa7, 0x5e, 0x56, 0x26, 0x25, 0x5a, 0x31, 0x3d, 0x36, 0x68, 0x1d, 0x49, 0x03, 0xc2, 0x92,
            0x67, 0x99, 0xb8, 0xec, 0x78, 0x63, 0xab, 0x69, 0x49, 0x9f, 0x92, 0xe6, 0x7a, 0xb6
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
      0x95,
      0xde,
      0x1a,
      0x8a,
      0x6e,
      0x06,
      0xee,
      0x59,
      0x05,
      0x57,
      0x86,
      0x88,
      0x46,
      0x59,
      0x00,
      0xe5
    ] => Some((
      1735,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x65, 0x6a, 0x87, 0xd4, 0xec, 0x61, 0x49, 0x31, 0x1f, 0xea, 0xfa, 0x99, 0x3f, 0xdd, 0xee, 0xae, 0xd7, 0x0a,
            0x99, 0x10, 0x82, 0x94, 0xbc, 0x65, 0xfd, 0x69, 0x9b, 0x84, 0x2f, 0xa7, 0xde, 0x19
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
      0x29,
      0x8f,
      0xf2,
      0xa1,
      0xf7,
      0x92,
      0x3d,
      0xcf,
      0x1c,
      0x14,
      0x3c,
      0x25,
      0xca,
      0x55,
      0xaa,
      0xdd
    ] => Some((
      1736,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xac, 0xbb, 0xbc, 0x67, 0xda, 0x2e, 0xf6, 0x1f, 0xc8, 0x98, 0x89, 0x99, 0xde, 0x36, 0xf2, 0xeb, 0x98, 0xf0,
            0xfd, 0x4a, 0x26, 0x48, 0x9b, 0xb4, 0xf9, 0x4a, 0x6f, 0x84, 0xc5, 0xb5, 0xaf, 0x90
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
      0x41,
      0x84,
      0x96,
      0x65,
      0x38,
      0x88,
      0x34,
      0xfe,
      0xa5,
      0xac,
      0xec,
      0x4d,
      0x02,
      0xcb,
      0xbe,
      0x55
    ] => Some((
      1737,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf2, 0x04, 0x08, 0xb9, 0xa5, 0x6e, 0x8a, 0xa4, 0xbb, 0xce, 0xe3, 0xbf, 0x5d, 0xd2, 0xa6, 0xae, 0x0b, 0x72,
            0x95, 0x3e, 0xc6, 0xa1, 0x25, 0x72, 0xfe, 0xb3, 0x25, 0x16, 0x1e, 0xa9, 0xc5, 0x74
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
      0xe2,
      0xce,
      0x65,
      0xb7,
      0x16,
      0x3a,
      0x21,
      0xab,
      0x72,
      0x4f,
      0xb8,
      0xb8,
      0x2a,
      0xee,
      0xa4,
      0x5b
    ] => Some((
      1738,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6e, 0xfa, 0xac, 0x62, 0x5c, 0x18, 0x13, 0xb4, 0x23, 0xef, 0xcb, 0xe6, 0xbb, 0xd4, 0xaf, 0xbe, 0xc3, 0xb1,
            0x6d, 0x01, 0xfb, 0xa2, 0xb9, 0x06, 0x18, 0x8b, 0x32, 0x9b, 0xa5, 0x7e, 0x84, 0x04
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
      0x38,
      0xad,
      0xbe,
      0x46,
      0xbf,
      0x0b,
      0x6b,
      0x87,
      0xa5,
      0x95,
      0x10,
      0x16,
      0x1a,
      0xb3,
      0x30,
      0xd3
    ] => Some((
      1739,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x04, 0x8b, 0x32, 0x80, 0x12, 0x3a, 0xf1, 0x8e, 0x9f, 0x37, 0xfe, 0xd4, 0x41, 0x26, 0x16, 0xb1, 0xac, 0xda,
            0xd7, 0x7e, 0x5f, 0x04, 0xb1, 0xaf, 0x59, 0xcc, 0xd1, 0xe6, 0x65, 0xb0, 0x75, 0x42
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
      0x03,
      0xa1,
      0x75,
      0x25,
      0xa6,
      0x8f,
      0xbf,
      0x12,
      0xd4,
      0xc4,
      0xc6,
      0xcc,
      0xf7,
      0xa5,
      0xe7,
      0x19
    ] => Some((
      1740,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4d, 0xbe, 0x3f, 0xf7, 0x8a, 0xd7, 0x0a, 0x15, 0xee, 0x1f, 0x6a, 0x01, 0xc1, 0x57, 0xe7, 0x6d, 0x74, 0x97,
            0x17, 0x84, 0x36, 0xbe, 0x5b, 0x2e, 0xf7, 0xaa, 0x23, 0xe9, 0x4e, 0xf7, 0x66, 0xcf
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
      0x8f,
      0x06,
      0xd8,
      0xcf,
      0x9a,
      0x37,
      0x0a,
      0x0d,
      0x8a,
      0x09,
      0x53,
      0x88,
      0x22,
      0xf9,
      0xe1,
      0x83
    ] => Some((
      1741,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb5, 0xea, 0xad, 0x6c, 0x41, 0x62, 0xcf, 0xba, 0x26, 0x4b, 0x4e, 0x71, 0x43, 0x38, 0xfa, 0xb1, 0x11, 0x30,
            0x99, 0xfe, 0x69, 0xa6, 0x3e, 0x28, 0xa3, 0x2a, 0x0b, 0x97, 0x23, 0xf5, 0x00, 0x15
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
      0x21,
      0x25,
      0x67,
      0x70,
      0x35,
      0x40,
      0x22,
      0x00,
      0xb4,
      0x9c,
      0x5e,
      0x1a,
      0x76,
      0xa2,
      0xe6,
      0xc5
    ] => Some((
      1742,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x26, 0x36, 0x7d, 0x6e, 0x5f, 0x67, 0xaa, 0x4e, 0x6f, 0x12, 0xb9, 0x39, 0x6b, 0x67, 0x4c, 0x32, 0x38, 0xec,
            0xe9, 0x8d, 0x02, 0xb7, 0xce, 0xc1, 0xf4, 0x60, 0x51, 0x5f, 0x09, 0x66, 0x34, 0x42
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
      0xd6,
      0xc6,
      0x77,
      0x11,
      0x94,
      0x84,
      0xb5,
      0x6a,
      0xf3,
      0xe5,
      0x97,
      0x83,
      0xc1,
      0x61,
      0xb3,
      0xb1
    ] => Some((
      1743,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x62, 0x5c, 0x6d, 0x40, 0xd2, 0x8b, 0x6b, 0xcf, 0x1c, 0x58, 0x5d, 0x85, 0x95, 0x50, 0x13, 0x9c, 0x1a, 0x26,
            0xc8, 0x3a, 0xef, 0x5c, 0x22, 0x71, 0xe8, 0x8f, 0xc7, 0xc2, 0xdb, 0x36, 0xc5, 0x7b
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
      0x8a,
      0xff,
      0x3f,
      0xb0,
      0xaa,
      0x66,
      0xb6,
      0xc4,
      0x67,
      0x5a,
      0x3e,
      0x8f,
      0xf2,
      0x51,
      0x50,
      0x86
    ] => Some((
      1744,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd1, 0x88, 0x60, 0x51, 0x00, 0x44, 0x69, 0x46, 0xac, 0x4a, 0x7b, 0x2e, 0xcb, 0x9c, 0x5c, 0x92, 0xe7, 0x15,
            0x31, 0x64, 0xb9, 0x17, 0x00, 0xe6, 0x0f, 0xd2, 0xf9, 0xd0, 0xcf, 0x76, 0xee, 0x7f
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
      0xfc,
      0xad,
      0x22,
      0x3d,
      0xa6,
      0xf0,
      0xcc,
      0xd4,
      0xf8,
      0x0d,
      0x9d,
      0xd8,
      0x9e,
      0xd6,
      0x17,
      0x4f
    ] => Some((
      1745,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5b, 0x77, 0xba, 0xda, 0xc4, 0x62, 0x4e, 0x59, 0x61, 0xf9, 0x94, 0x26, 0xdc, 0xa5, 0x9a, 0x9d, 0xa3, 0x94,
            0xc8, 0xdd, 0x9e, 0x7f, 0xdf, 0x0b, 0xa2, 0xf1, 0xea, 0x51, 0xad, 0x61, 0x35, 0x8b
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
      0xf7,
      0x47,
      0xf0,
      0xe9,
      0x9e,
      0xbf,
      0x5b,
      0x2d,
      0x69,
      0xca,
      0x44,
      0xc8,
      0x0e,
      0x99,
      0xaf,
      0x70
    ] => Some((
      1746,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x63, 0xda, 0xd0, 0x58, 0x6a, 0x05, 0x38, 0x46, 0xa2, 0xfc, 0x86, 0xfc, 0xd2, 0xbf, 0x5c, 0x59, 0x7e, 0xd4,
            0x9e, 0x2e, 0x96, 0xaf, 0xbb, 0x53, 0x15, 0xed, 0xd4, 0xe9, 0x3d, 0xc8, 0x6a, 0x3d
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
      0x7c,
      0x7a,
      0xe9,
      0xe2,
      0x6a,
      0x13,
      0x27,
      0x15,
      0x86,
      0x52,
      0x26,
      0x35,
      0x8c,
      0x04,
      0xa6,
      0xf3
    ] => Some((
      1747,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x65, 0x07, 0x4d, 0xf8, 0x4c, 0xf5, 0x2b, 0xe8, 0x1f, 0x4f, 0x80, 0x27, 0xfd, 0x6c, 0x9d, 0xc9, 0xbe, 0x37,
            0x05, 0x23, 0x31, 0x95, 0xc4, 0xd3, 0xf5, 0x9f, 0xfe, 0x1f, 0x17, 0x7b, 0xfa, 0x6d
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
      0xda,
      0x64,
      0xdf,
      0x94,
      0x58,
      0x9e,
      0x69,
      0x65,
      0x20,
      0x23,
      0x2e,
      0x43,
      0x98,
      0x2e,
      0x2b,
      0x3f
    ] => Some((
      1748,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xeb, 0xe2, 0x23, 0x0f, 0xb4, 0x43, 0xd3, 0x8b, 0xeb, 0xb3, 0xab, 0x1e, 0x74, 0x93, 0x8b, 0x9c, 0x98, 0x76,
            0x04, 0x2a, 0xed, 0x9c, 0x38, 0xc8, 0x1b, 0xc5, 0x07, 0x0e, 0x58, 0xa8, 0x29, 0xee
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
      0x85,
      0xdd,
      0xf4,
      0x9f,
      0x39,
      0x44,
      0x0a,
      0x52,
      0x2e,
      0xcc,
      0x19,
      0x92,
      0x9b,
      0xc9,
      0x57,
      0x8b
    ] => Some((
      1749,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbd, 0xe9, 0x9c, 0x69, 0x1a, 0x5e, 0x56, 0x97, 0xf5, 0x92, 0xd1, 0x82, 0xf3, 0x52, 0x12, 0x8c, 0x21, 0x29,
            0xf6, 0xcb, 0x9b, 0x77, 0xfc, 0xfb, 0x61, 0xce, 0x4f, 0xa8, 0xa7, 0x45, 0x88, 0x64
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
      0x0f,
      0x79,
      0x16,
      0x27,
      0x92,
      0xca,
      0xa1,
      0x74,
      0x54,
      0xda,
      0x78,
      0xac,
      0x42,
      0x0e,
      0x22,
      0x2d
    ] => Some((
      1750,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2c, 0xce, 0x9a, 0x45, 0x0f, 0xfa, 0xaf, 0x04, 0x12, 0x3a, 0x14, 0xc8, 0x8e, 0x03, 0x98, 0xc2, 0xde, 0x55,
            0xd1, 0x4b, 0x91, 0xd2, 0x8d, 0x7e, 0x4d, 0x9d, 0x4b, 0xd8, 0xff, 0x75, 0xfa, 0x96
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
      0xe8,
      0x26,
      0x61,
      0xc7,
      0x31,
      0x31,
      0xd8,
      0xe4,
      0x6d,
      0x75,
      0x0d,
      0x8a,
      0x0c,
      0x56,
      0xcd,
      0x90
    ] => Some((
      1751,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5c, 0x1a, 0x22, 0xed, 0xbd, 0x25, 0x17, 0xc4, 0xfc, 0xb4, 0xb5, 0x54, 0x52, 0xd1, 0x36, 0x40, 0x31, 0xc5,
            0x0c, 0xa2, 0xd5, 0x35, 0x9b, 0x39, 0x82, 0x8e, 0x5a, 0x6b, 0xa3, 0x98, 0x0e, 0x54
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
      0x5e,
      0x7e,
      0xad,
      0x20,
      0x97,
      0xe4,
      0xd5,
      0xa9,
      0x15,
      0x32,
      0x4b,
      0x4e,
      0xc4,
      0x64,
      0xbb,
      0x07
    ] => Some((
      1752,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x67, 0x31, 0x84, 0xcc, 0x5f, 0xb4, 0x9f, 0x28, 0xe7, 0x88, 0x70, 0xff, 0x0e, 0x0e, 0x5b, 0x1e, 0xf4, 0x1b,
            0xc6, 0x66, 0xf9, 0x83, 0x13, 0x5d, 0xce, 0xa8, 0xf4, 0x54, 0x1d, 0xde, 0x7a, 0x85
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
      0x33,
      0xdb,
      0xf2,
      0x06,
      0x42,
      0x92,
      0xc3,
      0x4e,
      0x0f,
      0xc5,
      0x9f,
      0xbf,
      0x09,
      0xed,
      0x4c,
      0x6e
    ] => Some((
      1753,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x44, 0x88, 0xc8, 0x3e, 0xb8, 0x78, 0x13, 0x44, 0xfb, 0x8b, 0x94, 0xe1, 0xd1, 0xf9, 0x35, 0xdb, 0xf3, 0x9d,
            0xdd, 0x70, 0xf0, 0x1d, 0x4c, 0x1a, 0xf5, 0xf2, 0xd4, 0x45, 0x89, 0x44, 0x10, 0x25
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
      0x50,
      0x6a,
      0xa5,
      0xa0,
      0xa7,
      0x58,
      0xfd,
      0xd6,
      0xeb,
      0x90,
      0x97,
      0xf1,
      0x62,
      0x80,
      0xfd,
      0x2d
    ] => Some((
      1754,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x86, 0x03, 0xd9, 0xa5, 0x0c, 0x6f, 0xaf, 0xa0, 0x0a, 0x5e, 0x4f, 0x35, 0x44, 0x06, 0x9e, 0x66, 0x83, 0x56,
            0x4a, 0xbf, 0x55, 0xb0, 0x06, 0x90, 0x34, 0xa2, 0xf0, 0xcd, 0xdd, 0x15, 0xf1, 0x51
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
      0xa9,
      0x6b,
      0x17,
      0xe7,
      0xdd,
      0xe8,
      0x0c,
      0x5b,
      0x51,
      0x81,
      0xcd,
      0xbf,
      0x92,
      0x09,
      0x70,
      0x12
    ] => Some((
      1755,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xff, 0xa8, 0x3b, 0x52, 0x40, 0x46, 0xb7, 0x7e, 0xaf, 0x78, 0x5e, 0x48, 0xae, 0xbc, 0x30, 0xf9, 0x0c, 0x0a,
            0x92, 0x22, 0xba, 0x97, 0x87, 0x64, 0x99, 0xec, 0xd4, 0x6d, 0xd9, 0x98, 0xa1, 0xf7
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
      0xa1,
      0x75,
      0x80,
      0x1c,
      0x94,
      0x07,
      0x6c,
      0x08,
      0xae,
      0x22,
      0x25,
      0x67,
      0x1b,
      0xad,
      0x41,
      0x52
    ] => Some((
      1756,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x55, 0x06, 0x5d, 0xb1, 0x7c, 0x01, 0xd2, 0x0d, 0x4a, 0xb0, 0xec, 0x3a, 0xbd, 0xca, 0x4a, 0xa0, 0x18, 0xcc,
            0x0f, 0x9f, 0x1e, 0x16, 0xba, 0xa5, 0x37, 0x98, 0x5e, 0x88, 0x76, 0x1f, 0x29, 0x51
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
      0xcd,
      0xb0,
      0x3f,
      0xbe,
      0x3f,
      0xa4,
      0xa0,
      0x76,
      0xa1,
      0xe8,
      0x69,
      0xf0,
      0x94,
      0x18,
      0xf8,
      0x7c
    ] => Some((
      1757,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2c, 0xf4, 0xad, 0x64, 0x1a, 0x6a, 0x0c, 0xd2, 0x71, 0x2f, 0x24, 0x14, 0xb6, 0x81, 0xd1, 0x14, 0x7a, 0x06,
            0x06, 0x9f, 0x31, 0x2b, 0x3b, 0xea, 0xb0, 0x4c, 0x06, 0x55, 0xa4, 0xfe, 0xf8, 0xdd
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
      0xed,
      0x70,
      0xa2,
      0x33,
      0xe0,
      0xbf,
      0xf3,
      0xad,
      0x10,
      0x21,
      0x73,
      0x91,
      0xfc,
      0x9d,
      0xcb,
      0xee
    ] => Some((
      1758,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8d, 0x35, 0x6b, 0x56, 0x2b, 0x66, 0x92, 0xb3, 0x83, 0xe5, 0x43, 0x73, 0x3c, 0xa5, 0x7b, 0x2c, 0xeb, 0x64,
            0x6c, 0x9f, 0x47, 0x7e, 0xe5, 0x74, 0xe6, 0x7a, 0x8f, 0x96, 0x9f, 0x5d, 0x5b, 0x33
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
      0x7f,
      0xb3,
      0x52,
      0x5c,
      0x66,
      0x87,
      0xec,
      0x08,
      0xdd,
      0xd9,
      0x60,
      0x80,
      0x79,
      0x20,
      0x79
    ] => Some((
      1759,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x05, 0x3a, 0x90, 0x22, 0x33, 0x16, 0xe4, 0xf9, 0xf6, 0xb0, 0xd8, 0x39, 0x52, 0xbb, 0x72, 0x92, 0xbe, 0xa9,
            0x23, 0x1c, 0x7e, 0x2f, 0x20, 0x69, 0x1e, 0x77, 0xf6, 0x55, 0x00, 0x34, 0xaf, 0x3b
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
    1728 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::AchievementListModule::is_watchlist_full_00c6dd596d(
        receiver as *mut crate::native::client::ui::misc::AchievementListModule,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1729 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::AchievementListModule::remove_from_watchlist_5bff1ffb94(
        receiver as *mut crate::native::client::ui::misc::AchievementListModule,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1730 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::AchievementListModule::update_watchlist_count_c24f07cb1e(
        receiver as *mut crate::native::client::ui::misc::AchievementListModule,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1731 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::AcquaintanceModule::clear_tell_history_a8c399e765(
        receiver as *mut crate::native::client::ui::misc::AcquaintanceModule,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1732 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::AcquaintanceModule::get_tell_history_e340f4e8e2(
        receiver as *mut crate::native::client::ui::misc::AcquaintanceModule,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1733 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::AddonConfig::apply_hud_layout_71c8959d89(
        receiver as *mut crate::native::client::ui::misc::AddonConfig,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1734 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::AddonConfig::change_hud_layout_7dbb39db3e(
        receiver as *mut crate::native::client::ui::misc::AddonConfig,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check_bool(args, 1)?) as u8,
        (check_bool(args, 2)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1735 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::AddonConfig::contains_data_set_95de1a8a6e(
        receiver as *mut crate::native::client::ui::misc::AddonConfig,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1736 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::AddonConfig::get_or_create_data_set_298ff2a1f7(
        receiver as *mut crate::native::client::ui::misc::AddonConfig,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1737 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::AddonConfig::switch_to_data_set_4184966538(
        receiver as *mut crate::native::client::ui::misc::AddonConfig,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1738 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::AddonConfig::switch_to_default_set_e2ce65b716(
        receiver as *mut crate::native::client::ui::misc::AddonConfig,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1739 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::AozNoteModule::has_active_set_custom_name_38adbe46bf(
        receiver as *mut crate::native::client::ui::misc::AozNoteModule,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1740 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::AozNoteModule::load_active_set_hot_bars_03a17525a6(
        receiver as *mut crate::native::client::ui::misc::AozNoteModule,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1741 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::AozNoteModule::save_active_set_hot_bars_8f06d8cf9a(
        receiver as *mut crate::native::client::ui::misc::AozNoteModule,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1742 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::BannerHelper::banner_data__apply_banner_module_entry_2125677035(
        receiver as *mut crate::native::client::ui::misc::BannerHelper,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::ui::BannerData,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::ui::misc::BannerModuleEntry
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1743 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::BannerHelper::banner_gear_data__apply_class_job_id_and_gear_visibility_from_gearset_d6c6771194(receiver as *mut crate::native::client::ui::misc::BannerHelper, context, (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::misc::BannerGearData).map(|_| value(VALUE_VOID, 0)).map_err(status)
    }
    1744 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::BannerHelper::banner_gear_data__apply_gear_from_gearset_8aff3fb0aa(
        receiver as *mut crate::native::client::ui::misc::BannerHelper,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::misc::BannerGearData
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1745 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::BannerHelper::banner_gear_data__update_gearset_checksum_fcad223da6(
        receiver as *mut crate::native::client::ui::misc::BannerHelper,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::misc::BannerGearData
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1746 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::BannerHelper::banner_module_entry__apply_banner_data_f747f0e99e(
        receiver as *mut crate::native::client::ui::misc::BannerHelper,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::misc::BannerModuleEntry,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::game::ui::BannerData
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1747 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::BannerHelper::banner_module_entry__apply_chara_card_data_7c7ae9e26a(
        receiver as *mut crate::native::client::ui::misc::BannerHelper,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::misc::BannerModuleEntry,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::game::ui::CharaCardData
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1748 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::BannerHelper::banner_module_entry__apply_default_banner_preset_da64df9458(
        receiver as *mut crate::native::client::ui::misc::BannerHelper,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::misc::BannerModuleEntry,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::ui::misc::DefaultBannerPreset
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1749 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::BannerHelper::banner_module_entry__apply_race_gender_height_tribe_85ddf49f39(
        receiver as *mut crate::native::client::ui::misc::BannerHelper,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::misc::BannerModuleEntry,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::game::character::Character
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1750 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::BannerHelper::banner_module_entry__is_character_data_outdated_0f79162792(
        receiver as *mut crate::native::client::ui::misc::BannerHelper,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::misc::BannerModuleEntry,
        (check_bool(args, 1)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1751 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::BannerHelper::banner_module_entry__is_current_chara_card_banner_outdated_e82661c731(receiver as *mut crate::native::client::ui::misc::BannerHelper, context, (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::misc::BannerModuleEntry, (check_bool(args, 1)?) as u8).map(|result| result as u64).map_err(status).and_then(bool_result)
    }
    1752 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::BannerHelper::chara_card_data__apply_chara_view_character_data_5e7ead2097(
        receiver as *mut crate::native::client::ui::misc::BannerHelper,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::ui::CharaCardData,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::ui::misc::CharaViewCharacterData
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1753 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::BannerHelper::chara_card_data__apply_chara_view_character_data_and_banner_module_entry_33dbf20642(receiver as *mut crate::native::client::ui::misc::BannerHelper, context, (check(args, 0, 11, 8)?) as *mut crate::native::client::game::ui::CharaCardData, (check(args, 1, 11, 8)?) as *mut crate::native::client::ui::misc::CharaViewCharacterData, (check(args, 2, 11, 8)?) as *mut crate::native::client::ui::misc::BannerModuleEntry).map(|_| value(VALUE_VOID, 0)).map_err(status)
    }
    1754 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::BannerHelper::chara_view_character_data__apply_chara_card_data_506aa5a0a7(
        receiver as *mut crate::native::client::ui::misc::BannerHelper,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::misc::CharaViewCharacterData,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::game::ui::CharaCardData
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1755 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::BannerHelper::exported_portrait_data__apply_banner_module_entry_a96b17e7dd(
        receiver as *mut crate::native::client::ui::misc::BannerHelper,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::misc::ExportedPortraitData,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::ui::misc::BannerModuleEntry
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1756 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::BannerHelper::has_chara_card_created_a175801c94(
        receiver as *mut crate::native::client::ui::misc::BannerHelper,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1757 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::BannerHelper::has_current_banner_data_cdb03fbe3f(
        receiver as *mut crate::native::client::ui::misc::BannerHelper,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1758 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::BannerHelper::has_current_chara_card_ed70a233e0(
        receiver as *mut crate::native::client::ui::misc::BannerHelper,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1759 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::BannerHelper::request_current_banner_data_f77fb3525c(
        receiver as *mut crate::native::client::ui::misc::BannerHelper,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
