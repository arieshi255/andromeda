use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x33,
      0x0f,
      0xaa,
      0xdb,
      0xd8,
      0x4e,
      0x17,
      0xb5,
      0x30,
      0xb4,
      0x9b,
      0x0b,
      0x71,
      0x5f,
      0xdf,
      0xe3
    ] => Some((
      288,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc3, 0x39, 0xee, 0x22, 0xe8, 0x1c, 0xa7, 0x70, 0x3b, 0x07, 0x13, 0x66, 0x9e, 0x94, 0x19, 0x4c, 0x89, 0x5c,
            0x49, 0xde, 0x63, 0x33, 0x79, 0xc8, 0xf2, 0x5a, 0xf9, 0x60, 0x36, 0xbc, 0x6f, 0x3d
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
      0xe8,
      0x2d,
      0xbf,
      0x6f,
      0xc9,
      0xb6,
      0x29,
      0xc6,
      0xfc,
      0x40,
      0x15,
      0x6f,
      0xca,
      0x09,
      0x30,
      0x1a
    ] => Some((
      289,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4b, 0x83, 0x5f, 0xf6, 0xdc, 0x33, 0x6d, 0xb0, 0xb7, 0x1a, 0x3f, 0x81, 0xb9, 0xd9, 0x5f, 0xd5, 0xde, 0x74,
            0xa6, 0x0f, 0x52, 0x21, 0x0e, 0xa3, 0x40, 0x76, 0xe6, 0x6a, 0x1f, 0xb9, 0x7d, 0x21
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
      0x50,
      0xdc,
      0x4c,
      0xd9,
      0x1e,
      0xbb,
      0xb2,
      0x82,
      0x17,
      0x4a,
      0x87,
      0x1f,
      0x59,
      0x77,
      0x91,
      0xaa
    ] => Some((
      290,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x44, 0x4b, 0xdd, 0x40, 0x8a, 0xf5, 0xf2, 0xe8, 0x5d, 0x71, 0xfa, 0xd7, 0xeb, 0xac, 0xbd, 0x40, 0xf3, 0x8f,
            0x1e, 0xc1, 0xdc, 0x9b, 0x87, 0xac, 0x3b, 0xdf, 0x85, 0x3e, 0xb3, 0x4a, 0x3b, 0x59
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
      0x7f,
      0xc6,
      0x6f,
      0x40,
      0x7d,
      0x96,
      0x07,
      0xea,
      0x43,
      0x09,
      0x5f,
      0x68,
      0xb8,
      0x18,
      0x2e,
      0x08
    ] => Some((
      291,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3f, 0x7d, 0x17, 0xe3, 0x2c, 0x34, 0xcc, 0x89, 0x7a, 0x74, 0x0e, 0x6d, 0x57, 0x4e, 0x43, 0x71, 0xa2, 0xd8,
            0xd0, 0x30, 0x9c, 0xc7, 0xfa, 0x93, 0x98, 0x99, 0x61, 0x30, 0x6b, 0xec, 0xd1, 0x32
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
      0xd5,
      0x36,
      0x08,
      0x75,
      0xab,
      0x5c,
      0x73,
      0xba,
      0x7a,
      0x64,
      0x4e,
      0xc8,
      0xeb,
      0x75,
      0x08,
      0x6d
    ] => Some((
      292,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0b, 0x34, 0x9e, 0x78, 0x4a, 0x2f, 0x0f, 0xd6, 0x9f, 0x50, 0x6a, 0x46, 0x87, 0x56, 0xa2, 0xc3, 0x9e, 0xd8,
            0x01, 0xc8, 0x63, 0xab, 0x5f, 0xd6, 0xe3, 0x3e, 0x1c, 0x9b, 0xe2, 0xe5, 0x65, 0x70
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
      0x2a,
      0xda,
      0x00,
      0xa4,
      0x44,
      0x4c,
      0x37,
      0x07,
      0xe8,
      0x82,
      0x4a,
      0x32,
      0x34,
      0xef,
      0x3c,
      0x3d
    ] => Some((
      293,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1a, 0x04, 0x28, 0xb7, 0xb5, 0x51, 0x2e, 0xae, 0x3e, 0x28, 0xff, 0x1d, 0x85, 0x16, 0x1c, 0x51, 0xb3, 0x41,
            0xfe, 0x3c, 0xff, 0xd3, 0xf9, 0x3b, 0x63, 0xbd, 0x9d, 0xe5, 0x5e, 0xca, 0x49, 0xd1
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
      0x80,
      0xa1,
      0xa8,
      0x5d,
      0x3f,
      0x15,
      0x71,
      0x1c,
      0x56,
      0x26,
      0x34,
      0xda,
      0xb7,
      0x92,
      0x36,
      0xf8
    ] => Some((
      294,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x14, 0xa8, 0x9b, 0xf3, 0xb9, 0x1c, 0x48, 0x0a, 0x2d, 0x84, 0xd6, 0x28, 0x50, 0x10, 0x9c, 0x84, 0x06, 0xac,
            0x85, 0x09, 0x0a, 0xb1, 0x66, 0xf6, 0xac, 0xa1, 0x91, 0x1d, 0x96, 0x12, 0x03, 0xdb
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
      0x66,
      0xe5,
      0x88,
      0x3a,
      0x48,
      0xad,
      0xfc,
      0x36,
      0xb7,
      0xb4,
      0x5c,
      0x86,
      0xec,
      0x78,
      0xf3,
      0xe5
    ] => Some((
      295,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8a, 0x33, 0xb3, 0x2a, 0x11, 0x8f, 0xeb, 0xd8, 0xee, 0xc3, 0xa5, 0xba, 0x58, 0x43, 0x65, 0xbb, 0xf0, 0xa9,
            0x23, 0x81, 0x62, 0x4f, 0xe4, 0x40, 0x6d, 0xbc, 0x34, 0x2a, 0x80, 0xc8, 0x0c, 0x40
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
      0x34,
      0xc0,
      0x92,
      0x36,
      0x6b,
      0x4d,
      0x61,
      0x39,
      0x8b,
      0xfc,
      0x64,
      0xbf,
      0xcc,
      0xf5,
      0x71,
      0xae
    ] => Some((
      296,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x06, 0x98, 0x03, 0xb7, 0x8f, 0x8d, 0xf9, 0xff, 0x4d, 0x52, 0x1c, 0x02, 0xcd, 0xd4, 0x14, 0x0a, 0xaf, 0x03,
            0xd4, 0x3b, 0xa4, 0xab, 0xd6, 0x56, 0x14, 0x17, 0xc8, 0xa2, 0x89, 0xd0, 0xec, 0x96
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
      0xf3,
      0x43,
      0x29,
      0xbc,
      0xd7,
      0xa6,
      0x8a,
      0x00,
      0xc2,
      0x2f,
      0x0d,
      0xb1,
      0xb6,
      0xf6,
      0x23,
      0xf3
    ] => Some((
      297,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa7, 0x48, 0x7b, 0x85, 0xc8, 0xd8, 0x9b, 0xf2, 0x64, 0xe4, 0xb7, 0xe8, 0x2b, 0x82, 0xf7, 0x3c, 0xe0, 0xe5,
            0x6f, 0x64, 0xfe, 0x50, 0xfc, 0xe7, 0xda, 0xea, 0x2b, 0x65, 0x73, 0xcd, 0x16, 0x62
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
      0x97,
      0x1f,
      0x8c,
      0x4e,
      0x92,
      0x14,
      0xcb,
      0x28,
      0x32,
      0x20,
      0x2e,
      0x49,
      0xe6,
      0x4d,
      0xa0,
      0xde
    ] => Some((
      298,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5a, 0xb4, 0x3b, 0x94, 0xaf, 0x8c, 0x96, 0xdb, 0x8a, 0xef, 0x46, 0x94, 0xe3, 0x8e, 0x67, 0x2f, 0x9e, 0x3c,
            0x4a, 0xb0, 0x67, 0x01, 0x8f, 0x63, 0x7d, 0xb9, 0xb2, 0xbf, 0x22, 0x63, 0x9f, 0x7a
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
      0x4c,
      0xf1,
      0xfd,
      0xff,
      0x9f,
      0x36,
      0x9e,
      0x48,
      0x7c,
      0xf7,
      0x26,
      0x2e,
      0x46,
      0xba,
      0x0d,
      0xac
    ] => Some((
      299,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x21, 0x8f, 0x1b, 0x9f, 0xc8, 0xaa, 0xbe, 0xee, 0x38, 0xf5, 0x8b, 0x1c, 0xd3, 0xb7, 0x59, 0x5b, 0x86, 0xb7,
            0x1b, 0x13, 0xa8, 0x53, 0xcf, 0x34, 0x90, 0x9c, 0xc2, 0xef, 0xfa, 0xa4, 0x82, 0xa3
          ]
        },
        argument_count: 5,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xb7,
      0x34,
      0x64,
      0x92,
      0x0d,
      0xdc,
      0x2e,
      0x84,
      0xdb,
      0x7b,
      0x68,
      0x96,
      0x8d,
      0xbb,
      0x42,
      0xb5
    ] => Some((
      300,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf1, 0x11, 0xc7, 0xaa, 0xac, 0x38, 0xb8, 0x87, 0xb1, 0x17, 0x2b, 0x14, 0x7b, 0x01, 0xe4, 0x74, 0xfc, 0xba,
            0x76, 0xdc, 0x6a, 0x23, 0xf4, 0xea, 0x92, 0x4b, 0xba, 0x79, 0x67, 0x73, 0xc9, 0xe2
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
      0x43,
      0x86,
      0xab,
      0x76,
      0x77,
      0x98,
      0x2b,
      0xad,
      0x54,
      0x4d,
      0x16,
      0xd4,
      0xc3,
      0x58,
      0x7b,
      0x2c
    ] => Some((
      301,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x39, 0x7c, 0x52, 0x82, 0x40, 0x48, 0xd0, 0x64, 0x1e, 0xb8, 0x7d, 0x1d, 0xe6, 0x29, 0x70, 0x5f, 0xb8, 0x31,
            0xec, 0xdf, 0x32, 0xbd, 0x23, 0xa9, 0x72, 0x5d, 0xbb, 0xdc, 0x38, 0x7e, 0x26, 0x07
          ]
        },
        argument_count: 0,
        result_kind: 2,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xc6,
      0x38,
      0xd0,
      0x40,
      0x83,
      0x32,
      0xd2,
      0x27,
      0x23,
      0x4d,
      0x3f,
      0x97,
      0x72,
      0x7d,
      0x04,
      0xbc
    ] => Some((
      302,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6e, 0x2a, 0x16, 0xbd, 0x96, 0xc7, 0x84, 0x42, 0x71, 0xf8, 0x2f, 0xd6, 0x19, 0x8a, 0x6f, 0x62, 0x3b, 0xa1,
            0x7a, 0x9a, 0x3f, 0xea, 0xe0, 0x3b, 0x44, 0xc2, 0xa1, 0x16, 0x78, 0x0d, 0x6d, 0x27
          ]
        },
        argument_count: 0,
        result_kind: 4,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x77,
      0x9e,
      0xaa,
      0x29,
      0x85,
      0xda,
      0xd0,
      0x6e,
      0x02,
      0x0a,
      0x93,
      0x4a,
      0x6d,
      0x17,
      0x15,
      0x15
    ] => Some((
      303,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x96, 0xec, 0xf5, 0x06, 0x1e, 0xd5, 0xdb, 0x04, 0xe1, 0x02, 0x5e, 0xc5, 0x22, 0x93, 0xab, 0x22, 0x25, 0xab,
            0xf5, 0x2b, 0x8f, 0x53, 0x41, 0x9e, 0xe4, 0x40, 0xaa, 0x69, 0x31, 0xdc, 0x21, 0xf1
          ]
        },
        argument_count: 0,
        result_kind: 2,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xd0,
      0x03,
      0xeb,
      0xa9,
      0xd1,
      0xc9,
      0xc5,
      0xbd,
      0xdd,
      0x44,
      0x9c,
      0x1c,
      0x65,
      0x71,
      0x2d,
      0xbc
    ] => Some((
      304,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8b, 0x26, 0x87, 0xc3, 0xed, 0xd6, 0xf4, 0xd1, 0x29, 0x2b, 0xef, 0xde, 0x57, 0x6c, 0xca, 0x75, 0xcd, 0x6e,
            0x02, 0xaa, 0x29, 0x26, 0xce, 0x85, 0x62, 0xb0, 0x03, 0x3b, 0xa4, 0x54, 0x37, 0x9a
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
      0xb3,
      0xe5,
      0x62,
      0x54,
      0xb6,
      0x48,
      0xcd,
      0x17,
      0xba,
      0x0e,
      0x79,
      0xca,
      0xf8,
      0x61,
      0xe6,
      0x44
    ] => Some((
      305,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x52, 0xe1, 0xff, 0x15, 0x6a, 0x80, 0xe7, 0x98, 0xb0, 0xa2, 0x26, 0x6a, 0x70, 0xd5, 0x8f, 0xf8, 0x80, 0x1a,
            0x93, 0xa8, 0x46, 0x00, 0x8b, 0x09, 0xb0, 0x75, 0xad, 0xd7, 0x1d, 0xc4, 0x9f, 0x57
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
      0x15,
      0xb1,
      0xce,
      0xbd,
      0x3f,
      0x31,
      0x16,
      0xf0,
      0x45,
      0x9b,
      0x11,
      0xaf,
      0x0e,
      0x85,
      0x36,
      0x19
    ] => Some((
      306,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf4, 0x30, 0xcc, 0xcb, 0xba, 0xb4, 0xcd, 0x39, 0x0c, 0x4b, 0x9a, 0x44, 0xe2, 0x63, 0xf1, 0x84, 0x4b, 0x5c,
            0xf2, 0x59, 0x83, 0x12, 0x6f, 0x84, 0xcd, 0xcd, 0xab, 0x2d, 0x36, 0xd6, 0xa0, 0x10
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
      0xa9,
      0xc3,
      0x56,
      0x7c,
      0x01,
      0x4a,
      0x48,
      0xe0,
      0xe6,
      0x9f,
      0x87,
      0xca,
      0xde,
      0x61,
      0xe9,
      0x2e
    ] => Some((
      307,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe9, 0xd7, 0x3a, 0x1c, 0x71, 0x0e, 0xdf, 0xd5, 0x46, 0xb1, 0xe3, 0xb3, 0x56, 0x4c, 0x95, 0x53, 0x75, 0x6d,
            0xa4, 0xa4, 0xdc, 0xdf, 0x5f, 0xad, 0xab, 0x6f, 0xe8, 0xd7, 0x3a, 0xd7, 0x1d, 0xa2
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
      0xcf,
      0x24,
      0x71,
      0x51,
      0x06,
      0xc2,
      0x3f,
      0x94,
      0xd4,
      0xee,
      0xac,
      0x4f,
      0xfd,
      0xa8,
      0xab,
      0xe1
    ] => Some((
      308,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcb, 0xc5, 0x7a, 0x70, 0x85, 0x32, 0x50, 0xaf, 0x0e, 0x57, 0x19, 0x69, 0x68, 0x32, 0xae, 0x3e, 0x30, 0x89,
            0x37, 0x29, 0x79, 0x47, 0xdd, 0x12, 0x69, 0x56, 0x0a, 0xa4, 0x86, 0xcd, 0x26, 0x77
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
      0x2c,
      0x54,
      0x68,
      0x77,
      0x81,
      0xfd,
      0x71,
      0x31,
      0x2c,
      0x92,
      0x18,
      0xb6,
      0x22,
      0x1c,
      0x47,
      0x4b
    ] => Some((
      309,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x11, 0xcc, 0x82, 0x5a, 0x41, 0xab, 0x79, 0x46, 0xf5, 0x7e, 0x59, 0x7b, 0xea, 0xd0, 0xfa, 0xab, 0x87, 0x9f,
            0x70, 0xc7, 0xbd, 0xf0, 0x68, 0x2f, 0x76, 0x1c, 0x01, 0xda, 0x16, 0x63, 0xd2, 0x70
          ]
        },
        argument_count: 3,
        result_kind: 5,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x35,
      0xbd,
      0x93,
      0xe2,
      0xd0,
      0xd3,
      0x29,
      0x58,
      0x55,
      0xd3,
      0x6a,
      0xc7,
      0x74,
      0xa2,
      0xd5,
      0xc7
    ] => Some((
      310,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x93, 0x92, 0x38, 0xcf, 0xb5, 0xac, 0x0d, 0x57, 0x9c, 0xe4, 0x61, 0x5c, 0xab, 0xc2, 0x09, 0x3b, 0x32, 0xaa,
            0x2e, 0xcb, 0xac, 0x4f, 0x03, 0xb2, 0xd8, 0x19, 0x7d, 0x90, 0x22, 0xbf, 0x60, 0xfa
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
      0xc3,
      0xaf,
      0x06,
      0xa5,
      0xea,
      0xe5,
      0x0d,
      0x2b,
      0x7c,
      0x64,
      0x92,
      0x06,
      0x48,
      0x15,
      0x36,
      0xbc
    ] => Some((
      311,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xad, 0x9f, 0xe6, 0x38, 0xca, 0x93, 0x27, 0xc3, 0x91, 0x9d, 0xaf, 0x1c, 0x10, 0x92, 0xe3, 0x55, 0x89, 0x20,
            0x1d, 0x5d, 0x98, 0x4c, 0x8f, 0x0e, 0x8e, 0x6c, 0xd9, 0x15, 0xb9, 0xe1, 0xa2, 0xd2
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
      0xb9,
      0x7c,
      0xfa,
      0xc2,
      0xdf,
      0xea,
      0xbb,
      0x41,
      0xcf,
      0xa0,
      0x3c,
      0x3f,
      0x4a,
      0x37,
      0x46,
      0x43
    ] => Some((
      312,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc8, 0x93, 0x34, 0x56, 0xb8, 0x61, 0x3d, 0xec, 0x1a, 0x80, 0x53, 0x7a, 0x86, 0xe6, 0x2a, 0x46, 0xf1, 0x56,
            0x29, 0x74, 0x7f, 0x18, 0x97, 0xd3, 0xad, 0x58, 0x05, 0xc5, 0xc3, 0xdb, 0x11, 0x89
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
      0x7a,
      0xa0,
      0xd7,
      0xd4,
      0xcb,
      0x04,
      0xd3,
      0xf7,
      0xf6,
      0x97,
      0xa9,
      0x10,
      0x79,
      0x1a,
      0x12,
      0x97
    ] => Some((
      313,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x72, 0x77, 0xf5, 0xbb, 0xd1, 0xf6, 0x17, 0x41, 0x2f, 0xb3, 0x19, 0x5a, 0x2c, 0xe3, 0xed, 0x01, 0x21, 0x42,
            0xda, 0x95, 0xc3, 0x80, 0xcc, 0xa1, 0x73, 0x3a, 0x7a, 0xd9, 0x96, 0xa9, 0x82, 0xda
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
      0x1d,
      0xe0,
      0x8e,
      0x0c,
      0x3a,
      0xe8,
      0x3e,
      0x7e,
      0x5e,
      0x22,
      0x95,
      0xd4,
      0x27,
      0x88,
      0x8b,
      0x62
    ] => Some((
      314,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe6, 0xbd, 0x0b, 0xaf, 0x6e, 0x1b, 0x91, 0xf8, 0x81, 0x64, 0x56, 0x75, 0xa6, 0x43, 0x3f, 0x08, 0x07, 0x59,
            0x1c, 0xf1, 0x5f, 0x5c, 0x19, 0x31, 0xdc, 0x6d, 0x66, 0x93, 0xc4, 0xe1, 0xe5, 0x7d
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
      0xf3,
      0x57,
      0x68,
      0x7e,
      0x46,
      0xa8,
      0x68,
      0x6f,
      0x96,
      0xc5,
      0x46,
      0xce,
      0xf2,
      0x54,
      0x04,
      0x56
    ] => Some((
      315,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5a, 0x8b, 0xd4, 0xad, 0x97, 0x62, 0x37, 0x5f, 0xd8, 0xc2, 0xd6, 0xe2, 0x71, 0xb0, 0x9b, 0x93, 0xcf, 0x2c,
            0x1a, 0x49, 0x3c, 0x76, 0xbb, 0xa6, 0xb4, 0x40, 0x07, 0x5b, 0xff, 0x80, 0x79, 0xa0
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
      0x80,
      0x7b,
      0x6c,
      0xe2,
      0x58,
      0xb5,
      0x29,
      0x7a,
      0x5e,
      0xbe,
      0x80,
      0xf8,
      0xa7,
      0xfe,
      0x70,
      0xd4
    ] => Some((
      316,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x01, 0x7a, 0x69, 0x50, 0x4b, 0x62, 0x02, 0x94, 0x25, 0xf2, 0xf0, 0x8a, 0x9b, 0xdc, 0x92, 0x2a, 0x97, 0xff,
            0x6d, 0xd9, 0xb0, 0xee, 0x92, 0x58, 0x49, 0xe6, 0x9f, 0xf7, 0x88, 0xf9, 0xce, 0xda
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
      0x6e,
      0xd1,
      0x5d,
      0x50,
      0x19,
      0x62,
      0x02,
      0x0d,
      0x1b,
      0xe6,
      0xd9,
      0x82,
      0xa8,
      0x43,
      0xbc,
      0x6b
    ] => Some((
      317,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x10, 0x1b, 0x38, 0xe5, 0xf8, 0x7e, 0xce, 0x06, 0x79, 0x09, 0xe0, 0x3a, 0xa5, 0x6c, 0xe1, 0x5a, 0x14, 0x7b,
            0x8f, 0x09, 0x95, 0xaf, 0xb6, 0xc4, 0xf2, 0x8b, 0xed, 0xbc, 0x2a, 0xaa, 0x7e, 0xb2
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
      0xdd,
      0x41,
      0xda,
      0xc8,
      0x89,
      0x80,
      0x0f,
      0xdd,
      0x5a,
      0x9e,
      0xbd,
      0xc2,
      0x2f,
      0x29,
      0xc4,
      0xa7
    ] => Some((
      318,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa6, 0xdc, 0x13, 0xca, 0x24, 0x80, 0xe0, 0x8c, 0xb2, 0x5d, 0x2c, 0x69, 0xa9, 0xaf, 0xc4, 0x76, 0x3d, 0x82,
            0x9f, 0x4f, 0xa1, 0x16, 0xf0, 0xae, 0xbe, 0xca, 0xcf, 0xfe, 0x6d, 0x6f, 0x7e, 0x25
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
      0x32,
      0xea,
      0xb4,
      0x24,
      0xa1,
      0x36,
      0x06,
      0xc9,
      0xca,
      0xfb,
      0xd4,
      0x90,
      0x17,
      0x77,
      0xc6,
      0xee
    ] => Some((
      319,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x10, 0x46, 0x53, 0xe9, 0xca, 0xf0, 0x6b, 0xd9, 0x87, 0x5f, 0x96, 0x0c, 0xf0, 0x81, 0x52, 0x86, 0x9b, 0x19,
            0x10, 0xbe, 0xf4, 0x0e, 0x71, 0x15, 0xe8, 0xec, 0x12, 0xb4, 0xa2, 0x40, 0x08, 0xca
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
    288 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::group::group_manager_members::Group::get_alliance_member_by_group_and_index_330faadbd8(receiver as *mut crate::native::client::game::group::group_manager_members::Group, context, (check(args, 0, 6, 32)?) as i32, (check(args, 1, 6, 32)?) as i32).map(|result| value(VALUE_ADDRESS, result as u64)).map_err(status)
    }
    289 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::group::group_manager_members::Group::get_alliance_member_by_index_e82dbf6fc9(
        receiver as *mut crate::native::client::game::group::group_manager_members::Group,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    290 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::group::group_manager_members::Group::get_party_member_by_content_id_50dc4cd91e(
        receiver as *mut crate::native::client::game::group::group_manager_members::Group,
        context,
        (check(args, 0, 7, 64)?) as u64
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    291 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::group::group_manager_members::Group::get_party_member_by_entity_id_7fc66f407d(
        receiver as *mut crate::native::client::game::group::group_manager_members::Group,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    292 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::group::group_manager_members::Group::get_party_member_by_index_d5360875ab(
        receiver as *mut crate::native::client::game::group::group_manager_members::Group,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    293 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::group::group_manager_members::Group::is_character_in_party_by_name_2ada00a444(
        receiver as *mut crate::native::client::game::group::group_manager_members::Group,
        context,
        (check(args, 0, 11, 8)?) as *mut u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    294 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::group::group_manager_members::Group::is_entity_id_in_alliance_80a1a85d3f(
        receiver as *mut crate::native::client::game::group::group_manager_members::Group,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    295 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::group::group_manager_members::Group::is_entity_id_in_party_66e5883a48(
        receiver as *mut crate::native::client::game::group::group_manager_members::Group,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    296 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::group::group_manager_members::Group::is_entity_id_party_leader_34c092366b(
        receiver as *mut crate::native::client::game::group::group_manager_members::Group,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    297 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::HWDManager::instance_f34329bcd7(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    298 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::HousingManager::get_airship_survey_duration_971f8c4e92(
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 4, 16)?) as i16
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    299 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::HousingManager::get_airship_voyage_time_and_distance_4cf1fdff9f(
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 1, 8)?) as u8,
        (check(args, 2, 4, 16)?) as i16,
        (check(args, 3, 11, 8)?) as *mut u32,
        (check(args, 4, 11, 8)?) as *mut u32
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    300 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::HousingManager::get_current_division_b73464920d(
        receiver as *mut crate::native::client::game::HousingManager,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    301 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::HousingManager::get_current_plot_4386ab7677(
        receiver as *mut crate::native::client::game::HousingManager,
        context
      )
      .map(|result| value(2, result as u64))
      .map_err(status)
    }
    302 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::HousingManager::get_current_room_c638d04083(
        receiver as *mut crate::native::client::game::HousingManager,
        context
      )
      .map(|result| value(4, result as u64))
      .map_err(status)
    }
    303 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::HousingManager::get_current_ward_779eaa2985(
        receiver as *mut crate::native::client::game::HousingManager,
        context
      )
      .map(|result| value(2, result as u64))
      .map_err(status)
    }
    304 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::HousingManager::get_furniture_manager_d003eba9d1(
        receiver as *mut crate::native::client::game::HousingManager,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    305 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::HousingManager::get_inverted_brightness_b3e56254b6(
        receiver as *mut crate::native::client::game::HousingManager,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    306 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::HousingManager::get_original_house_territory_type_id_15b1cebd3f(context)
        .map(|result| value(5, result as u64))
        .map_err(status)
    }
    307 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::HousingManager::get_submarine_survey_duration_a9c3567c01(
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 4, 16)?) as i16
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    308 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::HousingManager::get_submarine_voyage_distance_cf24715106(
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    309 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::HousingManager::get_submarine_voyage_time_2c54687781(
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 1, 8)?) as u8,
        (check(args, 2, 4, 16)?) as i16
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    310 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::HousingManager::has_house_permissions_35bd93e2d0(
        receiver as *mut crate::native::client::game::HousingManager,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    311 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::HousingManager::instance_c3af06a5ea(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    312 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::HousingManager::is_in_workshop_b97cfac2df(
        receiver as *mut crate::native::client::game::HousingManager,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    313 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::HousingManager::is_inside_7aa0d7d4cb(
        receiver as *mut crate::native::client::game::HousingManager,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    314 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::HousingManager::is_outside_1de08e0c3a(
        receiver as *mut crate::native::client::game::HousingManager,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    315 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::HousingManager::is_submarine_exploration_explored_f357687e46(
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    316 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::HousingManager::is_submarine_exploration_unlocked_807b6ce258(
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    317 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::HousingManager::move_to_entry_6ed15d5019(
        receiver as *mut crate::native::client::game::HousingManager,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    318 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::HousingManager::request_ward_info_dd41dac889(
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    319 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::HousingTemporaryObject::set_data_32eab424a1(
        receiver as *mut crate::native::client::game::HousingTemporaryObject,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 3, 16)?) as u16,
        (check(args, 2, 1, 8)?) as u8,
        (check(args, 3, 1, 8)?) as u8,
        (check_bool(args, 4)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
