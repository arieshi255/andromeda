use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x99,
      0x5e,
      0x60,
      0xa7,
      0x29,
      0xff,
      0x57,
      0x0b,
      0xe6,
      0x6c,
      0xd5,
      0xa1,
      0x78,
      0xf0,
      0x97,
      0x56
    ] => Some((
      1984,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x58, 0x19, 0x12, 0xb5, 0x31, 0x97, 0x88, 0xbc, 0xd9, 0xfe, 0xbd, 0xda, 0xff, 0x31, 0x70, 0x07, 0xd3, 0xab,
            0x02, 0x9f, 0xaf, 0xdf, 0x6e, 0xb2, 0xa4, 0x9f, 0x7f, 0xfe, 0x8c, 0x43, 0x36, 0x24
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
      0xc3,
      0xd7,
      0x48,
      0x95,
      0xed,
      0x04,
      0x31,
      0x4d,
      0xdf,
      0xf1,
      0x33,
      0x1c,
      0x3e,
      0x11,
      0xa8,
      0x90
    ] => Some((
      1985,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x98, 0xf3, 0xd8, 0x0c, 0x29, 0xa0, 0xd0, 0x2e, 0x82, 0x01, 0xab, 0xf7, 0xe7, 0x16, 0x01, 0x17, 0xb3, 0xa0,
            0x21, 0x23, 0xf8, 0x6c, 0xdf, 0xcd, 0x1c, 0x65, 0x7b, 0x75, 0x7a, 0xd6, 0x6e, 0xa8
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
      0x26,
      0x06,
      0x63,
      0x75,
      0xe3,
      0x83,
      0x79,
      0x6b,
      0x3b,
      0x97,
      0x20,
      0x42,
      0x6c,
      0x81,
      0xf8,
      0x5b
    ] => Some((
      1986,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4c, 0x79, 0xb1, 0x15, 0xf6, 0x86, 0xea, 0x7d, 0x02, 0xbb, 0xbd, 0x5b, 0xdf, 0xd4, 0x94, 0x37, 0xc9, 0x89,
            0xf0, 0x05, 0xe6, 0x12, 0xe1, 0xa2, 0x9e, 0x2b, 0xab, 0xed, 0x0e, 0x85, 0x80, 0xa1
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
      0x1f,
      0x3a,
      0x3a,
      0xfa,
      0xce,
      0x02,
      0xa3,
      0x8e,
      0x04,
      0x6b,
      0xba,
      0x88,
      0x93,
      0xfc,
      0x40,
      0x6a
    ] => Some((
      1987,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x88, 0xf0, 0xfe, 0x32, 0xd3, 0xe8, 0x57, 0x42, 0x26, 0xc3, 0x55, 0x65, 0xa1, 0x52, 0xfa, 0xa6, 0xc9, 0xf7,
            0x51, 0x09, 0xed, 0x7c, 0x32, 0x32, 0xed, 0x03, 0xed, 0x01, 0x0c, 0x11, 0xe6, 0x18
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
      0xf7,
      0x8e,
      0x30,
      0xea,
      0x97,
      0x43,
      0x02,
      0x9b,
      0x1d,
      0x8d,
      0x0f,
      0xb7,
      0x61,
      0x31,
      0x09,
      0xf7
    ] => Some((
      1988,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf9, 0x18, 0xd5, 0x76, 0x25, 0xf1, 0x7a, 0x2e, 0x04, 0x16, 0x69, 0xc8, 0xd1, 0xa2, 0xa4, 0xf9, 0xf5, 0x6b,
            0x9e, 0xee, 0x6e, 0x53, 0xbf, 0xcb, 0x69, 0xae, 0x2a, 0x4e, 0x5d, 0x60, 0x19, 0x75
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
      0xcb,
      0x01,
      0x04,
      0x45,
      0x4b,
      0xb1,
      0x38,
      0x29,
      0x7a,
      0xb1,
      0x33,
      0x76,
      0x86,
      0xaf,
      0x6f
    ] => Some((
      1989,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x86, 0xb9, 0xc4, 0x36, 0x70, 0x3e, 0xa2, 0xa2, 0xe3, 0x5b, 0xae, 0xb1, 0x76, 0xfc, 0x9a, 0x37, 0x06, 0x43,
            0x46, 0x0f, 0xbc, 0x3c, 0xff, 0x44, 0x56, 0x96, 0xe2, 0x9a, 0xbb, 0x45, 0x04, 0xd8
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
      0x4b,
      0xf8,
      0xf2,
      0x1a,
      0x72,
      0x5f,
      0xa8,
      0xe4,
      0xd0,
      0x7d,
      0xc3,
      0x27,
      0x91,
      0xcb,
      0xb9,
      0xa9
    ] => Some((
      1990,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x63, 0x4d, 0xef, 0x02, 0x1a, 0xac, 0x5c, 0xcd, 0x38, 0x33, 0x2c, 0x2f, 0x64, 0x5b, 0x4d, 0x23, 0x09, 0xe2,
            0xbb, 0x8f, 0x91, 0x9c, 0x06, 0x78, 0xf0, 0x7a, 0x70, 0xe1, 0x3e, 0x43, 0x0a, 0x59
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
      0x61,
      0x12,
      0x81,
      0x54,
      0xec,
      0x65,
      0x97,
      0xb5,
      0x42,
      0xb8,
      0x9f,
      0x18,
      0xcd,
      0xa1,
      0x6d,
      0xa5
    ] => Some((
      1991,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2e, 0xf7, 0x85, 0x29, 0xb9, 0x70, 0x31, 0x56, 0xea, 0x85, 0x7b, 0x36, 0x70, 0x41, 0xf0, 0xbf, 0x72, 0xfe,
            0x96, 0xd8, 0x11, 0xc6, 0x91, 0x55, 0xfa, 0x42, 0x35, 0x00, 0x7b, 0xa4, 0x55, 0x9a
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
      0xe3,
      0xb3,
      0xa9,
      0x06,
      0xbd,
      0xa5,
      0x3c,
      0x21,
      0x57,
      0x79,
      0x62,
      0x8a,
      0x7f,
      0x75,
      0x5a,
      0x03
    ] => Some((
      1992,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x38, 0xf8, 0xad, 0x3b, 0x1c, 0xa9, 0xf8, 0x6c, 0xb5, 0xd9, 0x13, 0xd4, 0x7b, 0x6f, 0xd3, 0xf9, 0x84, 0xa9,
            0x85, 0xff, 0x9d, 0x64, 0x11, 0x12, 0xe8, 0xa9, 0x51, 0xc1, 0x37, 0x70, 0x42, 0x2f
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
      0x1f,
      0x17,
      0xae,
      0xaa,
      0xd5,
      0xc4,
      0x55,
      0x28,
      0xa8,
      0x07,
      0x6a,
      0x8c,
      0xda,
      0x89,
      0x26,
      0x2a
    ] => Some((
      1993,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4c, 0x3e, 0xef, 0x64, 0x90, 0x4b, 0x68, 0xd8, 0xb6, 0x46, 0xe1, 0x7b, 0x30, 0xa8, 0xfd, 0x51, 0xf3, 0xd8,
            0x43, 0xce, 0xff, 0x54, 0xb0, 0x95, 0xf5, 0xfd, 0x0a, 0x0a, 0x93, 0x1d, 0xb0, 0x4f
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
      0xcc,
      0xaa,
      0xd9,
      0x29,
      0xaa,
      0x3d,
      0x75,
      0x99,
      0x36,
      0x09,
      0xb9,
      0xf3,
      0xc1,
      0xff,
      0x98,
      0x4e
    ] => Some((
      1994,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc3, 0x36, 0x15, 0x85, 0xd0, 0xc6, 0xdb, 0xcd, 0x3a, 0x1f, 0x93, 0xd6, 0xc6, 0xea, 0x6f, 0x86, 0x43, 0x9a,
            0x11, 0x99, 0xdf, 0x4e, 0x3d, 0xa6, 0x52, 0x1d, 0x7c, 0x65, 0xf9, 0x86, 0x2c, 0x83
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
      0x2a,
      0x80,
      0x4f,
      0xe0,
      0xf0,
      0x2c,
      0xf6,
      0x3e,
      0xd8,
      0x46,
      0x64,
      0x93,
      0x42,
      0x23,
      0x5c,
      0x9d
    ] => Some((
      1995,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc6, 0x65, 0x70, 0xc9, 0x2c, 0x5f, 0xf1, 0x8f, 0x7c, 0x0f, 0x81, 0xff, 0x65, 0xe5, 0x74, 0xc9, 0x4e, 0x88,
            0x54, 0x88, 0x2c, 0x70, 0xe5, 0x34, 0xa4, 0x0d, 0x6a, 0xd0, 0x0f, 0xc7, 0xf1, 0x3c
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
      0x36,
      0x28,
      0x28,
      0x13,
      0x90,
      0x42,
      0x72,
      0x2c,
      0xaf,
      0xb6,
      0xc4,
      0xd7,
      0x33,
      0x8c,
      0x4e,
      0x65
    ] => Some((
      1996,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x25, 0xe9, 0x12, 0xef, 0xa9, 0x54, 0x18, 0xcc, 0xbd, 0x18, 0xac, 0x2a, 0x7d, 0xf8, 0x29, 0x35, 0x0a, 0x7b,
            0x5a, 0xa9, 0xee, 0x42, 0x3f, 0xc6, 0x48, 0x0c, 0x53, 0x23, 0xf7, 0x3a, 0x21, 0x8d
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
      0xc1,
      0xfe,
      0xbf,
      0x54,
      0x44,
      0xac,
      0x0f,
      0xef,
      0xf4,
      0x51,
      0x40,
      0xa7,
      0x44,
      0x39,
      0xe9,
      0x89
    ] => Some((
      1997,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6c, 0x92, 0xe0, 0xd2, 0x38, 0x67, 0xba, 0xd0, 0x1e, 0x62, 0xd4, 0x2d, 0x1b, 0xfc, 0xe0, 0x43, 0xdc, 0x17,
            0x7e, 0x79, 0x7b, 0x7e, 0x0f, 0x3b, 0x96, 0xff, 0xbe, 0x29, 0xea, 0x96, 0x87, 0x06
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
      0xb7,
      0x27,
      0x9d,
      0x59,
      0x64,
      0x8f,
      0xfd,
      0xd4,
      0xe2,
      0xeb,
      0x04,
      0x55,
      0xf5,
      0xcf,
      0xcf,
      0xbf
    ] => Some((
      1998,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd6, 0xbb, 0x9e, 0xc5, 0xf9, 0x3e, 0xfc, 0x36, 0xed, 0x36, 0xfa, 0xda, 0x10, 0x0d, 0x83, 0x97, 0x95, 0xb0,
            0xfc, 0x70, 0x05, 0x85, 0x48, 0x0b, 0xe8, 0xdf, 0xcb, 0xbb, 0x5f, 0x39, 0xd3, 0xeb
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
      0x23,
      0x3f,
      0x6f,
      0x96,
      0xbc,
      0xf0,
      0xa2,
      0xb2,
      0x35,
      0x74,
      0xc0,
      0xea,
      0xbb,
      0x63,
      0xc3,
      0x47
    ] => Some((
      1999,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd7, 0xc8, 0x29, 0x75, 0x28, 0x76, 0xb4, 0xe4, 0x7e, 0x56, 0x02, 0x58, 0x74, 0x72, 0xf1, 0xa7, 0x87, 0xe2,
            0x55, 0x7c, 0x87, 0x90, 0xaf, 0x2a, 0x54, 0x74, 0x5e, 0x01, 0x4a, 0xb0, 0x3f, 0x4c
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
      0xbe,
      0xc2,
      0xe6,
      0xfa,
      0x55,
      0xe0,
      0x58,
      0x7c,
      0x3b,
      0x84,
      0x0b,
      0xad,
      0xe4,
      0xf4,
      0x66
    ] => Some((
      2000,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbe, 0x89, 0xbf, 0x16, 0x87, 0xeb, 0x03, 0x1c, 0xf0, 0xf3, 0xa7, 0xf5, 0x7e, 0xd1, 0xa0, 0xe9, 0x67, 0x15,
            0x4d, 0x07, 0x9c, 0xe4, 0x96, 0xb3, 0x5a, 0xcf, 0xb4, 0x2b, 0xfa, 0xe5, 0xf2, 0x3d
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
      0x82,
      0x83,
      0x71,
      0xa2,
      0x69,
      0x5c,
      0x46,
      0x38,
      0xeb,
      0x46,
      0x7a,
      0xef,
      0x43,
      0xf2,
      0x66,
      0x1a
    ] => Some((
      2001,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x64, 0x42, 0x14, 0xd6, 0x14, 0x6c, 0x88, 0xab, 0xb4, 0x8e, 0xe6, 0x09, 0x3a, 0x6f, 0x61, 0x61, 0x7e, 0x83,
            0x62, 0x36, 0x16, 0xca, 0x14, 0x75, 0xee, 0xc5, 0x99, 0x79, 0x11, 0x79, 0x1e, 0x0a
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
      0x5c,
      0x52,
      0x61,
      0x17,
      0x7f,
      0x61,
      0xdd,
      0x70,
      0x7a,
      0x5a,
      0x58,
      0x56,
      0xd4,
      0x29,
      0x7e,
      0x8c
    ] => Some((
      2002,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x27, 0xe4, 0xde, 0xfb, 0xb4, 0x70, 0xec, 0x68, 0xfb, 0xc1, 0x2b, 0xbb, 0xea, 0x0f, 0x66, 0x59, 0xb9, 0x28,
            0xf9, 0xef, 0x09, 0xf5, 0x91, 0x55, 0xdb, 0x38, 0x7b, 0xfd, 0x61, 0xc8, 0x1d, 0x39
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
      0x0e,
      0x91,
      0x43,
      0xf5,
      0x70,
      0xa1,
      0x6d,
      0xfe,
      0x92,
      0x46,
      0xef,
      0xdc,
      0xa0,
      0x93,
      0x40,
      0xf2
    ] => Some((
      2003,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd9, 0x9f, 0xce, 0x9a, 0x8a, 0x03, 0x99, 0xe9, 0xc6, 0x89, 0x3b, 0x6d, 0x96, 0x3a, 0x02, 0x61, 0xe9, 0xea,
            0x15, 0x0d, 0x53, 0xe7, 0xea, 0x16, 0xa6, 0xbc, 0x58, 0xe9, 0x1a, 0xa9, 0xde, 0x24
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
      0xd3,
      0x3f,
      0x38,
      0x62,
      0x1a,
      0x04,
      0xa0,
      0xc8,
      0xf0,
      0x04,
      0xf4,
      0xa0,
      0xcb,
      0x9c,
      0x21,
      0xc2
    ] => Some((
      2004,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2c, 0xa2, 0xff, 0x53, 0xa4, 0x04, 0x7b, 0xdc, 0x38, 0xca, 0x59, 0x6f, 0x6e, 0x4e, 0x6b, 0xba, 0x05, 0x6f,
            0xc2, 0x03, 0xec, 0x85, 0xb0, 0xf3, 0xea, 0x2b, 0x75, 0x9a, 0x3c, 0xa8, 0x0c, 0x2b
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
      0x32,
      0x1d,
      0x52,
      0x41,
      0xc7,
      0x0d,
      0x4b,
      0xdf,
      0xdf,
      0x79,
      0x44,
      0xc1,
      0x17,
      0x98,
      0x98,
      0x37
    ] => Some((
      2005,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xaa, 0xbf, 0x9a, 0xd3, 0xc4, 0x7e, 0x3d, 0xfe, 0x37, 0x3b, 0x4e, 0x66, 0x27, 0x68, 0xe0, 0x9a, 0xcd, 0x30,
            0xe8, 0x25, 0x8f, 0xea, 0xff, 0xf9, 0xcd, 0x41, 0x0e, 0x01, 0xda, 0x60, 0xe3, 0xc6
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
      0xf9,
      0xcc,
      0x16,
      0xf8,
      0xc8,
      0x3d,
      0x22,
      0xd1,
      0xc7,
      0x68,
      0x97,
      0xb6,
      0x4f,
      0xe6,
      0xbe
    ] => Some((
      2006,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x96, 0x09, 0x23, 0x8d, 0xf8, 0xe5, 0x45, 0x80, 0x57, 0x7e, 0xc2, 0x47, 0xb6, 0xe9, 0xdb, 0xc4, 0x54, 0x8f,
            0x8f, 0xf2, 0xaf, 0xd0, 0x81, 0x4b, 0x19, 0xc9, 0xe9, 0xef, 0x98, 0x72, 0x90, 0xf0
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
      0xfa,
      0xe8,
      0xdf,
      0x8c,
      0x6c,
      0xd2,
      0xb2,
      0x60,
      0x79,
      0x8d,
      0x8a,
      0x61,
      0x50,
      0x62,
      0x39,
      0x25
    ] => Some((
      2007,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbc, 0x46, 0x92, 0xd7, 0x50, 0xd4, 0x61, 0x26, 0xf1, 0x39, 0x72, 0xca, 0xb4, 0xe3, 0xc8, 0xfd, 0x64, 0x17,
            0x0e, 0xa7, 0xdb, 0xe0, 0x14, 0xee, 0x7e, 0x4f, 0x08, 0xde, 0x25, 0x7a, 0x64, 0x34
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
      0x03,
      0x63,
      0x4c,
      0x5c,
      0xd4,
      0x3a,
      0x52,
      0xfe,
      0x5f,
      0x96,
      0xf2,
      0x42,
      0xe5,
      0xda,
      0xc6,
      0x88
    ] => Some((
      2008,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0e, 0xd7, 0x99, 0x73, 0xdd, 0xf0, 0xd8, 0xc6, 0xad, 0x71, 0xed, 0x1d, 0x84, 0x5f, 0x93, 0x60, 0x25, 0xf9,
            0x3c, 0x49, 0xa8, 0xea, 0x33, 0x9b, 0x77, 0x9e, 0x5b, 0x43, 0xa1, 0x3a, 0x08, 0x34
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
      0x0d,
      0x30,
      0xee,
      0xfa,
      0x01,
      0x25,
      0x86,
      0x35,
      0xd8,
      0xc2,
      0x16,
      0x31,
      0x65,
      0xd9,
      0x0f,
      0x3f
    ] => Some((
      2009,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5a, 0x59, 0x27, 0xf1, 0x52, 0xfe, 0xa8, 0x92, 0xa7, 0x81, 0xd6, 0xee, 0x92, 0x27, 0x3b, 0xe8, 0x6a, 0x88,
            0xca, 0xf9, 0xd2, 0x5f, 0x3f, 0x07, 0x57, 0xa0, 0x20, 0x59, 0xdf, 0x5a, 0x97, 0x3d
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
      0xa5,
      0x9f,
      0xf9,
      0xc5,
      0x65,
      0xc7,
      0x99,
      0x42,
      0xb2,
      0x82,
      0x96,
      0xb1,
      0x4c,
      0x62,
      0x24
    ] => Some((
      2010,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x97, 0xcf, 0x23, 0x31, 0xfb, 0x3b, 0xaa, 0xe1, 0xef, 0x9c, 0xfa, 0x67, 0xe8, 0xdb, 0x32, 0x4c, 0xe9, 0xd3,
            0xfd, 0x63, 0x17, 0xc5, 0x58, 0xf3, 0x77, 0xd6, 0xd7, 0x91, 0x51, 0x4b, 0x14, 0x6b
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
      0xe7,
      0xd5,
      0x5b,
      0xf0,
      0x4d,
      0x0d,
      0x4f,
      0xd8,
      0xee,
      0xae,
      0xba,
      0xa1,
      0xab,
      0x3c,
      0x84
    ] => Some((
      2011,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe7, 0xf7, 0x2d, 0x4a, 0x75, 0x9d, 0xb7, 0x1f, 0xd5, 0x34, 0x63, 0xa6, 0xb5, 0xbc, 0x44, 0x07, 0xde, 0xb2,
            0xdb, 0xec, 0x65, 0x92, 0x17, 0xe2, 0x67, 0xbd, 0xe5, 0xf7, 0x97, 0xbf, 0x3c, 0xa9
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
      0x23,
      0x85,
      0x1e,
      0x84,
      0xb6,
      0x45,
      0x2a,
      0xe9,
      0x60,
      0xbf,
      0x31,
      0x6a,
      0x2a,
      0x64,
      0x19
    ] => Some((
      2012,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa6, 0xba, 0x3f, 0x94, 0x9a, 0x76, 0xe7, 0x48, 0xab, 0x20, 0xf2, 0xbd, 0x91, 0x18, 0x2b, 0x3a, 0x65, 0xd3,
            0xce, 0x86, 0x94, 0xd8, 0x2f, 0xcd, 0xb5, 0x42, 0x79, 0xb6, 0xfe, 0xf2, 0x35, 0x44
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
      0x84,
      0x45,
      0x1f,
      0x1f,
      0xf7,
      0x96,
      0x5f,
      0x1e,
      0x18,
      0x6e,
      0x0c,
      0xab,
      0x12,
      0x5a,
      0xc2,
      0x7f
    ] => Some((
      2013,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa6, 0x05, 0xec, 0x29, 0xad, 0xc2, 0x9d, 0x08, 0x60, 0x03, 0x27, 0x26, 0x6b, 0x3e, 0x40, 0x66, 0x0d, 0x5f,
            0xce, 0x48, 0x19, 0x5f, 0x9a, 0xa3, 0xb2, 0x69, 0xd2, 0xcb, 0xf9, 0x2b, 0xbd, 0x48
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
      0xe1,
      0x3d,
      0x8b,
      0xbe,
      0x12,
      0x68,
      0x6f,
      0x19,
      0x4c,
      0x2a,
      0x6f,
      0x4a,
      0xdf,
      0xb5,
      0x17,
      0x95
    ] => Some((
      2014,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x75, 0xc2, 0xc2, 0xf4, 0xfb, 0x05, 0x5e, 0x38, 0x19, 0x22, 0x7a, 0xce, 0x17, 0x3f, 0x86, 0x08, 0x17, 0xc5,
            0x8c, 0x4c, 0xaa, 0xee, 0xfc, 0x3c, 0xc4, 0xf7, 0xd1, 0x03, 0xfe, 0xce, 0x6f, 0x5c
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
      0x9d,
      0x9b,
      0x9a,
      0xab,
      0x97,
      0x09,
      0xb9,
      0xc9,
      0x50,
      0xa4,
      0x65,
      0x53,
      0xd8,
      0xbd,
      0xd5,
      0xfb
    ] => Some((
      2015,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x48, 0xc6, 0xaf, 0x67, 0xaa, 0x29, 0xd0, 0x56, 0xfa, 0xb6, 0xf4, 0x24, 0xfd, 0x2c, 0x92, 0x0e, 0xd7, 0x42,
            0x20, 0xf2, 0xbd, 0xbf, 0x3a, 0x4e, 0x98, 0xa0, 0x8c, 0xff, 0xae, 0x65, 0xd7, 0xd5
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
    1984 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::TabController::setup_995e60a729(
        receiver as *mut crate::native::client::ui::TabController,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::tab_controller_members::NodeInfoContainer
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1985 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::TabController::update_buttons_c3d74895ed(
        receiver as *mut crate::native::client::ui::TabController,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1986 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIClipboard::on_clipboard_data_changed_26066375e3(
        receiver as *mut crate::native::client::ui::UIClipboard,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1987 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIClipboard::on_clipboard_viewer_chain_changed_1f3a3aface(
        receiver as *mut crate::native::client::ui::UIClipboard,
        context,
        (check(args, 0, 11, 8)?) as isize,
        (check(args, 1, 11, 8)?) as isize
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1988 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIGlobals::can_apply_glamour_plates_f78e30ea97(context, (check_bool(args, 0)?) as u8)
        .map(|result| result as u64)
        .map_err(status)
        .and_then(bool_result)
    }
    1989 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIGlobals::generate_equipped_items_checksum_2dcb010445(context)
        .map(|result| value(5, result as u64))
        .map_err(status)
    }
    1990 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIGlobals::get_ui_const_4bf8f21a72(
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1991 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIGlobals::is_exported_gathering_point_timed_61128154ec(
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1992 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIGlobals::play_sound_effect_e3b3a906bd(
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut *mut crate::native::client::sound::SoundData,
        (check(args, 2, 11, 8)?) as *mut *mut crate::native::client::sound::SoundData,
        (check(args, 3, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1993 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIInputData::filter_drag_inputs_1f17aeaad5(
        receiver as *mut crate::native::client::ui::UIInputData,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1994 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIInputData::filter_gamepad_inputs_ccaad929aa(
        receiver as *mut crate::native::client::ui::UIInputData,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1995 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIInputModule::disable_pad_mouse_mode_2a804fe0f0(
        receiver as *mut crate::native::client::ui::UIInputModule,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1996 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIInputModule::handle_targeting_keybinds_3628281390(
        receiver as *mut crate::native::client::ui::UIInputModule,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1997 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::add_atk_history_entry_c1febf5444(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1998 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::cancel_drag_drop_b7279d5964(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1999 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::clear_atk_history_233f6f96bc(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2000 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::close_inventory_debec2e6fa(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2001 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::enter_g_pose_828371a269(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2002 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::enter_idle_cam_5c5261177f(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 7, 64)?) as u64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2003 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::execute_main_command_0e9143f570(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2004 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::exit_g_pose_d33f38621a(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2005 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::exit_game_321d5241c7(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2006 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::exit_idle_cam_d7f9cc16f8(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2007 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_achievement_list_module_fae8df8c6c(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2008 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_acquaintance_module_03634c5cd4(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2009 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_action_module_0d30eefa01(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2010 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_addon_config_6ea59ff9c5(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2011 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_adventure_note_module_d1e7d55bf0(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2012 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_agent_helpers_9f23851e84(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2013 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_agent_module_84451f1ff7(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2014 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_akatsuki_note_module_e13d8bbe12(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2015 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_aoz_note_module_9d9b9aab97(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
