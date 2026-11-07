use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x6b,
      0x94,
      0x46,
      0x56,
      0x15,
      0x1b,
      0x07,
      0xdc,
      0x1b,
      0xc8,
      0x79,
      0x9f,
      0x6c,
      0xb7,
      0xd1,
      0x00
    ] => Some((
      1792,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4e, 0x8c, 0xe6, 0x33, 0x11, 0x02, 0xf6, 0x40, 0x4a, 0xdd, 0x25, 0xc7, 0x66, 0x54, 0x72, 0xf4, 0xd5, 0xeb,
            0x3d, 0x46, 0x63, 0xe9, 0xdf, 0x90, 0x64, 0xfc, 0xa5, 0x24, 0x9b, 0xb4, 0xfd, 0x14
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
      0x7d,
      0xb9,
      0x70,
      0x87,
      0xa2,
      0x10,
      0x25,
      0x17,
      0xa9,
      0x56,
      0xd7,
      0x97,
      0x29,
      0x55,
      0xca,
      0xa9
    ] => Some((
      1793,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6f, 0xb4, 0x0a, 0x39, 0x5e, 0xd5, 0x89, 0x4d, 0x42, 0xca, 0x6b, 0x03, 0x3a, 0xa0, 0xbc, 0x99, 0x83, 0xbd,
            0xdf, 0x92, 0x3b, 0x30, 0x02, 0xff, 0x84, 0x92, 0x2c, 0xc2, 0xf8, 0xb9, 0xd7, 0x6e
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
      0x18,
      0x61,
      0x89,
      0x63,
      0x7f,
      0x3c,
      0x70,
      0x47,
      0xbd,
      0xf3,
      0x0b,
      0x0c,
      0x98,
      0xdd,
      0x32
    ] => Some((
      1794,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4b, 0x90, 0x4c, 0xe4, 0xf4, 0x34, 0xd4, 0x37, 0x43, 0x45, 0xd5, 0x7b, 0xe1, 0x15, 0x36, 0xfa, 0xfe, 0x7b,
            0x76, 0xb3, 0xfd, 0x45, 0xf9, 0xfe, 0xcf, 0xfc, 0xf4, 0xb2, 0x6b, 0x06, 0xf4, 0xae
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
      0x47,
      0x21,
      0xe4,
      0xda,
      0x36,
      0x4d,
      0x4c,
      0xaf,
      0xa0,
      0xac,
      0x2a,
      0x12,
      0x74,
      0xb8,
      0xb7,
      0x95
    ] => Some((
      1795,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x89, 0x91, 0x7d, 0xfc, 0xb6, 0x94, 0xee, 0x11, 0x97, 0x3b, 0xfd, 0xc1, 0x6e, 0x65, 0xad, 0xf1, 0x5f, 0xb4,
            0x15, 0x47, 0x06, 0x2f, 0x00, 0xc1, 0xc6, 0x0b, 0xc6, 0x24, 0x9a, 0x8d, 0x3c, 0xc0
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
      0xe9,
      0x39,
      0xb0,
      0x61,
      0x3d,
      0x12,
      0xa8,
      0xfd,
      0x2e,
      0xa7,
      0xda,
      0xe4,
      0x74,
      0x2c,
      0x0e,
      0xd0
    ] => Some((
      1796,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x90, 0x83, 0xbc, 0x6a, 0x81, 0x80, 0x16, 0x5a, 0xe4, 0xfe, 0x03, 0x8f, 0xa5, 0x1f, 0x2f, 0x83, 0x33, 0x04,
            0x5d, 0x1b, 0xb5, 0x11, 0xa0, 0xcd, 0x18, 0x17, 0x69, 0x23, 0x14, 0x11, 0x5c, 0xbb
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
      0xec,
      0x01,
      0xe6,
      0x6b,
      0xf4,
      0xa5,
      0x6e,
      0x9e,
      0x93,
      0xfe,
      0x38,
      0xf6,
      0xd2,
      0x41,
      0xd7,
      0x83
    ] => Some((
      1797,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9b, 0xdb, 0xdf, 0x9f, 0xb5, 0x0a, 0xe4, 0xbe, 0x8a, 0x24, 0x34, 0x7e, 0x2b, 0xde, 0xf2, 0x34, 0xfa, 0x50,
            0x75, 0xae, 0xde, 0x14, 0xc2, 0x89, 0xd8, 0x8f, 0x09, 0x91, 0x01, 0xd4, 0x9a, 0x3b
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
      0x2e,
      0xb1,
      0x31,
      0xfe,
      0xe3,
      0xed,
      0xfa,
      0x18,
      0xde,
      0xd2,
      0x88,
      0x47,
      0x27,
      0x7e,
      0x80,
      0xba
    ] => Some((
      1798,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe3, 0x18, 0x5c, 0xab, 0x84, 0x55, 0xf5, 0xbc, 0x43, 0xce, 0xbc, 0x76, 0xb3, 0xe3, 0x4e, 0x8a, 0x1b, 0x0c,
            0x97, 0x89, 0x01, 0xb6, 0xe0, 0xc5, 0xe9, 0xca, 0x41, 0x09, 0x1a, 0x03, 0x70, 0x5b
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
      0x82,
      0x01,
      0x3b,
      0x45,
      0x85,
      0x1b,
      0x66,
      0xba,
      0x91,
      0x28,
      0x7a,
      0x17,
      0x2f,
      0x54,
      0x05,
      0xc9
    ] => Some((
      1799,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9c, 0x21, 0x6c, 0x7f, 0xe3, 0xae, 0x1e, 0xef, 0xda, 0x2a, 0xb3, 0xd9, 0x99, 0x46, 0x72, 0x43, 0x15, 0xf6,
            0x4b, 0xfa, 0x55, 0xa9, 0x47, 0xc7, 0x81, 0x45, 0x32, 0xc4, 0x54, 0x21, 0xb5, 0x5b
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
      0xab,
      0xc4,
      0xc2,
      0x2d,
      0xf1,
      0xe7,
      0xc3,
      0x94,
      0xd1,
      0xaf,
      0x15,
      0xb9,
      0x9f,
      0x36,
      0x36,
      0x2a
    ] => Some((
      1800,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x65, 0x25, 0x7a, 0xb1, 0xc2, 0xcb, 0x72, 0xd4, 0x7e, 0x79, 0x86, 0xeb, 0xe0, 0xce, 0x44, 0xdf, 0xac, 0x54,
            0xc1, 0xb0, 0x33, 0xb6, 0xe2, 0xf8, 0x16, 0xc3, 0xec, 0xd6, 0x77, 0x53, 0x6c, 0x5c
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
      0xcf,
      0xcc,
      0x21,
      0x48,
      0xed,
      0x59,
      0x43,
      0x51,
      0x69,
      0x9a,
      0x6f,
      0xf3,
      0x3b,
      0x59,
      0x77,
      0x35
    ] => Some((
      1801,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf8, 0x43, 0x09, 0x36, 0x79, 0x51, 0xf0, 0xc6, 0xe2, 0x24, 0x4e, 0x7b, 0xa3, 0x86, 0x7c, 0xa6, 0x6f, 0x9d,
            0xf6, 0x37, 0xca, 0xe3, 0x7b, 0x4c, 0x35, 0x1b, 0x22, 0xf5, 0x21, 0x2e, 0xcb, 0x28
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
      0x16,
      0xd8,
      0x1d,
      0x5c,
      0x4e,
      0x2c,
      0x00,
      0xef,
      0x58,
      0xa2,
      0x30,
      0xf8,
      0x1e,
      0x8d,
      0xdf,
      0x70
    ] => Some((
      1802,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4e, 0xbd, 0x3e, 0x57, 0xa6, 0x88, 0xf2, 0x97, 0x1d, 0xe9, 0x2a, 0x83, 0x49, 0xf7, 0x1b, 0x5b, 0xa9, 0xb0,
            0x26, 0x3e, 0xfd, 0x07, 0xcb, 0x83, 0xba, 0x40, 0x07, 0xa1, 0x16, 0xf7, 0x26, 0x4e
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
      0x2d,
      0x15,
      0x2d,
      0x2f,
      0xf5,
      0xbd,
      0xe1,
      0x62,
      0xda,
      0x54,
      0x6c,
      0x3b,
      0x6f,
      0xd5,
      0xb0,
      0x08
    ] => Some((
      1803,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x25, 0xd9, 0xfd, 0x1a, 0x6e, 0x2d, 0x01, 0x8d, 0x45, 0x36, 0x8b, 0x9e, 0x37, 0x9f, 0x3a, 0x03, 0x4d, 0xb4,
            0x87, 0xe5, 0xc0, 0x78, 0x31, 0x73, 0x30, 0xc8, 0x71, 0x46, 0x96, 0xc4, 0x3f, 0x51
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
      0xbe,
      0xbb,
      0xeb,
      0x02,
      0xea,
      0xd1,
      0xc3,
      0x1e,
      0xc2,
      0x72,
      0x7c,
      0x8d,
      0x28,
      0xb1,
      0x39
    ] => Some((
      1804,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0d, 0x42, 0x57, 0xcd, 0x3a, 0x4c, 0xee, 0x5e, 0xef, 0x54, 0xbd, 0x68, 0x71, 0x86, 0x4b, 0x7b, 0xe7, 0x2a,
            0x70, 0xd3, 0xec, 0x93, 0x49, 0x6a, 0x6b, 0x72, 0x23, 0xed, 0x7f, 0x57, 0x0b, 0x0b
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
      0x76,
      0xfe,
      0x1d,
      0x2e,
      0xca,
      0xe2,
      0x72,
      0x9a,
      0x71,
      0xb5,
      0xb1,
      0xb7,
      0xae,
      0xab,
      0x0f,
      0x6d
    ] => Some((
      1805,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x93, 0xc3, 0xa0, 0x0f, 0x74, 0x46, 0x64, 0xf7, 0x94, 0xc2, 0x8f, 0xa9, 0xec, 0x7a, 0x91, 0x7d, 0x93, 0x01,
            0x90, 0x30, 0x18, 0xac, 0x33, 0xec, 0x82, 0x39, 0xcb, 0xac, 0xb9, 0xa5, 0xb0, 0xf0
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
      0x78,
      0x48,
      0x9e,
      0xd2,
      0xd5,
      0xbf,
      0x0b,
      0xdb,
      0x5c,
      0x7c,
      0x74,
      0xe9,
      0x98,
      0x79,
      0x95,
      0x30
    ] => Some((
      1806,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1d, 0x8a, 0xd3, 0x38, 0xc7, 0x8f, 0x78, 0x0f, 0x3f, 0x16, 0x57, 0x10, 0x32, 0xe8, 0x49, 0x5c, 0x39, 0x16,
            0xd7, 0xdb, 0x3a, 0x40, 0x65, 0x7a, 0x3b, 0xf9, 0xbc, 0x73, 0x5f, 0x33, 0x88, 0xee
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
      0x06,
      0xbb,
      0x10,
      0x51,
      0xce,
      0xee,
      0xf3,
      0x40,
      0xbc,
      0xc3,
      0x49,
      0xaf,
      0xfa,
      0xa6,
      0x81,
      0x41
    ] => Some((
      1807,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb8, 0xed, 0x92, 0xb0, 0x0c, 0xfc, 0x6e, 0x8a, 0xf2, 0xc7, 0x2e, 0xfc, 0x79, 0x09, 0xaf, 0x74, 0x96, 0x5d,
            0x1c, 0x95, 0xd9, 0x08, 0x3b, 0xe9, 0x04, 0x0a, 0x6e, 0xfb, 0x28, 0x3d, 0x1d, 0x8d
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
      0xbd,
      0xc2,
      0x0e,
      0x7f,
      0x11,
      0xa0,
      0x1b,
      0x1e,
      0x46,
      0x0c,
      0x48,
      0x82,
      0xa7,
      0x54,
      0x1d,
      0xca
    ] => Some((
      1808,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1d, 0x3e, 0x61, 0xa6, 0x2f, 0x1c, 0x8c, 0x54, 0xa0, 0x38, 0x8b, 0x20, 0x1b, 0xf3, 0x2c, 0xcf, 0xd5, 0x4b,
            0x70, 0x7e, 0x34, 0xe2, 0xfc, 0x56, 0x87, 0x15, 0x55, 0x58, 0x89, 0x84, 0x46, 0xba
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
      0xd1,
      0x11,
      0x7d,
      0x8a,
      0xa3,
      0x64,
      0xf7,
      0x9f,
      0x9c,
      0xa3,
      0xae,
      0xf3,
      0x18,
      0x83,
      0xa1
    ] => Some((
      1809,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb2, 0x83, 0x8f, 0xea, 0xf7, 0xd4, 0x4d, 0xdf, 0x37, 0xd8, 0xf0, 0x50, 0x69, 0x1a, 0xb5, 0xc4, 0x64, 0x0c,
            0x89, 0x76, 0xf3, 0x97, 0x2e, 0xe2, 0xac, 0xa4, 0x4f, 0x72, 0x2b, 0xaf, 0x2e, 0x16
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
      0x56,
      0xf2,
      0x7d,
      0x7a,
      0xad,
      0x5f,
      0x11,
      0x09,
      0x8c,
      0xed,
      0x06,
      0xe6,
      0x41,
      0x0a,
      0x24,
      0x96
    ] => Some((
      1810,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe9, 0xf5, 0x07, 0x5e, 0x42, 0x33, 0x85, 0x98, 0x21, 0xb7, 0xbf, 0x08, 0x89, 0xae, 0x6d, 0xae, 0x51, 0x44,
            0x80, 0xa5, 0x71, 0xd3, 0x90, 0x29, 0x0f, 0x68, 0x4d, 0x71, 0xa9, 0x14, 0x5e, 0x5e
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
      0x56,
      0x30,
      0x9b,
      0x4f,
      0xc1,
      0x55,
      0xd5,
      0xd8,
      0xfe,
      0x56,
      0x18,
      0x68,
      0x55,
      0x35,
      0x91,
      0x93
    ] => Some((
      1811,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x92, 0x29, 0x6a, 0xbe, 0x53, 0x76, 0x70, 0xc3, 0x34, 0x1f, 0xbd, 0xd7, 0xa2, 0xff, 0xc1, 0xbe, 0x4a, 0xe5,
            0x29, 0x2f, 0xa5, 0x8a, 0x41, 0x03, 0xbf, 0x7d, 0xd9, 0xbf, 0x42, 0xd7, 0x49, 0xb4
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
      0x75,
      0x51,
      0xe7,
      0xfe,
      0xc7,
      0x5e,
      0x6a,
      0xf0,
      0x52,
      0x81,
      0x7d,
      0xf2,
      0x97,
      0x20,
      0x55,
      0x11
    ] => Some((
      1812,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x55, 0xf4, 0x73, 0x74, 0xe8, 0x9c, 0x11, 0xdf, 0xbc, 0x34, 0x66, 0x93, 0x49, 0xb2, 0x0f, 0x52, 0x43, 0x1b,
            0x31, 0xbb, 0x1b, 0x2a, 0x98, 0xac, 0x34, 0x17, 0x65, 0xca, 0x66, 0xef, 0xd1, 0x9f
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
      0xba,
      0x48,
      0x4f,
      0x49,
      0xc8,
      0x45,
      0x2c,
      0x00,
      0xd9,
      0xbd,
      0x54,
      0xd8,
      0x78,
      0x4b,
      0x84,
      0x25
    ] => Some((
      1813,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe6, 0xa4, 0xb3, 0xc3, 0x31, 0x3d, 0x0c, 0x09, 0x56, 0x53, 0xf6, 0x45, 0x7a, 0x5d, 0xb8, 0x2a, 0xde, 0x84,
            0x69, 0x2f, 0x0f, 0x09, 0x06, 0xd4, 0x5a, 0xeb, 0xe4, 0x0c, 0xcd, 0x4b, 0x52, 0x2c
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
      0xb0,
      0xd7,
      0xa3,
      0x15,
      0x34,
      0x1c,
      0x00,
      0x9c,
      0xb6,
      0x38,
      0xcf,
      0x3f,
      0x5b,
      0x14,
      0x49,
      0xc3
    ] => Some((
      1814,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc5, 0x4c, 0x09, 0xe2, 0x00, 0x0a, 0x6b, 0xbe, 0x36, 0x3f, 0x8f, 0x46, 0xfd, 0x57, 0x06, 0xfe, 0xee, 0xa9,
            0x40, 0xc8, 0x55, 0xe3, 0x6c, 0x57, 0x76, 0xb8, 0x30, 0xbd, 0x7c, 0x81, 0x8d, 0xdc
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
      0xb3,
      0xd5,
      0x11,
      0x2d,
      0x06,
      0xc7,
      0x6b,
      0x53,
      0xfb,
      0xed,
      0xbd,
      0x7c,
      0x41,
      0xc5,
      0xe1,
      0xde
    ] => Some((
      1815,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdb, 0x57, 0x57, 0xbf, 0x76, 0xc3, 0xc8, 0xdc, 0x6e, 0xee, 0x1e, 0x5d, 0x8a, 0x83, 0xbf, 0xe9, 0x6f, 0xd1,
            0xd9, 0x0f, 0x18, 0xc1, 0x3d, 0x0c, 0xad, 0x82, 0xab, 0x7f, 0xe5, 0xc7, 0x13, 0x11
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
      0x0a,
      0x1d,
      0x2f,
      0x5f,
      0x7a,
      0x91,
      0x43,
      0x9c,
      0xa4,
      0x9d,
      0x76,
      0xa3,
      0x59,
      0xd3,
      0x96,
      0x35
    ] => Some((
      1816,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x40, 0xde, 0x0b, 0x70, 0x93, 0x54, 0xfd, 0xe3, 0x10, 0xe0, 0xd6, 0xc1, 0x1f, 0x38, 0x98, 0x2f, 0x6c, 0x49,
            0x25, 0xe0, 0x82, 0xe0, 0x7a, 0x82, 0xe7, 0x4f, 0x3e, 0x94, 0x34, 0xf1, 0x51, 0xde
          ]
        },
        argument_count: 2,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xc4,
      0xae,
      0xe7,
      0x05,
      0x6c,
      0x8a,
      0x95,
      0xe5,
      0x83,
      0x94,
      0xe1,
      0xce,
      0x53,
      0x73,
      0xe6,
      0x1e
    ] => Some((
      1817,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa4, 0x3b, 0x86, 0x0a, 0xfc, 0x91, 0xf7, 0x06, 0xe8, 0x15, 0x3a, 0xff, 0xbb, 0xed, 0xcb, 0xc2, 0xe7, 0x77,
            0xe6, 0x4d, 0x1d, 0x8d, 0x55, 0x61, 0x84, 0xe6, 0x8e, 0x8c, 0x5b, 0x60, 0xca, 0xa9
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
      0x5c,
      0xba,
      0x4d,
      0x1a,
      0xb3,
      0xf7,
      0x1f,
      0xce,
      0x59,
      0x3b,
      0x64,
      0x6a,
      0x57,
      0x1f,
      0x2c,
      0xbd
    ] => Some((
      1818,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x45, 0x3b, 0x5b, 0x30, 0xbe, 0xd5, 0x2b, 0x25, 0x4b, 0x39, 0xf3, 0xe4, 0xf9, 0xe0, 0x65, 0x69, 0x05, 0x76,
            0xc8, 0x8c, 0xf0, 0x7b, 0x9b, 0xa3, 0x1d, 0x99, 0xba, 0x19, 0xa6, 0x93, 0xe2, 0x7a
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
      0x4a,
      0xa9,
      0x04,
      0xb1,
      0x6e,
      0x28,
      0xab,
      0x37,
      0x37,
      0x62,
      0x97,
      0x40,
      0xf5,
      0x37,
      0xd4,
      0x3f
    ] => Some((
      1819,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc3, 0xb4, 0x0f, 0xce, 0x99, 0x0a, 0x48, 0xbb, 0xae, 0x87, 0xbb, 0xf6, 0x5c, 0xba, 0x4c, 0xa9, 0xde, 0x8e,
            0x22, 0xf7, 0x43, 0xa2, 0x8b, 0x6b, 0x97, 0x88, 0xcf, 0x1f, 0xac, 0x59, 0x19, 0xe7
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
      0x52,
      0x59,
      0xfb,
      0x48,
      0x2f,
      0x10,
      0x0f,
      0x10,
      0x49,
      0xc8,
      0x38,
      0x31,
      0x81,
      0x52,
      0x02,
      0xa7
    ] => Some((
      1820,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x48, 0x9c, 0x8a, 0x74, 0x2d, 0x61, 0x88, 0x10, 0xf7, 0x03, 0x52, 0xd1, 0x0f, 0xe0, 0xb2, 0xb7, 0xe9, 0x27,
            0x18, 0x81, 0xd8, 0x1d, 0xdc, 0x10, 0x73, 0xb4, 0xc5, 0x86, 0x3c, 0xce, 0x4d, 0x49
          ]
        },
        argument_count: 5,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xe9,
      0x51,
      0x82,
      0x0e,
      0x05,
      0x4a,
      0x2a,
      0xad,
      0xa4,
      0xe0,
      0xc3,
      0xf1,
      0x07,
      0xef,
      0x58,
      0x7c
    ] => Some((
      1821,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x72, 0xeb, 0x5a, 0xa1, 0x89, 0x46, 0xae, 0x9f, 0x16, 0x66, 0x45, 0x36, 0x63, 0x08, 0x5f, 0x89, 0x1d, 0x2c,
            0x3d, 0x27, 0x7c, 0xec, 0xcd, 0xc6, 0x84, 0x07, 0x2d, 0x7c, 0x6c, 0xd6, 0xcd, 0xa2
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
      0xf0,
      0x21,
      0x06,
      0x6c,
      0x53,
      0x03,
      0xc8,
      0x52,
      0x4c,
      0xd5,
      0xd6,
      0xfa,
      0xed,
      0x15,
      0x95
    ] => Some((
      1822,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x08, 0xf0, 0x1a, 0x69, 0xfa, 0x1f, 0x29, 0x64, 0x04, 0x8c, 0xb7, 0xab, 0x8d, 0xb7, 0x04, 0x49, 0xc2, 0x46,
            0x13, 0x20, 0x4f, 0xa0, 0x95, 0x0d, 0xaa, 0x2e, 0x5e, 0x72, 0x67, 0x50, 0x53, 0xda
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
      0x2d,
      0x18,
      0xab,
      0xa2,
      0x3f,
      0x28,
      0x6d,
      0x20,
      0x11,
      0x0a,
      0xf0,
      0x64,
      0x39,
      0xd7,
      0xe9,
      0x5c
    ] => Some((
      1823,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x34, 0xe3, 0xcd, 0xa3, 0xff, 0x16, 0x11, 0xd1, 0x0c, 0x54, 0xb2, 0x0b, 0x48, 0xac, 0x39, 0x5a, 0x4d, 0xce,
            0x2a, 0x27, 0xe2, 0x61, 0x41, 0x3a, 0xe5, 0x59, 0x14, 0x24, 0x40, 0x2b, 0xe0, 0xec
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
    1792 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewPortrait::get_animation_time_6b94465615(
        receiver as *mut crate::native::client::ui::misc::CharaViewPortrait,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    1793 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewPortrait::import_portrait_data_7db97087a2(
        receiver as *mut crate::native::client::ui::misc::CharaViewPortrait,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::misc::ExportedPortraitData
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1794 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewPortrait::is_animation_paused_7c18618963(
        receiver as *mut crate::native::client::ui::misc::CharaViewPortrait,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1795 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewPortrait::reset_camera_4721e4da36(
        receiver as *mut crate::native::client::ui::misc::CharaViewPortrait,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1796 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewPortrait::reset_eye_direction_e939b0613d(
        receiver as *mut crate::native::client::ui::misc::CharaViewPortrait,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1797 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewPortrait::reset_head_direction_ec01e66bf4(
        receiver as *mut crate::native::client::ui::misc::CharaViewPortrait,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1798 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewPortrait::set_ambient_lighting_brightness_2eb131fee3(
        receiver as *mut crate::native::client::ui::misc::CharaViewPortrait,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1799 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewPortrait::set_ambient_lighting_color_82013b4585(
        receiver as *mut crate::native::client::ui::misc::CharaViewPortrait,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1800 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewPortrait::set_background_abc4c22df1(
        receiver as *mut crate::native::client::ui::misc::CharaViewPortrait,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1801 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewPortrait::set_camera_position_cfcc2148ed(
        receiver as *mut crate::native::client::ui::misc::CharaViewPortrait,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::math::HalfVector4,
        (check(args, 1, 11, 8)?) as *mut crate::native::common::math::HalfVector4
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1802 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewPortrait::set_camera_zoom_16d81d5c4e(
        receiver as *mut crate::native::client::ui::misc::CharaViewPortrait,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1803 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewPortrait::set_directional_lighting_angle_2d152d2ff5(
        receiver as *mut crate::native::client::ui::misc::CharaViewPortrait,
        context,
        (check(args, 0, 4, 16)?) as i16,
        (check(args, 1, 4, 16)?) as i16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1804 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewPortrait::set_directional_lighting_brightness_dbbebbeb02(
        receiver as *mut crate::native::client::ui::misc::CharaViewPortrait,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1805 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewPortrait::set_directional_lighting_color_76fe1d2eca(
        receiver as *mut crate::native::client::ui::misc::CharaViewPortrait,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1806 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewPortrait::set_expression_78489ed2d5(
        receiver as *mut crate::native::client::ui::misc::CharaViewPortrait,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1807 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewPortrait::set_eye_direction_06bb1051ce(
        receiver as *mut crate::native::client::ui::misc::CharaViewPortrait,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32),
        f32::from_bits((check(args, 1, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1808 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewPortrait::set_head_direction_bdc20e7f11(
        receiver as *mut crate::native::client::ui::misc::CharaViewPortrait,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32),
        f32::from_bits((check(args, 1, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1809 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewPortrait::set_pose_e3d1117d8a(
        receiver as *mut crate::native::client::ui::misc::CharaViewPortrait,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1810 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewPortrait::set_pose_timed_56f27d7aad(
        receiver as *mut crate::native::client::ui::misc::CharaViewPortrait,
        context,
        (check(args, 0, 3, 16)?) as u16,
        f32::from_bits((check(args, 1, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1811 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewPortrait::setup_56309b4fc1(
        receiver as *mut crate::native::client::ui::misc::CharaViewPortrait,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::ui::misc::CharaViewCharacterData,
        (check(args, 2, 11, 8)?) as *mut crate::native::client::ui::agent::AgentInterface,
        (check(args, 3, 6, 32)?) as i32,
        (check(args, 4, 7, 64)?) as u64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1812 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewPortrait::toggle_animation_playback_7551e7fec7(
        receiver as *mut crate::native::client::ui::misc::CharaViewPortrait,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1813 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewPortrait::toggle_character_visibility_ba484f49c8(
        receiver as *mut crate::native::client::ui::misc::CharaViewPortrait,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1814 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::CharaViewPortrait::toggle_gear_visibility_b0d7a31534(
        receiver as *mut crate::native::client::ui::misc::CharaViewPortrait,
        context,
        (check_bool(args, 0)?) as u8,
        (check_bool(args, 1)?) as u8,
        (check_bool(args, 2)?) as u8,
        (check_bool(args, 3)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1815 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::config_module_members::ConfigEventInterface::on_config_change_b3d5112d06(
        receiver as *mut crate::native::client::ui::misc::config_module_members::ConfigEventInterface,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1816 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::ConfigModule::get_value_by_index_0a1d2f5f7a(
        receiver as *mut crate::native::client::ui::misc::ConfigModule,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1817 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::ConfigModule::is_value_changed_c4aee7056c(
        receiver as *mut crate::native::client::ui::misc::ConfigModule,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1818 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::ConfigModule::register_config_event_5cba4d1ab3(
        receiver as *mut crate::native::client::ui::misc::ConfigModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::misc::config_module_members::ConfigEventInterface
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1819 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::ConfigModule::reset_options_by_category_mask_4aa904b16e(
        receiver as *mut crate::native::client::ui::misc::ConfigModule,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1820 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::ConfigModule::set_value_by_index_5259fb482f(
        receiver as *mut crate::native::client::ui::misc::ConfigModule,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 6, 32)?) as i32,
        (check_bool(args, 3)?) as u8,
        (check_bool(args, 4)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1821 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::ConfigModule::unregister_config_event_e951820e05(
        receiver as *mut crate::native::client::ui::misc::ConfigModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::misc::config_module_members::ConfigEventInterface
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1822 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::EmoteHistoryModule::add_to_favorites_bdf021066c(
        receiver as *mut crate::native::client::ui::misc::EmoteHistoryModule,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1823 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::EmoteHistoryModule::add_to_history_2d18aba23f(
        receiver as *mut crate::native::client::ui::misc::EmoteHistoryModule,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
