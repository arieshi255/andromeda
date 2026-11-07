use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x5a,
      0x0a,
      0xc9,
      0xf0,
      0xf7,
      0xea,
      0x19,
      0xfc,
      0x98,
      0xef,
      0x5e,
      0xb0,
      0x55,
      0x01,
      0x87,
      0xd7
    ] => Some((
      1888,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x32, 0x7f, 0x86, 0x63, 0xfe, 0xf9, 0x63, 0xf2, 0xf3, 0xd4, 0x23, 0xc9, 0x20, 0xa5, 0x73, 0x6e, 0xc9, 0xcb,
            0xec, 0x0b, 0xca, 0xa6, 0x6a, 0x71, 0xa9, 0x68, 0xa3, 0x47, 0x2c, 0xf2, 0xf9, 0x4b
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
      0x93,
      0x28,
      0x76,
      0x6b,
      0xfc,
      0x64,
      0x77,
      0x8b,
      0xa3,
      0xac,
      0xfa,
      0x5e,
      0x33,
      0x21,
      0x19,
      0x80
    ] => Some((
      1889,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0e, 0xe8, 0x8b, 0x0f, 0x2f, 0xb1, 0x51, 0xa8, 0x26, 0x62, 0x9e, 0x62, 0x1f, 0x5e, 0x22, 0x11, 0xf5, 0x3c,
            0xc1, 0x49, 0xc4, 0xd5, 0xf1, 0x0b, 0xe3, 0x39, 0xd5, 0x54, 0x1a, 0xd8, 0x11, 0x15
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
      0xfc,
      0x08,
      0xa8,
      0x67,
      0x45,
      0xe7,
      0x05,
      0xbb,
      0x2f,
      0x06,
      0x39,
      0x6a,
      0x3e,
      0xff,
      0x3e,
      0xae
    ] => Some((
      1890,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4a, 0x81, 0xf0, 0x44, 0xc4, 0xa7, 0x9f, 0x57, 0xa4, 0xce, 0x9c, 0x18, 0x9b, 0x61, 0xe4, 0xbd, 0xa9, 0x01,
            0x4f, 0x49, 0xb9, 0xe6, 0xcd, 0x75, 0x3c, 0x32, 0xd0, 0x46, 0xe1, 0x07, 0x3a, 0x36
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
      0xdd,
      0xd3,
      0x34,
      0x53,
      0x2a,
      0xfe,
      0x9b,
      0x92,
      0xa8,
      0xfe,
      0xe7,
      0xf3,
      0x75,
      0x23,
      0xcb,
      0xec
    ] => Some((
      1891,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa3, 0x4b, 0xeb, 0x3a, 0x5c, 0xcd, 0x41, 0xb8, 0x05, 0xed, 0xea, 0xc2, 0x0a, 0x03, 0x8e, 0x1b, 0xb2, 0x0a,
            0x54, 0x63, 0x40, 0xe4, 0x7d, 0xc3, 0x88, 0xcd, 0x0f, 0x8b, 0x16, 0x34, 0x65, 0xe5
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
      0xa8,
      0x9f,
      0xea,
      0xa4,
      0x7f,
      0xbd,
      0xa7,
      0xda,
      0x0f,
      0xba,
      0x54,
      0x33,
      0x39,
      0x45,
      0x75,
      0x9c
    ] => Some((
      1892,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x94, 0xa6, 0x6e, 0x8a, 0xc9, 0x99, 0x63, 0x6e, 0xa0, 0x45, 0xf5, 0x20, 0xb7, 0xf6, 0x90, 0x64, 0x12, 0xa0,
            0x1c, 0xcb, 0x1c, 0xa1, 0x4e, 0x53, 0xc8, 0x21, 0xc8, 0xc9, 0xe4, 0xad, 0xaa, 0xba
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
      0x56,
      0xa1,
      0x26,
      0xdf,
      0x60,
      0x1f,
      0x2e,
      0x59,
      0xe4,
      0xd1,
      0x5a,
      0x0e,
      0x38,
      0xbe,
      0xb1,
      0x10
    ] => Some((
      1893,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8b, 0x30, 0x82, 0x14, 0x3d, 0x6d, 0x11, 0xad, 0x76, 0xe5, 0x2d, 0xe4, 0xa8, 0xd3, 0x1f, 0xfa, 0x9e, 0xec,
            0xfe, 0x4e, 0xce, 0xb1, 0x6d, 0xa1, 0x94, 0x24, 0xb8, 0xbc, 0x53, 0x42, 0x9b, 0xe8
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
      0xeb,
      0xac,
      0x38,
      0xa8,
      0x05,
      0xbc,
      0x22,
      0x3c,
      0x25,
      0x0f,
      0xdc,
      0xd4,
      0xe0,
      0x5f,
      0x73,
      0x3a
    ] => Some((
      1894,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9e, 0xaf, 0x42, 0x06, 0x34, 0x6e, 0x93, 0x2b, 0xe0, 0xb7, 0x21, 0x50, 0x49, 0xcd, 0xa9, 0x48, 0xc8, 0xfc,
            0x2d, 0x4d, 0xa8, 0xea, 0x27, 0xa3, 0x13, 0x79, 0x5b, 0xcd, 0xea, 0xb5, 0xde, 0xa4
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
      0xd2,
      0x47,
      0x15,
      0x0d,
      0x73,
      0x30,
      0xa7,
      0xea,
      0x3f,
      0x75,
      0x28,
      0x3b,
      0xc8,
      0x39,
      0xf0,
      0x14
    ] => Some((
      1895,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc5, 0xf2, 0xdd, 0xf1, 0x91, 0xf2, 0x5c, 0xa1, 0xc8, 0x04, 0xfc, 0x43, 0x11, 0xd3, 0x15, 0x36, 0xb6, 0x5b,
            0x55, 0x93, 0x8f, 0xf5, 0xa8, 0x68, 0xcf, 0x7f, 0xb5, 0xf4, 0x8a, 0xc5, 0xc9, 0x59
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
      0x1b,
      0x05,
      0x58,
      0x7c,
      0x64,
      0xf2,
      0x8f,
      0xb4,
      0x86,
      0xd6,
      0x66,
      0xea,
      0x7d,
      0xf2,
      0x43,
      0xc8
    ] => Some((
      1896,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x69, 0x22, 0xe1, 0xdc, 0x2b, 0xee, 0xfa, 0xce, 0x2c, 0x6d, 0xbe, 0xf3, 0x74, 0x1f, 0x64, 0x6d, 0x68, 0x90,
            0x38, 0xeb, 0xa3, 0xef, 0x99, 0x43, 0x40, 0xa1, 0x64, 0x7a, 0x60, 0x3f, 0x0a, 0x25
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
      0xc7,
      0xb4,
      0x68,
      0x17,
      0x62,
      0x26,
      0x46,
      0xa7,
      0x59,
      0xee,
      0xa6,
      0x8e,
      0xda,
      0x29,
      0x40,
      0xd9
    ] => Some((
      1897,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9a, 0x0d, 0x58, 0xc1, 0x90, 0xaf, 0xa8, 0x9a, 0x2b, 0x36, 0x04, 0x5d, 0x5a, 0x2a, 0xbf, 0xdc, 0x0f, 0xf8,
            0x77, 0x55, 0xe3, 0xc1, 0x2f, 0x49, 0xfa, 0x86, 0x27, 0x04, 0x43, 0xf8, 0x9d, 0xce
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
      0x70,
      0xd5,
      0x31,
      0xb2,
      0x85,
      0x22,
      0x94,
      0x3f,
      0x40,
      0x3b,
      0x06,
      0xfe,
      0x9b,
      0x5c,
      0x1c,
      0x9e
    ] => Some((
      1898,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x37, 0x03, 0x53, 0x96, 0x30, 0x92, 0xa6, 0x0c, 0xf1, 0xdf, 0x16, 0x68, 0x14, 0xeb, 0x65, 0x1b, 0x76, 0xf2,
            0x87, 0xd4, 0x3a, 0x1a, 0xe7, 0xc1, 0xe5, 0x93, 0xd2, 0xef, 0x83, 0x05, 0x7b, 0xd0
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
      0x8b,
      0x61,
      0x61,
      0x01,
      0x88,
      0x24,
      0x88,
      0x9e,
      0xb2,
      0xf2,
      0x57,
      0xc7,
      0x17,
      0x74,
      0x92,
      0xce
    ] => Some((
      1899,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdb, 0x88, 0x66, 0x08, 0x50, 0xa0, 0x1a, 0xeb, 0x4d, 0x20, 0xaa, 0x36, 0x0d, 0xac, 0xa2, 0x69, 0xda, 0x8b,
            0x3c, 0xc5, 0x30, 0x18, 0x9b, 0x75, 0x88, 0xfc, 0x88, 0x8a, 0x4a, 0x49, 0xa6, 0x2b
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
      0x1e,
      0x64,
      0xc8,
      0xa0,
      0x84,
      0x81,
      0xc5,
      0x00,
      0xd1,
      0x4a,
      0x0d,
      0x16,
      0xbd,
      0x9e,
      0x9d,
      0xb4
    ] => Some((
      1900,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcb, 0x0d, 0x75, 0xf0, 0x36, 0xa7, 0x12, 0x25, 0x5e, 0x20, 0xb8, 0x93, 0xc7, 0x9b, 0xbe, 0x1b, 0xa8, 0x42,
            0x54, 0x97, 0x1d, 0x73, 0x31, 0x3e, 0xe3, 0x2f, 0x06, 0xfd, 0x09, 0x55, 0xfe, 0x9b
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
      0x59,
      0x92,
      0x66,
      0xa0,
      0xa2,
      0x7f,
      0xf1,
      0xf3,
      0xd6,
      0xe4,
      0x8c,
      0xfc,
      0xe4,
      0x71,
      0x2d,
      0x2c
    ] => Some((
      1901,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x16, 0x49, 0xb9, 0x3f, 0xd2, 0xb8, 0xdc, 0xdd, 0x3c, 0x3a, 0x6a, 0x2a, 0x14, 0xd1, 0x1c, 0x4a, 0x93, 0x63,
            0x55, 0x49, 0xa7, 0xf9, 0x33, 0x75, 0x82, 0x2f, 0xc5, 0xa5, 0x7b, 0x28, 0xa0, 0x58
          ]
        },
        argument_count: 2,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xc6,
      0x0c,
      0x23,
      0xa2,
      0xce,
      0xbf,
      0x51,
      0xd5,
      0x3b,
      0x94,
      0x4c,
      0x27,
      0xe7,
      0x72,
      0x9b,
      0x44
    ] => Some((
      1902,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xee, 0x65, 0x49, 0x01, 0xe3, 0x2a, 0x78, 0xc8, 0x5c, 0x5f, 0x53, 0x92, 0x81, 0x13, 0xf1, 0x16, 0x2f, 0xce,
            0xba, 0x97, 0x8f, 0x25, 0x33, 0x20, 0x21, 0x1e, 0x8d, 0x11, 0x32, 0x3d, 0x87, 0xfa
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
      0xd8,
      0x9c,
      0xc9,
      0x06,
      0x8f,
      0x3a,
      0x91,
      0x27,
      0x4b,
      0x01,
      0xc9,
      0x28,
      0xd0,
      0x16,
      0x8c,
      0x0a
    ] => Some((
      1903,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc7, 0x3a, 0x89, 0x72, 0x42, 0xef, 0xf0, 0x4f, 0x5b, 0xd5, 0x67, 0x55, 0x7e, 0xa2, 0xe2, 0xc5, 0x9b, 0xbd,
            0xf4, 0x7f, 0x9f, 0x8d, 0x5e, 0xcb, 0xaf, 0x19, 0xee, 0x04, 0x68, 0xf8, 0xd9, 0xe4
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
      0x1e,
      0xb9,
      0x4c,
      0x2c,
      0xe6,
      0x7d,
      0x62,
      0x3b,
      0x36,
      0xfd,
      0x04,
      0xed,
      0x84,
      0xaa,
      0x9a,
      0xe4
    ] => Some((
      1904,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x17, 0x3e, 0xc2, 0xc3, 0x05, 0x89, 0xda, 0xbe, 0xd6, 0x86, 0x69, 0xe9, 0x49, 0x1d, 0x47, 0x74, 0xbc, 0x6a,
            0xf4, 0x48, 0xfe, 0xea, 0x23, 0x2c, 0x23, 0xbd, 0x5e, 0x5b, 0x34, 0x49, 0x07, 0x2f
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
      0xad,
      0x06,
      0xe9,
      0xba,
      0x95,
      0x29,
      0x5c,
      0x13,
      0x27,
      0x06,
      0xe7,
      0x70,
      0x34,
      0x0f,
      0x62,
      0xb4
    ] => Some((
      1905,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x85, 0xee, 0xf5, 0x74, 0xaa, 0x3a, 0xe8, 0x88, 0xca, 0x1c, 0x35, 0x4d, 0xe8, 0x09, 0x13, 0x98, 0xe4, 0x0f,
            0x94, 0xb1, 0xd3, 0xb9, 0xb0, 0x16, 0xa6, 0x4a, 0x25, 0xbe, 0xa6, 0xbc, 0x16, 0x1f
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
      0xe3,
      0xd9,
      0x99,
      0xb9,
      0xa9,
      0x5c,
      0x0e,
      0x32,
      0xe8,
      0x6c,
      0x43,
      0x95,
      0x66,
      0x85,
      0xa1
    ] => Some((
      1906,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5b, 0x00, 0x09, 0x0c, 0xfb, 0x1b, 0x40, 0xe3, 0x8e, 0x23, 0x03, 0xfa, 0xcd, 0x10, 0xa9, 0x34, 0x98, 0xd1,
            0x61, 0x40, 0xf6, 0xe0, 0x81, 0x71, 0x10, 0x02, 0x94, 0x90, 0x43, 0xa5, 0x65, 0x1d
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
      0xfe,
      0xd8,
      0x61,
      0x2e,
      0xf7,
      0x98,
      0x46,
      0x0c,
      0x86,
      0x49,
      0x20,
      0xbf,
      0x1b,
      0x09,
      0x2e,
      0xf4
    ] => Some((
      1907,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc4, 0xce, 0x37, 0xf4, 0xa2, 0xa2, 0x96, 0x45, 0xdc, 0xb3, 0x86, 0xad, 0x41, 0x4b, 0x8f, 0xd7, 0x62, 0x99,
            0x17, 0xb1, 0x31, 0xd2, 0x63, 0xc7, 0x6e, 0xd9, 0x76, 0xae, 0x68, 0xe0, 0x20, 0xde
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
      0xcc,
      0x62,
      0xe5,
      0xf5,
      0xa9,
      0xf3,
      0x0f,
      0xc6,
      0xba,
      0x92,
      0x6d,
      0xb9,
      0xdc,
      0xf3,
      0x73,
      0x57
    ] => Some((
      1908,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2d, 0x0e, 0xcc, 0x0f, 0x2a, 0xa5, 0x3a, 0x02, 0x09, 0x9d, 0x82, 0x58, 0x38, 0x74, 0x83, 0x6d, 0xdf, 0xba,
            0x05, 0x56, 0x43, 0x25, 0xf1, 0x43, 0x33, 0x0a, 0x74, 0x43, 0xa7, 0x8f, 0xb6, 0x13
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
      0x12,
      0xb0,
      0xe7,
      0x09,
      0xe2,
      0xf6,
      0x81,
      0x09,
      0xf9,
      0x47,
      0xa4,
      0x98,
      0x76,
      0x30,
      0x80
    ] => Some((
      1909,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd7, 0x8a, 0x3d, 0x51, 0x34, 0xf2, 0xa7, 0x09, 0x19, 0xa0, 0x75, 0xcb, 0xf0, 0xf8, 0x7a, 0x8d, 0x66, 0x05,
            0x19, 0x90, 0x29, 0x42, 0xe4, 0x8a, 0xc0, 0xcc, 0x91, 0x7d, 0xf5, 0xa8, 0x00, 0xd3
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
      0x1b,
      0xed,
      0x76,
      0xda,
      0x7e,
      0x0f,
      0x37,
      0xd5,
      0x02,
      0x74,
      0x2d,
      0x8b,
      0x34,
      0x04,
      0x32,
      0xdf
    ] => Some((
      1910,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2e, 0x48, 0x07, 0xbc, 0xa1, 0x62, 0x11, 0xc0, 0xe7, 0x72, 0x3e, 0x41, 0x0f, 0xc3, 0xcc, 0x18, 0x8f, 0xda,
            0xa7, 0xbd, 0xad, 0x96, 0x49, 0xa4, 0x29, 0xa3, 0xaf, 0xc0, 0xe7, 0xd6, 0xcf, 0x34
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
      0xd9,
      0xe0,
      0xb0,
      0x02,
      0x9d,
      0x36,
      0xce,
      0x9c,
      0xc3,
      0x18,
      0x49,
      0xf3,
      0xf1,
      0x68,
      0x35,
      0x73
    ] => Some((
      1911,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdd, 0xab, 0xf9, 0x39, 0xd3, 0x6a, 0x12, 0x3f, 0xb8, 0xce, 0x3c, 0x98, 0x6b, 0x8a, 0xef, 0xda, 0xa2, 0xcb,
            0xcd, 0x25, 0x6d, 0x08, 0xe8, 0x8a, 0x11, 0xbf, 0x16, 0x03, 0x67, 0x27, 0x46, 0x8c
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
      0x80,
      0x11,
      0x46,
      0x34,
      0x5b,
      0x5b,
      0x93,
      0x08,
      0xde,
      0x16,
      0xe1,
      0x9c,
      0xdd,
      0x41,
      0x62,
      0xb9
    ] => Some((
      1912,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x32, 0xfb, 0x75, 0xf5, 0x7b, 0x9d, 0x5c, 0xc4, 0xff, 0x0c, 0x30, 0x78, 0xf3, 0x59, 0xbd, 0xa1, 0x12, 0x32,
            0x5f, 0x86, 0x20, 0xc7, 0xb5, 0x78, 0x55, 0x0d, 0x5b, 0xb7, 0x95, 0x3e, 0x59, 0x86
          ]
        },
        argument_count: 5,
        result_kind: 5,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xca,
      0xf5,
      0xe1,
      0x76,
      0x3a,
      0xaf,
      0x8a,
      0x95,
      0xa4,
      0xbf,
      0xe6,
      0xab,
      0x26,
      0x8f,
      0xb2,
      0xc1
    ] => Some((
      1913,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6e, 0x39, 0xdf, 0x4f, 0xda, 0xb2, 0xc8, 0x74, 0x4d, 0x2b, 0xf0, 0xbb, 0x8e, 0x92, 0xdc, 0x7d, 0xdf, 0x92,
            0x0a, 0x88, 0xf9, 0x6b, 0x51, 0x19, 0x12, 0xd5, 0x7f, 0x60, 0x34, 0x9c, 0x5b, 0x5b
          ]
        },
        argument_count: 4,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x21,
      0xb4,
      0xeb,
      0x96,
      0xc9,
      0x69,
      0xa6,
      0x07,
      0xc1,
      0x36,
      0x2b,
      0xe9,
      0x56,
      0x5a,
      0x53,
      0x06
    ] => Some((
      1914,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcc, 0x11, 0xa7, 0x88, 0x87, 0xf2, 0x98, 0xfb, 0x1a, 0xf2, 0x34, 0xf6, 0x68, 0x01, 0xba, 0x30, 0x99, 0x30,
            0x54, 0x04, 0xd7, 0xaf, 0xf0, 0x61, 0x9c, 0x82, 0x9c, 0xd4, 0x03, 0xb8, 0xe0, 0x77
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
      0x4a,
      0xf8,
      0x0e,
      0xb1,
      0x03,
      0x64,
      0xee,
      0x7b,
      0x24,
      0x50,
      0xf1,
      0x4e,
      0x5b,
      0xf3,
      0x18,
      0x25
    ] => Some((
      1915,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcf, 0xf2, 0x90, 0x7d, 0xec, 0x20, 0xde, 0xe8, 0xb4, 0x1b, 0xc0, 0x29, 0x72, 0x57, 0xff, 0xe9, 0xda, 0xf5,
            0x26, 0x79, 0x67, 0x58, 0xa3, 0x64, 0xa0, 0xc4, 0x1e, 0xd6, 0x69, 0x4c, 0xce, 0x3f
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
      0x64,
      0xc6,
      0x89,
      0x1f,
      0x26,
      0x3c,
      0x30,
      0xf6,
      0x3b,
      0x0a,
      0x06,
      0x09,
      0xa2,
      0x0f,
      0x23,
      0x4c
    ] => Some((
      1916,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8e, 0xeb, 0xe4, 0x01, 0x88, 0x6b, 0xd1, 0x12, 0x8d, 0xf4, 0x8f, 0x41, 0xa4, 0xa9, 0xa8, 0xa0, 0x7c, 0x70,
            0x39, 0x23, 0x7c, 0xdb, 0x42, 0x87, 0x0b, 0x80, 0x67, 0xa8, 0x62, 0x91, 0x9f, 0x8d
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
      0xa0,
      0xbb,
      0x5b,
      0xcb,
      0x95,
      0x19,
      0x77,
      0x42,
      0xd8,
      0xa6,
      0xb8,
      0xdf,
      0xe8,
      0xeb,
      0xe5,
      0x78
    ] => Some((
      1917,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe6, 0x5f, 0x49, 0x71, 0x77, 0xa3, 0x5a, 0xeb, 0xa4, 0x54, 0x4b, 0x67, 0x1a, 0xf4, 0xc5, 0x3a, 0xf7, 0x6a,
            0x33, 0x0e, 0x24, 0xd0, 0x03, 0xd5, 0x7b, 0x00, 0xc5, 0x4d, 0x64, 0x0e, 0x14, 0xee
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
      0x44,
      0x3b,
      0x48,
      0x4d,
      0x50,
      0x89,
      0x45,
      0x71,
      0xb4,
      0xdc,
      0xb0,
      0x4e,
      0x62,
      0x6e,
      0x9b,
      0xed
    ] => Some((
      1918,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xba, 0x04, 0xc8, 0x55, 0x46, 0x82, 0xe6, 0x42, 0xb3, 0xe4, 0xeb, 0x67, 0x6a, 0x1a, 0xb3, 0xa6, 0xcf, 0x76,
            0x2e, 0x36, 0x43, 0xef, 0xea, 0xad, 0x11, 0xfe, 0x96, 0xf3, 0xef, 0x10, 0xdb, 0x2f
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
      0xb8,
      0x75,
      0xfa,
      0xe7,
      0xbb,
      0xff,
      0x6c,
      0xbf,
      0xe3,
      0x5c,
      0xa4,
      0x1a,
      0x1d,
      0xde,
      0x0f,
      0x50
    ] => Some((
      1919,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa1, 0x12, 0x79, 0xa6, 0xc0, 0x36, 0xe8, 0x19, 0x48, 0x54, 0x5e, 0x63, 0x4b, 0x3f, 0xb1, 0xc2, 0xd0, 0xa3,
            0xb9, 0xe0, 0x82, 0x07, 0x1f, 0x6a, 0x5a, 0x5f, 0xa2, 0x65, 0x4c, 0x48, 0x7d, 0x4c
          ]
        },
        argument_count: 1,
        result_kind: 5,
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
    1888 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot::initialize_5a0ac9f0f7(
        receiver as *mut crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1889 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot::is_slot_action_target_in_range_9328766bfc(receiver as *mut crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot, context).map(|result| result as u64).map_err(status).and_then(bool_result)
    }
    1890 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot::load_cost_data_for_slot_fc08a86745(
        receiver as *mut crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1891 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot::load_icon_id_ddd334532a(
        receiver as *mut crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1892 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarUIIntermediate::ctor_a89feaa47f(
        receiver as *mut crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarUIIntermediate,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1893 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::rapture_macro_module_members::Macro::clear_56a126df60(
        receiver as *mut crate::native::client::ui::misc::rapture_macro_module_members::Macro,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1894 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::rapture_macro_module_members::Macro::copy_ebac38a805(
        receiver as *mut crate::native::client::ui::misc::rapture_macro_module_members::Macro,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::misc::rapture_macro_module_members::Macro
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1895 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::rapture_macro_module_members::Macro::is_not_empty_d247150d73(
        receiver as *mut crate::native::client::ui::misc::rapture_macro_module_members::Macro,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1896 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::rapture_macro_module_members::Macro::set_icon_1b05587c64(
        receiver as *mut crate::native::client::ui::misc::rapture_macro_module_members::Macro,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1897 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RaptureTextModule::create_sheet_link_c7b4681762(
        receiver as *mut crate::native::client::ui::misc::RaptureTextModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::component::excel::ExcelSheet,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 2, 6, 32)?) as i32,
        (check(args, 3, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1898 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RaptureTextModule::set_global_temp_entity1_utf8_70d531b285(
        receiver as *mut crate::native::client::ui::misc::RaptureTextModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1899 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RaptureTextModule::set_global_temp_entity2_utf8_8b61610188(
        receiver as *mut crate::native::client::ui::misc::RaptureTextModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1900 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RecipeFavoriteModule::add_to_favorites_1e64c8a084(
        receiver as *mut crate::native::client::ui::misc::RecipeFavoriteModule,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 3, 16)?) as u16
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    1901 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RecipeFavoriteModule::get_entry_599266a0a2(
        receiver as *mut crate::native::client::ui::misc::RecipeFavoriteModule,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 3, 16)?) as u16
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1902 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RecipeFavoriteModule::is_favorited_c60c23a2ce(
        receiver as *mut crate::native::client::ui::misc::RecipeFavoriteModule,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1903 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RecipeFavoriteModule::remove_from_favorites_d89cc9068f(
        receiver as *mut crate::native::client::ui::misc::RecipeFavoriteModule,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 3, 16)?) as u16
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    1904 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RecommendEquipModule::clear_1eb94c2ce6(
        receiver as *mut crate::native::client::ui::misc::RecommendEquipModule,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1905 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RecommendEquipModule::equip_recommended_gear_ad06e9ba95(
        receiver as *mut crate::native::client::ui::misc::RecommendEquipModule,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1906 => {
      if args.len() != 6 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RecommendEquipModule::setup_a3e3d999b9(
        receiver as *mut crate::native::client::ui::misc::RecommendEquipModule,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 1, 8)?) as u8,
        (check(args, 2, 3, 16)?) as u16,
        (check(args, 3, 1, 8)?) as u8,
        (check(args, 4, 1, 8)?) as u8,
        (check(args, 5, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1907 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RecommendEquipModule::setup_for_class_job_fed8612ef7(
        receiver as *mut crate::native::client::ui::misc::RecommendEquipModule,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1908 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::ScreenLog::add_looted_item_screen_log_message_cc62e5f5a9(
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1909 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::ScreenLog::add_screen_log_entry_2612b0e709(
        context,
        (check(args, 0, 11, 8)?)
          as *mut crate::native::std::StdDeque__ffxivclientstructs_ffxiv_client_ui_misc_screenlogentry,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::ui::misc::ScreenLogEntry
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1910 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::ScreenLog::add_screen_log_message_1bed76da7e(
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::character::Character,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1911 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::ScreenLog::convert_log_message_id_to_screen_log_kind_d9e0b0029d(
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut i32
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1912 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::TeleportHistoryModule::add_to_history_801146345b(
        receiver as *mut crate::native::client::ui::misc::TeleportHistoryModule,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check_bool(args, 1)?) as u8,
        (check(args, 2, 1, 8)?) as u8,
        (check(args, 3, 1, 8)?) as u8,
        (check(args, 4, 1, 8)?) as u8
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    1913 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::TeleportHistoryModule::is_in_history_caf5e1763a(
        receiver as *mut crate::native::client::ui::misc::TeleportHistoryModule,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 1, 8)?) as u8,
        (check(args, 2, 1, 8)?) as u8,
        (check(args, 3, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1914 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::TermFilterModule::clear_entry_21b4eb96c9(
        receiver as *mut crate::native::client::ui::misc::TermFilterModule,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1915 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::TermFilterModule::set_entry_4af80eb103(
        receiver as *mut crate::native::client::ui::misc::TermFilterModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::misc::term_filter_module_members::TermFilterEntry,
        (check(args, 1, 6, 32)?) as i32,
        (check_bool(args, 2)?) as u8
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1916 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::TofuBoardOverview::write_to_unpacked_board_64c6891f26(
        receiver as *mut crate::native::client::ui::misc::TofuBoardOverview,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::misc::TofuUnpackedBoard,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 11, 8)?) as *mut crate::native::client::ui::RaptureAtkColorDataManager
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    1917 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::TofuData::delete_all_empty_folders_a0bb5bcb95(
        receiver as *mut crate::native::client::ui::misc::TofuData,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1918 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::TofuData::delete_all_items_443b484d50(
        receiver as *mut crate::native::client::ui::misc::TofuData,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1919 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::TofuData::get_item_order_index_b875fae7bb(
        receiver as *mut crate::native::client::ui::misc::TofuData,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
