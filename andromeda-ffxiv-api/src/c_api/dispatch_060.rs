use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xaa,
      0xb4,
      0xf4,
      0x3a,
      0x33,
      0xea,
      0xe2,
      0x16,
      0xa5,
      0x96,
      0x90,
      0x35,
      0x8b,
      0xdb,
      0x21,
      0x12
    ] => Some((
      1920,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x27, 0x45, 0xe4, 0x48, 0x84, 0x65, 0xa8, 0x50, 0x0b, 0x18, 0x27, 0x19, 0x6c, 0x9b, 0x1a, 0xa4, 0xc7, 0xe2,
            0x2f, 0xd0, 0xe5, 0xa2, 0xec, 0x3f, 0x91, 0x6e, 0xe5, 0x57, 0xb3, 0xdd, 0xf5, 0x60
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
      0x30,
      0xcd,
      0xbc,
      0x33,
      0x2d,
      0xa9,
      0x03,
      0x88,
      0x13,
      0xf0,
      0x0e,
      0x38,
      0xda,
      0xd4,
      0x45,
      0x37
    ] => Some((
      1921,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc4, 0x71, 0x0f, 0xc2, 0xa2, 0x97, 0x1d, 0xb1, 0x0b, 0x55, 0xee, 0x70, 0x9a, 0xa7, 0x62, 0x05, 0x67, 0x9d,
            0x95, 0x8c, 0xa6, 0x7b, 0x97, 0x1e, 0xf6, 0xda, 0xb5, 0x6f, 0x82, 0x90, 0x5b, 0xe8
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
      0x31,
      0x79,
      0xbb,
      0xb4,
      0x00,
      0xd8,
      0x2c,
      0xb8,
      0x69,
      0xfc,
      0x3d,
      0x7a,
      0x07,
      0x1e,
      0xe7,
      0x82
    ] => Some((
      1922,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb8, 0x9d, 0x91, 0xe9, 0x8a, 0xca, 0x61, 0x0f, 0x18, 0x19, 0x8b, 0xe6, 0xca, 0x72, 0x75, 0x98, 0xe6, 0x5b,
            0xdc, 0x19, 0x18, 0x7c, 0x18, 0xc4, 0x15, 0x1a, 0x33, 0x1d, 0x07, 0x00, 0xe8, 0x5f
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
      0x26,
      0xc0,
      0x68,
      0x11,
      0xe3,
      0x21,
      0x4a,
      0xa5,
      0x05,
      0xda,
      0xb7,
      0xb2,
      0x7b,
      0x4e,
      0x8b,
      0xf2
    ] => Some((
      1923,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe8, 0x1f, 0xab, 0x14, 0xa4, 0x19, 0x5d, 0x8e, 0x94, 0x45, 0x54, 0x59, 0x6e, 0xe2, 0xf5, 0x38, 0x63, 0x56,
            0xa0, 0x0d, 0x5a, 0xd9, 0x46, 0xd5, 0xe4, 0xfe, 0xbd, 0x42, 0xaa, 0x76, 0x0b, 0x0e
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
      0x0f,
      0xb4,
      0xfc,
      0x5b,
      0xcd,
      0xd2,
      0x8e,
      0x0a,
      0x3d,
      0xa5,
      0x68,
      0xc0,
      0x94,
      0x7a,
      0x8d,
      0x2c
    ] => Some((
      1924,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf1, 0x21, 0x4e, 0xfe, 0x3b, 0x17, 0x37, 0x90, 0xcc, 0x43, 0x33, 0x44, 0x1e, 0x65, 0xff, 0xf7, 0x65, 0x01,
            0xef, 0xb0, 0xd9, 0x84, 0x6c, 0xdf, 0x89, 0x80, 0xcd, 0xd1, 0xd8, 0xa6, 0x3c, 0x94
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
      0xe9,
      0x5f,
      0xc0,
      0x33,
      0x74,
      0xec,
      0xc9,
      0xb0,
      0x42,
      0x38,
      0x09,
      0x63,
      0xae,
      0xeb,
      0xea,
      0x77
    ] => Some((
      1925,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x21, 0xbc, 0x70, 0xc5, 0x95, 0x95, 0x88, 0x74, 0xa7, 0x9e, 0x1a, 0x48, 0x43, 0x82, 0xae, 0xdf, 0x04, 0x8d,
            0xc3, 0xdc, 0x6a, 0xf8, 0xbc, 0x39, 0x12, 0x0d, 0xc4, 0x83, 0x18, 0xfd, 0x40, 0x6d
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
      0x0b,
      0xa7,
      0xa5,
      0x99,
      0xbb,
      0x62,
      0x4e,
      0x06,
      0x9e,
      0x9f,
      0x2a,
      0x6c,
      0x47,
      0xf8,
      0xa6,
      0xdc
    ] => Some((
      1926,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x18, 0x8a, 0x88, 0x3e, 0x0f, 0x3f, 0xcb, 0x90, 0xd0, 0x06, 0x94, 0x03, 0x36, 0xd0, 0xf5, 0x9d, 0x8d, 0x1d,
            0xcc, 0xb8, 0xd6, 0x48, 0x17, 0x72, 0x0b, 0x89, 0x1c, 0xf6, 0xa0, 0x63, 0x38, 0xaf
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
      0x98,
      0x81,
      0x6c,
      0x22,
      0x54,
      0x75,
      0x8a,
      0x2d,
      0x94,
      0x07,
      0x62,
      0x7f,
      0xd3,
      0x2b,
      0xdd,
      0xfb
    ] => Some((
      1927,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x29, 0x4a, 0x18, 0xb9, 0x24, 0x8b, 0x92, 0x6c, 0xe7, 0x6f, 0xc8, 0x99, 0xbc, 0xec, 0xe3, 0xc8, 0x13, 0xb9,
            0xf6, 0xea, 0x39, 0xc8, 0xd3, 0x83, 0x50, 0xf1, 0x14, 0x42, 0x22, 0xeb, 0x00, 0xd9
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
      0x59,
      0x7e,
      0x2b,
      0x68,
      0x4c,
      0xb1,
      0x95,
      0x85,
      0x17,
      0xd6,
      0xbe,
      0x46,
      0x9e,
      0x24,
      0xcb,
      0xfe
    ] => Some((
      1928,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa0, 0x2f, 0x06, 0x28, 0xa2, 0xb1, 0x93, 0x96, 0x37, 0x88, 0x00, 0xe2, 0xed, 0xfd, 0xf8, 0x27, 0xf8, 0x34,
            0xa0, 0xf6, 0x12, 0xee, 0x3e, 0x9d, 0x3d, 0xb3, 0xbe, 0x74, 0x37, 0x3a, 0x2e, 0x2c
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
      0x16,
      0x0b,
      0xb0,
      0x48,
      0x78,
      0xa4,
      0x86,
      0x1d,
      0xea,
      0x27,
      0xe1,
      0xf1,
      0x46,
      0x64,
      0xf2,
      0xbf
    ] => Some((
      1929,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc2, 0x29, 0x24, 0x30, 0xd0, 0x94, 0xac, 0x34, 0x5b, 0x35, 0x13, 0xc4, 0xe3, 0xfb, 0xca, 0x09, 0xb4, 0x2c,
            0x72, 0xec, 0x9b, 0xba, 0xea, 0x93, 0x40, 0x4e, 0x9b, 0xe4, 0xe8, 0x1b, 0x25, 0x40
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
      0xad,
      0x34,
      0xf8,
      0xac,
      0xdb,
      0x7f,
      0x81,
      0x56,
      0x19,
      0xc5,
      0x54,
      0x9a,
      0x07,
      0xe7,
      0xc5,
      0x5d
    ] => Some((
      1930,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x18, 0xf2, 0x51, 0x41, 0x97, 0x6b, 0x83, 0xe3, 0xb3, 0xde, 0x9a, 0xae, 0x30, 0x38, 0xcd, 0xa0, 0x5c, 0x69,
            0x2a, 0x84, 0xf4, 0x73, 0x9c, 0x50, 0x38, 0x80, 0x78, 0xb7, 0x3e, 0x32, 0x9a, 0x68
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
      0x49,
      0x9a,
      0x5f,
      0xea,
      0xf2,
      0xbb,
      0xc3,
      0x41,
      0xdb,
      0xfa,
      0x72,
      0x7d,
      0x1b,
      0x27,
      0x01,
      0xff
    ] => Some((
      1931,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x45, 0xf9, 0x4f, 0x6b, 0x24, 0xbf, 0xca, 0x08, 0x0e, 0xce, 0x4a, 0xc6, 0x3b, 0xa0, 0x4b, 0x45, 0x77, 0x6e,
            0x9a, 0x75, 0x13, 0xaa, 0x9c, 0xb0, 0x83, 0xc5, 0x8f, 0x06, 0x39, 0x76, 0x68, 0x24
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
      0x83,
      0xe4,
      0xca,
      0x34,
      0x2b,
      0xe7,
      0x57,
      0x94,
      0xd2,
      0x5c,
      0xd3,
      0x6b,
      0x5e,
      0x6d,
      0x82,
      0xc3
    ] => Some((
      1932,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfa, 0xfb, 0x3a, 0xed, 0xe6, 0x39, 0x34, 0x58, 0x33, 0x58, 0x72, 0x80, 0x20, 0xa8, 0x25, 0xb8, 0xb6, 0x81,
            0x24, 0x99, 0xfa, 0x2a, 0x8b, 0x8c, 0xb1, 0xaf, 0x8c, 0x36, 0x7d, 0x6c, 0xee, 0x22
          ]
        },
        argument_count: 3,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xa7,
      0x03,
      0xaf,
      0xe8,
      0x1c,
      0x38,
      0x42,
      0x63,
      0x5b,
      0x65,
      0x0a,
      0xd6,
      0x59,
      0x72,
      0x46,
      0x41
    ] => Some((
      1933,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8b, 0xad, 0xe5, 0x36, 0xf6, 0x2c, 0xcb, 0x33, 0x5d, 0xd7, 0xe6, 0x86, 0x24, 0x16, 0x61, 0x18, 0xc1, 0x29,
            0xb1, 0x2d, 0x86, 0x04, 0x29, 0xc0, 0xbe, 0xb8, 0x1d, 0xd2, 0xbd, 0x51, 0x69, 0xf5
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
      0x7b,
      0xc2,
      0xaf,
      0x6d,
      0xf3,
      0xf3,
      0xe0,
      0x2e,
      0xe0,
      0x1c,
      0xba,
      0x7c,
      0x03,
      0xb6,
      0xf8,
      0xcf
    ] => Some((
      1934,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0e, 0x8c, 0x4f, 0x26, 0x1b, 0xc7, 0xda, 0xfb, 0x51, 0x7d, 0x5d, 0xa5, 0xfb, 0xff, 0x6f, 0x80, 0x03, 0x17,
            0xe3, 0x82, 0x56, 0xdd, 0xd5, 0x63, 0x03, 0xec, 0xf3, 0xaf, 0xf8, 0xdf, 0x1e, 0x61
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
      0xcf,
      0xda,
      0x48,
      0x88,
      0x28,
      0x9a,
      0x78,
      0x4b,
      0xd2,
      0x9d,
      0xc3,
      0xca,
      0x81,
      0x43,
      0x1e,
      0xac
    ] => Some((
      1935,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7e, 0xef, 0x4c, 0xf9, 0x16, 0x63, 0xad, 0xa1, 0x35, 0x48, 0xfd, 0x26, 0x01, 0x9e, 0xe2, 0x07, 0x46, 0x72,
            0x5d, 0xb6, 0x91, 0x20, 0x3f, 0x87, 0x51, 0xd6, 0x91, 0x74, 0x0f, 0x87, 0xbe, 0x83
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
      0x8e,
      0xaa,
      0x84,
      0x96,
      0x9b,
      0xbe,
      0xc8,
      0x13,
      0x60,
      0x56,
      0xa7,
      0x79,
      0x75,
      0xa0,
      0xec
    ] => Some((
      1936,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x20, 0x77, 0x2a, 0x73, 0x89, 0x96, 0x75, 0x57, 0x4c, 0xda, 0xb5, 0x70, 0xcc, 0x48, 0x65, 0x58, 0x31, 0x44,
            0x56, 0x19, 0x8e, 0x94, 0xa2, 0x00, 0x1f, 0x66, 0x07, 0x46, 0x06, 0x1b, 0xfe, 0x32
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
      0xed,
      0x8e,
      0xac,
      0x47,
      0x00,
      0x28,
      0x56,
      0xda,
      0x9d,
      0x6b,
      0x42,
      0x00,
      0x90,
      0x8d,
      0x3d,
      0x45
    ] => Some((
      1937,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x76, 0x88, 0xb1, 0xdb, 0x9f, 0x5c, 0x18, 0x9b, 0xd5, 0x07, 0x12, 0xc1, 0x8f, 0x2c, 0x7e, 0xe2, 0xb7, 0xa2,
            0x29, 0xf4, 0xfd, 0x09, 0xe2, 0x51, 0x5b, 0x0e, 0x03, 0x9e, 0x2c, 0x42, 0x20, 0xc6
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
      0xe6,
      0xb0,
      0x1a,
      0xf5,
      0xdd,
      0xbd,
      0xeb,
      0xe1,
      0xfb,
      0x71,
      0x1c,
      0x85,
      0x61,
      0x13,
      0xf9,
      0x85
    ] => Some((
      1938,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa9, 0x0a, 0x78, 0x0f, 0xb6, 0x24, 0x59, 0x2d, 0xbd, 0x31, 0x7c, 0xa1, 0xe7, 0xa9, 0x12, 0x3b, 0x02, 0x46,
            0x3f, 0x83, 0x92, 0xd0, 0xa4, 0x8d, 0x22, 0x70, 0xaa, 0x10, 0xe6, 0xf0, 0x5a, 0x48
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
      0xf2,
      0x35,
      0x61,
      0xb7,
      0xa5,
      0x27,
      0xf2,
      0x3f,
      0xa7,
      0x33,
      0x53,
      0xbf,
      0x4d,
      0xf8,
      0xa2,
      0x8a
    ] => Some((
      1939,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf1, 0x47, 0xd7, 0xce, 0xdc, 0xad, 0x57, 0x48, 0x67, 0x2c, 0x28, 0x86, 0xfc, 0xcc, 0x52, 0x8d, 0xc3, 0x44,
            0x35, 0x8e, 0x6f, 0x73, 0xbc, 0x64, 0x2b, 0xe6, 0x6f, 0x72, 0xdb, 0x7b, 0x99, 0x84
          ]
        },
        argument_count: 0,
        result_kind: 3,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x9c,
      0x88,
      0x42,
      0xbc,
      0xeb,
      0x95,
      0xfd,
      0x20,
      0x7b,
      0xf3,
      0xa9,
      0x45,
      0xf1,
      0x1e,
      0xcd,
      0x79
    ] => Some((
      1940,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3b, 0x73, 0x31, 0x11, 0x8b, 0x2f, 0xea, 0xd6, 0xbe, 0x79, 0x54, 0x58, 0x07, 0x54, 0x72, 0x15, 0x46, 0x67,
            0x99, 0x28, 0x1f, 0xaf, 0xde, 0x30, 0x44, 0x7a, 0xc2, 0xe3, 0xf3, 0x31, 0x6f, 0x36
          ]
        },
        argument_count: 0,
        result_kind: 3,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x47,
      0x4b,
      0xbd,
      0x21,
      0x06,
      0x04,
      0xd1,
      0x42,
      0x47,
      0xce,
      0x3b,
      0x26,
      0x4b,
      0xb3,
      0x7a,
      0x01
    ] => Some((
      1941,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x36, 0x27, 0x9b, 0x55, 0x56, 0x54, 0x9d, 0x88, 0x76, 0xac, 0x0b, 0x02, 0x61, 0x21, 0x63, 0xe3, 0xad, 0x13,
            0xad, 0x4e, 0x38, 0x68, 0x8b, 0x67, 0xeb, 0x98, 0xef, 0x5a, 0x3b, 0x38, 0xd0, 0x0e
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
      0x18,
      0x4c,
      0xfc,
      0xcf,
      0x59,
      0xad,
      0xa4,
      0x10,
      0x80,
      0x29,
      0x80,
      0x2c,
      0x94,
      0xfe,
      0x95,
      0xe5
    ] => Some((
      1942,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x63, 0xe2, 0xf8, 0x0a, 0x66, 0xce, 0x1a, 0xaa, 0x0b, 0x51, 0x15, 0xaf, 0xbf, 0x50, 0x33, 0xde, 0xd4, 0x86,
            0x03, 0xc5, 0x73, 0xb8, 0xfb, 0x9e, 0x09, 0x80, 0x55, 0x97, 0x33, 0x1c, 0x46, 0xc5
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
      0x59,
      0xff,
      0x81,
      0xd7,
      0x78,
      0x6a,
      0x5d,
      0xce,
      0xda,
      0xeb,
      0x16,
      0xe0,
      0xbf,
      0xe2,
      0xc7
    ] => Some((
      1943,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x79, 0x14, 0xa0, 0xc3, 0xf8, 0x31, 0xdd, 0x5c, 0x7a, 0xa9, 0x0b, 0x67, 0xdd, 0x5a, 0xd8, 0xe1, 0x1f, 0x7c,
            0x90, 0xfd, 0x51, 0x25, 0x27, 0x10, 0x63, 0x2a, 0x15, 0x37, 0xc0, 0xe1, 0x5d, 0x3c
          ]
        },
        argument_count: 4,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x2e,
      0x8e,
      0xbf,
      0xb9,
      0xb1,
      0xf1,
      0x62,
      0xb1,
      0x9b,
      0xe9,
      0x9b,
      0x24,
      0xf7,
      0xb1,
      0x9a,
      0x77
    ] => Some((
      1944,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6d, 0xf6, 0x21, 0x39, 0xf8, 0xf5, 0x70, 0x1a, 0x15, 0x3e, 0xf9, 0x56, 0x58, 0x95, 0xd7, 0xcc, 0x24, 0x24,
            0xd9, 0xe8, 0xfa, 0x0b, 0xb7, 0xeb, 0x3a, 0xd4, 0xad, 0x16, 0x2e, 0x7a, 0x6c, 0xa4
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
      0x4e,
      0xaa,
      0x2a,
      0x41,
      0x6e,
      0xff,
      0x86,
      0x56,
      0xbe,
      0x8f,
      0x17,
      0x9e,
      0xc6,
      0xb9,
      0x84,
      0xfa
    ] => Some((
      1945,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbb, 0xa1, 0x71, 0xf4, 0xc9, 0x59, 0x5c, 0x8e, 0x45, 0x67, 0x7e, 0x4a, 0x5c, 0x24, 0x3f, 0xe3, 0xdd, 0x80,
            0x87, 0x8c, 0x8d, 0xd3, 0x9e, 0xe9, 0xaa, 0xf0, 0xa2, 0xfc, 0xbe, 0x4b, 0x15, 0xf9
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
      0x15,
      0xa4,
      0xf2,
      0x86,
      0x68,
      0xac,
      0x59,
      0xc8,
      0x25,
      0xbb,
      0x72,
      0xb6,
      0x20,
      0x6f,
      0xf6
    ] => Some((
      1946,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x74, 0x08, 0x8d, 0x74, 0x6d, 0x63, 0x9d, 0x58, 0x7a, 0x94, 0x1d, 0xd2, 0x64, 0x3a, 0x90, 0xef, 0xd1, 0x8a,
            0xfa, 0x8e, 0xa9, 0x1e, 0x1a, 0x19, 0x4d, 0x50, 0xad, 0x68, 0xb1, 0xc2, 0x2a, 0x61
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
      0xbf,
      0x58,
      0x33,
      0xf1,
      0x08,
      0x57,
      0xa3,
      0x99,
      0x11,
      0x8f,
      0xbd,
      0xbe,
      0x05,
      0x04,
      0x80,
      0x1b
    ] => Some((
      1947,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0f, 0xfd, 0x95, 0x0f, 0x0a, 0xaa, 0x21, 0x9a, 0x84, 0x03, 0x5e, 0xaf, 0xc8, 0x5f, 0x40, 0x80, 0xe5, 0x1b,
            0x00, 0x11, 0x46, 0xe0, 0x89, 0x52, 0xcd, 0x26, 0xc1, 0xc0, 0xbc, 0xfc, 0x90, 0x16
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
      0xc9,
      0xbb,
      0x69,
      0x0c,
      0x43,
      0x52,
      0x22,
      0x4e,
      0x66,
      0x9a,
      0x28,
      0x29,
      0xc0,
      0xad,
      0x17,
      0x82
    ] => Some((
      1948,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3d, 0x05, 0x3a, 0x25, 0x08, 0xa3, 0xfd, 0x59, 0x4c, 0x63, 0x23, 0x26, 0xfa, 0x6f, 0x75, 0xcd, 0x1c, 0x8d,
            0xaf, 0x1c, 0x41, 0xe1, 0x6d, 0x03, 0xd9, 0xea, 0xc7, 0x4b, 0xfe, 0x97, 0x85, 0x8e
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
      0xac,
      0xfe,
      0x7c,
      0x98,
      0xb4,
      0x3d,
      0xdf,
      0x4d,
      0xc5,
      0xe0,
      0xd9,
      0x32,
      0x1e,
      0xc5,
      0xff,
      0x02
    ] => Some((
      1949,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2c, 0xc3, 0x15, 0xbf, 0x94, 0x22, 0x7a, 0x8b, 0x1a, 0x25, 0xce, 0xcf, 0xac, 0x36, 0x01, 0xba, 0xe6, 0x37,
            0x3b, 0x3a, 0x2e, 0xbd, 0xd8, 0xf7, 0x31, 0xc9, 0x04, 0x6d, 0x5e, 0xbf, 0x65, 0x0a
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
      0x01,
      0xfc,
      0x62,
      0x66,
      0x36,
      0x33,
      0xa7,
      0x6a,
      0x38,
      0x71,
      0xa2,
      0xee,
      0x0d,
      0x35,
      0x90,
      0x58
    ] => Some((
      1950,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb0, 0xf8, 0xa4, 0x32, 0x8c, 0x63, 0x2c, 0x9f, 0xce, 0x26, 0x99, 0x7e, 0x3c, 0x6b, 0x50, 0x3e, 0x7a, 0x10,
            0x55, 0xcd, 0xf3, 0x48, 0x21, 0xec, 0x2e, 0x7e, 0x73, 0xc1, 0xcd, 0xe4, 0x03, 0x69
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
      0x3d,
      0x5d,
      0x9d,
      0xea,
      0x27,
      0x6a,
      0xb7,
      0x6f,
      0x44,
      0x9c,
      0xd3,
      0x86,
      0x17,
      0x29,
      0xdb,
      0xd3
    ] => Some((
      1951,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd0, 0x68, 0x63, 0xae, 0x09, 0xd5, 0xae, 0x82, 0xa0, 0xfa, 0xc7, 0x3a, 0x69, 0xec, 0x7c, 0x6b, 0x65, 0xf2,
            0x4c, 0x09, 0x5b, 0x17, 0xed, 0xcd, 0x02, 0xe3, 0x6b, 0x12, 0xe4, 0x1d, 0xe4, 0x56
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
    1920 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::TofuData::get_item_ui_index_aab4f43a33(
        receiver as *mut crate::native::client::ui::misc::TofuData,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    1921 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::TofuData::is_item_valid_30cdbc332d(
        receiver as *mut crate::native::client::ui::misc::TofuData,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1922 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::TofuData::swap_items_3179bbb400(
        receiver as *mut crate::native::client::ui::misc::TofuData,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1923 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::TofuHelper::handle_real_time_update_packet_26c06811e3(
        receiver as *mut crate::native::client::ui::misc::TofuHelper,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1924 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::TofuHelper::handle_start_sharing_packet_0fb4fc5bcd(
        receiver as *mut crate::native::client::ui::misc::TofuHelper,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1925 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::TofuHelper::handle_stop_sharing_packet_e95fc03374(
        receiver as *mut crate::native::client::ui::misc::TofuHelper,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1926 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::TofuHelper::handle_tofu_confirmation_packet_0ba7a599bb(
        receiver as *mut crate::native::client::ui::misc::TofuHelper,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1927 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::tofu_helper_members::TofuHelperData::handle_share_packet_98816c2254(
        receiver as *mut crate::native::client::ui::misc::tofu_helper_members::TofuHelperData,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 1, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1928 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::tofu_helper_members::TofuHelperData::save_board_and_play_sound_597e2b684c(
        receiver as *mut crate::native::client::ui::misc::tofu_helper_members::TofuHelperData,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::network::TofuStartSharingPacket,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::ui::misc::TofuPackedBoard,
        (check(args, 2, 5, 32)?) as u32,
        (check(args, 3, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1929 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::tofu_helper_members::TofuHelperData::send_verification_packet_160bb04878(
        receiver as *mut crate::native::client::ui::misc::tofu_helper_members::TofuHelperData,
        context,
        (check(args, 0, 7, 64)?) as u64,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1930 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::tofu_helper_members::TofuHelperData::show_shared_notification_ad34f8acdb(
        receiver as *mut crate::native::client::ui::misc::tofu_helper_members::TofuHelperData,
        context,
        (check_bool(args, 0)?) as u8,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1931 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::TofuModule::delete_everything_499a5feaf2(
        receiver as *mut crate::native::client::ui::misc::TofuModule,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1932 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::TofuUnpackedBoard::read_packed_board_83e4ca342b(
        receiver as *mut crate::native::client::ui::misc::TofuUnpackedBoard,
        context,
        (check(args, 0, 11, 8)?) as *mut i32,
        (check(args, 1, 11, 8)?) as *mut u8,
        (check(args, 2, 6, 32)?) as i32
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1933 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::UiDataModule::mji_create_workshop_preset_a703afe81c(
        receiver as *mut crate::native::client::ui::misc::UiDataModule,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut u32,
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1934 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::ui_data_module_members::MuteList::get_by_account_id_7bc2af6df3(
        receiver as *mut crate::native::client::ui::misc::ui_data_module_members::MuteList,
        context,
        (check(args, 0, 7, 64)?) as u64
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1935 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::ui_data_module_members::MuteList::remove_cfda488828(
        receiver as *mut crate::native::client::ui::misc::ui_data_module_members::MuteList,
        context,
        (check(args, 0, 7, 64)?) as u64
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1936 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::UiSavePackModule::get_segment_9e8eaa8496(
        receiver as *mut crate::native::client::ui::misc::UiSavePackModule,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(11, result as u64))
      .map_err(status)
    }
    1937 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::user_file_manager_members::UserFileEvent::get_data_size_ed8eac4700(
        receiver as *mut crate::native::client::ui::misc::user_file_manager_members::UserFileEvent,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    1938 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::user_file_manager_members::UserFileEvent::get_file_size_e6b01af5dd(
        receiver as *mut crate::native::client::ui::misc::user_file_manager_members::UserFileEvent,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    1939 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::user_file_manager_members::UserFileEvent::get_file_type_f23561b7a5(
        receiver as *mut crate::native::client::ui::misc::user_file_manager_members::UserFileEvent,
        context
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    1940 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::user_file_manager_members::UserFileEvent::get_file_version_9c8842bceb(
        receiver as *mut crate::native::client::ui::misc::user_file_manager_members::UserFileEvent,
        context
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    1941 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::user_file_manager_members::UserFileEvent::get_has_changes_474bbd2106(
        receiver as *mut crate::native::client::ui::misc::user_file_manager_members::UserFileEvent,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1942 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::user_file_manager_members::UserFileEvent::get_is_save_pending_184cfccf59(
        receiver as *mut crate::native::client::ui::misc::user_file_manager_members::UserFileEvent,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1943 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::user_file_manager_members::UserFileEvent::read_file_1e59ff81d7(
        receiver as *mut crate::native::client::ui::misc::user_file_manager_members::UserFileEvent,
        context,
        (check_bool(args, 0)?) as u8,
        (check(args, 1, 11, 8)?) as *mut u8,
        (check(args, 2, 3, 16)?) as u16,
        (check(args, 3, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1944 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::user_file_manager_members::UserFileEvent::save_file_2e8ebfb9b1(
        receiver as *mut crate::native::client::ui::misc::user_file_manager_members::UserFileEvent,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1945 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::user_file_manager_members::UserFileEvent::set_character_content_id_4eaa2a416e(
        receiver as *mut crate::native::client::ui::misc::user_file_manager_members::UserFileEvent,
        context,
        (check(args, 0, 7, 64)?) as u64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1946 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::user_file_manager_members::UserFileEvent::write_file_5d15a4f286(
        receiver as *mut crate::native::client::ui::misc::user_file_manager_members::UserFileEvent,
        context,
        (check(args, 0, 11, 8)?) as *mut u8,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    1947 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::XBMNoteModule::is_new_pet_seen_bf5833f108(
        receiver as *mut crate::native::client::ui::misc::XBMNoteModule,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1948 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::PreviewController::ctor_c9bb690c43(
        receiver as *mut crate::native::client::ui::PreviewController,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkStage
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1949 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::PreviewController::detach_acfe7c98b4(
        receiver as *mut crate::native::client::ui::PreviewController,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1950 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::PreviewController::set_character_display_mode_01fc626636(
        receiver as *mut crate::native::client::ui::PreviewController,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1951 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::PreviewController::set_character_display_mode_check_box_3d5d9dea27(
        receiver as *mut crate::native::client::ui::PreviewController,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkComponentCheckBox,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
