use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xd9,
      0xba,
      0xcb,
      0x44,
      0xe9,
      0x4e,
      0x22,
      0xe6,
      0x2d,
      0xfc,
      0x51,
      0xf0,
      0x80,
      0x0e,
      0x28,
      0x4f
    ] => Some((
      1632,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0f, 0x64, 0x9f, 0x2f, 0x4f, 0x74, 0xa0, 0x68, 0xef, 0xb5, 0xb2, 0xa9, 0xbf, 0x42, 0xaa, 0x62, 0x6d, 0x92,
            0x1f, 0xcc, 0x2b, 0xca, 0x10, 0xb4, 0x32, 0x79, 0x41, 0x79, 0x33, 0x1e, 0xf5, 0x6c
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
      0x62,
      0x96,
      0x1f,
      0xc0,
      0x71,
      0x5f,
      0x81,
      0xac,
      0x1c,
      0x2a,
      0x8d,
      0x8f,
      0x29,
      0x9e,
      0x7e,
      0xec
    ] => Some((
      1633,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9b, 0x7b, 0xf9, 0x08, 0x69, 0xb4, 0x7d, 0xee, 0xcd, 0xfb, 0xb8, 0x3f, 0x90, 0x14, 0xf5, 0xef, 0x0c, 0xa4,
            0xb3, 0x76, 0xde, 0xbb, 0xd4, 0xfa, 0xc2, 0x9c, 0xee, 0x38, 0xb8, 0x65, 0x61, 0xbd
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
      0x0a,
      0x60,
      0x45,
      0xa9,
      0xa3,
      0x62,
      0x0e,
      0xcc,
      0xe8,
      0xeb,
      0x8f,
      0xc7,
      0xcf,
      0xb6,
      0x97,
      0x09
    ] => Some((
      1634,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x94, 0xfd, 0xd4, 0x63, 0x25, 0x0e, 0xcc, 0x22, 0xa9, 0x04, 0x4f, 0x69, 0x77, 0xb7, 0xde, 0x89, 0x66, 0xd3,
            0x13, 0xda, 0x77, 0x9d, 0xf4, 0x60, 0x6f, 0xe6, 0x6e, 0x1c, 0xe4, 0xbc, 0x9b, 0xef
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
      0x84,
      0xe3,
      0x79,
      0x0b,
      0xe9,
      0xc4,
      0x3a,
      0xbb,
      0xf7,
      0xf1,
      0x67,
      0x7c,
      0x4b,
      0x1b,
      0x81,
      0xd7
    ] => Some((
      1635,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd5, 0xc9, 0xe5, 0x35, 0xf8, 0xe3, 0x80, 0x2e, 0xb8, 0x19, 0x7d, 0x43, 0xbf, 0x61, 0xe9, 0x25, 0xb1, 0x70,
            0x42, 0xa6, 0xd5, 0x76, 0x7d, 0xd5, 0xf8, 0x1a, 0x5c, 0xae, 0x69, 0xac, 0x34, 0x22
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
      0xe8,
      0xfc,
      0xb5,
      0x19,
      0x2c,
      0xe2,
      0x0f,
      0x2a,
      0x5f,
      0x73,
      0xb6,
      0x9d,
      0xe8,
      0xf3,
      0x57,
      0xe4
    ] => Some((
      1636,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3c, 0x1f, 0xba, 0xc4, 0x57, 0x43, 0xde, 0xd7, 0xce, 0x8c, 0xe9, 0xd1, 0xd1, 0x27, 0xef, 0x92, 0xba, 0xe0,
            0x20, 0x71, 0xa8, 0xcf, 0xfa, 0x13, 0x72, 0x29, 0xf6, 0xfd, 0x53, 0x7a, 0x80, 0x48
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
      0xfd,
      0x90,
      0xca,
      0x8a,
      0xfd,
      0x9c,
      0x68,
      0xa0,
      0x09,
      0xc8,
      0xe4,
      0x27,
      0xf6,
      0x54,
      0x56,
      0x17
    ] => Some((
      1637,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6e, 0x99, 0x49, 0xd9, 0xd3, 0xd3, 0x4e, 0x55, 0xf8, 0x1a, 0xaa, 0x2d, 0x77, 0x68, 0x78, 0xd4, 0x82, 0xc1,
            0xf2, 0x7c, 0xfe, 0xb3, 0x01, 0x35, 0xb3, 0x01, 0xad, 0x33, 0xef, 0x3b, 0x35, 0x8f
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
      0x70,
      0xcf,
      0x4f,
      0x6d,
      0xb1,
      0x66,
      0x4b,
      0xae,
      0xaf,
      0x8d,
      0x6a,
      0xcf,
      0x28,
      0x14,
      0x4a,
      0xa4
    ] => Some((
      1638,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x79, 0xb1, 0x92, 0x25, 0x6e, 0xd1, 0xb3, 0x18, 0x3b, 0x86, 0xc9, 0x3b, 0xdb, 0xfd, 0xac, 0xa7, 0x38, 0xa8,
            0x79, 0xd9, 0xe3, 0xd5, 0x26, 0xd6, 0xef, 0x9b, 0xfc, 0xaa, 0x91, 0xfb, 0xbc, 0x0a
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
      0xd6,
      0x6b,
      0xbd,
      0x73,
      0x60,
      0x75,
      0xa7,
      0x52,
      0x60,
      0x3a,
      0x83,
      0x4c,
      0xa1,
      0xcb,
      0x20,
      0xb2
    ] => Some((
      1639,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7b, 0x20, 0x54, 0x6e, 0x1d, 0xc9, 0x1c, 0xb7, 0xd2, 0x59, 0xaf, 0x4a, 0xb9, 0x99, 0xfb, 0x1f, 0x3f, 0xd1,
            0xfc, 0xee, 0x3a, 0x68, 0xf9, 0x1c, 0x44, 0x3e, 0xeb, 0xda, 0x66, 0x00, 0x7e, 0xda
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
      0x99,
      0x6a,
      0xe0,
      0xc6,
      0x28,
      0x67,
      0xe3,
      0xef,
      0x83,
      0xc3,
      0x1c,
      0xfa,
      0x56,
      0xc8,
      0x96,
      0x9b
    ] => Some((
      1640,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x86, 0xe6, 0x54, 0xdb, 0x7f, 0x20, 0x70, 0x84, 0xdf, 0xf7, 0xb7, 0xf5, 0x6e, 0x3f, 0xbb, 0x30, 0xcc, 0x8b,
            0x86, 0x2a, 0xc4, 0x22, 0x8f, 0xd3, 0xfd, 0xf6, 0x8d, 0x1f, 0xa1, 0xe9, 0x1b, 0x49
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
      0xd9,
      0xd8,
      0x68,
      0xdc,
      0x12,
      0x91,
      0xe9,
      0x64,
      0x7d,
      0xb7,
      0x00,
      0xb7,
      0x9b,
      0x7a,
      0x42,
      0x44
    ] => Some((
      1641,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd4, 0x73, 0xdc, 0xf8, 0xaa, 0xe4, 0x68, 0x74, 0xb2, 0x61, 0xc7, 0x5a, 0x03, 0x7b, 0x73, 0xe5, 0xe2, 0x99,
            0xfb, 0x94, 0x06, 0x1f, 0xf6, 0x1c, 0x15, 0x05, 0x31, 0x78, 0xb0, 0x78, 0xca, 0x34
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
      0xd1,
      0x06,
      0x03,
      0x1f,
      0xd8,
      0xa7,
      0x7a,
      0x8c,
      0x89,
      0x26,
      0x4a,
      0x8c,
      0x2e,
      0xc5,
      0x37,
      0x45
    ] => Some((
      1642,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8c, 0xca, 0xe5, 0xfa, 0x30, 0x33, 0x05, 0x59, 0xd3, 0xde, 0x9b, 0x8f, 0xb4, 0x74, 0x37, 0x5c, 0x3b, 0x03,
            0x4a, 0xc3, 0x10, 0xd3, 0x20, 0x00, 0x4d, 0xad, 0xd4, 0x5e, 0xe9, 0x4a, 0x67, 0xda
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
      0x5d,
      0x9b,
      0x71,
      0x00,
      0x17,
      0x04,
      0x2e,
      0x4d,
      0x38,
      0x9f,
      0x24,
      0xcb,
      0x5d,
      0x58,
      0x9b,
      0x71
    ] => Some((
      1643,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x55, 0xc6, 0xbd, 0x29, 0xac, 0x86, 0xfc, 0xb5, 0x52, 0x50, 0xed, 0x74, 0x56, 0xbf, 0xc4, 0xdf, 0xa4, 0x45,
            0x8a, 0xbb, 0xf0, 0x61, 0x5c, 0x4c, 0x85, 0x51, 0x88, 0x5d, 0xe6, 0xea, 0x1d, 0x04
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
      0x44,
      0xa8,
      0x70,
      0x65,
      0x3d,
      0x0f,
      0xa2,
      0x2b,
      0xc6,
      0x56,
      0x6d,
      0xf5,
      0x01,
      0xc2,
      0x80,
      0x9a
    ] => Some((
      1644,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x83, 0x74, 0x67, 0xc9, 0x6a, 0x51, 0x1b, 0x92, 0x88, 0x8a, 0x8c, 0x4e, 0xb7, 0xc6, 0xe5, 0xf3, 0xeb, 0x2a,
            0xa9, 0xf0, 0x30, 0x84, 0xfc, 0xb3, 0xd5, 0xf2, 0xc2, 0x9e, 0x7d, 0x91, 0x29, 0x11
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
      0x45,
      0x6a,
      0x49,
      0x7b,
      0x85,
      0x1d,
      0x49,
      0xeb,
      0x61,
      0xf2,
      0x9f,
      0x08,
      0x12,
      0x22,
      0xf7,
      0x93
    ] => Some((
      1645,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x39, 0x7d, 0x4d, 0x52, 0x6a, 0x72, 0x87, 0x34, 0xf1, 0xab, 0xb9, 0xf9, 0xe3, 0x48, 0x69, 0x64, 0x34, 0x8b,
            0x7d, 0xf2, 0x66, 0x77, 0x6f, 0xb1, 0xd1, 0x56, 0x5a, 0x18, 0x56, 0x94, 0x89, 0xac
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
      0x4b,
      0x2a,
      0xb2,
      0xd9,
      0xb0,
      0x89,
      0x69,
      0x37,
      0xc7,
      0xea,
      0x96,
      0xaa,
      0xaf,
      0xad,
      0x06,
      0x47
    ] => Some((
      1646,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb6, 0xc3, 0xc1, 0x36, 0x1a, 0xcd, 0xa1, 0xd5, 0x70, 0x20, 0xf6, 0xe3, 0x8e, 0x32, 0x14, 0x0a, 0x59, 0x28,
            0x24, 0x7f, 0x5a, 0x37, 0xfe, 0x24, 0xff, 0xbb, 0xee, 0xaf, 0x7c, 0x32, 0x45, 0xbc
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
      0x58,
      0x38,
      0x61,
      0x3c,
      0x1c,
      0x74,
      0xda,
      0xf9,
      0x58,
      0xd6,
      0xb3,
      0x8c,
      0x66,
      0x8d,
      0x48,
      0x9f
    ] => Some((
      1647,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x53, 0x59, 0x15, 0x9b, 0x4c, 0xdf, 0x7a, 0xf0, 0x77, 0x04, 0xef, 0x6b, 0xa8, 0x39, 0xe0, 0xac, 0x96, 0x73,
            0x34, 0x37, 0x32, 0x51, 0xa7, 0x8c, 0xb9, 0x4a, 0x5c, 0x6e, 0xce, 0xb7, 0x9c, 0x76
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
      0x99,
      0x41,
      0x63,
      0x1c,
      0x6d,
      0xe7,
      0xfd,
      0x88,
      0x7b,
      0x95,
      0x50,
      0x60,
      0xa1,
      0x07,
      0xae,
      0x50
    ] => Some((
      1648,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2e, 0x4c, 0xf2, 0x8d, 0x12, 0xf0, 0x33, 0xe1, 0x7d, 0xf2, 0xaa, 0x50, 0x5a, 0x62, 0x90, 0x0e, 0xc9, 0xbb,
            0x91, 0x6d, 0x48, 0x87, 0xce, 0x9f, 0xe3, 0x8d, 0xe7, 0xba, 0x9d, 0x89, 0x17, 0x28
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
      0x55,
      0x8d,
      0xfd,
      0x4d,
      0x24,
      0x0a,
      0xee,
      0xb6,
      0x82,
      0x29,
      0x4b,
      0xcd,
      0xfe,
      0xae,
      0xd6,
      0xa3
    ] => Some((
      1649,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe1, 0xde, 0xc8, 0x22, 0xcb, 0x61, 0x5b, 0x19, 0x7c, 0xdf, 0x68, 0x26, 0x0d, 0x2f, 0x68, 0x9c, 0xb3, 0x18,
            0xab, 0x27, 0xf5, 0x04, 0x42, 0xb9, 0xd3, 0x34, 0x69, 0x3a, 0xa6, 0xfe, 0x76, 0xa3
          ]
        },
        argument_count: 10,
        result_kind: 5,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x20,
      0xa9,
      0x5b,
      0x96,
      0x74,
      0x4c,
      0xc0,
      0xa7,
      0x97,
      0x15,
      0x48,
      0x88,
      0xf0,
      0xd6,
      0xfc,
      0x5f
    ] => Some((
      1650,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0c, 0x88, 0x96, 0xa4, 0x41, 0xca, 0x38, 0xd3, 0xd7, 0x50, 0xa4, 0x9a, 0xd9, 0xe6, 0x26, 0x46, 0x2c, 0x40,
            0x2c, 0xac, 0x22, 0x67, 0xef, 0xc1, 0x7e, 0x8f, 0x65, 0xa0, 0x24, 0x8b, 0x9f, 0x30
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
      0xb8,
      0xdc,
      0x8b,
      0x40,
      0x36,
      0xd7,
      0x74,
      0xec,
      0xbd,
      0x44,
      0x14,
      0x41,
      0x19,
      0xce,
      0xce,
      0xc0
    ] => Some((
      1651,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x17, 0x15, 0xd7, 0x7a, 0x62, 0x9d, 0x69, 0xae, 0x73, 0xf3, 0x92, 0x0b, 0x10, 0x81, 0x63, 0xcc, 0xa4, 0x88,
            0x89, 0x7c, 0x59, 0xa4, 0xc6, 0x22, 0xde, 0x60, 0x0a, 0x7d, 0xae, 0x16, 0x52, 0xd0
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
      0xec,
      0xa8,
      0x33,
      0xc1,
      0x06,
      0xba,
      0x18,
      0x9d,
      0xf2,
      0xb3,
      0xb6,
      0x55,
      0x39,
      0xd1,
      0x9d
    ] => Some((
      1652,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x16, 0xea, 0xdb, 0x2d, 0x84, 0x34, 0x6c, 0x43, 0x5a, 0xdd, 0xcd, 0x5f, 0x43, 0xb5, 0xae, 0x85, 0x87, 0xfd,
            0x9d, 0x20, 0x8b, 0x34, 0xe2, 0x6e, 0xe2, 0x09, 0x70, 0x93, 0x49, 0x1e, 0x0c, 0xf7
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
      0x09,
      0x8c,
      0x72,
      0x62,
      0x68,
      0x6b,
      0x26,
      0xa2,
      0xe2,
      0xde,
      0x5a,
      0x6a,
      0xbb,
      0xab,
      0xac,
      0xec
    ] => Some((
      1653,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa9, 0x08, 0x8f, 0x70, 0xb0, 0xaa, 0x3a, 0xdf, 0xd4, 0xbc, 0x18, 0xfd, 0xf6, 0xf7, 0xd9, 0x07, 0xc5, 0x1f,
            0x48, 0xd1, 0x48, 0x8b, 0x00, 0xa4, 0xa9, 0x71, 0x75, 0xcb, 0x26, 0xe4, 0xc6, 0x78
          ]
        },
        argument_count: 3,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xe7,
      0x17,
      0xf8,
      0x43,
      0x90,
      0xa5,
      0xe3,
      0x9a,
      0xe4,
      0xc2,
      0x3a,
      0x18,
      0x1f,
      0x60,
      0x75,
      0x7d
    ] => Some((
      1654,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0b, 0x45, 0xa5, 0x49, 0x45, 0x23, 0xa6, 0x87, 0xbf, 0x34, 0x20, 0x8f, 0x4a, 0xe6, 0x6b, 0x2f, 0xc7, 0x4a,
            0xc5, 0x4b, 0x91, 0xdc, 0xaf, 0x14, 0xc3, 0xb3, 0x03, 0x9b, 0xf1, 0xaf, 0x5e, 0x56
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
      0xd6,
      0x03,
      0x10,
      0x22,
      0x5d,
      0xfe,
      0x5a,
      0xfb,
      0x22,
      0xaa,
      0xd9,
      0x63,
      0x74,
      0xe1,
      0xdb,
      0xb9
    ] => Some((
      1655,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc9, 0x83, 0xe1, 0x82, 0xe6, 0x88, 0x88, 0xaf, 0x57, 0x8b, 0xd9, 0x55, 0xa7, 0x23, 0x47, 0xcd, 0xe4, 0x02,
            0x65, 0x79, 0x15, 0x95, 0xd1, 0xeb, 0x59, 0x71, 0xee, 0x48, 0x3a, 0x18, 0x8d, 0x08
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
      0x07,
      0xc9,
      0x6d,
      0x8c,
      0xd7,
      0xa3,
      0xdd,
      0xb9,
      0x3c,
      0x85,
      0x45,
      0xde,
      0x1d,
      0x84,
      0x71,
      0x40
    ] => Some((
      1656,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xad, 0x59, 0x90, 0x98, 0x8e, 0x9d, 0xf6, 0x19, 0x2a, 0x4a, 0xf1, 0xba, 0xb4, 0x2f, 0xf5, 0xfc, 0x93, 0xb8,
            0xb7, 0x84, 0x6d, 0x28, 0xfa, 0xd6, 0xc6, 0x35, 0xb1, 0xff, 0xf7, 0xe6, 0x35, 0xea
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
      0x1e,
      0x83,
      0x5d,
      0x7a,
      0x78,
      0xb6,
      0xdd,
      0x6e,
      0x48,
      0x1b,
      0xf4,
      0x55,
      0x0b,
      0x57,
      0xe1,
      0x66
    ] => Some((
      1657,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7b, 0xb0, 0xe3, 0xb6, 0xb7, 0x2f, 0x6d, 0x4a, 0xe5, 0x16, 0x64, 0x1a, 0xa7, 0x8c, 0x56, 0xf8, 0xd3, 0xbc,
            0xa5, 0xee, 0x6a, 0x1a, 0x69, 0x70, 0x0f, 0x89, 0x6d, 0xc5, 0xf4, 0xdf, 0x26, 0xa3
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
      0xe4,
      0xb1,
      0x27,
      0x94,
      0x0d,
      0xc8,
      0xc2,
      0xe8,
      0x95,
      0x61,
      0xa6,
      0x00,
      0x87,
      0x8e,
      0x3b,
      0x34
    ] => Some((
      1658,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfd, 0x82, 0xe9, 0x5a, 0x33, 0xf3, 0x75, 0x55, 0x97, 0x07, 0x31, 0x96, 0x29, 0x1d, 0xe9, 0x47, 0x05, 0x45,
            0x7b, 0x7e, 0x31, 0x35, 0x93, 0x9b, 0xb8, 0x00, 0x50, 0x05, 0xba, 0x0b, 0xc7, 0x2e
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
      0x5d,
      0x4f,
      0x2c,
      0x73,
      0x58,
      0x3c,
      0x8b,
      0x15,
      0x40,
      0x24,
      0x96,
      0x85,
      0x8f,
      0x9c,
      0x28,
      0xd9
    ] => Some((
      1659,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf2, 0x63, 0xaf, 0x57, 0x62, 0x59, 0xe7, 0x68, 0x69, 0x2a, 0x98, 0xd6, 0xa5, 0x76, 0x4f, 0xb7, 0x27, 0xef,
            0x29, 0x89, 0xee, 0xa6, 0x43, 0xdf, 0xa5, 0x6b, 0x46, 0xf7, 0x9f, 0x59, 0x86, 0x26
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
      0x6d,
      0xf9,
      0x1f,
      0x37,
      0xf3,
      0x47,
      0xde,
      0xad,
      0x55,
      0x71,
      0xf1,
      0x85,
      0x9a,
      0xc8,
      0x31,
      0x34
    ] => Some((
      1660,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x15, 0xe6, 0xc3, 0x97, 0x3f, 0xbb, 0x44, 0xbd, 0x54, 0x79, 0x6c, 0x08, 0x31, 0x38, 0xf0, 0xf3, 0x9f, 0x01,
            0x12, 0x48, 0x11, 0x0f, 0xc5, 0x15, 0x41, 0x22, 0x1b, 0x48, 0xec, 0x53, 0x68, 0x19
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
      0xd8,
      0x94,
      0x59,
      0x2d,
      0xa1,
      0x96,
      0xa7,
      0xb8,
      0xe8,
      0xaa,
      0xfa,
      0x84,
      0xba,
      0x89,
      0x6d,
      0x6b
    ] => Some((
      1661,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x93, 0x84, 0xf6, 0xc6, 0xf8, 0x05, 0x6a, 0x70, 0xc4, 0xbd, 0x23, 0x72, 0x11, 0x0a, 0x00, 0x47, 0xe4, 0x44,
            0x02, 0xb9, 0x0d, 0xea, 0xec, 0x80, 0x95, 0x0d, 0x33, 0xdb, 0x3c, 0x43, 0x3a, 0x42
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
      0x73,
      0x4c,
      0x03,
      0xd8,
      0xa1,
      0x07,
      0x19,
      0x3a,
      0x4d,
      0x0a,
      0x7e,
      0xd5,
      0x40,
      0x87,
      0x62,
      0x75
    ] => Some((
      1662,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf1, 0xcf, 0xc4, 0xf9, 0x0c, 0x7b, 0xcb, 0x39, 0xc3, 0x60, 0x9b, 0xa9, 0x5b, 0x0f, 0x79, 0xe0, 0xfe, 0x7d,
            0x21, 0xcb, 0xf8, 0x7b, 0xf2, 0x5e, 0x5b, 0x3d, 0x9d, 0x10, 0x1e, 0x27, 0x6b, 0xaa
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
      0x23,
      0x75,
      0xe7,
      0x76,
      0xeb,
      0x3a,
      0x6d,
      0xa4,
      0x63,
      0x67,
      0x9e,
      0xe1,
      0x50,
      0x17,
      0x96,
      0x57
    ] => Some((
      1663,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6b, 0x36, 0x6d, 0x3b, 0x60, 0xac, 0xb4, 0xac, 0x79, 0x2a, 0x2b, 0xb6, 0xf0, 0xc6, 0x51, 0x5b, 0xfa, 0x85,
            0x33, 0x5c, 0x40, 0x2c, 0x53, 0xe6, 0x01, 0xf6, 0xb4, 0x8f, 0x46, 0xef, 0x77, 0xc6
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
    1632 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentXBMPetParty::apply_pet_selection_d9bacb44e9(
        receiver as *mut crate::native::client::ui::agent::AgentXBMPetParty,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1633 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentXBMPetParty::close_pet_list_addon_62961fc071(
        receiver as *mut crate::native::client::ui::agent::AgentXBMPetParty,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1634 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentXBMPetParty::confirm_selection_0a6045a9a3(
        receiver as *mut crate::native::client::ui::agent::AgentXBMPetParty,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkValue
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1635 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentXBMPetParty::get_pet_health_84e3790be9(
        receiver as *mut crate::native::client::ui::agent::AgentXBMPetParty,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    1636 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentXBMPetParty::get_synced_rank_e8fcb5192c(
        receiver as *mut crate::native::client::ui::agent::AgentXBMPetParty,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    1637 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentXBMPetParty::get_team_size_fd90ca8afd(
        receiver as *mut crate::native::client::ui::agent::AgentXBMPetParty,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    1638 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentXBMPetParty::has_unlocked_pets_70cf4f6db1(
        receiver as *mut crate::native::client::ui::agent::AgentXBMPetParty,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1639 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentXBMPetParty::is_pet_available_d66bbd7360(
        receiver as *mut crate::native::client::ui::agent::AgentXBMPetParty,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1640 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentXBMPetParty::is_pet_over_synced_rank_996ae0c628(
        receiver as *mut crate::native::client::ui::agent::AgentXBMPetParty,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1641 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentXBMPetParty::open_pet_list_addon_d9d868dc12(
        receiver as *mut crate::native::client::ui::agent::AgentXBMPetParty,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1642 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentXBMPetParty::toggle_pet_d106031fd8(
        receiver as *mut crate::native::client::ui::agent::AgentXBMPetParty,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1643 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentXBMPetParty::update_pets_health_5d9b710017(
        receiver as *mut crate::native::client::ui::agent::AgentXBMPetParty,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1644 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::CharaSelectCharacterEntry::is_in_different_region_44a870653d(
        receiver as *mut crate::native::client::ui::agent::CharaSelectCharacterEntry,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1645 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::CharaSelectCharacterEntry::is_not_locked_456a497b85(
        receiver as *mut crate::native::client::ui::agent::CharaSelectCharacterEntry,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1646 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::CharaSelectCharacterList::cleanup_characters_4b2ab2d9b0(context)
        .map(|_| value(VALUE_VOID, 0))
        .map_err(status)
    }
    1647 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::ui::agent::CharaSelectCharacterList::get_current_character_5838613c1c(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    1648 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::ui::agent::CharaSelectCharacterList::instance_9941631c6d(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    1649 => {
      if args.len() != 10 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::hud_status_members::Status::process_statuses_558dfd4d24(
        receiver as *mut crate::native::client::ui::agent::hud_status_members::Status,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 6, 32)?) as i32,
        (check(args, 3, 11, 8)?) as *mut crate::native::client::game::StatusManager,
        (check(args, 4, 11, 8)?) as *mut crate::native::client::game::ui::PlayerState,
        (check(args, 5, 3, 16)?) as u16,
        (check(args, 6, 3, 16)?) as u16,
        (check(args, 7, 3, 16)?) as u16,
        (check(args, 8, 11, 8)?) as isize,
        (check(args, 9, 6, 32)?) as i32
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    1650 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::HudStatus::update_20a95b9674(
        receiver as *mut crate::native::client::ui::agent::HudStatus,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::NumberArrayData,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::StringArrayData
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1651 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::HudStatus::update_character_b8dc8b4036(
        receiver as *mut crate::native::client::ui::agent::HudStatus,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::NumberArrayData
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1652 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::HudStatus::update_character_recorded_d0eca833c1(
        receiver as *mut crate::native::client::ui::agent::HudStatus,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::NumberArrayData,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::game::character::BattleChara
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1653 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::LobbyData::get_character_entry_by_index_098c726268(
        receiver as *mut crate::native::client::ui::agent::LobbyData,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1654 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::LobbyData::get_character_entry_from_server_e717f84390(
        receiver as *mut crate::native::client::ui::agent::LobbyData,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 7, 64)?) as u64
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1655 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::RecipeSearchContext::dtor_d60310225d(
        receiver as *mut crate::native::client::ui::agent::RecipeSearchContext,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1656 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::RecipeSearchContext::get_is_complete_07c96d8cd7(
        receiver as *mut crate::native::client::ui::agent::RecipeSearchContext,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1657 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::RecipeSearchContext::iterate_1e835d7a78(
        receiver as *mut crate::native::client::ui::agent::RecipeSearchContext,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1658 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::TofuListData::rename_item_e4b127940d(
        receiver as *mut crate::native::client::ui::agent::TofuListData,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::system::string::Utf8String
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1659 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::TofuListData::review_selected_board_5d4f2c7358(
        receiver as *mut crate::native::client::ui::agent::TofuListData,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1660 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::TofuListData::swap_boards_6df91f37f3(
        receiver as *mut crate::native::client::ui::agent::TofuListData,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1661 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::TofuListData::swap_folders_d894592da1(
        receiver as *mut crate::native::client::ui::agent::TofuListData,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1662 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::Atk2DAreaMap::center_on_player_734c03d8a1(
        receiver as *mut crate::native::client::ui::Atk2DAreaMap,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1663 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::Atk2DAreaMap::clamp_position_2375e776eb(
        receiver as *mut crate::native::client::ui::Atk2DAreaMap,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
