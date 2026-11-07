use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x12,
      0xaf,
      0xee,
      0x58,
      0x1e,
      0x3a,
      0xab,
      0xc0,
      0xa7,
      0xc8,
      0x8d,
      0x21,
      0x88,
      0x36,
      0x7a,
      0xe9
    ] => Some((
      2336,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdd, 0xf2, 0x2c, 0x2a, 0x11, 0x29, 0xdf, 0x4a, 0x2c, 0x98, 0xa4, 0xc3, 0x9a, 0xb7, 0x61, 0xfb, 0xd1, 0x7a,
            0xeb, 0xe2, 0x17, 0xd8, 0x3f, 0xd5, 0x96, 0x15, 0x5b, 0xa6, 0xe1, 0x4d, 0x51, 0x96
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
      0xed,
      0x02,
      0xe5,
      0x17,
      0xdb,
      0xdd,
      0xfd,
      0x23,
      0x73,
      0x79,
      0xab,
      0x69,
      0xfb,
      0x8a,
      0x32,
      0x3d
    ] => Some((
      2337,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5f, 0x5a, 0xb9, 0xaa, 0xe9, 0x8b, 0x5e, 0xd9, 0xaa, 0xc6, 0x6a, 0xa4, 0xc3, 0xd4, 0x06, 0xc1, 0x24, 0xa6,
            0x50, 0xe2, 0x20, 0xc8, 0x3e, 0x02, 0xd4, 0xb5, 0xa8, 0x3f, 0x72, 0xa9, 0x08, 0xc5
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
      0x8b,
      0xc1,
      0xcc,
      0x12,
      0x6f,
      0xfa,
      0x12,
      0xa5,
      0x34,
      0xa1,
      0xcd,
      0xdc,
      0x45,
      0x6d,
      0x5c,
      0xef
    ] => Some((
      2338,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf4, 0x78, 0x67, 0xfc, 0xd4, 0x65, 0x50, 0x19, 0x0f, 0x06, 0x20, 0x0a, 0xff, 0x36, 0x7b, 0xb4, 0xb4, 0xeb,
            0x00, 0xb6, 0xf4, 0xd3, 0x3f, 0x96, 0xb9, 0xee, 0xbb, 0x5c, 0xb6, 0x22, 0xf1, 0x8d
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
      0xbc,
      0x5c,
      0xd2,
      0x09,
      0x91,
      0xe0,
      0x63,
      0x5e,
      0x64,
      0x47,
      0x0c,
      0x0d,
      0x72,
      0xbf,
      0x95,
      0x7c
    ] => Some((
      2339,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x18, 0xf1, 0x12, 0x4f, 0x73, 0xd7, 0xed, 0x1b, 0xf2, 0x4b, 0x3e, 0xff, 0x54, 0x51, 0x26, 0x80, 0xc9, 0x03,
            0xf7, 0x7e, 0xc3, 0x23, 0x96, 0x15, 0x98, 0x3b, 0x31, 0x5b, 0x9e, 0x8c, 0x6a, 0x0e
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
      0x0f,
      0x2f,
      0x1c,
      0xf6,
      0x5d,
      0x2a,
      0xf8,
      0xa2,
      0x9a,
      0x54,
      0x7f,
      0xb8,
      0xa6,
      0x98,
      0x77,
      0x15
    ] => Some((
      2340,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb2, 0x8a, 0x36, 0x49, 0x98, 0x8d, 0x88, 0xf0, 0x46, 0x90, 0x04, 0x65, 0x1a, 0x76, 0x07, 0xdd, 0x95, 0x6a,
            0xf3, 0xd6, 0xae, 0x8e, 0xfb, 0x03, 0xa1, 0xae, 0x04, 0x48, 0x99, 0x12, 0x29, 0x10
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
      0x27,
      0x27,
      0xdf,
      0x99,
      0xdf,
      0x1f,
      0xaf,
      0xc7,
      0xcc,
      0x57,
      0xf4,
      0x24,
      0x75,
      0x79,
      0xbb,
      0x43
    ] => Some((
      2341,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x09, 0xbf, 0x3d, 0x56, 0x58, 0xbf, 0xfb, 0xda, 0x76, 0x00, 0x0a, 0x7f, 0xda, 0x19, 0x78, 0xa2, 0xf5, 0x6e,
            0xe8, 0xda, 0x06, 0x30, 0xa2, 0x41, 0xfa, 0x42, 0xe1, 0x00, 0xb0, 0xc7, 0xcc, 0x6c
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
      0x12,
      0x84,
      0x0f,
      0x02,
      0x94,
      0x25,
      0x99,
      0xa3,
      0x72,
      0x2c,
      0xbc,
      0x19,
      0x06,
      0xf5,
      0x69,
      0x5a
    ] => Some((
      2342,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4d, 0x22, 0xa7, 0xa2, 0x6e, 0x95, 0x2b, 0x92, 0x9a, 0x9e, 0x41, 0x5e, 0x6d, 0x51, 0xdb, 0x56, 0x76, 0x8d,
            0xea, 0x58, 0xfd, 0xb9, 0xa6, 0xd1, 0xdd, 0x49, 0x81, 0x16, 0xfc, 0xea, 0xbf, 0x1a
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
      0xeb,
      0x29,
      0x31,
      0x1d,
      0x75,
      0x83,
      0x8f,
      0x57,
      0x6b,
      0xe0,
      0xc9,
      0x74,
      0xcc,
      0x7f,
      0xbf,
      0xa5
    ] => Some((
      2343,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb9, 0xf4, 0x6f, 0x08, 0x81, 0x38, 0xbb, 0x88, 0x5e, 0x3e, 0x47, 0xc0, 0x4a, 0x6e, 0x76, 0x4d, 0x54, 0x8a,
            0x04, 0xa2, 0x54, 0xaf, 0x25, 0x55, 0xbc, 0x58, 0x15, 0x7f, 0x91, 0xe9, 0xdf, 0x3b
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
      0x24,
      0xd2,
      0x57,
      0x28,
      0x00,
      0x9b,
      0x29,
      0x43,
      0xc1,
      0x11,
      0x40,
      0xac,
      0x3c,
      0x92,
      0x9a,
      0x92
    ] => Some((
      2344,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc4, 0xb4, 0xea, 0x9c, 0x85, 0xc3, 0xe8, 0x13, 0x7d, 0x47, 0x06, 0x9e, 0xed, 0x6e, 0xaf, 0xf4, 0x4e, 0xf9,
            0x6f, 0x53, 0x80, 0x29, 0xe1, 0x73, 0xd1, 0xce, 0x80, 0x10, 0x3e, 0x60, 0x92, 0xc9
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
      0xd4,
      0xd4,
      0x84,
      0x35,
      0x94,
      0x9c,
      0x93,
      0xef,
      0xba,
      0x35,
      0xe6,
      0x52,
      0xfa,
      0x4d,
      0xc5,
      0xf1
    ] => Some((
      2345,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6a, 0xdd, 0x6e, 0xcf, 0x3d, 0x1d, 0x13, 0xe6, 0x3d, 0x40, 0xd4, 0xfa, 0x3a, 0x29, 0xf5, 0x32, 0x60, 0xd8,
            0xe8, 0xfa, 0xe3, 0x44, 0xe4, 0x3c, 0xda, 0xf0, 0x8c, 0xa8, 0x51, 0xcd, 0xac, 0xd3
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
      0x68,
      0xe5,
      0x2f,
      0xb5,
      0x5b,
      0x60,
      0xde,
      0x06,
      0x3e,
      0xa6,
      0xb3,
      0x10,
      0x50,
      0xe5,
      0x3e,
      0x9b
    ] => Some((
      2346,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x98, 0x47, 0xd5, 0x75, 0x16, 0x02, 0x0a, 0xb6, 0x16, 0xbc, 0x2a, 0x2a, 0x29, 0x5d, 0x72, 0x12, 0xf3, 0xe9,
            0xe9, 0xdf, 0xa4, 0x38, 0xfb, 0xe2, 0xd1, 0x27, 0xf3, 0x8c, 0xd1, 0xca, 0x91, 0x67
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
      0x1d,
      0xcf,
      0x34,
      0xaf,
      0x01,
      0x31,
      0x45,
      0x5b,
      0xbc,
      0x30,
      0x5f,
      0x81,
      0xd4,
      0x8a,
      0xd5,
      0x38
    ] => Some((
      2347,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1e, 0x27, 0x30, 0xef, 0xc0, 0x7f, 0x01, 0xe0, 0xff, 0xb8, 0x9d, 0x57, 0xa0, 0x44, 0x46, 0x19, 0x5a, 0x41,
            0xea, 0x2a, 0xb5, 0x19, 0x55, 0x16, 0x31, 0xfb, 0xc8, 0x7d, 0x58, 0xb1, 0xd5, 0xfe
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
      0x0d,
      0xbd,
      0x6f,
      0xe1,
      0xb3,
      0x18,
      0x1b,
      0x2c,
      0x61,
      0x3d,
      0x23,
      0xff,
      0x06,
      0xfe,
      0xc9,
      0xcf
    ] => Some((
      2348,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x69, 0x2d, 0x7c, 0x01, 0xf4, 0x00, 0xeb, 0x86, 0x4c, 0x2a, 0x33, 0x21, 0x0e, 0x2d, 0xba, 0xea, 0x73, 0x2f,
            0xa5, 0xb1, 0x97, 0xef, 0xc5, 0xd2, 0x33, 0xf7, 0x83, 0x5d, 0xf0, 0x1a, 0xa1, 0x0b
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
      0xcc,
      0xdb,
      0x2d,
      0xdb,
      0x87,
      0xbe,
      0x4e,
      0xba,
      0x06,
      0xe8,
      0x30,
      0x74,
      0xef,
      0xe6,
      0x8c
    ] => Some((
      2349,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0f, 0x65, 0x8a, 0xba, 0xd0, 0xa1, 0x88, 0x8a, 0xe1, 0x3d, 0x0b, 0xaa, 0xd8, 0x40, 0xf1, 0xf9, 0xf3, 0xb1,
            0xf9, 0x77, 0x71, 0x39, 0x5c, 0x88, 0xfc, 0xbe, 0x62, 0x4d, 0x74, 0x17, 0xf1, 0xa4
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
      0x73,
      0x42,
      0x6a,
      0x08,
      0x6f,
      0x50,
      0xcd,
      0x83,
      0x19,
      0xa8,
      0xe5,
      0x72,
      0x1e,
      0x8d,
      0x62,
      0x42
    ] => Some((
      2350,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb1, 0x15, 0xe6, 0xf1, 0xc2, 0x65, 0x65, 0x96, 0x79, 0x81, 0x0a, 0x2e, 0xef, 0x40, 0x38, 0x72, 0xea, 0xe6,
            0x47, 0x14, 0x4c, 0xf2, 0x64, 0x3b, 0xe9, 0xf7, 0xc3, 0xf6, 0x4c, 0xf4, 0x6c, 0x39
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
      0x4f,
      0x8d,
      0xc9,
      0x05,
      0x36,
      0x60,
      0x99,
      0xba,
      0xcd,
      0xc7,
      0x12,
      0x22,
      0xa1,
      0x7a,
      0xab,
      0xf2
    ] => Some((
      2351,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xae, 0x79, 0x49, 0xf8, 0xfd, 0xb7, 0xfe, 0x38, 0x8d, 0x7c, 0x52, 0xa1, 0x16, 0x6f, 0x89, 0xa8, 0x94, 0x89,
            0xd2, 0x82, 0x10, 0x40, 0x94, 0x13, 0xe3, 0x9e, 0xf2, 0xa4, 0xa5, 0x7f, 0xa4, 0x2c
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
      0x9c,
      0x49,
      0x66,
      0xca,
      0xdd,
      0x36,
      0x89,
      0x25,
      0x41,
      0x24,
      0x11,
      0xf7,
      0x90,
      0xcd,
      0xc9,
      0xbe
    ] => Some((
      2352,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x06, 0x24, 0x84, 0x91, 0x88, 0x68, 0xd7, 0x24, 0x5e, 0xd9, 0x7b, 0xb5, 0x83, 0xa5, 0x6c, 0x00, 0x06, 0x55,
            0x82, 0xef, 0xa0, 0x7c, 0x24, 0x5f, 0xf4, 0x9a, 0x52, 0x50, 0xb6, 0xf1, 0x82, 0x1e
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
      0x9f,
      0xdd,
      0x91,
      0x1c,
      0x4c,
      0x4e,
      0x5c,
      0x9a,
      0x6e,
      0xee,
      0x2d,
      0x61,
      0x03,
      0x28,
      0x3a,
      0x24
    ] => Some((
      2353,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x49, 0xd8, 0xad, 0x04, 0x08, 0xb1, 0x2e, 0x69, 0xb8, 0xdf, 0xe9, 0x06, 0x98, 0x5f, 0xa0, 0xc4, 0xd0, 0x5e,
            0x5d, 0xce, 0x18, 0x64, 0xc9, 0x77, 0x52, 0xd9, 0x23, 0x43, 0x30, 0x77, 0x20, 0x9f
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
      0x1f,
      0xc9,
      0x04,
      0xd6,
      0x5e,
      0x7e,
      0xc1,
      0x08,
      0x02,
      0xe5,
      0x31,
      0x9c,
      0x73,
      0x06,
      0xbb,
      0x03
    ] => Some((
      2354,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9d, 0xfc, 0x5b, 0x3c, 0xd8, 0xe1, 0xc8, 0x48, 0xf5, 0x5c, 0xaf, 0x0a, 0xec, 0x5b, 0xf6, 0x68, 0xd9, 0x5a,
            0xf9, 0xd5, 0x47, 0x52, 0x1c, 0x6f, 0x63, 0x6d, 0xef, 0xf6, 0x97, 0x60, 0xa3, 0x2e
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
      0x44,
      0xe9,
      0x36,
      0xc5,
      0x8c,
      0x8d,
      0x06,
      0x9e,
      0x3f,
      0x8a,
      0xc0,
      0x2a,
      0xdf,
      0x32,
      0x3a
    ] => Some((
      2355,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x14, 0x78, 0x10, 0x52, 0x01, 0x67, 0x5e, 0xcb, 0x1f, 0x5d, 0x07, 0x6d, 0x12, 0x57, 0xb2, 0x66, 0xa4, 0x27,
            0x62, 0x82, 0x20, 0x21, 0x62, 0x68, 0x5f, 0x80, 0xd0, 0x7d, 0xf9, 0x88, 0x70, 0xe7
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
      0xfa,
      0x9e,
      0x29,
      0xa6,
      0x67,
      0x0c,
      0x8f,
      0x8d,
      0xf8,
      0xda,
      0x3e,
      0x33,
      0x45,
      0x4f,
      0x7a,
      0xc5
    ] => Some((
      2356,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x90, 0x0b, 0x07, 0xab, 0x59, 0xe0, 0x52, 0x22, 0x54, 0x9b, 0xda, 0x48, 0xcd, 0x79, 0xb9, 0xb8, 0xe0, 0xe0,
            0x9f, 0xc1, 0x97, 0x8b, 0x9a, 0xdf, 0x37, 0x7e, 0x1b, 0xf5, 0xd1, 0x05, 0xf7, 0x37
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
      0xad,
      0xcd,
      0xa5,
      0x86,
      0xd9,
      0xc8,
      0xfe,
      0x7d,
      0x2a,
      0xe8,
      0xc7,
      0x60,
      0x53,
      0x93,
      0x76,
      0xc0
    ] => Some((
      2357,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x95, 0xa4, 0x37, 0x3c, 0x95, 0x1d, 0x38, 0x9a, 0x43, 0x37, 0xc7, 0x0f, 0x92, 0x05, 0x30, 0x5d, 0xb1, 0xe4,
            0x2e, 0xfd, 0xf5, 0x23, 0x35, 0x41, 0xee, 0x99, 0xa3, 0x10, 0xc5, 0x73, 0xb7, 0x82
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
      0x5f,
      0x41,
      0x33,
      0x13,
      0xc3,
      0x01,
      0x38,
      0xba,
      0x01,
      0x37,
      0x39,
      0xfd,
      0xe8,
      0x74,
      0x12,
      0xa6
    ] => Some((
      2358,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x33, 0x9d, 0x3a, 0xb3, 0xda, 0xe4, 0xb8, 0x7f, 0x13, 0x96, 0xae, 0x23, 0x2c, 0xac, 0x72, 0xa6, 0x8e, 0xd7,
            0x36, 0x3f, 0xe0, 0xed, 0xaa, 0xde, 0x21, 0x8b, 0xca, 0xde, 0x8f, 0x5b, 0x46, 0x0f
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
      0x82,
      0xc7,
      0x79,
      0xb1,
      0xeb,
      0xa9,
      0x00,
      0x5c,
      0x55,
      0x7e,
      0x88,
      0xa0,
      0x64,
      0xf1,
      0xc6
    ] => Some((
      2359,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xad, 0x48, 0xd9, 0x76, 0x31, 0x8a, 0x85, 0x50, 0x60, 0xdd, 0x17, 0x18, 0xf0, 0xe2, 0x29, 0xed, 0xee, 0xb4,
            0x4e, 0x38, 0x01, 0xa4, 0x0c, 0x7a, 0x32, 0xbd, 0x84, 0xda, 0x1f, 0xfe, 0x0b, 0xf7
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
      0x03,
      0x26,
      0x0b,
      0xef,
      0x06,
      0x36,
      0x1f,
      0x11,
      0x94,
      0xf4,
      0x09,
      0x80,
      0x16,
      0x47,
      0x8e,
      0x30
    ] => Some((
      2360,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4e, 0x6d, 0xb5, 0xb5, 0x66, 0xe3, 0x1a, 0x37, 0xe5, 0x69, 0xb4, 0xe6, 0x13, 0xcc, 0x37, 0xcb, 0x75, 0x74,
            0x40, 0xb6, 0x0c, 0xaf, 0x92, 0x9a, 0xd0, 0x56, 0x59, 0xc9, 0x90, 0x07, 0xa7, 0xf1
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
      0xeb,
      0x4d,
      0xa9,
      0xca,
      0xe4,
      0xb9,
      0xbe,
      0x1d,
      0x09,
      0xdc,
      0x83,
      0xf6,
      0xfe,
      0x2e,
      0xd1
    ] => Some((
      2361,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1b, 0xf4, 0x6b, 0xa8, 0x4b, 0x2f, 0xcf, 0x1d, 0x7c, 0x3e, 0xe5, 0x1c, 0xe1, 0xa7, 0x1c, 0x22, 0x05, 0xae,
            0xb4, 0xe4, 0xfb, 0xba, 0xe6, 0x3a, 0xcd, 0x66, 0x8c, 0x27, 0x44, 0x85, 0x5e, 0x9f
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
      0xb3,
      0xf4,
      0xb8,
      0x8d,
      0x52,
      0x8e,
      0x19,
      0x25,
      0xa4,
      0x09,
      0xb9,
      0x98,
      0x1c,
      0x8b,
      0xfb,
      0x97
    ] => Some((
      2362,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x27, 0x28, 0x98, 0xd8, 0xfb, 0x4e, 0x6d, 0x5e, 0xba, 0xab, 0x89, 0xb5, 0xfe, 0xc7, 0xfb, 0xde, 0x65, 0xab,
            0x0c, 0x17, 0x4e, 0x54, 0x09, 0x6e, 0x02, 0x16, 0x63, 0xd8, 0x46, 0x9f, 0x7f, 0xc8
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
      0x5a,
      0x15,
      0x09,
      0xf1,
      0x6b,
      0x3f,
      0xb9,
      0x6a,
      0xed,
      0xa6,
      0x8e,
      0xca,
      0xc4,
      0x51,
      0xa4
    ] => Some((
      2363,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe4, 0x23, 0xfd, 0x88, 0xee, 0x5f, 0x8a, 0x5c, 0xd0, 0x4f, 0xc9, 0x51, 0x9c, 0x98, 0x16, 0x56, 0xde, 0x2b,
            0xd4, 0x0d, 0x4b, 0xd8, 0xdf, 0x27, 0x51, 0xf7, 0x78, 0x51, 0x97, 0x02, 0x9e, 0xfc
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
      0x05,
      0x80,
      0xda,
      0x3c,
      0xeb,
      0x37,
      0x78,
      0x0c,
      0xa4,
      0x21,
      0x4f,
      0xb8,
      0xc3,
      0xd8,
      0x0d,
      0xf3
    ] => Some((
      2364,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x59, 0xe4, 0xa1, 0xe5, 0x1c, 0xd7, 0xac, 0xdf, 0x7a, 0x7d, 0xdc, 0x3a, 0x35, 0xd0, 0x5d, 0xab, 0xc4, 0xe5,
            0xd9, 0x92, 0x2d, 0xf5, 0x26, 0x55, 0xca, 0x79, 0x29, 0xa3, 0xb0, 0x2d, 0xca, 0x4c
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
      0xb1,
      0x4d,
      0x14,
      0x1a,
      0xab,
      0x2c,
      0xc7,
      0xaa,
      0x95,
      0xd7,
      0xcb,
      0xdf,
      0x2c,
      0x65,
      0x2d,
      0x12
    ] => Some((
      2365,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x72, 0x76, 0xec, 0x01, 0x4c, 0xc0, 0xf4, 0x3d, 0xcc, 0x94, 0xe5, 0xd1, 0xc5, 0xbb, 0xd1, 0xbb, 0xad, 0xcb,
            0x89, 0x74, 0x55, 0xfe, 0x9b, 0x7e, 0x24, 0xf8, 0x7e, 0xca, 0x5f, 0x32, 0xfa, 0xed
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
      0x64,
      0x45,
      0x0f,
      0x76,
      0xf7,
      0x23,
      0x4a,
      0xcf,
      0xcd,
      0x39,
      0x99,
      0xc1,
      0x74,
      0xd3,
      0xee,
      0xba
    ] => Some((
      2366,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcb, 0xb7, 0xc5, 0xa5, 0xc7, 0x88, 0xff, 0xcd, 0xe0, 0xbe, 0x3c, 0x49, 0xd9, 0x28, 0xcc, 0x9b, 0x41, 0x70,
            0x23, 0xbe, 0xcc, 0xc8, 0xaa, 0xae, 0x20, 0xda, 0xe4, 0x43, 0x99, 0xa2, 0xb4, 0xd9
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
      0x22,
      0xf9,
      0x99,
      0x84,
      0x4a,
      0xa5,
      0xc9,
      0x7f,
      0x12,
      0xcd,
      0x16,
      0xd6,
      0x2b,
      0xad,
      0x7e
    ] => Some((
      2367,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x23, 0xca, 0xf8, 0x16, 0x5f, 0x85, 0x29, 0xf2, 0x86, 0x07, 0x6a, 0x20, 0x12, 0x56, 0x5a, 0x73, 0x71, 0x3f,
            0x0e, 0x2c, 0x17, 0x89, 0x6e, 0x2d, 0xde, 0x99, 0x89, 0x41, 0x64, 0x83, 0x4a, 0xfa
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
    2336 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentNumericInput::inner_set_value_12afee581e(
        receiver as *mut crate::native::component::gui::AtkComponentNumericInput,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check_bool(args, 1)?) as u8,
        (check_bool(args, 2)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2337 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentNumericInput::set_value_ed02e517db(
        receiver as *mut crate::native::component::gui::AtkComponentNumericInput,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2338 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentNumericInput::update_text_node_8bc1cc126f(
        receiver as *mut crate::native::component::gui::AtkComponentNumericInput,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2339 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentPortrait::ctor_bc5cd20991(
        receiver as *mut crate::native::component::gui::AtkComponentPortrait,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2340 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentPreview::get_collision_node_0f2f1cf65d(
        receiver as *mut crate::native::component::gui::AtkComponentPreview,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2341 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentPreview::set_error_visibility_2727df99df(
        receiver as *mut crate::native::component::gui::AtkComponentPreview,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2342 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentPreview::set_texture_12840f0294(
        receiver as *mut crate::native::component::gui::AtkComponentPreview,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::kernel::Texture
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2343 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentRadioButton::ctor_eb29311d75(
        receiver as *mut crate::native::component::gui::AtkComponentRadioButton,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2344 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentRadioButton::set_active_24d2572800(
        receiver as *mut crate::native::component::gui::AtkComponentRadioButton,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2345 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentScrollBar::ctor_d4d4843594(
        receiver as *mut crate::native::component::gui::AtkComponentScrollBar,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2346 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentScrollBar::set_content_node_68e52fb55b(
        receiver as *mut crate::native::component::gui::AtkComponentScrollBar,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkResNode,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::AtkCollisionNode,
        (check(args, 2, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2347 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentScrollBar::set_fade_bottom_node_1dcf34af01(
        receiver as *mut crate::native::component::gui::AtkComponentScrollBar,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkComponentNode
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2348 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentScrollBar::set_fade_top_node_0dbd6fe1b3(
        receiver as *mut crate::native::component::gui::AtkComponentScrollBar,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkComponentNode
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2349 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentScrollBar::set_scroll_position_95ccdb2ddb(
        receiver as *mut crate::native::component::gui::AtkComponentScrollBar,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check_bool(args, 1)?) as u8,
        (check_bool(args, 2)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2350 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentSlider::ctor_73426a086f(
        receiver as *mut crate::native::component::gui::AtkComponentSlider,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2351 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentSlider::set_max_value_4f8dc90536(
        receiver as *mut crate::native::component::gui::AtkComponentSlider,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2352 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentSlider::set_min_value_9c4966cadd(
        receiver as *mut crate::native::component::gui::AtkComponentSlider,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2353 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentSlider::set_value_9fdd911c4c(
        receiver as *mut crate::native::component::gui::AtkComponentSlider,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2354 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentTab::ctor_1fc904d65e(
        receiver as *mut crate::native::component::gui::AtkComponentTab,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2355 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentTextInput::ctor_4944e936c5(
        receiver as *mut crate::native::component::gui::AtkComponentTextInput,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2356 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentTextInput::has_evaluated_text_fa9e29a667(
        receiver as *mut crate::native::component::gui::AtkComponentTextInput,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2357 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentTextInput::set_atk_history_index_adcda586d9(
        receiver as *mut crate::native::component::gui::AtkComponentTextInput,
        context,
        (check(args, 0, 4, 16)?) as i16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2358 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentTextInput::set_font_size_5f413313c3(
        receiver as *mut crate::native::component::gui::AtkComponentTextInput,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2359 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentTextInput::set_max_byte_9e82c779b1(
        receiver as *mut crate::native::component::gui::AtkComponentTextInput,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2360 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentTextInput::set_max_char_03260bef06(
        receiver as *mut crate::native::component::gui::AtkComponentTextInput,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2361 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentTextInput::set_max_line_e3eb4da9ca(
        receiver as *mut crate::native::component::gui::AtkComponentTextInput,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2362 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentTextInput::toggle_capitalize_b3f4b88d52(
        receiver as *mut crate::native::component::gui::AtkComponentTextInput,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2363 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentTextInput::toggle_dictionary_395a1509f1(
        receiver as *mut crate::native::component::gui::AtkComponentTextInput,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2364 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentTextInput::toggle_escape_clears_0580da3ceb(
        receiver as *mut crate::native::component::gui::AtkComponentTextInput,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2365 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentTextInput::toggle_ime_b14d141aab(
        receiver as *mut crate::native::component::gui::AtkComponentTextInput,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2366 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentTextInput::toggle_lower_case_64450f76f7(
        receiver as *mut crate::native::component::gui::AtkComponentTextInput,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2367 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentTextInput::toggle_number_input_7122f99984(
        receiver as *mut crate::native::component::gui::AtkComponentTextInput,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
