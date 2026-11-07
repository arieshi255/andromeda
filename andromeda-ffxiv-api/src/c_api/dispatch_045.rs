use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x1a,
      0xc6,
      0x24,
      0x9e,
      0xb1,
      0x56,
      0xc6,
      0x29,
      0x69,
      0x3e,
      0xe2,
      0xcf,
      0x70,
      0x6c,
      0xc7,
      0x85
    ] => Some((
      1440,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8e, 0x32, 0x43, 0x33, 0x8d, 0xc0, 0xa6, 0xd8, 0xd8, 0x0c, 0x4c, 0x0b, 0xfa, 0x51, 0xb6, 0x14, 0x62, 0x03,
            0xb3, 0x7c, 0xa1, 0xd8, 0x2a, 0xb4, 0x3a, 0x14, 0xfd, 0xa7, 0xe3, 0xf8, 0x48, 0x59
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
      0x2a,
      0x98,
      0xb8,
      0x47,
      0xe0,
      0x72,
      0x3a,
      0xa8,
      0xa3,
      0xaa,
      0x23,
      0x7a,
      0x04,
      0xea,
      0xc7
    ] => Some((
      1441,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x65, 0x91, 0xfb, 0xc2, 0x5d, 0xce, 0xf0, 0x24, 0x93, 0x12, 0x32, 0x8b, 0x9e, 0xa7, 0x55, 0x93, 0xec, 0xf5,
            0xc0, 0x46, 0x76, 0x8a, 0x34, 0xfc, 0x15, 0x96, 0x1e, 0xf2, 0x0c, 0x5d, 0xdf, 0xd4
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
      0xdc,
      0xb4,
      0xa7,
      0xd8,
      0x22,
      0x0d,
      0x0c,
      0xac,
      0xd2,
      0x6c,
      0xd5,
      0x2b,
      0xf1,
      0x18,
      0xc9,
      0x6a
    ] => Some((
      1442,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x23, 0xa5, 0x49, 0xbd, 0x07, 0x32, 0x6d, 0xc2, 0x8c, 0xbc, 0x49, 0x7d, 0x4d, 0xef, 0xdf, 0xd7, 0xcc, 0xd0,
            0xf1, 0xb4, 0x95, 0x88, 0x80, 0xba, 0x32, 0x81, 0x14, 0x99, 0x15, 0xda, 0xae, 0xb1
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
      0xde,
      0xe5,
      0x0e,
      0x72,
      0xf7,
      0x15,
      0x98,
      0xfd,
      0xe7,
      0x65,
      0x21,
      0xeb,
      0xeb,
      0x19,
      0xe0,
      0xd2
    ] => Some((
      1443,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xab, 0x9d, 0xe6, 0x93, 0x4b, 0x4f, 0xa7, 0x1c, 0x71, 0x6f, 0xa3, 0x79, 0xc5, 0xc9, 0x3f, 0x6b, 0x35, 0x24,
            0xc2, 0x73, 0xcf, 0x03, 0x55, 0x88, 0x8b, 0x75, 0x29, 0x4d, 0x4f, 0xd4, 0x63, 0x84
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
      0x70,
      0x05,
      0x0b,
      0x67,
      0xc8,
      0x88,
      0xfc,
      0xe3,
      0x06,
      0xa2,
      0xa8,
      0x33,
      0xf0,
      0x2a,
      0xc3
    ] => Some((
      1444,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1f, 0xb5, 0x9c, 0xb6, 0x4c, 0xe9, 0xbd, 0x00, 0x8e, 0x20, 0xc8, 0x69, 0x0c, 0x1b, 0xd3, 0x9b, 0x53, 0xf5,
            0xb1, 0x81, 0xc4, 0xbe, 0xd1, 0x0e, 0xa1, 0x31, 0xe7, 0x4e, 0xca, 0xb2, 0x8f, 0x9d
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
      0x2d,
      0x33,
      0x68,
      0x9f,
      0xb9,
      0x65,
      0x8c,
      0x13,
      0x83,
      0x68,
      0xd0,
      0xc9,
      0x72,
      0xaa,
      0xc9,
      0xd6
    ] => Some((
      1445,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbc, 0x61, 0xf3, 0x9c, 0x6a, 0xf6, 0xf2, 0x21, 0xed, 0x5f, 0x76, 0xf1, 0x88, 0xab, 0xd7, 0xc9, 0x1f, 0x18,
            0xfe, 0x81, 0x86, 0xec, 0x17, 0xd4, 0x49, 0x2c, 0x4e, 0xa3, 0xad, 0xec, 0x6e, 0x72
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
      0x54,
      0x32,
      0x6e,
      0x45,
      0xb7,
      0x28,
      0xe2,
      0x63,
      0x80,
      0x37,
      0xaf,
      0xb7,
      0x5d,
      0xff,
      0x20,
      0x8d
    ] => Some((
      1446,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6b, 0xf6, 0x58, 0xfa, 0x9c, 0x15, 0x36, 0x8a, 0xa0, 0x22, 0x0e, 0x8e, 0xe3, 0xf6, 0x06, 0xc1, 0xb5, 0xde,
            0xff, 0xf6, 0x2d, 0xcd, 0x8b, 0x97, 0x73, 0x25, 0x2f, 0x6b, 0x92, 0x3d, 0x8b, 0x08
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
      0x4a,
      0x6f,
      0x9e,
      0x79,
      0xc2,
      0xf3,
      0x43,
      0x7c,
      0x1f,
      0xde,
      0x19,
      0x81,
      0x04,
      0xbb,
      0x46,
      0x3c
    ] => Some((
      1447,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x10, 0xbe, 0x2e, 0x08, 0x87, 0xc1, 0xf0, 0xde, 0xde, 0x96, 0xec, 0x9a, 0x92, 0xaf, 0x75, 0xfe, 0xd5, 0x9b,
            0x3c, 0x95, 0x48, 0xd2, 0x4f, 0x0f, 0x43, 0x4c, 0x83, 0xc4, 0x9c, 0xc5, 0x0e, 0x76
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
      0x6b,
      0xda,
      0xe5,
      0xd9,
      0x31,
      0xda,
      0xb8,
      0xc6,
      0x8c,
      0x06,
      0xa0,
      0x73,
      0x8e,
      0x74,
      0xdc,
      0x00
    ] => Some((
      1448,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe7, 0x44, 0x9c, 0x2b, 0x9e, 0x94, 0x3a, 0x10, 0xb8, 0xf8, 0xbb, 0xeb, 0x90, 0x00, 0x5b, 0x07, 0x10, 0x60,
            0x08, 0xee, 0xcb, 0xd8, 0x04, 0xab, 0x64, 0x15, 0xa0, 0xaf, 0xb9, 0x2c, 0x5e, 0xeb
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
      0x69,
      0xe8,
      0x46,
      0x87,
      0x18,
      0x94,
      0x4f,
      0x09,
      0x3e,
      0x5b,
      0x62,
      0xab,
      0x01,
      0xe3,
      0x6d,
      0x6c
    ] => Some((
      1449,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb4, 0xce, 0xaf, 0x7e, 0x02, 0x15, 0xe0, 0x33, 0x0e, 0xc8, 0x2d, 0xf8, 0x8d, 0x0a, 0x4a, 0x3b, 0x8d, 0xf5,
            0x9b, 0xfa, 0x64, 0x8f, 0x79, 0x7f, 0xf4, 0x8e, 0x95, 0xf0, 0x69, 0xa9, 0x0d, 0xa3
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
      0x05,
      0x97,
      0xfb,
      0x96,
      0x7b,
      0x43,
      0x40,
      0xdb,
      0x5b,
      0x6b,
      0x0a,
      0x96,
      0xa0,
      0xff,
      0xf1,
      0xad
    ] => Some((
      1450,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x99, 0xfc, 0x1e, 0x72, 0x49, 0xbf, 0x00, 0x62, 0x5a, 0x91, 0x8a, 0xc9, 0x1f, 0x76, 0xbf, 0xe2, 0x40, 0x58,
            0xb2, 0xfb, 0x54, 0x75, 0x55, 0x97, 0x8f, 0xf2, 0x5f, 0x6e, 0x5f, 0xe8, 0x5d, 0xa6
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
      0x72,
      0xc1,
      0xa6,
      0x1e,
      0x82,
      0xda,
      0x8e,
      0x17,
      0x96,
      0x58,
      0xcb,
      0x95,
      0x24,
      0x56,
      0xd6
    ] => Some((
      1451,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x52, 0xa1, 0x45, 0xb8, 0xeb, 0x69, 0x55, 0xe4, 0x81, 0x93, 0xa9, 0xd5, 0x6c, 0x07, 0xbe, 0x5b, 0x2e, 0x4f,
            0x3a, 0xe0, 0x87, 0x0c, 0xb0, 0x94, 0xe5, 0x98, 0x76, 0xde, 0xf3, 0x64, 0xba, 0xf8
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
      0x91,
      0xc1,
      0xee,
      0x27,
      0x96,
      0x30,
      0xf2,
      0xa8,
      0xdc,
      0x56,
      0x02,
      0x47,
      0x7a,
      0x9f,
      0xfb,
      0xf8
    ] => Some((
      1452,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4d, 0x7c, 0x6e, 0xc1, 0x84, 0x67, 0x5d, 0x3e, 0x98, 0x91, 0xad, 0x29, 0x87, 0x05, 0x0c, 0x02, 0xf2, 0x8a,
            0xca, 0x8f, 0x15, 0x4b, 0xe6, 0xc6, 0x3a, 0xb5, 0x62, 0xcf, 0x65, 0xcf, 0xca, 0x53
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
      0x0b,
      0xd6,
      0x09,
      0xa3,
      0xa4,
      0x1e,
      0x23,
      0x28,
      0x5a,
      0x16,
      0x8d,
      0xb3,
      0x9f,
      0x9d,
      0x8d,
      0x1d
    ] => Some((
      1453,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2f, 0xb6, 0xdc, 0x85, 0x47, 0x85, 0x8d, 0x39, 0x89, 0x5c, 0x3b, 0xa5, 0x98, 0xf4, 0x15, 0xd9, 0x72, 0xc3,
            0x85, 0x9c, 0x6f, 0xa5, 0x4f, 0xcb, 0x1e, 0x87, 0x12, 0x85, 0xae, 0xbf, 0x5a, 0x03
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
      0x33,
      0x1f,
      0x1f,
      0x66,
      0x1b,
      0x24,
      0xbd,
      0x31,
      0x25,
      0x6e,
      0x4a,
      0x88,
      0x26,
      0x81,
      0xf6,
      0x95
    ] => Some((
      1454,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x90, 0xc0, 0x3f, 0x94, 0xa3, 0x86, 0x6b, 0x46, 0x04, 0x4b, 0x9c, 0x4c, 0x7a, 0xa6, 0x5a, 0xc7, 0x5d, 0xab,
            0x81, 0x80, 0x71, 0x30, 0x90, 0xf4, 0x1f, 0xaf, 0x94, 0x1e, 0xf4, 0x93, 0xa0, 0x79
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
      0x6e,
      0xda,
      0xc2,
      0x46,
      0x1e,
      0x1a,
      0x87,
      0xeb,
      0x69,
      0x49,
      0xc3,
      0x53,
      0xff,
      0xac,
      0xe6
    ] => Some((
      1455,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x55, 0x53, 0x02, 0xec, 0x0b, 0x9d, 0xd6, 0x15, 0x86, 0xaa, 0x3c, 0x3c, 0xec, 0x5c, 0x7a, 0x12, 0x74, 0xc4,
            0x56, 0xe5, 0x76, 0x34, 0x9f, 0xc4, 0x23, 0x71, 0x07, 0x4c, 0x0f, 0x98, 0x01, 0x00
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
      0xb3,
      0xfa,
      0xc3,
      0xe2,
      0xf5,
      0x13,
      0x07,
      0x3f,
      0xe3,
      0x68,
      0xa7,
      0x0a,
      0x35,
      0x28,
      0x06
    ] => Some((
      1456,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2d, 0xc0, 0x58, 0xa6, 0x9b, 0x88, 0xa0, 0xbf, 0x42, 0x69, 0x2d, 0x5f, 0x3b, 0xb5, 0xd0, 0xe0, 0xe0, 0xc2,
            0xb1, 0x7c, 0xb5, 0x67, 0x30, 0x28, 0xa8, 0xf3, 0xe0, 0xa9, 0x71, 0x3a, 0x80, 0xae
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
      0xe9,
      0x62,
      0x1b,
      0x32,
      0xc0,
      0x9e,
      0x00,
      0xfa,
      0x81,
      0xd1,
      0xaf,
      0xcf,
      0x81,
      0x1b,
      0x58
    ] => Some((
      1457,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x67, 0x45, 0xd0, 0x9c, 0x46, 0x39, 0x7c, 0xde, 0x08, 0xa2, 0x2b, 0x7d, 0xd0, 0x64, 0xc8, 0x35, 0x1f, 0xad,
            0xa2, 0x43, 0xae, 0x88, 0x25, 0x75, 0xe7, 0xb1, 0x31, 0xf7, 0x46, 0x1c, 0x1c, 0xca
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
      0xc0,
      0x08,
      0x1c,
      0xd8,
      0x1d,
      0x7d,
      0x1c,
      0xa2,
      0x54,
      0xb9,
      0xcd,
      0x1a,
      0xb9,
      0x93,
      0x8d
    ] => Some((
      1458,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x65, 0x04, 0xca, 0x6a, 0x51, 0x21, 0x49, 0x12, 0xd1, 0x5e, 0x65, 0x01, 0x2e, 0x6c, 0x88, 0x4e, 0xe5, 0x17,
            0x13, 0x21, 0x81, 0x6c, 0x92, 0xa5, 0x45, 0xfb, 0xc5, 0xc6, 0x61, 0x62, 0x37, 0xf3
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
      0x22,
      0x2c,
      0x45,
      0xf6,
      0xb3,
      0xbc,
      0x29,
      0x64,
      0x97,
      0xe8,
      0x00,
      0x18,
      0x93,
      0x15,
      0xc4
    ] => Some((
      1459,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfa, 0x96, 0xec, 0xd5, 0x3f, 0xa1, 0x71, 0xa9, 0xc2, 0x0a, 0x8a, 0x0f, 0x1b, 0xfb, 0x01, 0x7a, 0x00, 0xd9,
            0xff, 0xc7, 0x50, 0xbf, 0x56, 0x65, 0xf8, 0xbe, 0x0a, 0xcc, 0x63, 0x45, 0x05, 0x2f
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
      0x75,
      0xad,
      0x9d,
      0x68,
      0x7b,
      0xa2,
      0x4d,
      0x7e,
      0xd0,
      0xa2,
      0x6c,
      0xba,
      0xde,
      0x03,
      0x69,
      0xfc
    ] => Some((
      1460,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x92, 0xfa, 0x3b, 0x2d, 0x04, 0x59, 0xd6, 0x02, 0x31, 0xee, 0x28, 0x46, 0x5a, 0x7d, 0x5d, 0x97, 0xa9, 0x4a,
            0x15, 0xf1, 0x34, 0x09, 0x37, 0xa8, 0x86, 0x53, 0x8b, 0x3a, 0xc0, 0x31, 0x69, 0xe9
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
      0x3f,
      0x48,
      0x50,
      0xef,
      0xdc,
      0x08,
      0xac,
      0xd3,
      0x46,
      0xce,
      0xfe,
      0xb7,
      0x6e,
      0x83,
      0x7d,
      0x3f
    ] => Some((
      1461,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1a, 0x7d, 0x7b, 0x12, 0x9b, 0xbf, 0x8b, 0xdf, 0x55, 0x28, 0xf2, 0x5a, 0xab, 0x6e, 0x4c, 0xaa, 0xe5, 0x39,
            0x85, 0xf4, 0x88, 0xb5, 0x4f, 0x73, 0x22, 0x5f, 0xd4, 0xdf, 0x3c, 0xd8, 0xb8, 0x98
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
      0x7c,
      0x4d,
      0x42,
      0xe2,
      0x32,
      0x3b,
      0x1d,
      0x0d,
      0x29,
      0x8b,
      0x5b,
      0x81,
      0x4f,
      0xbf,
      0xe9,
      0x69
    ] => Some((
      1462,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd4, 0xdd, 0x64, 0x3d, 0x6b, 0x09, 0xb3, 0x75, 0xa5, 0x25, 0x4c, 0x7c, 0x48, 0x71, 0xa7, 0x5c, 0x2b, 0xa0,
            0x01, 0x31, 0xe3, 0x9f, 0x4a, 0xbe, 0xfd, 0x41, 0x28, 0xa2, 0xa1, 0x92, 0x1d, 0x73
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
      0xe5,
      0x83,
      0xb6,
      0x78,
      0x2d,
      0xfd,
      0x01,
      0xdd,
      0x66,
      0x16,
      0xd4,
      0x50,
      0xcd,
      0xbc,
      0x34,
      0x96
    ] => Some((
      1463,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8a, 0xbd, 0x4b, 0x4a, 0x0e, 0x1e, 0x2a, 0x91, 0x7a, 0xd0, 0x44, 0x0e, 0x4a, 0x05, 0x17, 0x2b, 0xc9, 0x8c,
            0x75, 0x5d, 0xb5, 0x52, 0x9f, 0x3e, 0xdd, 0xd3, 0x1d, 0x3b, 0x60, 0x02, 0xac, 0x8c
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
      0x78,
      0x1d,
      0x8f,
      0x62,
      0xf7,
      0x44,
      0x0c,
      0xe7,
      0x9f,
      0x89,
      0xd5,
      0xef,
      0xcb,
      0x3d,
      0x31,
      0xbd
    ] => Some((
      1464,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x66, 0x56, 0xe8, 0xb2, 0x65, 0x21, 0xe0, 0x83, 0xe4, 0x20, 0xf0, 0x3a, 0xb8, 0x8b, 0x04, 0xad, 0x32, 0x78,
            0x6e, 0x9d, 0xea, 0x34, 0xc6, 0xc4, 0x5f, 0x8f, 0x1b, 0x99, 0xf2, 0x64, 0xbe, 0x13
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
      0x24,
      0x73,
      0xdf,
      0xae,
      0x3c,
      0xce,
      0xf1,
      0xe4,
      0x1a,
      0x48,
      0xd5,
      0xc0,
      0xda,
      0xf4,
      0x63,
      0x07
    ] => Some((
      1465,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x51, 0x93, 0xe9, 0x12, 0xb0, 0xcd, 0x8f, 0x5f, 0xc2, 0x7f, 0x0a, 0xb9, 0xf8, 0x84, 0x7f, 0xaa, 0x01, 0x80,
            0x13, 0xa5, 0x54, 0xec, 0xcc, 0x91, 0xf3, 0x48, 0x2c, 0x60, 0x30, 0x0f, 0xac, 0xc9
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
      0x19,
      0x17,
      0x43,
      0x43,
      0x4b,
      0x53,
      0xdb,
      0xa7,
      0x62,
      0x6d,
      0x60,
      0xe1,
      0x5c,
      0x08,
      0x8b,
      0x42
    ] => Some((
      1466,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf3, 0xe8, 0xf9, 0x0d, 0x18, 0xa0, 0xa9, 0x26, 0x37, 0x63, 0x88, 0x0f, 0x64, 0x15, 0x2d, 0x1d, 0x6d, 0xd4,
            0xda, 0xa8, 0x5f, 0x01, 0x79, 0x72, 0x7c, 0xd0, 0x2b, 0x71, 0x07, 0x20, 0x2e, 0x31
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
      0x41,
      0x78,
      0x09,
      0x3b,
      0x70,
      0x29,
      0xbf,
      0xa4,
      0xd8,
      0x69,
      0xb5,
      0xba,
      0xd2,
      0xf9,
      0x04,
      0xbf
    ] => Some((
      1467,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x23, 0x96, 0xf3, 0x42, 0xd5, 0x87, 0x29, 0xba, 0x6a, 0x00, 0xd6, 0x52, 0xa7, 0xc5, 0x99, 0x0e, 0xee, 0x21,
            0x66, 0x3a, 0x17, 0xed, 0x73, 0xe9, 0xcf, 0xc7, 0xbe, 0xeb, 0x3a, 0x2b, 0xbd, 0x10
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
      0xb1,
      0x90,
      0x59,
      0xeb,
      0xb9,
      0x5c,
      0x42,
      0x09,
      0x30,
      0xe2,
      0xd2,
      0x00,
      0x61,
      0x30,
      0x18
    ] => Some((
      1468,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4b, 0x09, 0x6f, 0x63, 0x75, 0x0c, 0x5b, 0x29, 0xfc, 0xc4, 0xa9, 0xee, 0xb9, 0xad, 0xe2, 0x24, 0xb9, 0xbb,
            0x46, 0x11, 0x87, 0xf8, 0x5c, 0xfb, 0x22, 0xd7, 0xd1, 0x8f, 0xb2, 0x35, 0x9d, 0x0e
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
      0xbd,
      0xc5,
      0xba,
      0x85,
      0xb5,
      0xd5,
      0x24,
      0x75,
      0xa1,
      0x4d,
      0xbd,
      0x08,
      0xf5,
      0x95,
      0xbd,
      0x34
    ] => Some((
      1469,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7a, 0x92, 0x25, 0x24, 0xa4, 0xd7, 0x83, 0x97, 0xf3, 0x6c, 0x44, 0x3a, 0xb6, 0xb3, 0xf6, 0x83, 0x16, 0xb4,
            0x19, 0x0d, 0x46, 0x17, 0x1e, 0x61, 0x24, 0xdb, 0xcc, 0xea, 0xc1, 0xb2, 0x9b, 0x59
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
      0x2b,
      0x43,
      0x68,
      0x0c,
      0xea,
      0x64,
      0xda,
      0x01,
      0xe1,
      0x11,
      0xe8,
      0x16,
      0xf9,
      0xad,
      0x2c,
      0x7f
    ] => Some((
      1470,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0a, 0x60, 0x70, 0x54, 0x24, 0xb3, 0x8d, 0xf2, 0x71, 0x9a, 0x6c, 0x84, 0x7e, 0xb8, 0xfd, 0xed, 0x82, 0xb4,
            0x5c, 0x24, 0x47, 0x99, 0x09, 0xe0, 0x6f, 0x91, 0x72, 0xaa, 0x00, 0x75, 0xa6, 0x50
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
      0x5b,
      0x18,
      0x23,
      0x9b,
      0xca,
      0x47,
      0x9f,
      0xa8,
      0xe8,
      0x6e,
      0xd4,
      0x9a,
      0xb2,
      0xff,
      0xc2,
      0xfe
    ] => Some((
      1471,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x43, 0xdf, 0xea, 0x07, 0xca, 0xdd, 0x68, 0xe9, 0x50, 0x0e, 0x40, 0x73, 0xdc, 0x27, 0xab, 0xc4, 0xf0, 0xe4,
            0xec, 0x17, 0x6a, 0x5c, 0x62, 0xd2, 0xca, 0x5a, 0x47, 0xce, 0x45, 0x57, 0xb7, 0xcc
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
    1440 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentChatLog::link_item_1ac6249eb1(
        receiver as *mut crate::native::client::ui::agent::AgentChatLog,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1441 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentContentsFinder::open_regular_duty_7c2a98b847(
        receiver as *mut crate::native::client::ui::agent::AgentContentsFinder,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1442 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentContentsFinder::open_roulette_duty_dcb4a7d822(
        receiver as *mut crate::native::client::ui::agent::AgentContentsFinder,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1443 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentContentsFinder::refresh_dee50e72f7(
        receiver as *mut crate::native::client::ui::agent::AgentContentsFinder,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1444 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentContentsFinder::update_addon_6070050b67(
        receiver as *mut crate::native::client::ui::agent::AgentContentsFinder,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1445 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentContentsFinderInterface::get_max_received_reward_count_2d33689fb9(
        receiver as *mut crate::native::client::ui::agent::AgentContentsFinderInterface,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1446 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentContentsFinderInterface::get_received_reward_count_54326e45b7(
        receiver as *mut crate::native::client::ui::agent::AgentContentsFinderInterface,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1447 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentContentsFinderInterface::load_content_finder_condition_4a6f9e79c2(
        receiver as *mut crate::native::client::ui::agent::AgentContentsFinderInterface,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1448 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentContentsFinderInterface::load_content_roulette_6bdae5d931(
        receiver as *mut crate::native::client::ui::agent::AgentContentsFinderInterface,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1449 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentContentsFinderInterface::load_instance_content_69e8468718(
        receiver as *mut crate::native::client::ui::agent::AgentContentsFinderInterface,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1450 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentContentsFinderInterface::set_agent_0597fb967b(
        receiver as *mut crate::native::client::ui::agent::AgentContentsFinderInterface,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::agent::AgentInterface,
        (check(args, 1, 7, 64)?) as u64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1451 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentContext::add_context_menu_item2_db72c1a61e(
        receiver as *mut crate::native::client::ui::agent::AgentContext,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 5, 32)?) as u32,
        (check_bool(args, 2)?) as u8,
        (check_bool(args, 3)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1452 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentContext::add_menu_item2_91c1ee2796(
        receiver as *mut crate::native::client::ui::agent::AgentContext,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface,
        (check(args, 2, 8, 64)?) as i64,
        (check_bool(args, 3)?) as u8,
        (check_bool(args, 4)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1453 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentContext::clear_menu_0bd609a3a4(
        receiver as *mut crate::native::client::ui::agent::AgentContext,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1454 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentContext::open_context_menu_331f1f661b(
        receiver as *mut crate::native::client::ui::agent::AgentContext,
        context,
        (check_bool(args, 0)?) as u8,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1455 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentContext::open_context_menu_for_addon_266edac246(
        receiver as *mut crate::native::client::ui::agent::AgentContext,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1456 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentContext::open_sub_menu_82b3fac3e2(
        receiver as *mut crate::native::client::ui::agent::AgentContext,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1457 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentCutscene::open_skip_dialog_ade9621b32(
        receiver as *mut crate::native::client::ui::agent::AgentCutscene,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1458 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentDawn::register_for_duty_a9c0081cd8(
        receiver as *mut crate::native::client::ui::agent::AgentDawn,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1459 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentDawn::select_content_entry_ed222c45f6(
        receiver as *mut crate::native::client::ui::agent::AgentDawn,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1460 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentDawn::setup_default_party_75ad9d687b(
        receiver as *mut crate::native::client::ui::agent::AgentDawn,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1461 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentDawn::update_addon_3f4850efdc(
        receiver as *mut crate::native::client::ui::agent::AgentDawn,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1462 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyData::add_member_7c4d42e232(
        receiver as *mut crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyData,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 11, 8)?)
          as *mut crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1463 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyData::can_add_member_e583b6782d(
        receiver as *mut crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyData,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 11, 8)?)
          as *mut crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1464 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyData::clear_party_781d8f62f7(
        receiver as *mut crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyData,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1465 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyData::is_full_2473dfae3c(
        receiver as *mut crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyData,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1466 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyData::is_party_member_191743434b(
        receiver as *mut crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyData,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 11, 8)?) as *mut u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1467 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyData::remove_member_4178093b70(
        receiver as *mut crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyData,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1468 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentDawnInterface::play_voice_line_5fb19059eb(
        receiver as *mut crate::native::client::ui::agent::AgentDawnInterface,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1469 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentDawnStory::register_for_duty_bdc5ba85b5(
        receiver as *mut crate::native::client::ui::agent::AgentDawnStory,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1470 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentDawnStory::select_content_entry_2b43680cea(
        receiver as *mut crate::native::client::ui::agent::AgentDawnStory,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1471 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentDawnStory::setup_default_party_5b18239bca(
        receiver as *mut crate::native::client::ui::agent::AgentDawnStory,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
