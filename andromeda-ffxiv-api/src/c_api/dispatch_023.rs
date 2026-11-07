use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x8c,
      0xbf,
      0xb2,
      0x1c,
      0xdf,
      0x64,
      0x76,
      0x26,
      0x2a,
      0x97,
      0x05,
      0xd9,
      0x7e,
      0xbc,
      0xed,
      0xf8
    ] => Some((
      736,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xea, 0x84, 0xbd, 0x3a, 0x29, 0x1a, 0x30, 0x7e, 0x1d, 0x34, 0x05, 0xaa, 0xf4, 0x8f, 0xb0, 0xe3, 0x7d, 0x46,
            0x0d, 0x99, 0x49, 0x29, 0x27, 0xd1, 0xa8, 0xbc, 0xc6, 0x7a, 0x7a, 0x84, 0x07, 0x8d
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
      0xb9,
      0x6a,
      0xee,
      0x00,
      0xe5,
      0xb3,
      0x63,
      0x74,
      0x58,
      0xa0,
      0x28,
      0x5d,
      0xf2,
      0x6e,
      0x98,
      0x4e
    ] => Some((
      737,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1a, 0xa2, 0x70, 0x56, 0xe8, 0x73, 0x10, 0xb2, 0xd9, 0xf5, 0x2d, 0x0d, 0x8b, 0x73, 0x17, 0xb0, 0xf8, 0x0e,
            0xf0, 0x72, 0xa5, 0x04, 0x4e, 0x3f, 0xfc, 0xa3, 0x38, 0xc8, 0xf4, 0x86, 0x64, 0xa3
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
      0x2e,
      0x22,
      0x59,
      0x0c,
      0x40,
      0x19,
      0xb0,
      0x59,
      0x1e,
      0x42,
      0xd3,
      0xe5,
      0xca,
      0xec,
      0x82,
      0x4d
    ] => Some((
      738,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x43, 0x70, 0x70, 0x8c, 0xe3, 0x02, 0x1d, 0xab, 0x42, 0xe9, 0x5f, 0x1c, 0x14, 0xae, 0x5b, 0xbf, 0x02, 0xff,
            0x55, 0xea, 0xe9, 0xf8, 0xb3, 0x19, 0xa8, 0x2e, 0x51, 0x6f, 0x4e, 0xbe, 0xb4, 0x9b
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
      0xb6,
      0xa5,
      0x49,
      0xd4,
      0x5c,
      0xdd,
      0xa9,
      0xc3,
      0xb9,
      0xea,
      0x4c,
      0xbc,
      0x99,
      0xc6,
      0x3b,
      0xf7
    ] => Some((
      739,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf1, 0x24, 0xae, 0x7c, 0x46, 0x8c, 0x16, 0x83, 0xa7, 0x87, 0xf0, 0xbb, 0xf4, 0x80, 0xd3, 0xa6, 0x12, 0x24,
            0x7c, 0xa8, 0x6e, 0x94, 0xd7, 0x16, 0xa8, 0x02, 0x27, 0x2a, 0x5a, 0xe7, 0xff, 0x9c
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
      0x74,
      0x26,
      0xe0,
      0x2b,
      0x76,
      0x9a,
      0x7d,
      0x1f,
      0x02,
      0x26,
      0xa9,
      0xaf,
      0x47,
      0x70,
      0x6f
    ] => Some((
      740,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x24, 0xa3, 0x4b, 0x35, 0x63, 0x05, 0xcf, 0x96, 0x67, 0x88, 0x7b, 0x3c, 0x54, 0xa4, 0x38, 0x9e, 0x26, 0x2a,
            0x0d, 0x7d, 0x59, 0x73, 0xd8, 0xf5, 0xa4, 0x80, 0x3c, 0xbf, 0x81, 0x57, 0x8d, 0xa4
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
      0xaf,
      0x72,
      0x4f,
      0x76,
      0x88,
      0x25,
      0x4a,
      0xe0,
      0xae,
      0x63,
      0x21,
      0x95,
      0xaf,
      0xa8,
      0x29,
      0x92
    ] => Some((
      741,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe4, 0xbe, 0x3e, 0xa5, 0xd7, 0x81, 0x5e, 0x47, 0x65, 0xb6, 0xdb, 0x53, 0xac, 0x12, 0xa5, 0x3f, 0x6e, 0x9a,
            0xb2, 0x62, 0x57, 0xe8, 0x90, 0x63, 0x2b, 0x4f, 0xda, 0xb4, 0x35, 0xb2, 0x8b, 0x30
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
      0x30,
      0x3f,
      0xf4,
      0x35,
      0xd3,
      0x58,
      0xe8,
      0xd5,
      0x44,
      0x21,
      0x6f,
      0x98,
      0xaf,
      0x0c,
      0x9d,
      0x3f
    ] => Some((
      742,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2f, 0x1e, 0x77, 0xdc, 0xfd, 0x46, 0x06, 0x7a, 0x8a, 0x88, 0xb2, 0xb7, 0xe4, 0x8c, 0xf9, 0xf9, 0x80, 0xc7,
            0x1b, 0x5f, 0xf8, 0x92, 0x30, 0x8c, 0x96, 0x1d, 0x5b, 0x53, 0x96, 0x3d, 0xd4, 0x01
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
      0x3c,
      0xc4,
      0x17,
      0x79,
      0x6e,
      0xdb,
      0x8a,
      0x43,
      0x20,
      0xff,
      0x75,
      0x4a,
      0xfb,
      0x2d,
      0x0a,
      0x6d
    ] => Some((
      743,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6b, 0x09, 0xb0, 0xe4, 0x58, 0x51, 0xf1, 0x88, 0x68, 0xbd, 0xee, 0xbe, 0x4e, 0x3c, 0xaa, 0xcc, 0x44, 0xe8,
            0x1c, 0xca, 0x42, 0xb3, 0xa0, 0x60, 0x01, 0xf0, 0x1e, 0x96, 0xb9, 0x81, 0x9b, 0x5d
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
      0xb8,
      0x6c,
      0x18,
      0x0c,
      0x20,
      0xd3,
      0xb2,
      0x9e,
      0xb1,
      0x54,
      0xad,
      0x86,
      0x37,
      0x30,
      0x3b,
      0x34
    ] => Some((
      744,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x85, 0x47, 0xa3, 0x31, 0x57, 0x9a, 0xb1, 0x2e, 0x09, 0xa6, 0x01, 0x14, 0x60, 0x3f, 0x4d, 0xb3, 0x76, 0x57,
            0x1b, 0x44, 0x35, 0xa8, 0xfe, 0xe9, 0x41, 0x55, 0x0b, 0x24, 0x3a, 0x1b, 0x4c, 0xaf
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
      0xd8,
      0xec,
      0xdb,
      0xaa,
      0x19,
      0xb5,
      0xb5,
      0xb7,
      0xe7,
      0x0f,
      0x00,
      0xb5,
      0x11,
      0x8f,
      0x73,
      0xee
    ] => Some((
      745,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x31, 0x15, 0x90, 0xfc, 0x97, 0xd6, 0x0c, 0x20, 0x5a, 0x66, 0xbf, 0x92, 0x4a, 0xef, 0x2b, 0x8f, 0xec, 0xe9,
            0xe4, 0x71, 0x22, 0x0f, 0x6c, 0x59, 0xe5, 0xd3, 0x67, 0x07, 0x32, 0xaf, 0x02, 0x4f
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
      0xd2,
      0xc8,
      0x6c,
      0x6d,
      0x9b,
      0xd7,
      0x6c,
      0xa7,
      0x89,
      0xf8,
      0x87,
      0x48,
      0x32,
      0x12,
      0xbc,
      0x97
    ] => Some((
      746,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x93, 0x51, 0x6d, 0x77, 0xb1, 0x00, 0x82, 0x33, 0xa9, 0x64, 0x08, 0x46, 0x8b, 0x78, 0xe3, 0xb0, 0xa7, 0x94,
            0xc3, 0x37, 0x85, 0xcb, 0xb7, 0xf2, 0xcd, 0x49, 0x17, 0x3e, 0x79, 0xe1, 0x4d, 0x57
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
      0x30,
      0xa7,
      0x47,
      0x5e,
      0xe4,
      0x68,
      0xc9,
      0x4d,
      0x95,
      0xda,
      0xfc,
      0xbb,
      0x43,
      0x10,
      0x01,
      0xfa
    ] => Some((
      747,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x94, 0x21, 0x40, 0xb4, 0xfe, 0xd8, 0x4f, 0xb6, 0xe5, 0xf3, 0xdd, 0x18, 0x1a, 0xe9, 0x06, 0xef, 0x74, 0x6f,
            0x69, 0x53, 0x3f, 0x15, 0xba, 0xd0, 0x54, 0x69, 0xd2, 0x9c, 0xbb, 0xd6, 0x43, 0x75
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
      0x01,
      0x7b,
      0x1c,
      0x44,
      0x4c,
      0x18,
      0x2b,
      0x4b,
      0x7a,
      0x99,
      0xe2,
      0x6f,
      0x1c,
      0x3e,
      0x25,
      0x2c
    ] => Some((
      748,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x84, 0xe8, 0xd1, 0x7a, 0xd5, 0xec, 0x05, 0x32, 0xdb, 0x1d, 0x00, 0x8c, 0x62, 0xd9, 0xdb, 0xf1, 0x96, 0xd3,
            0x28, 0xf1, 0x95, 0xdb, 0x04, 0xe9, 0xd4, 0x44, 0xa4, 0x12, 0x2d, 0x10, 0x17, 0xdd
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
      0xe8,
      0xf7,
      0xb0,
      0xbb,
      0x79,
      0xaf,
      0xc6,
      0x11,
      0x4b,
      0x2e,
      0x55,
      0xa2,
      0x02,
      0x6b,
      0xe6
    ] => Some((
      749,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2d, 0x66, 0xc9, 0x99, 0x71, 0x0d, 0xfb, 0xac, 0xfa, 0xa6, 0xa8, 0x01, 0x47, 0xc6, 0x72, 0xc5, 0xbe, 0x64,
            0xc0, 0x6b, 0x50, 0xfd, 0x8c, 0xa0, 0xb0, 0xe4, 0x67, 0xc8, 0x52, 0xc3, 0x4e, 0x59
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
      0x4d,
      0x2a,
      0x8f,
      0x9d,
      0xf3,
      0xa6,
      0x97,
      0x13,
      0xd7,
      0xe4,
      0x77,
      0xb1,
      0x98,
      0x01,
      0x2d,
      0x89
    ] => Some((
      750,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x93, 0x70, 0x01, 0xe0, 0x04, 0x97, 0xf3, 0xb0, 0xdc, 0x90, 0x81, 0x19, 0x8b, 0xfe, 0xe9, 0x40, 0x2f, 0x8b,
            0xf3, 0x49, 0x31, 0x9d, 0x68, 0x73, 0x35, 0xaa, 0xbe, 0x75, 0xb2, 0x5f, 0xc8, 0x68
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
      0x87,
      0xb3,
      0xab,
      0x04,
      0xee,
      0xf5,
      0x9e,
      0xa6,
      0xab,
      0xd6,
      0xa6,
      0x8f,
      0x63,
      0xf8,
      0x20,
      0xad
    ] => Some((
      751,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x01, 0x6e, 0x04, 0xe4, 0x09, 0xa0, 0x40, 0xd1, 0x53, 0xb0, 0x3d, 0x4a, 0x12, 0xc6, 0xdb, 0x46, 0x14, 0xcb,
            0x12, 0xa1, 0x1f, 0xb0, 0x11, 0x74, 0x7e, 0x57, 0x4e, 0x06, 0x5a, 0xc7, 0x01, 0x95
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
      0xe8,
      0xbb,
      0x00,
      0xeb,
      0x9a,
      0x08,
      0x4b,
      0x78,
      0x29,
      0x1b,
      0x03,
      0x00,
      0xd1,
      0x67,
      0xaa,
      0xdd
    ] => Some((
      752,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x86, 0xd0, 0xca, 0x09, 0xba, 0x56, 0xde, 0x7e, 0x13, 0xc0, 0x66, 0xbc, 0xbc, 0xf1, 0x92, 0xc9, 0x0f, 0x86,
            0x5f, 0x5c, 0xb1, 0x81, 0x71, 0xb9, 0xc8, 0x70, 0x34, 0x2a, 0x9c, 0x19, 0xc6, 0x73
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
      0x25,
      0xa0,
      0x60,
      0x7a,
      0xda,
      0xcd,
      0x21,
      0x2c,
      0x4d,
      0x4e,
      0x52,
      0x3d,
      0x67,
      0x71,
      0x4b,
      0x08
    ] => Some((
      753,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0e, 0x64, 0xd8, 0xe6, 0x1a, 0x0a, 0x50, 0xd7, 0x8a, 0x51, 0x40, 0xf9, 0xb7, 0x0b, 0x79, 0x3e, 0x53, 0xa4,
            0x8d, 0x6e, 0xde, 0x6d, 0x05, 0x74, 0xf2, 0x62, 0xe6, 0xf8, 0x9d, 0xd8, 0x25, 0x7e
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
      0x4a,
      0xb1,
      0x23,
      0x94,
      0x1d,
      0x17,
      0x76,
      0xc7,
      0x07,
      0xf9,
      0x85,
      0x7e,
      0xe0,
      0x30,
      0xc1,
      0xb2
    ] => Some((
      754,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0f, 0x11, 0x0e, 0x08, 0x0a, 0x99, 0x5a, 0x8b, 0xcd, 0x8c, 0xf8, 0x03, 0xb1, 0x58, 0x73, 0xa5, 0xbf, 0x27,
            0x1a, 0x9c, 0xc0, 0x3d, 0xc6, 0xbf, 0x31, 0xd3, 0xe6, 0xb7, 0x37, 0xb4, 0x0d, 0xa4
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
      0xa3,
      0x6d,
      0xb0,
      0xe4,
      0x33,
      0xa2,
      0xbc,
      0x39,
      0x61,
      0x8a,
      0xca,
      0x54,
      0xd6,
      0xa9,
      0xbc,
      0xdd
    ] => Some((
      755,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x32, 0x33, 0xc0, 0x4d, 0x80, 0x69, 0x1a, 0x49, 0x9e, 0x34, 0x3a, 0xbc, 0x7a, 0xbf, 0x04, 0xc3, 0x72, 0x0a,
            0xd0, 0x27, 0x07, 0xc8, 0x9e, 0x1a, 0x3f, 0xab, 0x93, 0xee, 0xf2, 0x4e, 0xb5, 0xec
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
      0xb1,
      0x2b,
      0xba,
      0x34,
      0x98,
      0xbe,
      0xf1,
      0xa9,
      0xe5,
      0xfd,
      0xf2,
      0xd7,
      0x68,
      0x18,
      0x62,
      0x0d
    ] => Some((
      756,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x23, 0x6e, 0x45, 0xeb, 0xf1, 0xef, 0x2e, 0xd3, 0xdf, 0xb2, 0x5f, 0x4d, 0x0d, 0x1f, 0x99, 0x9c, 0xd3, 0x54,
            0xfd, 0x14, 0x7d, 0x00, 0x04, 0x24, 0x94, 0xdc, 0x82, 0x5c, 0x3a, 0xbe, 0x21, 0x03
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
      0x76,
      0x67,
      0xfd,
      0x9d,
      0x16,
      0x9c,
      0x10,
      0xe5,
      0xe4,
      0x18,
      0x9e,
      0x49,
      0xe9,
      0x36,
      0x9f,
      0xb1
    ] => Some((
      757,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9c, 0x58, 0x68, 0xda, 0x4f, 0x60, 0xf6, 0xdc, 0x80, 0xf7, 0x46, 0xc3, 0x2a, 0xa1, 0x8e, 0x7b, 0x58, 0x57,
            0xc0, 0xc1, 0xe6, 0x34, 0xac, 0xbc, 0x6f, 0x5f, 0x62, 0x87, 0xbe, 0x18, 0xf1, 0xc2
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
      0x35,
      0x07,
      0xd7,
      0x18,
      0xe6,
      0x37,
      0xbb,
      0x15,
      0x53,
      0x7a,
      0x58,
      0x5a,
      0x5e,
      0x2e,
      0x16,
      0x2d
    ] => Some((
      758,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7c, 0xd6, 0x2d, 0xd3, 0xdb, 0x51, 0xc7, 0xd4, 0x59, 0x1a, 0x7e, 0x97, 0x40, 0xb8, 0x8f, 0xfc, 0xef, 0x1c,
            0x24, 0x19, 0x21, 0xf9, 0xcb, 0xf0, 0xbc, 0x04, 0x4e, 0xd1, 0xb3, 0xaf, 0x8c, 0x1e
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
      0xc0,
      0xbe,
      0x46,
      0xdc,
      0xf4,
      0x42,
      0x0d,
      0xb0,
      0xe9,
      0xf1,
      0x71,
      0x44,
      0xa5,
      0xc4,
      0x91,
      0x8a
    ] => Some((
      759,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd7, 0x4c, 0xb7, 0x37, 0x8d, 0x39, 0x98, 0xa7, 0xb5, 0x7d, 0xc6, 0x03, 0x4c, 0x79, 0x11, 0xf9, 0xfd, 0xea,
            0x82, 0x2c, 0xa6, 0x35, 0xa5, 0x95, 0x5b, 0x0a, 0xc1, 0xd1, 0x41, 0x13, 0x7d, 0x05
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
      0x37,
      0xaf,
      0x9b,
      0x72,
      0xa3,
      0x25,
      0x84,
      0x50,
      0x2a,
      0xde,
      0x3c,
      0xa4,
      0x76,
      0xbc,
      0xd8,
      0x9b
    ] => Some((
      760,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc3, 0x4e, 0xfa, 0x1e, 0x22, 0x57, 0x2c, 0x92, 0x97, 0x39, 0xcc, 0x76, 0x1f, 0x96, 0x20, 0xb6, 0x8a, 0x0e,
            0x19, 0xdc, 0x42, 0x06, 0xd9, 0xea, 0x59, 0x49, 0xec, 0x24, 0x36, 0x36, 0x9b, 0xb0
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
      0xa4,
      0x1b,
      0xfd,
      0x0e,
      0x6f,
      0xf2,
      0x30,
      0xec,
      0x2b,
      0x2c,
      0x8f,
      0x3b,
      0x92,
      0xf7,
      0xb4,
      0x14
    ] => Some((
      761,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa1, 0x00, 0x28, 0xad, 0xab, 0x5f, 0xc7, 0x6c, 0xe3, 0xbf, 0x9d, 0x15, 0x7d, 0x05, 0x0f, 0xcf, 0x5f, 0x65,
            0x56, 0x24, 0x00, 0x06, 0x8b, 0x49, 0x8d, 0x4f, 0x24, 0xbd, 0x2a, 0x9d, 0xf1, 0xa6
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
      0x80,
      0xf3,
      0x9f,
      0xc4,
      0x17,
      0x68,
      0x9f,
      0x30,
      0xe0,
      0x06,
      0xa0,
      0xd4,
      0xfe,
      0xfd,
      0xe3,
      0x02
    ] => Some((
      762,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd8, 0xf1, 0xe3, 0x46, 0x6a, 0x2f, 0xff, 0x46, 0x2a, 0x3c, 0x82, 0xe1, 0x84, 0xa9, 0x89, 0x39, 0xc6, 0xd5,
            0x32, 0x21, 0x98, 0x46, 0xc8, 0xab, 0xf2, 0xeb, 0x42, 0xdf, 0x3f, 0x1c, 0x35, 0xea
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
      0xe5,
      0xac,
      0xfe,
      0xf0,
      0x1a,
      0x2b,
      0xf4,
      0x46,
      0x25,
      0x60,
      0xab,
      0x8d,
      0x47,
      0x4e,
      0xcf,
      0x50
    ] => Some((
      763,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf2, 0xa3, 0xa2, 0xee, 0x02, 0xe2, 0x6a, 0x4c, 0xbd, 0xf9, 0xcb, 0x3b, 0x90, 0x5e, 0x25, 0x6e, 0x5e, 0x2b,
            0x76, 0x46, 0xf1, 0x70, 0xa2, 0x12, 0x45, 0xb4, 0xd5, 0x62, 0xe6, 0xf0, 0xa1, 0x5e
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
      0x20,
      0x19,
      0xba,
      0x3d,
      0x48,
      0x78,
      0x85,
      0xf3,
      0x76,
      0x5d,
      0x49,
      0xeb,
      0x9f,
      0xf9,
      0xff,
      0x33
    ] => Some((
      764,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbe, 0x51, 0x7c, 0x05, 0x94, 0x4a, 0xa9, 0x2e, 0x73, 0x36, 0x07, 0x5f, 0x3f, 0x5c, 0x03, 0x1c, 0xc9, 0xc8,
            0x55, 0x0c, 0x94, 0xbd, 0x1e, 0xd7, 0xe0, 0xab, 0x8c, 0x0d, 0xdd, 0x8e, 0xa1, 0xdf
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
      0xff,
      0x33,
      0x90,
      0xa7,
      0xcf,
      0x5e,
      0xb2,
      0xc9,
      0x87,
      0xae,
      0xb5,
      0x6b,
      0xae,
      0x87,
      0xb8,
      0x22
    ] => Some((
      765,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3e, 0xb0, 0xb4, 0xe1, 0xd9, 0x92, 0xfa, 0x78, 0xab, 0xfb, 0x2e, 0xea, 0x6e, 0xdc, 0x6a, 0x35, 0x1d, 0xda,
            0x73, 0xd8, 0x22, 0xba, 0xf8, 0x60, 0x88, 0x8b, 0x49, 0x37, 0x55, 0x89, 0x8f, 0x11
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
      0x52,
      0x34,
      0x7b,
      0x13,
      0x9c,
      0x06,
      0x5c,
      0xc0,
      0x1a,
      0xde,
      0xb0,
      0xf4,
      0x95,
      0x20,
      0x29,
      0x61
    ] => Some((
      766,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9d, 0x48, 0x71, 0x6c, 0xa3, 0x1f, 0x73, 0xc4, 0x7b, 0xe7, 0x76, 0xce, 0x5a, 0x29, 0xe8, 0xe8, 0xf2, 0x69,
            0x0c, 0xc0, 0x66, 0x1f, 0xbc, 0xbd, 0x3c, 0x9c, 0x1f, 0x8a, 0x44, 0x80, 0x59, 0x19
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
      0x23,
      0xbd,
      0x04,
      0x0b,
      0xa3,
      0x3f,
      0xe2,
      0x8c,
      0x01,
      0xe5,
      0xf6,
      0xb7,
      0x3f,
      0xd1,
      0x87,
      0xdb
    ] => Some((
      767,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4d, 0xb6, 0x45, 0xc1, 0xde, 0xb3, 0xcc, 0x9c, 0xac, 0x03, 0x9f, 0xca, 0x34, 0x75, 0x8c, 0x90, 0x58, 0x15,
            0x48, 0x71, 0x78, 0x6e, 0x47, 0xbf, 0x59, 0xb3, 0x52, 0x83, 0x4c, 0xf7, 0x0b, 0xa5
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
    736 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::is_battle_mentor_8cbfb21cdf(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    737 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::is_folklore_book_unlocked_b96aee00e5(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    738 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::is_framers_kit_unlocked_2e22590c40(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    739 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::is_glasses_style_unlocked_b6a549d45c(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    740 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::is_glasses_unlocked_d97426e02b(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    741 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::is_mc_guffin_unlocked_af724f7688(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    742 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::is_meister_flag_303ff435d3(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    743 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::is_meister_flag_and_has_soul_stone_equipped_3cc417796e(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    744 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::is_meister_flag_max_count_b86c180c20(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    745 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::is_mentor_d8ecdbaa19(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    746 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::is_mount_unlocked_d2c86c6d9b(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    747 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::is_novice_30a7475ee4(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    748 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::is_orchestrion_roll_unlocked_017b1c444c(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    749 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::is_ornament_unlocked_2de8f7b0bb(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    750 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::is_returner_4d2a8f9df3(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    751 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::is_secret_recipe_book_unlocked_87b3ab04ee(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    752 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::is_trade_mentor_e8bb00eb9a(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    753 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::is_weekly_bingo_expired_25a0607ada(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    754 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::is_weekly_bingo_sticker_placed_4ab123941d(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    755 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::set_glasses_style_unlocked_a36db0e433(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    756 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PlayerState::set_ornament_unlocked_b12bba3498(
        receiver as *mut crate::native::client::game::ui::PlayerState,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    757 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PublicInstance::close_instance_selection_7667fd9d16(
        receiver as *mut crate::native::client::game::ui::PublicInstance,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    758 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PublicInstance::show_instance_selection_3507d718e6(
        receiver as *mut crate::native::client::game::ui::PublicInstance,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 11, 8)?) as *mut u32,
        (check(args, 3, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    759 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PvPProfile::get_previous_series_claimed_rank_c0be46dcf4(
        receiver as *mut crate::native::client::game::ui::PvPProfile,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    760 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PvPProfile::get_previous_series_rank_37af9b72a3(
        receiver as *mut crate::native::client::game::ui::PvPProfile,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    761 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PvPProfile::get_pv_p_current_rank_experience_a41bfd0e6f(
        receiver as *mut crate::native::client::game::ui::PvPProfile,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    762 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PvPProfile::get_pv_p_current_rank_needed_experience_80f39fc417(
        receiver as *mut crate::native::client::game::ui::PvPProfile,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    763 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PvPProfile::get_pv_p_rank_e5acfef01a(
        receiver as *mut crate::native::client::game::ui::PvPProfile,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    764 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PvPProfile::get_pv_p_total_experience_2019ba3d48(
        receiver as *mut crate::native::client::game::ui::PvPProfile,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    765 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PvPProfile::get_series_claimed_rank_ff3390a7cf(
        receiver as *mut crate::native::client::game::ui::PvPProfile,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    766 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PvPProfile::get_series_current_rank_52347b139c(
        receiver as *mut crate::native::client::game::ui::PvPProfile,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    767 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PvPProfile::get_series_experience_23bd040ba3(
        receiver as *mut crate::native::client::game::ui::PvPProfile,
        context
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
