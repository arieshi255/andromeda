use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xdc,
      0x7d,
      0x6f,
      0x32,
      0xd1,
      0x94,
      0x9b,
      0x79,
      0xe7,
      0x66,
      0xf9,
      0x19,
      0x98,
      0xdd,
      0x4c,
      0x9b
    ] => Some((
      1504,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x40, 0xf4, 0x23, 0x26, 0x8b, 0x41, 0xcd, 0xea, 0x5e, 0x59, 0x03, 0x23, 0xff, 0xe2, 0x7d, 0xe4, 0xf3, 0x25,
            0x1d, 0xdc, 0x43, 0x74, 0x90, 0xf3, 0xc5, 0xe2, 0x27, 0x59, 0xe4, 0x26, 0x50, 0x42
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
      0x27,
      0x3c,
      0x61,
      0xf2,
      0xc7,
      0x7b,
      0x91,
      0xf8,
      0xa4,
      0x74,
      0x62,
      0x54,
      0xf3,
      0xea,
      0x50,
      0x84
    ] => Some((
      1505,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x48, 0xb0, 0x0f, 0xf3, 0x7e, 0x56, 0xe0, 0x8a, 0xf1, 0x4d, 0xbe, 0xce, 0xd1, 0x85, 0x76, 0xa0, 0xd7, 0x0a,
            0x96, 0xf8, 0x48, 0x6b, 0x20, 0xb8, 0xdf, 0xf4, 0xfa, 0x7f, 0x1d, 0xc7, 0x9b, 0xf6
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
      0xd0,
      0x18,
      0x48,
      0x80,
      0xff,
      0x51,
      0x90,
      0x6c,
      0xb0,
      0xda,
      0x22,
      0x7b,
      0x5c,
      0x6c,
      0x6b,
      0xf6
    ] => Some((
      1506,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0a, 0x8b, 0xc8, 0xee, 0x0f, 0xc0, 0xea, 0x38, 0x18, 0x9a, 0x5b, 0x85, 0x49, 0x37, 0x36, 0xdc, 0x22, 0x18,
            0x57, 0x56, 0xfb, 0xa0, 0xe5, 0x54, 0xa2, 0x88, 0xf1, 0x3c, 0xd9, 0x38, 0xc1, 0x24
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
      0xd3,
      0x57,
      0x6d,
      0xa4,
      0x06,
      0x54,
      0x8e,
      0x10,
      0x9b,
      0xd1,
      0x07,
      0x95,
      0x88,
      0x81,
      0xe9,
      0x9b
    ] => Some((
      1507,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdb, 0xca, 0x5e, 0xb1, 0x02, 0xa5, 0x04, 0xf9, 0xd7, 0x74, 0xc1, 0x6a, 0x62, 0xf4, 0xb2, 0xaa, 0xd5, 0xa4,
            0xc4, 0x9c, 0xbf, 0xd1, 0x15, 0x65, 0x1d, 0xd1, 0x19, 0x39, 0xd2, 0xb7, 0x48, 0x43
          ]
        },
        argument_count: 7,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x15,
      0x67,
      0x8b,
      0x12,
      0x5f,
      0x4d,
      0x27,
      0x86,
      0xb1,
      0xba,
      0x93,
      0x8c,
      0x57,
      0x77,
      0x71,
      0x57
    ] => Some((
      1508,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7d, 0x65, 0xbf, 0x03, 0x57, 0xdf, 0xee, 0xc0, 0xf6, 0x87, 0x3e, 0x2a, 0xf1, 0x27, 0x69, 0x26, 0x9f, 0xa0,
            0x2e, 0x6d, 0xf0, 0xd5, 0x97, 0x75, 0xcf, 0xfa, 0xe2, 0x0f, 0x37, 0xad, 0x1e, 0x6c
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
      0xf6,
      0xde,
      0x14,
      0x42,
      0x10,
      0xfd,
      0x7c,
      0x0e,
      0xb8,
      0x4b,
      0x94,
      0x9a,
      0x04,
      0xe3,
      0xed,
      0x13
    ] => Some((
      1509,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x85, 0x76, 0xf3, 0x3b, 0xff, 0xd0, 0xae, 0xf3, 0xe5, 0x12, 0x38, 0x31, 0xa6, 0x4d, 0x9b, 0xf0, 0xe4, 0x22,
            0x57, 0x6b, 0x93, 0x57, 0x58, 0xc9, 0x54, 0x3d, 0x8b, 0xea, 0x82, 0x0f, 0x69, 0x6d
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
      0xda,
      0x12,
      0xb7,
      0xd4,
      0x57,
      0xe9,
      0x92,
      0x1d,
      0x7b,
      0x47,
      0x47,
      0x4b,
      0x6e,
      0x25,
      0x6f,
      0x8a
    ] => Some((
      1510,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa1, 0x58, 0xfa, 0x65, 0x14, 0xde, 0x2d, 0x23, 0x93, 0x97, 0x9f, 0x98, 0xe4, 0xf6, 0xfc, 0xa8, 0xef, 0xc1,
            0x1e, 0xa3, 0x94, 0xe6, 0xbe, 0xe9, 0x8e, 0xe3, 0x56, 0x71, 0x9e, 0x5b, 0xd3, 0x71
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
      0xa9,
      0xf5,
      0x51,
      0x27,
      0x85,
      0x0d,
      0x3e,
      0x2c,
      0x78,
      0xcd,
      0xbd,
      0x0c,
      0x3b,
      0x43,
      0xe1,
      0x51
    ] => Some((
      1511,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x76, 0x55, 0x79, 0xc9, 0x36, 0xd3, 0x08, 0x54, 0xf9, 0x45, 0x58, 0x2a, 0xe8, 0x94, 0x7a, 0x00, 0x09, 0x02,
            0x46, 0x93, 0x2f, 0xc0, 0x28, 0x55, 0x2d, 0x7d, 0x13, 0x19, 0x9a, 0x7c, 0x25, 0x31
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
      0xfd,
      0x1c,
      0x01,
      0x65,
      0x29,
      0x1b,
      0xdd,
      0xcd,
      0x83,
      0x04,
      0x3e,
      0x86,
      0x2d,
      0xd8,
      0x63,
      0xd8
    ] => Some((
      1512,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb7, 0x0a, 0x9b, 0xfc, 0x7f, 0x29, 0xcf, 0x1e, 0xc9, 0x04, 0xc9, 0xa0, 0x7f, 0x31, 0x12, 0xbf, 0xca, 0xcd,
            0x0b, 0xff, 0x9d, 0x86, 0x86, 0xb1, 0x07, 0xe5, 0x8c, 0x1e, 0xe1, 0x0d, 0x8b, 0x39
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
      0xaf,
      0xad,
      0xb0,
      0xee,
      0xd8,
      0xd4,
      0xde,
      0x70,
      0x52,
      0x9f,
      0x22,
      0xf0,
      0x9f,
      0x5f,
      0x67,
      0xe2
    ] => Some((
      1513,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb1, 0x1e, 0xd9, 0x11, 0x53, 0xc6, 0x6d, 0xbc, 0x04, 0x17, 0x4b, 0xc3, 0x53, 0xb8, 0xed, 0x84, 0x6f, 0xa0,
            0x37, 0xe2, 0xd4, 0xfb, 0x25, 0x5f, 0x2f, 0x38, 0x59, 0xa0, 0x3d, 0x17, 0xdc, 0xf8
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
      0xbb,
      0x51,
      0x0c,
      0x40,
      0x99,
      0xc5,
      0x3e,
      0x03,
      0xcc,
      0xf1,
      0xb7,
      0xe6,
      0x58,
      0xa6,
      0x4d,
      0x2a
    ] => Some((
      1514,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x10, 0xc9, 0xd1, 0xe8, 0x46, 0x55, 0x32, 0x68, 0xe0, 0x35, 0x9b, 0xef, 0xc2, 0xbb, 0xdc, 0x3e, 0xe9, 0x62,
            0xea, 0xde, 0x9f, 0x05, 0x49, 0xcf, 0x35, 0xcd, 0xdd, 0xaf, 0xa8, 0xce, 0x2f, 0xac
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
      0xe4,
      0x11,
      0x3b,
      0x09,
      0xc5,
      0x74,
      0x33,
      0x8d,
      0x2e,
      0xbe,
      0x22,
      0xda,
      0x3e,
      0xff,
      0x9d,
      0x54
    ] => Some((
      1515,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb2, 0x6a, 0x0d, 0x36, 0x2b, 0x14, 0xa4, 0x60, 0x5d, 0x4d, 0xdb, 0x34, 0x13, 0x96, 0x53, 0x01, 0x71, 0x20,
            0x62, 0xda, 0x75, 0xf3, 0xd4, 0x3b, 0x3b, 0xe3, 0x80, 0x90, 0x13, 0x19, 0xc5, 0x19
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
      0x9a,
      0xff,
      0x05,
      0xb6,
      0x56,
      0x74,
      0x3d,
      0xfe,
      0x8b,
      0xfb,
      0x08,
      0xc2,
      0x88,
      0x0f,
      0x39,
      0x20
    ] => Some((
      1516,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6a, 0x44, 0x03, 0x32, 0x81, 0x94, 0xd2, 0xf4, 0x18, 0x21, 0x3d, 0x60, 0xcb, 0xde, 0x45, 0xff, 0x76, 0x2f,
            0x4d, 0x66, 0xe9, 0x6f, 0x3e, 0x3a, 0x36, 0x97, 0x3d, 0x26, 0xfe, 0x12, 0xec, 0x4e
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
      0x11,
      0x30,
      0xa5,
      0x2f,
      0x3f,
      0x75,
      0x15,
      0xed,
      0x41,
      0x12,
      0x58,
      0xc8,
      0x56,
      0x3a,
      0x0f,
      0xc0
    ] => Some((
      1517,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb2, 0xf4, 0xbe, 0xab, 0x48, 0x04, 0xd1, 0xe5, 0xea, 0x92, 0xdd, 0xa8, 0x69, 0xd5, 0xf8, 0x66, 0xd4, 0xff,
            0x2d, 0x82, 0xd8, 0xfd, 0x70, 0x81, 0xab, 0x74, 0x42, 0x94, 0xfe, 0x3b, 0x77, 0x33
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
      0xd5,
      0x59,
      0x9c,
      0xa3,
      0x8c,
      0xf0,
      0xb6,
      0xbc,
      0xc5,
      0x02,
      0xb4,
      0x9d,
      0xd5,
      0x3e,
      0x8f,
      0x2a
    ] => Some((
      1518,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd9, 0x9f, 0x05, 0xcf, 0x95, 0xb2, 0xe5, 0x49, 0x8e, 0x35, 0x36, 0x4d, 0x2f, 0xd5, 0xb8, 0xb6, 0x88, 0x3e,
            0xaa, 0x95, 0x1e, 0x97, 0x87, 0x87, 0xbf, 0xf2, 0xb9, 0x55, 0x04, 0x53, 0xcd, 0xe0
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
      0x84,
      0x0b,
      0x21,
      0xc7,
      0x0f,
      0xc3,
      0xbd,
      0xe6,
      0xe0,
      0xf4,
      0x52,
      0x5e,
      0x08,
      0x01,
      0x48
    ] => Some((
      1519,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8c, 0x19, 0x05, 0xb3, 0x68, 0x03, 0x71, 0x3f, 0x8a, 0x0e, 0x56, 0x27, 0x2e, 0xc5, 0x10, 0x8b, 0x45, 0x07,
            0x89, 0xc4, 0x8f, 0x30, 0xb0, 0xe3, 0x7c, 0xb3, 0x59, 0x9c, 0x74, 0xa0, 0xb3, 0xc9
          ]
        },
        argument_count: 3,
        result_kind: 5,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x56,
      0x18,
      0xf9,
      0xf3,
      0xfa,
      0xd3,
      0xc5,
      0xc2,
      0xcb,
      0xaa,
      0x10,
      0xc3,
      0xc7,
      0x01,
      0x08,
      0x0d
    ] => Some((
      1520,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x28, 0xb1, 0xad, 0xe8, 0xc6, 0x57, 0x07, 0xa3, 0x9d, 0x74, 0x70, 0x09, 0x91, 0x3e, 0x8a, 0x8e, 0x3f, 0xde,
            0x8b, 0x3a, 0x5e, 0xd9, 0x9a, 0x70, 0x6a, 0xf1, 0xf0, 0x92, 0x5b, 0x58, 0xe3, 0x77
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
      0x1c,
      0x9d,
      0x60,
      0x7d,
      0x27,
      0xaa,
      0xa4,
      0x9b,
      0xc5,
      0xd2,
      0x2e,
      0x6f,
      0x2c,
      0x59,
      0x19
    ] => Some((
      1521,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x61, 0xef, 0x87, 0xfa, 0x44, 0x6d, 0x85, 0x34, 0x4b, 0x62, 0x71, 0xda, 0x7a, 0xb9, 0xb2, 0x22, 0x81, 0x59,
            0x10, 0xc9, 0x95, 0x1a, 0xda, 0xe3, 0x34, 0xed, 0xc9, 0x73, 0x79, 0xb9, 0xef, 0x5f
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
      0xcf,
      0x1e,
      0xca,
      0xa0,
      0x1c,
      0x47,
      0x82,
      0x9e,
      0x9c,
      0xfa,
      0x1b,
      0xf2,
      0x6d,
      0x4c,
      0x86,
      0x05
    ] => Some((
      1522,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x00, 0xe9, 0xa8, 0xad, 0xa7, 0x4d, 0x6c, 0xab, 0x00, 0xd2, 0x7a, 0x69, 0x54, 0x74, 0xfa, 0x04, 0xc9, 0xc3,
            0x44, 0x14, 0x2e, 0x9a, 0xb0, 0xa3, 0xbe, 0x77, 0x04, 0x41, 0x93, 0x06, 0xfc, 0x46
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
      0x2f,
      0xde,
      0xe5,
      0xb3,
      0x83,
      0x52,
      0xde,
      0xdc,
      0x07,
      0x8b,
      0x95,
      0x82,
      0xc5,
      0x1a,
      0xf7,
      0xd3
    ] => Some((
      1523,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfb, 0x14, 0xf5, 0x1d, 0xce, 0x7a, 0x44, 0x1f, 0x3c, 0xc5, 0xee, 0x8b, 0x2c, 0x96, 0xfa, 0xb7, 0x17, 0x98,
            0x35, 0x06, 0x02, 0xb5, 0xc5, 0xd1, 0xfc, 0xdd, 0x46, 0xc4, 0xf4, 0x92, 0x5f, 0x0a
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
      0xdb,
      0x94,
      0xb2,
      0x57,
      0x82,
      0x45,
      0xc7,
      0xcf,
      0x1c,
      0x78,
      0x9d,
      0xb4,
      0xb2,
      0x86,
      0xe1,
      0x56
    ] => Some((
      1524,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x39, 0xd5, 0xe4, 0xb4, 0x8f, 0x13, 0xe6, 0x8b, 0xfa, 0x28, 0x93, 0x01, 0x3a, 0x5e, 0xbb, 0xd3, 0x05, 0xdb,
            0x89, 0x09, 0xd0, 0x79, 0x59, 0xa4, 0x71, 0x3b, 0xb6, 0xdc, 0x5b, 0x9c, 0x71, 0xb2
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
      0x7a,
      0x66,
      0xf5,
      0x2f,
      0x84,
      0xfc,
      0xd0,
      0x0d,
      0xf2,
      0x0e,
      0x67,
      0x37,
      0xd9,
      0xc8,
      0x66,
      0xf7
    ] => Some((
      1525,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9a, 0x7d, 0x77, 0x5b, 0x22, 0xb1, 0xf4, 0x2c, 0x64, 0x91, 0xa9, 0x2e, 0x96, 0x56, 0x32, 0x18, 0x3b, 0xbf,
            0xbe, 0xd8, 0xf2, 0x78, 0x79, 0x7b, 0x6d, 0x61, 0xcc, 0x0d, 0xed, 0x29, 0xfc, 0x92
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
      0x10,
      0xd3,
      0x2a,
      0x5e,
      0x95,
      0x1a,
      0x8b,
      0xb4,
      0x8d,
      0x77,
      0x79,
      0x8d,
      0xf4,
      0x93,
      0x8f,
      0x8d
    ] => Some((
      1526,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd9, 0x80, 0xd6, 0x7a, 0xfa, 0xdb, 0x2e, 0x51, 0xd8, 0x1e, 0x0c, 0xa1, 0xc8, 0xa9, 0xb2, 0x9c, 0xf8, 0x68,
            0x51, 0xf7, 0x89, 0x43, 0xaa, 0xfb, 0x95, 0x39, 0x66, 0x7f, 0x20, 0x24, 0xcf, 0x9e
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
      0x0c,
      0x9a,
      0x9c,
      0x16,
      0x05,
      0xf0,
      0x78,
      0xbe,
      0x90,
      0x32,
      0x9a,
      0x49,
      0x58,
      0x79,
      0x94,
      0x8f
    ] => Some((
      1527,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbe, 0x4f, 0x61, 0xb1, 0x7b, 0xf0, 0xcc, 0xbf, 0x66, 0x8e, 0xec, 0x24, 0x3d, 0x66, 0x70, 0xaf, 0x20, 0xbb,
            0x32, 0x7e, 0x79, 0x39, 0x38, 0x49, 0x13, 0x4a, 0x14, 0x78, 0x9c, 0xaa, 0x7c, 0x45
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
      0x4e,
      0x19,
      0xb6,
      0xb5,
      0x17,
      0xbd,
      0x6c,
      0x13,
      0xae,
      0x9e,
      0x1c,
      0xa4,
      0x05,
      0x0c,
      0xa8,
      0xcb
    ] => Some((
      1528,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x35, 0xaa, 0x85, 0x9b, 0xe4, 0xf8, 0x8b, 0xd7, 0xfe, 0x88, 0xea, 0x44, 0x02, 0xb8, 0x2b, 0x36, 0x8e, 0x03,
            0xa8, 0x3a, 0x09, 0x5a, 0xb4, 0xae, 0x07, 0x3c, 0x85, 0x22, 0xe0, 0x99, 0x9b, 0x14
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
      0xf8,
      0x7a,
      0x55,
      0x63,
      0x1d,
      0xda,
      0x03,
      0x5a,
      0x16,
      0x9c,
      0xdf,
      0x12,
      0x3f,
      0x04,
      0x30,
      0xb3
    ] => Some((
      1529,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x31, 0x6d, 0xc1, 0xaf, 0x63, 0x9a, 0x4b, 0xd6, 0x3e, 0xed, 0x66, 0x1c, 0x14, 0x22, 0x91, 0x54, 0x3d, 0x4e,
            0xaa, 0x3d, 0x6c, 0x1b, 0xc0, 0x9e, 0x5a, 0x24, 0xe3, 0x5e, 0x87, 0x9d, 0x83, 0x8c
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
      0x4e,
      0xb0,
      0xe7,
      0x71,
      0x9b,
      0x6e,
      0xfa,
      0x0f,
      0x8f,
      0xdc,
      0x60,
      0xc0,
      0x39,
      0x5f,
      0x41,
      0xd7
    ] => Some((
      1530,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2a, 0x69, 0xf2, 0x37, 0x63, 0x15, 0xdc, 0x45, 0x45, 0x63, 0x44, 0x44, 0x33, 0xdf, 0x2d, 0x87, 0x89, 0x27,
            0xaa, 0x43, 0xae, 0xc3, 0x12, 0xfc, 0x71, 0x33, 0xed, 0x43, 0xb0, 0x38, 0xeb, 0x5a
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
      0x78,
      0x99,
      0x99,
      0x10,
      0xe2,
      0xb9,
      0x01,
      0x73,
      0x5c,
      0xaf,
      0xae,
      0x50,
      0x51,
      0x08,
      0xef,
      0x9d
    ] => Some((
      1531,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x90, 0x63, 0x45, 0xbd, 0xd7, 0x0c, 0x81, 0xee, 0x5e, 0x04, 0x0f, 0x8c, 0xf6, 0xfc, 0x31, 0xf3, 0x98, 0x6e,
            0x5b, 0x2e, 0xdd, 0x43, 0xd5, 0xef, 0xcc, 0x88, 0xf0, 0x94, 0xcb, 0xf9, 0xfa, 0xf0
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
      0x2e,
      0xaa,
      0xee,
      0x72,
      0x31,
      0x36,
      0x53,
      0x26,
      0xb9,
      0x03,
      0x32,
      0xc3,
      0xe9,
      0x74,
      0xa9,
      0x66
    ] => Some((
      1532,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x26, 0x46, 0x4f, 0xa5, 0xb8, 0xb6, 0x6a, 0xcd, 0xce, 0x0d, 0x9a, 0x28, 0xa1, 0x01, 0xc9, 0x60, 0xa9, 0xc4,
            0xc3, 0x2e, 0x02, 0x32, 0x87, 0x7b, 0xbe, 0xf4, 0xcc, 0x7e, 0x44, 0x67, 0x5a, 0x6b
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
      0x7f,
      0x5e,
      0x84,
      0x51,
      0x10,
      0xe3,
      0x1c,
      0x80,
      0x8b,
      0xb9,
      0x03,
      0x7a,
      0xf7,
      0xce,
      0x79,
      0x1e
    ] => Some((
      1533,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4c, 0x45, 0x09, 0xf0, 0x47, 0x78, 0xc5, 0x1c, 0xd5, 0x69, 0x8a, 0x94, 0x51, 0xf6, 0x44, 0xc9, 0x58, 0xea,
            0x7b, 0x3b, 0xc1, 0x33, 0x28, 0x10, 0x39, 0x55, 0x5d, 0x15, 0x30, 0x00, 0xf9, 0xde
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
      0x47,
      0x97,
      0x11,
      0x56,
      0x32,
      0x5d,
      0xcf,
      0x0a,
      0x88,
      0x97,
      0xc8,
      0xf2,
      0xb7,
      0x4f,
      0xb8,
      0xb1
    ] => Some((
      1534,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xec, 0x5a, 0x4d, 0xa9, 0x62, 0xb3, 0x52, 0xaf, 0x1e, 0x0c, 0xdb, 0x75, 0xe1, 0xc4, 0x18, 0x9d, 0xf4, 0x2a,
            0x53, 0x76, 0xcf, 0xd5, 0xc5, 0x2f, 0xf3, 0x33, 0x3c, 0xb7, 0x7b, 0xbd, 0x5c, 0xc5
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
      0x37,
      0x4c,
      0xf7,
      0x79,
      0x26,
      0xba,
      0xf9,
      0x59,
      0x6a,
      0x95,
      0xe4,
      0x84,
      0xdb,
      0xd5,
      0x49,
      0x5c
    ] => Some((
      1535,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5a, 0x2e, 0xb5, 0x1d, 0xf5, 0xac, 0x34, 0x19, 0x01, 0x1d, 0x5a, 0xdd, 0x34, 0x8f, 0x69, 0x10, 0x28, 0x03,
            0xcc, 0x2e, 0x7b, 0x9b, 0x85, 0x0e, 0x2f, 0x93, 0x6b, 0x6d, 0x75, 0xd8, 0x5b, 0xa1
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
    1504 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentHUD::open_system_menu_dc7d6f32d1(
        receiver as *mut crate::native::client::ui::agent::AgentHUD,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkValue,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1505 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentHUD::set_main_command_enabled_state_273c61f2c7(
        receiver as *mut crate::native::client::ui::agent::AgentHUD,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check_bool(args, 1)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1506 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentHUD::update_exp_d0184880ff(
        receiver as *mut crate::native::client::ui::agent::AgentHUD,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::NumberArrayData,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::StringArrayData,
        (check(args, 2, 11, 8)?) as *mut crate::native::component::gui::StringArrayData
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1507 => {
      if args.len() != 7 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentHUD::update_status_display_d3576da406(
        receiver as *mut crate::native::client::ui::agent::AgentHUD,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::agent::hud_status_members::DisplayStatus,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::StringArrayData,
        (check(args, 2, 6, 32)?) as i32,
        (check(args, 3, 6, 32)?) as i32,
        (check(args, 4, 6, 32)?) as i32,
        (check(args, 5, 1, 8)?) as u8,
        (check_bool(args, 6)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1508 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentHUD::update_target_info_15678b125f(
        receiver as *mut crate::native::client::ui::agent::AgentHUD,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1509 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentHousingPlant::confirm_seed_and_soil_selection_f6de144210(
        receiver as *mut crate::native::client::ui::agent::AgentHousingPlant,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1510 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentHousingPortal::confirm_teleport_da12b7d457(
        receiver as *mut crate::native::client::ui::agent::AgentHousingPortal,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkValue
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1511 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentHousingPortal::open_portal_menu_a9f5512785(
        receiver as *mut crate::native::client::ui::agent::AgentHousingPortal,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface,
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1512 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentHousingPortal::process_action_fd1c016529(
        receiver as *mut crate::native::client::ui::agent::AgentHousingPortal,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkValue
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1513 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentHousingPortal::process_menu_confirm_afadb0eed8(
        receiver as *mut crate::native::client::ui::agent::AgentHousingPortal,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkValue
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1514 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentHousingPortal::process_portal_menu_select_bb510c4099(
        receiver as *mut crate::native::client::ui::agent::AgentHousingPortal,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkValue
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1515 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentHousingPortal::read_packet_e4113b09c5(
        receiver as *mut crate::native::client::ui::agent::AgentHousingPortal,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::network::HousingPortalPacket
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1516 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentHousingPortal::select_ward_9aff05b656(
        receiver as *mut crate::native::client::ui::agent::AgentHousingPortal,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1517 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentHousingPortal::teleport_to_own_estate_ward_1130a52f3f(
        receiver as *mut crate::native::client::ui::agent::AgentHousingPortal,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1518 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentHousingSignboard::read_packet_d5599ca38c(
        receiver as *mut crate::native::client::ui::agent::AgentHousingSignboard,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::network::HousingSignboardPacket
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1519 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentHowTo::get_adjusted_how_to_icon_id_b2840b21c7(
        receiver as *mut crate::native::client::ui::agent::AgentHowTo,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void,
        (check(args, 1, 1, 8)?) as u8,
        (check(args, 2, 1, 8)?) as u8
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    1520 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentHowToNotice::show_notice_5618f9f3fa(
        receiver as *mut crate::native::client::ui::agent::AgentHowToNotice,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1521 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentInclusionShop::select_category_f91c9d607d(
        receiver as *mut crate::native::client::ui::agent::AgentInclusionShop,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1522 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentInspect::examine_character_cf1ecaa01c(
        receiver as *mut crate::native::client::ui::agent::AgentInspect,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1523 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentInspect::receive_search_comment_2fdee5b383(
        receiver as *mut crate::native::client::ui::agent::AgentInspect,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1524 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentInterface::dtor_db94b25782(
        receiver as *mut crate::native::client::ui::agent::AgentInterface,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1525 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentInterface::focus_addon_7a66f52f84(
        receiver as *mut crate::native::client::ui::agent::AgentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1526 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentInterface::get_addon_id_10d32a5e95(
        receiver as *mut crate::native::client::ui::agent::AgentInterface,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    1527 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentInterface::hide_0c9a9c1605(
        receiver as *mut crate::native::client::ui::agent::AgentInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1528 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentInterface::hide_addon_4e19b6b517(
        receiver as *mut crate::native::client::ui::agent::AgentInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1529 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentInterface::is_activatable_f87a55631d(
        receiver as *mut crate::native::client::ui::agent::AgentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1530 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentInterface::is_addon_hidden_4eb0e7719b(
        receiver as *mut crate::native::client::ui::agent::AgentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1531 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentInterface::is_addon_ready_78999910e2(
        receiver as *mut crate::native::client::ui::agent::AgentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1532 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentInterface::is_addon_shown_2eaaee7231(
        receiver as *mut crate::native::client::ui::agent::AgentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1533 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentInterface::is_agent_active_7f5e845110(
        receiver as *mut crate::native::client::ui::agent::AgentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1534 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentInterface::on_class_job_change_4797115632(
        receiver as *mut crate::native::client::ui::agent::AgentInterface,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1535 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentInterface::on_level_change_374cf77926(
        receiver as *mut crate::native::client::ui::agent::AgentInterface,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
