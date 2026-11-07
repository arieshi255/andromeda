use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x19,
      0x19,
      0x78,
      0xb4,
      0xdd,
      0xcc,
      0x38,
      0xa0,
      0x0f,
      0x71,
      0xa3,
      0x65,
      0xb4,
      0xb0,
      0x57,
      0x6e
    ] => Some((
      1952,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x95, 0x5f, 0x23, 0xab, 0x46, 0x8a, 0xa4, 0xf2, 0xd5, 0x51, 0xc8, 0x6e, 0x78, 0x58, 0x6a, 0x43, 0x2f, 0xa1,
            0x01, 0x1f, 0x7b, 0x0f, 0x0b, 0x9d, 0x1f, 0x90, 0x32, 0x30, 0xe8, 0xe0, 0xbb, 0x52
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
      0x7f,
      0x76,
      0x0c,
      0xe2,
      0x8e,
      0xc0,
      0x33,
      0xe3,
      0x1b,
      0x80,
      0xb4,
      0x9e,
      0x40,
      0xe7,
      0xc6,
      0xc8
    ] => Some((
      1953,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb1, 0x8a, 0xf1, 0x46, 0xcb, 0xdd, 0x5a, 0x54, 0xe7, 0xe8, 0x5d, 0xf8, 0x5f, 0xc4, 0x76, 0x78, 0x46, 0xa2,
            0x60, 0xf9, 0x24, 0xbb, 0xfa, 0x37, 0x2f, 0xd3, 0x17, 0xc1, 0xc3, 0x8e, 0x41, 0x56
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
      0x27,
      0xd4,
      0x0f,
      0xff,
      0x65,
      0x2f,
      0xad,
      0x3e,
      0x50,
      0x62,
      0x5a,
      0x4e,
      0x0f,
      0x6f,
      0x2c,
      0xd4
    ] => Some((
      1954,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0a, 0x7f, 0x3d, 0x41, 0x2f, 0x71, 0xa6, 0x17, 0x31, 0x4b, 0x8e, 0x24, 0x85, 0xd8, 0x27, 0x5c, 0x1a, 0x61,
            0x68, 0x51, 0xfe, 0xba, 0x92, 0xde, 0x89, 0x2d, 0xf7, 0xeb, 0x95, 0x9f, 0xdf, 0xf7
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
      0x6d,
      0xd8,
      0xe4,
      0x87,
      0xdf,
      0xfe,
      0xc3,
      0x61,
      0x6f,
      0xa3,
      0x38,
      0x5b,
      0x9c,
      0xa4,
      0xee,
      0x66
    ] => Some((
      1955,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa5, 0x81, 0x4c, 0x0a, 0x18, 0xe7, 0xf1, 0x15, 0x61, 0xa0, 0x32, 0x07, 0x7c, 0x98, 0xbd, 0x1b, 0xdf, 0xe5,
            0xaf, 0xe1, 0xac, 0x8f, 0xd0, 0x38, 0xff, 0xa0, 0x91, 0xd1, 0xfd, 0x5b, 0x3a, 0x69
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
      0xea,
      0x36,
      0xb2,
      0x37,
      0x46,
      0x5c,
      0x19,
      0xb1,
      0x62,
      0xbe,
      0x2e,
      0x28,
      0x8b,
      0x92,
      0x37,
      0x32
    ] => Some((
      1956,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3e, 0x62, 0x81, 0xb4, 0x7c, 0x41, 0x34, 0x88, 0xd1, 0x25, 0x56, 0xc3, 0x3c, 0x38, 0xb5, 0xe4, 0xc2, 0x74,
            0x59, 0x69, 0x6d, 0x79, 0x04, 0x16, 0xe4, 0x2d, 0x06, 0x60, 0x27, 0x4d, 0xf1, 0x12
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
      0x93,
      0x33,
      0x29,
      0x28,
      0x55,
      0xa1,
      0x13,
      0x57,
      0xf7,
      0xff,
      0xd9,
      0x13,
      0x02,
      0x02,
      0x2b,
      0x87
    ] => Some((
      1957,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x08, 0x5d, 0x8c, 0x7a, 0x4a, 0x3a, 0x6d, 0xe2, 0x04, 0x79, 0x5a, 0xa7, 0xc0, 0x95, 0xcf, 0x36, 0x39, 0x43,
            0xb1, 0x6e, 0xf0, 0xaf, 0xdf, 0xcc, 0x49, 0x10, 0x8e, 0xff, 0x7d, 0x63, 0x55, 0x9c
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
      0xc0,
      0x0b,
      0x4c,
      0xaf,
      0xcf,
      0x55,
      0x08,
      0x1f,
      0x58,
      0x11,
      0xb5,
      0x7c,
      0x9f,
      0x3c,
      0x7d,
      0x74
    ] => Some((
      1958,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe9, 0x14, 0x73, 0xc0, 0x67, 0x09, 0xc5, 0xcc, 0x9e, 0xab, 0xc2, 0x95, 0x91, 0x07, 0x5a, 0xf8, 0xc3, 0x3c,
            0x10, 0x9d, 0x24, 0xcb, 0xe5, 0x46, 0xaa, 0xcd, 0x34, 0xc1, 0xcb, 0xf7, 0x16, 0x71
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
      0xbe,
      0xc7,
      0xe3,
      0x25,
      0xe3,
      0x27,
      0x19,
      0xaa,
      0x25,
      0xe1,
      0x4b,
      0xfb,
      0x0a,
      0x18,
      0x7b,
      0xe0
    ] => Some((
      1959,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe2, 0xd3, 0x39, 0x5c, 0x46, 0x42, 0x78, 0xf6, 0xb0, 0xe9, 0x09, 0x97, 0xd4, 0x70, 0x2b, 0xf5, 0x1e, 0xce,
            0x11, 0x9f, 0xc2, 0xe5, 0x1d, 0x01, 0x50, 0xc8, 0xb0, 0x47, 0x5d, 0x0a, 0xe1, 0x4e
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
      0x9d,
      0x04,
      0x51,
      0x86,
      0x59,
      0xce,
      0xb7,
      0xa7,
      0x74,
      0xd3,
      0x62,
      0xcd,
      0xf6,
      0x86,
      0x19,
      0xd5
    ] => Some((
      1960,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb5, 0x0a, 0xd0, 0x8e, 0x9a, 0x85, 0x66, 0xe2, 0xa7, 0xb5, 0xb1, 0x98, 0xad, 0xfc, 0x33, 0xbc, 0x67, 0x92,
            0x13, 0xde, 0x3a, 0x0a, 0x5f, 0x0f, 0x43, 0xa5, 0x10, 0xd4, 0x23, 0xe8, 0x3c, 0x66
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
      0x2c,
      0x4a,
      0x84,
      0x4d,
      0x55,
      0x1c,
      0xbe,
      0x10,
      0x85,
      0xd6,
      0x82,
      0x12,
      0x6d,
      0x34,
      0x90,
      0xb4
    ] => Some((
      1961,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb6, 0xf5, 0xc1, 0xfc, 0x36, 0xbe, 0x78, 0x70, 0x77, 0xa5, 0xc3, 0x43, 0xa9, 0x7b, 0x84, 0x75, 0x9e, 0x71,
            0x16, 0x5a, 0x4f, 0xfb, 0xce, 0xb3, 0x3f, 0xb0, 0x41, 0x35, 0x06, 0x2e, 0x04, 0xd7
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
      0x8f,
      0x66,
      0xd8,
      0xd4,
      0x0f,
      0xea,
      0x2a,
      0x8c,
      0x83,
      0xbe,
      0xc4,
      0x0f,
      0xe1,
      0xe4,
      0xc1,
      0x2a
    ] => Some((
      1962,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x65, 0x7b, 0x5e, 0x41, 0xfd, 0x35, 0x9c, 0xe9, 0x3b, 0x2f, 0x46, 0x15, 0x7c, 0xf2, 0x7e, 0x34, 0xcb, 0x0c,
            0xa9, 0xc7, 0xf3, 0xc9, 0x43, 0xfc, 0x72, 0x59, 0x88, 0x77, 0x3c, 0xd9, 0xdb, 0x8c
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
      0xa7,
      0x54,
      0xb8,
      0x88,
      0x35,
      0xf6,
      0xc4,
      0xa7,
      0xdc,
      0xc4,
      0x02,
      0x49,
      0xf5,
      0xf0,
      0x4c,
      0xc5
    ] => Some((
      1963,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdc, 0x32, 0x21, 0x20, 0x72, 0x79, 0xd2, 0x42, 0xa1, 0xbb, 0x58, 0x62, 0x47, 0x98, 0x7b, 0x35, 0x1d, 0x2b,
            0x47, 0x66, 0x17, 0x22, 0x99, 0x82, 0xe3, 0x95, 0x07, 0xe6, 0xeb, 0x8c, 0x82, 0xf3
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
      0x14,
      0x8a,
      0x41,
      0x83,
      0x99,
      0x85,
      0x08,
      0x02,
      0x83,
      0xe1,
      0x67,
      0x10,
      0xeb,
      0x83,
      0xf2,
      0xe0
    ] => Some((
      1964,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe6, 0x90, 0x2d, 0x78, 0x6c, 0x00, 0xb5, 0xbe, 0xa3, 0xa2, 0xf5, 0xca, 0x23, 0xbc, 0x1b, 0x14, 0xca, 0xda,
            0xfd, 0x40, 0xf0, 0xe4, 0xd9, 0xef, 0xbf, 0xa7, 0x3e, 0x72, 0x29, 0x1f, 0xac, 0x9c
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
      0x54,
      0x31,
      0xf7,
      0xb5,
      0xc4,
      0x71,
      0xf3,
      0x35,
      0xb4,
      0x65,
      0xde,
      0x2a,
      0xe2,
      0x96,
      0xa5,
      0x9e
    ] => Some((
      1965,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5b, 0x64, 0xf3, 0x64, 0x16, 0xf0, 0x40, 0x80, 0x7b, 0x0c, 0xba, 0x88, 0xa8, 0x2c, 0x07, 0x10, 0xbf, 0x94,
            0xf7, 0x6e, 0x84, 0x32, 0xce, 0xe9, 0xc2, 0xe3, 0xbb, 0x8c, 0x66, 0x16, 0x23, 0x02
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
      0xb4,
      0x9e,
      0x47,
      0xb4,
      0x65,
      0x99,
      0xed,
      0x2e,
      0x53,
      0x14,
      0x04,
      0xcd,
      0x77,
      0x1f,
      0x17,
      0xc2
    ] => Some((
      1966,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd8, 0x01, 0x53, 0x5a, 0x3e, 0x3a, 0x46, 0x7f, 0x73, 0x16, 0xd0, 0x73, 0x20, 0x86, 0x67, 0x59, 0x60, 0x09,
            0xf2, 0xae, 0x18, 0xf5, 0xe1, 0x3e, 0xc0, 0x72, 0x30, 0x47, 0xeb, 0xf4, 0xa6, 0x07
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
      0x42,
      0x6b,
      0x8f,
      0x3b,
      0xdb,
      0xb9,
      0x96,
      0x7f,
      0x33,
      0x6f,
      0xe8,
      0x9f,
      0xa8,
      0xb9,
      0x65,
      0x16
    ] => Some((
      1967,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x77, 0x3b, 0xce, 0x4e, 0xc5, 0x8c, 0x47, 0xf3, 0x66, 0x92, 0x25, 0xaa, 0xcc, 0x09, 0x46, 0xfd, 0x8e, 0x63,
            0x7b, 0xa7, 0x64, 0x87, 0x2c, 0x99, 0xbb, 0xe8, 0x0f, 0x61, 0x71, 0xe7, 0x64, 0x52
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
      0x70,
      0x2c,
      0xd4,
      0x1e,
      0x83,
      0xaa,
      0x9c,
      0x8c,
      0x27,
      0xb4,
      0x1f,
      0x51,
      0xa1,
      0xb7,
      0x15,
      0x82
    ] => Some((
      1968,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xef, 0xe9, 0x81, 0x38, 0xc6, 0x62, 0x82, 0x48, 0xdf, 0x33, 0xfc, 0x00, 0xad, 0x0e, 0x44, 0x72, 0x8c, 0xea,
            0xd8, 0x03, 0x49, 0xd0, 0x8f, 0x9a, 0x7a, 0xdd, 0x53, 0xf6, 0x33, 0x64, 0x34, 0x77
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
      0xbd,
      0xda,
      0x16,
      0x9f,
      0xf1,
      0x9e,
      0xb7,
      0x68,
      0xe3,
      0x6d,
      0x74,
      0x12,
      0xa7,
      0x0b,
      0x32,
      0x37
    ] => Some((
      1969,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbc, 0x40, 0x2d, 0x81, 0xe4, 0xe4, 0x4b, 0x9c, 0x3f, 0xc5, 0xc6, 0x80, 0xed, 0xeb, 0x3a, 0x71, 0x05, 0x26,
            0x75, 0x61, 0xf2, 0x28, 0x21, 0x78, 0xe4, 0xd4, 0x8c, 0x2a, 0x9f, 0xd7, 0x94, 0xb1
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
      0x66,
      0xea,
      0x42,
      0xf1,
      0xe3,
      0x89,
      0xf9,
      0xff,
      0x25,
      0xbf,
      0x86,
      0x2e,
      0x12,
      0x73,
      0x93,
      0x24
    ] => Some((
      1970,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf4, 0xb7, 0x78, 0xa1, 0x0e, 0xf9, 0x99, 0xf8, 0xbb, 0x83, 0x60, 0xe5, 0x8c, 0xc6, 0x49, 0xf8, 0x84, 0x61,
            0x04, 0x74, 0xcb, 0x92, 0xac, 0x4e, 0x88, 0xab, 0x70, 0x18, 0x82, 0x92, 0x3b, 0x29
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
      0xd4,
      0x08,
      0xf2,
      0xcd,
      0x9c,
      0x0d,
      0x98,
      0x10,
      0xeb,
      0x25,
      0xd5,
      0x3d,
      0x1e,
      0x25,
      0xbf
    ] => Some((
      1971,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfe, 0xf6, 0x7a, 0xfe, 0xb2, 0xcd, 0xe7, 0x98, 0xf0, 0xcd, 0x55, 0xa2, 0x89, 0xd0, 0x7a, 0xb2, 0x71, 0xf5,
            0xcb, 0xde, 0xc5, 0x00, 0x1c, 0x59, 0xbf, 0x62, 0x9f, 0x2a, 0x4c, 0x5f, 0x9b, 0x22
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
      0x81,
      0x0d,
      0xe1,
      0xc7,
      0x50,
      0x01,
      0xa4,
      0xfe,
      0x85,
      0x88,
      0x6c,
      0x96,
      0x5a,
      0x58,
      0x31,
      0x09
    ] => Some((
      1972,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x92, 0xaf, 0x08, 0x2f, 0xfb, 0xaf, 0xfb, 0x3b, 0x82, 0x3a, 0xde, 0xa1, 0x68, 0xd7, 0xe4, 0x75, 0xc9, 0x59,
            0x97, 0x08, 0x6b, 0x1d, 0xb2, 0x75, 0x8d, 0x99, 0xe2, 0xc6, 0xc3, 0x25, 0x51, 0xef
          ]
        },
        argument_count: 7,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xd8,
      0xcc,
      0xe7,
      0xb1,
      0x44,
      0x35,
      0x41,
      0xf0,
      0xf0,
      0x55,
      0x9f,
      0xc3,
      0x6d,
      0xe0,
      0x8c,
      0xad
    ] => Some((
      1973,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd7, 0x92, 0x9f, 0x0d, 0x31, 0x42, 0xb1, 0xf8, 0xbc, 0x16, 0x1c, 0x66, 0x7b, 0x4a, 0x79, 0x4f, 0x75, 0xe4,
            0x5a, 0x41, 0xf0, 0x23, 0xc6, 0x10, 0x15, 0xd9, 0x24, 0x6c, 0xb6, 0x5b, 0xf6, 0x8c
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
      0xcf,
      0xd3,
      0x99,
      0x0a,
      0x85,
      0xfe,
      0x61,
      0x53,
      0x30,
      0xc0,
      0xff,
      0x1f,
      0x10,
      0x9b,
      0x55,
      0xf7
    ] => Some((
      1974,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x88, 0xce, 0x8c, 0x2e, 0xab, 0x51, 0xfe, 0x57, 0xf2, 0x52, 0xab, 0x1f, 0x00, 0xdf, 0xac, 0xcc, 0x74, 0xa6,
            0x42, 0x39, 0x6d, 0x2b, 0x3d, 0x69, 0xbf, 0x21, 0x84, 0xbb, 0xcf, 0x6d, 0x36, 0xba
          ]
        },
        argument_count: 7,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x3f,
      0x16,
      0x0c,
      0x50,
      0x8d,
      0x2f,
      0x75,
      0x22,
      0x7a,
      0x23,
      0x74,
      0x86,
      0xf1,
      0xf9,
      0x4d,
      0x91
    ] => Some((
      1975,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x98, 0x80, 0xd1, 0x3d, 0xf6, 0x9c, 0x2f, 0x4e, 0xa1, 0xea, 0x3a, 0x92, 0xb3, 0x12, 0x62, 0x06, 0x6b, 0xbc,
            0x4b, 0xa8, 0xcd, 0x3d, 0x54, 0x24, 0x7b, 0x95, 0x81, 0x73, 0x11, 0x74, 0xff, 0x40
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
      0x7b,
      0x17,
      0x3f,
      0x43,
      0x21,
      0x35,
      0x5b,
      0x4b,
      0x19,
      0x07,
      0xab,
      0xbd,
      0xd3,
      0x57,
      0x58,
      0x3b
    ] => Some((
      1976,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd7, 0x5d, 0x35, 0x3b, 0xb4, 0xe4, 0x23, 0x41, 0x66, 0x8e, 0x0f, 0x44, 0x69, 0xfb, 0x71, 0xa7, 0x08, 0xa4,
            0x13, 0x6c, 0xa7, 0xef, 0xfa, 0x60, 0x22, 0xe5, 0x7a, 0x11, 0x0d, 0x1d, 0xf0, 0xb5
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
      0x4d,
      0x25,
      0xa9,
      0x31,
      0x64,
      0x58,
      0x3e,
      0xa7,
      0xe2,
      0xab,
      0xd1,
      0x20,
      0x98,
      0x33,
      0xe6,
      0xf4
    ] => Some((
      1977,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x46, 0x26, 0xd6, 0x8b, 0xfe, 0x47, 0x50, 0xc7, 0x8e, 0xc1, 0xfa, 0xc1, 0x9a, 0xd9, 0x34, 0x0b, 0xbe, 0xa6,
            0x92, 0x0d, 0x57, 0x09, 0x9d, 0xc5, 0x11, 0xe3, 0xf1, 0xb4, 0x11, 0x0b, 0x0e, 0xf4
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
      0xaf,
      0xc6,
      0xec,
      0x12,
      0xb1,
      0x89,
      0x93,
      0xd4,
      0x51,
      0x2c,
      0xd1,
      0xaa,
      0x7d,
      0xc3,
      0x03,
      0x07
    ] => Some((
      1978,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9a, 0x81, 0xe7, 0x2c, 0x13, 0x7d, 0x26, 0x37, 0x84, 0x67, 0x5e, 0x52, 0x3d, 0xb8, 0x8e, 0xc0, 0xf8, 0xb3,
            0x22, 0x83, 0x8c, 0x15, 0x8f, 0x9a, 0x3b, 0x04, 0x12, 0x1d, 0x17, 0xdd, 0x63, 0xfe
          ]
        },
        argument_count: 0,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x35,
      0x7f,
      0x70,
      0x20,
      0x19,
      0xa2,
      0x1e,
      0xc5,
      0x21,
      0x11,
      0x8b,
      0x34,
      0xb0,
      0x1e,
      0x8d,
      0x56
    ] => Some((
      1979,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5d, 0x87, 0xc8, 0xc9, 0x86, 0x86, 0x13, 0xbf, 0xe1, 0x0c, 0x58, 0x49, 0x1e, 0x16, 0x17, 0x15, 0xbd, 0xa6,
            0x44, 0x4f, 0x16, 0x7a, 0x75, 0x40, 0x44, 0xc8, 0x87, 0x23, 0x3b, 0x5a, 0x8f, 0xd3
          ]
        },
        argument_count: 2,
        result_kind: 0,
        flags: 1,
        reason: 1,
        marshal_status: AN_STATUS_UNSUPPORTED,
        reserved: 0
      }
    )),
    [
      0xd5,
      0x7a,
      0x27,
      0x4b,
      0xf7,
      0xba,
      0x2a,
      0x79,
      0x7a,
      0xa0,
      0x23,
      0x62,
      0x2c,
      0x56,
      0x17,
      0xc1
    ] => Some((
      1980,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc0, 0x61, 0x7a, 0xfa, 0x43, 0xf0, 0xaf, 0xb0, 0x83, 0x70, 0x9b, 0x1f, 0xde, 0x09, 0x91, 0x60, 0x3a, 0xe3,
            0x1b, 0xa4, 0x72, 0x28, 0xde, 0x3c, 0x5c, 0xe1, 0x21, 0xdd, 0x67, 0x0b, 0xb2, 0x2f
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
      0x7c,
      0x7e,
      0x6d,
      0x58,
      0x05,
      0xf3,
      0x53,
      0x28,
      0x64,
      0x1c,
      0xbc,
      0x98,
      0x12,
      0x29,
      0x53,
      0x9d
    ] => Some((
      1981,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x72, 0x44, 0x86, 0x21, 0x6e, 0xbc, 0x5d, 0xc8, 0x92, 0x53, 0xe2, 0x5d, 0xa8, 0x0d, 0xeb, 0x64, 0x81, 0xa0,
            0x76, 0x44, 0x4e, 0xb9, 0x93, 0x73, 0x72, 0xa9, 0xf7, 0xa2, 0xdf, 0xae, 0xc4, 0x25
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
      0xfb,
      0xe5,
      0xf9,
      0xd2,
      0x66,
      0xb8,
      0x7f,
      0xbc,
      0xa7,
      0x68,
      0x56,
      0x23,
      0x71,
      0xd6,
      0xfd,
      0x51
    ] => Some((
      1982,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x60, 0x90, 0x89, 0xd3, 0x0b, 0xa7, 0xc7, 0x39, 0x29, 0xc5, 0x95, 0x10, 0x65, 0x64, 0x3f, 0x29, 0x91, 0xaf,
            0x44, 0xd1, 0x3f, 0xfd, 0xed, 0x3c, 0x75, 0x9d, 0x1f, 0x0f, 0x38, 0x54, 0x99, 0x48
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
      0xc3,
      0xbc,
      0xcc,
      0x40,
      0x7f,
      0x94,
      0x45,
      0x9f,
      0xa3,
      0xe5,
      0xb6,
      0x16,
      0xd0,
      0xfb,
      0x54,
      0x84
    ] => Some((
      1983,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x35, 0xac, 0x00, 0x37, 0xdb, 0xc1, 0x3e, 0x8d, 0xa1, 0xd9, 0xa4, 0x15, 0xcf, 0xc7, 0xdc, 0xf7, 0xe1, 0xa7,
            0x84, 0x62, 0x67, 0x37, 0x0e, 0x8b, 0x39, 0x28, 0x68, 0xec, 0x2f, 0x9b, 0xbe, 0xe8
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
    1952 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::PreviewController::set_owner_addon_191978b4dd(
        receiver as *mut crate::native::client::ui::PreviewController,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkUnitBase,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1953 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::PreviewController::set_portrait_component_7f760ce28e(
        receiver as *mut crate::native::client::ui::PreviewController,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkResNode
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1954 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::PreviewController::set_preview_component_27d40fff65(
        receiver as *mut crate::native::client::ui::PreviewController,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkResNode
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1955 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::PreviewController::set_preview_error_visibility_6dd8e487df(
        receiver as *mut crate::native::client::ui::PreviewController,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1956 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::PreviewController::set_preview_texture_ea36b23746(
        receiver as *mut crate::native::client::ui::PreviewController,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::kernel::Texture
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1957 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::PreviewController::set_reset_button_9333292855(
        receiver as *mut crate::native::client::ui::PreviewController,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkComponentButton,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1958 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::RaptureAtkHistory::get_current2_c00b4cafcf(
        receiver as *mut crate::native::client::ui::RaptureAtkHistory,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1959 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::RaptureAtkHistory::get_current_bec7e325e3(
        receiver as *mut crate::native::client::ui::RaptureAtkHistory,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1960 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::RaptureAtkHistory::next_9d04518659(
        receiver as *mut crate::native::client::ui::RaptureAtkHistory,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1961 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::RaptureAtkHistory::previous_2c4a844d55(
        receiver as *mut crate::native::client::ui::RaptureAtkHistory,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1962 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::RaptureAtkHistory::reset_8f66d8d40f(
        receiver as *mut crate::native::client::ui::RaptureAtkHistory,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1963 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::rapture_atk_module_members::ItemCache::clear_a754b88835(
        receiver as *mut crate::native::client::ui::rapture_atk_module_members::ItemCache,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1964 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::rapture_atk_module_members::ItemCache::dtor_148a418399(
        receiver as *mut crate::native::client::ui::rapture_atk_module_members::ItemCache,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1965 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::rapture_atk_module_members::ItemCache::set_from_inventory_item_5431f7b5c4(
        receiver as *mut crate::native::client::ui::rapture_atk_module_members::ItemCache,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::InventoryItem
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1966 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::rapture_atk_module_members::ItemCache::update_b49e47b465(
        receiver as *mut crate::native::client::ui::rapture_atk_module_members::ItemCache,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut core::ffi::c_void,
        (check(args, 2, 5, 32)?) as u32,
        (check(args, 3, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1967 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::RaptureAtkUnitManager::get_addon_by_name_hash_426b8f3bdb(
        receiver as *mut crate::native::client::ui::RaptureAtkUnitManager,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1968 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::shell::RaptureShellModule::cancel_macro_702cd41e83(
        receiver as *mut crate::native::client::ui::shell::RaptureShellModule,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1969 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::shell::RaptureShellModule::change_chat_channel_bdda169ff1(
        receiver as *mut crate::native::client::ui::shell::RaptureShellModule,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check_bool(args, 3)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1970 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::shell::RaptureShellModule::execute_macro_66ea42f1e3(
        receiver as *mut crate::native::client::ui::shell::RaptureShellModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::misc::rapture_macro_module_members::Macro
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1971 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::shell::RaptureShellModule::reply_in_selected_chat_mode_96d408f2cd(
        receiver as *mut crate::native::client::ui::shell::RaptureShellModule,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1972 => {
      if args.len() != 7 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::shell::RaptureShellModule::set_context_tell_target_810de1c750(
        receiver as *mut crate::native::client::ui::shell::RaptureShellModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 2, 3, 16)?) as u16,
        (check(args, 3, 7, 64)?) as u64,
        (check(args, 4, 7, 64)?) as u64,
        (check(args, 5, 3, 16)?) as u16,
        (check_bool(args, 6)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1973 => {
      if args.len() != 6 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::shell::RaptureShellModule::set_context_tell_target_in_foray_d8cce7b144(
        receiver as *mut crate::native::client::ui::shell::RaptureShellModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 2, 3, 16)?) as u16,
        (check(args, 3, 7, 64)?) as u64,
        (check(args, 4, 7, 64)?) as u64,
        (check(args, 5, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1974 => {
      if args.len() != 7 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::shell::RaptureShellModule::set_tell_target_in_foray_cfd3990a85(
        receiver as *mut crate::native::client::ui::shell::RaptureShellModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 2, 3, 16)?) as u16,
        (check(args, 3, 7, 64)?) as u64,
        (check(args, 4, 7, 64)?) as u64,
        (check(args, 5, 3, 16)?) as u16,
        (check_bool(args, 6)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1975 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::shell::RaptureShellModule::try_get_macro_icon_command_3f160c508d(
        receiver as *mut crate::native::client::ui::shell::RaptureShellModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::misc::rapture_macro_module_members::Macro,
        (check(args, 1, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1976 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::TabController::get_first_button_7b173f4321(
        receiver as *mut crate::native::client::ui::TabController,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1977 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::TabController::get_last_button_4d25a93164(
        receiver as *mut crate::native::client::ui::TabController,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1978 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::TabController::get_tab_index_afc6ec12b1(
        receiver as *mut crate::native::client::ui::TabController,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1979 => Err(AN_STATUS_UNSUPPORTED),
    1980 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::TabController::register_input_received_event_d57a274bf7(
        receiver as *mut crate::native::client::ui::TabController,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkUnitBase
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1981 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::TabController::set_tab_count_7c7e6d5805(
        receiver as *mut crate::native::client::ui::TabController,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1982 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::TabController::set_tab_index_fbe5f9d266(
        receiver as *mut crate::native::client::ui::TabController,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1983 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::TabController::set_tab_index_and_call_back_c3bccc407f(
        receiver as *mut crate::native::client::ui::TabController,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
