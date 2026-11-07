use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x47,
      0x1a,
      0x76,
      0x82,
      0x1a,
      0x16,
      0x89,
      0x5c,
      0x83,
      0x0a,
      0x19,
      0x01,
      0x1e,
      0x66,
      0x10,
      0xca
    ] => Some((
      416,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x17, 0x0b, 0xb8, 0xe3, 0x5f, 0x57, 0x71, 0x6d, 0xa8, 0x93, 0xc5, 0x53, 0x40, 0x6e, 0x02, 0x7a, 0x68, 0x40,
            0x5a, 0xab, 0xbf, 0x47, 0x0a, 0xde, 0x6e, 0x7d, 0xbd, 0x8f, 0x78, 0x2a, 0x08, 0x39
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
      0x62,
      0x91,
      0xff,
      0x93,
      0x54,
      0xfc,
      0x7a,
      0xc6,
      0x56,
      0xbf,
      0xef,
      0x92,
      0x01,
      0x2b,
      0xcf,
      0xbd
    ] => Some((
      417,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x64, 0xb1, 0xff, 0xff, 0xac, 0x30, 0xb6, 0x4f, 0x4a, 0xaf, 0x78, 0xe7, 0xb2, 0xfe, 0x98, 0x8a, 0x17, 0xbe,
            0xca, 0x76, 0x2d, 0x8f, 0x9a, 0x22, 0xd8, 0x87, 0x4f, 0x23, 0x4e, 0x9e, 0x53, 0x2b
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
      0xae,
      0x77,
      0xc4,
      0x2a,
      0x27,
      0x5c,
      0xa3,
      0xd9,
      0x9f,
      0x0f,
      0xf3,
      0x0a,
      0x36,
      0x51,
      0xf5,
      0x0a
    ] => Some((
      418,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0d, 0x93, 0xab, 0x2b, 0x96, 0x54, 0xbf, 0xcb, 0x75, 0x17, 0x79, 0x30, 0xb4, 0xaa, 0x6f, 0x6d, 0xb4, 0x84,
            0x20, 0xec, 0xea, 0x0b, 0x1d, 0xa9, 0x80, 0xfc, 0x3f, 0xdb, 0xd1, 0x9d, 0xdd, 0x7b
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
      0xd1,
      0xe7,
      0x6b,
      0x3a,
      0xf4,
      0x86,
      0x1f,
      0xa6,
      0x11,
      0x54,
      0xdb,
      0x03,
      0x93,
      0x38,
      0xa3,
      0x94
    ] => Some((
      419,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc8, 0x66, 0xcc, 0x01, 0x59, 0x0f, 0x32, 0x3b, 0xa4, 0xc7, 0x19, 0xde, 0x65, 0xa0, 0x89, 0xd0, 0x6e, 0x65,
            0x5f, 0x60, 0x95, 0x88, 0x8c, 0x93, 0xf4, 0xdc, 0x0e, 0x51, 0x69, 0x5c, 0x97, 0x1d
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
      0x66,
      0x7a,
      0xc9,
      0x21,
      0xe1,
      0x1d,
      0x55,
      0x83,
      0x5f,
      0x8a,
      0x5a,
      0x64,
      0xc2,
      0x3e,
      0xe0,
      0xa9
    ] => Some((
      420,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x61, 0x0c, 0xa8, 0x45, 0x31, 0x75, 0x9f, 0x7c, 0x9b, 0xcd, 0x9b, 0xfd, 0xfb, 0x0a, 0xcc, 0x5f, 0x68, 0x3e,
            0x9d, 0x14, 0x3a, 0x88, 0x99, 0x0b, 0x41, 0x1f, 0x1a, 0x49, 0x83, 0xf3, 0xfe, 0xd6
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
      0x22,
      0x67,
      0xcb,
      0x03,
      0x0f,
      0x58,
      0x2e,
      0xc0,
      0xaf,
      0x65,
      0x51,
      0xb5,
      0x9c,
      0x1d,
      0xe4
    ] => Some((
      421,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x68, 0x34, 0x53, 0xa0, 0xd3, 0x4b, 0xdd, 0xdc, 0x18, 0x09, 0x17, 0xb5, 0xe8, 0x3d, 0x69, 0x07, 0x64, 0x4e,
            0xa1, 0x6e, 0x5b, 0xba, 0x69, 0x75, 0xfc, 0xff, 0xb6, 0xec, 0x14, 0x81, 0xd4, 0x0b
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
      0x7b,
      0x35,
      0x5f,
      0x44,
      0x16,
      0xc2,
      0xc3,
      0xaf,
      0x46,
      0xb2,
      0xf5,
      0x6e,
      0x2e,
      0x6e,
      0xd7,
      0x61
    ] => Some((
      422,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x10, 0xde, 0xe9, 0xc9, 0xa0, 0xb6, 0x66, 0xd7, 0x45, 0x34, 0xb1, 0x69, 0x62, 0xf0, 0xf2, 0x49, 0x78, 0x18,
            0x8e, 0x7e, 0x6e, 0x3f, 0x05, 0x9b, 0xc4, 0x94, 0x58, 0x6a, 0x8b, 0x68, 0x90, 0x32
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
      0x19,
      0x6a,
      0xae,
      0x04,
      0xee,
      0x55,
      0x95,
      0xff,
      0x88,
      0x81,
      0x78,
      0xb6,
      0x60,
      0xc7,
      0xc6,
      0xf2
    ] => Some((
      423,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x56, 0x58, 0x98, 0x67, 0x8a, 0x6d, 0xd2, 0x13, 0xc4, 0x0e, 0x05, 0x48, 0x86, 0x67, 0xc2, 0x09, 0xd9, 0xfe,
            0xa2, 0xc9, 0x8d, 0x04, 0x76, 0x42, 0x10, 0xa6, 0x62, 0xf1, 0xad, 0x75, 0xd3, 0x73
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
      0x49,
      0x66,
      0x3a,
      0x31,
      0x38,
      0xf8,
      0xf9,
      0x53,
      0x56,
      0xaa,
      0xb2,
      0x0d,
      0x78,
      0xff,
      0xf9,
      0xe7
    ] => Some((
      424,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x31, 0x08, 0x3d, 0x06, 0xb6, 0xcf, 0x64, 0xab, 0xaa, 0x39, 0x68, 0x0d, 0xe7, 0xf3, 0xa7, 0x0d, 0x90, 0xd6,
            0xa4, 0x92, 0xd3, 0x9d, 0x73, 0x71, 0x6f, 0xa4, 0x65, 0x3f, 0x89, 0xb8, 0x17, 0x23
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
      0x36,
      0x8a,
      0xb6,
      0x0c,
      0x94,
      0xcb,
      0xdb,
      0xd4,
      0x9f,
      0xc4,
      0xbd,
      0x37,
      0x8f,
      0x65,
      0x93,
      0xfc
    ] => Some((
      425,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9d, 0x62, 0x6d, 0x59, 0x2a, 0xc7, 0x8c, 0x3d, 0x07, 0x8b, 0x9b, 0xb1, 0xf8, 0x3c, 0x3b, 0x1d, 0xe3, 0x5d,
            0x40, 0xe2, 0x48, 0x8a, 0x21, 0xb3, 0x30, 0xe3, 0xb7, 0x52, 0x2e, 0x57, 0x42, 0x6c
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
      0xf5,
      0x77,
      0x74,
      0x05,
      0x51,
      0x0b,
      0xf2,
      0xd1,
      0x77,
      0x1b,
      0x06,
      0x76,
      0xc1,
      0x0e,
      0x3a
    ] => Some((
      426,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc7, 0x90, 0x4d, 0x1f, 0x89, 0x8c, 0x63, 0xe6, 0x69, 0xda, 0x65, 0x3a, 0x66, 0x07, 0x21, 0x01, 0x3f, 0x93,
            0xcf, 0xe7, 0x52, 0x38, 0xa2, 0xf5, 0xff, 0x7c, 0x1e, 0xb3, 0xda, 0x41, 0x14, 0x30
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
      0x28,
      0x9f,
      0x6d,
      0x4b,
      0xb4,
      0x7d,
      0x21,
      0x03,
      0x5a,
      0x56,
      0x8c,
      0x18,
      0x08,
      0x0e,
      0x61,
      0x72
    ] => Some((
      427,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc5, 0x4e, 0x2e, 0xe9, 0xf0, 0x05, 0xc2, 0x8c, 0xa7, 0x82, 0x87, 0xe2, 0xab, 0x0e, 0xd4, 0x35, 0x2a, 0x88,
            0x51, 0x07, 0x88, 0x99, 0x84, 0x54, 0x5f, 0x70, 0x54, 0xe4, 0x70, 0xdd, 0x6e, 0x24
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
      0x5d,
      0x6b,
      0x05,
      0x0b,
      0x5f,
      0x57,
      0xc0,
      0xae,
      0x3a,
      0x5f,
      0x0d,
      0x26,
      0x1a,
      0xed,
      0xe0,
      0x46
    ] => Some((
      428,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x13, 0xf6, 0x2b, 0x31, 0xca, 0x04, 0x36, 0x23, 0x53, 0x75, 0xa3, 0xa0, 0x99, 0x9f, 0xf6, 0xda, 0xb6, 0x32,
            0x57, 0x0a, 0xbc, 0xd4, 0x52, 0x34, 0xa5, 0xf6, 0x43, 0x83, 0xdf, 0x0a, 0xc4, 0x25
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
      0x30,
      0xd6,
      0xe2,
      0x76,
      0x7c,
      0x96,
      0x93,
      0x13,
      0x63,
      0x8f,
      0x8d,
      0xff,
      0x12,
      0xd8,
      0xaa,
      0x5f
    ] => Some((
      429,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb4, 0x0e, 0x91, 0x74, 0xce, 0xc2, 0x0f, 0x02, 0x1e, 0x2e, 0x25, 0x21, 0x5b, 0x3d, 0x25, 0x54, 0x47, 0x07,
            0xa6, 0x1c, 0x96, 0xc1, 0x68, 0x42, 0xb6, 0xfb, 0x3a, 0x82, 0xcd, 0xe1, 0x71, 0x90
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
      0x7e,
      0xf3,
      0x51,
      0x8c,
      0x43,
      0x77,
      0x09,
      0xa1,
      0x85,
      0x34,
      0xb7,
      0xd2,
      0x66,
      0xf0,
      0xb0,
      0x8b
    ] => Some((
      430,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6b, 0xf7, 0x27, 0x76, 0x7d, 0xd4, 0xe7, 0xfe, 0xb8, 0xb8, 0x9d, 0x3d, 0x2f, 0xc7, 0x6b, 0x31, 0xbd, 0x05,
            0x3a, 0x9c, 0xce, 0x3e, 0x21, 0x8a, 0xdc, 0x83, 0x11, 0x70, 0x99, 0x2c, 0xf6, 0x89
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
      0x7d,
      0xa0,
      0x8f,
      0xa9,
      0x6d,
      0x04,
      0x3a,
      0x8e,
      0x21,
      0x7c,
      0xe3,
      0x73,
      0x3a,
      0xea,
      0x73,
      0x01
    ] => Some((
      431,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x55, 0xfc, 0x1d, 0x35, 0x72, 0xde, 0xeb, 0x7a, 0x54, 0xf8, 0x3e, 0x64, 0x69, 0x55, 0x35, 0x05, 0x0b, 0x29,
            0xec, 0x2d, 0xf9, 0x37, 0x0a, 0x33, 0x40, 0x2e, 0x7a, 0x74, 0xe3, 0x49, 0xdb, 0x18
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
      0x57,
      0x45,
      0xe8,
      0x0f,
      0xba,
      0xee,
      0xe6,
      0x09,
      0x8b,
      0x01,
      0xf4,
      0x5d,
      0x15,
      0xad,
      0xd5,
      0x4e
    ] => Some((
      432,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4c, 0x5c, 0xb5, 0x8a, 0x5f, 0x5e, 0x14, 0xf6, 0xb8, 0x23, 0xca, 0xa6, 0xa6, 0xd9, 0x8f, 0x03, 0xfc, 0xb1,
            0x9b, 0x66, 0xa3, 0x5e, 0x4e, 0x1c, 0x0b, 0x76, 0x72, 0xf7, 0xef, 0xcb, 0xbb, 0xde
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
      0xfe,
      0xae,
      0x6d,
      0xe5,
      0x3c,
      0x02,
      0xb1,
      0xc5,
      0x4b,
      0xe7,
      0x0d,
      0x84,
      0x3a,
      0x4a,
      0x4a,
      0xfd
    ] => Some((
      433,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf7, 0xf5, 0x0d, 0xa0, 0xaf, 0x0f, 0x69, 0xcc, 0x1d, 0xe9, 0x4d, 0x53, 0x05, 0x6e, 0x1d, 0x66, 0x34, 0xe9,
            0xa4, 0x5a, 0x26, 0x72, 0xac, 0x86, 0x6d, 0x9f, 0x98, 0xa8, 0x85, 0xef, 0x80, 0x9c
          ]
        },
        argument_count: 5,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x5f,
      0x02,
      0xb1,
      0xef,
      0x8f,
      0x73,
      0x86,
      0xbf,
      0xf7,
      0x90,
      0x99,
      0x02,
      0x7f,
      0xa2,
      0x31,
      0xe9
    ] => Some((
      434,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb2, 0xf0, 0xec, 0x19, 0xb8, 0x73, 0xe4, 0x24, 0x41, 0x67, 0x8c, 0x28, 0xc3, 0xe1, 0xfe, 0x63, 0x56, 0x77,
            0xba, 0x3b, 0x99, 0xe5, 0xda, 0xb7, 0xce, 0x4b, 0x41, 0x95, 0x60, 0xec, 0x81, 0xf6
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
      0x4d,
      0xa7,
      0x08,
      0xf3,
      0x0b,
      0xb6,
      0x3d,
      0x13,
      0xe1,
      0xe9,
      0xc1,
      0x7e,
      0x51,
      0xe9,
      0x64,
      0x46
    ] => Some((
      435,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0f, 0xa5, 0xd2, 0x30, 0x5f, 0xfd, 0x3b, 0x2e, 0x0a, 0x23, 0xc9, 0x08, 0xfb, 0x9c, 0xa8, 0xc5, 0x9a, 0xf6,
            0x33, 0x36, 0x5f, 0x1c, 0xb9, 0xb9, 0xa6, 0x3f, 0x57, 0xf6, 0x78, 0x86, 0xdd, 0x13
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
      0xe6,
      0x84,
      0xe4,
      0x4e,
      0x81,
      0x72,
      0x26,
      0xd5,
      0xc4,
      0x59,
      0x7c,
      0x75,
      0x83,
      0x3a,
      0x33
    ] => Some((
      436,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x16, 0xf0, 0x89, 0xce, 0x18, 0xec, 0xa1, 0x1f, 0xe9, 0x6a, 0xb6, 0x18, 0x4f, 0x45, 0xa4, 0xe4, 0xa5, 0xa3,
            0xc0, 0xf6, 0x82, 0x2c, 0xa2, 0x68, 0x77, 0x42, 0xad, 0x57, 0xc4, 0x61, 0x10, 0xcc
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
      0x54,
      0xc1,
      0x08,
      0x16,
      0x5b,
      0x22,
      0xaa,
      0x6f,
      0x0e,
      0x8f,
      0xce,
      0xe3,
      0xd1,
      0xca,
      0xdf,
      0x70
    ] => Some((
      437,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x17, 0xc2, 0x64, 0x1d, 0x54, 0xad, 0x71, 0x69, 0x3b, 0xc8, 0xeb, 0xc0, 0x7b, 0x18, 0x1e, 0x08, 0x68, 0xbc,
            0xa4, 0xc6, 0xc2, 0x71, 0x78, 0x34, 0x91, 0xb2, 0x24, 0xcc, 0xfb, 0x56, 0x40, 0xc4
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
      0x77,
      0x2c,
      0xe7,
      0x0b,
      0x00,
      0x99,
      0x14,
      0x22,
      0xb4,
      0xcc,
      0x94,
      0x85,
      0x66,
      0x0e,
      0x35,
      0x2c
    ] => Some((
      438,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x43, 0xd0, 0x4f, 0x7c, 0x67, 0x56, 0x9b, 0x1e, 0xfc, 0xa6, 0x9d, 0xe7, 0xb5, 0xf5, 0x44, 0x22, 0x58, 0xa3,
            0x10, 0x6e, 0xd9, 0xb0, 0xd8, 0x00, 0xce, 0xe6, 0x29, 0xb4, 0x14, 0xc8, 0x29, 0x7b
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
      0x14,
      0xcd,
      0x3a,
      0x5c,
      0x93,
      0xb3,
      0x53,
      0x39,
      0xdb,
      0x56,
      0x0f,
      0x51,
      0x83,
      0x13,
      0x83,
      0xb9
    ] => Some((
      439,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x07, 0x7f, 0xc7, 0x0f, 0xa4, 0x6c, 0x98, 0x7a, 0xa4, 0x2b, 0xe5, 0x57, 0x2c, 0xdc, 0xfa, 0x79, 0x96, 0xf5,
            0x3a, 0x8c, 0xfd, 0xf8, 0x1d, 0x86, 0x10, 0xb0, 0x4e, 0x77, 0x3a, 0x4d, 0x35, 0x87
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
      0x38,
      0x68,
      0xea,
      0xb4,
      0x4e,
      0xa6,
      0x22,
      0x53,
      0x9d,
      0xb2,
      0xa0,
      0xe1,
      0x1a,
      0x10,
      0x45,
      0x73
    ] => Some((
      440,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x46, 0xb4, 0xe2, 0x1f, 0x8f, 0xd6, 0x76, 0x8b, 0x28, 0xd7, 0x66, 0xe1, 0x78, 0x8a, 0xf1, 0x92, 0x88, 0x4f,
            0xa9, 0x73, 0xa1, 0xb3, 0xf3, 0x25, 0x3c, 0x0a, 0x79, 0xa0, 0x7f, 0xde, 0x37, 0x8e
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
      0x06,
      0x02,
      0x01,
      0x0f,
      0xaf,
      0xee,
      0xaf,
      0xee,
      0x28,
      0x10,
      0x1b,
      0x3c,
      0xe5,
      0xb7,
      0x86,
      0x4e
    ] => Some((
      441,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x06, 0x3a, 0x61, 0xd2, 0x01, 0xa1, 0x75, 0x31, 0x30, 0xbe, 0x3b, 0x72, 0x01, 0xd7, 0x92, 0xb8, 0x21, 0x3b,
            0x1d, 0x15, 0xdb, 0xd1, 0xa8, 0x78, 0x97, 0xce, 0xc8, 0x6f, 0x48, 0x89, 0xb9, 0xee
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
      0x96,
      0x7c,
      0x27,
      0x4d,
      0xd4,
      0x27,
      0x76,
      0x08,
      0x69,
      0x8d,
      0x53,
      0x1d,
      0xce,
      0xde,
      0x10,
      0xc7
    ] => Some((
      442,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x44, 0xd0, 0x49, 0xd8, 0xa6, 0xb7, 0x11, 0xe6, 0xb4, 0x53, 0xcc, 0x00, 0x85, 0x57, 0x79, 0x7a, 0xab, 0x6b,
            0xd6, 0x5d, 0xf0, 0x03, 0x83, 0x2f, 0x02, 0x24, 0xbf, 0xc8, 0xd7, 0xb3, 0x65, 0x69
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
      0x10,
      0x5a,
      0x38,
      0xa1,
      0xae,
      0xa9,
      0x9b,
      0xf1,
      0xb5,
      0x35,
      0x27,
      0x9f,
      0xb8,
      0x90,
      0xb0,
      0x2c
    ] => Some((
      443,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc5, 0x88, 0x05, 0xcd, 0xf2, 0x1c, 0x40, 0xc3, 0x42, 0x61, 0xcb, 0x0e, 0x5d, 0xc5, 0xdf, 0xc5, 0x69, 0x4d,
            0x75, 0xc8, 0x3e, 0xc5, 0xf5, 0xd5, 0x6c, 0x00, 0xff, 0x3e, 0x1b, 0xbb, 0xb5, 0xec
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
      0x48,
      0x76,
      0x2b,
      0xe8,
      0x23,
      0xec,
      0x94,
      0x9e,
      0xac,
      0x8f,
      0xf1,
      0x28,
      0xed,
      0x33,
      0xe7,
      0x25
    ] => Some((
      444,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdb, 0x50, 0x19, 0xb2, 0xf3, 0xf7, 0xa9, 0xe2, 0x2a, 0x15, 0x72, 0x2b, 0x1b, 0xdc, 0x1f, 0x55, 0xe8, 0xd1,
            0x77, 0x38, 0x0b, 0x64, 0x05, 0xa3, 0x0f, 0x9c, 0x05, 0x4c, 0x22, 0x46, 0x47, 0x2c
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
      0x80,
      0xca,
      0x2d,
      0x81,
      0x52,
      0xf6,
      0x5c,
      0x93,
      0xff,
      0xfa,
      0xb6,
      0x24,
      0xc8,
      0xe1,
      0xa7,
      0x83
    ] => Some((
      445,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x75, 0xb3, 0x1f, 0x81, 0xb1, 0xcc, 0x46, 0x8b, 0xc1, 0x0e, 0xa4, 0x2f, 0xee, 0x33, 0xa6, 0x10, 0x31, 0x23,
            0x93, 0x3d, 0xe5, 0xab, 0xec, 0xc2, 0x96, 0x6b, 0xdd, 0x22, 0x5e, 0x6d, 0x17, 0x35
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
      0xdf,
      0x4b,
      0xad,
      0x15,
      0x44,
      0x74,
      0xa2,
      0x80,
      0xb0,
      0x3d,
      0xa7,
      0xa8,
      0xe9,
      0x9d,
      0x34,
      0x2a
    ] => Some((
      446,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4c, 0xe4, 0xf8, 0xc4, 0x72, 0x37, 0x82, 0x67, 0x46, 0x8a, 0xfb, 0x48, 0xe1, 0xa2, 0x56, 0x88, 0x09, 0x34,
            0x0c, 0x49, 0xa3, 0x76, 0x57, 0x97, 0xdf, 0x2e, 0x5d, 0x44, 0xa9, 0xaf, 0x69, 0x68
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
      0x22,
      0x21,
      0xbd,
      0xd9,
      0xee,
      0x80,
      0x58,
      0x68,
      0xf8,
      0xe3,
      0xb8,
      0xab,
      0xde,
      0x38,
      0xd8,
      0xad
    ] => Some((
      447,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa1, 0xd6, 0xdd, 0xef, 0xff, 0x05, 0x00, 0x9c, 0x4e, 0x7f, 0x72, 0x56, 0xd7, 0x9f, 0xb7, 0x6f, 0xaa, 0x99,
            0xb3, 0x96, 0xff, 0x6b, 0x44, 0x97, 0x00, 0x8b, 0xcc, 0x25, 0x2e, 0xd5, 0x39, 0x85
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
    416 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::mji::MJIGranariesState::select_expedition_commit_471a76821a(
        receiver as *mut crate::native::client::game::mji::MJIGranariesState,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 1, 8)?) as u8,
        (check(args, 2, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    417 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::mji::MJIManager::get_farm_slot_count_6291ff9354(
        receiver as *mut crate::native::client::game::mji::MJIManager,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    418 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::mji::MJIManager::get_pasture_slot_count_ae77c42a27(
        receiver as *mut crate::native::client::game::mji::MJIManager,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    419 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::mji::MJIManager::instance_d1e76b3af4(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    420 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::mji::MJIManager::is_function_unlocked_667ac921e1(
        receiver as *mut crate::native::client::game::mji::MJIManager,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    421 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::mji::MJIManager::is_item_locked_e72267cb03(
        receiver as *mut crate::native::client::game::mji::MJIManager,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    422 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::mji::MJIManager::is_pouch_item_locked_7b355f4416(
        receiver as *mut crate::native::client::game::mji::MJIManager,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    423 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::mji::MJIManager::is_recipe_unlocked_196aae04ee(
        receiver as *mut crate::native::client::game::mji::MJIManager,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    424 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::mji::MJIManager::request_demand_full_49663a3138(
        receiver as *mut crate::native::client::game::mji::MJIManager,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    425 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::mji::MJIManager::request_favor_data_368ab60c94(
        receiver as *mut crate::native::client::game::mji::MJIManager,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    426 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::mji::MJIManager::schedule_craft_47f5777405(
        receiver as *mut crate::native::client::game::mji::MJIManager,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 1, 8)?) as u8,
        (check(args, 2, 1, 8)?) as u8,
        (check(args, 3, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    427 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::mji::MJIPastureHandler::collect_leavings_all_289f6d4bb4(
        receiver as *mut crate::native::client::game::mji::MJIPastureHandler,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    428 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::mji::MJIPastureHandler::get_current_roaming_minion_count_5d6b050b5f(
        receiver as *mut crate::native::client::game::mji::MJIPastureHandler,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    429 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::MapDiscoveryManager::instance_30d6e2767c(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    430 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::MapDiscoveryManager::is_discovery_enabled_for_map_7ef3518c43(
        receiver as *mut crate::native::client::game::MapDiscoveryManager,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    431 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::MapDiscoveryManager::is_map_region_discovered_7da08fa96d(
        receiver as *mut crate::native::client::game::MapDiscoveryManager,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    432 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::MapDiscoveryManager::is_region_discovered_5745e80fba(
        receiver as *mut crate::native::client::game::MapDiscoveryManager,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 1, 8)?) as u8,
        (check_bool(args, 2)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    433 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::massive_pc_content::MassivePcContentDirector::process_common_director_update_feae6de53c(receiver as *mut crate::native::client::game::massive_pc_content::MassivePcContentDirector, context, (check(args, 0, 5, 32)?) as u32, (check(args, 1, 5, 32)?) as u32, (check(args, 2, 5, 32)?) as u32, (check(args, 3, 5, 32)?) as u32, (check(args, 4, 5, 32)?) as u32).map(|_| value(VALUE_VOID, 0)).map_err(status)
    }
    434 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::massive_pc_content::MassivePcContentDirector::process_director_specific_director_update_5f02b1ef8f(receiver as *mut crate::native::client::game::massive_pc_content::MassivePcContentDirector, context, (check(args, 0, 5, 32)?) as u32, (check(args, 1, 11, 8)?) as *mut u32).map(|_| value(VALUE_VOID, 0)).map_err(status)
    }
    435 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::MirageManager::instance_4da708f30b(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    436 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::MirageManager::is_set_slot_unlocked_27e684e44e(
        receiver as *mut crate::native::client::game::MirageManager,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    437 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::MirageManager::restore_prism_box_item_54c108165b(
        receiver as *mut crate::native::client::game::MirageManager,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    438 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::MirageManager::restore_prism_box_set_item_772ce70b00(
        receiver as *mut crate::native::client::game::MirageManager,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    439 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::MirageManager::store_existing_outfit_14cd3a5c93(
        receiver as *mut crate::native::client::game::MirageManager,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::game::InventoryType,
        (check(args, 2, 11, 8)?) as *mut u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    440 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::MirageManager::store_new_outfit_3868eab44e(
        receiver as *mut crate::native::client::game::MirageManager,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::game::InventoryType,
        (check(args, 2, 11, 8)?) as *mut u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    441 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::MonsterNoteManager::instance_0602010faf(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    442 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::NameCache::instance_967c274dd4(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    443 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::NameCache::save_character_info_for_entity_id_105a38a1ae(
        receiver as *mut crate::native::client::game::NameCache,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::game::name_cache_members::CharacterInfo
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    444 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::NameCache::try_get_character_info_by_entity_id_48762be823(
        receiver as *mut crate::native::client::game::NameCache,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::game::name_cache_members::CharacterInfo
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    445 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::NpcYellBalloon::close_balloon_80ca2d8152(
        receiver as *mut crate::native::client::game::NpcYellBalloon,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    446 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::ClientObjectManager::calculate_next_available_index_df4bad1544(
        receiver as *mut crate::native::client::game::object::ClientObjectManager,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    447 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::object::ClientObjectManager::create_battle_character_2221bdd9ee(
        receiver as *mut crate::native::client::game::object::ClientObjectManager,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
