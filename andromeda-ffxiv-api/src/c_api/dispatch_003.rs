use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xa1,
      0x10,
      0x0c,
      0x17,
      0x8e,
      0xd7,
      0xee,
      0xe1,
      0x1f,
      0x53,
      0x7d,
      0x4a,
      0xcd,
      0xcc,
      0x17,
      0x25
    ] => Some((
      96,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc9, 0xe9, 0xed, 0x78, 0x92, 0x8a, 0xa8, 0xe0, 0x8e, 0x62, 0xaf, 0x31, 0xb6, 0x0a, 0xd7, 0xe3, 0x3e, 0x95,
            0x5b, 0xde, 0x5e, 0x9d, 0x9c, 0x84, 0xdd, 0x43, 0x32, 0xf5, 0x28, 0x1b, 0x9a, 0x4e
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
      0xdc,
      0x9c,
      0xf5,
      0x68,
      0x56,
      0x1c,
      0x9c,
      0x84,
      0xd7,
      0xb6,
      0x65,
      0x26,
      0xb7,
      0x78,
      0x31,
      0x7b
    ] => Some((
      97,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1a, 0xdd, 0xd5, 0x68, 0x0b, 0xae, 0xf8, 0x6e, 0xb4, 0xfe, 0x52, 0xf5, 0xbc, 0x75, 0xf8, 0x2c, 0x8d, 0x73,
            0xad, 0x2c, 0x61, 0x8f, 0xf0, 0x28, 0x7b, 0x03, 0xd9, 0xa1, 0xf7, 0x38, 0x00, 0x77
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
      0x2d,
      0x7e,
      0x88,
      0x1c,
      0x3f,
      0x02,
      0xbb,
      0x85,
      0x22,
      0x8a,
      0x64,
      0x25,
      0xda,
      0x07,
      0xc7,
      0x33
    ] => Some((
      98,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xeb, 0x73, 0x0e, 0x42, 0x76, 0xe7, 0x5f, 0xdc, 0x2e, 0xb5, 0x9d, 0xb0, 0x2c, 0x63, 0xe5, 0xbc, 0xfc, 0x6b,
            0x55, 0xde, 0x39, 0xc1, 0xd5, 0x67, 0x5d, 0xe7, 0x1f, 0x61, 0x4f, 0x42, 0x5d, 0x33
          ]
        },
        argument_count: 7,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x16,
      0x89,
      0xb2,
      0x3e,
      0x61,
      0x3c,
      0xb0,
      0xf0,
      0xc4,
      0x57,
      0x93,
      0xe2,
      0x08,
      0xe8,
      0x4a,
      0x77
    ] => Some((
      99,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xad, 0xf3, 0x9b, 0x6a, 0x10, 0x0a, 0x27, 0x0b, 0xfc, 0x09, 0xf8, 0xd1, 0xbf, 0xf1, 0x99, 0x8a, 0xcb, 0x11,
            0x3c, 0x53, 0x24, 0xb2, 0x66, 0x22, 0xff, 0xd1, 0x6b, 0xa6, 0xf4, 0xc0, 0x6a, 0x7e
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
      0x68,
      0x02,
      0xdc,
      0x9b,
      0xe2,
      0xcf,
      0xd4,
      0xf8,
      0x65,
      0xf3,
      0x60,
      0xb4,
      0x88,
      0x0e,
      0x87,
      0x20
    ] => Some((
      100,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1d, 0xb4, 0x99, 0xcb, 0x6b, 0xdd, 0x8f, 0xdc, 0x5d, 0x41, 0x0c, 0x03, 0xe6, 0xdf, 0xc4, 0xf8, 0x1f, 0x41,
            0x80, 0xe9, 0x4f, 0xd7, 0x70, 0x75, 0x2d, 0x8d, 0x2d, 0x18, 0x31, 0xe8, 0x78, 0x99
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
      0xc6,
      0xd9,
      0x57,
      0x13,
      0x95,
      0x7e,
      0xd9,
      0x12,
      0x30,
      0x7e,
      0xf6,
      0x7a,
      0xc2,
      0xf2,
      0xc3,
      0xd8
    ] => Some((
      101,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9f, 0x6d, 0x22, 0x3e, 0xed, 0xe7, 0x93, 0xa3, 0xda, 0x17, 0xa6, 0xba, 0x1d, 0x5d, 0xd7, 0x64, 0x3a, 0x9b,
            0x39, 0x9e, 0x72, 0xee, 0xb9, 0xdc, 0xfe, 0x85, 0x33, 0xa6, 0x73, 0xf0, 0xab, 0xb4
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
      0x11,
      0x05,
      0x07,
      0xf5,
      0x70,
      0x7d,
      0x2b,
      0x23,
      0xdd,
      0x1a,
      0xb5,
      0xc9,
      0x73,
      0x77,
      0x5d,
      0x11
    ] => Some((
      102,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf1, 0xc4, 0xdc, 0xc2, 0x00, 0x30, 0x2d, 0x11, 0x1c, 0x43, 0x04, 0x91, 0x16, 0xbe, 0x29, 0xcc, 0xa8, 0x81,
            0x60, 0x9a, 0x9e, 0x6b, 0xa7, 0x25, 0xed, 0x4f, 0xbb, 0xc4, 0x36, 0xb8, 0xf3, 0xd2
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
      0x58,
      0x8f,
      0xce,
      0xe0,
      0x5e,
      0x9e,
      0x0e,
      0x28,
      0xb9,
      0x96,
      0x2f,
      0xa6,
      0x5d,
      0x11,
      0xb0,
      0x1d
    ] => Some((
      103,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x07, 0x86, 0x1c, 0xba, 0xe3, 0xfd, 0x0c, 0x87, 0x66, 0xb8, 0x58, 0x27, 0x6a, 0xbd, 0xb0, 0x8b, 0x60, 0x5c,
            0xd3, 0x85, 0x5d, 0x6f, 0xc8, 0xeb, 0x9d, 0x88, 0x9d, 0xb4, 0xab, 0x09, 0xb0, 0xd3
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
      0xe9,
      0xbb,
      0x2d,
      0x2c,
      0x6f,
      0x1d,
      0xc5,
      0x7b,
      0x0b,
      0x79,
      0x56,
      0x83,
      0x23,
      0x25,
      0xd5,
      0xb3
    ] => Some((
      104,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x99, 0xe8, 0xb4, 0xbe, 0xac, 0x0c, 0x8d, 0x16, 0x5d, 0x7b, 0x8d, 0x6b, 0x5b, 0x25, 0xa7, 0x72, 0x4b, 0xc6,
            0xe6, 0xa1, 0x88, 0x68, 0x49, 0x3a, 0x1a, 0xa7, 0xb0, 0xca, 0x9d, 0x7d, 0x87, 0x29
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
      0x49,
      0x21,
      0x72,
      0x92,
      0x17,
      0x86,
      0x7a,
      0x18,
      0x2a,
      0xbc,
      0xdd,
      0x2f,
      0xfb,
      0x0c,
      0xd5,
      0x8b
    ] => Some((
      105,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xba, 0x35, 0xb1, 0x92, 0xc9, 0x0e, 0xd7, 0x18, 0x23, 0xf6, 0x94, 0x9d, 0x0e, 0x5a, 0xdf, 0x08, 0xb5, 0x84,
            0x22, 0x93, 0x18, 0xab, 0xf2, 0x40, 0xc7, 0xfc, 0xc8, 0x75, 0x60, 0xe8, 0x16, 0xc4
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
      0x14,
      0x5e,
      0x46,
      0x12,
      0xc0,
      0xb1,
      0xc0,
      0x38,
      0x9e,
      0x39,
      0x2f,
      0x30,
      0x85,
      0x85,
      0xaf,
      0x8e
    ] => Some((
      106,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8d, 0x43, 0x47, 0xe4, 0x61, 0x6b, 0x75, 0x51, 0x01, 0x96, 0xfe, 0x20, 0x16, 0x97, 0xbe, 0xef, 0x9f, 0x35,
            0x13, 0x44, 0xad, 0x1b, 0x67, 0xc6, 0xfb, 0xca, 0xec, 0x2d, 0x7a, 0xfd, 0x73, 0x42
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
      0xc5,
      0x5c,
      0xdb,
      0x79,
      0xd3,
      0xf0,
      0x83,
      0x78,
      0x84,
      0x33,
      0x47,
      0xb2,
      0x3e,
      0x0c,
      0x5d,
      0xb8
    ] => Some((
      107,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcb, 0x12, 0x13, 0x46, 0x00, 0x4b, 0xe8, 0x47, 0x36, 0x69, 0xca, 0x99, 0x81, 0x6a, 0x75, 0xf1, 0x71, 0xc6,
            0x00, 0xd2, 0xbc, 0x43, 0x30, 0x55, 0xbe, 0x13, 0x42, 0x64, 0xa3, 0x50, 0x91, 0x5e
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
      0x3d,
      0xa7,
      0xc0,
      0xe1,
      0x42,
      0xf6,
      0x35,
      0x32,
      0x10,
      0x54,
      0xfa,
      0xa8,
      0x86,
      0x12,
      0x4c,
      0x49
    ] => Some((
      108,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x79, 0xd8, 0xc1, 0x36, 0x25, 0x11, 0xbc, 0x40, 0x97, 0xa9, 0xf7, 0x4c, 0xb1, 0x03, 0x2b, 0x80, 0x3b, 0x1d,
            0x51, 0x29, 0x6c, 0xc0, 0x6e, 0x04, 0xad, 0xa4, 0x63, 0xe5, 0x4e, 0x93, 0x06, 0x73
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
      0x22,
      0xe2,
      0xdb,
      0xe7,
      0xbb,
      0xdf,
      0x51,
      0xcd,
      0xd5,
      0x33,
      0xbc,
      0x0e,
      0x1a,
      0xcf,
      0xd5,
      0xd8
    ] => Some((
      109,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbb, 0x98, 0xbc, 0x4f, 0x7e, 0x50, 0xbe, 0x88, 0x48, 0xf5, 0xbb, 0xc6, 0xaa, 0x6e, 0x48, 0x31, 0x1d, 0xd7,
            0x1e, 0x84, 0xa1, 0xa8, 0x06, 0x5b, 0x6b, 0x68, 0xa7, 0x3c, 0x58, 0x34, 0xf0, 0x32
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
      0xca,
      0x31,
      0xcb,
      0xa9,
      0xbf,
      0x14,
      0x02,
      0xa2,
      0x94,
      0x9a,
      0xf2,
      0x2e,
      0x4d,
      0x23,
      0x45,
      0xaa
    ] => Some((
      110,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4e, 0x3d, 0xf4, 0xc3, 0x3a, 0x11, 0x52, 0x3c, 0x1e, 0x3c, 0x1c, 0x82, 0x29, 0x36, 0x80, 0x61, 0xd4, 0x63,
            0xc3, 0xab, 0x27, 0x04, 0x7d, 0xf2, 0x2e, 0x08, 0x71, 0x8f, 0xf0, 0x6d, 0x10, 0x8f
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
      0xe2,
      0x7c,
      0x03,
      0x62,
      0x15,
      0x3c,
      0xbb,
      0xab,
      0xf3,
      0x0a,
      0x52,
      0x5a,
      0x4f,
      0x8e,
      0x89,
      0xce
    ] => Some((
      111,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbb, 0xd8, 0xea, 0x62, 0x54, 0xe5, 0x9a, 0x05, 0x73, 0x3e, 0xe7, 0x5b, 0xb8, 0x83, 0xdf, 0x99, 0x64, 0x05,
            0x50, 0xaf, 0x19, 0x6a, 0xf9, 0xa5, 0x28, 0x58, 0xdc, 0xde, 0xde, 0x02, 0xd0, 0x8c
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
      0x26,
      0x1a,
      0x94,
      0xd3,
      0xfb,
      0x35,
      0x79,
      0x7c,
      0x17,
      0x3b,
      0x17,
      0x58,
      0xfc,
      0x11,
      0x78,
      0x91
    ] => Some((
      112,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0e, 0x5a, 0x1e, 0x9a, 0xcb, 0x26, 0x6d, 0x76, 0x0a, 0x94, 0xc9, 0xa7, 0x5e, 0x75, 0xcb, 0x21, 0x50, 0x00,
            0x33, 0x6f, 0xff, 0xab, 0x29, 0xc6, 0x1a, 0x79, 0x71, 0xbb, 0x32, 0xe0, 0x47, 0x7a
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
      0x9e,
      0xf9,
      0xcb,
      0xaf,
      0x62,
      0xc3,
      0x1d,
      0x0d,
      0x72,
      0xb2,
      0x48,
      0x95,
      0xac,
      0x3b,
      0x23,
      0x3c
    ] => Some((
      113,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1e, 0x85, 0x4c, 0xf5, 0x1c, 0xb8, 0x9f, 0xc1, 0x46, 0xee, 0x4c, 0x84, 0xd9, 0x65, 0xc3, 0xdc, 0xfc, 0xf6,
            0xbd, 0x5e, 0x70, 0x97, 0x8e, 0xf3, 0x7f, 0xc8, 0xe0, 0x90, 0xa9, 0xaf, 0xed, 0x20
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
      0xef,
      0x7c,
      0x36,
      0xaf,
      0xdd,
      0xde,
      0xc2,
      0x62,
      0xe3,
      0x2b,
      0xf5,
      0x47,
      0x64,
      0x71,
      0x54
    ] => Some((
      114,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x27, 0xce, 0x3a, 0x61, 0x45, 0x0c, 0x18, 0x56, 0x73, 0xb7, 0x49, 0xf3, 0x87, 0x15, 0xb0, 0x15, 0x31, 0x07,
            0x1f, 0x7d, 0x95, 0x23, 0xad, 0x84, 0x26, 0xee, 0x0a, 0x88, 0x14, 0x04, 0x3c, 0x6a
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
      0xfe,
      0x68,
      0xae,
      0x20,
      0x2a,
      0x01,
      0x19,
      0x0f,
      0xf0,
      0x80,
      0x3e,
      0xb8,
      0x04,
      0x29,
      0x10,
      0x28
    ] => Some((
      115,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9a, 0xf9, 0x2d, 0xb4, 0x45, 0x52, 0x0d, 0x8d, 0x2f, 0xc4, 0x91, 0x3d, 0x80, 0xfa, 0x3d, 0x79, 0x6f, 0x21,
            0xfb, 0x9c, 0xe6, 0xe1, 0x5a, 0x30, 0xd1, 0xc9, 0x1b, 0x8d, 0x3d, 0xd1, 0x25, 0x59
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
      0xcc,
      0xd9,
      0x12,
      0xcd,
      0xe0,
      0xd0,
      0xfb,
      0x75,
      0xe9,
      0x52,
      0x92,
      0xd8,
      0x3b,
      0x06,
      0x45,
      0x0d
    ] => Some((
      116,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5c, 0x44, 0xc6, 0x89, 0x52, 0x5d, 0x4d, 0x73, 0xdf, 0x8b, 0x34, 0x35, 0x10, 0x7d, 0xdf, 0xbf, 0xa7, 0xce,
            0x8a, 0x8e, 0xf0, 0x31, 0x69, 0x2a, 0x38, 0x60, 0x82, 0x74, 0x09, 0x50, 0xbb, 0x23
          ]
        },
        argument_count: 1,
        result_kind: 9,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xaa,
      0x7e,
      0x63,
      0x90,
      0x09,
      0x8f,
      0x1f,
      0x76,
      0x95,
      0x01,
      0x9b,
      0x6b,
      0xb0,
      0xde,
      0xff,
      0xae
    ] => Some((
      117,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfa, 0x2f, 0xed, 0xea, 0xa8, 0x38, 0x35, 0x9b, 0x80, 0x67, 0xfd, 0x07, 0xed, 0xaf, 0x4f, 0x38, 0xfa, 0xe9,
            0xd1, 0x64, 0xbe, 0x6f, 0xd7, 0x8f, 0xf9, 0x6f, 0xac, 0xfc, 0xfc, 0x8b, 0x60, 0xce
          ]
        },
        argument_count: 1,
        result_kind: 3,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x5d,
      0x54,
      0x7e,
      0xd8,
      0xf7,
      0x6b,
      0xe3,
      0xa6,
      0x4b,
      0x77,
      0xe9,
      0x04,
      0x38,
      0xbe,
      0x05,
      0xfc
    ] => Some((
      118,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xaa, 0x3f, 0x58, 0x8d, 0xd4, 0x1f, 0xd8, 0xb4, 0x6f, 0x24, 0x2d, 0x95, 0xcd, 0x3e, 0x05, 0x1f, 0x38, 0x53,
            0xdb, 0xbc, 0xe5, 0x44, 0x97, 0xce, 0x2d, 0x4f, 0xfc, 0xf0, 0x33, 0x3c, 0xa2, 0xcb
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
      0x71,
      0x0a,
      0x00,
      0x27,
      0x37,
      0xb7,
      0x72,
      0x3a,
      0x0b,
      0xd8,
      0x1c,
      0xe1,
      0x9d,
      0xbf,
      0x49,
      0x07
    ] => Some((
      119,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x22, 0x12, 0xcc, 0x03, 0xd4, 0x41, 0xbe, 0x23, 0x63, 0xa5, 0xde, 0x54, 0x6f, 0x55, 0x8c, 0x73, 0x6a, 0x6a,
            0xdb, 0x6f, 0x98, 0x81, 0x58, 0x08, 0x6e, 0x76, 0xb5, 0x5b, 0x11, 0x9e, 0x57, 0x47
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
      0xe8,
      0x64,
      0xc6,
      0xad,
      0xe8,
      0xd1,
      0xc6,
      0x63,
      0x8b,
      0xf4,
      0xf8,
      0x52,
      0x46,
      0x85,
      0x3c,
      0x53
    ] => Some((
      120,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x75, 0xc9, 0x15, 0x31, 0xc4, 0xe2, 0x31, 0xb9, 0xb1, 0xf7, 0xa7, 0xe8, 0x8a, 0x52, 0x71, 0xbb, 0x98, 0x2d,
            0x75, 0x93, 0x26, 0xdc, 0x67, 0x35, 0xc3, 0x59, 0x4a, 0xb7, 0x35, 0xde, 0x33, 0x93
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
      0xe3,
      0xf0,
      0x72,
      0xe3,
      0x9d,
      0xf9,
      0xe1,
      0x4c,
      0xa7,
      0x02,
      0xa0,
      0x60,
      0xab,
      0xc4,
      0x54,
      0x4f
    ] => Some((
      121,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x60, 0x44, 0xb0, 0x1a, 0x67, 0x07, 0x0c, 0xa3, 0xe2, 0xac, 0x7e, 0x56, 0xc9, 0xaf, 0xf1, 0x17, 0x46, 0x0c,
            0xaa, 0x21, 0x35, 0x74, 0x84, 0x26, 0xe0, 0xec, 0xdc, 0x0d, 0x64, 0x5a, 0x60, 0x06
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
      0xcf,
      0x74,
      0xd9,
      0xb5,
      0x55,
      0xfc,
      0x35,
      0x8a,
      0x84,
      0x21,
      0x6e,
      0x96,
      0xcc,
      0xac,
      0xe7,
      0x54
    ] => Some((
      122,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x36, 0xe3, 0xef, 0x4d, 0x12, 0x3f, 0x67, 0x9d, 0xfa, 0x8e, 0xcc, 0x8f, 0x84, 0xde, 0x46, 0x16, 0xc5, 0xda,
            0x5e, 0x57, 0x30, 0x07, 0x74, 0x26, 0xee, 0x50, 0xc3, 0xd5, 0x86, 0xfa, 0x30, 0x54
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
      0xc2,
      0x2c,
      0x60,
      0xe2,
      0xf1,
      0x38,
      0x56,
      0xfc,
      0x85,
      0x71,
      0xa2,
      0xca,
      0xf4,
      0x0a,
      0x0a
    ] => Some((
      123,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x10, 0xf8, 0xff, 0xbd, 0x36, 0x61, 0x3a, 0x10, 0x68, 0xf2, 0x36, 0x0c, 0x62, 0x69, 0xee, 0x85, 0x2f, 0xf4,
            0x5d, 0x9b, 0x0a, 0x65, 0x84, 0x0c, 0x4e, 0x56, 0xb8, 0x26, 0x89, 0x93, 0x0b, 0x34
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
      0x84,
      0x0d,
      0x00,
      0xbd,
      0xe4,
      0xbe,
      0x4f,
      0xf5,
      0x37,
      0xe2,
      0xda,
      0xda,
      0xb7,
      0x27,
      0x90,
      0x00
    ] => Some((
      124,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3a, 0xce, 0xf6, 0xe2, 0xc6, 0xa5, 0x25, 0xe3, 0x17, 0xee, 0x24, 0x52, 0x2d, 0xbe, 0xfa, 0x06, 0xc0, 0xc8,
            0x83, 0x09, 0xdf, 0xff, 0x74, 0xe4, 0x09, 0x70, 0xaf, 0x4c, 0x97, 0xca, 0x2e, 0xe5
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
      0xa2,
      0x4b,
      0x19,
      0x84,
      0x10,
      0x4c,
      0xee,
      0xe6,
      0x8a,
      0x91,
      0x23,
      0x9b,
      0x22,
      0x51,
      0xcc,
      0x75
    ] => Some((
      125,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0c, 0xcb, 0xcd, 0xad, 0x73, 0x2d, 0xbf, 0xe8, 0xf4, 0xd1, 0x94, 0x03, 0xca, 0xbe, 0x7f, 0x15, 0x12, 0x15,
            0x86, 0x6a, 0xfe, 0x4f, 0x33, 0x2d, 0x69, 0xf4, 0x46, 0x5f, 0x4d, 0x3f, 0x7e, 0x9c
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
      0xdc,
      0x87,
      0xad,
      0x0e,
      0xf7,
      0x0b,
      0x90,
      0xfc,
      0x86,
      0xe7,
      0xe3,
      0x24,
      0xa7,
      0xed,
      0xa7,
      0x04
    ] => Some((
      126,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd8, 0xa2, 0x31, 0xeb, 0x7d, 0x73, 0x27, 0x9f, 0xe9, 0x62, 0xe7, 0x0a, 0x05, 0xce, 0x65, 0x0b, 0xa6, 0xfc,
            0xbf, 0xc2, 0x20, 0x57, 0x56, 0xe7, 0xca, 0x25, 0xc1, 0xdc, 0xce, 0xf1, 0x85, 0x47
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
      0x92,
      0xbd,
      0x4c,
      0xb5,
      0xba,
      0x07,
      0x7d,
      0x01,
      0xfd,
      0x68,
      0x1d,
      0x38,
      0x6e,
      0xba,
      0xea,
      0x87
    ] => Some((
      127,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc9, 0xea, 0x89, 0xca, 0x95, 0xc8, 0x3b, 0x68, 0x81, 0x57, 0x95, 0x96, 0x3d, 0xaf, 0x02, 0x93, 0x81, 0x6d,
            0x96, 0x66, 0xb0, 0xb3, 0xa1, 0xc3, 0xf5, 0x25, 0xd9, 0x35, 0xb5, 0xe3, 0xe5, 0x8d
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
    96 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::TimelineContainer::set_lips_override_timeline_a1100c178e(
        receiver as *mut crate::native::client::game::character::TimelineContainer,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    97 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::TransformationContainer::set_transformation_dc9cf56856(
        receiver as *mut crate::native::client::game::character::TransformationContainer,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check_bool(args, 1)?) as u8,
        (check_bool(args, 2)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    98 => {
      if args.len() != 7 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::VfxContainer::load_character_sound_2d7e881c3f(
        receiver as *mut crate::native::client::game::character::VfxContainer,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 11, 8)?) as isize,
        (check(args, 3, 7, 64)?) as u64,
        (check(args, 4, 6, 32)?) as i32,
        (check(args, 5, 6, 32)?) as i32,
        (check(args, 6, 7, 64)?) as u64
      )
      .map(|result| value(11, result as u64))
      .map_err(status)
    }
    99 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface::get_max_slot_count_1689b23e61(receiver as *mut crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface, context).map(|result| value(5, result as u64)).map_err(status)
    }
    100 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface::get_slot_6802dc9be2(receiver as *mut crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface, context, (check(args, 0, 1, 8)?) as u8).map(|result| value(VALUE_ADDRESS, result as u64)).map_err(status)
    }
    101 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface::get_valid_slot_count_c6d9571395(receiver as *mut crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface, context).map(|result| value(5, result as u64)).map_err(status)
    }
    102 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface::is_slot_valid_110507f570(receiver as *mut crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface, context, (check(args, 0, 1, 8)?) as u8).map(|result| result as u64).map_err(status).and_then(bool_result)
    }
    103 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface::update_valid_slot_count_588fcee05e(receiver as *mut crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface, context).map(|result| value(5, result as u64)).map_err(status)
    }
    104 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::ChocoboTaxiManager::instance_e9bb2d2c6f(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    105 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::ColliderProvider::instance_4921729217(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    106 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::Conditions::has_permission_145e4612c0(
        receiver as *mut crate::native::client::game::Conditions,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    107 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::Conditions::instance_c55cdb79d3(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    108 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ContentInventoryManager::has_item_id_3da7c0e142(
        receiver as *mut crate::native::client::game::ContentInventoryManager,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    109 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::ContentInventoryManager::instance_22e2dbe7bb(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    110 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ContentInventoryProvider::dtor_ca31cba9bf(
        receiver as *mut crate::native::client::game::ContentInventoryProvider,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    111 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ContentInventoryProvider::has_item_id_e27c036215(
        receiver as *mut crate::native::client::game::ContentInventoryProvider,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    112 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ContentInventoryProvider::is_valid_territory_type_261a94d3fb(
        receiver as *mut crate::native::client::game::ContentInventoryProvider,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    113 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ContentInventoryProvider::setup_9ef9cbaf62(
        receiver as *mut crate::native::client::game::ContentInventoryProvider,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    114 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ContentInventoryProvider::update_6aef7c36af(
        receiver as *mut crate::native::client::game::ContentInventoryProvider,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    115 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::ContentsReplayManager::instance_fe68ae202a(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    116 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::ActionTimelineSequencer::get_slot_speed_ccd912cde0(
        receiver as *mut crate::native::client::game::control::ActionTimelineSequencer,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    117 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::ActionTimelineSequencer::get_slot_timeline_aa7e639009(
        receiver as *mut crate::native::client::game::control::ActionTimelineSequencer,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    118 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::ActionTimelineSequencer::play_timeline_5d547ed8f7(
        receiver as *mut crate::native::client::game::control::ActionTimelineSequencer,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    119 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::ActionTimelineSequencer::set_slot_speed_710a002737(
        receiver as *mut crate::native::client::game::control::ActionTimelineSequencer,
        context,
        (check(args, 0, 5, 32)?) as u32,
        f32::from_bits((check(args, 1, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    120 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::ActionTimelineSequencer::set_slot_timeline_e864c6ade8(
        receiver as *mut crate::native::client::game::control::ActionTimelineSequencer,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    121 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::CameraManager::get_active_camera_e3f072e39d(
        receiver as *mut crate::native::client::game::control::CameraManager,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    122 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::Control::create_spectator_control_cf74d9b555(
        receiver as *mut crate::native::client::game::control::Control,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    123 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::Control::free_spectator_control_14c22c60e2(
        receiver as *mut crate::native::client::game::control::Control,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    124 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::control::Control::get_local_player_840d00bde4(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    125 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::control::Control::instance_a24b198410(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    126 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::EmoteController::get_pose_kind_dc87ad0ef7(
        receiver as *mut crate::native::client::game::control::EmoteController,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    127 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::EmoteController::is_emoting_92bd4cb5ba(
        receiver as *mut crate::native::client::game::control::EmoteController,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
