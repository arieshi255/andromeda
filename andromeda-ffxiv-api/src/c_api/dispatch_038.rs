use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x28,
      0xed,
      0x21,
      0x25,
      0x2f,
      0x58,
      0x3a,
      0x56,
      0x6f,
      0x56,
      0xc8,
      0x5e,
      0xab,
      0x22,
      0xd9,
      0xdc
    ] => Some((
      1216,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x02, 0x62, 0x5a, 0x39, 0xe6, 0x74, 0x90, 0xb2, 0xc5, 0x85, 0x9b, 0xde, 0xac, 0xbc, 0x8a, 0x40, 0x5f, 0x2f,
            0x01, 0x07, 0x2d, 0xbf, 0x39, 0xcc, 0xd3, 0x56, 0x06, 0xe1, 0x45, 0x78, 0x8d, 0x47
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
      0xb5,
      0xc6,
      0x23,
      0x34,
      0x0d,
      0x7b,
      0x2e,
      0xfb,
      0xd6,
      0xd4,
      0x58,
      0xde,
      0x6d,
      0x4c,
      0x05,
      0xe6
    ] => Some((
      1217,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x63, 0x5f, 0xf7, 0xb1, 0x20, 0x99, 0x80, 0xc7, 0x88, 0xc6, 0xe4, 0xf0, 0x60, 0x1f, 0x57, 0x40, 0x61, 0x2c,
            0x11, 0xdc, 0x21, 0x2c, 0x9e, 0x58, 0xc6, 0x9d, 0x49, 0x9e, 0x63, 0xf6, 0x87, 0x8e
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
      0x53,
      0x76,
      0x0e,
      0x04,
      0xa5,
      0xce,
      0x3a,
      0x93,
      0x56,
      0x04,
      0x0b,
      0x04,
      0x35,
      0x70,
      0xfe,
      0xb4
    ] => Some((
      1218,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7c, 0xe6, 0x89, 0x36, 0x4d, 0x30, 0x40, 0x49, 0xad, 0xe6, 0xfa, 0xe7, 0x03, 0x80, 0xca, 0xd0, 0x9b, 0xd4,
            0x9e, 0xd8, 0x83, 0xff, 0x6b, 0x4a, 0x50, 0x53, 0x0e, 0xfa, 0x25, 0xcb, 0x5f, 0x75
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
      0xd7,
      0xa6,
      0x99,
      0x47,
      0xe1,
      0x39,
      0xf2,
      0x85,
      0x3a,
      0x76,
      0x2d,
      0xe9,
      0x1b,
      0x73,
      0x2e,
      0xc3
    ] => Some((
      1219,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xeb, 0x51, 0x87, 0x55, 0x6c, 0x31, 0xee, 0xe1, 0xeb, 0x98, 0x8f, 0xe2, 0x04, 0xc7, 0xc5, 0x3c, 0xd6, 0x75,
            0x3e, 0x39, 0x69, 0xa2, 0x93, 0x0e, 0xb7, 0xed, 0xdd, 0xca, 0xe7, 0x07, 0xa4, 0xcf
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
      0x64,
      0x42,
      0xf3,
      0x68,
      0x29,
      0xcf,
      0x86,
      0x1c,
      0xee,
      0xc5,
      0x8f,
      0x05,
      0xe7,
      0x65,
      0xa8,
      0x7e
    ] => Some((
      1220,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x85, 0x39, 0x91, 0xa8, 0xe7, 0x37, 0x29, 0x1f, 0x9c, 0xc3, 0x18, 0xba, 0xac, 0x1a, 0x5b, 0xb8, 0xbc, 0x34,
            0x88, 0x16, 0x24, 0x26, 0x97, 0xf3, 0x75, 0x68, 0x3b, 0xc7, 0x98, 0xf2, 0x39, 0x9e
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
      0x64,
      0x52,
      0xb7,
      0xab,
      0xc9,
      0xcb,
      0xd2,
      0x67,
      0x7a,
      0xa0,
      0x39,
      0x22,
      0x04,
      0x06,
      0xee
    ] => Some((
      1221,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x97, 0x04, 0x97, 0x77, 0x52, 0x17, 0x83, 0xb6, 0xd3, 0xca, 0x2c, 0x40, 0x87, 0x2c, 0x37, 0x38, 0xb7, 0xe1,
            0x33, 0xff, 0xa6, 0xa4, 0x0c, 0x44, 0x2f, 0x68, 0xcd, 0xe9, 0x0d, 0xd2, 0x92, 0xc3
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
      0x65,
      0xf5,
      0x20,
      0xcf,
      0xfb,
      0x49,
      0x7a,
      0x8d,
      0x84,
      0x8c,
      0x15,
      0xd2,
      0x35,
      0x0a,
      0xf5,
      0x34
    ] => Some((
      1222,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe4, 0xf0, 0x80, 0xe5, 0x24, 0x58, 0x50, 0xb2, 0xf2, 0x3f, 0x9a, 0xe2, 0xed, 0x59, 0xff, 0x55, 0xf4, 0x8b,
            0xb3, 0x79, 0xec, 0x32, 0x23, 0xb6, 0xad, 0x1d, 0xb9, 0xd2, 0x24, 0xf5, 0xb1, 0xf5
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
      0x11,
      0xfe,
      0x65,
      0xa6,
      0xca,
      0x10,
      0xd9,
      0x1e,
      0xea,
      0xe5,
      0x1c,
      0x93,
      0xe2,
      0xc1,
      0x72,
      0x03
    ] => Some((
      1223,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x73, 0x12, 0xfd, 0xa8, 0x90, 0x96, 0xf4, 0xac, 0x77, 0x90, 0x84, 0x8c, 0x10, 0x16, 0xbd, 0x83, 0x53, 0xdf,
            0x9a, 0xdf, 0x4b, 0x86, 0x67, 0x62, 0xc6, 0x1b, 0x88, 0xfe, 0xcc, 0xd4, 0xa4, 0x8a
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
      0xa9,
      0xf3,
      0x39,
      0x40,
      0x74,
      0xa1,
      0x91,
      0xe8,
      0xfb,
      0xd0,
      0xa6,
      0xf8,
      0x3d,
      0xdd,
      0x0a,
      0x33
    ] => Some((
      1224,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcb, 0x6c, 0xad, 0xa1, 0xe8, 0x4c, 0xff, 0x66, 0xde, 0xba, 0x19, 0xf0, 0x92, 0xe3, 0xde, 0xf9, 0xf6, 0x32,
            0xb8, 0x3c, 0xc2, 0x4a, 0x31, 0x44, 0x97, 0xb6, 0xb9, 0xf9, 0x13, 0x6f, 0x96, 0xe2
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
      0xbb,
      0xee,
      0x85,
      0x29,
      0x34,
      0x2e,
      0xdd,
      0x82,
      0x65,
      0x37,
      0x2f,
      0x5d,
      0xe5,
      0x6c,
      0x5d,
      0xdf
    ] => Some((
      1225,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe8, 0x9f, 0x04, 0xb3, 0x94, 0x1b, 0xff, 0x0d, 0xe4, 0xc8, 0x56, 0x45, 0x84, 0xdb, 0x5e, 0x80, 0xe5, 0xbe,
            0xd3, 0xcf, 0xcf, 0x9e, 0x89, 0xe0, 0x8b, 0xc4, 0xea, 0x41, 0xac, 0xe3, 0x49, 0x90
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
      0x90,
      0xdb,
      0x73,
      0xb3,
      0x2b,
      0x0f,
      0xbb,
      0xbc,
      0xe2,
      0xec,
      0xc7,
      0x51,
      0xe3,
      0x4b,
      0x09,
      0x06
    ] => Some((
      1226,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xee, 0xb4, 0x8b, 0x98, 0x85, 0xfd, 0xa3, 0xd3, 0x66, 0xae, 0x82, 0x9f, 0x00, 0x5a, 0x3b, 0x65, 0xd1, 0x03,
            0x2e, 0xfa, 0xa4, 0xdc, 0xa5, 0x75, 0x86, 0x02, 0xae, 0x4f, 0xd2, 0x32, 0x3c, 0x25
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
      0xcb,
      0xb0,
      0xda,
      0x1a,
      0x84,
      0x08,
      0xec,
      0x7f,
      0x86,
      0xe2,
      0xa3,
      0x04,
      0x7f,
      0xa5,
      0xbf,
      0x26
    ] => Some((
      1227,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4d, 0x42, 0xa8, 0x58, 0x6b, 0xfd, 0x34, 0x4a, 0x49, 0x42, 0x3b, 0x72, 0xb8, 0x51, 0x77, 0x30, 0x29, 0x88,
            0xcb, 0x98, 0xce, 0xe9, 0x9b, 0xde, 0x5d, 0x03, 0xb1, 0x0f, 0x85, 0xbb, 0xe6, 0x0c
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
      0xcb,
      0xb1,
      0x41,
      0x1a,
      0x64,
      0x5d,
      0xd0,
      0x6b,
      0xd6,
      0xe6,
      0xda,
      0xb9,
      0xd1,
      0x2f,
      0x10
    ] => Some((
      1228,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xba, 0x8c, 0x16, 0x63, 0x9a, 0x73, 0xf1, 0xc4, 0xdb, 0xc1, 0x46, 0x53, 0x52, 0x3e, 0xea, 0x6c, 0xee, 0x2a,
            0x45, 0xbe, 0xc4, 0x67, 0x10, 0x87, 0xd3, 0x0d, 0xc6, 0xa5, 0x44, 0x0f, 0x75, 0x8e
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
      0xd1,
      0x71,
      0x49,
      0x3a,
      0xdb,
      0xe0,
      0xb8,
      0x25,
      0x3c,
      0x47,
      0xa6,
      0x0a,
      0xd1,
      0x28,
      0x0e,
      0xfe
    ] => Some((
      1229,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xec, 0xc4, 0x0e, 0x0b, 0xa5, 0xb4, 0x7b, 0x4a, 0x22, 0x7c, 0xfb, 0x11, 0xd2, 0xb0, 0xe2, 0xd6, 0x1e, 0xd1,
            0x47, 0xed, 0xdb, 0x77, 0x78, 0xee, 0xeb, 0x18, 0x2d, 0xdc, 0xa7, 0xa4, 0xf1, 0xe7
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
      0x08,
      0xb8,
      0x1e,
      0xaf,
      0x5d,
      0x0e,
      0x7a,
      0x47,
      0xf6,
      0xb2,
      0xf7,
      0x7e,
      0x99,
      0x50,
      0x68,
      0x97
    ] => Some((
      1230,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5e, 0xd7, 0x1f, 0x78, 0xf0, 0x30, 0xca, 0x51, 0xfb, 0x9b, 0x1a, 0x8e, 0xd7, 0xdc, 0xf5, 0xe2, 0x83, 0xfa,
            0xe7, 0x2c, 0x3d, 0xef, 0x01, 0xda, 0x46, 0x9b, 0x82, 0x20, 0xac, 0x2a, 0xfe, 0x07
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
      0x73,
      0x56,
      0x45,
      0x59,
      0xef,
      0x91,
      0xa0,
      0xda,
      0xf6,
      0x0a,
      0x01,
      0xc0,
      0x11,
      0x8a,
      0x96,
      0x75
    ] => Some((
      1231,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6f, 0x11, 0xaf, 0xa3, 0xf0, 0xed, 0x6e, 0xfb, 0xa9, 0xac, 0x18, 0x7f, 0xb3, 0xcf, 0x9a, 0x16, 0xcb, 0x5a,
            0x3d, 0x23, 0xd1, 0x5a, 0x25, 0x37, 0x0a, 0xc9, 0x48, 0x17, 0x7c, 0xe8, 0x32, 0xfd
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
      0xb6,
      0x0b,
      0xbc,
      0x2b,
      0x01,
      0x71,
      0x85,
      0x59,
      0x0d,
      0x6e,
      0x30,
      0x26,
      0x8e,
      0x20,
      0x59,
      0xf5
    ] => Some((
      1232,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6e, 0x0f, 0x6f, 0xe1, 0xef, 0x69, 0xac, 0xdc, 0x07, 0x39, 0x59, 0x4c, 0x17, 0x8d, 0xc7, 0xaa, 0x92, 0xb3,
            0xec, 0xf4, 0xa9, 0x7f, 0x2e, 0xd7, 0x4d, 0x0f, 0x4e, 0x50, 0x4c, 0xf7, 0x3a, 0x14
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
      0xe5,
      0x6c,
      0x1d,
      0x4d,
      0x5d,
      0x4c,
      0x39,
      0xd3,
      0xb3,
      0xa0,
      0x4a,
      0xad,
      0x2e,
      0x1d,
      0x6f,
      0xcf
    ] => Some((
      1233,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xce, 0xb3, 0xea, 0x31, 0x76, 0xbe, 0x33, 0xab, 0xfd, 0x34, 0x63, 0x8b, 0x5e, 0x1e, 0xbc, 0x60, 0x2c, 0x5f,
            0xb8, 0xfd, 0x38, 0x0c, 0x9e, 0x05, 0xc4, 0x04, 0xb9, 0xf7, 0x6f, 0x9a, 0xb0, 0xa8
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
      0xac,
      0x2a,
      0x4a,
      0x7e,
      0x7f,
      0xd8,
      0xa2,
      0x64,
      0xe7,
      0x7a,
      0xf2,
      0xc6,
      0x26,
      0x98,
      0xe2
    ] => Some((
      1234,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb5, 0x1c, 0x81, 0xdb, 0x0e, 0x2a, 0xa5, 0x36, 0x97, 0xde, 0x52, 0x2e, 0x72, 0x79, 0x16, 0x31, 0xde, 0x41,
            0xfb, 0x03, 0xb7, 0xda, 0xfb, 0xb2, 0x99, 0x59, 0x99, 0xbe, 0x84, 0xdc, 0xfa, 0x62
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
      0x14,
      0x5f,
      0x62,
      0x75,
      0x4c,
      0x80,
      0xe1,
      0x99,
      0xb4,
      0xe7,
      0x6b,
      0x77,
      0x1c,
      0x5c,
      0x0f,
      0x80
    ] => Some((
      1235,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x32, 0x7d, 0xd3, 0x1d, 0xe1, 0x85, 0xd4, 0xc8, 0x54, 0x0d, 0xb7, 0x31, 0x30, 0x65, 0x9a, 0x5d, 0xfb, 0xb7,
            0x33, 0x95, 0xc1, 0xa9, 0x71, 0x2f, 0xc0, 0x8a, 0x5a, 0x0c, 0xd6, 0x22, 0xab, 0xdd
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
      0xb4,
      0x76,
      0x17,
      0x34,
      0x45,
      0x38,
      0x01,
      0x8c,
      0x31,
      0xa0,
      0x34,
      0x21,
      0x8c,
      0xe8,
      0x78,
      0x62
    ] => Some((
      1236,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x81, 0x82, 0xb5, 0xb3, 0x48, 0x60, 0x86, 0x86, 0x23, 0x40, 0xee, 0xea, 0x7c, 0xb9, 0xc0, 0x32, 0xc7, 0x29,
            0xa5, 0xb0, 0xfd, 0xba, 0xfe, 0x87, 0xc5, 0x1f, 0x83, 0x23, 0x85, 0x52, 0xc8, 0xdd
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
      0x04,
      0x75,
      0x81,
      0xe9,
      0x28,
      0x25,
      0x24,
      0xc6,
      0x04,
      0xe5,
      0x43,
      0x68,
      0x5e,
      0xd6,
      0x8e,
      0xd8
    ] => Some((
      1237,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x68, 0x6c, 0x57, 0x36, 0x4a, 0x45, 0x23, 0x2d, 0x22, 0xc7, 0xc7, 0xa6, 0xeb, 0xd0, 0x95, 0x54, 0x72, 0xca,
            0x63, 0x48, 0x55, 0xb8, 0x48, 0xcd, 0x80, 0xf9, 0xdc, 0xcd, 0x2c, 0xc0, 0x41, 0x17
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
      0xfc,
      0xfe,
      0x49,
      0xa3,
      0x3b,
      0xa5,
      0x21,
      0xd6,
      0xbb,
      0xbd,
      0x2d,
      0x92,
      0x75,
      0x2e,
      0xa0,
      0x14
    ] => Some((
      1238,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5c, 0xc4, 0x38, 0x1c, 0x74, 0x16, 0x35, 0x29, 0xd3, 0x4c, 0xe0, 0x25, 0xd7, 0x6f, 0xc3, 0xe4, 0x7a, 0xf6,
            0x7e, 0xae, 0x27, 0xe5, 0xa3, 0xb5, 0xac, 0x41, 0x5a, 0x9b, 0x54, 0xd3, 0xe0, 0x49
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
      0x9d,
      0x24,
      0x7f,
      0x91,
      0x06,
      0x75,
      0xcf,
      0x2f,
      0x98,
      0x38,
      0x96,
      0xa0,
      0x3a,
      0xee,
      0x8f
    ] => Some((
      1239,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe6, 0xd5, 0xe4, 0x40, 0xe1, 0x87, 0x41, 0xfd, 0x72, 0x13, 0xc5, 0x64, 0x04, 0xf3, 0xe9, 0xfe, 0xa3, 0xc8,
            0xed, 0x23, 0x71, 0x0c, 0x34, 0x3f, 0xff, 0x23, 0x76, 0x6d, 0x87, 0x2b, 0x3e, 0xdb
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
      0xe2,
      0xc6,
      0x56,
      0x6c,
      0x5e,
      0x28,
      0xc1,
      0xd2,
      0x52,
      0x08,
      0x42,
      0x0a,
      0x6d,
      0x08,
      0x6c,
      0x2d
    ] => Some((
      1240,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x34, 0x2a, 0x81, 0x83, 0xca, 0x4c, 0x2a, 0x53, 0x5c, 0xdd, 0xa4, 0x8d, 0xf0, 0x1c, 0x08, 0xfb, 0x4a, 0x67,
            0xfa, 0xe0, 0x07, 0x03, 0xd8, 0xa2, 0xa3, 0xc2, 0xb1, 0xa3, 0x75, 0xda, 0x4c, 0x72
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
      0xae,
      0xea,
      0x3a,
      0xd7,
      0x6b,
      0xa6,
      0xf1,
      0xf6,
      0x1d,
      0xe6,
      0x2b,
      0x8d,
      0x8e,
      0xcb,
      0xe8,
      0x61
    ] => Some((
      1241,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0b, 0xae, 0xb2, 0x36, 0x41, 0x1a, 0x57, 0xbb, 0x01, 0xeb, 0x11, 0x54, 0xe1, 0xb2, 0x2e, 0x17, 0x32, 0x56,
            0x7f, 0xf7, 0xbb, 0x02, 0x65, 0xde, 0x42, 0x31, 0x68, 0x75, 0x90, 0x36, 0x89, 0xf6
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
      0x6a,
      0x7d,
      0xb8,
      0x61,
      0x5f,
      0x4e,
      0xce,
      0x3f,
      0xfa,
      0xdd,
      0xf4,
      0xa5,
      0x52,
      0xd7,
      0x30
    ] => Some((
      1242,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x16, 0xdb, 0xb3, 0x65, 0xe8, 0xd7, 0x0d, 0x12, 0xae, 0x10, 0x9e, 0x0f, 0xd5, 0x83, 0xec, 0x35, 0x8c, 0x52,
            0xb4, 0x31, 0x1c, 0xd5, 0xb1, 0x2f, 0x90, 0x74, 0x6b, 0x5d, 0x7d, 0x99, 0x85, 0x6e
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
      0xf7,
      0xc8,
      0x74,
      0xee,
      0xc4,
      0x6a,
      0xc8,
      0x04,
      0x74,
      0x50,
      0x4e,
      0x06,
      0x32,
      0x34,
      0x16,
      0x6f
    ] => Some((
      1243,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x09, 0x99, 0xb0, 0x4b, 0x77, 0x21, 0x3c, 0x94, 0xf9, 0x48, 0xd4, 0x9e, 0xda, 0xd4, 0xd3, 0x74, 0xd9, 0xd0,
            0x2f, 0xf2, 0x18, 0xa3, 0x57, 0x0d, 0x0a, 0x40, 0x87, 0x09, 0xb8, 0xb8, 0xc7, 0x0d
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
      0x1a,
      0xd7,
      0xea,
      0x27,
      0xf0,
      0x2f,
      0xcf,
      0x69,
      0x70,
      0x56,
      0x87,
      0x73,
      0x7e,
      0xbc,
      0xbd,
      0xb1
    ] => Some((
      1244,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8f, 0xca, 0xa0, 0xd1, 0xb9, 0xbb, 0x7b, 0xd7, 0x89, 0x7b, 0x1b, 0x26, 0x38, 0x32, 0xb8, 0x26, 0xad, 0xe7,
            0x36, 0x8d, 0xa0, 0x2b, 0xf5, 0x0a, 0x11, 0x4d, 0xa9, 0x9d, 0x0e, 0xe3, 0xeb, 0xfa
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
      0x57,
      0xbd,
      0xfc,
      0x08,
      0xe0,
      0x27,
      0x37,
      0x27,
      0xa2,
      0x8c,
      0x32,
      0x02,
      0x7e,
      0x4b,
      0x57,
      0x75
    ] => Some((
      1245,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x02, 0x3e, 0xe3, 0xeb, 0xfc, 0x9f, 0xa0, 0x5a, 0x98, 0x62, 0x25, 0xf4, 0x7f, 0x33, 0xe7, 0xb2, 0x65, 0xb7,
            0x65, 0x59, 0xe9, 0x5e, 0x30, 0x50, 0xfd, 0x13, 0x80, 0x2b, 0x24, 0x1a, 0x24, 0xc5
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
      0xa9,
      0x68,
      0xad,
      0xc7,
      0x29,
      0xe1,
      0x8c,
      0x27,
      0x24,
      0x51,
      0x56,
      0xb6,
      0x00,
      0x90,
      0x22,
      0xe7
    ] => Some((
      1246,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9c, 0x28, 0x02, 0x1e, 0xce, 0x74, 0x75, 0x92, 0xa2, 0x91, 0xcc, 0x07, 0x1a, 0x0a, 0x6d, 0x4a, 0x8f, 0xe0,
            0xda, 0x78, 0x6c, 0x63, 0x66, 0x1d, 0xbf, 0xa6, 0x70, 0xaf, 0xdc, 0x9e, 0x4d, 0xe2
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
      0x60,
      0x92,
      0x47,
      0x13,
      0xe1,
      0x8c,
      0x0a,
      0x10,
      0x0b,
      0xc9,
      0x5e,
      0xbe,
      0xcd,
      0x9d,
      0x1c,
      0x1f
    ] => Some((
      1247,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb2, 0x20, 0x80, 0x4a, 0xfc, 0x01, 0xdc, 0x05, 0xc1, 0xcb, 0x84, 0xf6, 0xb3, 0xe3, 0xdb, 0x4c, 0x42, 0xa7,
            0xe8, 0x2b, 0xfa, 0x91, 0x42, 0xc1, 0x5b, 0x25, 0x1a, 0xa2, 0x38, 0xed, 0x03, 0xcf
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
    1216 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::framework::JobListInterface::get_job_28ed21252f(
        receiver as *mut crate::native::client::system::framework::JobListInterface,
        context,
        (check(args, 0, 11, 8)?)
          as *mut crate::native::client::system::framework::job_list_interface_members::JobDescriptor
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1217 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::framework::JobListInterface::get_task_count_b5c623340d(
        receiver as *mut crate::native::client::system::framework::JobListInterface,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    1218 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::framework::JobListInterface::prepare_53760e04a5(
        receiver as *mut crate::native::client::system::framework::JobListInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1219 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::framework::JobListInterface::wait_d7a69947e1(
        receiver as *mut crate::native::client::system::framework::JobListInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1220 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::system::framework::JobQueue::instance_6442f36829(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    1221 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::framework::Task::execute_666452b7ab(
        receiver as *mut crate::native::client::system::framework::Task,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1222 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::framework::task_manager_members::JobPool::wake_all_threads_65f520cffb(
        receiver as *mut crate::native::client::system::framework::task_manager_members::JobPool,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1223 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::ClipBoardInterface::apply_copy_staging_text_11fe65a6ca(
        receiver as *mut crate::native::client::system::input::ClipBoardInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1224 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::ClipBoardInterface::get_system_clipboard_text_a9f3394074(
        receiver as *mut crate::native::client::system::input::ClipBoardInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1225 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::ClipBoardInterface::set_copy_staging_text_bbee852934(
        receiver as *mut crate::native::client::system::input::ClipBoardInterface,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1226 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::ClipBoardInterface::write_to_system_clipboard_90db73b32b(
        receiver as *mut crate::native::client::system::input::ClipBoardInterface,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::system::string::Utf8String
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1227 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::system::input::Cursor::instance_cbb0da1a84(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    1228 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::system::input::InputDeviceManager::instance_66cbb1411a(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    1229 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::KeyboardDevice::process_keyboard_input_message_d171493adb(
        context,
        (check(args, 0, 11, 8)?) as isize,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 11, 8)?) as isize,
        (check(args, 3, 11, 8)?) as isize
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1230 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::KeyboardDeviceInterface::deinitialize_08b81eaf5d(
        receiver as *mut crate::native::client::system::input::KeyboardDeviceInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1231 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::KeyboardDeviceInterface::dtor_73564559ef(
        receiver as *mut crate::native::client::system::input::KeyboardDeviceInterface,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1232 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::KeyboardDeviceInterface::get_data_b60bbc2b01(
        receiver as *mut crate::native::client::system::input::KeyboardDeviceInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1233 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::KeyboardDeviceInterface::get_is_keyboard_connected_e56c1d4d5d(
        receiver as *mut crate::native::client::system::input::KeyboardDeviceInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1234 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::KeyboardDeviceInterface::initialize_1bac2a4a7e(
        receiver as *mut crate::native::client::system::input::KeyboardDeviceInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1235 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::KeyboardDeviceInterface::reset_state_145f62754c(
        receiver as *mut crate::native::client::system::input::KeyboardDeviceInterface,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1236 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::KeyboardDeviceInterface::update_b476173445(
        receiver as *mut crate::native::client::system::input::KeyboardDeviceInterface,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1237 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::MouseDevice::process_mouse_input_message_047581e928(
        context,
        (check(args, 0, 11, 8)?) as isize,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 11, 8)?) as isize
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1238 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::MouseDevice::schedule_cursor_move_fcfe49a33b(
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1239 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::MouseDeviceInterface::deinitialize_c09d247f91(
        receiver as *mut crate::native::client::system::input::MouseDeviceInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1240 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::MouseDeviceInterface::dtor_e2c6566c5e(
        receiver as *mut crate::native::client::system::input::MouseDeviceInterface,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1241 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::MouseDeviceInterface::get_data_aeea3ad76b(
        receiver as *mut crate::native::client::system::input::MouseDeviceInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1242 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::MouseDeviceInterface::initialize_106a7db861(
        receiver as *mut crate::native::client::system::input::MouseDeviceInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1243 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::MouseDeviceInterface::reset_state_f7c874eec4(
        receiver as *mut crate::native::client::system::input::MouseDeviceInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1244 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::MouseDeviceInterface::set_acquired_1ad7ea27f0(
        receiver as *mut crate::native::client::system::input::MouseDeviceInterface,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1245 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::MouseDeviceInterface::update_57bdfc08e0(
        receiver as *mut crate::native::client::system::input::MouseDeviceInterface,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1246 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::PadDeviceInterface::apply_force_feedback_a968adc729(
        receiver as *mut crate::native::client::system::input::PadDeviceInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1247 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::input::PadDeviceInterface::apply_settings_60924713e1(
        receiver as *mut crate::native::client::system::input::PadDeviceInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
