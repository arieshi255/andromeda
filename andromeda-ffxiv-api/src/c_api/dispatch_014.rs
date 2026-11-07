use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x08,
      0xfb,
      0x63,
      0x6e,
      0xc1,
      0xdb,
      0xbc,
      0xf3,
      0x65,
      0xd1,
      0xfa,
      0x35,
      0x17,
      0xaa,
      0xb7,
      0x30
    ] => Some((
      448,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe6, 0x24, 0xbb, 0xdf, 0x2e, 0xdd, 0x0a, 0x4c, 0x0f, 0xba, 0x62, 0x0b, 0xc8, 0xf1, 0x72, 0xf7, 0x16, 0xc9,
            0x35, 0x9d, 0xe6, 0x15, 0xfd, 0x0a, 0xcc, 0x34, 0x8a, 0xe4, 0x38, 0xa0, 0x0e, 0x9d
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
      0xca,
      0x58,
      0x45,
      0x98,
      0x82,
      0x74,
      0xa3,
      0xb4,
      0x9c,
      0x36,
      0xc2,
      0xf9,
      0xed,
      0x38,
      0x2e,
      0xa3
    ] => Some((
      449,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7a, 0x85, 0x93, 0x20, 0x0b, 0x30, 0xe3, 0xca, 0x88, 0xed, 0xa0, 0xa5, 0xae, 0x98, 0x47, 0x3f, 0xb9, 0x13,
            0x2c, 0x2c, 0xfd, 0xaa, 0x95, 0xfd, 0xe0, 0x5d, 0x30, 0xcf, 0x73, 0x6a, 0xc2, 0xa8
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
    [
      0x9f,
      0xb6,
      0xa9,
      0x3e,
      0x08,
      0xd1,
      0xd9,
      0xe8,
      0x43,
      0xba,
      0xbd,
      0x14,
      0xa8,
      0x9f,
      0xc7,
      0xe3
    ] => Some((
      450,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x17, 0x1a, 0xc2, 0xfc, 0x3c, 0x9a, 0x80, 0x44, 0xb9, 0x27, 0x50, 0x9e, 0x19, 0xdc, 0x9a, 0xc4, 0x3e, 0x3d,
            0xa2, 0x44, 0x4c, 0x35, 0xfa, 0x2b, 0x9e, 0x9c, 0x4e, 0xf4, 0x12, 0x45, 0xb7, 0x52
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
      0xee,
      0xa6,
      0x47,
      0x59,
      0x6b,
      0x8b,
      0x6d,
      0x20,
      0x41,
      0x9d,
      0x82,
      0x59,
      0xc8,
      0x15,
      0x63,
      0xbc
    ] => Some((
      451,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe8, 0x17, 0x6a, 0x32, 0xc8, 0xd1, 0xe0, 0xd7, 0x95, 0xb0, 0xb4, 0x34, 0xcd, 0x56, 0x7f, 0x93, 0x7c, 0x79,
            0xf8, 0x70, 0x00, 0x31, 0xff, 0xf6, 0x2d, 0x6a, 0x9e, 0x73, 0xe8, 0xe2, 0xe3, 0x87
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
      0xbf,
      0xd2,
      0x1f,
      0xfe,
      0x61,
      0x34,
      0x95,
      0x58,
      0x9b,
      0x0e,
      0xa5,
      0xf8,
      0x9c,
      0x31,
      0x1b,
      0x5d
    ] => Some((
      452,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb6, 0x1d, 0xfe, 0xa4, 0x19, 0x38, 0x67, 0xb5, 0x78, 0xe5, 0xb7, 0x3b, 0x6f, 0xa9, 0xf6, 0x80, 0x94, 0x32,
            0x24, 0x3b, 0x58, 0xa5, 0xf6, 0x24, 0x7e, 0xd7, 0x41, 0xbe, 0xa9, 0x6d, 0x67, 0xc2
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
      0x4c,
      0x85,
      0x28,
      0x14,
      0x31,
      0xfe,
      0xdf,
      0x9a,
      0x9b,
      0xaa,
      0x91,
      0x96,
      0x2c,
      0x7f,
      0x03,
      0xc5
    ] => Some((
      453,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc7, 0x88, 0x7b, 0xb3, 0xb0, 0xab, 0x5a, 0x86, 0x6b, 0xd0, 0xa7, 0x70, 0x35, 0x6f, 0x58, 0x82, 0x60, 0xfe,
            0x7d, 0x99, 0x41, 0xa3, 0x58, 0x8e, 0x21, 0xa7, 0x53, 0xb9, 0xca, 0x6e, 0x6d, 0x89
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
      0xdf,
      0xa7,
      0xe4,
      0x18,
      0x9a,
      0xd5,
      0x58,
      0x1d,
      0x6f,
      0x03,
      0x2e,
      0xac,
      0x02,
      0xe8,
      0xdd,
      0x0d
    ] => Some((
      454,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x11, 0x03, 0x03, 0x56, 0xb1, 0xb5, 0x69, 0x83, 0x92, 0x0a, 0x9d, 0x67, 0x14, 0xd2, 0x35, 0x99, 0x51, 0x09,
            0x40, 0x1b, 0x94, 0xf8, 0x65, 0x5a, 0xfb, 0x1f, 0xff, 0x84, 0x28, 0x84, 0x9b, 0x64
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
      0x14,
      0xa3,
      0x62,
      0xf3,
      0x16,
      0xb3,
      0x9a,
      0x07,
      0x47,
      0xbc,
      0x1f,
      0xf7,
      0x5e,
      0x6c,
      0xd8,
      0x13
    ] => Some((
      455,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2e, 0x93, 0x85, 0xc0, 0xa3, 0xd3, 0x8d, 0x01, 0x00, 0xe5, 0xf0, 0x8a, 0xa1, 0xe5, 0xe7, 0x11, 0xe9, 0x0d,
            0x6a, 0x89, 0x1a, 0x93, 0x66, 0x21, 0xa9, 0x47, 0xbc, 0x6d, 0x18, 0x79, 0x7d, 0xcb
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
      0x51,
      0xc4,
      0xbd,
      0x0b,
      0x75,
      0xc2,
      0x63,
      0x39,
      0x40,
      0xe1,
      0x95,
      0x01,
      0x00,
      0xc6,
      0x5a,
      0x57
    ] => Some((
      456,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x29, 0x81, 0xf2, 0xc4, 0x83, 0x6f, 0xb4, 0x3d, 0xb0, 0x14, 0x44, 0x34, 0x0e, 0x0c, 0xd4, 0xd2, 0x8c, 0xbe,
            0x06, 0xbe, 0xec, 0x62, 0x36, 0xee, 0x73, 0x3a, 0x47, 0xc4, 0x80, 0xd8, 0x6b, 0xe0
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
      0xd5,
      0x51,
      0x40,
      0x46,
      0xf7,
      0x23,
      0x61,
      0x99,
      0xd1,
      0x8b,
      0x6e,
      0x99,
      0x69,
      0x5d,
      0xee,
      0xf0
    ] => Some((
      457,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcf, 0xd1, 0x04, 0x39, 0x0a, 0x8b, 0x3a, 0x31, 0x73, 0x96, 0x58, 0x20, 0x00, 0xa4, 0x6f, 0x32, 0xb7, 0x0c,
            0xaf, 0x5a, 0x74, 0x59, 0x3e, 0x6e, 0x0c, 0x09, 0x31, 0xef, 0x22, 0xfe, 0x8c, 0xc8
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
      0x22,
      0x3e,
      0x27,
      0xe7,
      0xb8,
      0x86,
      0xfa,
      0x25,
      0x15,
      0x29,
      0x4d,
      0xcb,
      0x6c,
      0x2a,
      0xff,
      0xd0
    ] => Some((
      458,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x68, 0x97, 0x97, 0x8d, 0x21, 0x42, 0x81, 0xe1, 0xba, 0x82, 0x99, 0x1f, 0x71, 0x81, 0x05, 0xf2, 0x5c, 0x59,
            0x84, 0xfa, 0xa1, 0xd8, 0x06, 0x95, 0xa1, 0x36, 0x5e, 0x96, 0xbf, 0xcd, 0x3a, 0xaa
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
      0xbc,
      0x2a,
      0x15,
      0x1f,
      0xe1,
      0x16,
      0x16,
      0x0a,
      0x13,
      0x0f,
      0x38,
      0x55,
      0xf1,
      0x26,
      0xea
    ] => Some((
      459,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2b, 0xd6, 0xe9, 0x9c, 0x26, 0x1b, 0x92, 0x21, 0x35, 0x66, 0xd8, 0xa0, 0x9c, 0xc7, 0x06, 0x35, 0xa8, 0xeb,
            0x00, 0x49, 0xd2, 0xd7, 0xf8, 0x4b, 0x9f, 0x20, 0x30, 0x96, 0x99, 0xfe, 0x29, 0x57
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
      0x79,
      0xab,
      0xc3,
      0x6a,
      0x14,
      0x57,
      0x0a,
      0x4b,
      0xe7,
      0x9c,
      0xb3,
      0xd1,
      0x98,
      0x42,
      0x33
    ] => Some((
      460,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0c, 0xc0, 0x2e, 0xe7, 0x36, 0x3e, 0xcd, 0xc0, 0xe3, 0x82, 0xae, 0xda, 0x0d, 0xd3, 0x42, 0xf3, 0x67, 0x99,
            0x03, 0xa7, 0xcd, 0x49, 0x68, 0xff, 0x20, 0x59, 0x80, 0x87, 0xe6, 0xf6, 0x61, 0xbd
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
      0xa7,
      0xe1,
      0x3b,
      0x8e,
      0x29,
      0xa7,
      0x66,
      0x81,
      0xde,
      0xc0,
      0x35,
      0xeb,
      0x85,
      0x65,
      0xf9,
      0x66
    ] => Some((
      461,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x81, 0x61, 0xf7, 0xc8, 0x44, 0xa7, 0x3a, 0x04, 0xee, 0xe9, 0x69, 0xc3, 0x24, 0x58, 0x26, 0x72, 0x7e, 0x0a,
            0x43, 0xbc, 0x96, 0xe8, 0xa0, 0x98, 0x31, 0xf3, 0xd6, 0x1a, 0x54, 0x8e, 0xcb, 0x78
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
      0x87,
      0xf7,
      0x40,
      0xaa,
      0xb8,
      0xcb,
      0x66,
      0xcf,
      0xf4,
      0x31,
      0x62,
      0x03,
      0xa4,
      0xbb,
      0xaa,
      0xfc
    ] => Some((
      462,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x29, 0xb2, 0x66, 0x8a, 0xbe, 0x6b, 0x56, 0xb0, 0x82, 0xc3, 0x95, 0x9d, 0xd5, 0x1c, 0xdf, 0x62, 0x09, 0xb8,
            0x0d, 0xa6, 0x11, 0x9c, 0x12, 0xf2, 0x2a, 0x08, 0x50, 0xb0, 0x8f, 0x83, 0x47, 0x45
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
      0x5a,
      0xe9,
      0xe9,
      0xba,
      0xa3,
      0xce,
      0xff,
      0x02,
      0x42,
      0xca,
      0xf3,
      0xa1,
      0x50,
      0x53,
      0x46,
      0x28
    ] => Some((
      463,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd2, 0xb1, 0x9b, 0x68, 0xd6, 0xc3, 0x8b, 0x41, 0xc9, 0xb3, 0x5e, 0x85, 0x2d, 0x6d, 0x7e, 0x4d, 0x73, 0x52,
            0xc4, 0x97, 0xec, 0x95, 0x45, 0x46, 0x9b, 0x9a, 0x2f, 0x93, 0xb5, 0x63, 0xa4, 0x52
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
      0x81,
      0x91,
      0xfe,
      0x7f,
      0x7f,
      0xd1,
      0x8c,
      0xdc,
      0xa9,
      0x63,
      0xc6,
      0xdc,
      0xfc,
      0x00,
      0xeb,
      0xb1
    ] => Some((
      464,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xad, 0xe3, 0x75, 0xc4, 0x6d, 0xf3, 0x63, 0x5f, 0xe5, 0xf7, 0x06, 0xb9, 0x70, 0x23, 0xfd, 0x7b, 0xe7, 0x82,
            0x25, 0xc4, 0x89, 0xa7, 0x83, 0x94, 0x51, 0xe2, 0xa6, 0x4b, 0x27, 0xde, 0x7f, 0x46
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
      0x76,
      0x42,
      0xc6,
      0xce,
      0x54,
      0x8b,
      0xd0,
      0x60,
      0x33,
      0x33,
      0x84,
      0x37,
      0x60,
      0xbf,
      0x6c,
      0x0b
    ] => Some((
      465,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0c, 0xec, 0xe5, 0x02, 0xbb, 0x51, 0xfe, 0x4f, 0x96, 0xcb, 0x95, 0x4b, 0xa6, 0x10, 0x19, 0x68, 0xf5, 0xfa,
            0xcf, 0xc7, 0xf6, 0x66, 0x4c, 0x3c, 0xb6, 0x7e, 0x50, 0xac, 0x14, 0xd5, 0xaf, 0xf5
          ]
        },
        argument_count: 0,
        result_kind: 9,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xe9,
      0x21,
      0x5b,
      0x32,
      0x73,
      0xbe,
      0xb8,
      0x83,
      0xa8,
      0x3a,
      0xc9,
      0xbd,
      0xcd,
      0x74,
      0xc8,
      0xfe
    ] => Some((
      466,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc7, 0xde, 0x02, 0x9e, 0xc9, 0x13, 0x5f, 0x5d, 0xad, 0xe2, 0x37, 0xba, 0xd9, 0x7f, 0xcc, 0xbc, 0x5c, 0x94,
            0x2f, 0x57, 0x67, 0xaa, 0x3f, 0x2f, 0xa3, 0x9d, 0x6c, 0x1d, 0x0f, 0xd7, 0x9c, 0x0e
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
      0xdb,
      0x5a,
      0x25,
      0xc6,
      0x31,
      0x65,
      0x13,
      0x32,
      0x64,
      0x8a,
      0xa2,
      0x75,
      0x34,
      0x01,
      0xd2
    ] => Some((
      467,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa2, 0x03, 0xe3, 0x47, 0x33, 0xd9, 0x91, 0xbc, 0x24, 0x84, 0xaa, 0x50, 0x27, 0xb6, 0xe6, 0x93, 0x2c, 0x7d,
            0x21, 0x8b, 0x33, 0xe9, 0xf8, 0xe6, 0xa4, 0xb1, 0x50, 0x6d, 0xb6, 0xe0, 0x52, 0x22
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
      0xd7,
      0xda,
      0x04,
      0xb3,
      0x03,
      0x92,
      0x99,
      0x3f,
      0x97,
      0x15,
      0xe8,
      0xd1,
      0xd4,
      0x4c,
      0x38,
      0xc0
    ] => Some((
      468,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x16, 0xc8, 0x7b, 0xe5, 0x61, 0x41, 0x54, 0x85, 0xb9, 0x92, 0xbb, 0x6a, 0x4b, 0x3d, 0xc5, 0x87, 0x2c, 0x15,
            0x68, 0x5d, 0x4b, 0x80, 0x64, 0xf6, 0xcb, 0x42, 0x88, 0xad, 0xc1, 0x95, 0xb0, 0x8b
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
      0x7a,
      0xdd,
      0xb1,
      0x6d,
      0x03,
      0x1a,
      0x72,
      0x52,
      0x64,
      0xf4,
      0x13,
      0xb5,
      0x4e,
      0x52,
      0x3c,
      0x73
    ] => Some((
      469,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa2, 0xe0, 0xe2, 0x57, 0x17, 0x67, 0x74, 0xf6, 0xc8, 0x48, 0xc5, 0xcd, 0xdb, 0x15, 0xef, 0x4c, 0x1e, 0x6a,
            0x52, 0xb4, 0x88, 0x27, 0xed, 0x34, 0x61, 0xa5, 0x84, 0xbe, 0xec, 0xad, 0x5f, 0xa0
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
      0x79,
      0xd5,
      0x4d,
      0xf5,
      0x36,
      0xdc,
      0x58,
      0xf5,
      0xeb,
      0xf5,
      0x6d,
      0x6c,
      0xf0,
      0x28,
      0xbd
    ] => Some((
      470,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe1, 0x53, 0x0f, 0xa1, 0x4e, 0x52, 0xda, 0x01, 0x16, 0x95, 0x69, 0xac, 0x50, 0xd1, 0x9f, 0x83, 0x9f, 0xc0,
            0xed, 0xf5, 0x61, 0xe8, 0x3b, 0xe8, 0x17, 0x1b, 0x68, 0x09, 0xc5, 0xd8, 0xa1, 0x3f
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
      0x96,
      0xd7,
      0x8e,
      0x30,
      0xc5,
      0x14,
      0xa1,
      0x66,
      0x0b,
      0xb6,
      0x76,
      0xe7,
      0x80,
      0x8a,
      0xbe,
      0xe5
    ] => Some((
      471,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x28, 0xdc, 0x7c, 0xf9, 0x84, 0xb3, 0x5f, 0x8d, 0x83, 0xc2, 0x9a, 0xe0, 0x3f, 0xa6, 0x06, 0xb0, 0x3d, 0x2a,
            0x78, 0x87, 0xd0, 0xfc, 0x22, 0x2d, 0xa7, 0x8f, 0x5e, 0x4b, 0xfc, 0x83, 0xbe, 0x78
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
      0xa4,
      0x3c,
      0x28,
      0x59,
      0x0b,
      0xc6,
      0xc0,
      0x1a,
      0xdb,
      0x6c,
      0x82,
      0xc5,
      0x61,
      0x9d,
      0xc1,
      0xdf
    ] => Some((
      472,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x36, 0xc9, 0x3d, 0x5d, 0x6f, 0x6f, 0x39, 0xbc, 0x5f, 0x05, 0xe9, 0x86, 0x89, 0x96, 0x9c, 0xb6, 0x46, 0x76,
            0x3d, 0x00, 0x44, 0x93, 0xe4, 0x1a, 0x9b, 0xbf, 0x47, 0xed, 0x68, 0xde, 0xb2, 0x42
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
      0x45,
      0xd4,
      0xd5,
      0xdf,
      0x0a,
      0xfb,
      0xfa,
      0xf1,
      0x5c,
      0xcd,
      0x8e,
      0x7d,
      0x13,
      0x55,
      0x84,
      0x4e
    ] => Some((
      473,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb8, 0x6a, 0xb3, 0xaf, 0x70, 0x5e, 0x1d, 0xf9, 0x14, 0x44, 0x3f, 0xa7, 0x0f, 0x30, 0x7e, 0xb3, 0x47, 0xeb,
            0x5e, 0xda, 0x73, 0xc3, 0x15, 0x26, 0x2e, 0xfa, 0x40, 0x9a, 0x56, 0xb4, 0x56, 0x58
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
      0xce,
      0xc4,
      0xb9,
      0x96,
      0xdc,
      0xb4,
      0x44,
      0xdd,
      0x9e,
      0x37,
      0x4f,
      0x7a,
      0x24,
      0x8e,
      0x0b,
      0xe7
    ] => Some((
      474,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6a, 0x84, 0xf6, 0xa5, 0x4b, 0xc8, 0x4d, 0x73, 0xbf, 0x03, 0xf5, 0xd8, 0x96, 0x25, 0x09, 0x04, 0x11, 0x25,
            0x2c, 0x37, 0x79, 0x5b, 0x43, 0x84, 0x8b, 0x3c, 0x0c, 0x3a, 0xdf, 0x7d, 0x02, 0x25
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
      0x4c,
      0xb4,
      0xb3,
      0xa5,
      0x4f,
      0x94,
      0x23,
      0x05,
      0x7f,
      0x4f,
      0x4e,
      0x7d,
      0x3f,
      0x08,
      0xde,
      0x30
    ] => Some((
      475,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x86, 0xcf, 0x4e, 0x62, 0x1d, 0xb9, 0x8c, 0xfc, 0xe9, 0x40, 0x1a, 0x33, 0xdd, 0x44, 0x9f, 0xc7, 0x73, 0xa4,
            0x25, 0x3b, 0xc3, 0x55, 0x66, 0xef, 0x2c, 0xe0, 0xc4, 0x94, 0x60, 0x9c, 0x09, 0x5e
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
      0x60,
      0x8e,
      0xfe,
      0xba,
      0x16,
      0xeb,
      0x41,
      0x3a,
      0x77,
      0x6c,
      0x2b,
      0xd2,
      0xc6,
      0xb3,
      0xb4,
      0x04
    ] => Some((
      476,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x49, 0x16, 0x8d, 0x70, 0x7c, 0x68, 0xa6, 0x19, 0x56, 0x3f, 0xa0, 0xe0, 0x82, 0x2b, 0x03, 0x48, 0xb8, 0x46,
            0xda, 0x92, 0xef, 0x0f, 0xf5, 0x52, 0xf3, 0xc9, 0xf9, 0x7e, 0x31, 0x5d, 0x61, 0xd9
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
      0xec,
      0xb8,
      0xde,
      0x7d,
      0xef,
      0x12,
      0xda,
      0x3f,
      0x98,
      0x93,
      0x5b,
      0xef,
      0xe8,
      0xf9,
      0xed,
      0x3e
    ] => Some((
      477,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2c, 0x8e, 0x8b, 0xf7, 0xbf, 0x18, 0xb6, 0x1f, 0xdc, 0x7b, 0xca, 0x90, 0x2c, 0x8d, 0x01, 0xda, 0x74, 0x5d,
            0x35, 0x31, 0x32, 0x06, 0xb8, 0xb5, 0xff, 0x4a, 0x14, 0xa6, 0xd4, 0xe7, 0x50, 0xa7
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
      0x86,
      0xd5,
      0xd9,
      0xd9,
      0xfe,
      0x1e,
      0xed,
      0x3b,
      0xd3,
      0x48,
      0x5e,
      0xa5,
      0x4e,
      0xf4,
      0x65,
      0xf2
    ] => Some((
      478,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x04, 0x3b, 0xb6, 0xf9, 0x04, 0x3e, 0x17, 0x2e, 0x50, 0xf8, 0x77, 0x17, 0x95, 0x5c, 0x2e, 0x09, 0x42, 0x84,
            0x71, 0x0b, 0x40, 0x66, 0x09, 0x82, 0xb4, 0x15, 0x48, 0x83, 0x4d, 0x52, 0x23, 0x12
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
      0x2f,
      0xfd,
      0xe3,
      0x39,
      0xcd,
      0x02,
      0xd9,
      0xbd,
      0xb2,
      0xf7,
      0xf3,
      0x24,
      0xce,
      0xe5,
      0xc2,
      0x1d
    ] => Some((
      479,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x22, 0xbf, 0x4d, 0x3d, 0x84, 0x8b, 0xf8, 0x8a, 0xd3, 0xbf, 0xed, 0xae, 0xe8, 0xbb, 0x98, 0x1f, 0xe3, 0x0d,
            0x4f, 0x3f, 0x68, 0x23, 0x1a, 0x0e, 0xd8, 0x2b, 0x38, 0xe2, 0x38, 0xcd, 0x73, 0x99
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
    448 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::ClientObjectManager::delete_object_by_index_08fb636ec1(
        receiver as *mut crate::native::client::game::object::ClientObjectManager,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    449 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::ClientObjectManager::get_index_by_object_ca58459882(
        receiver as *mut crate::native::client::game::object::ClientObjectManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::object::GameObject
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    450 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::ClientObjectManager::get_object_by_index_9fb6a93e08(
        receiver as *mut crate::native::client::game::object::ClientObjectManager,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    451 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::object::ClientObjectManager::instance_eea647596b(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    452 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::EventObject::get_event_handlers_bfd21ffe61(
        receiver as *mut crate::native::client::game::object::EventObject,
        context,
        (check(args, 0, 11, 8)?) as *mut *mut crate::native::client::game::event::EventHandler
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    453 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::EventObject::play_animation_4c85281431(
        receiver as *mut crate::native::client::game::object::EventObject,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 7, 64)?) as u64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    454 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::EventObject::set_shared_timeline_state_dfa7e4189a(
        receiver as *mut crate::native::client::game::object::EventObject,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check_bool(args, 1)?) as u8,
        (check(args, 2, 7, 64)?) as u64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    455 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::EventObject::update_timelines_by_bitmask_14a362f316(
        receiver as *mut crate::native::client::game::object::EventObject,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    456 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::object::EventObjectManager::instance_51c4bd0b75(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    457 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::disable_draw_d5514046f7(
        receiver as *mut crate::native::client::game::object::GameObject,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    458 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::dtor_223e27e7b8(
        receiver as *mut crate::native::client::game::object::GameObject,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    459 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::enable_draw_e2bc2a151f(
        receiver as *mut crate::native::client::game::object::GameObject,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    460 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::get_as_character_4e79abc36a(
        receiver as *mut crate::native::client::game::object::GameObject,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    461 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::get_center_position_a7e13b8e29(
        receiver as *mut crate::native::client::game::object::GameObject,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::math::Vector3
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    462 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::get_character_base_87f740aab8(
        receiver as *mut crate::native::client::game::object::GameObject,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    463 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::get_draw_object_5ae9e9baa3(
        receiver as *mut crate::native::client::game::object::GameObject,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    464 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::get_event_handlers_impl_8191fe7f7f(
        receiver as *mut crate::native::client::game::object::GameObject,
        context,
        (check(args, 0, 11, 8)?) as *mut *mut crate::native::client::game::event::EventHandler
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    465 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::get_height_7642c6ce54(
        receiver as *mut crate::native::client::game::object::GameObject,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    466 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::get_is_targetable_e9215b3273(
        receiver as *mut crate::native::client::game::object::GameObject,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    467 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::get_name_id_c1db5a25c6(
        receiver as *mut crate::native::client::game::object::GameObject,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    468 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::get_name_plate_color_type_d7da04b303(
        receiver as *mut crate::native::client::game::object::GameObject,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    469 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::get_name_plate_world_position_7addb16d03(
        receiver as *mut crate::native::client::game::object::GameObject,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::math::Vector3
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    470 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::get_obj_str_id_9179d54df5(
        receiver as *mut crate::native::client::game::object::GameObject,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    471 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::get_position_96d78e30c5(
        receiver as *mut crate::native::client::game::object::GameObject,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    472 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::get_radius_a43c28590b(
        receiver as *mut crate::native::client::game::object::GameObject,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    473 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::get_sex_45d4d5df0a(
        receiver as *mut crate::native::client::game::object::GameObject,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    474 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::intersects_ray_cec4b996dc(
        receiver as *mut crate::native::client::game::object::GameObject,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::Ray,
        (check(args, 1, 11, 8)?) as *mut crate::native::common::math::Vector3,
        (check(args, 2, 11, 8)?) as *mut u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    475 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::is_character_4cb4b3a54f(
        receiver as *mut crate::native::client::game::object::GameObject,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    476 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::is_dead_608efeba16(
        receiver as *mut crate::native::client::game::object::GameObject,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    477 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::is_not_mounted_ecb8de7def(
        receiver as *mut crate::native::client::game::object::GameObject,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    478 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::is_ready_to_draw_86d5d9d9fe(
        receiver as *mut crate::native::client::game::object::GameObject,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    479 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::GameObject::is_shared_group_loaded_2ffde339cd(
        receiver as *mut crate::native::client::game::object::GameObject,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
