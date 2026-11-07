use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x20,
      0x80,
      0xb9,
      0x95,
      0x7b,
      0x80,
      0x33,
      0x5f,
      0x60,
      0x94,
      0x56,
      0x6d,
      0x49,
      0xd5,
      0xd1,
      0x4a
    ] => Some((
      256,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x28, 0xe8, 0x80, 0x16, 0x99, 0x2d, 0x38, 0x1f, 0x15, 0x13, 0x62, 0xc8, 0x9a, 0x1e, 0x63, 0xaa, 0x89, 0x70,
            0x94, 0x70, 0x51, 0x25, 0xb8, 0x37, 0xeb, 0xac, 0xdd, 0x26, 0x98, 0x5f, 0x44, 0x47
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
      0xfe,
      0xf8,
      0x65,
      0x74,
      0x0e,
      0x0d,
      0x0b,
      0x59,
      0xc1,
      0xad,
      0x9c,
      0x35,
      0xd4,
      0xec,
      0x5b,
      0x0f
    ] => Some((
      257,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5a, 0xb2, 0xed, 0x56, 0xa8, 0xe9, 0xaf, 0x92, 0xae, 0xbd, 0x71, 0xfb, 0xb6, 0x58, 0xa5, 0x86, 0xde, 0x01,
            0x58, 0xd4, 0x6d, 0xb3, 0x4a, 0xb5, 0x6f, 0x86, 0x10, 0x7f, 0xae, 0x0d, 0xce, 0xa8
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
      0x06,
      0x5f,
      0x21,
      0xcf,
      0x3e,
      0x2d,
      0xc6,
      0x3e,
      0x94,
      0x42,
      0xab,
      0x3a,
      0x8a,
      0x33,
      0x23,
      0xe6
    ] => Some((
      258,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x54, 0x38, 0xc5, 0x2d, 0x3b, 0x55, 0x8b, 0xba, 0x78, 0x37, 0x79, 0x3f, 0x2b, 0xcb, 0x6e, 0x7b, 0x95, 0xe9,
            0xd8, 0x25, 0xb5, 0x6d, 0x6d, 0x87, 0xc7, 0xb7, 0xca, 0xfa, 0x44, 0xfd, 0x33, 0xec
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
      0xb2,
      0xd7,
      0x2b,
      0x07,
      0x70,
      0x29,
      0x1c,
      0x01,
      0x5b,
      0x5f,
      0x49,
      0x13,
      0x3e,
      0xf1,
      0x33,
      0x44
    ] => Some((
      259,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf9, 0x9a, 0xd4, 0x94, 0x8c, 0x34, 0xcc, 0x95, 0x1f, 0x62, 0x64, 0xf8, 0x49, 0xa2, 0x3f, 0x69, 0x93, 0x4e,
            0x30, 0xe0, 0x8d, 0x5f, 0xe0, 0x84, 0xf9, 0x31, 0xa7, 0xcd, 0x5d, 0x4b, 0x06, 0xdc
          ]
        },
        argument_count: 3,
        result_kind: 0,
        flags: 1,
        reason: 1,
        marshal_status: AN_STATUS_UNSUPPORTED,
        reserved: 0
      }
    )),
    [
      0x95,
      0x6a,
      0xb3,
      0xc1,
      0xce,
      0xec,
      0x83,
      0xf2,
      0xfc,
      0xa3,
      0xd3,
      0x9c,
      0x8c,
      0xc7,
      0xd8,
      0x74
    ] => Some((
      260,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf9, 0x7e, 0x8d, 0x1d, 0xd7, 0x0a, 0xde, 0x25, 0x07, 0xfc, 0x9d, 0xb2, 0xf1, 0x27, 0x1f, 0x8e, 0xc1, 0x2b,
            0x14, 0x6d, 0x56, 0xe7, 0xab, 0xa3, 0x20, 0x79, 0x88, 0x7f, 0xa5, 0x29, 0xf4, 0xe0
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
      0xa9,
      0x62,
      0x01,
      0xed,
      0x8b,
      0x0e,
      0x11,
      0x52,
      0xee,
      0xe4,
      0x7b,
      0xba,
      0x01,
      0x91,
      0x21,
      0x3a
    ] => Some((
      261,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x60, 0x2a, 0x25, 0x3c, 0xe7, 0x7e, 0xaa, 0xb9, 0x58, 0x04, 0xa0, 0xd4, 0x3e, 0x18, 0xc5, 0x3a, 0xc9, 0x90,
            0x03, 0x34, 0x1e, 0xee, 0x28, 0x1b, 0xe2, 0x9b, 0x3e, 0xdc, 0x76, 0x6b, 0x30, 0x26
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
      0xc6,
      0x68,
      0x2f,
      0x5d,
      0x28,
      0xc0,
      0x98,
      0x0b,
      0xe8,
      0xd3,
      0x39,
      0xa3,
      0x38,
      0x70,
      0xf4,
      0xa9
    ] => Some((
      262,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xeb, 0x50, 0xc6, 0x49, 0x38, 0x77, 0x8e, 0x5e, 0xf2, 0xaa, 0x47, 0xbe, 0x69, 0xb8, 0xdb, 0x74, 0x24, 0xa7,
            0x08, 0xaa, 0xf0, 0x03, 0x4e, 0xdc, 0x7e, 0x7c, 0xbe, 0x86, 0x46, 0x95, 0x2a, 0x64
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
      0xd8,
      0x89,
      0xf2,
      0x61,
      0x57,
      0xd0,
      0x86,
      0xf3,
      0xdf,
      0x5d,
      0x19,
      0xb9,
      0x95,
      0x67,
      0x82,
      0x57
    ] => Some((
      263,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x99, 0xc7, 0xec, 0x99, 0x24, 0xdd, 0x90, 0x4e, 0x16, 0x5d, 0x76, 0x87, 0x5a, 0x88, 0x34, 0x33, 0xd5, 0x18,
            0x4b, 0x28, 0x80, 0x22, 0x78, 0xaa, 0x25, 0xfa, 0xba, 0x42, 0x0e, 0xa4, 0x33, 0xd4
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
      0x0a,
      0x12,
      0x16,
      0x53,
      0x4f,
      0xf4,
      0xe9,
      0x27,
      0x0f,
      0x56,
      0x6c,
      0x3f,
      0xa6,
      0xae,
      0xc6,
      0xc5
    ] => Some((
      264,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd6, 0xf7, 0x4d, 0x31, 0x63, 0xb0, 0x45, 0xf7, 0x1a, 0xf2, 0x2c, 0x74, 0x28, 0xc5, 0x58, 0xc1, 0xc5, 0xc3,
            0x7c, 0xef, 0xc6, 0x60, 0x3c, 0xee, 0xab, 0xb9, 0x8c, 0x4b, 0x6d, 0xfd, 0x2d, 0x31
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
      0xfd,
      0x96,
      0x1d,
      0x35,
      0xf2,
      0x63,
      0x61,
      0x99,
      0x8f,
      0x21,
      0xfa,
      0x49,
      0x9f,
      0x7d,
      0x62,
      0xa4
    ] => Some((
      265,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdd, 0x1a, 0x21, 0x34, 0x34, 0x6b, 0x09, 0xb3, 0x47, 0x59, 0xfe, 0xc6, 0x15, 0xce, 0xd4, 0xce, 0x73, 0xa9,
            0xab, 0xe2, 0x5d, 0x24, 0x21, 0x71, 0x83, 0x03, 0xb1, 0xd6, 0x87, 0x4e, 0xef, 0x1f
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
      0x64,
      0xee,
      0xd3,
      0x96,
      0x3e,
      0xee,
      0xc2,
      0x00,
      0xeb,
      0x69,
      0x38,
      0x9e,
      0xba,
      0xe5,
      0x59
    ] => Some((
      266,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe9, 0xf6, 0x3b, 0xd1, 0x8b, 0x8c, 0xb6, 0x10, 0x1b, 0x29, 0x0d, 0xb4, 0xd6, 0x43, 0x3e, 0x21, 0xea, 0x59,
            0xf3, 0xbb, 0xbb, 0xcb, 0x59, 0x34, 0x9f, 0xf1, 0x81, 0x41, 0xd3, 0x0f, 0x8e, 0xa6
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
      0xa0,
      0x35,
      0x9c,
      0x0f,
      0xca,
      0x63,
      0x55,
      0x6f,
      0xb4,
      0x9d,
      0x24,
      0x2b,
      0x18,
      0x7a,
      0xcb,
      0x83
    ] => Some((
      267,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x96, 0xf5, 0x9b, 0x6d, 0xeb, 0x12, 0x9a, 0x23, 0x48, 0xae, 0xf5, 0x9f, 0xdb, 0x83, 0x3e, 0x82, 0xdb, 0xf7,
            0x4f, 0xb7, 0xbe, 0xa0, 0x0c, 0x9d, 0x0f, 0xb0, 0xa2, 0x67, 0xef, 0x06, 0x68, 0x78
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
      0x90,
      0x55,
      0x17,
      0xfb,
      0x78,
      0xdd,
      0x59,
      0xf8,
      0x10,
      0x9b,
      0xcf,
      0x0c,
      0x08,
      0x30,
      0xd2,
      0xc3
    ] => Some((
      268,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3b, 0xde, 0x64, 0x6a, 0x5b, 0x4c, 0x91, 0xf2, 0x3b, 0x41, 0xfc, 0x0e, 0x6d, 0x40, 0xd4, 0x0a, 0x08, 0x9c,
            0x72, 0x9a, 0xe1, 0x96, 0x1f, 0x1d, 0x7b, 0xf1, 0xd3, 0x2f, 0x5c, 0x62, 0x9d, 0xe5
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
      0xbb,
      0x68,
      0x0b,
      0x5b,
      0xd1,
      0x1b,
      0xe0,
      0xab,
      0x1b,
      0x68,
      0x1a,
      0x3d,
      0x54,
      0x68,
      0xd9,
      0xd9
    ] => Some((
      269,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7a, 0x0d, 0x7c, 0xc0, 0x01, 0xd1, 0xb6, 0xc7, 0xca, 0xca, 0xc6, 0xd4, 0xc7, 0x6b, 0x63, 0xab, 0x5c, 0xc6,
            0x2d, 0x78, 0xf6, 0x28, 0x05, 0x7d, 0x50, 0xa4, 0x51, 0xed, 0xb7, 0x5c, 0x71, 0x16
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
      0x66,
      0xa6,
      0x5d,
      0x05,
      0x78,
      0xbd,
      0x09,
      0x57,
      0xf6,
      0x62,
      0xc8,
      0x8a,
      0xc7,
      0xc9,
      0x13
    ] => Some((
      270,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc3, 0x62, 0xd3, 0x02, 0x73, 0x47, 0x1e, 0x44, 0xe1, 0x15, 0x84, 0x55, 0x55, 0x42, 0x4f, 0xc6, 0x92, 0x88,
            0x05, 0x20, 0xa1, 0x32, 0x47, 0x12, 0x80, 0x25, 0x44, 0x5a, 0x6b, 0x00, 0x50, 0xbf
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
      0xac,
      0xca,
      0x65,
      0x72,
      0xb2,
      0x65,
      0xe1,
      0x5c,
      0xf8,
      0x8f,
      0xb1,
      0xc0,
      0x97,
      0x0f,
      0xa2,
      0x4d
    ] => Some((
      271,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf8, 0x1a, 0xce, 0xf2, 0x1f, 0x64, 0xdd, 0x5d, 0x35, 0x5c, 0x52, 0xb5, 0xd7, 0x21, 0xd5, 0x20, 0x23, 0x3f,
            0xd4, 0x77, 0xdc, 0xcc, 0x25, 0x46, 0x8c, 0x6b, 0xde, 0x75, 0xd0, 0x9a, 0xd9, 0x37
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
      0x95,
      0x2f,
      0x87,
      0x4a,
      0xa5,
      0xf1,
      0x4f,
      0xf6,
      0x44,
      0xfd,
      0x1b,
      0xee,
      0x0e,
      0xe9,
      0xd3,
      0x89
    ] => Some((
      272,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x22, 0xb8, 0x9a, 0x3c, 0xa0, 0xa2, 0x91, 0xd7, 0x61, 0xcd, 0x0d, 0xa0, 0xcc, 0xfe, 0x38, 0x72, 0x7c, 0xb9,
            0x5b, 0x70, 0x67, 0xbe, 0xa2, 0x54, 0x44, 0x48, 0x85, 0x2d, 0x9f, 0xb9, 0x59, 0x07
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
      0xa9,
      0x76,
      0x18,
      0xdf,
      0xd2,
      0xa5,
      0xfa,
      0xe7,
      0x37,
      0x7c,
      0xe6,
      0xff,
      0x13,
      0x83,
      0x70,
      0xc2
    ] => Some((
      273,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x51, 0xd1, 0x25, 0xfe, 0x0b, 0x0b, 0xac, 0xda, 0x9f, 0xa9, 0x63, 0x5d, 0x11, 0x53, 0x38, 0x99, 0x82, 0xb0,
            0xdf, 0x19, 0xcf, 0xaf, 0x54, 0x44, 0x7d, 0x4c, 0x8d, 0x0c, 0x1d, 0x92, 0xb3, 0xea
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
      0x69,
      0xbc,
      0x21,
      0x6c,
      0xa5,
      0xf0,
      0x10,
      0xec,
      0x68,
      0x13,
      0x10,
      0x25,
      0x43,
      0x35,
      0x5b,
      0x03
    ] => Some((
      274,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4c, 0xfd, 0x7e, 0x1c, 0x97, 0x22, 0x15, 0x71, 0xa0, 0xa2, 0x9c, 0x29, 0x84, 0xc9, 0x7e, 0x70, 0x17, 0x48,
            0x4a, 0x53, 0xd4, 0x3a, 0xc1, 0x83, 0x29, 0xc2, 0xd6, 0xcb, 0xb6, 0xf3, 0xf2, 0x06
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
      0x31,
      0x3f,
      0xfc,
      0xc9,
      0x81,
      0xce,
      0x7b,
      0xc5,
      0xaf,
      0x19,
      0xfb,
      0xb5,
      0xb8,
      0x8b,
      0x59,
      0x88
    ] => Some((
      275,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x19, 0xe8, 0x21, 0x5f, 0x8d, 0xd8, 0x4f, 0x97, 0x8a, 0xcf, 0xc9, 0x1b, 0xba, 0xd7, 0xd2, 0xb0, 0x2b, 0x1c,
            0x05, 0x81, 0x2e, 0x5b, 0xb0, 0x66, 0xb5, 0x57, 0x82, 0x97, 0xbd, 0x24, 0xb2, 0xb2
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
      0x5f,
      0x02,
      0x2b,
      0x5c,
      0xd1,
      0x17,
      0xb4,
      0x11,
      0x47,
      0x42,
      0x2b,
      0x86,
      0xb6,
      0x11,
      0x53,
      0x1d
    ] => Some((
      276,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x39, 0x88, 0xcb, 0xbf, 0x05, 0x97, 0x0e, 0xd3, 0x37, 0x93, 0xb4, 0x23, 0xa0, 0xc6, 0x5c, 0x76, 0x16, 0xcf,
            0xf0, 0x40, 0x6c, 0xf3, 0xe7, 0xf0, 0xff, 0xa2, 0x73, 0x3b, 0x78, 0x7b, 0xf5, 0x78
          ]
        },
        argument_count: 6,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x3c,
      0x8f,
      0xf4,
      0x8a,
      0x9d,
      0x28,
      0xdd,
      0x40,
      0x15,
      0x79,
      0x0a,
      0xe5,
      0x37,
      0xb2,
      0x0c,
      0xb0
    ] => Some((
      277,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xef, 0xae, 0xe6, 0x4a, 0xb6, 0x03, 0x87, 0xcd, 0xe4, 0xf2, 0x27, 0xc6, 0x46, 0x4f, 0x84, 0x61, 0xe5, 0xd4,
            0x7d, 0x76, 0x5e, 0x24, 0xda, 0x7d, 0x03, 0xf0, 0xb0, 0xde, 0x1c, 0x2e, 0x30, 0x07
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
      0x67,
      0x80,
      0xa2,
      0x5d,
      0x69,
      0x95,
      0xa2,
      0x86,
      0xdc,
      0x28,
      0xf9,
      0x29,
      0x5d,
      0xc7,
      0x35,
      0xdc
    ] => Some((
      278,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x61, 0xd6, 0x81, 0x57, 0x3d, 0xf2, 0x7c, 0x26, 0xe8, 0x7e, 0x9b, 0x97, 0x79, 0xbf, 0xd1, 0xce, 0x2c, 0xc2,
            0xc4, 0x0d, 0xae, 0xc3, 0x53, 0xf4, 0x66, 0x18, 0x68, 0x6f, 0x68, 0xd0, 0x04, 0x28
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
      0xe6,
      0x2a,
      0x6e,
      0x8b,
      0x09,
      0x3c,
      0x7b,
      0x1c,
      0xd0,
      0x1b,
      0x2a,
      0xdb,
      0xe4,
      0x59,
      0x62,
      0x69
    ] => Some((
      279,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x28, 0x93, 0x7c, 0x8c, 0xc4, 0x79, 0x3c, 0xa8, 0x8b, 0x51, 0xeb, 0x42, 0x25, 0x5d, 0x40, 0xcc, 0xbd, 0x77,
            0x3d, 0xdd, 0x38, 0x54, 0x18, 0xf9, 0xf5, 0x00, 0x65, 0x70, 0xa2, 0x07, 0x56, 0xa9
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
      0xe0,
      0x3d,
      0xd9,
      0x7d,
      0x54,
      0x3d,
      0x8f,
      0xde,
      0x43,
      0x0c,
      0x66,
      0xd6,
      0x17,
      0x2e,
      0x9e,
      0x59
    ] => Some((
      280,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x57, 0x98, 0x7f, 0x71, 0x41, 0x0c, 0xfd, 0x37, 0x45, 0x5a, 0xdd, 0xc1, 0x2a, 0x86, 0x83, 0x7a, 0x6c, 0x81,
            0x4a, 0xf9, 0x7d, 0xa8, 0x00, 0xd4, 0xcf, 0x63, 0x6e, 0x84, 0x67, 0x51, 0x16, 0x9c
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
      0x7c,
      0xec,
      0xc6,
      0x52,
      0x0a,
      0x1f,
      0x02,
      0xc5,
      0x54,
      0xe1,
      0xab,
      0x25,
      0x65,
      0xbc,
      0xbb,
      0x87
    ] => Some((
      281,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x10, 0xb3, 0xff, 0x09, 0xb1, 0xc0, 0x26, 0x3a, 0x83, 0xf7, 0xf7, 0xea, 0x29, 0x10, 0x92, 0x54, 0x59, 0xf5,
            0x7e, 0x8d, 0xdc, 0x02, 0x96, 0x6a, 0xbb, 0x26, 0xee, 0x3a, 0x92, 0x7a, 0xc5, 0x44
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
      0x85,
      0xe2,
      0x2d,
      0x84,
      0x4c,
      0x51,
      0x0c,
      0x6f,
      0xf8,
      0xd0,
      0x47,
      0x99,
      0xb4,
      0xda,
      0x14,
      0x87
    ] => Some((
      282,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc4, 0x96, 0x23, 0x93, 0xf1, 0x20, 0xe1, 0x33, 0xa8, 0x20, 0x17, 0x5c, 0x68, 0x04, 0xc3, 0xe7, 0x36, 0x03,
            0x34, 0x6e, 0x40, 0xfb, 0xdf, 0xea, 0xe3, 0x91, 0x4f, 0xf1, 0xfb, 0xd8, 0xa5, 0x1c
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
      0x8f,
      0xac,
      0x6c,
      0x78,
      0xe6,
      0xcb,
      0x0d,
      0x74,
      0x9a,
      0xd1,
      0xbd,
      0x0a,
      0x67,
      0x28,
      0x19,
      0x34
    ] => Some((
      283,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x29, 0x3f, 0xf7, 0xdc, 0xea, 0x88, 0x73, 0x51, 0xfc, 0x50, 0x3a, 0x04, 0x74, 0x41, 0x0f, 0x24, 0x1b, 0x61,
            0x80, 0xe6, 0x55, 0x1d, 0x98, 0x7a, 0xeb, 0xba, 0x0c, 0xef, 0x4a, 0x26, 0x9d, 0x3c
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
      0xc1,
      0x8c,
      0xdf,
      0x81,
      0x96,
      0xc5,
      0xbb,
      0xd1,
      0xf7,
      0x0c,
      0xad,
      0x6f,
      0x3f,
      0xc8,
      0x48,
      0xd1
    ] => Some((
      284,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x07, 0x9b, 0x04, 0x2e, 0x7f, 0x10, 0x1b, 0xb8, 0xc8, 0xb4, 0xc9, 0xa1, 0x5a, 0x7e, 0x0f, 0x8e, 0xce, 0x78,
            0x13, 0xca, 0x6b, 0x2b, 0xea, 0x7b, 0x74, 0x4a, 0x11, 0xb8, 0x85, 0x3a, 0xcb, 0x3e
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
      0xb6,
      0xb9,
      0xa6,
      0x2f,
      0x5f,
      0x95,
      0xa3,
      0x2c,
      0x84,
      0xb6,
      0x60,
      0x15,
      0x5b,
      0x4c,
      0x2d,
      0xb8
    ] => Some((
      285,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x00, 0xce, 0xb7, 0x34, 0x33, 0x6b, 0xfe, 0x8f, 0xbc, 0x53, 0x27, 0xb8, 0xde, 0x01, 0x1f, 0xdf, 0x9d, 0x4a,
            0x7e, 0x8d, 0x13, 0xe2, 0x0e, 0x23, 0x5d, 0xca, 0x80, 0x64, 0xb5, 0x0e, 0xda, 0x8c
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
      0x74,
      0x39,
      0x19,
      0xcc,
      0xd2,
      0x78,
      0x7e,
      0xb3,
      0x5e,
      0xce,
      0x30,
      0x2f,
      0xfd,
      0x56,
      0x60,
      0x60
    ] => Some((
      286,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3f, 0xb0, 0x17, 0x09, 0xb9, 0x16, 0x03, 0xbb, 0xc5, 0xb2, 0x14, 0x34, 0xc9, 0x68, 0x32, 0x2e, 0x15, 0xfc,
            0x83, 0xf2, 0x25, 0xaf, 0x6e, 0xb5, 0xa1, 0xf2, 0xf4, 0x2b, 0xd5, 0x89, 0x80, 0x8a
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
      0x35,
      0x87,
      0x49,
      0x52,
      0x8b,
      0x11,
      0x85,
      0xad,
      0x83,
      0x99,
      0x94,
      0x6b,
      0xdc,
      0x94,
      0x68
    ] => Some((
      287,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc7, 0xe5, 0x04, 0x8b, 0x3d, 0xdb, 0x13, 0x8e, 0x52, 0x3c, 0x8e, 0xa5, 0xa2, 0xc6, 0x5d, 0x52, 0xdd, 0x1d,
            0xa3, 0x22, 0x43, 0x7a, 0xac, 0xa0, 0x40, 0x74, 0x4b, 0x1a, 0x31, 0x84, 0x04, 0xe1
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
    256 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::QuestEventHandler::is_todo_checked_2080b9957b(
        receiver as *mut crate::native::client::game::event::QuestEventHandler,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::character::BattleChara,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    257 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::RacingChocoboNameResolver::ctor_fef865740e(
        receiver as *mut crate::native::client::game::event::RacingChocoboNameResolver,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    258 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::RacingChocoboNameResolver::resolve_065f21cf3e(
        receiver as *mut crate::native::client::game::event::RacingChocoboNameResolver,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    259 => Err(AN_STATUS_UNSUPPORTED),
    260 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::event::shop_event_handler_members::AgentProxy::instance_956ab3c1ce(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    261 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::ShopEventHandler::execute_buy_a96201ed8b(
        receiver as *mut crate::native::client::game::event::ShopEventHandler,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    262 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::EventItemManager::get_treasure_hunt_rank_c6682f5d28(
        receiver as *mut crate::native::client::game::EventItemManager,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    263 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::EventItemManager::get_treasure_spot_sub_key_d889f26157(
        receiver as *mut crate::native::client::game::EventItemManager,
        context
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    264 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::EventItemManager::instance_0a1216534f(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    265 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::FashionCheckManager::instance_fd961d35f2(context)
        .map(|result| value(VALUE_ADDRESS, result as u64))
        .map_err(status)
    }
    266 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::fate::FateContext::try_get_position_and_radius_4964eed396(
        receiver as *mut crate::native::client::game::fate::FateContext,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::interop::framework::Vector3,
        (check(args, 1, 11, 8)?) as *mut crate::native::interop::framework::Vector3
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    267 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::fate::FateManager::get_current_fate_id_a0359c0fca(
        receiver as *mut crate::native::client::game::fate::FateManager,
        context
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    268 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::fate::FateManager::get_fate_by_id_905517fb78(
        receiver as *mut crate::native::client::game::fate::FateManager,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    269 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::fate::FateManager::handle_fate_reward_packet_bb680b5bd1(
        receiver as *mut crate::native::client::game::fate::FateManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::network::FateRewardPacket
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    270 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::fate::FateManager::instance_ba66a65d05(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    271 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::fate::FateManager::is_in_fate_radius_acca6572b2(
        receiver as *mut crate::native::client::game::fate::FateManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::interop::framework::Vector3
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    272 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::fate::FateManager::is_synced_to_fate_952f874aa5(
        receiver as *mut crate::native::client::game::fate::FateManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::fate::FateContext
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    273 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::fate::FateManager::level_sync_a97618dfd2(
        receiver as *mut crate::native::client::game::fate::FateManager,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    274 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::fate::FateManager::try_get_fate_position_69bc216ca5(
        receiver as *mut crate::native::client::game::fate::FateManager,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 11, 8)?) as *mut crate::native::interop::framework::Vector3
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    275 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::GameMain::execute_command_313ffcc981(
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 6, 32)?) as i32,
        (check(args, 3, 6, 32)?) as i32,
        (check(args, 4, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    276 => {
      if args.len() != 6 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::GameMain::execute_location_command_5f022b5cd1(
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut crate::native::interop::framework::Vector3,
        (check(args, 2, 6, 32)?) as i32,
        (check(args, 3, 6, 32)?) as i32,
        (check(args, 4, 6, 32)?) as i32,
        (check(args, 5, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    277 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::GameMain::instance_3c8ff48a9d(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    278 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::GameMain::is_in_g_pose_6780a25d69(context)
        .map(|result| result as u64)
        .map_err(status)
        .and_then(bool_result)
    }
    279 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::GameMain::is_in_idle_cam_e62a6e8b09(context)
        .map(|result| result as u64)
        .map_err(status)
        .and_then(bool_result)
    }
    280 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::GameMain::is_in_instance_area_e03dd97d54(
        receiver as *mut crate::native::client::game::GameMain,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    281 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::GameMain::is_in_pv_p_area_7cecc6520a(context)
        .map(|result| result as u64)
        .map_err(status)
        .and_then(bool_result)
    }
    282 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::GameMain::is_in_pv_p_instance_85e22d844c(context)
        .map(|result| result as u64)
        .map_err(status)
        .and_then(bool_result)
    }
    283 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::gauge::JobGauge::dtor_8fac6c78e6(
        receiver as *mut crate::native::client::game::gauge::JobGauge,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    284 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::GcArmyManager::get_member_c18cdf8196(
        receiver as *mut crate::native::client::game::GcArmyManager,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    285 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::GcArmyManager::get_member_count_b6b9a62f5f(
        receiver as *mut crate::native::client::game::GcArmyManager,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    286 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::GcArmyManager::instance_743919ccd2(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    287 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::gold_saucer::GoldSaucerManager::instance_0935874952(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
