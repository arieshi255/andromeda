use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x48,
      0x3b,
      0xc1,
      0x7a,
      0xed,
      0x59,
      0x51,
      0x6e,
      0xf8,
      0x48,
      0x34,
      0x14,
      0x11,
      0x4f,
      0x84,
      0x54
    ] => Some((
      1536,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x56, 0x60, 0xe3, 0xd7, 0x98, 0xbe, 0xf8, 0xa7, 0x11, 0xcc, 0xb1, 0x9f, 0xd2, 0x48, 0x07, 0xee, 0xcd, 0x6e,
            0xb2, 0x94, 0xe3, 0xb3, 0x6d, 0xc9, 0xd4, 0xff, 0xba, 0x92, 0xc0, 0x29, 0xee, 0x26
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
      0x39,
      0xd8,
      0x26,
      0xcf,
      0xcf,
      0x1f,
      0xf4,
      0xd3,
      0xb7,
      0xcb,
      0xce,
      0xef,
      0xfe,
      0xf1,
      0x7e
    ] => Some((
      1537,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x73, 0x54, 0x4b, 0x7e, 0x91, 0x44, 0xcd, 0xa9, 0x71, 0xa5, 0xb0, 0x99, 0xab, 0xb5, 0xf4, 0xec, 0xdd, 0x3f,
            0x6f, 0x33, 0xfe, 0x34, 0x91, 0x98, 0xe9, 0xd7, 0x39, 0xa5, 0x15, 0x32, 0x3f, 0xe3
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
      0x59,
      0x21,
      0x33,
      0x80,
      0xc5,
      0x00,
      0x2b,
      0x8b,
      0xec,
      0x46,
      0x2b,
      0xb6,
      0xe9,
      0xf2,
      0x13,
      0xf2
    ] => Some((
      1538,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1d, 0xbf, 0x74, 0x48, 0xa6, 0xa9, 0x7e, 0xd7, 0x2a, 0x5c, 0xb2, 0xbe, 0xbf, 0x9c, 0x0f, 0x8f, 0x8a, 0x64,
            0x0c, 0x9d, 0xe7, 0x77, 0x41, 0x91, 0x33, 0xb4, 0x51, 0xa6, 0x00, 0xe0, 0x9a, 0x26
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
      0x8e,
      0xfd,
      0x28,
      0x16,
      0x0c,
      0x46,
      0xb3,
      0x7a,
      0x06,
      0x1e,
      0x7c,
      0xec,
      0x2d,
      0x85,
      0xa9,
      0x88
    ] => Some((
      1539,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf4, 0xea, 0xe9, 0x53, 0x9c, 0x6d, 0xa9, 0x73, 0x74, 0xf4, 0x68, 0xaa, 0xf2, 0xa4, 0x18, 0x6f, 0xdd, 0x34,
            0x53, 0x87, 0xfb, 0x1f, 0xd3, 0x68, 0x35, 0x9f, 0xa2, 0x55, 0xa0, 0xc7, 0x19, 0x01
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
      0x00,
      0xe0,
      0xd4,
      0x4d,
      0xf7,
      0x52,
      0xa9,
      0x42,
      0x51,
      0x8b,
      0xe3,
      0x6f,
      0x41,
      0x07,
      0xc8,
      0x24
    ] => Some((
      1540,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc3, 0x0b, 0x48, 0x7c, 0xbc, 0x76, 0x61, 0x40, 0xdc, 0xbb, 0xe6, 0x3d, 0x77, 0x87, 0x9c, 0xcd, 0x08, 0xb0,
            0x3d, 0x8f, 0x89, 0x8a, 0x2c, 0xca, 0x6c, 0xb0, 0xc4, 0xe0, 0x72, 0xfe, 0x71, 0x53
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
      0xe5,
      0x3b,
      0xe4,
      0xd1,
      0x2b,
      0xee,
      0x56,
      0x31,
      0xbc,
      0xff,
      0xf3,
      0x75,
      0x1a,
      0x75,
      0xbe,
      0xcd
    ] => Some((
      1541,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x00, 0x39, 0x37, 0xe6, 0x2e, 0x0d, 0xeb, 0x71, 0x52, 0xb1, 0x08, 0x67, 0xb0, 0x37, 0x0a, 0x42, 0xec, 0x72,
            0x57, 0x21, 0x38, 0xda, 0x1a, 0x33, 0x06, 0xef, 0x57, 0x44, 0x3c, 0xf5, 0x0e, 0xb5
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
      0xfb,
      0xd1,
      0x40,
      0xdc,
      0x9d,
      0x35,
      0xcf,
      0xc3,
      0x62,
      0x72,
      0x76,
      0xc1,
      0x1f,
      0x6b,
      0xc0,
      0xcf
    ] => Some((
      1542,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc9, 0xbd, 0xd6, 0x8e, 0x02, 0xf2, 0x27, 0x73, 0xe7, 0x65, 0x3f, 0x83, 0x51, 0x08, 0x34, 0xea, 0x08, 0xc3,
            0x7c, 0x38, 0xdb, 0x7f, 0xad, 0x0c, 0x77, 0xef, 0x7a, 0x4c, 0x6c, 0xba, 0xe5, 0xe2
          ]
        },
        argument_count: 6,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xf8,
      0x89,
      0x18,
      0x1a,
      0xca,
      0x6a,
      0x1e,
      0xa3,
      0x82,
      0x68,
      0x09,
      0x8e,
      0x2e,
      0xf1,
      0xaf,
      0xe1
    ] => Some((
      1543,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x04, 0xaa, 0xa5, 0xbf, 0xa4, 0xbe, 0x4e, 0xc9, 0x26, 0x01, 0x12, 0xa6, 0x65, 0xb6, 0x37, 0x20, 0xb9, 0xa4,
            0x81, 0x2b, 0xe9, 0xcc, 0xaf, 0x39, 0x6a, 0x52, 0x92, 0x53, 0x5d, 0xb4, 0xc4, 0x7f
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
      0xc4,
      0x70,
      0x78,
      0xdd,
      0x2c,
      0xef,
      0x5d,
      0x22,
      0x6c,
      0xd3,
      0x7f,
      0xd3,
      0xf3,
      0x83,
      0x21,
      0x75
    ] => Some((
      1544,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x71, 0xe5, 0x87, 0xc3, 0x2f, 0x5a, 0x7f, 0x75, 0xc7, 0x25, 0xae, 0xf1, 0x77, 0x1e, 0x5e, 0xf3, 0xac, 0x61,
            0x7d, 0xda, 0xed, 0xf1, 0xfa, 0x45, 0x91, 0xdf, 0xfc, 0x11, 0xd5, 0xef, 0xcb, 0x9c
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
      0xf2,
      0x6d,
      0xe4,
      0x74,
      0x4d,
      0x85,
      0xd1,
      0x4a,
      0x47,
      0x9d,
      0xe0,
      0x93,
      0xa6,
      0x38,
      0xe7,
      0x60
    ] => Some((
      1545,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5c, 0x82, 0xff, 0xb0, 0xaf, 0xe2, 0xa1, 0xdf, 0x9e, 0xc8, 0x24, 0x14, 0xd7, 0x3e, 0xfc, 0xc9, 0x32, 0x12,
            0x61, 0x12, 0xef, 0x59, 0xc5, 0xf8, 0x14, 0xf9, 0x5d, 0xa2, 0x0b, 0x49, 0x0b, 0x06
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
      0x05,
      0x03,
      0x97,
      0x4b,
      0xda,
      0xf4,
      0x49,
      0xcb,
      0x3e,
      0xfb,
      0x3b,
      0x88,
      0xed,
      0xb4,
      0x8d
    ] => Some((
      1546,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb4, 0xb7, 0xb2, 0x5b, 0x73, 0x8c, 0xaf, 0x1e, 0x7f, 0x0d, 0xcd, 0xe9, 0xa1, 0xff, 0xb3, 0xa5, 0xbd, 0xac,
            0xa2, 0xcf, 0x62, 0x0e, 0xc4, 0x25, 0x26, 0x7e, 0x1e, 0xe4, 0x6f, 0xef, 0x8a, 0x78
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
      0x0d,
      0x87,
      0x00,
      0x91,
      0xc9,
      0xbc,
      0x01,
      0x77,
      0x6a,
      0xfc,
      0xed,
      0x35,
      0x56,
      0x65,
      0xd7,
      0x04
    ] => Some((
      1547,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x96, 0xe1, 0x84, 0xf8, 0x2c, 0x35, 0xf9, 0x15, 0x4c, 0xec, 0x8b, 0x84, 0xc1, 0xff, 0x2c, 0x60, 0xae, 0x15,
            0x78, 0xef, 0xc6, 0x0b, 0x05, 0x1d, 0x31, 0xea, 0xab, 0x59, 0xb6, 0x57, 0x57, 0xa4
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
      0x44,
      0x6f,
      0x96,
      0xef,
      0x90,
      0x1c,
      0x52,
      0x82,
      0x30,
      0xbe,
      0x10,
      0xd0,
      0x29,
      0xa7,
      0x49,
      0xb4
    ] => Some((
      1548,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc4, 0x91, 0xc0, 0xf3, 0xf7, 0x43, 0x57, 0xad, 0x0e, 0x8f, 0xdf, 0x2c, 0xa6, 0x57, 0xe6, 0x0d, 0x81, 0x1f,
            0xa9, 0x54, 0xff, 0x60, 0x19, 0x7d, 0x5f, 0x29, 0x5f, 0xd5, 0x4e, 0x1d, 0x13, 0x4b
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
      0xf3,
      0x5e,
      0x5e,
      0x21,
      0xe2,
      0xd6,
      0x27,
      0xa1,
      0x5d,
      0x15,
      0x12,
      0x2d,
      0x7b,
      0x7b,
      0x80
    ] => Some((
      1549,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb9, 0xf3, 0xc4, 0xc5, 0xef, 0x07, 0x5f, 0x97, 0x11, 0xa1, 0xf6, 0x3b, 0xf5, 0xc6, 0xb0, 0x98, 0x8c, 0xbe,
            0x96, 0x58, 0x54, 0x06, 0xc8, 0x35, 0xe5, 0x80, 0xae, 0x21, 0xfb, 0xb1, 0xd7, 0xc7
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
      0xd8,
      0x41,
      0x44,
      0x50,
      0xa4,
      0x3d,
      0x3e,
      0x24,
      0x8c,
      0x17,
      0xa8,
      0xc7,
      0x4a,
      0x6f,
      0x35,
      0xa2
    ] => Some((
      1550,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x01, 0x2b, 0xe8, 0x16, 0x7d, 0xaa, 0xac, 0xef, 0xa4, 0x55, 0x35, 0x2e, 0x65, 0x8c, 0xc7, 0xf1, 0x7b, 0x4a,
            0xe1, 0x29, 0x16, 0xab, 0x22, 0x0a, 0x1f, 0x2a, 0x69, 0xb0, 0x64, 0x88, 0x68, 0xa8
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
      0xc9,
      0x3e,
      0xf4,
      0xd9,
      0xbb,
      0xef,
      0x21,
      0xc0,
      0xb7,
      0x8f,
      0xdf,
      0xf4,
      0xe5,
      0x37,
      0x82,
      0xce
    ] => Some((
      1551,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x04, 0xea, 0x11, 0xd3, 0x7e, 0xf5, 0xbc, 0xe8, 0x1c, 0xb8, 0x2b, 0x47, 0xde, 0x65, 0x0d, 0xf7, 0x1e, 0x26,
            0xba, 0x82, 0x18, 0x84, 0x40, 0xb9, 0x8b, 0xd6, 0x2f, 0x10, 0xb1, 0x9c, 0x2a, 0x2e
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
      0x7f,
      0x92,
      0xbc,
      0xe7,
      0xe3,
      0x3a,
      0x8f,
      0x52,
      0xc4,
      0xfb,
      0x81,
      0x75,
      0xf1,
      0x31,
      0x3e,
      0x8d
    ] => Some((
      1552,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x77, 0x6f, 0x77, 0x9b, 0x9c, 0x89, 0x4d, 0x8d, 0x03, 0x86, 0xc7, 0xbe, 0x48, 0x66, 0x6e, 0x65, 0xc3, 0x4e,
            0x03, 0x84, 0x39, 0xbc, 0x2f, 0xc4, 0xe4, 0x38, 0x81, 0xe3, 0x72, 0xb3, 0x1f, 0x87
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
      0xe3,
      0x28,
      0x1d,
      0x4b,
      0xcf,
      0x69,
      0x0a,
      0x17,
      0x45,
      0xf2,
      0x7a,
      0x83,
      0xc8,
      0x84,
      0xde
    ] => Some((
      1553,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x45, 0x54, 0xd2, 0x17, 0xd6, 0x32, 0xb3, 0xf1, 0x25, 0x93, 0x6f, 0xeb, 0x9d, 0x07, 0x46, 0x1b, 0x58, 0xc1,
            0x9c, 0xd4, 0xc2, 0x6e, 0xdd, 0xb8, 0x65, 0x0a, 0x26, 0xc7, 0x73, 0xbf, 0xfe, 0x14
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
      0xff,
      0x52,
      0xf5,
      0x78,
      0x2d,
      0x80,
      0x29,
      0xe8,
      0xfc,
      0x95,
      0xb1,
      0x32,
      0xf7,
      0xe4,
      0x3e,
      0x3d
    ] => Some((
      1554,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7a, 0xca, 0x85, 0x6b, 0x2a, 0x80, 0xdb, 0x4b, 0x03, 0x66, 0x45, 0x37, 0x5a, 0x6d, 0x9b, 0x9f, 0x0e, 0x97,
            0x5a, 0x90, 0x9e, 0x4d, 0x6b, 0xf2, 0x03, 0xd0, 0x69, 0x0f, 0xba, 0xc1, 0x92, 0xe4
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
      0xde,
      0xdf,
      0xe4,
      0xda,
      0x3d,
      0x8b,
      0xd1,
      0xd1,
      0x8b,
      0x7d,
      0x60,
      0xb3,
      0x97,
      0xda,
      0x84,
      0x7b
    ] => Some((
      1555,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfa, 0x07, 0x34, 0x9c, 0x69, 0xee, 0xc2, 0x02, 0x6a, 0xd2, 0x15, 0x94, 0xca, 0xb2, 0x82, 0xcc, 0xe4, 0x73,
            0xe6, 0x0c, 0x20, 0x54, 0xc1, 0xc3, 0xf5, 0x0b, 0x38, 0x54, 0x4e, 0x55, 0xa2, 0xa8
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
      0xc2,
      0x2b,
      0xf2,
      0xc8,
      0xbc,
      0xd1,
      0xfd,
      0xdd,
      0x33,
      0x56,
      0xab,
      0x6b,
      0xf7,
      0xa8,
      0xca,
      0x76
    ] => Some((
      1556,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x46, 0x30, 0x78, 0x06, 0x46, 0xa3, 0x66, 0x0c, 0x61, 0xd6, 0x09, 0xd3, 0xdd, 0xfc, 0x4a, 0x4e, 0x56, 0x0a,
            0xbb, 0x86, 0xf4, 0xdb, 0x8d, 0x6a, 0x1c, 0xb8, 0xeb, 0xd3, 0xe0, 0xf3, 0x18, 0xab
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
      0x74,
      0x8f,
      0x8d,
      0xaf,
      0x2c,
      0x0e,
      0x34,
      0x3b,
      0x96,
      0xd2,
      0xdb,
      0x17,
      0x36,
      0x74,
      0x4c,
      0x2c
    ] => Some((
      1557,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6d, 0xfb, 0xda, 0xbf, 0x43, 0x66, 0x69, 0xc2, 0xb2, 0x17, 0xff, 0x39, 0x98, 0x66, 0x29, 0x24, 0x3d, 0xd7,
            0x21, 0xde, 0x6d, 0x3f, 0xfb, 0x7c, 0xc2, 0x49, 0x60, 0x1c, 0x37, 0xf3, 0x8f, 0x6a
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
      0xd9,
      0xe8,
      0xe8,
      0x0f,
      0x42,
      0x3a,
      0x7f,
      0x34,
      0x26,
      0x35,
      0x4a,
      0x48,
      0xc8,
      0x94,
      0x3f,
      0xdb
    ] => Some((
      1558,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfd, 0xcb, 0xe9, 0x4a, 0x96, 0xc7, 0xdf, 0xc8, 0x40, 0x69, 0x9f, 0x7c, 0xef, 0x1d, 0x1c, 0x2d, 0x72, 0x0e,
            0xf4, 0x0d, 0x6b, 0x03, 0x2f, 0xae, 0x63, 0x47, 0x6c, 0xac, 0xea, 0x83, 0x77, 0x1c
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
      0x7d,
      0xcf,
      0x33,
      0x47,
      0xaa,
      0xba,
      0x13,
      0x7f,
      0x1a,
      0x9f,
      0xa1,
      0x73,
      0x62,
      0xd6,
      0x96,
      0xdf
    ] => Some((
      1559,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xab, 0x7b, 0x92, 0xd1, 0xf9, 0x23, 0x8f, 0x45, 0x89, 0x67, 0x48, 0x8f, 0xf6, 0x89, 0x85, 0x76, 0x2b, 0x6e,
            0x6e, 0xc2, 0x3e, 0x92, 0x09, 0x5d, 0x52, 0x29, 0x72, 0x2d, 0x11, 0x43, 0xcc, 0xab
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
      0xc4,
      0xa4,
      0x1c,
      0x47,
      0xa0,
      0xf7,
      0x45,
      0xc0,
      0x33,
      0x98,
      0xf9,
      0x70,
      0x3d,
      0x96,
      0x4d,
      0xc7
    ] => Some((
      1560,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa8, 0x03, 0x5a, 0xdd, 0x6e, 0xd5, 0xbc, 0x21, 0xe4, 0x41, 0x87, 0xbe, 0xa2, 0x77, 0x38, 0x58, 0xa8, 0xa0,
            0x0e, 0x5e, 0xa4, 0xa6, 0x9d, 0x3c, 0x28, 0x00, 0xc3, 0xae, 0x89, 0x75, 0x1a, 0x6f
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
      0xa9,
      0x05,
      0x98,
      0x76,
      0xd5,
      0x71,
      0x51,
      0xaf,
      0x49,
      0x03,
      0x0e,
      0x09,
      0xd3,
      0xda,
      0xd4
    ] => Some((
      1561,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc8, 0x30, 0x7d, 0xe9, 0xee, 0xf2, 0x1f, 0xd3, 0x8a, 0x1d, 0xbf, 0x4a, 0x97, 0xe0, 0xd6, 0xe0, 0xa6, 0x10,
            0xf4, 0x0e, 0x6f, 0x0a, 0xb4, 0x7b, 0xd1, 0x7d, 0x63, 0xa7, 0x58, 0x7e, 0x0b, 0xa6
          ]
        },
        argument_count: 3,
        result_kind: 3,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x39,
      0x9f,
      0x07,
      0x5a,
      0x76,
      0x47,
      0x5d,
      0xcf,
      0x7a,
      0xbb,
      0xfc,
      0xc6,
      0xc7,
      0x5a,
      0x62,
      0xfb
    ] => Some((
      1562,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x70, 0xa4, 0xe8, 0x51, 0x8b, 0xa0, 0x0c, 0x57, 0x3c, 0xd6, 0x53, 0xab, 0x64, 0xf0, 0x95, 0x6f, 0xbd, 0xca,
            0x7a, 0xda, 0xd1, 0x0c, 0xdd, 0x2d, 0x17, 0xff, 0x12, 0x72, 0xa8, 0x2e, 0xc9, 0xd6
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
      0x76,
      0xc3,
      0x8c,
      0x7f,
      0x7e,
      0xa7,
      0x3e,
      0xcf,
      0x2f,
      0xe4,
      0xc5,
      0x60,
      0x94,
      0xdf,
      0xb3,
      0x81
    ] => Some((
      1563,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x48, 0x12, 0xe1, 0xe4, 0x37, 0x2b, 0x8c, 0x5c, 0x2b, 0x5f, 0x50, 0xa4, 0xcc, 0xe4, 0x3b, 0xf9, 0x22, 0xfd,
            0xb0, 0xaa, 0xbc, 0xd3, 0x06, 0x0f, 0x10, 0x15, 0x84, 0x75, 0x5e, 0xbf, 0xb3, 0x72
          ]
        },
        argument_count: 2,
        result_kind: 5,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xbc,
      0x78,
      0x2d,
      0x16,
      0xc5,
      0xf1,
      0xc8,
      0x7c,
      0x61,
      0xdb,
      0xd5,
      0x20,
      0xd5,
      0x03,
      0x68,
      0x39
    ] => Some((
      1564,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1b, 0x87, 0x3f, 0xd4, 0xa6, 0xac, 0xa0, 0xa5, 0xcf, 0xfb, 0xe0, 0x4b, 0xf1, 0xd2, 0xe9, 0x71, 0x1c, 0xe9,
            0x5b, 0x0d, 0x44, 0xf5, 0x54, 0x25, 0xcb, 0x85, 0x7b, 0xe9, 0xbb, 0x47, 0x8c, 0xed
          ]
        },
        argument_count: 1,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xad,
      0x5e,
      0xb4,
      0xb5,
      0x6f,
      0xeb,
      0x8c,
      0xf0,
      0x3e,
      0x26,
      0x18,
      0x8e,
      0xf0,
      0x81,
      0x37,
      0x78
    ] => Some((
      1565,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0a, 0x37, 0x72, 0xa0, 0x7b, 0x7a, 0x60, 0x60, 0x71, 0x19, 0x56, 0x6d, 0xde, 0xf7, 0xea, 0xfa, 0x5e, 0xe3,
            0x6c, 0x2f, 0xc7, 0x81, 0xeb, 0xd5, 0x0c, 0xce, 0x41, 0x55, 0x68, 0xfb, 0xde, 0xd7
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
      0xc1,
      0xb2,
      0xfe,
      0x58,
      0x33,
      0xc9,
      0x33,
      0x3c,
      0x29,
      0xd4,
      0x5c,
      0x63,
      0x2d,
      0x77,
      0x23,
      0xcf
    ] => Some((
      1566,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x55, 0xd6, 0x3e, 0x58, 0xfc, 0x71, 0xf9, 0x92, 0x34, 0x14, 0x7e, 0x50, 0xe4, 0x88, 0x6a, 0xe9, 0x59, 0x95,
            0x35, 0x5f, 0x2c, 0x4c, 0x28, 0xe6, 0x61, 0xfa, 0x8c, 0xe4, 0x37, 0x9a, 0xfe, 0x13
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
      0x4a,
      0xee,
      0x74,
      0x94,
      0xd0,
      0xea,
      0xd8,
      0x62,
      0x73,
      0x6c,
      0xdd,
      0xb0,
      0x58,
      0x90,
      0x73,
      0x87
    ] => Some((
      1567,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa9, 0xbc, 0xcf, 0xed, 0x7b, 0xd0, 0x30, 0x9f, 0x8c, 0x02, 0x54, 0x7f, 0xf6, 0xf4, 0xec, 0xec, 0xc2, 0xae,
            0x1f, 0xfe, 0x0c, 0xaa, 0x79, 0x1e, 0x1c, 0x2c, 0x49, 0xc6, 0x56, 0x5b, 0xad, 0x3c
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
    1536 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentInterface::show_483bc17aed(
        receiver as *mut crate::native::client::ui::agent::AgentInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1537 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentInterface::show_addon_6a39d826cf(
        receiver as *mut crate::native::client::ui::agent::AgentInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1538 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentInterface::show_from_lua_59213380c5(
        receiver as *mut crate::native::client::ui::agent::AgentInterface,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut i32,
        (check(args, 2, 8, 64)?) as i64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1539 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentInterface::update_8efd28160c(
        receiver as *mut crate::native::client::ui::agent::AgentInterface,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1540 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::agent_inventory_context_members::InventoryContextEvent::handle_close_00e0d44df7(
        receiver as *mut crate::native::client::ui::agent::agent_inventory_context_members::InventoryContextEvent,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1541 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentItemComp::compare_item_e53be4d12b(
        receiver as *mut crate::native::client::ui::agent::AgentItemComp,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 1, 8)?) as u8,
        (check(args, 3, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1542 => {
      if args.len() != 6 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentItemDetail::on_item_hovered_fbd140dc9d(
        receiver as *mut crate::native::client::ui::agent::AgentItemDetail,
        context,
        (check(args, 0, 11, 8)?) as *mut *mut crate::native::client::game::InventoryItem,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::game::InventoryType,
        (check(args, 2, 11, 8)?) as *mut i16,
        (check(args, 3, 5, 32)?) as u32,
        (check(args, 4, 5, 32)?) as u32,
        (check(args, 5, 11, 8)?) as *mut crate::native::client::game::InventoryItem
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1543 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentItemInspection::open_result_f889181aca(
        receiver as *mut crate::native::client::ui::agent::AgentItemInspection,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::game::InventoryItem
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1544 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentLobby::handle_logout_c47078dd2c(
        receiver as *mut crate::native::client::ui::agent::AgentLobby,
        context,
        (check_bool(args, 0)?) as u8,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1545 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentLobby::open_login_wait_dialog_f26de4744d(
        receiver as *mut crate::native::client::ui::agent::AgentLobby,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1546 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentLobby::send_login_request_packet_f50503974b(
        receiver as *mut crate::native::client::ui::agent::AgentLobby,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1547 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentLobby::update_chara_select_display_0d870091c9(
        receiver as *mut crate::native::client::ui::agent::AgentLobby,
        context,
        (check(args, 0, 2, 8)?) as i8,
        (check_bool(args, 1)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1548 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentLobby::update_lobby_ui_stage_446f96ef90(
        receiver as *mut crate::native::client::ui::agent::AgentLobby,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1549 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentLobby::update_login_position_6af35e5e21(
        receiver as *mut crate::native::client::ui::agent::AgentLobby,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1550 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentLookingForGroup::open_listing_d8414450a4(
        receiver as *mut crate::native::client::ui::agent::AgentLookingForGroup,
        context,
        (check(args, 0, 7, 64)?) as u64
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1551 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentLookingForGroup::open_listing_by_content_id_c93ef4d9bb(
        receiver as *mut crate::native::client::ui::agent::AgentLookingForGroup,
        context,
        (check(args, 0, 7, 64)?) as u64
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1552 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentLookingForGroup::populate_listing_data_7f92bce7e3(
        receiver as *mut crate::native::client::ui::agent::AgentLookingForGroup,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::agent::agent_looking_for_group_members::Detailed
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1553 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentLookingForGroup::populate_recruitment_criteria_popup_dfe3281d4b(
        receiver as *mut crate::native::client::ui::agent::AgentLookingForGroup,
        context,
        (check_bool(args, 0)?) as u8,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1554 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentLookingForGroup::request_category_listings_ff52f5782d(
        receiver as *mut crate::native::client::ui::agent::AgentLookingForGroup,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1555 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentLookingForGroup::request_listings_update_dedfe4da3d(
        receiver as *mut crate::native::client::ui::agent::AgentLookingForGroup,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1556 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentLotteryDaily::update_number_c22bf2c8bc(
        receiver as *mut crate::native::client::ui::agent::AgentLotteryDaily,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1557 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentLotteryDaily::update_payout_748f8daf2c(
        receiver as *mut crate::native::client::ui::agent::AgentLotteryDaily,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1558 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMJICraftSchedule::set_displayed_cycle_d9e8e80f42(
        receiver as *mut crate::native::client::ui::agent::AgentMJICraftSchedule,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1559 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMJIGatheringHouse::is_expedition_unlocked_7dcf3347aa(
        receiver as *mut crate::native::client::ui::agent::AgentMJIGatheringHouse,
        context,
        (check(args, 0, 11, 8)?)
          as *mut crate::native::client::ui::agent::agent_mji_gathering_house_members::ExpeditionData
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1560 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMJIGatheringNoteBook::select_item_c4a41c47a0(
        receiver as *mut crate::native::client::ui::agent::AgentMJIGatheringNoteBook,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1561 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMJIMinionNoteBook::get_selected_minion_id_36a9059876(
        receiver as *mut crate::native::client::ui::agent::AgentMJIMinionNoteBook,
        context,
        (check(args, 0, 11, 8)?) as *mut u8,
        (check(args, 1, 11, 8)?) as *mut u8,
        (check(args, 2, 11, 8)?) as *mut u8
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    1562 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMJIMinionNoteBook::handle_command_399f075a76(
        receiver as *mut crate::native::client::ui::agent::AgentMJIMinionNoteBook,
        context,
        (check(args, 0, 11, 8)?) as *mut i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1563 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMJIPouch::get_pouch_item_allocation_76c38c7f7e(
        receiver as *mut crate::native::client::ui::agent::AgentMJIPouch,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 2, 8)?) as i8
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    1564 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMJIPouch::get_pouch_item_count_bc782d16c5(
        receiver as *mut crate::native::client::ui::agent::AgentMJIPouch,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1565 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMJIPouch::has_material_deficit_ad5eb4b56f(
        receiver as *mut crate::native::client::ui::agent::AgentMJIPouch,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1566 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMJIPouch::is_item_unlocked_c1b2fe5833(
        receiver as *mut crate::native::client::ui::agent::AgentMJIPouch,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::agent::agent_mji_pouch_members::PouchInventoryItem,
        (check(args, 1, 11, 8)?) as *mut i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1567 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMJIPouch::is_pouch_item_unlocked_4aee7494d0(
        receiver as *mut crate::native::client::ui::agent::AgentMJIPouch,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
