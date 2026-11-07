use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x99,
      0xe3,
      0x79,
      0xaa,
      0xc3,
      0xee,
      0x8e,
      0xc6,
      0x90,
      0xf4,
      0x16,
      0x4f,
      0x18,
      0x9f,
      0x17,
      0x10
    ] => Some((
      1472,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf5, 0x3c, 0x57, 0x1e, 0x8f, 0x15, 0xef, 0x22, 0x96, 0x2d, 0xc7, 0x53, 0xb7, 0x1c, 0xde, 0xf8, 0x0e, 0x1e,
            0xd4, 0x76, 0xac, 0xe5, 0xe4, 0x8c, 0x25, 0xbd, 0x85, 0x00, 0x57, 0x17, 0x55, 0xbe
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
      0x47,
      0x98,
      0x1e,
      0x17,
      0x03,
      0x70,
      0x05,
      0x17,
      0xb5,
      0x73,
      0x7b,
      0x12,
      0x08,
      0x5a,
      0x7e,
      0x98
    ] => Some((
      1473,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb8, 0x17, 0x19, 0xe5, 0x7f, 0xe3, 0x20, 0x09, 0x2f, 0x65, 0x45, 0xcb, 0x33, 0x59, 0x2e, 0x1d, 0x94, 0x51,
            0x3a, 0x4d, 0x89, 0xf2, 0x29, 0xcb, 0x4e, 0xb4, 0xc3, 0xb8, 0x1a, 0x1a, 0x19, 0xf0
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
      0x71,
      0x51,
      0x28,
      0xbe,
      0x59,
      0x6f,
      0x93,
      0xc8,
      0xbe,
      0xcd,
      0x9c,
      0x92,
      0xd2,
      0xec,
      0xe9,
      0xd2
    ] => Some((
      1474,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x19, 0xfe, 0x94, 0xec, 0x35, 0x87, 0x7c, 0xa6, 0x5c, 0x3f, 0xfd, 0xd0, 0x15, 0xd8, 0x05, 0x0f, 0x53, 0x02,
            0x72, 0x16, 0x31, 0x31, 0x0f, 0x69, 0x1f, 0x8c, 0xa4, 0x3e, 0xd0, 0xcf, 0xf4, 0xcd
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
      0x91,
      0x5a,
      0x33,
      0x27,
      0xcc,
      0x36,
      0x1f,
      0xd7,
      0x61,
      0x2f,
      0xc6,
      0x19,
      0x09,
      0xe4,
      0x5f,
      0x8a
    ] => Some((
      1475,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe2, 0xe5, 0xd8, 0x34, 0x8e, 0x36, 0x51, 0x01, 0xd4, 0xc2, 0xa1, 0xa2, 0x55, 0x14, 0xc4, 0x53, 0xf7, 0xa0,
            0x5c, 0xcc, 0xbc, 0xb6, 0x63, 0x09, 0x9b, 0xbe, 0xfa, 0xf4, 0xc8, 0x43, 0xf0, 0xcc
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
      0xeb,
      0xb9,
      0xe0,
      0x12,
      0x9c,
      0x0f,
      0x6f,
      0x56,
      0xf4,
      0xdc,
      0x47,
      0xe5,
      0x66,
      0x32,
      0x1b,
      0x6d
    ] => Some((
      1476,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x79, 0xac, 0x74, 0x92, 0xe6, 0xd5, 0x58, 0x04, 0x51, 0x4a, 0xe3, 0xb0, 0x70, 0xab, 0xa7, 0xde, 0x66, 0x19,
            0xd2, 0x6e, 0x29, 0x33, 0x80, 0x7f, 0xa2, 0x34, 0x5c, 0x03, 0x1d, 0x36, 0x74, 0xb6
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
      0x29,
      0xdc,
      0x39,
      0x95,
      0xe0,
      0x1f,
      0x15,
      0x11,
      0x05,
      0xed,
      0xd2,
      0xdb,
      0x5b,
      0x37,
      0xf4,
      0x19
    ] => Some((
      1477,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4b, 0xff, 0x54, 0x69, 0xfa, 0x3c, 0x9b, 0x9f, 0xd9, 0x73, 0xf4, 0x38, 0xbe, 0x8b, 0x23, 0x8e, 0xba, 0xad,
            0x59, 0x5a, 0xd2, 0xd9, 0x1d, 0x6a, 0x32, 0xcb, 0x96, 0xcd, 0x91, 0xf0, 0x46, 0x88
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
      0xac,
      0x23,
      0x93,
      0xe0,
      0xfc,
      0x63,
      0xad,
      0x12,
      0x42,
      0x36,
      0x42,
      0xd1,
      0x89,
      0x2c,
      0xa5,
      0x4e
    ] => Some((
      1478,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x45, 0xed, 0xdf, 0x79, 0xcb, 0x75, 0x66, 0xa8, 0x37, 0xf1, 0x2e, 0x58, 0x4b, 0x4f, 0xfa, 0x9a, 0x15, 0x5a,
            0xfe, 0x2c, 0xbd, 0xaa, 0x8d, 0xbf, 0xc3, 0x2a, 0xde, 0xb7, 0xd1, 0x93, 0x3d, 0xf2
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
      0xe4,
      0x98,
      0x17,
      0x4a,
      0xe7,
      0xcf,
      0x37,
      0xdb,
      0xa3,
      0x4b,
      0x05,
      0xd2,
      0x7f,
      0xaa,
      0x8c,
      0x4d
    ] => Some((
      1479,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4e, 0xdc, 0x62, 0x7e, 0x16, 0x73, 0x9c, 0x66, 0x2b, 0x17, 0x61, 0xa1, 0xab, 0x03, 0x8e, 0xaa, 0xb9, 0x0d,
            0xe6, 0xad, 0xa2, 0x94, 0x8b, 0x1f, 0x59, 0xcc, 0x02, 0x22, 0x54, 0x4e, 0xbf, 0x7b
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
      0xd3,
      0xfd,
      0xea,
      0x16,
      0xeb,
      0x41,
      0x75,
      0x5d,
      0xe6,
      0x03,
      0x47,
      0xfc,
      0x30,
      0x06,
      0x5f,
      0x72
    ] => Some((
      1480,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x47, 0xc1, 0x31, 0x19, 0xb7, 0x7d, 0x3c, 0xea, 0x6f, 0xcc, 0x2f, 0x17, 0x36, 0x0e, 0xf0, 0xf0, 0xa9, 0x50,
            0x3d, 0x86, 0xad, 0x01, 0xf8, 0x71, 0x80, 0xa4, 0x66, 0x82, 0xd0, 0x00, 0xae, 0x77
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
      0xf2,
      0x1f,
      0x4d,
      0x51,
      0x4f,
      0xa7,
      0x92,
      0x25,
      0x0f,
      0x19,
      0x4f,
      0xf3,
      0xd9,
      0x4e,
      0xfa,
      0x10
    ] => Some((
      1481,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc1, 0x86, 0x70, 0xa6, 0x02, 0x35, 0x8a, 0x52, 0x3e, 0x34, 0x2e, 0xe6, 0x76, 0x4c, 0xac, 0x2a, 0x5d, 0x9b,
            0xf9, 0xb2, 0x63, 0x0c, 0x0e, 0xd3, 0xc0, 0x1d, 0xb7, 0xff, 0x0b, 0xce, 0x86, 0x85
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
      0x26,
      0x2b,
      0x61,
      0xf7,
      0x16,
      0xf7,
      0x88,
      0xc0,
      0x36,
      0x72,
      0xe9,
      0x2d,
      0x99,
      0x85,
      0xc5,
      0xeb
    ] => Some((
      1482,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x58, 0x07, 0x1d, 0xf8, 0xf7, 0xd7, 0x38, 0xb2, 0x89, 0xbd, 0x18, 0x05, 0xc9, 0xc4, 0xd9, 0xb9, 0x76, 0x8e,
            0x99, 0xf9, 0x97, 0x1b, 0xf7, 0x69, 0xb7, 0x8c, 0xc1, 0x23, 0xdf, 0x8c, 0x43, 0x5b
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
      0x80,
      0x2c,
      0x00,
      0x83,
      0x7e,
      0x62,
      0x32,
      0x00,
      0xec,
      0xb3,
      0x54,
      0x14,
      0x73,
      0x03,
      0xf7,
      0x34
    ] => Some((
      1483,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x28, 0x1a, 0x88, 0x60, 0x20, 0x3d, 0x8b, 0xe0, 0x02, 0xec, 0x1c, 0x1e, 0xe8, 0xff, 0x03, 0x1e, 0x9c, 0xcb,
            0x6b, 0x60, 0x11, 0x62, 0x4e, 0x9a, 0x9a, 0x73, 0x2a, 0x7e, 0xb1, 0xfb, 0x2a, 0x88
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
      0x9e,
      0xeb,
      0x38,
      0x7f,
      0xea,
      0xfc,
      0xe1,
      0x29,
      0x4b,
      0x0d,
      0xd7,
      0xd0,
      0x4f,
      0x38,
      0x81,
      0x55
    ] => Some((
      1484,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x68, 0x1c, 0x97, 0xb7, 0xc9, 0x51, 0xe2, 0x37, 0x5b, 0xb2, 0x9c, 0x50, 0xff, 0x02, 0x24, 0xc1, 0x4b, 0x34,
            0x7c, 0x78, 0x0e, 0x31, 0x94, 0xc0, 0x4d, 0xa7, 0x94, 0x07, 0x60, 0xe8, 0x1f, 0xfa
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
      0xa3,
      0x13,
      0x17,
      0xcd,
      0x34,
      0xfd,
      0xcc,
      0x2a,
      0xed,
      0xe7,
      0xbd,
      0x62,
      0x8a,
      0x7f,
      0xd7,
      0x72
    ] => Some((
      1485,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe1, 0x03, 0xe7, 0xd6, 0x7f, 0x17, 0x99, 0x21, 0x1d, 0x19, 0x4a, 0xbf, 0xa4, 0xfd, 0x93, 0xd6, 0x1c, 0xc6,
            0xdb, 0x14, 0x23, 0xb4, 0xc9, 0xa9, 0xca, 0xfb, 0x0f, 0x27, 0x9d, 0xca, 0xd9, 0x95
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
      0xfc,
      0x5b,
      0xae,
      0x4e,
      0x88,
      0x74,
      0x48,
      0xfb,
      0x4d,
      0xc4,
      0x14,
      0x5e,
      0x5f,
      0x6b,
      0xb3,
      0x8e
    ] => Some((
      1486,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc6, 0xd3, 0x3e, 0x27, 0xf0, 0x3c, 0x4f, 0x16, 0x57, 0x12, 0x08, 0x65, 0x82, 0xe4, 0x83, 0x11, 0xb1, 0xfb,
            0x6e, 0x61, 0xd1, 0x2d, 0xb0, 0x1c, 0xa2, 0xce, 0x30, 0x7a, 0xf5, 0x32, 0x7e, 0x10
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
      0x51,
      0x57,
      0xec,
      0x41,
      0x1d,
      0x5b,
      0x69,
      0x1c,
      0x33,
      0x42,
      0x84,
      0x17,
      0x59,
      0x92,
      0x8b
    ] => Some((
      1487,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x02, 0x8b, 0x7a, 0x32, 0xd7, 0xcb, 0xd6, 0xf4, 0xc3, 0x2a, 0x6b, 0xc3, 0x1f, 0x09, 0x97, 0xdb, 0x7c, 0xea,
            0x14, 0x05, 0xba, 0x5b, 0x84, 0xd9, 0x77, 0x2c, 0x64, 0x4a, 0x8e, 0x8a, 0x51, 0x29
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
      0x5f,
      0x12,
      0xb9,
      0x80,
      0xc6,
      0xa6,
      0x8e,
      0x9d,
      0x75,
      0xfa,
      0x9c,
      0xff,
      0x2d,
      0xb4,
      0xbf
    ] => Some((
      1488,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6c, 0x0d, 0x0d, 0x8a, 0xf8, 0x3c, 0xd8, 0x3d, 0x8c, 0x01, 0xd2, 0xf6, 0x5c, 0xf4, 0xce, 0x7d, 0xf6, 0x7a,
            0xec, 0xf6, 0xe4, 0x46, 0x2a, 0x89, 0x57, 0x52, 0x93, 0xcc, 0xb8, 0x27, 0x26, 0xe7
          ]
        },
        argument_count: 2,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x06,
      0x5c,
      0x86,
      0xea,
      0x75,
      0xc0,
      0x7d,
      0x3e,
      0xcb,
      0xb5,
      0xb0,
      0x08,
      0xa0,
      0xe6,
      0xb6,
      0x45
    ] => Some((
      1489,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6d, 0x69, 0xbf, 0xbf, 0xa4, 0x17, 0x59, 0xc4, 0xe9, 0x1a, 0xda, 0x86, 0x59, 0x30, 0x70, 0x0c, 0xe6, 0x96,
            0x89, 0xbe, 0xbd, 0x0f, 0x46, 0x3b, 0xbb, 0x95, 0x67, 0x9b, 0x96, 0xbc, 0xb2, 0x2c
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
      0xee,
      0xfb,
      0xc6,
      0x5c,
      0x8f,
      0xcf,
      0xf1,
      0x91,
      0x11,
      0xe8,
      0x06,
      0xe8,
      0xff,
      0x0f,
      0x98,
      0xda
    ] => Some((
      1490,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbe, 0xd3, 0xd0, 0xb0, 0x5b, 0x9e, 0x31, 0x19, 0xaa, 0x91, 0x81, 0x7a, 0x2f, 0x59, 0x8b, 0x70, 0x99, 0xb9,
            0x9c, 0x47, 0x4c, 0x1f, 0x6a, 0x16, 0xf0, 0xf2, 0x18, 0xcb, 0xd7, 0x4d, 0x94, 0xb6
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
      0x04,
      0x52,
      0xc4,
      0x20,
      0xa5,
      0x0f,
      0xed,
      0x6d,
      0xa1,
      0x0b,
      0xeb,
      0xa5,
      0x55,
      0x89,
      0xbb,
      0xc3
    ] => Some((
      1491,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf0, 0xca, 0x6a, 0xc4, 0xfb, 0x34, 0x47, 0x7b, 0x81, 0x37, 0xed, 0x81, 0x01, 0x0b, 0x79, 0xfb, 0xdd, 0xe2,
            0x42, 0x9a, 0xb4, 0x11, 0x17, 0xda, 0x76, 0x9e, 0xca, 0x47, 0x88, 0x93, 0xb2, 0x70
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
      0x02,
      0x39,
      0x69,
      0xd3,
      0xd6,
      0x1a,
      0xf2,
      0xfb,
      0xd4,
      0x15,
      0x1f,
      0x5c,
      0xed,
      0xc2,
      0x85,
      0x02
    ] => Some((
      1492,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc9, 0x9e, 0x69, 0x6f, 0xa8, 0xb5, 0xd7, 0x36, 0x6a, 0x76, 0xa4, 0x87, 0x14, 0xa8, 0x4d, 0x7f, 0x57, 0xa5,
            0x8e, 0x52, 0xc5, 0x5f, 0x1d, 0x25, 0xb3, 0xea, 0xe2, 0xc2, 0xd9, 0x6c, 0x92, 0x40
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
      0x46,
      0x96,
      0xf3,
      0x28,
      0xed,
      0xcd,
      0x18,
      0x30,
      0xc3,
      0xe8,
      0x10,
      0xe0,
      0x1f,
      0x4c,
      0x55,
      0x50
    ] => Some((
      1493,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbb, 0x9b, 0xaf, 0x9e, 0x4c, 0x55, 0xb3, 0x1c, 0x5c, 0x00, 0x19, 0x54, 0xd5, 0xfd, 0x16, 0x5a, 0x42, 0xb1,
            0x10, 0x96, 0xb4, 0x6a, 0x83, 0xe2, 0xd7, 0xf8, 0x94, 0x78, 0xf6, 0x6c, 0x90, 0xec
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
      0x37,
      0x42,
      0xd5,
      0x4b,
      0x5a,
      0x75,
      0x3b,
      0x1a,
      0xe3,
      0x8b,
      0xdc,
      0xc8,
      0x87,
      0x0d,
      0x01
    ] => Some((
      1494,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x44, 0x44, 0x1c, 0x93, 0xc0, 0x8b, 0x9f, 0xec, 0xd4, 0xf8, 0x3b, 0xcc, 0x6c, 0x06, 0x26, 0x62, 0x48, 0xb1,
            0x6b, 0xc0, 0x5a, 0x47, 0x41, 0x4a, 0x1d, 0x1e, 0x2a, 0x8f, 0xae, 0xfe, 0x72, 0xb1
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
      0x66,
      0x83,
      0xf6,
      0xf0,
      0x5d,
      0xcf,
      0x73,
      0x29,
      0x8e,
      0x67,
      0x1e,
      0xde,
      0xc9,
      0x51,
      0x69,
      0x00
    ] => Some((
      1495,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6e, 0xcc, 0xe5, 0xf4, 0x3e, 0x7e, 0xea, 0x09, 0x02, 0xbd, 0x5c, 0x02, 0x37, 0xa0, 0x0e, 0x64, 0x9f, 0x45,
            0xc7, 0xbd, 0x24, 0xad, 0xa2, 0xec, 0xc1, 0xe2, 0xc1, 0x7a, 0x7f, 0x72, 0x25, 0x9f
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
      0x39,
      0xc4,
      0x60,
      0xe1,
      0x03,
      0xcc,
      0x43,
      0xc1,
      0x26,
      0x86,
      0x80,
      0x64,
      0xa2,
      0x93,
      0x39,
      0x6d
    ] => Some((
      1496,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0e, 0x65, 0x1d, 0xf2, 0x70, 0x7f, 0xfd, 0x59, 0x78, 0xe6, 0x09, 0x57, 0xc1, 0xc1, 0xe1, 0x68, 0x04, 0x57,
            0xad, 0x6b, 0x06, 0x44, 0xdd, 0x34, 0xf4, 0xb4, 0xd7, 0xf0, 0x54, 0x10, 0x8b, 0x00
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
      0x58,
      0x1d,
      0xf9,
      0xe5,
      0x4e,
      0x0f,
      0x89,
      0x0f,
      0x19,
      0x9d,
      0x7d,
      0x98,
      0xdb,
      0x9b,
      0xfa,
      0xc9
    ] => Some((
      1497,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xaf, 0x00, 0x48, 0x1c, 0x5c, 0x33, 0x8d, 0xe3, 0x16, 0xb6, 0xf7, 0x7f, 0x66, 0x5a, 0x15, 0xff, 0xf8, 0xdd,
            0x62, 0xb9, 0xd9, 0x50, 0x02, 0x99, 0xec, 0x22, 0xf8, 0x5a, 0x16, 0xd9, 0x21, 0x2b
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
      0x43,
      0x1f,
      0xcf,
      0x6b,
      0x8b,
      0x7f,
      0x34,
      0xee,
      0x93,
      0x7a,
      0xf1,
      0xc0,
      0x33,
      0x56,
      0x13,
      0x11
    ] => Some((
      1498,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb4, 0xd4, 0x35, 0xea, 0xff, 0xf5, 0x81, 0x02, 0x85, 0xbf, 0xd0, 0xab, 0x4a, 0xd9, 0x54, 0x36, 0x1e, 0xc3,
            0xa6, 0xc3, 0x19, 0xcf, 0x0f, 0x75, 0x4a, 0x68, 0x11, 0x80, 0x2f, 0xc2, 0xa3, 0xf6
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
      0xc0,
      0xa7,
      0x95,
      0x18,
      0x27,
      0xf5,
      0xb3,
      0xbc,
      0x8a,
      0xd5,
      0xd8,
      0x32,
      0x17,
      0x78,
      0x04,
      0x22
    ] => Some((
      1499,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbc, 0x9e, 0xe8, 0x59, 0x9a, 0x08, 0x79, 0x12, 0xfd, 0xf1, 0x69, 0x67, 0x8b, 0x1c, 0x78, 0xcd, 0x03, 0x31,
            0xed, 0x30, 0xcf, 0x19, 0xda, 0xda, 0xde, 0x4f, 0x23, 0xd2, 0xdd, 0x1e, 0xc8, 0x75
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
      0x1c,
      0x1d,
      0x0b,
      0xe0,
      0x53,
      0x2c,
      0x8b,
      0xde,
      0xbb,
      0x1d,
      0x84,
      0xda,
      0x84,
      0xf2,
      0x8e,
      0x79
    ] => Some((
      1500,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x87, 0xfe, 0x88, 0x4a, 0x95, 0xc4, 0xfa, 0x90, 0xbe, 0x8e, 0xbc, 0xaa, 0xee, 0x1d, 0x70, 0x5a, 0xd3, 0xe4,
            0xd9, 0x12, 0xdc, 0xa5, 0x7a, 0xe0, 0x91, 0x2f, 0xbd, 0x5e, 0xf7, 0x67, 0x6f, 0xaa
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
      0x71,
      0x8d,
      0xa1,
      0xd2,
      0xbb,
      0xb7,
      0x67,
      0x0c,
      0x40,
      0x95,
      0x0f,
      0x68,
      0x99,
      0x88,
      0xd9,
      0xee
    ] => Some((
      1501,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc8, 0x3f, 0x67, 0x68, 0xfd, 0xe5, 0x1c, 0xb4, 0xe6, 0xe2, 0xe9, 0x56, 0xb4, 0xc5, 0x28, 0x09, 0x81, 0xac,
            0x40, 0x50, 0x8b, 0x0a, 0x27, 0x94, 0xe6, 0x6c, 0xf4, 0x56, 0x2f, 0x3e, 0x3e, 0x3d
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
      0xa4,
      0x8b,
      0x37,
      0xb0,
      0x6f,
      0xaa,
      0xbc,
      0x3f,
      0x91,
      0x30,
      0xe7,
      0x42,
      0x11,
      0x2b,
      0xe1,
      0x7f
    ] => Some((
      1502,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x19, 0x64, 0xd2, 0x01, 0x11, 0x73, 0xac, 0xa9, 0x31, 0x25, 0x21, 0x64, 0x7f, 0x2b, 0xdf, 0x25, 0x5f, 0x81,
            0xec, 0xf6, 0x44, 0xe8, 0x21, 0x52, 0x75, 0x8b, 0xfe, 0x39, 0x2e, 0x1f, 0x66, 0x5b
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
      0xaa,
      0xcb,
      0x46,
      0x01,
      0xad,
      0x9f,
      0xd8,
      0x9a,
      0x22,
      0x61,
      0x2e,
      0x08,
      0x49,
      0x35,
      0xc3,
      0x31
    ] => Some((
      1503,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x67, 0xcb, 0x0e, 0xeb, 0xca, 0x7a, 0xf2, 0x2a, 0xa1, 0x1f, 0x75, 0x07, 0x6b, 0xeb, 0x76, 0x01, 0x19, 0x26,
            0x5d, 0x36, 0xcf, 0x47, 0x57, 0xdf, 0xa7, 0xe6, 0x49, 0xa9, 0x60, 0xb6, 0x87, 0xbf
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
    1472 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentDawnStory::update_addon_99e379aac3(
        receiver as *mut crate::native::client::ui::agent::AgentDawnStory,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1473 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentDetail::open_for_character_data_47981e1703(
        receiver as *mut crate::native::client::ui::agent::AgentDetail,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::info::info_proxy_common_list_members::CharacterData,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::ui::info::info_proxy_detail_members::DetailUpdateData,
        (check(args, 2, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1474 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::agent_emj_members::EmjGameMemoryManagerInterface::dtor_715128be59(
        receiver as *mut crate::native::client::ui::agent::agent_emj_members::EmjGameMemoryManagerInterface,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1475 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::agent_emj_members::EmjGameMemoryManagerInterface::free_915a3327cc(
        receiver as *mut crate::native::client::ui::agent::agent_emj_members::EmjGameMemoryManagerInterface,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1476 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::agent_emj_members::EmjGameMemoryManagerInterface::malloc_ebb9e0129c(
        receiver as *mut crate::native::client::ui::agent::agent_emj_members::EmjGameMemoryManagerInterface,
        context,
        (check(args, 0, 11, 8)?) as usize
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1477 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentEmote::can_use_emote_29dc3995e0(
        receiver as *mut crate::native::client::ui::agent::AgentEmote,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1478 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentEmote::execute_emote_ac2393e0fc(
        receiver as *mut crate::native::client::ui::agent::AgentEmote,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 11, 8)?)
          as *mut crate::native::client::game::control::emote_controller_members::PlayEmoteOption,
        (check_bool(args, 2)?) as u8,
        (check_bool(args, 3)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1479 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentEmote::search_for_emote_e498174ae7(
        receiver as *mut crate::native::client::ui::agent::AgentEmote,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1480 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentFateReward::enqueue_reward_d3fdea16eb(
        receiver as *mut crate::native::client::ui::agent::AgentFateReward,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::agent::agent_fate_reward_members::Reward
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1481 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentFishGuide::open_for_item_id_f21f4d514f(
        receiver as *mut crate::native::client::ui::agent::AgentFishGuide,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1482 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentFishGuide::update_fish_list_262b61f716(
        receiver as *mut crate::native::client::ui::agent::AgentFishGuide,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1483 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentFreeCompany::open_context_menu_for_member_802c00837e(
        receiver as *mut crate::native::client::ui::agent::AgentFreeCompany,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1484 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentFreeShop::refresh_addon_9eeb387fea(
        receiver as *mut crate::native::client::ui::agent::AgentFreeShop,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1485 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentFriendlist::open_friend_estate_teleportation_a31317cd34(
        receiver as *mut crate::native::client::ui::agent::AgentFriendlist,
        context,
        (check(args, 0, 7, 64)?) as u64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1486 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentFriendlist::request_friend_info_fc5bae4e88(
        receiver as *mut crate::native::client::ui::agent::AgentFriendlist,
        context,
        (check(args, 0, 7, 64)?) as u64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1487 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentGatheringNote::open_gatherable_by_item_id_955157ec41(
        receiver as *mut crate::native::client::ui::agent::AgentGatheringNote,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1488 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentGearSet::create_gearset_0f5f12b980(
        receiver as *mut crate::native::client::ui::agent::AgentGearSet,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check_bool(args, 1)?) as u8
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1489 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentGearSet::create_gearset_internal_065c86ea75(
        receiver as *mut crate::native::client::ui::agent::AgentGearSet,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1490 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentGearSet::delete_gearset_eefbc65c8f(
        receiver as *mut crate::native::client::ui::agent::AgentGearSet,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1491 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentGearSet::move_gearset_up_or_down_0452c420a5(
        receiver as *mut crate::native::client::ui::agent::AgentGearSet,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check_bool(args, 1)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1492 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentGearSet::open_banner_editor_for_gearset_023969d3d6(
        receiver as *mut crate::native::client::ui::agent::AgentGearSet,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1493 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentGearSet::open_delete_dialog_4696f328ed(
        receiver as *mut crate::native::client::ui::agent::AgentGearSet,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1494 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentGearSet::open_gearset_viewer_843742d54b(
        receiver as *mut crate::native::client::ui::agent::AgentGearSet,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1495 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentGearSet::reassign_gear_6683f6f05d(
        receiver as *mut crate::native::client::ui::agent::AgentGearSet,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1496 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentGearSet::reassign_gearset_id_39c460e103(
        receiver as *mut crate::native::client::ui::agent::AgentGearSet,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1497 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentGearSet::reassign_set_number_581df9e54e(
        receiver as *mut crate::native::client::ui::agent::AgentGearSet,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1498 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentGearSet::update_gearset_431fcf6b8b(
        receiver as *mut crate::native::client::ui::agent::AgentGearSet,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1499 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentGearSet::update_gearset_if_exists_or_create_new_c0a7951827(
        receiver as *mut crate::native::client::ui::agent::AgentGearSet,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1500 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentGoldSaucer::refresh_deck_edit_1c1d0be053(
        receiver as *mut crate::native::client::ui::agent::AgentGoldSaucer,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1501 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentHUD::is_main_command_enabled_718da1d2bb(
        receiver as *mut crate::native::client::ui::agent::AgentHUD,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1502 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentHUD::open_context_menu_from_party_addon_a48b37b06f(
        receiver as *mut crate::native::client::ui::agent::AgentHUD,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1503 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentHUD::open_context_menu_from_target_aacb4601ad(
        receiver as *mut crate::native::client::ui::agent::AgentHUD,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::object::GameObject
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
