use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x44,
      0x0f,
      0xcc,
      0x44,
      0x34,
      0xb7,
      0x80,
      0xeb,
      0xae,
      0xd0,
      0xd0,
      0x44,
      0x84,
      0x69,
      0x45,
      0x69
    ] => Some((
      1760,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xba, 0xe1, 0xbe, 0xb2, 0xb1, 0xab, 0x68, 0xeb, 0x31, 0x53, 0x9c, 0x6c, 0x42, 0xda, 0x92, 0x35, 0x91, 0x60,
            0x23, 0x25, 0xa0, 0x64, 0xf8, 0xaa, 0x07, 0xb9, 0xb2, 0x77, 0xff, 0xd1, 0x15, 0xab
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
      0x10,
      0xdf,
      0x00,
      0x74,
      0xcd,
      0x47,
      0xa2,
      0x29,
      0x96,
      0xd5,
      0x9f,
      0x84,
      0xa5,
      0x12,
      0x1b,
      0x7e
    ] => Some((
      1761,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8e, 0x45, 0xc3, 0xf3, 0xbc, 0xc9, 0xc7, 0x1e, 0xff, 0x7d, 0x95, 0xd9, 0xd7, 0x50, 0x57, 0xd8, 0x80, 0x46,
            0x5c, 0xac, 0x22, 0x18, 0xb2, 0xf5, 0x5f, 0xba, 0x1d, 0x5e, 0x66, 0x74, 0x4c, 0xcf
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
      0x3b,
      0x6e,
      0x3e,
      0x2c,
      0x49,
      0x53,
      0xe7,
      0xa3,
      0x73,
      0xaf,
      0xb5,
      0x64,
      0x39,
      0xbf,
      0xf4,
      0x24
    ] => Some((
      1762,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5c, 0xa9, 0x19, 0xe0, 0x7d, 0x8e, 0x6d, 0xe0, 0xf0, 0x20, 0xf1, 0xf6, 0xc6, 0x7b, 0x6f, 0x8d, 0x6c, 0xd7,
            0xbb, 0x8d, 0xc4, 0x58, 0x51, 0xd2, 0x90, 0x39, 0x70, 0xf2, 0xea, 0x09, 0x18, 0x52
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
      0x16,
      0x76,
      0xdc,
      0x23,
      0x0e,
      0xa5,
      0x7f,
      0xef,
      0x71,
      0x23,
      0xb1,
      0x52,
      0x64,
      0x9c,
      0xc9,
      0x65
    ] => Some((
      1763,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6a, 0xa7, 0x76, 0x21, 0x13, 0xda, 0x78, 0xdd, 0xb1, 0x29, 0xec, 0x66, 0x1a, 0x54, 0x05, 0x35, 0xed, 0x24,
            0x6c, 0x9a, 0x78, 0x63, 0x95, 0xb2, 0x64, 0xca, 0x1e, 0x86, 0x32, 0x68, 0x5c, 0x66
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
      0xc0,
      0x51,
      0x52,
      0x91,
      0x92,
      0xad,
      0x16,
      0xaf,
      0x8d,
      0x9a,
      0x51,
      0xe0,
      0x19,
      0x14,
      0x15,
      0x24
    ] => Some((
      1764,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x05, 0xb5, 0x45, 0x12, 0xd0, 0x8e, 0xd3, 0xe1, 0x1e, 0x51, 0x93, 0x62, 0xbd, 0x87, 0xa5, 0xcf, 0xcd, 0x81,
            0x83, 0xa3, 0x48, 0x8a, 0xd8, 0x01, 0xc3, 0xe8, 0x19, 0xf9, 0x91, 0xe8, 0x18, 0x4d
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
      0x9e,
      0x4f,
      0x1b,
      0xb7,
      0x70,
      0xb5,
      0x4b,
      0x66,
      0xba,
      0x22,
      0x42,
      0x13,
      0x18,
      0x1b,
      0x9e,
      0xce
    ] => Some((
      1765,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0f, 0x6c, 0xa2, 0xdb, 0x9e, 0x66, 0xc0, 0xed, 0xe7, 0x45, 0x56, 0x93, 0x57, 0x30, 0x83, 0x1a, 0x39, 0x31,
            0x66, 0xc9, 0xab, 0xaf, 0xe9, 0x17, 0x1f, 0xee, 0x39, 0xeb, 0xa3, 0xbd, 0xef, 0x6b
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
      0x79,
      0x36,
      0xdc,
      0x78,
      0x3f,
      0x09,
      0xc6,
      0x41,
      0x7c,
      0x00,
      0x5b,
      0x99,
      0xe1,
      0x90,
      0xbd,
      0x2e
    ] => Some((
      1766,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd4, 0x88, 0xb9, 0x4f, 0x21, 0xd5, 0xf6, 0x97, 0x0a, 0xe6, 0x9e, 0x6f, 0xf4, 0x85, 0x24, 0x9e, 0xb2, 0x7b,
            0xda, 0x5b, 0xbe, 0xfe, 0x3c, 0x07, 0x74, 0x02, 0x83, 0x89, 0xea, 0xd2, 0xcd, 0x2c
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
      0x9b,
      0xf6,
      0x57,
      0x9b,
      0xa9,
      0xd5,
      0x75,
      0xee,
      0x9d,
      0xf8,
      0xc9,
      0x0a,
      0x6b,
      0xf0,
      0xeb,
      0xac
    ] => Some((
      1767,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x36, 0x78, 0x83, 0xc7, 0x12, 0xbd, 0xae, 0xda, 0x53, 0x29, 0x66, 0x1a, 0x56, 0x42, 0x66, 0x7b, 0xca, 0x58,
            0xce, 0x23, 0x09, 0xab, 0xba, 0x63, 0xb1, 0xb6, 0x75, 0xb4, 0xee, 0xf1, 0x9c, 0xa4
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
      0xfe,
      0xc8,
      0x80,
      0x01,
      0x18,
      0x34,
      0x19,
      0x2d,
      0xec,
      0x29,
      0x1f,
      0xbd,
      0x71,
      0xcc,
      0xde
    ] => Some((
      1768,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x06, 0x9c, 0xc1, 0x68, 0x53, 0x99, 0x3f, 0x80, 0x49, 0x31, 0x84, 0x92, 0x70, 0xc0, 0x4a, 0x1d, 0xff, 0xea,
            0xe1, 0x36, 0x2c, 0xa7, 0x1c, 0x1c, 0xc1, 0x06, 0x7b, 0x5d, 0x1d, 0xc6, 0x0a, 0x53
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
      0x46,
      0xfc,
      0xde,
      0x66,
      0x9e,
      0xe7,
      0x73,
      0xf7,
      0xa7,
      0x2b,
      0x7a,
      0xbc,
      0x50,
      0x36,
      0xcd,
      0xca
    ] => Some((
      1769,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xae, 0x15, 0x83, 0x1d, 0xdb, 0x14, 0x01, 0xeb, 0xf2, 0x78, 0xd4, 0xc7, 0x8b, 0x53, 0xc9, 0x44, 0x01, 0xcc,
            0x75, 0xe3, 0x30, 0x28, 0x6b, 0x7d, 0x91, 0xb8, 0xbb, 0x9c, 0xfc, 0x47, 0x96, 0xe7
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
      0xb5,
      0x33,
      0xb4,
      0x38,
      0x4b,
      0x58,
      0x61,
      0xba,
      0x50,
      0x6e,
      0x98,
      0xa4,
      0xfc,
      0x26,
      0x2e,
      0x02
    ] => Some((
      1770,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa8, 0xe9, 0x45, 0xdb, 0x73, 0xc7, 0x7e, 0xc9, 0x47, 0xbf, 0x2e, 0xfb, 0x7b, 0xea, 0x67, 0x2c, 0x58, 0x90,
            0x8e, 0xaa, 0xac, 0x13, 0x47, 0xa5, 0x74, 0xcb, 0x7f, 0xf5, 0xdb, 0x14, 0x26, 0xe5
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
      0x42,
      0xc2,
      0x07,
      0xe1,
      0xc9,
      0x04,
      0x7f,
      0x2f,
      0xe0,
      0xcd,
      0xe9,
      0x59,
      0x36,
      0x3e,
      0x6d,
      0x0f
    ] => Some((
      1771,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xaf, 0xa8, 0xa5, 0xc0, 0x79, 0xb3, 0x5e, 0x88, 0x0e, 0x7e, 0x1e, 0x20, 0xaa, 0x80, 0x30, 0xdf, 0x1b, 0x12,
            0x7f, 0x68, 0xcd, 0x56, 0xe7, 0x87, 0x09, 0x0a, 0xdd, 0x2a, 0x62, 0x39, 0xa0, 0x96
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
      0x0a,
      0xd8,
      0x90,
      0x2f,
      0x3f,
      0xae,
      0x79,
      0x94,
      0x3f,
      0x01,
      0xbd,
      0x3d,
      0xcb,
      0xad,
      0xdb,
      0x75
    ] => Some((
      1772,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xca, 0xba, 0x31, 0x2a, 0xb5, 0xfd, 0xad, 0xc6, 0x1f, 0xf4, 0xd6, 0x64, 0x5e, 0xc0, 0xd7, 0xa7, 0x83, 0x7a,
            0x95, 0xbc, 0x3b, 0xad, 0xdb, 0x44, 0xf9, 0x90, 0x63, 0x5d, 0x7b, 0xe3, 0x4a, 0x85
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
      0x82,
      0x7b,
      0x74,
      0xcc,
      0x7a,
      0xf6,
      0x96,
      0x21,
      0x2e,
      0xcd,
      0x38,
      0xa6,
      0xb7,
      0xc1,
      0x66,
      0x7b
    ] => Some((
      1773,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x11, 0xa1, 0x79, 0xc8, 0x1c, 0x6b, 0x8d, 0x0b, 0xcb, 0x12, 0x0b, 0xcf, 0xfd, 0x8d, 0xe1, 0xa2, 0xc2, 0xcb,
            0x1d, 0x10, 0x75, 0x23, 0xee, 0x9d, 0xe8, 0x5a, 0x73, 0xea, 0xa1, 0x7c, 0x25, 0xc5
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
      0xcb,
      0x0f,
      0x97,
      0x67,
      0xaa,
      0x97,
      0x7f,
      0x84,
      0xe9,
      0x09,
      0xc2,
      0xa2,
      0xed,
      0xe5,
      0x53,
      0xaa
    ] => Some((
      1774,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4f, 0xfd, 0x33, 0x3e, 0xc6, 0xd9, 0x9a, 0xfe, 0xfa, 0x95, 0x1a, 0xaa, 0x77, 0xcd, 0x3c, 0x0c, 0x6d, 0x3c,
            0x2f, 0x96, 0x8f, 0xdc, 0xe2, 0x5d, 0xc1, 0xa1, 0x6d, 0x7e, 0xde, 0x66, 0x3e, 0x22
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
      0x41,
      0x88,
      0x01,
      0x98,
      0x35,
      0x45,
      0xb6,
      0x55,
      0xdb,
      0x70,
      0x9c,
      0x38,
      0x4d,
      0xe7,
      0xc5,
      0x65
    ] => Some((
      1775,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x47, 0xeb, 0xb2, 0x83, 0xe6, 0x7c, 0xa1, 0xc0, 0x36, 0x71, 0x39, 0xbe, 0x7b, 0x1a, 0xc5, 0xb8, 0xaa, 0xd5,
            0xaf, 0xd1, 0x18, 0x40, 0x1c, 0x56, 0xb1, 0xda, 0x59, 0x51, 0xba, 0x34, 0x36, 0x45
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
      0x29,
      0xab,
      0x7c,
      0x61,
      0x70,
      0x98,
      0x07,
      0xe0,
      0xd3,
      0x5e,
      0x2a,
      0xea,
      0xa6,
      0x23,
      0xda,
      0xb0
    ] => Some((
      1776,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x50, 0x33, 0x79, 0x15, 0x1a, 0x91, 0xed, 0x2e, 0xef, 0xb3, 0xbb, 0x61, 0x32, 0xf1, 0xf0, 0xf9, 0xd4, 0x67,
            0xb6, 0x2a, 0x87, 0x98, 0x54, 0xb2, 0x3f, 0xc5, 0x88, 0xde, 0xdc, 0x7b, 0xda, 0x6b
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
      0xf7,
      0xcb,
      0x86,
      0x7b,
      0x3a,
      0xa3,
      0xf8,
      0xb3,
      0xaa,
      0xaf,
      0xfa,
      0x50,
      0xce,
      0x60,
      0xbc,
      0xe1
    ] => Some((
      1777,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x69, 0xf3, 0x42, 0x82, 0x4e, 0xd4, 0x1b, 0xc8, 0x32, 0x00, 0xbb, 0x76, 0x01, 0xaa, 0xc0, 0x3d, 0x2b, 0x5f,
            0x92, 0xe4, 0xe3, 0x88, 0x5f, 0x0a, 0x1b, 0xf6, 0x6b, 0xda, 0xf4, 0xfc, 0x5f, 0x73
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
      0x93,
      0x60,
      0xba,
      0x92,
      0xdb,
      0x92,
      0x24,
      0xc8,
      0x48,
      0x11,
      0xaf,
      0xd7,
      0xfe,
      0xb5,
      0x16,
      0x45
    ] => Some((
      1778,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe6, 0xf5, 0xa8, 0x1b, 0x4d, 0x9f, 0x2f, 0x27, 0xff, 0x9a, 0x8f, 0xd0, 0x43, 0x64, 0x5a, 0xf3, 0x35, 0x9e,
            0xfe, 0x40, 0x9d, 0x1a, 0x9f, 0x05, 0xf6, 0x1e, 0x0a, 0x3e, 0x9c, 0x98, 0x07, 0x51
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
      0x4d,
      0x48,
      0x6b,
      0xb3,
      0x02,
      0xe4,
      0x35,
      0xb0,
      0xb2,
      0xc1,
      0xf3,
      0x0c,
      0xfe,
      0x93,
      0x2e,
      0xbd
    ] => Some((
      1779,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xec, 0xcf, 0x23, 0x34, 0x8d, 0x1a, 0x24, 0xe3, 0x29, 0xfe, 0x4d, 0xb6, 0x96, 0xb7, 0x8e, 0x86, 0xc7, 0x29,
            0x98, 0xa3, 0xbd, 0x9e, 0x95, 0xa2, 0xc1, 0x5a, 0x99, 0xe7, 0x4b, 0x2e, 0x47, 0x5d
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
      0x53,
      0xd8,
      0x6c,
      0xd5,
      0x6c,
      0xf0,
      0x92,
      0x56,
      0x38,
      0xc7,
      0x1e,
      0xd5,
      0x26,
      0xcb,
      0xcf,
      0x19
    ] => Some((
      1780,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2d, 0x12, 0x59, 0x27, 0xb2, 0x9d, 0x8e, 0xb1, 0x3c, 0x7b, 0x25, 0x90, 0xc1, 0x1b, 0xf7, 0x0a, 0x84, 0x0b,
            0x35, 0x7f, 0xf1, 0x4d, 0x2d, 0x85, 0x53, 0x8e, 0x87, 0x81, 0xc8, 0xd2, 0x67, 0xa7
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
      0x07,
      0x94,
      0x74,
      0x62,
      0x8d,
      0x9e,
      0xf6,
      0xca,
      0x7d,
      0x2c,
      0xe5,
      0xc5,
      0x36,
      0x6c,
      0xa7,
      0x8a
    ] => Some((
      1781,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd3, 0x63, 0xe7, 0xa5, 0x02, 0xb0, 0xd0, 0x06, 0x79, 0x4b, 0x24, 0xcc, 0x56, 0x55, 0x6f, 0x8e, 0x6d, 0x32,
            0xf5, 0x5b, 0x2f, 0xa8, 0xf2, 0x58, 0x89, 0x89, 0x68, 0x63, 0x3f, 0x7c, 0x64, 0x21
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
      0x32,
      0x03,
      0x4b,
      0x42,
      0xd8,
      0xec,
      0xf6,
      0x2d,
      0xcd,
      0x8f,
      0xf8,
      0x1f,
      0x30,
      0x96,
      0x6b,
      0xd3
    ] => Some((
      1782,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x27, 0xfa, 0x6a, 0x5d, 0x37, 0xcb, 0x89, 0xdb, 0x8d, 0xd4, 0xb5, 0xd8, 0xa0, 0x99, 0x04, 0x79, 0x0a, 0xc9,
            0xf3, 0x0f, 0x88, 0x4f, 0x9d, 0xb2, 0xe6, 0xd5, 0x57, 0xcf, 0xb1, 0x02, 0x85, 0x7d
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
      0x18,
      0x2d,
      0x36,
      0x83,
      0x12,
      0x29,
      0xc8,
      0xb1,
      0x63,
      0x03,
      0x42,
      0xae,
      0x0b,
      0x7f,
      0xb7,
      0x73
    ] => Some((
      1783,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4d, 0xdb, 0x72, 0x20, 0x37, 0xcd, 0x95, 0x9e, 0xe5, 0x7a, 0xc2, 0x96, 0xe3, 0x0b, 0x1f, 0xef, 0x15, 0x18,
            0x27, 0x1c, 0xba, 0x14, 0x16, 0x45, 0x86, 0xb6, 0xc9, 0x23, 0x75, 0x52, 0xe7, 0x9e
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
      0x18,
      0xed,
      0x6d,
      0x52,
      0x99,
      0x66,
      0xca,
      0xd4,
      0x55,
      0x69,
      0xd8,
      0xbd,
      0x43,
      0xc9,
      0xe0
    ] => Some((
      1784,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x38, 0x5d, 0x17, 0xaf, 0x8a, 0xd9, 0x4a, 0xc4, 0x3f, 0x4d, 0xfe, 0xb8, 0x1e, 0x7d, 0x81, 0x37, 0xca, 0x50,
            0x23, 0x91, 0x17, 0xb4, 0xef, 0xc4, 0x9a, 0x47, 0xb6, 0x39, 0xc2, 0xe0, 0xa6, 0x9e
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
      0x40,
      0x24,
      0x2c,
      0x15,
      0xc8,
      0xb0,
      0xff,
      0x6a,
      0x77,
      0xc9,
      0xcb,
      0x1c,
      0xa1,
      0x96,
      0xd5,
      0x1a
    ] => Some((
      1785,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5d, 0x1e, 0x38, 0x19, 0xce, 0xc9, 0x45, 0x80, 0xce, 0xdc, 0x56, 0x9e, 0x70, 0x65, 0xc4, 0xa7, 0xea, 0xab,
            0x5e, 0x07, 0xb8, 0xc0, 0x38, 0x06, 0xf3, 0xc4, 0x65, 0x39, 0xaf, 0x5c, 0x51, 0x69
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
      0x72,
      0x56,
      0xfa,
      0xbb,
      0x81,
      0x2e,
      0xdf,
      0x93,
      0x12,
      0xaa,
      0xe6,
      0x1c,
      0x07,
      0x2a,
      0x62,
      0xb1
    ] => Some((
      1786,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xda, 0x96, 0x42, 0xe9, 0xb8, 0xc9, 0x8b, 0x4b, 0xfe, 0x58, 0x9b, 0x95, 0x7a, 0x3f, 0x33, 0xd9, 0xa0, 0x92,
            0xa7, 0x42, 0x71, 0x18, 0xd4, 0x9f, 0xcd, 0xb9, 0xa9, 0x8e, 0x92, 0xdd, 0xb1, 0x77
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
      0x2f,
      0xd6,
      0xa3,
      0x1b,
      0x86,
      0xef,
      0xf3,
      0xbb,
      0xe1,
      0x0d,
      0x4a,
      0xe1,
      0x10,
      0xf1,
      0x66,
      0xce
    ] => Some((
      1787,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb7, 0x46, 0x95, 0x64, 0x8b, 0x1c, 0x80, 0x3c, 0x04, 0x64, 0x42, 0xae, 0x95, 0x9f, 0x33, 0x9d, 0x46, 0xfd,
            0x52, 0x22, 0xf6, 0x3e, 0xc0, 0x17, 0xd3, 0xf2, 0x7d, 0xd8, 0x4b, 0x55, 0xd9, 0x85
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
      0x30,
      0x1a,
      0xed,
      0x00,
      0xce,
      0xd9,
      0x90,
      0x99,
      0x05,
      0x4f,
      0x79,
      0xe3,
      0xc9,
      0x37,
      0xb1,
      0xdd
    ] => Some((
      1788,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8e, 0x03, 0x17, 0x3b, 0x95, 0x5a, 0x3f, 0x66, 0xbb, 0x67, 0x48, 0xc7, 0x28, 0xda, 0x97, 0x01, 0xfe, 0x15,
            0xde, 0xf8, 0xaa, 0x13, 0xa2, 0x6a, 0x61, 0xc9, 0x59, 0xdc, 0xe1, 0x7b, 0x96, 0x58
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
      0x68,
      0x1c,
      0xb2,
      0xc0,
      0xdc,
      0xd8,
      0x91,
      0xc6,
      0x0f,
      0x81,
      0xaf,
      0xc8,
      0xe3,
      0xa1,
      0xce,
      0x7b
    ] => Some((
      1789,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xaf, 0x6c, 0x72, 0x3b, 0x8c, 0x5d, 0x7e, 0xf0, 0x70, 0xb8, 0xe3, 0x28, 0xc4, 0xe4, 0xe4, 0x4f, 0xd1, 0xbc,
            0x50, 0xd0, 0x9e, 0x15, 0xb0, 0x8b, 0xdb, 0xc3, 0x5a, 0x30, 0xe1, 0x2e, 0x0c, 0x75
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
      0x8f,
      0x01,
      0x68,
      0x5b,
      0xac,
      0x12,
      0x1d,
      0x4f,
      0x5d,
      0x7d,
      0xd6,
      0xb5,
      0x2e,
      0xda,
      0xa4
    ] => Some((
      1790,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x73, 0xe6, 0xc5, 0x6d, 0x1e, 0xfc, 0xd9, 0x76, 0xb5, 0x9f, 0x42, 0x31, 0x27, 0x7f, 0x85, 0xe5, 0x6f, 0x31,
            0x3c, 0x8e, 0x0c, 0x8b, 0x02, 0x95, 0x1f, 0x63, 0xc0, 0x6b, 0x03, 0xd3, 0x4a, 0x57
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
      0x52,
      0x84,
      0x11,
      0xce,
      0xb6,
      0xe4,
      0x2f,
      0xe7,
      0x67,
      0x3b,
      0xe1,
      0xcc,
      0x89,
      0xf0,
      0xce,
      0xd9
    ] => Some((
      1791,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4e, 0x56, 0x59, 0xda, 0xd9, 0xc5, 0x0d, 0x1e, 0x2c, 0x15, 0xc0, 0xc3, 0x1e, 0x51, 0x8f, 0x72, 0x60, 0x9a,
            0xf5, 0x01, 0x9a, 0x7a, 0xd5, 0x58, 0x59, 0x2b, 0xcc, 0x94, 0xdd, 0xfc, 0x9f, 0xc8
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
    1760 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::BannerHelper::request_current_chara_card_440fcc4434(
        receiver as *mut crate::native::client::ui::misc::BannerHelper,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1761 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::BannerHelper::send_banner_data_10df0074cd(
        receiver as *mut crate::native::client::ui::misc::BannerHelper,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::ui::BannerData
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1762 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::BannerModule::create_banner_3b6e3e2c49(
        receiver as *mut crate::native::client::ui::misc::BannerModule,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1763 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::BannerModule::delete_banner_1676dc230e(
        receiver as *mut crate::native::client::ui::misc::BannerModule,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1764 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::BannerModule::get_banner_by_id_c051529192(
        receiver as *mut crate::native::client::ui::misc::BannerModule,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1765 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::BannerModule::get_banner_id_by_banner_index_9e4f1bb770(
        receiver as *mut crate::native::client::ui::misc::BannerModule,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1766 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::BannerModule::get_next_id_7936dc783f(
        receiver as *mut crate::native::client::ui::misc::BannerModule,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1767 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::BannerModuleEntry::equal_to_9bf6579ba9(
        receiver as *mut crate::native::client::ui::misc::BannerModuleEntry,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::misc::BannerModuleEntry
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1768 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CatalogSearchBookmarkModule::add_to_wishlist_ddfec88001(
        receiver as *mut crate::native::client::ui::misc::CatalogSearchBookmarkModule,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1769 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CatalogSearchBookmarkModule::remove_from_wishlist_46fcde669e(
        receiver as *mut crate::native::client::ui::misc::CatalogSearchBookmarkModule,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1770 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaView::ctor_b533b4384b(
        receiver as *mut crate::native::client::ui::misc::CharaView,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1771 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaView::dtor_42c207e1c9(
        receiver as *mut crate::native::client::ui::misc::CharaView,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1772 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaView::get_character_0ad8902f3f(
        receiver as *mut crate::native::client::ui::misc::CharaView,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1773 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaView::initialize_827b74cc7a(
        receiver as *mut crate::native::client::ui::misc::CharaView,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::agent::AgentInterface,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 11, 8)?) as isize
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1774 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaView::on_ready_cb0f9767aa(
        receiver as *mut crate::native::client::ui::misc::CharaView,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1775 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaView::release_4188019835(
        receiver as *mut crate::native::client::ui::misc::CharaView,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1776 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaView::render_29ab7c6170(
        receiver as *mut crate::native::client::ui::misc::CharaView,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1777 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaView::reset_positions_f7cb867b3a(
        receiver as *mut crate::native::client::ui::misc::CharaView,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1778 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaView::set_camera_distance_9360ba92db(
        receiver as *mut crate::native::client::ui::misc::CharaView,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1779 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaView::set_camera_x_and_y_4d486bb302(
        receiver as *mut crate::native::client::ui::misc::CharaView,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32),
        f32::from_bits((check(args, 1, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1780 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaView::set_camera_yaw_and_pitch_53d86cd56c(
        receiver as *mut crate::native::client::ui::misc::CharaView,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32),
        f32::from_bits((check(args, 1, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1781 => {
      if args.len() != 6 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaView::set_item_slot_data_079474628d(
        receiver as *mut crate::native::client::ui::misc::CharaView,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 1, 8)?) as u8,
        (check(args, 3, 1, 8)?) as u8,
        (check(args, 4, 5, 32)?) as u32,
        (check_bool(args, 5)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1782 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaView::set_model_data_32034b42d8(
        receiver as *mut crate::native::client::ui::misc::CharaView,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::misc::CharaViewModelData
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1783 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaView::toggle_draw_weapon_182d368312(
        receiver as *mut crate::native::client::ui::misc::CharaView,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1784 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaView::unequip_gear_d018ed6d52(
        receiver as *mut crate::native::client::ui::misc::CharaView,
        context,
        (check_bool(args, 0)?) as u8,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1785 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaView::update_40242c15c8(
        receiver as *mut crate::native::client::ui::misc::CharaView,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::game::character::Character
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1786 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewCharacterData::ctor_7256fabb81(
        receiver as *mut crate::native::client::ui::misc::CharaViewCharacterData,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1787 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewCharacterData::import_local_player_equipment_2fd6a31b86(
        receiver as *mut crate::native::client::ui::misc::CharaViewCharacterData,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1788 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewModelData::copy_from_character_301aed00ce(
        receiver as *mut crate::native::client::ui::misc::CharaViewModelData,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::character::Character
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1789 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewPortrait::apply_camera_positions_681cb2c0dc(
        receiver as *mut crate::native::client::ui::misc::CharaViewPortrait,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1790 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewPortrait::ctor_2d8f01685b(
        receiver as *mut crate::native::client::ui::misc::CharaViewPortrait,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1791 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewPortrait::export_portrait_data_528411ceb6(
        receiver as *mut crate::native::client::ui::misc::CharaViewPortrait,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::misc::ExportedPortraitData
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
