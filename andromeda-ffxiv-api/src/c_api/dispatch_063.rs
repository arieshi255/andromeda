use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xa5,
      0xd5,
      0x97,
      0x13,
      0xfa,
      0x70,
      0xce,
      0x95,
      0x68,
      0x4d,
      0x4f,
      0x32,
      0x58,
      0x3f,
      0xc5,
      0xef
    ] => Some((
      2016,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0a, 0x0c, 0x28, 0x54, 0xd2, 0x7c, 0x5b, 0x7e, 0x87, 0x32, 0xd3, 0xb5, 0x03, 0x33, 0x8c, 0xf4, 0x81, 0xdf,
            0x19, 0xf9, 0xa0, 0xfa, 0x9d, 0x27, 0xf3, 0xb0, 0x07, 0x64, 0x51, 0xec, 0x86, 0x0f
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
      0x7c,
      0x26,
      0xb7,
      0xbf,
      0x4f,
      0x28,
      0xe1,
      0x45,
      0x43,
      0xbc,
      0x24,
      0xb9,
      0xf8,
      0xec,
      0x41,
      0x3a
    ] => Some((
      2017,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x65, 0x85, 0x39, 0x81, 0x00, 0xf4, 0x64, 0x2b, 0x10, 0x08, 0x07, 0x69, 0xdf, 0x25, 0xc9, 0xfe, 0x37, 0x23,
            0xc4, 0x38, 0xf8, 0x6d, 0x15, 0xb1, 0xb4, 0x1c, 0xd3, 0xdf, 0x90, 0x4d, 0xc2, 0x15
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
      0x99,
      0xb2,
      0x46,
      0xb0,
      0x30,
      0x71,
      0xc0,
      0x0f,
      0x4b,
      0xd5,
      0xc6,
      0x3c,
      0xf9,
      0x9e,
      0x76
    ] => Some((
      2018,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcd, 0x50, 0x51, 0xb0, 0x73, 0x33, 0xe4, 0x78, 0xfb, 0x3e, 0xe4, 0xa3, 0xc6, 0xd4, 0xc1, 0xf2, 0x06, 0x1a,
            0x55, 0xa6, 0x9c, 0xe9, 0x34, 0xb1, 0x49, 0x9a, 0x89, 0xc2, 0x4b, 0x4c, 0xf5, 0xf7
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
      0x2b,
      0x25,
      0x0e,
      0xab,
      0x87,
      0x04,
      0x1f,
      0xb8,
      0x23,
      0x4c,
      0x50,
      0xed,
      0x84,
      0xaf,
      0x76,
      0x28
    ] => Some((
      2019,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x40, 0x61, 0x7b, 0xa6, 0xac, 0x1b, 0x86, 0xb0, 0xca, 0xd8, 0xcd, 0xe6, 0x10, 0x64, 0x04, 0x90, 0xa3, 0x76,
            0x8c, 0xfa, 0x5b, 0x5b, 0x6d, 0x68, 0xde, 0x96, 0xd6, 0xc1, 0x15, 0x0c, 0x29, 0x29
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
      0x37,
      0x4b,
      0xfa,
      0x1f,
      0xa7,
      0x7f,
      0xd7,
      0x1c,
      0xca,
      0xe4,
      0x56,
      0x48,
      0x0b,
      0x77,
      0xa3,
      0xc9
    ] => Some((
      2020,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc5, 0x62, 0x31, 0x49, 0xbd, 0x09, 0x00, 0x7e, 0x73, 0x74, 0x78, 0x42, 0xce, 0x61, 0x34, 0x81, 0xc0, 0x26,
            0x17, 0xbd, 0x7f, 0x3a, 0xb3, 0xb6, 0xcb, 0xb9, 0xf3, 0x49, 0x12, 0xed, 0x9d, 0xef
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
      0x2a,
      0x0e,
      0xdf,
      0x64,
      0x84,
      0x5b,
      0x7d,
      0x78,
      0x9b,
      0x99,
      0xc3,
      0xc9,
      0x03,
      0xfa,
      0xd0,
      0x94
    ] => Some((
      2021,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xaf, 0x5d, 0xd6, 0x18, 0x14, 0x72, 0x18, 0x41, 0xa8, 0xff, 0x75, 0x64, 0x33, 0x3b, 0xaf, 0xba, 0x1d, 0x7a,
            0xae, 0x65, 0xd7, 0xed, 0xc5, 0x89, 0x57, 0xa2, 0x5a, 0xea, 0xf1, 0x0a, 0xd9, 0x68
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
      0x6e,
      0x3b,
      0xa2,
      0xed,
      0x3d,
      0x72,
      0x11,
      0xc9,
      0x12,
      0x5b,
      0xb8,
      0x68,
      0x9d,
      0x10,
      0xad,
      0xb9
    ] => Some((
      2022,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6f, 0xe3, 0x51, 0x27, 0xfb, 0xb6, 0xfc, 0x14, 0x9b, 0x97, 0xfa, 0xbc, 0x1c, 0xf7, 0xdb, 0x4e, 0xb2, 0x8b,
            0xf1, 0xd7, 0x3a, 0xe9, 0x41, 0x2f, 0x45, 0xe8, 0x3b, 0x3d, 0x96, 0x9f, 0x50, 0xf5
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
      0x9f,
      0x40,
      0x45,
      0x65,
      0x48,
      0xb3,
      0x2e,
      0x20,
      0x41,
      0xd2,
      0x13,
      0x1c,
      0xbb,
      0xae,
      0xf4,
      0x40
    ] => Some((
      2023,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x12, 0xea, 0x70, 0x16, 0x71, 0xfd, 0xe9, 0xcc, 0x89, 0x7b, 0xc5, 0x3b, 0x64, 0x3e, 0xed, 0xb6, 0x26, 0x36,
            0xc1, 0x5b, 0xbd, 0xfb, 0x3e, 0x20, 0x54, 0xaf, 0xb6, 0x62, 0xf8, 0x7d, 0x31, 0xc5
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
      0xe0,
      0x8d,
      0x44,
      0xd5,
      0xfd,
      0x36,
      0xd7,
      0xc8,
      0xdf,
      0xb3,
      0x3b,
      0x46,
      0x53,
      0xc3,
      0x18,
      0x34
    ] => Some((
      2024,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x35, 0x60, 0x41, 0xfc, 0xcd, 0x01, 0x1e, 0xa9, 0x0a, 0x67, 0x9f, 0x65, 0x3e, 0x50, 0x33, 0x26, 0x51, 0x7e,
            0xab, 0xd3, 0xdf, 0x16, 0x10, 0x48, 0x4d, 0x0f, 0xf6, 0x1c, 0x7a, 0x2e, 0x64, 0xc8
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
      0x58,
      0x62,
      0x1f,
      0xfe,
      0x13,
      0xcd,
      0x1a,
      0x80,
      0x9c,
      0x51,
      0xa8,
      0x64,
      0xbf,
      0x91,
      0x48,
      0x95
    ] => Some((
      2025,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdf, 0x96, 0xe4, 0xdd, 0x09, 0x2d, 0x81, 0x27, 0xaa, 0x91, 0x56, 0xf1, 0xf4, 0xdd, 0x5c, 0x14, 0x29, 0x99,
            0xde, 0xfa, 0x93, 0xf2, 0xf1, 0x18, 0xf1, 0xd2, 0x97, 0x76, 0x7c, 0xc8, 0xfe, 0x7a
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
      0xba,
      0xbe,
      0xcc,
      0x31,
      0x1b,
      0x00,
      0xc1,
      0xaf,
      0x21,
      0x25,
      0xba,
      0x24,
      0x10,
      0x93,
      0x55,
      0xc7
    ] => Some((
      2026,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x92, 0xc5, 0x5f, 0x8a, 0x96, 0x2c, 0xa2, 0x63, 0x80, 0x3c, 0x59, 0x7c, 0x4f, 0x6e, 0x24, 0x65, 0xc3, 0x72,
            0x88, 0xab, 0x06, 0x20, 0x24, 0xd6, 0x4f, 0x3a, 0x71, 0xa2, 0xb8, 0xbb, 0x02, 0xa9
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
      0x7e,
      0x08,
      0xa0,
      0xf4,
      0xf5,
      0x56,
      0xfe,
      0x0a,
      0x72,
      0x03,
      0x2b,
      0x44,
      0xa1,
      0x18,
      0x71
    ] => Some((
      2027,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x35, 0xe7, 0xa5, 0x19, 0xbf, 0x98, 0x81, 0xf9, 0x83, 0x21, 0x8a, 0x40, 0x7c, 0xf2, 0x3e, 0xdb, 0xe8, 0x05,
            0x77, 0x18, 0x6d, 0xf4, 0x22, 0xcb, 0xfb, 0xdc, 0x4d, 0x5e, 0x8d, 0x53, 0x84, 0xd8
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
      0x1b,
      0xfa,
      0xe0,
      0x5b,
      0xd8,
      0xe6,
      0xae,
      0x33,
      0x65,
      0xa9,
      0xca,
      0x2b,
      0xd9,
      0x06,
      0x91,
      0xa4
    ] => Some((
      2028,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb3, 0xc6, 0xff, 0x94, 0xe3, 0x6c, 0xcd, 0x41, 0xd2, 0x13, 0x88, 0x44, 0xa9, 0x9e, 0x8e, 0x3e, 0xd1, 0x4f,
            0xad, 0xf3, 0x02, 0xe1, 0xd9, 0xa5, 0x2b, 0x52, 0x95, 0xe5, 0x05, 0x35, 0x60, 0xc6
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
      0x5e,
      0x9d,
      0x45,
      0x05,
      0xac,
      0x0d,
      0x50,
      0x30,
      0x72,
      0x9f,
      0xe3,
      0xcc,
      0x99,
      0x49,
      0x37,
      0xdf
    ] => Some((
      2029,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5d, 0xb7, 0x29, 0x04, 0xa3, 0x62, 0xc7, 0xf1, 0x51, 0xac, 0xb4, 0xe2, 0xb5, 0x10, 0x1a, 0x3e, 0xef, 0xb4,
            0x20, 0x24, 0xdc, 0xb0, 0xdf, 0x7e, 0x60, 0xe3, 0xd5, 0xe1, 0xaa, 0xa4, 0x6c, 0x62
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
      0x00,
      0x6b,
      0x17,
      0x21,
      0x64,
      0x09,
      0x39,
      0x96,
      0x51,
      0xb4,
      0xc6,
      0x14,
      0xd5,
      0x4c,
      0xcd,
      0xfe
    ] => Some((
      2030,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf8, 0x7b, 0xd9, 0x29, 0xdb, 0x46, 0x86, 0xf3, 0x4a, 0x6a, 0xc9, 0x1d, 0x6b, 0xb8, 0xe9, 0x94, 0xe4, 0x08,
            0xc1, 0x47, 0xa1, 0xf3, 0x1a, 0x44, 0x78, 0xb4, 0xbe, 0x75, 0xec, 0x14, 0x1d, 0xf1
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
      0x5f,
      0x42,
      0xbc,
      0xd2,
      0xad,
      0x51,
      0xaf,
      0x07,
      0x7a,
      0xc1,
      0xa3,
      0xdc,
      0xd4,
      0x1a,
      0xbe,
      0xfd
    ] => Some((
      2031,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd3, 0x61, 0xf6, 0x0a, 0x48, 0xa3, 0x2e, 0x3b, 0x68, 0xb7, 0x10, 0x5d, 0x11, 0xaa, 0xd7, 0xab, 0x67, 0xc1,
            0xbb, 0xe4, 0x3a, 0x04, 0xd6, 0xf0, 0x51, 0x61, 0x8a, 0xcb, 0x01, 0x6a, 0x0f, 0x7b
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
      0x25,
      0xba,
      0xa9,
      0x5a,
      0x78,
      0xa1,
      0x7e,
      0x11,
      0x57,
      0x53,
      0xd7,
      0x84,
      0x67,
      0xca,
      0xd2,
      0xeb
    ] => Some((
      2032,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfb, 0xb5, 0x43, 0x29, 0xd1, 0x4a, 0x5c, 0x6a, 0x43, 0xc1, 0x39, 0x44, 0x94, 0x24, 0xa9, 0x9f, 0x2a, 0x6d,
            0x01, 0x0d, 0xa6, 0x0c, 0xf2, 0x8e, 0x44, 0x19, 0xa0, 0xda, 0x49, 0x5d, 0x17, 0x66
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
      0xad,
      0x5a,
      0xf2,
      0x20,
      0x60,
      0xe8,
      0x26,
      0x93,
      0x28,
      0xb4,
      0x60,
      0xd7,
      0x40,
      0xc6,
      0x25,
      0xcb
    ] => Some((
      2033,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x43, 0xa9, 0xea, 0x7b, 0x92, 0x7f, 0xc7, 0x8d, 0x83, 0x2f, 0x01, 0x24, 0xe5, 0xda, 0xd3, 0xc6, 0x00, 0xf6,
            0xc7, 0x73, 0xa8, 0xd8, 0x32, 0xb7, 0x67, 0xa1, 0xb6, 0x6d, 0x79, 0x39, 0xdb, 0x6a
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
      0x0a,
      0xaa,
      0x9e,
      0x07,
      0x81,
      0xc5,
      0xbf,
      0x97,
      0xc6,
      0xd5,
      0x6f,
      0x4f,
      0xaa,
      0x27,
      0xad,
      0xd2
    ] => Some((
      2034,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x19, 0xcb, 0x19, 0x33, 0xf1, 0x76, 0xd9, 0x2d, 0x99, 0x5f, 0x15, 0xea, 0xd3, 0x36, 0x8b, 0x92, 0xd9, 0xb0,
            0xaf, 0x18, 0x13, 0x1f, 0x01, 0x6a, 0xc7, 0x7b, 0x91, 0xfd, 0x39, 0x8d, 0xe3, 0x3c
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
      0x63,
      0x24,
      0x37,
      0x6a,
      0xfc,
      0x69,
      0xf5,
      0x57,
      0x51,
      0xac,
      0x9a,
      0x3b,
      0x83,
      0xf7,
      0x93,
      0x8d
    ] => Some((
      2035,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdc, 0x8a, 0x34, 0xb3, 0xca, 0xf3, 0xdf, 0x6a, 0x5d, 0x22, 0x0b, 0x5b, 0xd9, 0xc8, 0xb5, 0x6d, 0x7d, 0xec,
            0xea, 0x6a, 0x55, 0x1f, 0xeb, 0x84, 0x65, 0x2a, 0xab, 0x93, 0x6f, 0xea, 0xf8, 0x76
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
      0x36,
      0xb9,
      0x20,
      0x3d,
      0x74,
      0x1a,
      0x91,
      0xfb,
      0x17,
      0x6d,
      0x67,
      0x97,
      0xf0,
      0xb2,
      0x2b,
      0x85
    ] => Some((
      2036,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0c, 0x24, 0x7a, 0xf3, 0x06, 0x55, 0x09, 0x90, 0x8f, 0x4d, 0x57, 0xab, 0xc4, 0x73, 0x4e, 0x65, 0xdc, 0x43,
            0xb9, 0x1f, 0x06, 0x31, 0x7c, 0xc4, 0x95, 0xa4, 0x08, 0x77, 0xc7, 0x59, 0x8b, 0x82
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
      0xd7,
      0x70,
      0x29,
      0x8c,
      0x7e,
      0x11,
      0xbb,
      0xf8,
      0xcc,
      0x66,
      0xee,
      0x09,
      0x29,
      0x3e,
      0x0b,
      0xfa
    ] => Some((
      2037,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x75, 0x28, 0xd5, 0xa6, 0x37, 0xee, 0x1d, 0x74, 0x38, 0x2c, 0x4a, 0x81, 0x9d, 0x7e, 0x83, 0xd6, 0xae, 0x7d,
            0x04, 0xf3, 0x3e, 0x08, 0xb5, 0xc8, 0xd8, 0x24, 0xa0, 0x13, 0x17, 0x34, 0xba, 0x86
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
      0x73,
      0x90,
      0xb2,
      0x71,
      0x23,
      0xcd,
      0xef,
      0xe5,
      0x10,
      0xcd,
      0x98,
      0x05,
      0x3c,
      0x34,
      0x25,
      0xb1
    ] => Some((
      2038,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2d, 0x78, 0x17, 0xb3, 0x18, 0xb1, 0xfa, 0x29, 0x76, 0xbd, 0xb0, 0xfa, 0x88, 0x24, 0x21, 0x77, 0xa4, 0xb6,
            0xc0, 0x4b, 0xe3, 0x25, 0xe6, 0xc1, 0x23, 0x70, 0x15, 0x34, 0xb6, 0x7a, 0x32, 0x05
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
      0x15,
      0x49,
      0xf5,
      0x07,
      0xdf,
      0x19,
      0x8a,
      0x74,
      0xd1,
      0xd7,
      0xec,
      0x34,
      0x32,
      0x09,
      0x46,
      0x6a
    ] => Some((
      2039,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdc, 0x17, 0x43, 0xa6, 0xb7, 0xe1, 0xe4, 0xa3, 0xce, 0x2d, 0x0f, 0x61, 0xde, 0xe3, 0xff, 0xb7, 0x16, 0xb4,
            0x70, 0x14, 0x04, 0x57, 0xfb, 0x75, 0x1a, 0xce, 0xdf, 0xd3, 0x00, 0xb5, 0x40, 0xf4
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
      0x30,
      0x9b,
      0x9a,
      0x6a,
      0x68,
      0x4e,
      0x9b,
      0x63,
      0xba,
      0x85,
      0x50,
      0xc5,
      0x14,
      0xf5,
      0x8f
    ] => Some((
      2040,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd4, 0x80, 0xd8, 0x81, 0x60, 0x6d, 0x06, 0x47, 0xfe, 0xac, 0xf7, 0x99, 0x00, 0x5b, 0x09, 0x34, 0x2e, 0x6f,
            0x76, 0x63, 0xa7, 0xe3, 0x29, 0xec, 0x8b, 0x1b, 0x47, 0x7f, 0x70, 0x4c, 0xf2, 0xfe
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
      0x71,
      0x77,
      0xd1,
      0x6f,
      0x41,
      0x86,
      0xec,
      0x6f,
      0x20,
      0x5d,
      0xda,
      0xa2,
      0xa5,
      0xfb,
      0x6d,
      0xec
    ] => Some((
      2041,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x10, 0x14, 0x9e, 0x39, 0x54, 0x97, 0x3c, 0x7e, 0x1c, 0xff, 0xd8, 0x51, 0x43, 0xd3, 0x83, 0xb1, 0x89, 0x8f,
            0xfd, 0xbc, 0xc6, 0xb5, 0x77, 0x9d, 0x38, 0x1c, 0xfe, 0x29, 0xc2, 0x86, 0x67, 0x22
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
      0x45,
      0xf1,
      0xe5,
      0x19,
      0x20,
      0x15,
      0x96,
      0x6f,
      0xef,
      0x5b,
      0x56,
      0x19,
      0x02,
      0xeb,
      0x43,
      0xed
    ] => Some((
      2042,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc0, 0x69, 0x52, 0x5b, 0xdd, 0xba, 0x35, 0x1c, 0x63, 0x6c, 0xa7, 0x4d, 0x3b, 0x85, 0xe8, 0x0a, 0x47, 0x74,
            0x79, 0x42, 0x9c, 0x4a, 0x66, 0x8a, 0x60, 0x96, 0xba, 0x03, 0x62, 0x15, 0x1f, 0xeb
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
      0x95,
      0x51,
      0x05,
      0xd0,
      0x7d,
      0xe5,
      0xcd,
      0x89,
      0x6d,
      0x83,
      0x7a,
      0x04,
      0x58,
      0x4b,
      0x71
    ] => Some((
      2043,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xea, 0xa4, 0x86, 0xa6, 0x53, 0xb5, 0x90, 0x97, 0x29, 0xf1, 0x6c, 0x34, 0x48, 0x1f, 0x18, 0x91, 0xb1, 0x04,
            0x21, 0xe4, 0xf9, 0x10, 0xeb, 0xaa, 0xf9, 0x61, 0x6d, 0xe2, 0x3e, 0x26, 0x3d, 0x5a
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
      0x1d,
      0x52,
      0x9f,
      0xe2,
      0xa8,
      0xf9,
      0x7b,
      0x46,
      0x4f,
      0xb1,
      0xdb,
      0xdd,
      0xb3,
      0x83,
      0x7d,
      0x93
    ] => Some((
      2044,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5c, 0xa6, 0x34, 0x8c, 0x43, 0xfc, 0x3c, 0x7b, 0x02, 0xd6, 0x3b, 0xa8, 0x16, 0x28, 0xaf, 0x07, 0xcf, 0x2a,
            0xfc, 0x01, 0xda, 0x2a, 0x97, 0xb1, 0x13, 0x6e, 0xf9, 0x1b, 0x1a, 0x15, 0x9f, 0x95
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
      0x33,
      0xc1,
      0xaf,
      0x98,
      0xaa,
      0xb3,
      0x62,
      0x1b,
      0x17,
      0x97,
      0xcc,
      0xe0,
      0xa1,
      0x3c,
      0x8b
    ] => Some((
      2045,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x94, 0x3c, 0x99, 0x9b, 0x34, 0xd7, 0x15, 0x6d, 0x1e, 0xbb, 0xa5, 0x97, 0x14, 0x9a, 0x76, 0x6d, 0xfb, 0xb7,
            0xee, 0x14, 0xbb, 0x49, 0x4e, 0x10, 0x2d, 0xfb, 0x13, 0x34, 0x23, 0x14, 0xf0, 0x91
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
      0xdd,
      0xce,
      0xb3,
      0x2a,
      0xfe,
      0x8a,
      0xa2,
      0x7a,
      0xa1,
      0x43,
      0x8f,
      0xca,
      0x2c,
      0x9b,
      0x9d,
      0xba
    ] => Some((
      2046,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x35, 0x2d, 0xa7, 0x3e, 0xfa, 0xe1, 0xf2, 0x44, 0xcd, 0xb2, 0x81, 0x7d, 0x49, 0xd0, 0x0f, 0xac, 0xf6, 0xd5,
            0x64, 0xda, 0xa0, 0x75, 0xc0, 0x52, 0x66, 0x3c, 0xa4, 0x43, 0xea, 0xf5, 0x94, 0xb8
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
      0x1f,
      0x96,
      0x90,
      0x24,
      0xdb,
      0x4d,
      0x81,
      0x1a,
      0x4f,
      0x31,
      0xa9,
      0x6f,
      0xee,
      0xa0,
      0x2a
    ] => Some((
      2047,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3a, 0xbe, 0x75, 0x44, 0xaa, 0x28, 0xe0, 0x1a, 0x1f, 0x5c, 0xe4, 0x45, 0x0a, 0x70, 0xfc, 0x73, 0x37, 0xc0,
            0x68, 0x4a, 0x13, 0x61, 0x96, 0xcd, 0xab, 0xbc, 0xad, 0x0a, 0x4b, 0x08, 0x17, 0x40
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
    2016 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_banner_module_a5d59713fa(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2017 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_catalog_search_bookmark_module_7c26b7bf4f(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2018 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_config_module_c899b246b0(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2019 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_craft_module_2b250eab87(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2020 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_cross_world_link_shell_module_374bfa1fa7(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2021 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_data_center_helper_2a0edf6484(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2022 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_description_module_6e3ba2ed3d(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2023 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_emj_module_9f40456548(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2024 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_emote_history_module_e08d44d5fd(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2025 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_excel_module_interface_58621ffe13(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2026 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_extra_command_helper_babecc311b(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2027 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_field_marker_module_ca7e08a0f4(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2028 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_fishing_module_1bfae05bd8(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2029 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_flag_status_module_5e9d4505ac(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2030 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_glasses_module_006b172164(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2031 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_gold_saucer_module_5f42bcd2ad(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2032 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_group_pose_module_25baa95a78(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2033 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_group_pose_stamp_module_ad5af22060(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2034 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_info_module_0aaa9e0781(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2035 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_input_timer_module_6324376afc(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2036 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_item_context_customize_module_36b9203d74(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2037 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_item_finder_module_d770298c7e(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2038 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_item_order_module_7390b27123(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2039 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_job_hud_manual_helper_1549f507df(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2040 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_letter_data_module_3d309b9a6a(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2041 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_log_filter_config_7177d16f41(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2042 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_mji_craftworks_preset_module_45f1e51920(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2043 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_mkd_lore_module_3a955105d0(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2044 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_mkd_support_job_module_1d529fe2a8(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2045 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_mkd_support_job_note_module_6833c1af98(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2046 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_mc_aggre_module_ddceb32afe(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2047 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_minion_list_module_491f969024(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
