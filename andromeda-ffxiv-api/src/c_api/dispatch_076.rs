use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x02,
      0xee,
      0x56,
      0x9a,
      0xa0,
      0x67,
      0x00,
      0x9d,
      0xf5,
      0x25,
      0x0a,
      0x5f,
      0x75,
      0xba,
      0x13,
      0x4d
    ] => Some((
      2432,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x23, 0x94, 0xf6, 0xbc, 0x94, 0xb6, 0xdb, 0x14, 0x46, 0x87, 0x2a, 0x28, 0x78, 0x2b, 0x70, 0xe7, 0xa3, 0x7d,
            0x3a, 0x70, 0xce, 0x31, 0xda, 0x6b, 0x84, 0x61, 0x09, 0x49, 0xd1, 0x12, 0xd6, 0xe9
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
      0x91,
      0x92,
      0x00,
      0x8e,
      0x06,
      0x1a,
      0xc0,
      0xac,
      0x47,
      0xd2,
      0x90,
      0x64,
      0xef,
      0x3b,
      0x5f,
      0x90
    ] => Some((
      2433,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa8, 0xea, 0xb8, 0xe0, 0xf2, 0xc4, 0x43, 0x33, 0x77, 0xe8, 0xa8, 0x99, 0x88, 0x53, 0xb0, 0x06, 0xf3, 0x45,
            0x7b, 0x3f, 0x9d, 0x1b, 0xfb, 0x52, 0x2d, 0x53, 0xfb, 0x49, 0x5c, 0x75, 0x0d, 0x30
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
      0x49,
      0x0b,
      0x68,
      0xac,
      0x53,
      0xf7,
      0x62,
      0x29,
      0x0e,
      0x88,
      0x23,
      0x9a,
      0xe7,
      0x9b,
      0x3e,
      0x22
    ] => Some((
      2434,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd2, 0x24, 0xcc, 0xdb, 0xc5, 0x36, 0x88, 0x5c, 0x7b, 0x97, 0x4a, 0xc3, 0xff, 0xe9, 0x0a, 0xfc, 0xfa, 0xd1,
            0x88, 0x74, 0x07, 0xcb, 0x38, 0x91, 0x41, 0x32, 0xfc, 0x1a, 0x23, 0x8c, 0xa9, 0xc3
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
      0x19,
      0xfc,
      0xe5,
      0x69,
      0xbb,
      0xa2,
      0xcf,
      0xde,
      0xed,
      0xe3,
      0x94,
      0xc2,
      0x5f,
      0x70,
      0x31,
      0x92
    ] => Some((
      2435,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe7, 0xdf, 0x44, 0x58, 0xf0, 0x63, 0x3a, 0x4e, 0xa4, 0xa0, 0xe9, 0xd5, 0x8d, 0x2c, 0xbd, 0xef, 0x33, 0x0d,
            0xff, 0x04, 0x86, 0xac, 0x79, 0x26, 0xd8, 0x81, 0x96, 0xf4, 0xf2, 0xdc, 0x2f, 0x9b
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
      0x22,
      0x93,
      0xa4,
      0xa2,
      0xea,
      0x90,
      0x01,
      0x32,
      0x3e,
      0xce,
      0x52,
      0xf0,
      0xeb,
      0xeb,
      0x57,
      0x42
    ] => Some((
      2436,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9e, 0x4b, 0x0a, 0x07, 0x80, 0x98, 0x45, 0x9a, 0xe4, 0x56, 0x76, 0xab, 0xb4, 0x6d, 0x07, 0x53, 0x6a, 0xcf,
            0x7c, 0xc5, 0x67, 0x0f, 0x2b, 0x88, 0x8c, 0x08, 0x76, 0x49, 0x6d, 0x9f, 0x4a, 0x3d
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
      0xe7,
      0x3b,
      0x1d,
      0x61,
      0xb9,
      0x3b,
      0xfb,
      0xec,
      0x82,
      0xf6,
      0x04,
      0x71,
      0xc7,
      0x48,
      0x23,
      0xb7
    ] => Some((
      2437,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6d, 0x95, 0xb8, 0x76, 0x9e, 0xd7, 0x9f, 0xa6, 0x8c, 0x98, 0x05, 0x8c, 0x18, 0x5b, 0x70, 0xc6, 0x04, 0xa9,
            0xeb, 0x05, 0xdf, 0x24, 0xc9, 0x18, 0x10, 0x7a, 0xcf, 0xd5, 0x01, 0x84, 0x65, 0x64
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
      0x06,
      0xa7,
      0xae,
      0x33,
      0x4c,
      0xcc,
      0xf7,
      0x9c,
      0x43,
      0xe1,
      0xc6,
      0xd2,
      0x8d,
      0x8a,
      0x9d,
      0xc8
    ] => Some((
      2438,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x83, 0x4b, 0xba, 0xb6, 0xf0, 0x08, 0x3d, 0x1e, 0xc5, 0x6c, 0x9b, 0xae, 0x8b, 0xb5, 0x59, 0x92, 0xe2, 0xf9,
            0xa2, 0xbd, 0x66, 0x69, 0x56, 0x12, 0xbc, 0x4b, 0x8c, 0xc0, 0xe2, 0xb1, 0x82, 0xce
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
      0x1f,
      0x26,
      0xae,
      0x60,
      0xf2,
      0x95,
      0x27,
      0xd4,
      0xce,
      0xf1,
      0x74,
      0xc3,
      0x0d,
      0x63,
      0x93,
      0x04
    ] => Some((
      2439,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe5, 0x3e, 0xb4, 0x21, 0x71, 0x56, 0x7d, 0xcd, 0x0f, 0x38, 0xe4, 0x79, 0x93, 0x4e, 0xfb, 0x7a, 0x11, 0xb6,
            0x47, 0x3d, 0x55, 0x3d, 0x24, 0x18, 0x7d, 0x99, 0x3f, 0x71, 0x42, 0xa1, 0x27, 0x25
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
      0xd3,
      0xea,
      0xbb,
      0xc4,
      0x8c,
      0xee,
      0x7a,
      0xce,
      0xf7,
      0x51,
      0x93,
      0x2c,
      0xc1,
      0x73,
      0x1f,
      0xf4
    ] => Some((
      2440,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0d, 0x9c, 0x99, 0x98, 0xd0, 0x48, 0x4e, 0x5c, 0x4f, 0x25, 0xd1, 0x62, 0x58, 0xd0, 0xe9, 0x91, 0x01, 0xb7,
            0xdc, 0xe7, 0x26, 0xfb, 0x3c, 0x6f, 0x94, 0x39, 0x87, 0x70, 0x14, 0x86, 0x5a, 0x08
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
      0x43,
      0xd0,
      0x79,
      0x35,
      0x27,
      0xe4,
      0x15,
      0x3a,
      0x2b,
      0xa1,
      0x70,
      0x79,
      0x24,
      0xd5,
      0x6a,
      0x5e
    ] => Some((
      2441,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3b, 0x68, 0xd7, 0x31, 0xaf, 0x29, 0x60, 0xbc, 0x27, 0x4f, 0x23, 0x49, 0x78, 0xc4, 0x22, 0xe5, 0x4c, 0xbf,
            0x37, 0x0a, 0x18, 0x9e, 0xeb, 0x73, 0xe1, 0xe3, 0xe0, 0x83, 0x39, 0x59, 0x80, 0x68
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
      0x62,
      0x7c,
      0x8e,
      0xd4,
      0x91,
      0x8d,
      0x5d,
      0xe8,
      0x0d,
      0xf5,
      0x03,
      0x13,
      0xa5,
      0x7e,
      0x85,
      0xa5
    ] => Some((
      2442,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2b, 0x78, 0xc1, 0xad, 0x7a, 0x96, 0x48, 0xaf, 0xdd, 0xaf, 0x8b, 0x84, 0x09, 0xca, 0x3d, 0x49, 0xbb, 0x2c,
            0x68, 0x2a, 0x47, 0x5d, 0xa4, 0xae, 0xa2, 0x54, 0x5d, 0x08, 0x8f, 0x2e, 0x35, 0x99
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
      0x63,
      0xeb,
      0xd8,
      0xac,
      0x88,
      0x3d,
      0xa5,
      0x7d,
      0xd1,
      0x92,
      0x5c,
      0xc2,
      0x21,
      0xe0,
      0xff,
      0xb5
    ] => Some((
      2443,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf1, 0xb2, 0xfc, 0x95, 0xdc, 0x98, 0x1c, 0x39, 0x12, 0x1b, 0xf7, 0xbd, 0x2c, 0xa5, 0xea, 0x7a, 0x02, 0x0c,
            0xfe, 0x07, 0xb8, 0x63, 0x01, 0xeb, 0xf5, 0xdd, 0x5f, 0xc3, 0xe7, 0x04, 0x62, 0x12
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
      0xe3,
      0xba,
      0x47,
      0xfe,
      0x76,
      0x32,
      0x4f,
      0xae,
      0x71,
      0x9e,
      0x1c,
      0x23,
      0x05,
      0xdc,
      0xd0,
      0x8f
    ] => Some((
      2444,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x51, 0xe3, 0x89, 0xee, 0xe1, 0xad, 0xb6, 0xa0, 0x5f, 0xad, 0x51, 0x8d, 0x09, 0x3b, 0xea, 0xc7, 0x74, 0x9b,
            0xde, 0x53, 0x5a, 0x13, 0xf0, 0xc0, 0x6b, 0xd6, 0xa6, 0x80, 0x3a, 0x03, 0x80, 0xe7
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
      0x15,
      0x6c,
      0xea,
      0x06,
      0x01,
      0x1e,
      0x76,
      0x18,
      0x19,
      0x79,
      0x94,
      0x8d,
      0x74,
      0x91,
      0x0d,
      0xcd
    ] => Some((
      2445,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3c, 0x4f, 0x6f, 0x33, 0x7a, 0xa1, 0x62, 0xa2, 0xb5, 0xdc, 0x9a, 0xd9, 0x38, 0xff, 0xc0, 0x24, 0x2f, 0xf7,
            0x80, 0x36, 0x22, 0x6c, 0x01, 0x82, 0xea, 0xdf, 0x31, 0xf0, 0x33, 0x5a, 0x15, 0x19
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
      0x23,
      0x5f,
      0xa3,
      0x90,
      0x54,
      0xcd,
      0x5e,
      0x7e,
      0xa3,
      0xf7,
      0x58,
      0x98,
      0x99,
      0x39,
      0x30
    ] => Some((
      2446,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x09, 0x27, 0xf2, 0xba, 0xfd, 0xf4, 0xc0, 0x3a, 0xd9, 0xdc, 0x13, 0x23, 0x1c, 0x3c, 0xed, 0xb4, 0x2c, 0x9e,
            0xaa, 0xad, 0x21, 0x6a, 0xfd, 0xb7, 0xef, 0x7c, 0x79, 0xa7, 0x23, 0xda, 0x97, 0x49
          ]
        },
        argument_count: 3,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xff,
      0xbe,
      0x0d,
      0x3e,
      0xbe,
      0x43,
      0xc0,
      0xf2,
      0x6d,
      0xe8,
      0xf5,
      0xa7,
      0xf2,
      0xde,
      0x42,
      0x74
    ] => Some((
      2447,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x66, 0x18, 0x16, 0x24, 0xa9, 0x0e, 0xf1, 0xd0, 0xaf, 0x0c, 0x24, 0x3f, 0x24, 0xe0, 0xca, 0xd3, 0x54, 0x2a,
            0x7a, 0xc2, 0xf3, 0x24, 0x4f, 0xae, 0xa8, 0x9a, 0x8d, 0x4d, 0xdf, 0x01, 0x19, 0x77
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
      0x62,
      0x1f,
      0x4a,
      0xfe,
      0x5a,
      0x69,
      0x52,
      0xa0,
      0xaf,
      0x99,
      0x5b,
      0x53,
      0xc3,
      0x7b,
      0xa0
    ] => Some((
      2448,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa0, 0x5d, 0xdd, 0xb3, 0x06, 0xdf, 0x3b, 0x15, 0xb3, 0x44, 0xd8, 0x02, 0x5e, 0xd9, 0xd2, 0xe2, 0xac, 0xd8,
            0x4e, 0x58, 0x33, 0x81, 0x6f, 0x78, 0x00, 0x81, 0x98, 0x0c, 0x03, 0x78, 0xa9, 0xae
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
      0x74,
      0x47,
      0xcb,
      0x6f,
      0x50,
      0x73,
      0x86,
      0x18,
      0xf9,
      0xf1,
      0x68,
      0x4a,
      0x38,
      0xa4,
      0xd2,
      0xf4
    ] => Some((
      2449,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x73, 0xe8, 0x13, 0x62, 0x5c, 0x71, 0x2f, 0x3b, 0x35, 0xbf, 0x4a, 0x78, 0x08, 0x67, 0x7b, 0x58, 0x75, 0xfe,
            0x86, 0x7a, 0x1c, 0x06, 0x6b, 0x77, 0x53, 0x59, 0xa2, 0x83, 0xfc, 0xf9, 0xac, 0xc8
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
      0x10,
      0xe1,
      0x06,
      0xbc,
      0x92,
      0x96,
      0x05,
      0xf5,
      0x0e,
      0x8a,
      0xdd,
      0x2f,
      0xef,
      0x07,
      0x79
    ] => Some((
      2450,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xec, 0x16, 0x7e, 0xcc, 0x5a, 0xb0, 0x59, 0xa5, 0x6f, 0xb9, 0xb3, 0x3b, 0x97, 0x13, 0x6e, 0x27, 0xb1, 0x51,
            0x70, 0x8d, 0xa3, 0xbe, 0x58, 0x6d, 0xb0, 0x1b, 0x57, 0xda, 0x91, 0xd2, 0x47, 0x50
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
      0x52,
      0xeb,
      0x3f,
      0xbe,
      0x41,
      0x5f,
      0x8a,
      0x0b,
      0xd7,
      0x2d,
      0xb3,
      0x69,
      0x7f,
      0xbc,
      0x10
    ] => Some((
      2451,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd1, 0x68, 0x2d, 0x73, 0xf5, 0x26, 0x1c, 0xbc, 0x53, 0x34, 0xbd, 0x46, 0x01, 0xed, 0xbf, 0x0f, 0x48, 0xad,
            0xfc, 0x1d, 0x6b, 0x74, 0x95, 0xb3, 0x28, 0x8a, 0x89, 0x3c, 0xa1, 0x61, 0x25, 0xda
          ]
        },
        argument_count: 3,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xb5,
      0xa3,
      0xe6,
      0xb8,
      0xd9,
      0x5d,
      0x55,
      0x1a,
      0x9b,
      0x4f,
      0xe4,
      0x41,
      0x3f,
      0xb0,
      0x49,
      0x12
    ] => Some((
      2452,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x52, 0x1c, 0x68, 0x98, 0x49, 0x49, 0xe0, 0x0d, 0xa9, 0x7c, 0x98, 0xe7, 0x95, 0x6e, 0xa8, 0xc3, 0x05, 0xb8,
            0x0d, 0x05, 0xf3, 0x6a, 0x87, 0x28, 0x61, 0x3e, 0x0b, 0xcb, 0x13, 0xad, 0xe5, 0x90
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
      0xd9,
      0xd1,
      0xd6,
      0x91,
      0xcd,
      0x36,
      0x8d,
      0xd3,
      0xd1,
      0xd2,
      0x10,
      0x57,
      0xc8,
      0xbc,
      0xad
    ] => Some((
      2453,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc7, 0x02, 0xc5, 0xab, 0xdc, 0x90, 0x20, 0x25, 0x1c, 0xdf, 0x5a, 0xa3, 0xda, 0xc7, 0x5d, 0x76, 0x6d, 0xa3,
            0x28, 0x0d, 0x1d, 0x5e, 0x54, 0xc3, 0x66, 0x51, 0x37, 0x9c, 0xcc, 0x6f, 0x6a, 0x2c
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
      0x3a,
      0xab,
      0xbb,
      0x9c,
      0xcc,
      0x26,
      0xf7,
      0x15,
      0x2a,
      0x70,
      0x3c,
      0x93,
      0x52,
      0x51,
      0x12,
      0x58
    ] => Some((
      2454,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x91, 0xbc, 0x37, 0xa9, 0x15, 0x0c, 0xbb, 0x67, 0x79, 0xf2, 0x55, 0x8e, 0x27, 0x3a, 0xe1, 0xb2, 0x1e, 0x0e,
            0x54, 0x28, 0x2e, 0x5c, 0xc9, 0x29, 0xf4, 0x2a, 0x61, 0xe6, 0x2d, 0xbb, 0xac, 0x58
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
      0xe0,
      0x31,
      0x24,
      0xd9,
      0xb8,
      0xfe,
      0x21,
      0xa9,
      0x85,
      0xb4,
      0xb8,
      0xfb,
      0x3e,
      0xce,
      0x77,
      0x8e
    ] => Some((
      2455,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc7, 0x52, 0x85, 0xf6, 0x2a, 0x40, 0x3e, 0xf0, 0x6c, 0x20, 0x5b, 0x34, 0xa8, 0x41, 0xf0, 0x37, 0xf1, 0x03,
            0xe6, 0xd0, 0xb7, 0x5a, 0x6a, 0x4d, 0x01, 0x55, 0x5f, 0xb7, 0xe4, 0x4f, 0xaf, 0x4b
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
      0x4b,
      0xdc,
      0x00,
      0xe2,
      0x62,
      0xb3,
      0x1a,
      0xf7,
      0xa4,
      0xc0,
      0x6f,
      0x92,
      0xb5,
      0xf4,
      0x89,
      0xa0
    ] => Some((
      2456,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x77, 0x87, 0xd8, 0x86, 0x6c, 0xe2, 0x98, 0xb4, 0x17, 0x9c, 0x5d, 0xf3, 0x41, 0xf4, 0xdf, 0x4a, 0xbc, 0x28,
            0x9b, 0xe0, 0xca, 0x78, 0x8f, 0x65, 0xd7, 0x59, 0x95, 0x45, 0x76, 0xde, 0x05, 0xe7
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
      0xb0,
      0xf9,
      0x19,
      0x2a,
      0xa8,
      0x53,
      0xae,
      0x13,
      0x48,
      0x30,
      0x75,
      0x62,
      0x08,
      0x6e,
      0x94,
      0xd8
    ] => Some((
      2457,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x60, 0xc0, 0x3b, 0xf4, 0x4c, 0x92, 0x5f, 0x50, 0x98, 0x33, 0x3a, 0x10, 0x3b, 0x10, 0x56, 0xff, 0x45, 0x55,
            0x37, 0x4b, 0x23, 0x1f, 0x8a, 0xbe, 0x40, 0x89, 0xc6, 0x0f, 0xd1, 0x59, 0x0e, 0x87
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
      0xbf,
      0x8c,
      0x95,
      0x5c,
      0xa4,
      0xaf,
      0x4a,
      0x68,
      0xa8,
      0x31,
      0x1a,
      0x65,
      0xdd,
      0xdd,
      0xbb,
      0x92
    ] => Some((
      2458,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe5, 0x7f, 0xc4, 0x4f, 0xaa, 0xe1, 0xb2, 0x6f, 0x04, 0x17, 0x7d, 0x87, 0x0e, 0xb4, 0xdf, 0x3c, 0x56, 0xe7,
            0x77, 0x6a, 0x07, 0x0e, 0x03, 0x4d, 0xa2, 0xbf, 0x87, 0xcd, 0x10, 0xed, 0xc7, 0x43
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
      0x21,
      0xca,
      0x91,
      0x65,
      0xbb,
      0xe3,
      0x61,
      0xb6,
      0x94,
      0x71,
      0x9a,
      0xd8,
      0x37,
      0xa8,
      0xe7,
      0x4b
    ] => Some((
      2459,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x05, 0x77, 0x0d, 0x60, 0x68, 0x19, 0xd4, 0xe1, 0x06, 0x84, 0x29, 0xc5, 0x9e, 0x63, 0xf4, 0x7a, 0x72, 0xf4,
            0x51, 0xd0, 0x8d, 0xaa, 0x6a, 0xcf, 0x7d, 0x7e, 0x34, 0x28, 0x35, 0xa2, 0xc8, 0x33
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
      0x0e,
      0xd2,
      0xfc,
      0x2e,
      0x9f,
      0x55,
      0x49,
      0x7c,
      0xbc,
      0x6c,
      0x32,
      0x64,
      0xc7,
      0xcf,
      0x73,
      0x94
    ] => Some((
      2460,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3f, 0xec, 0x3b, 0x1d, 0x16, 0x61, 0x59, 0xe7, 0xc0, 0x36, 0xdc, 0x60, 0xc9, 0x1a, 0xd9, 0xfe, 0xa7, 0x27,
            0xfe, 0x8a, 0xb7, 0x3c, 0x19, 0xe1, 0x89, 0x1e, 0x66, 0x4b, 0xa8, 0x89, 0x78, 0x68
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
      0xdd,
      0x09,
      0xf6,
      0xdb,
      0x27,
      0x1c,
      0x98,
      0x07,
      0xa3,
      0x8e,
      0xc8,
      0x4b,
      0x3b,
      0x45,
      0x51
    ] => Some((
      2461,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x10, 0x4b, 0xcf, 0xb0, 0xbd, 0x60, 0xcf, 0xc0, 0x51, 0x38, 0x6e, 0x58, 0xe7, 0xe7, 0x1d, 0xcc, 0x03, 0x0e,
            0xc1, 0x12, 0x07, 0x59, 0x77, 0xe2, 0x25, 0x9d, 0x3d, 0x1b, 0xc0, 0xf0, 0xdc, 0x83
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
      0xc8,
      0xea,
      0x0f,
      0xa5,
      0xb7,
      0x5c,
      0x16,
      0xee,
      0xb4,
      0x75,
      0x8a,
      0xf5,
      0x69,
      0xbc,
      0x79,
      0x47
    ] => Some((
      2462,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdf, 0xcf, 0x60, 0x57, 0x09, 0x48, 0x6d, 0x45, 0x3e, 0x16, 0x47, 0x5a, 0x27, 0x92, 0x87, 0x3d, 0x9c, 0x84,
            0xbe, 0xf4, 0x96, 0x32, 0x35, 0x54, 0xe7, 0xdc, 0x2a, 0x27, 0x52, 0x44, 0x88, 0xec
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
      0x7d,
      0xb7,
      0xc6,
      0xd9,
      0xa3,
      0x88,
      0x48,
      0x14,
      0xf3,
      0xe5,
      0xb0,
      0x1b,
      0x53,
      0x60,
      0x5f,
      0x8e
    ] => Some((
      2463,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6c, 0x75, 0x79, 0x40, 0x1d, 0xd4, 0xa7, 0xdf, 0xee, 0x3f, 0xe7, 0xc8, 0x4c, 0x4d, 0x6e, 0xf4, 0xc9, 0x98,
            0x72, 0xd5, 0x03, 0x40, 0x87, 0x15, 0xe6, 0x13, 0x59, 0xda, 0x81, 0xe1, 0x68, 0x8d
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
    2432 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkModuleInterface::clear_extend_array_data_02ee569aa0(
        receiver as *mut crate::native::component::gui::AtkModuleInterface,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2433 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkModuleInterface::clear_focus_9192008e06(
        receiver as *mut crate::native::component::gui::AtkModuleInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2434 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkModuleInterface::clear_number_array_data_490b68ac53(
        receiver as *mut crate::native::component::gui::AtkModuleInterface,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2435 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkModuleInterface::clear_string_array_data_19fce569bb(
        receiver as *mut crate::native::component::gui::AtkModuleInterface,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2436 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkModuleInterface::close_addon_2293a4a2ea(
        receiver as *mut crate::native::component::gui::AtkModuleInterface,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2437 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkModuleInterface::dtor_e73b1d61b9(
        receiver as *mut crate::native::component::gui::AtkModuleInterface,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2438 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkModuleInterface::focus_addon_06a7ae334c(
        receiver as *mut crate::native::component::gui::AtkModuleInterface,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check_bool(args, 1)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2439 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkModuleInterface::get_extend_array_data_1f26ae60f2(
        receiver as *mut crate::native::component::gui::AtkModuleInterface,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2440 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkModuleInterface::get_number_array_data_d3eabbc48c(
        receiver as *mut crate::native::component::gui::AtkModuleInterface,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2441 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkModuleInterface::get_soft_keyboard_device_interface_43d0793527(
        receiver as *mut crate::native::component::gui::AtkModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2442 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkModuleInterface::get_string_array_data_627c8ed491(
        receiver as *mut crate::native::component::gui::AtkModuleInterface,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2443 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkModuleInterface::is_addon_ready_63ebd8ac88(
        receiver as *mut crate::native::component::gui::AtkModuleInterface,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2444 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkModuleInterface::is_cursor_visible_e3ba47fe76(
        receiver as *mut crate::native::component::gui::AtkModuleInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2445 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkModuleInterface::is_ui_ready_156cea0601(
        receiver as *mut crate::native::component::gui::AtkModuleInterface,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2446 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkModuleInterface::refresh_addon_dd235fa390(
        receiver as *mut crate::native::component::gui::AtkModuleInterface,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 11, 8)?) as *mut crate::native::component::gui::AtkValue
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2447 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkModuleInterface::reset_number_array_data_subscribers_ffbe0d3ebe(
        receiver as *mut crate::native::component::gui::AtkModuleInterface,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2448 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkModuleInterface::reset_string_array_data_subscribers_c5621f4afe(
        receiver as *mut crate::native::component::gui::AtkModuleInterface,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2449 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkModuleInterface::set_addon_visibility_7447cb6f50(
        receiver as *mut crate::native::component::gui::AtkModuleInterface,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check_bool(args, 1)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2450 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkModuleInterface::set_ui_visibility_e810e106bc(
        receiver as *mut crate::native::component::gui::AtkModuleInterface,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2451 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::check_collision_at_coords_6d52eb3fbe(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context,
        (check(args, 0, 4, 16)?) as i16,
        (check(args, 1, 4, 16)?) as i16,
        (check_bool(args, 2)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2452 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::clear_events_b5a3e6b8d9(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2453 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::ctor_c3d9d1d691(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2454 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::destroy_3aabbb9ccc(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2455 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::disable_timeline_e03124d9b8(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2456 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::dispatch_event_4bdc00e262(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::atk_event_dispatcher_members::Event
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2457 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::enable_timeline_b0f9192aa8(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2458 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_clipping_mask_node_bf8c955ca4(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2459 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_collision_node_21ca9165bb(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2460 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_component_button_0ed2fc2e9f(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2461 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_component_check_box_56dd09f6db(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2462 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_component_drag_drop_c8ea0fa5b7(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2463 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkResNode::get_as_atk_component_dropdown_list_7db7c6d9a3(
        receiver as *mut crate::native::component::gui::AtkResNode,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
