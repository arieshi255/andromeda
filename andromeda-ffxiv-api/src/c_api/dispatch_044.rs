use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x67,
      0x95,
      0x65,
      0x0f,
      0xe5,
      0x48,
      0xb5,
      0x2c,
      0xad,
      0x8e,
      0x29,
      0xe2,
      0x7d,
      0x80,
      0x2d,
      0xd8
    ] => Some((
      1408,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbe, 0x02, 0x92, 0xb6, 0x67, 0x1d, 0x6d, 0x15, 0x5e, 0xb4, 0x80, 0x30, 0xf2, 0xc5, 0xc8, 0x4a, 0x83, 0xe3,
            0xe9, 0x9d, 0xca, 0xdb, 0x78, 0xb5, 0x40, 0xfd, 0x43, 0xf3, 0x91, 0xef, 0xcf, 0xe4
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
      0x82,
      0xc9,
      0x12,
      0xd8,
      0xc3,
      0x3e,
      0xd5,
      0xba,
      0x15,
      0x58,
      0xa0,
      0x51,
      0xcb,
      0xa3,
      0xc1,
      0x79
    ] => Some((
      1409,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xff, 0xf8, 0x2b, 0x67, 0x84, 0x8e, 0xc1, 0x1e, 0x53, 0x90, 0xca, 0x7e, 0x4c, 0xcc, 0x8c, 0x40, 0xdc, 0x23,
            0x68, 0xc8, 0xde, 0xeb, 0xbf, 0xbb, 0xf7, 0xe2, 0x17, 0x6c, 0xa0, 0xac, 0x36, 0x75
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
      0xc1,
      0xf0,
      0xb0,
      0xd5,
      0x70,
      0x41,
      0xcc,
      0xf9,
      0xb2,
      0x8c,
      0xcd,
      0x49,
      0x35,
      0x78,
      0xee,
      0xb3
    ] => Some((
      1410,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5a, 0xea, 0xb3, 0xad, 0x53, 0x48, 0xc4, 0x3a, 0x70, 0xf6, 0x0f, 0xbf, 0xa0, 0xcc, 0x74, 0x04, 0xb3, 0xa2,
            0xf7, 0x9d, 0x95, 0x59, 0xf2, 0x8d, 0xd4, 0x37, 0x4d, 0xd6, 0x3f, 0xa6, 0xa0, 0xf7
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
      0x40,
      0x55,
      0x43,
      0x74,
      0x03,
      0x24,
      0xf3,
      0xb1,
      0x1a,
      0x61,
      0x91,
      0xa9,
      0xcb,
      0x53,
      0xcb,
      0xcc
    ] => Some((
      1411,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xff, 0xd1, 0xfe, 0xf2, 0x34, 0xe6, 0xc4, 0xcd, 0xac, 0x64, 0xae, 0x26, 0x1f, 0xf7, 0x3c, 0x61, 0xd0, 0xf4,
            0xcf, 0xd7, 0x5c, 0xc9, 0xfe, 0x74, 0xb4, 0x3c, 0x29, 0xa5, 0x92, 0x8f, 0x2b, 0x48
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
      0xbe,
      0xef,
      0x79,
      0x49,
      0xbf,
      0xcd,
      0x58,
      0xa6,
      0x04,
      0xa2,
      0xe9,
      0xfb,
      0x71,
      0x4d,
      0xac,
      0x53
    ] => Some((
      1412,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x96, 0x58, 0x3d, 0x58, 0x74, 0xf8, 0x24, 0x3a, 0x34, 0xe7, 0x97, 0x0a, 0x27, 0xd9, 0x7b, 0x2c, 0x44, 0x47,
            0x55, 0x0b, 0x28, 0x73, 0xb8, 0x40, 0xaf, 0x0a, 0x2f, 0x2d, 0x35, 0x99, 0xf0, 0xb0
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
      0xf6,
      0x64,
      0x8b,
      0x2b,
      0x6d,
      0x65,
      0xdc,
      0xbb,
      0xd7,
      0x9c,
      0x0f,
      0x5c,
      0x57,
      0xbc,
      0xb5,
      0x61
    ] => Some((
      1413,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcf, 0x1d, 0x51, 0x38, 0xea, 0x82, 0xd0, 0xee, 0x35, 0x74, 0x5f, 0xd2, 0x81, 0x59, 0xae, 0x35, 0x6d, 0x83,
            0x06, 0xce, 0xa5, 0x58, 0x0f, 0x1c, 0x58, 0x1a, 0x3a, 0x86, 0xef, 0x50, 0x02, 0x42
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
      0xdb,
      0x87,
      0xed,
      0xd0,
      0xf5,
      0x83,
      0x2c,
      0x96,
      0xbf,
      0x27,
      0xba,
      0xb3,
      0x51,
      0x54,
      0xe8,
      0xff
    ] => Some((
      1414,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0e, 0x99, 0x19, 0x4c, 0xa4, 0x3a, 0x64, 0xc2, 0xcb, 0x06, 0x9b, 0xd7, 0x71, 0x99, 0x2f, 0xea, 0x24, 0xbb,
            0x70, 0x7a, 0xf3, 0xf6, 0x11, 0xed, 0xf1, 0x34, 0xad, 0x72, 0x0c, 0xbe, 0x7c, 0x1b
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
      0x42,
      0x5f,
      0xe1,
      0x30,
      0x72,
      0x65,
      0x9a,
      0x9c,
      0x42,
      0x50,
      0x71,
      0x4f,
      0xa9,
      0xf5,
      0x02,
      0xbb
    ] => Some((
      1415,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x46, 0xdf, 0x00, 0x37, 0x26, 0xd6, 0xe9, 0x8d, 0x9d, 0xfd, 0xbe, 0x9a, 0xe1, 0xcd, 0x14, 0xfb, 0x71, 0xac,
            0xee, 0x84, 0xc4, 0x60, 0x5e, 0x99, 0xce, 0x6e, 0x8e, 0xe0, 0x5e, 0x18, 0x67, 0x25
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
      0x8d,
      0x01,
      0x67,
      0x56,
      0x12,
      0xf7,
      0xee,
      0x9f,
      0x7a,
      0xa9,
      0x5c,
      0xc3,
      0x3c,
      0xcf,
      0x87,
      0x21
    ] => Some((
      1416,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3e, 0x23, 0xb3, 0xc9, 0x5a, 0x73, 0x6b, 0x69, 0x0e, 0xa1, 0x70, 0x41, 0xb6, 0x8a, 0x0a, 0x28, 0x0f, 0x32,
            0x06, 0x9d, 0x00, 0x93, 0xa1, 0x35, 0xb1, 0xb7, 0x52, 0x72, 0xac, 0x1d, 0x07, 0xaa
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
      0xf0,
      0x80,
      0x39,
      0x69,
      0x66,
      0x13,
      0x89,
      0x0a,
      0x66,
      0xf1,
      0xb8,
      0x13,
      0x3f,
      0xc8,
      0x23,
      0xeb
    ] => Some((
      1417,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7b, 0x82, 0xd1, 0xf8, 0xf3, 0x55, 0xc3, 0x08, 0xd5, 0xac, 0x27, 0xd8, 0x84, 0x00, 0x3d, 0x12, 0x94, 0x77,
            0x5d, 0x56, 0xda, 0x97, 0x7a, 0xcc, 0xe0, 0x24, 0x71, 0x4f, 0xe2, 0x00, 0xb1, 0x27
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
      0x97,
      0x3f,
      0x2f,
      0xa6,
      0x40,
      0x00,
      0x0c,
      0x74,
      0x58,
      0x96,
      0x48,
      0xbc,
      0x13,
      0x6a,
      0xa1,
      0x73
    ] => Some((
      1418,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa8, 0x76, 0x16, 0xa1, 0xf2, 0x97, 0xc0, 0x79, 0x18, 0x70, 0x6b, 0xa4, 0xb4, 0xa2, 0x54, 0x50, 0xbc, 0xc0,
            0xda, 0x39, 0x52, 0xe1, 0x11, 0x92, 0x7b, 0xf4, 0xb2, 0x51, 0xaf, 0x38, 0xa0, 0x19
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
      0x3b,
      0x27,
      0x1c,
      0x23,
      0x9a,
      0x0f,
      0x48,
      0xe6,
      0xe0,
      0x24,
      0x63,
      0x0c,
      0xed,
      0x24,
      0x27
    ] => Some((
      1419,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfa, 0x4e, 0x93, 0x00, 0xc8, 0xb7, 0xd2, 0xa6, 0xe2, 0x3a, 0xdd, 0x87, 0x49, 0xc7, 0xb7, 0x2e, 0xaf, 0xc8,
            0x2c, 0x4c, 0x8d, 0xd1, 0xc1, 0xed, 0x14, 0xa9, 0xa6, 0x1f, 0x45, 0x60, 0xb4, 0xcf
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
      0xe6,
      0x62,
      0xb8,
      0x09,
      0x3b,
      0x65,
      0x32,
      0x6d,
      0xc9,
      0xc1,
      0xa6,
      0x5d,
      0x66,
      0x72,
      0xc4,
      0x1f
    ] => Some((
      1420,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa0, 0x8f, 0x8b, 0x94, 0x50, 0xe2, 0xdc, 0xec, 0xd6, 0xa1, 0x79, 0x41, 0x94, 0x24, 0x62, 0x00, 0xc9, 0x1b,
            0xbd, 0x17, 0x21, 0xd1, 0x41, 0x2b, 0x67, 0x89, 0xaf, 0x23, 0x74, 0xc0, 0x00, 0x8b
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
      0xd1,
      0x7b,
      0xaf,
      0x0d,
      0x44,
      0x67,
      0xe7,
      0xb2,
      0x15,
      0xe7,
      0x9c,
      0x84,
      0x77,
      0xd5,
      0x30,
      0x05
    ] => Some((
      1421,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbd, 0xee, 0x47, 0xf1, 0x66, 0xbb, 0xe8, 0x65, 0x1b, 0x88, 0x1f, 0x7f, 0x46, 0xbc, 0x4e, 0xc8, 0xfe, 0xbc,
            0x88, 0xc4, 0xf9, 0x41, 0x6f, 0x18, 0x20, 0x64, 0x0f, 0x4e, 0x03, 0xbe, 0xa2, 0xa5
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
      0xe5,
      0xea,
      0xdc,
      0x48,
      0x73,
      0xb9,
      0x97,
      0xe9,
      0x4e,
      0x8b,
      0xf5,
      0x9f,
      0x8c,
      0x20,
      0x51
    ] => Some((
      1422,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb4, 0xad, 0xea, 0x6c, 0x35, 0x5b, 0x33, 0x05, 0x84, 0x07, 0xdb, 0xb5, 0x08, 0xd6, 0x4a, 0x5b, 0x1a, 0xab,
            0x57, 0x64, 0xb3, 0xb3, 0x67, 0x10, 0x3c, 0x41, 0x6e, 0xd7, 0xda, 0x68, 0xed, 0x70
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
      0x30,
      0x8e,
      0xb5,
      0xc7,
      0x0d,
      0x22,
      0x90,
      0xee,
      0xdd,
      0x92,
      0xb9,
      0x89,
      0xd3,
      0xe9,
      0x2d,
      0x4a
    ] => Some((
      1423,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x35, 0x32, 0x74, 0x6b, 0xcc, 0x24, 0x92, 0xed, 0xe3, 0xef, 0x6a, 0xd9, 0xbe, 0x86, 0xee, 0xbf, 0x29, 0x2f,
            0xff, 0x54, 0x18, 0xec, 0xe1, 0x3a, 0xf6, 0x17, 0x26, 0x85, 0x71, 0x31, 0xf3, 0x99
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
      0xee,
      0x58,
      0x04,
      0x0b,
      0x03,
      0x22,
      0xc5,
      0xdf,
      0x5f,
      0x54,
      0xc7,
      0x2c,
      0xd4,
      0xc0,
      0x08,
      0x47
    ] => Some((
      1424,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4e, 0xd6, 0x39, 0x55, 0x45, 0x04, 0xd1, 0xd8, 0x81, 0x84, 0xd1, 0xb8, 0x3e, 0xcd, 0x15, 0x13, 0x89, 0x82,
            0x00, 0x9b, 0xeb, 0xa8, 0x1a, 0x13, 0x81, 0x9c, 0x0a, 0xd7, 0x4a, 0x7c, 0x78, 0xe1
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
      0xc5,
      0x2b,
      0xf4,
      0x49,
      0xe1,
      0x86,
      0xe9,
      0x87,
      0xb4,
      0xc0,
      0xfb,
      0x5a,
      0xae,
      0x5e,
      0x8f,
      0x4d
    ] => Some((
      1425,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x37, 0xc1, 0x0b, 0x65, 0x30, 0x19, 0xca, 0x84, 0x0a, 0xb4, 0xf3, 0x68, 0x24, 0xd6, 0x45, 0x76, 0xda, 0xba,
            0xdc, 0x67, 0xee, 0x07, 0x2b, 0x71, 0x1b, 0x2d, 0x56, 0x6b, 0xd3, 0x75, 0x80, 0x9f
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
      0x43,
      0xa3,
      0xd4,
      0x59,
      0x89,
      0x11,
      0x46,
      0x5d,
      0x1f,
      0x35,
      0x3a,
      0x04,
      0x3d,
      0x7d,
      0xc5,
      0xa6
    ] => Some((
      1426,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb5, 0xf3, 0x4f, 0xe5, 0xb6, 0xb1, 0x85, 0x64, 0x99, 0x3d, 0x3a, 0x5b, 0xc9, 0xcd, 0x83, 0x8b, 0xc6, 0xdd,
            0x46, 0x1d, 0x03, 0x02, 0x76, 0x78, 0xf9, 0x09, 0xb2, 0xf4, 0x2e, 0x45, 0x07, 0x96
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
      0x02,
      0x0f,
      0xc1,
      0x33,
      0xba,
      0xdf,
      0x53,
      0xa8,
      0x89,
      0xee,
      0x38,
      0x38,
      0xd2,
      0x42,
      0x55,
      0x31
    ] => Some((
      1427,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x75, 0xfd, 0x6d, 0x03, 0x33, 0x44, 0xd7, 0x81, 0x48, 0x8f, 0x21, 0x86, 0xf3, 0x13, 0x78, 0xcb, 0xa1, 0x19,
            0x48, 0xf8, 0x63, 0x24, 0xea, 0xf7, 0x87, 0x26, 0xd1, 0xa5, 0x1f, 0x09, 0xc9, 0x43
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
      0x34,
      0x08,
      0xcd,
      0xb6,
      0x1b,
      0xbc,
      0x25,
      0x34,
      0x40,
      0xc8,
      0x6f,
      0x98,
      0x25,
      0x10,
      0x51,
      0x7a
    ] => Some((
      1428,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x19, 0x3a, 0x02, 0x08, 0xca, 0xfe, 0xb3, 0x5f, 0x8b, 0xbd, 0x75, 0x05, 0xf6, 0x14, 0xa1, 0xad, 0x8e, 0xf3,
            0xc1, 0xbf, 0x5a, 0x59, 0x15, 0x5a, 0xd1, 0x2e, 0x94, 0x06, 0x2d, 0x90, 0xa6, 0xcf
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
      0x71,
      0x67,
      0xd8,
      0xa2,
      0x02,
      0x25,
      0xe1,
      0x12,
      0x35,
      0xa3,
      0x7d,
      0xe3,
      0x6e,
      0x76,
      0x63,
      0xa0
    ] => Some((
      1429,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1c, 0xd7, 0x10, 0x60, 0x83, 0x46, 0x78, 0x61, 0xb9, 0x76, 0x9b, 0xcc, 0x68, 0x7c, 0x7f, 0x49, 0x8a, 0xe3,
            0xc0, 0x6e, 0xc5, 0xd9, 0xd0, 0x28, 0x84, 0x39, 0x99, 0x5e, 0xb2, 0xbe, 0x30, 0x11
          ]
        },
        argument_count: 3,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xdb,
      0xa2,
      0xc5,
      0xc9,
      0x28,
      0x37,
      0xdf,
      0xf5,
      0xa3,
      0x02,
      0x7c,
      0x00,
      0xe3,
      0x0d,
      0x86,
      0xc1
    ] => Some((
      1430,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd1, 0x35, 0x56, 0xff, 0x5c, 0xfc, 0xd1, 0x6b, 0x4f, 0xba, 0x08, 0xcf, 0x43, 0x84, 0x94, 0xac, 0xb9, 0x5a,
            0xc5, 0xe3, 0x7a, 0xf1, 0x24, 0xef, 0xde, 0x29, 0xa2, 0x42, 0x3f, 0x17, 0x07, 0xb4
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
      0x4a,
      0x33,
      0x73,
      0x74,
      0x42,
      0x1e,
      0x05,
      0xab,
      0xe1,
      0xbd,
      0x56,
      0x8a,
      0xd9,
      0x84,
      0xeb,
      0x0a
    ] => Some((
      1431,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcd, 0xf5, 0x8c, 0xce, 0xe4, 0x82, 0xe1, 0x0a, 0xe7, 0x51, 0x09, 0xc8, 0xc4, 0x8f, 0x5d, 0x03, 0xc8, 0xdb,
            0xb3, 0x4c, 0xe9, 0x4f, 0x6b, 0x7c, 0x36, 0x9a, 0xaf, 0xf5, 0xca, 0x95, 0x32, 0x79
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
      0x72,
      0x5f,
      0xb6,
      0xc6,
      0xd4,
      0xe9,
      0x86,
      0xa6,
      0x16,
      0x38,
      0xae,
      0x13,
      0x82,
      0x0f,
      0xe5,
      0x29
    ] => Some((
      1432,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xad, 0x82, 0xe3, 0x6d, 0x93, 0xcd, 0x50, 0x8b, 0x08, 0x2f, 0xc1, 0x89, 0xc0, 0x05, 0x3b, 0x27, 0x53, 0xae,
            0x09, 0xd7, 0x1a, 0x88, 0x26, 0xf4, 0x74, 0xb5, 0x86, 0x0a, 0x04, 0x5c, 0xd5, 0xb6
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
      0x79,
      0x3f,
      0x07,
      0x89,
      0x4b,
      0x86,
      0x6a,
      0x2a,
      0xe6,
      0x54,
      0x7e,
      0xd0,
      0x2d,
      0x8c,
      0x87,
      0x41
    ] => Some((
      1433,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa7, 0xfd, 0xcc, 0xb8, 0xc9, 0x8b, 0xa0, 0xeb, 0x70, 0xd1, 0x48, 0xa0, 0xca, 0x31, 0x47, 0xf6, 0x51, 0x2f,
            0x07, 0xfe, 0x5d, 0x0d, 0x56, 0x38, 0xc6, 0x19, 0x83, 0x4a, 0xd4, 0x15, 0x51, 0x8b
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
      0xa8,
      0x98,
      0x99,
      0x31,
      0x5a,
      0xbe,
      0x7b,
      0x10,
      0x82,
      0x28,
      0x54,
      0x60,
      0xe3,
      0x30,
      0x40
    ] => Some((
      1434,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x91, 0x9b, 0x3c, 0x1f, 0xbf, 0x12, 0x96, 0xa9, 0xfc, 0x88, 0xbf, 0x01, 0x2c, 0x3c, 0xa0, 0x86, 0x60, 0x1b,
            0xb8, 0x4f, 0x01, 0xd7, 0x05, 0xcc, 0xc9, 0xbd, 0x87, 0xee, 0x4e, 0xe4, 0x0d, 0xa1
          ]
        },
        argument_count: 11,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x4d,
      0x24,
      0x17,
      0xa0,
      0x86,
      0x55,
      0xca,
      0x55,
      0xba,
      0xf3,
      0x3a,
      0x9a,
      0x5f,
      0xf3,
      0x7e,
      0xc4
    ] => Some((
      1435,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa2, 0x80, 0xca, 0x96, 0x0f, 0x90, 0xfc, 0x29, 0x0e, 0xe3, 0x11, 0xcc, 0x94, 0xcf, 0xfc, 0x5f, 0x7a, 0xa4,
            0x0e, 0xec, 0x71, 0xe9, 0x7d, 0x9a, 0x74, 0x30, 0x10, 0x94, 0x0a, 0x4c, 0x9c, 0x0a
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
      0xec,
      0x02,
      0x87,
      0x29,
      0xd9,
      0x1b,
      0x4d,
      0x90,
      0xab,
      0x6f,
      0xbe,
      0xf7,
      0x9c,
      0xe4,
      0xa8
    ] => Some((
      1436,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x64, 0x96, 0xe2, 0xee, 0xc1, 0xdd, 0x40, 0x74, 0xc8, 0x3d, 0x26, 0x90, 0xd5, 0x8d, 0xf5, 0x8e, 0xe5, 0xb8,
            0xc8, 0xe3, 0xe8, 0xa1, 0x22, 0xcf, 0x24, 0x37, 0xca, 0xf1, 0xf2, 0x63, 0xbc, 0x7a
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
      0xd0,
      0x0e,
      0xc6,
      0xf1,
      0x1a,
      0x57,
      0x19,
      0xf1,
      0x1d,
      0x83,
      0xd5,
      0x0a,
      0x75,
      0x86,
      0xbe,
      0x6b
    ] => Some((
      1437,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x09, 0x46, 0x3c, 0x08, 0xba, 0xb3, 0x5e, 0x18, 0x43, 0xe8, 0xbe, 0x32, 0xba, 0x4f, 0xeb, 0x41, 0x90, 0x53,
            0xc2, 0x06, 0xe6, 0x9c, 0xf5, 0xbf, 0x2a, 0x80, 0xff, 0xab, 0xab, 0xb8, 0x62, 0x8a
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
      0x3d,
      0x93,
      0xb1,
      0x85,
      0xb8,
      0x5f,
      0x40,
      0xf7,
      0x67,
      0x78,
      0x63,
      0x6d,
      0x11,
      0xb6,
      0xad,
      0x4a
    ] => Some((
      1438,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9c, 0x42, 0x7e, 0x20, 0xc5, 0xb6, 0x50, 0x5e, 0xfb, 0x18, 0x90, 0xa9, 0x79, 0xc9, 0x53, 0x2a, 0x0f, 0xce,
            0xab, 0xed, 0xab, 0xc9, 0x4d, 0x3d, 0xe0, 0x0d, 0xe2, 0x93, 0x9c, 0x89, 0x04, 0x6f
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
      0xed,
      0x65,
      0x7a,
      0x94,
      0x56,
      0x12,
      0x96,
      0x12,
      0xc5,
      0x1b,
      0x9a,
      0xf7,
      0xfb,
      0x3d,
      0x6b,
      0x8f
    ] => Some((
      1439,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x47, 0xb8, 0xae, 0xb0, 0x37, 0x01, 0x7f, 0x03, 0xe5, 0x02, 0xcf, 0x66, 0x5c, 0x02, 0x90, 0x45, 0xf6, 0x7d,
            0xb9, 0x22, 0x0b, 0x77, 0x5b, 0x3e, 0xa4, 0x82, 0x49, 0x4f, 0x51, 0x03, 0xd2, 0xe8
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
    1408 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonItemDetail::update_group_positions_6795650fe5(
        receiver as *mut crate::native::client::ui::AddonItemDetail,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::NumberArrayData,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::StringArrayData
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1409 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonItemSearch::run_search_82c912d8c3(
        receiver as *mut crate::native::client::ui::AddonItemSearch,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1410 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonListIcon::set_page_c1f0b0d570(
        receiver as *mut crate::native::client::ui::AddonListIcon,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1411 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonMainCross::refresh_current_item_nodes_4055437403(
        receiver as *mut crate::native::client::ui::AddonMainCross,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1412 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonMainCross::std_vector_command_data_insert_beef7949bf(
        context,
        (check(args, 0, 11, 8)?)
          as *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_addonmaincross_commanddata,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::ui::addon_main_cross_members::CommandData,
        (check(args, 2, 11, 8)?) as *mut crate::native::client::ui::addon_main_cross_members::CommandData
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1413 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonMainCross::update_help_text_f6648b2b6d(
        receiver as *mut crate::native::client::ui::AddonMainCross,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1414 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonMinionMountBase::switch_to_favorites_db87edd0f5(
        receiver as *mut crate::native::client::ui::AddonMinionMountBase,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1415 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::addon_name_plate_members::BakePlateRenderer::allocate_bake_425fe13072(
        receiver as *mut crate::native::client::ui::addon_name_plate_members::BakePlateRenderer,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::addon_name_plate_members::NamePlateObject
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1416 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::addon_name_plate_members::BakePlateRenderer::draw_8d01675612(
        receiver as *mut crate::native::client::ui::addon_name_plate_members::BakePlateRenderer,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkTextNode
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1417 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::addon_name_plate_members::BakePlateRenderer::draw_baked_f080396966(
        receiver as *mut crate::native::client::ui::addon_name_plate_members::BakePlateRenderer,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkTextNode,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::ui::addon_name_plate_members::BakeData
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1418 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::addon_name_plate_members::BakePlateRenderer::prepare_node_973f2fa640(
        receiver as *mut crate::native::client::ui::addon_name_plate_members::BakePlateRenderer,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::addon_name_plate_members::TextDrawArea,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::atk_font_manager_members::FontSet,
        (check(args, 2, 11, 8)?) as *mut crate::native::component::gui::AtkTextNode
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1419 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonNamePlate::update_all_name_plates_953b271c23(
        receiver as *mut crate::native::client::ui::AddonNamePlate,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1420 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonPvPCharacter::update_classes_e662b8093b(
        receiver as *mut crate::native::client::ui::AddonPvPCharacter,
        context,
        (check(args, 0, 11, 8)?) as *mut *mut crate::native::component::gui::NumberArrayData,
        (check(args, 1, 11, 8)?) as *mut *mut crate::native::component::gui::StringArrayData
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1421 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonRecipeMaterialList::set_window_lock_d17baf0d44(
        receiver as *mut crate::native::client::ui::AddonRecipeMaterialList,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1422 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonSalvageItemSelector::populate_salvage_item_list_item_44e5eadc48(
        receiver as *mut crate::native::client::ui::AddonSalvageItemSelector,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut *mut crate::native::component::gui::AtkResNode,
        (check(args, 2, 11, 8)?) as *mut crate::native::component::gui::AtkComponentListItemRenderer
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1423 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::AddonSatisfactionList::set_tab_308eb5c70d(
        receiver as *mut crate::native::client::ui::AddonSatisfactionList,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1424 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentAlarm::delete_alarm_ee58040b03(
        receiver as *mut crate::native::client::ui::agent::AgentAlarm,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1425 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentAlarm::delete_all_alarms_c52bf449e1(
        receiver as *mut crate::native::client::ui::agent::AgentAlarm,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1426 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentAozContentBriefing::is_weekly_challenge_complete_43a3d45989(
        receiver as *mut crate::native::client::ui::agent::AgentAozContentBriefing,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1427 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentArchiveItem::view_archive_item_020fc133ba(
        receiver as *mut crate::native::client::ui::agent::AgentArchiveItem,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1428 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentBannerEditor::open_for_gearset_3408cdb61b(
        receiver as *mut crate::native::client::ui::agent::AgentBannerEditor,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1429 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentBannerEditorState::get_preset_index_7167d8a202(
        receiver as *mut crate::native::client::ui::agent::AgentBannerEditorState,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 3, 16)?) as u16,
        (check(args, 2, 3, 16)?) as u16
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1430 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentBannerEditorState::save_dba2c5c928(
        receiver as *mut crate::native::client::ui::agent::AgentBannerEditorState,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1431 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentBannerEditorState::set_accent_4a33737442(
        receiver as *mut crate::native::client::ui::agent::AgentBannerEditorState,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1432 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentBannerEditorState::set_frame_725fb6c6d4(
        receiver as *mut crate::native::client::ui::agent::AgentBannerEditorState,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1433 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentBannerEditorState::set_has_changed_793f07894b(
        receiver as *mut crate::native::client::ui::agent::AgentBannerEditorState,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1434 => {
      if args.len() != 11 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentCatch::update_catch_3ba8989931(
        receiver as *mut crate::native::client::ui::agent::AgentCatch,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check_bool(args, 1)?) as u8,
        (check(args, 2, 3, 16)?) as u16,
        (check(args, 3, 1, 8)?) as u8,
        (check(args, 4, 1, 8)?) as u8,
        (check(args, 5, 1, 8)?) as u8,
        (check(args, 6, 1, 8)?) as u8,
        (check_bool(args, 7)?) as u8,
        (check_bool(args, 8)?) as u8,
        (check(args, 9, 1, 8)?) as u8,
        (check(args, 10, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1435 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentCharaCard::open_chara_card_for_content_id_4d2417a086(
        receiver as *mut crate::native::client::ui::agent::AgentCharaCard,
        context,
        (check(args, 0, 7, 64)?) as u64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1436 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentCharaCard::open_chara_card_for_object_1cec028729(
        receiver as *mut crate::native::client::ui::agent::AgentCharaCard,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::object::GameObject
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1437 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentCharaCard::open_chara_card_for_packet_d00ec6f11a(
        receiver as *mut crate::native::client::ui::agent::AgentCharaCard,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::network::CharaCardPacket,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1438 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentChatLog::hide_log_window_3d93b185b8(
        receiver as *mut crate::native::client::ui::agent::AgentChatLog,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1439 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentChatLog::insert_text_command_param_ed657a9456(
        receiver as *mut crate::native::client::ui::agent::AgentChatLog,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check_bool(args, 1)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
