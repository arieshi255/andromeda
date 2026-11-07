use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x8d,
      0xe2,
      0x16,
      0xb1,
      0xd1,
      0x39,
      0x4d,
      0xb1,
      0x39,
      0xf7,
      0x54,
      0x07,
      0x00,
      0x8c,
      0xf6,
      0x15
    ] => Some((
      64,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa7, 0x46, 0x89, 0xb8, 0x62, 0xd6, 0x77, 0x17, 0x2e, 0xcd, 0xc1, 0x21, 0xb1, 0xa7, 0xe7, 0xfa, 0xc6, 0x8e,
            0xd8, 0x5c, 0xeb, 0xa3, 0x50, 0x47, 0x72, 0xf4, 0x53, 0x33, 0x37, 0xbd, 0x22, 0x77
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
      0x42,
      0xa4,
      0xd1,
      0x88,
      0x7f,
      0xb1,
      0xeb,
      0x16,
      0x4c,
      0x25,
      0x86,
      0x53,
      0xee,
      0xc8,
      0xa4,
      0xfe
    ] => Some((
      65,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x25, 0xf5, 0x42, 0x8f, 0x43, 0x76, 0x30, 0x1a, 0xf1, 0xae, 0x0b, 0x68, 0x9b, 0x27, 0x09, 0xe5, 0xf4, 0xb2,
            0x29, 0xf2, 0xf6, 0x04, 0x7a, 0xe2, 0x4b, 0x3f, 0x82, 0x19, 0x4a, 0x4d, 0x2e, 0xc1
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
      0xbe,
      0x2c,
      0x06,
      0x36,
      0x03,
      0xcc,
      0xd8,
      0xad,
      0x4a,
      0xbe,
      0x9d,
      0x68,
      0xf2,
      0xc8,
      0x88,
      0x60
    ] => Some((
      66,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe8, 0xb7, 0x66, 0x01, 0xdf, 0xf2, 0x87, 0x2f, 0x6e, 0x71, 0x87, 0xcb, 0xb9, 0x4a, 0x44, 0x0a, 0x25, 0xa8,
            0x17, 0xe1, 0xe7, 0x9c, 0x1a, 0x3c, 0xdc, 0x2d, 0xc2, 0x20, 0xe1, 0x8b, 0x8a, 0x2a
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
      0x09,
      0xdd,
      0x38,
      0x43,
      0x9c,
      0x9e,
      0x82,
      0xf2,
      0x35,
      0xad,
      0x2c,
      0xc6,
      0xe6,
      0xca,
      0x88,
      0x7c
    ] => Some((
      67,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3c, 0x0b, 0x78, 0xd7, 0x0e, 0x3c, 0x11, 0xac, 0x25, 0x9f, 0x88, 0xce, 0x22, 0xdb, 0xd9, 0x0d, 0xfc, 0x15,
            0xf2, 0x7a, 0xe0, 0x3a, 0x7b, 0x54, 0x62, 0x4b, 0x37, 0xbd, 0xda, 0xa4, 0x87, 0xff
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
      0x71,
      0x4c,
      0x8c,
      0x41,
      0x2e,
      0xcf,
      0xda,
      0xb7,
      0xeb,
      0xc9,
      0x99,
      0xac,
      0x0a,
      0xa0,
      0xf6,
      0xb3
    ] => Some((
      68,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe9, 0x9a, 0x4c, 0x16, 0x6f, 0x3a, 0x52, 0x1a, 0x5f, 0xe8, 0xcb, 0xe0, 0x23, 0x79, 0x44, 0x7d, 0x99, 0xbb,
            0xcf, 0x96, 0x7b, 0x4b, 0x57, 0xb0, 0xd8, 0x64, 0xa9, 0x9a, 0x65, 0xd3, 0x66, 0xd3
          ]
        },
        argument_count: 2,
        result_kind: 3,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xb9,
      0x58,
      0x8d,
      0xe2,
      0x98,
      0xc2,
      0xf6,
      0x0b,
      0xce,
      0x56,
      0x1a,
      0xbd,
      0x48,
      0x40,
      0x07,
      0x19
    ] => Some((
      69,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x20, 0xf8, 0x8c, 0xf0, 0xd1, 0x70, 0x5f, 0x54, 0xb8, 0x38, 0x67, 0xcf, 0x3d, 0x68, 0xdc, 0x24, 0x85, 0xf2,
            0x64, 0xff, 0x11, 0x7c, 0x36, 0xd4, 0xc0, 0x74, 0x0e, 0x5c, 0x93, 0xcb, 0xf7, 0xe2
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
      0x89,
      0x67,
      0x90,
      0x95,
      0xc3,
      0xbf,
      0xbb,
      0x95,
      0x1b,
      0x67,
      0xd4,
      0x90,
      0x69,
      0xa4,
      0xa4,
      0x2c
    ] => Some((
      70,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x21, 0x2c, 0x70, 0x5a, 0x50, 0x2b, 0xad, 0x9b, 0xf8, 0xf3, 0x96, 0xbf, 0xde, 0x26, 0x48, 0x1b, 0x03, 0xa6,
            0x13, 0x83, 0x02, 0x19, 0x65, 0xcf, 0x4b, 0x10, 0x62, 0x7d, 0x95, 0x2d, 0x50, 0x4a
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
      0x7b,
      0xdf,
      0x0d,
      0x70,
      0x97,
      0xfd,
      0x0c,
      0xe7,
      0xb9,
      0x39,
      0xcb,
      0x8b,
      0xd0,
      0xf2,
      0xea,
      0xc4
    ] => Some((
      71,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3d, 0x24, 0xce, 0x67, 0x48, 0x42, 0xc2, 0xe5, 0x76, 0xa9, 0x09, 0x8c, 0xae, 0x57, 0x2a, 0x8a, 0x6d, 0x3b,
            0x09, 0xce, 0xe6, 0xbe, 0x75, 0xf3, 0xf3, 0x87, 0x57, 0x2f, 0x3e, 0xe3, 0x1d, 0x1a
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
      0xf2,
      0xb0,
      0xd3,
      0x18,
      0x05,
      0xee,
      0xff,
      0x98,
      0xf8,
      0xcd,
      0xe0,
      0xf7,
      0x2e,
      0x28,
      0xec,
      0xd3
    ] => Some((
      72,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x73, 0x22, 0x64, 0xa5, 0x28, 0xeb, 0x3a, 0xb4, 0xfc, 0x00, 0xe9, 0x8e, 0xfc, 0x84, 0xcc, 0x6b, 0xfb, 0xcc,
            0xb6, 0x3a, 0x41, 0x11, 0x27, 0x64, 0x10, 0x88, 0x96, 0xfa, 0x5d, 0x21, 0x5e, 0xc8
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
      0x19,
      0x0f,
      0x6f,
      0x0b,
      0xad,
      0xbc,
      0xf7,
      0x1d,
      0x38,
      0x71,
      0x37,
      0x9e,
      0x37,
      0xda,
      0xfc,
      0x32
    ] => Some((
      73,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x23, 0xea, 0x2d, 0xa7, 0xfd, 0x1e, 0x95, 0x34, 0xf8, 0xb2, 0x89, 0xbf, 0xb1, 0x87, 0x60, 0xbf, 0x87, 0xd2,
            0x50, 0xc8, 0x93, 0xe4, 0xc3, 0x3e, 0xa8, 0xbc, 0x5f, 0x80, 0xd5, 0x5b, 0x51, 0x00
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
      0x61,
      0x48,
      0xe9,
      0x00,
      0xc9,
      0x04,
      0xef,
      0x7c,
      0x93,
      0xba,
      0xd3,
      0x6f,
      0x39,
      0x60,
      0xe9,
      0x12
    ] => Some((
      74,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf0, 0x2a, 0x79, 0xc4, 0xb7, 0x3f, 0x78, 0xde, 0x8a, 0x9e, 0x34, 0x57, 0x5a, 0x81, 0xa1, 0xa4, 0x3e, 0x4a,
            0x85, 0x72, 0x05, 0x15, 0xec, 0xc8, 0x95, 0x70, 0xbe, 0x7e, 0x0a, 0x3e, 0xca, 0xd2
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
      0x45,
      0x64,
      0xec,
      0xd1,
      0x3d,
      0x96,
      0x10,
      0xc4,
      0xae,
      0xda,
      0x9c,
      0xf3,
      0x83,
      0xe9,
      0xdb,
      0x1e
    ] => Some((
      75,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9b, 0xf6, 0xab, 0x3c, 0xd5, 0x3c, 0xd9, 0x41, 0x12, 0xfa, 0x55, 0xdd, 0xff, 0x8d, 0xa0, 0xb8, 0x06, 0x8b,
            0x09, 0xf8, 0x8b, 0x8f, 0xea, 0x63, 0xd2, 0xb5, 0xd7, 0x28, 0x62, 0xd1, 0x7e, 0x0c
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
      0xfd,
      0x38,
      0xd6,
      0xcb,
      0xa6,
      0xeb,
      0x92,
      0x40,
      0x85,
      0xca,
      0xc9,
      0xcc,
      0xd0,
      0xd1,
      0xca
    ] => Some((
      76,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x19, 0x77, 0x9a, 0x72, 0x97, 0xda, 0xea, 0x46, 0x8f, 0x67, 0x3e, 0xda, 0xfb, 0x92, 0x31, 0x66, 0x84, 0xbc,
            0x2c, 0x4d, 0x30, 0xdc, 0xb8, 0xf8, 0x77, 0xfc, 0xcb, 0x0d, 0xfd, 0xeb, 0x62, 0x1b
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
      0x90,
      0x2c,
      0x05,
      0x2d,
      0x6a,
      0x86,
      0x57,
      0xb0,
      0x06,
      0xa4,
      0xe6,
      0x35,
      0xb4,
      0xe7,
      0x46,
      0x7c
    ] => Some((
      77,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xae, 0xa5, 0x0b, 0xf7, 0xcf, 0x47, 0xdb, 0x79, 0x87, 0x2e, 0x8f, 0x38, 0xb1, 0xda, 0x6e, 0x2d, 0x78, 0x33,
            0xba, 0xa2, 0x8f, 0xbd, 0xcf, 0x09, 0xae, 0xe4, 0x7c, 0x2e, 0xda, 0xf8, 0x69, 0xed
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
      0xae,
      0xaa,
      0x7b,
      0x1a,
      0x14,
      0x90,
      0x44,
      0x34,
      0xef,
      0x09,
      0x5d,
      0x51,
      0xd0,
      0x6c,
      0xee,
      0xb8
    ] => Some((
      78,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x16, 0x60, 0x42, 0x64, 0x48, 0xee, 0x43, 0x31, 0x91, 0xf7, 0x9c, 0x37, 0x11, 0x61, 0x4a, 0x7e, 0xee, 0x3a,
            0x9f, 0xc8, 0xb6, 0x56, 0x19, 0xbd, 0xca, 0x1c, 0x89, 0x4d, 0xfb, 0xd3, 0x5b, 0x49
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
      0x54,
      0x79,
      0xf5,
      0x95,
      0x57,
      0x76,
      0x64,
      0xc7,
      0x38,
      0x64,
      0xb2,
      0xae,
      0x68,
      0x78,
      0x2f,
      0xcd
    ] => Some((
      79,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfb, 0xdb, 0x25, 0x0b, 0x90, 0x92, 0xd9, 0xbb, 0xe4, 0xa7, 0x87, 0xe2, 0x12, 0x46, 0x26, 0x5c, 0xe1, 0x1e,
            0x8b, 0x68, 0xba, 0x47, 0x00, 0x48, 0x8b, 0x66, 0xa9, 0x8d, 0xc0, 0x00, 0xce, 0x13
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
      0x7a,
      0xee,
      0x83,
      0x84,
      0x0f,
      0x01,
      0x9d,
      0x20,
      0x4d,
      0x84,
      0xc3,
      0x2f,
      0xc9,
      0xff,
      0xa2,
      0xf0
    ] => Some((
      80,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6c, 0x30, 0x23, 0xe8, 0x48, 0x80, 0xf8, 0xbc, 0x0d, 0x36, 0xb8, 0x40, 0x66, 0x3e, 0x2f, 0x29, 0xaa, 0x83,
            0xd7, 0x98, 0x91, 0x49, 0x05, 0x0b, 0x7b, 0x7c, 0xf8, 0xa1, 0x45, 0x1a, 0xe2, 0x0a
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
      0x90,
      0x32,
      0xf7,
      0xc7,
      0xad,
      0xe4,
      0xd9,
      0x2c,
      0x2c,
      0xf6,
      0x6e,
      0x89,
      0x7a,
      0xd4,
      0xfd,
      0xfb
    ] => Some((
      81,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x31, 0x0d, 0xf0, 0x9c, 0x51, 0x63, 0xfc, 0x5f, 0xb0, 0x30, 0xd8, 0x99, 0xf6, 0xdd, 0xbc, 0xc7, 0x77, 0x10,
            0xac, 0xf0, 0x91, 0x68, 0xf8, 0x95, 0x58, 0x74, 0xc2, 0x7d, 0x1b, 0x18, 0x7f, 0x4c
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
      0x21,
      0x5d,
      0xd5,
      0x17,
      0x07,
      0x1b,
      0x07,
      0xdc,
      0xb7,
      0x2a,
      0xcf,
      0x9e,
      0x5a,
      0x09,
      0x7f,
      0xc3
    ] => Some((
      82,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x03, 0x3f, 0x86, 0xee, 0x6f, 0x99, 0x63, 0x98, 0x4b, 0x5b, 0x51, 0x2d, 0xdd, 0x01, 0x3e, 0xa0, 0xec, 0x35,
            0xfb, 0xa8, 0x31, 0x2a, 0x64, 0x9b, 0x96, 0x2a, 0x94, 0xe0, 0xad, 0xeb, 0x72, 0xe3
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
      0xb6,
      0x5e,
      0xd7,
      0xe6,
      0x79,
      0x07,
      0x35,
      0x46,
      0xf9,
      0x65,
      0x58,
      0x9e,
      0x94,
      0xf4,
      0x26,
      0x09
    ] => Some((
      83,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x18, 0x6d, 0x72, 0xa2, 0xd5, 0x1e, 0x9e, 0x24, 0xa6, 0xf7, 0xfa, 0xa3, 0x7f, 0xf8, 0xc3, 0x20, 0x05, 0x56,
            0xa8, 0x65, 0x68, 0x18, 0x03, 0xee, 0x51, 0xe8, 0x65, 0x65, 0x19, 0x6a, 0xa3, 0xda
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
      0xde,
      0xd9,
      0xd0,
      0x1d,
      0x3b,
      0x4f,
      0xe3,
      0x3b,
      0x66,
      0x57,
      0x65,
      0xe6,
      0x3f,
      0x22,
      0x5e,
      0x45
    ] => Some((
      84,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x98, 0x73, 0xde, 0xfb, 0x1b, 0x36, 0x15, 0xb9, 0x69, 0x21, 0x76, 0x40, 0x87, 0xfc, 0x89, 0xca, 0x73, 0x20,
            0xeb, 0x56, 0x89, 0x6f, 0xb2, 0x9e, 0xa9, 0xa8, 0x4c, 0x8c, 0x7b, 0x48, 0x74, 0x9b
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
      0x9f,
      0xa1,
      0xfc,
      0x65,
      0x1d,
      0xdb,
      0x7b,
      0x1e,
      0x6b,
      0x05,
      0xc3,
      0x9f,
      0x30,
      0xb4,
      0xd7
    ] => Some((
      85,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc0, 0xe5, 0x1b, 0x8c, 0x7b, 0xe7, 0x9a, 0x18, 0x9a, 0xde, 0xdd, 0x37, 0x33, 0xca, 0xf7, 0xad, 0x9c, 0xc7,
            0x47, 0x21, 0xa4, 0xc2, 0x81, 0xff, 0xc1, 0xff, 0x31, 0x54, 0x98, 0xde, 0x52, 0x2b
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
      0x4c,
      0x8a,
      0xcd,
      0xa7,
      0x88,
      0x4a,
      0xc9,
      0xf1,
      0x9b,
      0x5e,
      0xb6,
      0xca,
      0x11,
      0x16,
      0xdb,
      0xd1
    ] => Some((
      86,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xaf, 0x97, 0x4b, 0xbc, 0xcd, 0x96, 0xa5, 0x25, 0x64, 0xcc, 0xd2, 0xe0, 0xe7, 0xce, 0x22, 0x11, 0xa7, 0xce,
            0xed, 0x74, 0x79, 0xc6, 0x95, 0x14, 0xc9, 0x8b, 0x46, 0xf0, 0x52, 0x2c, 0xb3, 0x81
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
      0xef,
      0xb2,
      0x52,
      0x05,
      0x32,
      0xa8,
      0x26,
      0x4d,
      0x3b,
      0xcf,
      0xd0,
      0xf2,
      0xaa,
      0x09,
      0x8f,
      0xc7
    ] => Some((
      87,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf3, 0x53, 0x74, 0xbd, 0xa9, 0x3e, 0xb3, 0x03, 0x58, 0x55, 0x5b, 0xbf, 0x85, 0x63, 0x44, 0xeb, 0x2d, 0x67,
            0x09, 0x93, 0xfc, 0x65, 0x69, 0x98, 0x4f, 0x43, 0xaa, 0x97, 0x60, 0x83, 0x0b, 0xf6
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
      0xe2,
      0x8e,
      0xc0,
      0xad,
      0xa5,
      0x5d,
      0x81,
      0xf4,
      0xb5,
      0xa9,
      0x2b,
      0xad,
      0xf6,
      0xe6,
      0xe3,
      0x1c
    ] => Some((
      88,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3a, 0x86, 0xaf, 0x98, 0x6a, 0xb8, 0xde, 0x49, 0x08, 0xdb, 0x00, 0xf3, 0xf3, 0xb3, 0xda, 0xce, 0xe0, 0x42,
            0x1a, 0x3a, 0xe3, 0xac, 0x93, 0x60, 0xea, 0xec, 0x5e, 0x4d, 0xcb, 0x2a, 0x50, 0x9d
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
      0xb5,
      0x24,
      0xf8,
      0xbc,
      0x39,
      0xca,
      0x4b,
      0xf1,
      0x63,
      0x2d,
      0x2f,
      0x99,
      0xb9,
      0xf1,
      0x35,
      0xd9
    ] => Some((
      89,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4f, 0x23, 0x7e, 0xe9, 0x87, 0x15, 0xaa, 0x95, 0xbf, 0x95, 0x3d, 0xd8, 0x1c, 0x9a, 0xfa, 0x2d, 0xaf, 0x74,
            0xfa, 0xa2, 0xc7, 0xe0, 0x76, 0x5f, 0xd1, 0x79, 0xe6, 0x7a, 0xb3, 0xb0, 0x1d, 0xe7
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
      0xaf,
      0x35,
      0xd9,
      0xdc,
      0x2a,
      0xe9,
      0x26,
      0x87,
      0xb8,
      0x15,
      0x0b,
      0xbe,
      0x42,
      0x19,
      0x21
    ] => Some((
      90,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb2, 0x75, 0x89, 0xbe, 0xc5, 0x1b, 0xa9, 0x0d, 0xcc, 0xc7, 0x24, 0xc8, 0xa3, 0x5d, 0x53, 0x27, 0xe9, 0xef,
            0x2f, 0x92, 0xbe, 0x6e, 0xa7, 0x66, 0x61, 0xee, 0xde, 0x10, 0x86, 0x97, 0x8c, 0x06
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
      0xb4,
      0xab,
      0x0b,
      0x96,
      0xba,
      0x26,
      0xaf,
      0xac,
      0x65,
      0xdf,
      0xe7,
      0x3c,
      0x06,
      0xd6,
      0x04
    ] => Some((
      91,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x43, 0x49, 0x15, 0xad, 0xf9, 0x5b, 0xd4, 0xc1, 0xe0, 0x52, 0x0d, 0x36, 0x62, 0x8f, 0xd5, 0x48, 0xa3, 0x6a,
            0x21, 0x1d, 0x19, 0xad, 0xee, 0x44, 0xbb, 0x5b, 0x6b, 0xd9, 0xf5, 0x51, 0x9d, 0xd7
          ]
        },
        argument_count: 7,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xa8,
      0xba,
      0xef,
      0xbd,
      0x86,
      0x5a,
      0x78,
      0xf4,
      0x63,
      0x69,
      0xc6,
      0x75,
      0xe3,
      0xce,
      0x51,
      0x98
    ] => Some((
      92,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x54, 0x9d, 0x66, 0x82, 0x88, 0xe3, 0x68, 0x3e, 0x8e, 0x11, 0x37, 0x75, 0xa2, 0x77, 0xfd, 0x9b, 0x2c, 0x32,
            0x6a, 0xcf, 0x97, 0xf6, 0x5f, 0xa8, 0x84, 0xed, 0x41, 0x37, 0x7a, 0xa9, 0x93, 0xd0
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
      0xef,
      0xc5,
      0x29,
      0x59,
      0xe2,
      0x55,
      0x52,
      0x11,
      0x5c,
      0x12,
      0xec,
      0x67,
      0xaa,
      0xcd,
      0x19,
      0x35
    ] => Some((
      93,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x93, 0x66, 0x3f, 0xb2, 0x87, 0x6b, 0x1e, 0x3b, 0xe7, 0xe6, 0xcb, 0xcb, 0xcf, 0x01, 0x5d, 0x9c, 0x95, 0x61,
            0x1f, 0x52, 0x9f, 0x24, 0x47, 0x76, 0x51, 0x1d, 0xde, 0x3f, 0x41, 0x8d, 0x18, 0x2f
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
      0xb1,
      0x2d,
      0x6d,
      0x07,
      0xad,
      0xd1,
      0x8b,
      0x85,
      0x1a,
      0x1d,
      0x62,
      0x19,
      0x74,
      0x8d,
      0x00
    ] => Some((
      94,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x93, 0x2f, 0x1d, 0xed, 0xa2, 0x8b, 0x37, 0xfa, 0xb4, 0x28, 0x47, 0xfe, 0x2e, 0x33, 0xb9, 0xc9, 0x35, 0xe6,
            0xb8, 0x6c, 0x4e, 0x94, 0xe2, 0x1f, 0x96, 0x11, 0xa2, 0x4f, 0x01, 0xd4, 0x9f, 0xfa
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
      0x4c,
      0x9c,
      0x2d,
      0xd3,
      0x95,
      0x1b,
      0x55,
      0x6b,
      0x49,
      0xa3,
      0x23,
      0xb9,
      0x5a,
      0x7a,
      0x5f,
      0xff
    ] => Some((
      95,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x16, 0xdd, 0xd3, 0x97, 0x35, 0xb3, 0xc7, 0x7f, 0xe8, 0xc8, 0x51, 0x2f, 0xd8, 0xb4, 0xfc, 0xd6, 0x84, 0x4a,
            0xc7, 0x2c, 0x62, 0x9e, 0x57, 0xb7, 0xa0, 0xd0, 0x5f, 0xdc, 0x55, 0x3b, 0x99, 0x44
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
    64 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::Character::is_jumping_8de216b1d1(
        receiver as *mut crate::native::client::game::character::Character,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    65 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::Character::is_traveler_42a4d1887f(
        receiver as *mut crate::native::client::game::character::Character,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    66 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::Character::is_voyager_be2c063603(
        receiver as *mut crate::native::client::game::character::Character,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    67 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::Character::is_wanderer_09dd38439c(
        receiver as *mut crate::native::client::game::character::Character,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    68 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::Character::resolve_targeted_emote_id_714c8c412e(
        receiver as *mut crate::native::client::game::character::Character,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 11, 8)?)
          as *mut crate::native::client::game::control::emote_controller_members::PlayEmoteOption
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    69 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::CharacterData::class_job_changed_b9588de298(
        receiver as *mut crate::native::client::game::character::CharacterData,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    70 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::CharacterData::dtor_89679095c3(
        receiver as *mut crate::native::client::game::character::CharacterData,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    71 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::character::CharacterManager::instance_7bdf0d7097(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    72 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::CharacterManager::lookup_battle_chara_by_entity_id_f2b0d31805(
        receiver as *mut crate::native::client::game::character::CharacterManager,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    73 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::CharacterManager::lookup_buddy_by_owner_object_190f6f0bad(
        receiver as *mut crate::native::client::game::character::CharacterManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::character::BattleChara
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    74 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::CharacterManager::lookup_pet_by_owner_object_6148e900c9(
        receiver as *mut crate::native::client::game::character::CharacterManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::character::BattleChara
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    75 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::CharacterManagerInterface::dtor_4564ecd13d(
        receiver as *mut crate::native::client::game::character::CharacterManagerInterface,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    76 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::CharacterSetupContainer::setup_b_npc_eefd38d6cb(
        receiver as *mut crate::native::client::game::character::CharacterSetupContainer,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    77 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::Companion::place_companion_902c052d6a(
        receiver as *mut crate::native::client::game::character::Companion,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    78 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::Companion::update_follow_aeaa7b1a14(
        receiver as *mut crate::native::client::game::character::Companion,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    79 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::CompanionContainer::setup_companion_5479f59557(
        receiver as *mut crate::native::client::game::character::CompanionContainer,
        context,
        (check(args, 0, 4, 16)?) as i16,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    80 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::CustomizeData::normalize_7aee83840f(
        receiver as *mut crate::native::client::game::character::CustomizeData,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::character::CustomizeData
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    81 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::DrawDataContainer::handle_gearset_draw_data_packet_9032f7c7ad(
        receiver as *mut crate::native::client::game::character::DrawDataContainer,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::network::GearsetDrawDataPacket
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    82 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::DrawDataContainer::hide_headgear_215dd51707(
        receiver as *mut crate::native::client::game::character::DrawDataContainer,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    83 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::DrawDataContainer::hide_legacy_tattoo_b65ed7e679(
        receiver as *mut crate::native::client::game::character::DrawDataContainer,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    84 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::DrawDataContainer::hide_viera_ears_ded9d01d3b(
        receiver as *mut crate::native::client::game::character::DrawDataContainer,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    85 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::DrawDataContainer::hide_weapons_9e9fa1fc65(
        receiver as *mut crate::native::client::game::character::DrawDataContainer,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    86 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::DrawDataContainer::set_glasses_4c8acda788(
        receiver as *mut crate::native::client::game::character::DrawDataContainer,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    87 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::DrawDataContainer::set_visor_efb2520532(
        receiver as *mut crate::native::client::game::character::DrawDataContainer,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    88 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::EffectContainer::load_mount_tilt_data_e28ec0ada5(
        receiver as *mut crate::native::client::game::character::EffectContainer,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    89 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::EffectContainer::load_player_tilt_data_b524f8bc39(
        receiver as *mut crate::native::client::game::character::EffectContainer,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    90 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::ModelContainer::calculate_height_29af35d9dc(
        receiver as *mut crate::native::client::game::character::ModelContainer,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    91 => {
      if args.len() != 7 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::MountContainer::create_and_setup_mount_e9b4ab0b96(
        receiver as *mut crate::native::client::game::character::MountContainer,
        context,
        (check(args, 0, 4, 16)?) as i16,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 5, 32)?) as u32,
        (check(args, 3, 5, 32)?) as u32,
        (check(args, 4, 1, 8)?) as u8,
        (check(args, 5, 1, 8)?) as u8,
        (check(args, 6, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    92 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::MountContainer::setup_mount_a8baefbd86(
        receiver as *mut crate::native::client::game::character::MountContainer,
        context,
        (check(args, 0, 4, 16)?) as i16,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 5, 32)?) as u32,
        (check(args, 3, 5, 32)?) as u32,
        (check(args, 4, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    93 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::OrnamentContainer::setup_ornament_efc52959e2(
        receiver as *mut crate::native::client::game::character::OrnamentContainer,
        context,
        (check(args, 0, 4, 16)?) as i16,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    94 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::TimelineContainer::calculate_and_apply_overall_speed_82b12d6d07(
        receiver as *mut crate::native::client::game::character::TimelineContainer,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    95 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::character::TimelineContainer::play_action_timeline_4c9c2dd395(
        receiver as *mut crate::native::client::game::character::TimelineContainer,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 3, 16)?) as u16,
        (check(args, 2, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
