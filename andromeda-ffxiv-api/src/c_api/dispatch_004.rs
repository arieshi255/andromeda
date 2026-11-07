use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x74,
      0xd2,
      0xd2,
      0x3c,
      0x0d,
      0xe9,
      0xf2,
      0xbf,
      0x75,
      0xd4,
      0x92,
      0x85,
      0x5f,
      0x73,
      0x82,
      0x8e
    ] => Some((
      128,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4b, 0x2c, 0x7d, 0x55, 0xf1, 0xf6, 0x21, 0x1f, 0x78, 0x84, 0x05, 0x0a, 0x38, 0xad, 0x53, 0xb3, 0xd3, 0x25,
            0xe1, 0xa1, 0x77, 0xd5, 0xbe, 0x48, 0xfe, 0xbe, 0xa4, 0xf4, 0x79, 0x35, 0xbe, 0xb9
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
      0x94,
      0xc2,
      0xa7,
      0x84,
      0x8d,
      0x1f,
      0x0f,
      0x44,
      0xce,
      0x58,
      0xcc,
      0x9d,
      0x08,
      0xbc,
      0x19,
      0x6f
    ] => Some((
      129,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb8, 0x42, 0x23, 0x97, 0x30, 0x2f, 0x59, 0x09, 0x33, 0xba, 0x28, 0xb5, 0xab, 0x4d, 0x2e, 0x6c, 0x08, 0x51,
            0x77, 0x9b, 0x89, 0xd6, 0x50, 0xde, 0x95, 0x85, 0x6d, 0x9b, 0x3e, 0x2e, 0x3d, 0xfc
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
      0x22,
      0x2e,
      0x05,
      0xb3,
      0x6e,
      0x67,
      0xf5,
      0x22,
      0xae,
      0xc3,
      0xd8,
      0x44,
      0xee,
      0xb8,
      0x17,
      0xcd
    ] => Some((
      130,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe0, 0x48, 0x16, 0xc5, 0x62, 0xfb, 0xd6, 0xd8, 0x5d, 0x37, 0xee, 0x1b, 0xf2, 0xea, 0xa8, 0x3c, 0x32, 0xc1,
            0xe8, 0x8a, 0x75, 0xd9, 0x9f, 0x1c, 0xe0, 0xad, 0xd3, 0x00, 0x8b, 0x3f, 0x77, 0xc2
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
      0x28,
      0x86,
      0x66,
      0x41,
      0x2f,
      0xda,
      0x3c,
      0x5f,
      0x4e,
      0xfc,
      0x8f,
      0x9f,
      0xe1,
      0xbd,
      0x75,
      0x20
    ] => Some((
      131,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x72, 0x26, 0x88, 0x80, 0x1c, 0x57, 0x4f, 0x4b, 0xda, 0x53, 0x46, 0x18, 0xd6, 0x37, 0x23, 0xd2, 0xe2, 0xb9,
            0x0a, 0xec, 0x63, 0x89, 0x07, 0x83, 0xbc, 0x08, 0x7f, 0x0e, 0x55, 0x47, 0xcd, 0xc9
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
      0x5a,
      0x73,
      0xe2,
      0x8f,
      0x4a,
      0x90,
      0x82,
      0xb9,
      0x97,
      0x8e,
      0xb3,
      0x04,
      0xd9,
      0xbe,
      0x33,
      0xa7
    ] => Some((
      132,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3f, 0x10, 0xeb, 0x33, 0x63, 0xbb, 0x76, 0xa3, 0xac, 0x08, 0x96, 0xc0, 0x19, 0xc6, 0x49, 0xd1, 0x19, 0x6e,
            0x62, 0x78, 0x43, 0x01, 0x98, 0x75, 0x3c, 0x98, 0xa8, 0x6e, 0xd8, 0x73, 0xd3, 0x42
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
      0xfa,
      0xb7,
      0x99,
      0xdf,
      0x3b,
      0x12,
      0x2c,
      0x34,
      0x87,
      0xd6,
      0x6f,
      0x28,
      0xd7,
      0x8c,
      0xe7,
      0x7b
    ] => Some((
      133,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x14, 0x60, 0x84, 0xa6, 0x37, 0xe3, 0x1c, 0xf0, 0x5e, 0x2d, 0x23, 0xe8, 0x3b, 0xff, 0x32, 0x1d, 0x3a, 0x98,
            0x05, 0xa2, 0x22, 0x38, 0xbd, 0xcf, 0xbc, 0x29, 0x86, 0x48, 0x06, 0xcd, 0xb9, 0x9b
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
      0x05,
      0xf1,
      0x49,
      0x4e,
      0x86,
      0xc9,
      0x2a,
      0xe1,
      0x98,
      0x4b,
      0xee,
      0xdc,
      0x93,
      0xd6,
      0xc5,
      0x26
    ] => Some((
      134,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x47, 0x7a, 0x2f, 0x9c, 0x20, 0x5a, 0xc0, 0xb7, 0x1c, 0x73, 0x3b, 0xd1, 0xc4, 0x45, 0xa9, 0x56, 0xd1, 0x76,
            0xd9, 0x9b, 0x5d, 0xfe, 0x4e, 0x43, 0x94, 0x3b, 0xea, 0x3b, 0x42, 0xd0, 0x4e, 0xdf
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
      0x86,
      0x2a,
      0xd9,
      0x2b,
      0xc4,
      0xb6,
      0x39,
      0x15,
      0xc1,
      0x55,
      0xcc,
      0x28,
      0xae,
      0x39,
      0x30,
      0xd3
    ] => Some((
      135,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbe, 0x6f, 0xc7, 0x37, 0x63, 0x7a, 0xdc, 0x26, 0x20, 0xa9, 0x1f, 0x4d, 0xd2, 0x55, 0xb2, 0xa3, 0x34, 0xf2,
            0x0b, 0xf0, 0x0b, 0x8a, 0xe1, 0x22, 0xd2, 0x2a, 0x29, 0x0a, 0xa1, 0x7c, 0x07, 0xbc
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
      0x41,
      0x5c,
      0xae,
      0x62,
      0x7f,
      0xea,
      0x4e,
      0x1b,
      0x69,
      0x44,
      0x53,
      0x22,
      0x90,
      0x41,
      0xfd,
      0xd3
    ] => Some((
      136,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x49, 0x42, 0xe0, 0x41, 0x8e, 0x2d, 0x35, 0x43, 0xbf, 0x0e, 0xf3, 0x3d, 0xac, 0x32, 0x28, 0x27, 0xe8, 0x32,
            0xc7, 0xbf, 0xde, 0xa0, 0x4c, 0x8c, 0x63, 0x0c, 0x90, 0x74, 0xf7, 0xb9, 0x66, 0xe8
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
      0xe8,
      0x03,
      0x67,
      0x8a,
      0xc1,
      0xa5,
      0x5a,
      0x44,
      0x69,
      0xb1,
      0x27,
      0x7d,
      0xdd,
      0x9f,
      0xcf,
      0x2a
    ] => Some((
      137,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4f, 0xbc, 0x5b, 0x10, 0x5e, 0x56, 0x4a, 0x3f, 0xc4, 0x0f, 0xe7, 0xe7, 0xf6, 0xce, 0xd0, 0xa2, 0xae, 0x83,
            0x6c, 0x6e, 0xd8, 0x08, 0xac, 0x2c, 0xed, 0x5a, 0xc5, 0x7a, 0xb3, 0x7f, 0xb7, 0x98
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
      0xba,
      0xe0,
      0x27,
      0xc3,
      0x5d,
      0x34,
      0xca,
      0x05,
      0x1d,
      0xd4,
      0x8d,
      0x4f,
      0xb4,
      0x5f,
      0xb2,
      0x61
    ] => Some((
      138,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x39, 0x28, 0xef, 0x78, 0x16, 0xae, 0xc7, 0x6c, 0xcd, 0xa1, 0x1b, 0xb2, 0x90, 0x92, 0x49, 0x0e, 0x06, 0x24,
            0x00, 0x06, 0x43, 0xcb, 0xc5, 0x2c, 0xba, 0x82, 0xdc, 0x79, 0x07, 0xdb, 0xc3, 0xf7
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
      0x69,
      0x04,
      0x20,
      0x41,
      0x76,
      0x76,
      0xed,
      0xf2,
      0x6a,
      0x94,
      0xf6,
      0x7d,
      0x67,
      0xde,
      0x92,
      0x95
    ] => Some((
      139,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x67, 0xbc, 0xfb, 0x2f, 0xcd, 0xf2, 0x5f, 0x56, 0x16, 0x50, 0x24, 0xa7, 0x00, 0xef, 0xd5, 0x4a, 0x10, 0x04,
            0x78, 0x01, 0xf5, 0xfe, 0xab, 0x70, 0xd6, 0x97, 0x55, 0x55, 0x54, 0x66, 0xd3, 0x05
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
      0x10,
      0x25,
      0x22,
      0x9f,
      0x0d,
      0x80,
      0xa0,
      0xde,
      0xcc,
      0xf5,
      0xbf,
      0x92,
      0xab,
      0x83,
      0xef,
      0x7b
    ] => Some((
      140,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6f, 0x79, 0x6d, 0x64, 0x1a, 0xe5, 0x5d, 0x5a, 0x5e, 0x9a, 0xaf, 0xd6, 0x10, 0x8c, 0x5f, 0xaa, 0x1b, 0x85,
            0x4d, 0xc6, 0xe8, 0x20, 0xe7, 0x88, 0x7b, 0x4e, 0xe4, 0xa3, 0xc6, 0x74, 0x61, 0x13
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
      0xac,
      0xae,
      0x3b,
      0x65,
      0x5e,
      0x04,
      0x2e,
      0x07,
      0x59,
      0x4f,
      0xc3,
      0x6b,
      0x48,
      0xcd,
      0x4c,
      0x1c
    ] => Some((
      141,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe6, 0x94, 0xe4, 0x72, 0xaa, 0xd8, 0x33, 0x85, 0xdc, 0x5f, 0x01, 0x94, 0x6b, 0x96, 0x9c, 0x62, 0xf1, 0xb7,
            0xd6, 0xa7, 0xf9, 0x87, 0x40, 0x6d, 0x08, 0xb1, 0xcd, 0x99, 0xee, 0x81, 0x61, 0xc7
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
      0x09,
      0x05,
      0x49,
      0x05,
      0x37,
      0x0a,
      0xa1,
      0x30,
      0x75,
      0xcc,
      0x0a,
      0x13,
      0x0f,
      0x9f,
      0xa2,
      0xe7
    ] => Some((
      142,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa6, 0xff, 0x8c, 0x20, 0xe3, 0xe5, 0x8b, 0xcc, 0x03, 0x86, 0x9c, 0xa2, 0xb3, 0xf2, 0xec, 0xcb, 0xf6, 0x0e,
            0x8e, 0xc0, 0x9e, 0xac, 0xd8, 0xec, 0xc1, 0x4a, 0x95, 0x0a, 0x74, 0x10, 0xad, 0x27
          ]
        },
        argument_count: 4,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x85,
      0x31,
      0x5d,
      0xb8,
      0x0e,
      0x10,
      0xe7,
      0x4e,
      0x30,
      0x49,
      0xe5,
      0x55,
      0xd4,
      0xf2,
      0xd8,
      0x79
    ] => Some((
      143,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb1, 0x17, 0xa5, 0x46, 0x93, 0xee, 0x91, 0xee, 0x27, 0xd2, 0xc1, 0xde, 0xa0, 0xc9, 0xa2, 0x94, 0x69, 0x4c,
            0x45, 0x09, 0xd9, 0xb0, 0xe9, 0x9e, 0x52, 0x59, 0x0e, 0xb8, 0xdb, 0x55, 0x82, 0x5c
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
      0x92,
      0xee,
      0x26,
      0x71,
      0x9f,
      0x50,
      0x58,
      0xe3,
      0x0d,
      0x68,
      0xd4,
      0x1f,
      0xf7,
      0xa3,
      0xbc,
      0xd0
    ] => Some((
      144,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd5, 0xfd, 0x42, 0xdb, 0x1f, 0xf2, 0x8f, 0x7a, 0xb2, 0x55, 0x2b, 0x1e, 0x62, 0x80, 0xb8, 0x84, 0xe5, 0x7c,
            0xdb, 0x41, 0x3c, 0xbf, 0xd4, 0x3f, 0xf8, 0x94, 0x75, 0xa8, 0x82, 0xca, 0xb8, 0x2b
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
      0x6b,
      0xf4,
      0xc4,
      0x6f,
      0xef,
      0x02,
      0xa8,
      0x84,
      0xe3,
      0x8c,
      0x58,
      0x0f,
      0x82,
      0x00,
      0x76,
      0x80
    ] => Some((
      145,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2b, 0xc7, 0x64, 0x08, 0xff, 0xec, 0x2f, 0xfe, 0xbe, 0xdc, 0x17, 0x89, 0x1c, 0x25, 0x6c, 0xad, 0x5d, 0x87,
            0x11, 0xac, 0xf7, 0x50, 0x8b, 0xc2, 0x94, 0x6f, 0xdc, 0xe6, 0x27, 0xaa, 0x71, 0x4c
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
      0xa8,
      0xb8,
      0x98,
      0x12,
      0x06,
      0x84,
      0x0e,
      0x41,
      0x1f,
      0x30,
      0x61,
      0xf1,
      0x02,
      0x4c,
      0xa4,
      0x7d
    ] => Some((
      146,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x50, 0x23, 0x99, 0xd8, 0x7d, 0x06, 0x5d, 0x6a, 0x5a, 0x61, 0xf7, 0x10, 0x9a, 0xa4, 0xc0, 0x8b, 0x53, 0xc3,
            0x22, 0x9b, 0xfb, 0x77, 0x92, 0x4a, 0x25, 0x48, 0x59, 0x5a, 0xa5, 0x9a, 0xdd, 0xd6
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
      0xcc,
      0xa4,
      0x0b,
      0x64,
      0x61,
      0xb9,
      0x3b,
      0xa2,
      0x40,
      0x22,
      0xfd,
      0x60,
      0xba,
      0x74,
      0xf7,
      0x73
    ] => Some((
      147,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdb, 0xd4, 0x80, 0x5d, 0x99, 0xe8, 0x3d, 0x05, 0x1a, 0xd4, 0x06, 0xa8, 0x14, 0x28, 0x88, 0xa9, 0x45, 0x66,
            0xe2, 0xe0, 0x80, 0x61, 0x51, 0xf5, 0x5f, 0x75, 0xf3, 0xc9, 0x79, 0x7d, 0x68, 0xff
          ]
        },
        argument_count: 2,
        result_kind: 7,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x7b,
      0xf3,
      0x19,
      0x02,
      0x2b,
      0x9f,
      0xda,
      0xb1,
      0xc4,
      0x5f,
      0xe9,
      0xf5,
      0x97,
      0xf1,
      0xd9,
      0x73
    ] => Some((
      148,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x00, 0x64, 0x58, 0x9c, 0x28, 0xb7, 0x59, 0xed, 0x7b, 0xe9, 0x9c, 0x73, 0xed, 0x32, 0x4d, 0x54, 0x79, 0x59,
            0xf5, 0xfa, 0x07, 0xa0, 0x92, 0x0c, 0x17, 0x0e, 0xe8, 0x4e, 0x53, 0xbd, 0x97, 0x84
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
      0xbb,
      0x3f,
      0xfb,
      0x18,
      0x11,
      0x7a,
      0x52,
      0x3a,
      0x81,
      0xcc,
      0x63,
      0xd9,
      0x79,
      0xad,
      0x72,
      0x58
    ] => Some((
      149,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x58, 0x16, 0x9c, 0x3d, 0x7d, 0xed, 0x8a, 0x8e, 0xe3, 0xc9, 0x05, 0x1c, 0xd7, 0xe1, 0x19, 0x50, 0xf7, 0x8d,
            0x08, 0xf7, 0x12, 0xd1, 0x05, 0x57, 0xc3, 0xc0, 0x1e, 0xda, 0x36, 0xa5, 0x46, 0x1e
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
      0xd4,
      0xc4,
      0x7e,
      0xc1,
      0x53,
      0xfa,
      0x4b,
      0xc7,
      0xc1,
      0xe3,
      0xf4,
      0x2d,
      0x83,
      0x29,
      0xc4,
      0x7f
    ] => Some((
      150,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xff, 0xe8, 0x17, 0xc4, 0xfb, 0xff, 0x08, 0x86, 0x44, 0xd0, 0x3c, 0x66, 0xed, 0x59, 0x63, 0x77, 0x57, 0x0d,
            0xfd, 0x0d, 0xba, 0x5a, 0xd5, 0x92, 0x8f, 0xa3, 0x49, 0x89, 0xa2, 0xad, 0x36, 0x37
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
      0x5a,
      0xba,
      0x1b,
      0x5a,
      0x35,
      0x9f,
      0xa3,
      0x87,
      0xba,
      0xd8,
      0x62,
      0x60,
      0x1d,
      0x06,
      0xcc,
      0xb5
    ] => Some((
      151,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3d, 0xdf, 0xa4, 0xae, 0x83, 0xb3, 0x27, 0x0d, 0xf6, 0x43, 0x11, 0x06, 0x11, 0x0f, 0x4d, 0xab, 0x8c, 0xf7,
            0xcd, 0xc7, 0xea, 0x88, 0x01, 0x51, 0x72, 0x13, 0xd8, 0xca, 0xa6, 0x84, 0x85, 0x67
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
      0x58,
      0x5f,
      0xd9,
      0x61,
      0x35,
      0x60,
      0xfb,
      0x04,
      0x4d,
      0x0f,
      0xb7,
      0x36,
      0xe5,
      0x4d,
      0x40,
      0x60
    ] => Some((
      152,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc7, 0x60, 0x4e, 0x8c, 0x65, 0xa3, 0xa6, 0xf0, 0x45, 0x43, 0x50, 0x32, 0xc2, 0x47, 0xca, 0xf2, 0x30, 0x93,
            0xfd, 0xc4, 0xc6, 0xab, 0x59, 0x61, 0x94, 0x0b, 0xc2, 0x75, 0x06, 0xda, 0xad, 0x57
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
      0x39,
      0xd7,
      0xc6,
      0x5c,
      0xa8,
      0x75,
      0x0f,
      0x0d,
      0xe9,
      0x0f,
      0xe2,
      0x9b,
      0xcc,
      0x48,
      0xa8,
      0xdc
    ] => Some((
      153,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2c, 0x9c, 0x87, 0x30, 0x6a, 0x7d, 0x90, 0x8b, 0x57, 0xbd, 0x73, 0x57, 0xcb, 0x3e, 0x79, 0x70, 0x51, 0x5b,
            0xe7, 0x71, 0xa6, 0x50, 0xfd, 0xa1, 0x95, 0x73, 0xe3, 0x51, 0x9d, 0x9a, 0x78, 0x64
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
      0x45,
      0xa1,
      0xdf,
      0xb4,
      0x47,
      0xdd,
      0x1d,
      0x85,
      0x37,
      0xda,
      0xb7,
      0xc2,
      0x1f,
      0xbf,
      0x95,
      0x0b
    ] => Some((
      154,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd5, 0xb0, 0x3f, 0xbb, 0x58, 0x93, 0x24, 0xf9, 0x5b, 0xa4, 0x5c, 0x3b, 0xe7, 0x05, 0x0c, 0x9c, 0x8d, 0xc0,
            0xe1, 0xef, 0x65, 0xac, 0xfa, 0xed, 0x84, 0xdc, 0xde, 0x9e, 0xfd, 0x65, 0x8a, 0x01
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
      0xe0,
      0xc6,
      0x22,
      0xec,
      0x0f,
      0x59,
      0xfc,
      0xb3,
      0xe7,
      0x3a,
      0x44,
      0x7a,
      0x1a,
      0x9e,
      0x12,
      0x71
    ] => Some((
      155,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x26, 0x7e, 0x36, 0x87, 0x17, 0x80, 0x14, 0x89, 0x2e, 0xc0, 0xb2, 0xb3, 0x0e, 0x28, 0x37, 0x70, 0xcb, 0x1b,
            0x9f, 0x1e, 0x89, 0xf8, 0x37, 0x34, 0x6e, 0xcf, 0xee, 0xd1, 0x76, 0x39, 0x21, 0x2a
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
      0xa2,
      0x72,
      0xc7,
      0xe6,
      0xbe,
      0x8c,
      0x5e,
      0x62,
      0x7c,
      0x8f,
      0x31,
      0x47,
      0xda,
      0x57,
      0xfc,
      0x82
    ] => Some((
      156,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x97, 0x19, 0xf6, 0xe8, 0xfa, 0x3e, 0x87, 0x1f, 0xdf, 0xa9, 0xe9, 0xd8, 0xab, 0x2c, 0x2e, 0xcb, 0x6b, 0x8d,
            0xd2, 0xea, 0x29, 0xb0, 0x22, 0xfc, 0x7a, 0x18, 0x14, 0x44, 0xb8, 0xec, 0x62, 0x52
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
      0xd1,
      0x45,
      0x5b,
      0x19,
      0x69,
      0x1a,
      0x32,
      0x76,
      0x07,
      0x13,
      0xf7,
      0x88,
      0x8d,
      0xc2,
      0x9c,
      0x00
    ] => Some((
      157,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x23, 0x7a, 0x64, 0x91, 0xce, 0x54, 0x83, 0x05, 0x1b, 0x07, 0x9f, 0xa6, 0x42, 0xc1, 0x53, 0x15, 0x4b, 0x69,
            0x1c, 0x65, 0x13, 0x94, 0x19, 0x43, 0xd9, 0xaa, 0xd9, 0xa8, 0x6c, 0x84, 0xd3, 0xac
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
      0x70,
      0xce,
      0x30,
      0xb4,
      0xa4,
      0xee,
      0x85,
      0xb2,
      0xc4,
      0xff,
      0x83,
      0x93,
      0x8f,
      0xc3,
      0x10,
      0xb7
    ] => Some((
      158,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6c, 0xff, 0xea, 0xd9, 0x74, 0x61, 0x86, 0x83, 0xd9, 0x25, 0xa5, 0x33, 0x17, 0x27, 0x53, 0xcb, 0x46, 0xf1,
            0x19, 0x3f, 0x36, 0xb2, 0xc6, 0x91, 0x79, 0x12, 0x6c, 0xc2, 0x8f, 0x15, 0xd3, 0x70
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
      0x8c,
      0x14,
      0xd8,
      0x0b,
      0xc4,
      0xad,
      0xd5,
      0x52,
      0xee,
      0xd8,
      0x56,
      0x73,
      0xa0,
      0x43,
      0x2c,
      0x2d
    ] => Some((
      159,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc4, 0x5c, 0xa9, 0x70, 0x9f, 0x07, 0x6e, 0x3f, 0x94, 0xe1, 0x11, 0xf2, 0xfe, 0xed, 0xc6, 0xd4, 0xe5, 0xb6,
            0x71, 0xe3, 0x8a, 0x17, 0x42, 0xde, 0x74, 0xd1, 0x93, 0x3d, 0x3c, 0xb7, 0xc8, 0xa7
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
    128 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::EmoteController::is_in_emote_loop_74d2d23c0d(
        receiver as *mut crate::native::client::game::control::EmoteController,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    129 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::EmoteController::play_emote_94c2a7848d(
        receiver as *mut crate::native::client::game::control::EmoteController,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?)
          as *mut crate::native::client::game::control::emote_controller_members::PlayEmoteOption
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    130 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::EmoteController::try_get_emote_details_222e05b36e(
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::game::control::emote_controller_members::EmoteDetails
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    131 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::EmoteManager::can_execute_emote_288666412f(
        receiver as *mut crate::native::client::game::control::EmoteManager,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    132 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::EmoteManager::execute_emote_5a73e28f4a(
        receiver as *mut crate::native::client::game::control::EmoteManager,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 11, 8)?)
          as *mut crate::native::client::game::control::emote_controller_members::PlayEmoteOption
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    133 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::control::EmoteManager::instance_fab799df3b(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    134 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::control::InputManager::get_mouse_button_hold_state_05f1494e86(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    135 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::control::InputManager::instance_862ad92bc4(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    136 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::InputManager::is_auto_running_415cae627f(context)
        .map(|result| result as u64)
        .map_err(status)
        .and_then(bool_result)
    }
    137 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::move_control::MoveController::is_diving_e803678ac1(
        receiver as *mut crate::native::client::game::control::move_control::MoveController,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    138 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::move_control::MoveController::is_flying_bae027c35d(
        receiver as *mut crate::native::client::game::control::move_control::MoveController,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    139 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::SpectatorSystem::focus_on_object_6904204176(
        receiver as *mut crate::native::client::game::control::SpectatorSystem,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    140 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::SpectatorSystem::focus_on_spot_1025229f0d(
        receiver as *mut crate::native::client::game::control::SpectatorSystem,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    141 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::TargetSystem::get_hard_target_acae3b655e(
        receiver as *mut crate::native::client::game::control::TargetSystem,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    142 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::TargetSystem::get_mouse_over_object_0905490537(
        receiver as *mut crate::native::client::game::control::TargetSystem,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 11, 8)?) as *mut crate::native::client::game::control::GameObjectArray,
        (check(args, 3, 11, 8)?) as *mut crate::native::client::game::Camera
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    143 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::TargetSystem::get_soft_target_85315db80e(
        receiver as *mut crate::native::client::game::control::TargetSystem,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    144 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::TargetSystem::get_target_object_92ee26719f(
        receiver as *mut crate::native::client::game::control::TargetSystem,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    145 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::TargetSystem::handle_targeting_keybinds_6bf4c46fef(
        receiver as *mut crate::native::client::game::control::TargetSystem,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    146 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::control::TargetSystem::instance_a8b8981206(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    147 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::TargetSystem::interact_with_object_cca40b6461(
        receiver as *mut crate::native::client::game::control::TargetSystem,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::object::GameObject,
        (check_bool(args, 1)?) as u8
      )
      .map(|result| value(7, result as u64))
      .map_err(status)
    }
    148 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::TargetSystem::is_object_in_view_range_7bf319022b(
        receiver as *mut crate::native::client::game::control::TargetSystem,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::object::GameObject
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    149 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::TargetSystem::is_object_on_screen_bb3ffb1811(
        receiver as *mut crate::native::client::game::control::TargetSystem,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::object::GameObject
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    150 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::TargetSystem::open_object_interaction_d4c47ec153(
        receiver as *mut crate::native::client::game::control::TargetSystem,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::object::GameObject
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    151 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::TargetSystem::set_hard_target_5aba1b5a35(
        receiver as *mut crate::native::client::game::control::TargetSystem,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::object::GameObject,
        (check_bool(args, 1)?) as u8,
        (check_bool(args, 2)?) as u8,
        (check(args, 3, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    152 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::control::TargetSystem::set_soft_target_585fd96135(
        receiver as *mut crate::native::client::game::control::TargetSystem,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::object::GameObject
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    153 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::CurrencyManager::get_item_count_39d7c65ca8(
        receiver as *mut crate::native::client::game::CurrencyManager,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    154 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::CurrencyManager::get_item_count_remaining_45a1dfb447(
        receiver as *mut crate::native::client::game::CurrencyManager,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    155 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::CurrencyManager::get_item_id_by_special_id_e0c622ec0f(
        receiver as *mut crate::native::client::game::CurrencyManager,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    156 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::CurrencyManager::get_item_max_count_a272c7e6be(
        receiver as *mut crate::native::client::game::CurrencyManager,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    157 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::CurrencyManager::has_item_d1455b1969(
        receiver as *mut crate::native::client::game::CurrencyManager,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    158 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::CurrencyManager::instance_70ce30b4a4(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    159 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::CurrencyManager::is_item_limited_8c14d80bc4(
        receiver as *mut crate::native::client::game::CurrencyManager,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
