use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xde,
      0x50,
      0x8c,
      0x96,
      0x9b,
      0x2e,
      0x56,
      0x51,
      0x11,
      0xdb,
      0xe3,
      0x88,
      0x1a,
      0x61,
      0xab,
      0xe0
    ] => Some((
      320,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x87, 0xd8, 0xe9, 0x29, 0xb0, 0x6b, 0x6f, 0x4d, 0xb0, 0xae, 0xe9, 0x0c, 0xd7, 0x15, 0x45, 0xd1, 0x2f, 0xdd,
            0xb7, 0xb8, 0x6e, 0x81, 0xfd, 0x20, 0xa2, 0x70, 0xf5, 0x45, 0xf7, 0x72, 0xc4, 0x26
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
      0x5d,
      0xbd,
      0x41,
      0x2d,
      0x55,
      0xc0,
      0x60,
      0xb5,
      0xe4,
      0xf0,
      0x05,
      0x73,
      0xc2,
      0xda,
      0x09,
      0x14
    ] => Some((
      321,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5f, 0x36, 0x17, 0x7b, 0xec, 0x3d, 0x3e, 0xf3, 0x0f, 0x7f, 0xb1, 0xdd, 0x36, 0x62, 0x6d, 0xcf, 0x9f, 0x7c,
            0xe3, 0x36, 0x9e, 0x8a, 0x38, 0x85, 0x01, 0xfe, 0x5c, 0x58, 0x77, 0xd5, 0x0f, 0xe5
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
      0xaa,
      0x99,
      0x03,
      0x0a,
      0x6a,
      0x49,
      0x91,
      0xfd,
      0x57,
      0x8e,
      0xd3,
      0x02,
      0xd8,
      0x8e,
      0xe2,
      0x53
    ] => Some((
      322,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x93, 0xef, 0xc4, 0xfa, 0x45, 0xac, 0x72, 0x50, 0xf2, 0x8d, 0x56, 0x82, 0x91, 0x0a, 0x89, 0xaa, 0x80, 0x11,
            0xd8, 0x7e, 0xd7, 0xde, 0x4b, 0x51, 0x0f, 0xf7, 0x3f, 0x14, 0x10, 0x7d, 0xf0, 0x44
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
      0xbd,
      0x76,
      0x00,
      0x15,
      0x50,
      0x97,
      0xcf,
      0x1f,
      0x91,
      0xf3,
      0x3f,
      0xf8,
      0x67,
      0x84,
      0x4f,
      0xab
    ] => Some((
      323,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3b, 0x9c, 0xa6, 0xe4, 0xf9, 0xaf, 0x05, 0x4d, 0x7b, 0x5c, 0x58, 0x0a, 0x83, 0xda, 0x50, 0xbe, 0x7b, 0x73,
            0xbd, 0xdb, 0xc8, 0x66, 0xf1, 0xd7, 0x27, 0x03, 0xcd, 0x76, 0x3f, 0x7c, 0xb7, 0x26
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
      0x8e,
      0xa4,
      0x81,
      0x29,
      0xd4,
      0x12,
      0x06,
      0xb4,
      0x9c,
      0x5f,
      0xa7,
      0xbc,
      0xb7,
      0xeb,
      0xc6,
      0xa5
    ] => Some((
      324,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2f, 0x6e, 0x3f, 0xe2, 0xeb, 0xe7, 0x6c, 0x60, 0x1e, 0x10, 0x20, 0x98, 0xd4, 0x15, 0x90, 0x73, 0x3f, 0x11,
            0xdf, 0x23, 0x38, 0x31, 0x57, 0x4d, 0x69, 0x6e, 0x36, 0x3f, 0xc8, 0x86, 0xd7, 0x0c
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
      0x12,
      0x2b,
      0x3e,
      0xab,
      0xcd,
      0xdd,
      0x1d,
      0xb9,
      0x19,
      0x84,
      0xec,
      0x86,
      0x94,
      0xa0,
      0x77,
      0x66
    ] => Some((
      325,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcc, 0x24, 0x1c, 0x67, 0xe8, 0x83, 0x6a, 0x01, 0xc4, 0xac, 0xb6, 0x06, 0x76, 0x80, 0xb2, 0x3e, 0x9f, 0x4d,
            0xca, 0x8e, 0x4d, 0x3a, 0x65, 0x4d, 0xd6, 0xe7, 0x66, 0x77, 0x28, 0x3a, 0x4a, 0x85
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
      0x1e,
      0x56,
      0x91,
      0xc9,
      0x3e,
      0x2f,
      0x01,
      0xe0,
      0x23,
      0x11,
      0x90,
      0xdd,
      0x75,
      0xed,
      0x09,
      0x35
    ] => Some((
      326,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x78, 0x81, 0xeb, 0x35, 0xaf, 0x56, 0xfb, 0x3c, 0x07, 0x98, 0xb2, 0xc4, 0xc5, 0xf2, 0xdd, 0x7a, 0xf9, 0xe7,
            0x89, 0x59, 0x34, 0x5d, 0x50, 0x80, 0xe6, 0x84, 0xd8, 0xd3, 0xa7, 0x43, 0xbf, 0xca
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
      0xf3,
      0xea,
      0x41,
      0xf9,
      0x26,
      0xf2,
      0x0c,
      0xa1,
      0x1b,
      0x73,
      0xca,
      0xeb,
      0x6a,
      0x67,
      0x89,
      0x69
    ] => Some((
      327,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x47, 0x7c, 0x7f, 0x0f, 0xb3, 0x1c, 0xcd, 0x72, 0x56, 0x2d, 0x76, 0x96, 0x5d, 0x13, 0x83, 0xdf, 0x75, 0x5c,
            0xed, 0x95, 0xd9, 0x1f, 0xbb, 0x18, 0x14, 0x4e, 0xc2, 0xed, 0xcc, 0x4a, 0x29, 0x06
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
      0xa2,
      0xef,
      0x85,
      0xfb,
      0x97,
      0x98,
      0x6b,
      0xd5,
      0xc1,
      0x71,
      0xf2,
      0x02,
      0x09,
      0xba,
      0x81,
      0xcb
    ] => Some((
      328,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x59, 0xcd, 0xa8, 0xa7, 0xeb, 0x8b, 0x2f, 0x08, 0xce, 0x99, 0xe3, 0xde, 0xde, 0x6b, 0xfe, 0xfa, 0xd3, 0xca,
            0x2e, 0xe3, 0xd5, 0xb2, 0x11, 0xec, 0xe7, 0x4b, 0x35, 0xb7, 0xaa, 0x43, 0x94, 0xc3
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
      0x15,
      0xeb,
      0xbc,
      0xa9,
      0xbf,
      0x56,
      0xc3,
      0x19,
      0x8b,
      0xe8,
      0x02,
      0x56,
      0x55,
      0xa9,
      0xc4,
      0xae
    ] => Some((
      329,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x39, 0x89, 0xf7, 0x29, 0x70, 0x8e, 0x4b, 0x2b, 0x88, 0xc3, 0x73, 0x68, 0x2a, 0xde, 0xc8, 0xa1, 0xf3, 0xa4,
            0x44, 0xa5, 0x6f, 0x4c, 0x3b, 0xdd, 0xaf, 0x18, 0xa3, 0xa9, 0x75, 0xa9, 0x48, 0xdd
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
      0xa2,
      0xbf,
      0xbb,
      0x71,
      0x20,
      0x05,
      0x41,
      0x99,
      0x29,
      0x05,
      0xa0,
      0xf4,
      0xa8,
      0xc8,
      0xeb,
      0x66
    ] => Some((
      330,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8a, 0x8b, 0xd2, 0x42, 0x47, 0xe9, 0xd9, 0x96, 0x62, 0xa7, 0x76, 0x21, 0xad, 0x30, 0x1f, 0xe6, 0x75, 0x26,
            0x95, 0xac, 0x43, 0xa8, 0x41, 0xed, 0x61, 0xee, 0x13, 0x89, 0x0f, 0xa5, 0x7b, 0x46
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
      0x47,
      0x42,
      0xbd,
      0x4c,
      0x39,
      0xf6,
      0xcc,
      0xeb,
      0x6f,
      0x54,
      0x95,
      0xc2,
      0xea,
      0x0f,
      0xf4,
      0x4e
    ] => Some((
      331,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x47, 0xa3, 0xb4, 0x43, 0x31, 0xb2, 0x96, 0xc9, 0x88, 0x4c, 0xfd, 0x2f, 0x33, 0xfb, 0xfa, 0x70, 0xc7, 0xf7,
            0x73, 0xbb, 0x93, 0xbc, 0xe7, 0x11, 0x36, 0xf4, 0x55, 0x24, 0x8a, 0x05, 0x1d, 0x40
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
      0xae,
      0x30,
      0x81,
      0xfa,
      0x79,
      0xb3,
      0x7c,
      0x9f,
      0xb4,
      0x95,
      0x84,
      0x50,
      0xc2,
      0x6b,
      0xb0
    ] => Some((
      332,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc5, 0x5b, 0x39, 0x40, 0xee, 0xbd, 0x22, 0x8d, 0x64, 0x01, 0x82, 0x62, 0x39, 0x60, 0x7f, 0x32, 0x80, 0x7e,
            0xa3, 0x53, 0xe5, 0x49, 0xef, 0x47, 0x2c, 0xa5, 0xa9, 0x96, 0xba, 0xcb, 0xb9, 0xae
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
      0xec,
      0x08,
      0x72,
      0x0c,
      0x80,
      0xde,
      0x2e,
      0x1f,
      0x02,
      0xd9,
      0x17,
      0x9c,
      0xd0,
      0x78,
      0x25
    ] => Some((
      333,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x58, 0x31, 0xc2, 0xbe, 0xb8, 0x45, 0xb1, 0x8c, 0x9b, 0x01, 0x43, 0x24, 0x90, 0xba, 0x99, 0xa8, 0x32, 0xa2,
            0x48, 0x3d, 0xf0, 0x01, 0x10, 0xa6, 0x43, 0xa3, 0x35, 0x5e, 0xa2, 0x37, 0x7e, 0xc3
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
      0x64,
      0xc1,
      0x06,
      0xbb,
      0x6b,
      0x0b,
      0x52,
      0xac,
      0x5b,
      0x1c,
      0xb4,
      0xa2,
      0x02,
      0xc0,
      0x59
    ] => Some((
      334,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x59, 0xdd, 0xdb, 0x3f, 0x1c, 0xfa, 0x91, 0x4d, 0x69, 0x06, 0x56, 0xac, 0x29, 0x51, 0xf5, 0xf9, 0xc4, 0x1b,
            0xdc, 0x27, 0x70, 0x8e, 0x66, 0x24, 0xf2, 0xe9, 0x50, 0x65, 0x13, 0x01, 0x00, 0xe7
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
      0xd3,
      0xc2,
      0x99,
      0xc6,
      0x25,
      0x1b,
      0x71,
      0xbd,
      0xae,
      0xfa,
      0xb8,
      0x87,
      0x37,
      0xae,
      0xdd
    ] => Some((
      335,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9b, 0x18, 0xc6, 0x65, 0x80, 0x80, 0x10, 0x0b, 0x31, 0x39, 0x62, 0x3e, 0xee, 0x87, 0xe1, 0x2c, 0x36, 0x55,
            0x3e, 0x46, 0x43, 0x64, 0x14, 0x5d, 0x7f, 0x25, 0xbd, 0x67, 0xc8, 0x09, 0x33, 0x34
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
      0xc6,
      0x04,
      0x90,
      0xb8,
      0xa0,
      0x60,
      0x34,
      0x99,
      0xad,
      0x20,
      0xf9,
      0x5c,
      0x73,
      0x0c,
      0x64,
      0x81
    ] => Some((
      336,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc0, 0x96, 0x7d, 0x38, 0xeb, 0x8b, 0x99, 0x42, 0x27, 0x7c, 0xd1, 0x67, 0x7a, 0xa0, 0xa6, 0x03, 0xba, 0x2e,
            0x2e, 0x0d, 0x67, 0xc8, 0x25, 0xd2, 0xbd, 0x40, 0xb0, 0x84, 0xb6, 0xbd, 0xd1, 0x19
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
      0x49,
      0xd4,
      0x62,
      0x48,
      0xfc,
      0x2e,
      0x17,
      0xe6,
      0xcb,
      0x26,
      0x96,
      0x3c,
      0x43,
      0x7c,
      0x0b
    ] => Some((
      337,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8e, 0x4a, 0xd1, 0xc4, 0xab, 0x5b, 0xbd, 0x04, 0xc3, 0xa7, 0x38, 0x89, 0xa6, 0x55, 0x9f, 0x37, 0xa5, 0x9f,
            0x2f, 0x1f, 0xa4, 0x88, 0x60, 0xec, 0x26, 0x1f, 0xd1, 0x44, 0x38, 0xc8, 0xfd, 0x0b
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
      0x03,
      0xad,
      0x6b,
      0xa8,
      0x9b,
      0x79,
      0x1e,
      0x2b,
      0x83,
      0xa9,
      0xa7,
      0x53,
      0xf9,
      0x72,
      0xe3,
      0x01
    ] => Some((
      338,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1e, 0x9b, 0x88, 0x83, 0x07, 0xe6, 0x0f, 0x1b, 0x07, 0x05, 0xd4, 0x3b, 0xcd, 0x8d, 0x43, 0x56, 0x23, 0xab,
            0xc5, 0xaf, 0xbb, 0x3d, 0xd9, 0xfd, 0xad, 0xaa, 0x6b, 0x69, 0x09, 0xbd, 0xdb, 0xc1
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
      0x4d,
      0xb2,
      0xa0,
      0xb3,
      0x69,
      0xc0,
      0x2e,
      0x40,
      0x18,
      0xf9,
      0x01,
      0x1c,
      0x0d,
      0x73,
      0x96,
      0x82
    ] => Some((
      339,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf2, 0xbb, 0x59, 0x79, 0xb1, 0x6e, 0x1b, 0xe6, 0x63, 0xad, 0xf8, 0x33, 0xe5, 0x08, 0x04, 0x21, 0x58, 0x54,
            0x8a, 0xce, 0x38, 0x3b, 0x05, 0xfd, 0x6c, 0x95, 0x8f, 0x84, 0x41, 0x37, 0x65, 0x80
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
      0x51,
      0xce,
      0x90,
      0x20,
      0x7f,
      0x4c,
      0xdc,
      0x4c,
      0x2b,
      0xd9,
      0x69,
      0x58,
      0xdc,
      0xaa,
      0xed,
      0x5b
    ] => Some((
      340,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x28, 0xb8, 0x51, 0x5f, 0xde, 0x71, 0xee, 0x56, 0xe5, 0xe2, 0xa8, 0x41, 0xf4, 0x93, 0x9f, 0x6e, 0xe1, 0xcc,
            0xa7, 0xc1, 0x08, 0xa1, 0xcc, 0xcb, 0xb4, 0x72, 0xae, 0xb5, 0x87, 0x3e, 0x79, 0x58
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
      0xea,
      0xb8,
      0xbf,
      0xcc,
      0xe2,
      0xb9,
      0x4f,
      0x82,
      0x11,
      0x2c,
      0x8b,
      0xfd,
      0xe9,
      0x78,
      0xeb,
      0x9b
    ] => Some((
      341,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x76, 0x72, 0xb6, 0xd1, 0x8b, 0x6c, 0x8e, 0x5a, 0x43, 0x86, 0x92, 0x7a, 0xe1, 0x1a, 0x4b, 0x41, 0x7d, 0xc4,
            0x47, 0x82, 0x2b, 0x03, 0x66, 0xc2, 0x66, 0x33, 0x53, 0x50, 0x01, 0xb8, 0x1a, 0x3b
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
      0x3a,
      0x55,
      0x40,
      0xd9,
      0x64,
      0xc5,
      0x4d,
      0xc3,
      0x89,
      0x7b,
      0xb4,
      0x95,
      0xd1,
      0x72,
      0x20
    ] => Some((
      342,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8f, 0xed, 0xc3, 0x5c, 0x0a, 0x94, 0xd6, 0x33, 0x20, 0x9d, 0x24, 0xbf, 0x6a, 0xe4, 0x33, 0xe4, 0x30, 0xf4,
            0x4b, 0x4b, 0x15, 0x45, 0xea, 0x8a, 0x5f, 0xee, 0x74, 0x2c, 0xc6, 0xc1, 0xca, 0x68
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
      0x86,
      0x93,
      0x45,
      0x8e,
      0x6e,
      0xf3,
      0x69,
      0x7b,
      0x6a,
      0xf6,
      0xb3,
      0x52,
      0x35,
      0x66,
      0x3d,
      0xe1
    ] => Some((
      343,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x51, 0xf6, 0x77, 0x96, 0x36, 0x5e, 0xe1, 0x59, 0x23, 0x05, 0x17, 0x4a, 0xad, 0xd5, 0xe9, 0x77, 0x7f, 0xd4,
            0x40, 0xb2, 0xf4, 0xb3, 0xc2, 0xe8, 0x3c, 0x4d, 0x27, 0xc7, 0x21, 0x37, 0x51, 0xb5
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
      0x41,
      0x85,
      0x78,
      0xf4,
      0xe2,
      0x39,
      0xe4,
      0x2b,
      0x22,
      0x45,
      0x22,
      0x4a,
      0x88,
      0xf0,
      0x39,
      0x71
    ] => Some((
      344,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7a, 0x00, 0x6e, 0x35, 0x72, 0xc2, 0x13, 0x3e, 0xc9, 0x1d, 0xbc, 0xeb, 0x20, 0x76, 0x56, 0xdc, 0xd8, 0xe6,
            0x45, 0x6e, 0xaa, 0x39, 0x09, 0x57, 0x33, 0x0e, 0xb1, 0x05, 0xfd, 0x6a, 0xc0, 0x6d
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
      0xf6,
      0x62,
      0x58,
      0x3e,
      0xe7,
      0x4a,
      0x7b,
      0xca,
      0x3a,
      0xe6,
      0x86,
      0xce,
      0xb5,
      0x2e,
      0x8e,
      0x6f
    ] => Some((
      345,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1c, 0xfe, 0x01, 0xfc, 0x4f, 0x29, 0x9e, 0x1f, 0x7d, 0x4c, 0x4b, 0x92, 0xb7, 0xc9, 0xb8, 0xf3, 0x4f, 0x9d,
            0x52, 0x2d, 0xd2, 0xfd, 0xff, 0xab, 0x3e, 0xa7, 0x8b, 0x38, 0xa5, 0x4f, 0x4d, 0xd8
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
      0xb7,
      0x90,
      0xfa,
      0x57,
      0xc4,
      0x8f,
      0x15,
      0x03,
      0xb7,
      0xa2,
      0x91,
      0x04,
      0xa9,
      0xd9,
      0xc4,
      0x84
    ] => Some((
      346,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x22, 0x8b, 0xc7, 0xa2, 0xfe, 0xb4, 0x90, 0xc1, 0x84, 0x98, 0x7d, 0xef, 0xbc, 0xf1, 0xc1, 0xcf, 0xfe, 0x45,
            0xc2, 0x60, 0xfc, 0x18, 0xe9, 0x5e, 0x48, 0x09, 0x09, 0x79, 0xf0, 0x1a, 0xae, 0x71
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
      0x00,
      0x03,
      0x18,
      0x2b,
      0x0a,
      0x58,
      0x6e,
      0x7d,
      0x7c,
      0xc8,
      0x41,
      0x67,
      0x52,
      0x8c,
      0x68
    ] => Some((
      347,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xae, 0xe2, 0xe0, 0x6f, 0x2d, 0xc6, 0x19, 0x21, 0x35, 0x4e, 0x42, 0x69, 0x55, 0xc1, 0x06, 0xfa, 0xa4, 0xaa,
            0x12, 0x42, 0xe7, 0x82, 0x18, 0xec, 0xe8, 0x37, 0x55, 0xc2, 0x20, 0x0a, 0xb0, 0xf9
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
      0x40,
      0x6c,
      0x41,
      0x80,
      0x1e,
      0x11,
      0xcb,
      0x0a,
      0x3d,
      0xae,
      0x0e,
      0x36,
      0x4f,
      0x7d,
      0x42,
      0xfe
    ] => Some((
      348,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x81, 0x89, 0xdd, 0xd7, 0xc1, 0x52, 0x70, 0x74, 0x6a, 0x29, 0x4f, 0x08, 0xe7, 0xb2, 0x81, 0x51, 0x7d, 0xe8,
            0x46, 0x4a, 0x68, 0x20, 0x21, 0x2a, 0x2a, 0x25, 0x6a, 0xc3, 0x9a, 0xe7, 0x30, 0x83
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
      0x42,
      0xf5,
      0x8b,
      0xb3,
      0xd1,
      0x7e,
      0xb1,
      0x38,
      0xb3,
      0x38,
      0x61,
      0x8d,
      0x2e,
      0x7e,
      0x91
    ] => Some((
      349,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5a, 0x87, 0xa6, 0xaa, 0x28, 0x90, 0x16, 0xd7, 0x03, 0x81, 0x91, 0xa9, 0xa2, 0xe7, 0xc7, 0xd7, 0x80, 0x6d,
            0x72, 0xd4, 0x27, 0xbb, 0x3a, 0x2b, 0x18, 0xa6, 0xa2, 0x8f, 0x60, 0x63, 0x1d, 0xe5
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
      0x59,
      0xa9,
      0x5d,
      0x9e,
      0x52,
      0x06,
      0x4a,
      0xf6,
      0x15,
      0x1a,
      0x62,
      0x8c,
      0x66,
      0x1d,
      0x1d
    ] => Some((
      350,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xab, 0x12, 0x00, 0xcf, 0x08, 0xb4, 0xb6, 0xa2, 0xf5, 0xb4, 0x20, 0x5b, 0x8f, 0x0c, 0x16, 0xa4, 0x16, 0x57,
            0x53, 0x34, 0x66, 0x3e, 0x16, 0xa3, 0x5b, 0x8a, 0x90, 0x32, 0x76, 0x06, 0x1d, 0xc8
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
      0x8e,
      0x2f,
      0xe0,
      0xf7,
      0x4c,
      0xa5,
      0x5b,
      0x7d,
      0x32,
      0x7f,
      0xbd,
      0xa0,
      0x7c,
      0xad,
      0xf8,
      0x72
    ] => Some((
      351,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x68, 0x7b, 0xec, 0x9e, 0x05, 0x97, 0x1e, 0x46, 0x3b, 0x58, 0xd5, 0x44, 0x16, 0xd6, 0x7f, 0x28, 0x9b, 0x2d,
            0xac, 0x93, 0xc4, 0x7f, 0xee, 0xa0, 0xf7, 0x32, 0x67, 0x40, 0x4a, 0x74, 0xcd, 0x21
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
    320 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::HousingTerritory::dtor_de508c969b(
        receiver as *mut crate::native::client::game::HousingTerritory,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    321 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::HousingTerritory::is_loaded_5dbd412d55(
        receiver as *mut crate::native::client::game::HousingTerritory,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    322 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::HousingTerritory::update_aa99030a6a(
        receiver as *mut crate::native::client::game::HousingTerritory,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    323 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::instance_content::ContentDirector::apply_map_effect_bd76001550(
        receiver as *mut crate::native::client::game::instance_content::ContentDirector,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 3, 16)?) as u16,
        (check(args, 2, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    324 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::instance_content::ContentDirector::get_content_time_max_8ea48129d4(
        receiver as *mut crate::native::client::game::instance_content::ContentDirector,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    325 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::instance_content::ContentDirector::get_current_level_122b3eabcd(
        receiver as *mut crate::native::client::game::instance_content::ContentDirector,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    326 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::instance_content::ContentDirector::get_instance_content_text_1e5691c93e(
        receiver as *mut crate::native::client::game::instance_content::ContentDirector,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    327 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::instance_content::ContentDirector::get_max_level_f3ea41f926(
        receiver as *mut crate::native::client::game::instance_content::ContentDirector,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    328 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::instance_content::ContentDirector::load_instance_content_texts_a2ef85fb97(
        receiver as *mut crate::native::client::game::instance_content::ContentDirector,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    329 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::instance_content::ContentDirector::play_map_effect_timeline_15ebbca9bf(
        receiver as *mut crate::native::client::game::instance_content::ContentDirector,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    330 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::instance_content::ContentDirector::process_common_director_update_a2bfbb7120(
        receiver as *mut crate::native::client::game::instance_content::ContentDirector,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 5, 32)?) as u32,
        (check(args, 3, 5, 32)?) as u32,
        (check(args, 4, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    331 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::instance_content::ContentDirector::process_director_specific_director_update_4742bd4c39(receiver as *mut crate::native::client::game::instance_content::ContentDirector, context, (check(args, 0, 5, 32)?) as u32, (check(args, 1, 11, 8)?) as *mut u32).map(|_| value(VALUE_VOID, 0)).map_err(status)
    }
    332 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::instance_content::DynamicEvent::is_active_90ae3081fa(
        receiver as *mut crate::native::client::game::instance_content::DynamicEvent,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    333 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::instance_content::DynamicEventContainer::get_current_event_47ec08720c(
        receiver as *mut crate::native::client::game::instance_content::DynamicEventContainer,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    334 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::instance_content::DynamicEventContainer::get_instance_2f64c106bb(context)
        .map(|result| value(VALUE_ADDRESS, result as u64))
        .map_err(status)
    }
    335 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::instance_content::InstanceContentCrucibleOfTheUnbroken::use_item_10d3c299c6(
        receiver as *mut crate::native::client::game::instance_content::InstanceContentCrucibleOfTheUnbroken,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    336 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::instance_content::InstanceContentDeepDungeon::use_pomander_c60490b8a0(
        receiver as *mut crate::native::client::game::instance_content::InstanceContentDeepDungeon,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    337 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::instance_content::InstanceContentDeepDungeon::use_stone_e949d46248(
        receiver as *mut crate::native::client::game::instance_content::InstanceContentDeepDungeon,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    338 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::instance_content::InstanceContentDirector::dispatch_content_specific_director_update_03ad6ba89b(receiver as *mut crate::native::client::game::instance_content::InstanceContentDirector, context, (check(args, 0, 5, 32)?) as u32, (check(args, 1, 11, 8)?) as *mut u32).map(|_| value(VALUE_VOID, 0)).map_err(status)
    }
    339 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::instance_content::InstanceContentDirector::process_content_specific_director_update_4db2a0b369(receiver as *mut crate::native::client::game::instance_content::InstanceContentDirector, context, (check(args, 0, 5, 32)?) as u32, (check(args, 1, 5, 32)?) as u32, (check(args, 2, 5, 32)?) as u32, (check(args, 3, 5, 32)?) as u32, (check(args, 4, 5, 32)?) as u32).map(|_| value(VALUE_VOID, 0)).map_err(status)
    }
    340 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::instance_content::PublicContentBozja::get_instance_51ce90207f(context)
        .map(|result| value(VALUE_ADDRESS, result as u64))
        .map_err(status)
    }
    341 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::instance_content::PublicContentBozja::get_state_eab8bfcce2(context)
        .map(|result| value(VALUE_ADDRESS, result as u64))
        .map_err(status)
    }
    342 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::instance_content::PublicContentBozja::use_from_holster_453a5540d9(
        receiver as *mut crate::native::client::game::instance_content::PublicContentBozja,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    343 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::instance_content::PublicContentDirector::dispatch_content_specific_director_update_8693458e6e(receiver as *mut crate::native::client::game::instance_content::PublicContentDirector, context, (check(args, 0, 5, 32)?) as u32, (check(args, 1, 11, 8)?) as *mut u32).map(|_| value(VALUE_VOID, 0)).map_err(status)
    }
    344 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::instance_content::PublicContentDirector::process_content_specific_director_update_418578f4e2(receiver as *mut crate::native::client::game::instance_content::PublicContentDirector, context, (check(args, 0, 5, 32)?) as u32, (check(args, 1, 5, 32)?) as u32, (check(args, 2, 5, 32)?) as u32, (check(args, 3, 5, 32)?) as u32, (check(args, 4, 5, 32)?) as u32).map(|_| value(VALUE_VOID, 0)).map_err(status)
    }
    345 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::instance_content::PublicContentOccultCrescent::change_support_job_f662583ee7(
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    346 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::instance_content::PublicContentOccultCrescent::get_instance_b790fa57c4(context)
        .map(|result| value(VALUE_ADDRESS, result as u64))
        .map_err(status)
    }
    347 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::instance_content::PublicContentOccultCrescent::get_mkd_data_030003182b(context)
        .map(|result| value(VALUE_ADDRESS, result as u64))
        .map_err(status)
    }
    348 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::instance_content::PublicContentOccultCrescent::get_state_406c41801e(context)
        .map(|result| value(VALUE_ADDRESS, result as u64))
        .map_err(status)
    }
    349 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::instance_content::PublicContentOccultCrescent::is_chain_target_3742f58bb3(
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::character::Character
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    350 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryContainer::clear_8459a95d9e(
        receiver as *mut crate::native::client::game::InventoryContainer,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    351 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryContainer::dtor_8e2fe0f74c(
        receiver as *mut crate::native::client::game::InventoryContainer,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
