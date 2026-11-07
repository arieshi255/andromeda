use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xd0,
      0xb8,
      0x72,
      0x51,
      0xd8,
      0xe5,
      0x86,
      0x4a,
      0xe3,
      0x3a,
      0x71,
      0xf7,
      0xb2,
      0x9b,
      0x96,
      0x3f
    ] => Some((
      928,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd4, 0xb3, 0x83, 0xa3, 0x81, 0xf1, 0xae, 0x4c, 0x98, 0xfa, 0x4f, 0xf0, 0x63, 0xa7, 0x7f, 0xef, 0xdd, 0x4c,
            0x2c, 0x80, 0x6c, 0x42, 0xcf, 0xac, 0x32, 0x53, 0xa8, 0xca, 0xed, 0x07, 0xa8, 0x42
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
      0x14,
      0xd8,
      0x78,
      0xab,
      0xd8,
      0x43,
      0x74,
      0x15,
      0xfd,
      0x7a,
      0x3e,
      0xc9,
      0x07,
      0x88,
      0x29,
      0x7c
    ] => Some((
      929,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7b, 0xe5, 0xf5, 0x8e, 0x06, 0x69, 0x7b, 0x3a, 0x8d, 0x01, 0x60, 0x3e, 0xba, 0x24, 0xba, 0x6e, 0x71, 0x5e,
            0x4e, 0x16, 0xc9, 0xa1, 0x80, 0xb3, 0x75, 0x9e, 0x0f, 0xf9, 0xb7, 0xf4, 0x36, 0x0f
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
      0xd3,
      0xa0,
      0x33,
      0xd1,
      0x68,
      0x2f,
      0x12,
      0xe9,
      0x64,
      0xa3,
      0xb0,
      0x27,
      0x90,
      0x5a,
      0x7c,
      0x71
    ] => Some((
      930,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa0, 0x4e, 0x96, 0x47, 0xf6, 0x42, 0x32, 0xa5, 0x60, 0xd1, 0x6c, 0xfa, 0x0d, 0xe3, 0x6d, 0x3a, 0x54, 0x21,
            0x15, 0xd5, 0x5f, 0x3e, 0xa8, 0x2d, 0x25, 0x8e, 0x81, 0x8d, 0x63, 0x6c, 0xa3, 0xa5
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
      0x35,
      0xb1,
      0x7a,
      0xa5,
      0xf4,
      0x32,
      0x99,
      0x24,
      0xee,
      0x7d,
      0x51,
      0x44,
      0x28,
      0x33,
      0x7c,
      0xf8
    ] => Some((
      931,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd7, 0xcb, 0xe0, 0x70, 0x90, 0x39, 0x05, 0x4c, 0x2d, 0xd5, 0x4d, 0xd5, 0x26, 0x6f, 0xb4, 0x2e, 0xf2, 0xd1,
            0xfd, 0x3b, 0xf1, 0xd8, 0x9f, 0x7a, 0xb3, 0x05, 0x6c, 0x93, 0x61, 0x26, 0x99, 0x11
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
      0xf0,
      0x3c,
      0x66,
      0x87,
      0x84,
      0x19,
      0x22,
      0x0a,
      0x3c,
      0xd5,
      0x99,
      0x51,
      0xda,
      0xfd,
      0x4f,
      0xcb
    ] => Some((
      932,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x88, 0xf5, 0xb0, 0x79, 0x4f, 0x42, 0x0e, 0xd4, 0x76, 0xb1, 0x42, 0xd8, 0x20, 0xa0, 0xdb, 0x17, 0xc0, 0xae,
            0x1b, 0x7e, 0x9d, 0xb6, 0x3a, 0xe1, 0xc9, 0xd7, 0x34, 0x93, 0x4e, 0xe6, 0xb4, 0x23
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
      0xf0,
      0x8b,
      0x9a,
      0x04,
      0x54,
      0xac,
      0x12,
      0xa0,
      0x3a,
      0xe5,
      0xaf,
      0x39,
      0x16,
      0xc0,
      0xf8,
      0xc7
    ] => Some((
      933,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe8, 0x66, 0x39, 0xc7, 0xac, 0x61, 0xe4, 0xee, 0x63, 0x1e, 0x09, 0x89, 0xef, 0x10, 0x5c, 0xd0, 0x06, 0xda,
            0xd0, 0x3d, 0x28, 0x2b, 0x32, 0xdb, 0x7d, 0x37, 0x07, 0x84, 0x70, 0x7b, 0x5b, 0x5a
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
      0x8f,
      0xbf,
      0x48,
      0x13,
      0x18,
      0xe1,
      0x2b,
      0x65,
      0xc0,
      0x61,
      0xa7,
      0xad,
      0x6b,
      0xc7,
      0xcb
    ] => Some((
      934,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x49, 0xea, 0x9d, 0x2f, 0x92, 0x00, 0xb5, 0xa8, 0x73, 0x83, 0x90, 0xa9, 0x99, 0x50, 0x58, 0xc4, 0xad, 0x85,
            0x3c, 0xcf, 0x7f, 0xc7, 0x93, 0x93, 0xa5, 0x66, 0xbb, 0x1d, 0x3f, 0x62, 0x96, 0xf9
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
      0xc0,
      0xbd,
      0xed,
      0xee,
      0x29,
      0xa4,
      0x8c,
      0x43,
      0x9b,
      0x6b,
      0x22,
      0xe0,
      0x2f,
      0x7c,
      0x04,
      0xa7
    ] => Some((
      935,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x86, 0x91, 0x33, 0xb2, 0xad, 0x70, 0xdb, 0x7b, 0x61, 0x9a, 0x6a, 0xb9, 0xe5, 0x9b, 0x4e, 0x71, 0x88, 0x0e,
            0x1a, 0x16, 0x91, 0x2d, 0x32, 0x9b, 0xf8, 0x04, 0x4a, 0x9b, 0xb4, 0xe7, 0xfc, 0x63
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
      0xc3,
      0x6c,
      0x0f,
      0x1c,
      0xce,
      0xc7,
      0x8d,
      0x07,
      0xa6,
      0x40,
      0x2a,
      0x18,
      0x2c,
      0x23,
      0xfc,
      0x6a
    ] => Some((
      936,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x67, 0x7f, 0xcc, 0x7d, 0x71, 0x62, 0xda, 0x4a, 0xa8, 0x42, 0x59, 0xf2, 0xf0, 0x67, 0x6d, 0x56, 0x71, 0x60,
            0x76, 0x6a, 0xa3, 0x28, 0x3a, 0x45, 0xde, 0x11, 0x2c, 0xa1, 0xb5, 0x3b, 0xb6, 0xf4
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
      0xf3,
      0x55,
      0x31,
      0xe0,
      0xbd,
      0xb4,
      0x53,
      0x03,
      0xc7,
      0xa7,
      0xd7,
      0xb9,
      0xdb,
      0x78,
      0xee,
      0x4b
    ] => Some((
      937,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x09, 0x82, 0x21, 0x69, 0xcd, 0x60, 0xb2, 0x70, 0xf0, 0xcb, 0x5a, 0x26, 0xed, 0x4c, 0xd0, 0x13, 0x2c, 0x6c,
            0x5c, 0x7b, 0xcb, 0x58, 0xa3, 0xd5, 0x48, 0x41, 0xd1, 0x76, 0xda, 0xd6, 0x36, 0x14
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
      0xfb,
      0xf3,
      0x00,
      0xb8,
      0xdc,
      0x9f,
      0xef,
      0xf9,
      0x26,
      0xe2,
      0x6c,
      0x92,
      0x62,
      0x6a,
      0x08,
      0x8b
    ] => Some((
      938,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7d, 0x4b, 0x99, 0xc2, 0x14, 0x97, 0x9a, 0x89, 0x2d, 0x18, 0xb1, 0xe9, 0xf9, 0xa5, 0xb9, 0xd9, 0xb3, 0xa8,
            0x38, 0xbe, 0x44, 0x23, 0x13, 0x25, 0x95, 0x06, 0xb0, 0x14, 0x64, 0x25, 0xb5, 0x55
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
      0x23,
      0x88,
      0x9f,
      0x21,
      0xcc,
      0x53,
      0x76,
      0x5c,
      0x5f,
      0x1c,
      0x25,
      0x54,
      0x0f,
      0xa3,
      0xa2,
      0xc1
    ] => Some((
      939,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x22, 0xf4, 0xd1, 0xd8, 0xa4, 0x6e, 0x41, 0xe0, 0x46, 0x32, 0xbe, 0xa4, 0xe7, 0xe3, 0xae, 0xa0, 0xe6, 0x51,
            0x24, 0x49, 0x3f, 0xb9, 0x79, 0x39, 0x37, 0xd8, 0x09, 0x09, 0x9f, 0x76, 0xa0, 0x08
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
      0x46,
      0xad,
      0xa2,
      0x89,
      0xc6,
      0xe4,
      0x37,
      0xb5,
      0xa3,
      0x9f,
      0x62,
      0x32,
      0xec,
      0xd9,
      0x3c,
      0x46
    ] => Some((
      940,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x34, 0xef, 0x41, 0x0c, 0xf3, 0x30, 0x9b, 0x62, 0x63, 0x48, 0x21, 0xd6, 0xc2, 0xed, 0xe6, 0x6c, 0x8e, 0xf3,
            0xeb, 0xa3, 0x18, 0x65, 0xb7, 0xee, 0xd8, 0xdb, 0xf3, 0x80, 0x38, 0x16, 0xa9, 0xd2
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
      0x41,
      0x32,
      0xfa,
      0x11,
      0x38,
      0x51,
      0x80,
      0x69,
      0xb2,
      0x1a,
      0x5f,
      0xd5,
      0x47,
      0x55,
      0xde,
      0xb6
    ] => Some((
      941,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb6, 0x61, 0x5b, 0x9e, 0xac, 0x76, 0xc2, 0xe6, 0x54, 0xdc, 0xc6, 0x47, 0x99, 0x06, 0x77, 0xa4, 0xba, 0x52,
            0x84, 0x09, 0x9c, 0x90, 0xac, 0x23, 0x3f, 0xa4, 0x2a, 0xf2, 0x15, 0xa2, 0x23, 0xf9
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
      0xd2,
      0xd1,
      0x15,
      0x61,
      0xfa,
      0x3a,
      0xdb,
      0xdd,
      0xb6,
      0x6f,
      0x6d,
      0x1e,
      0xd5,
      0x0f,
      0x31,
      0xd5
    ] => Some((
      942,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4f, 0x4e, 0x1a, 0x07, 0x55, 0xa2, 0xd6, 0x74, 0x38, 0x82, 0x11, 0x29, 0x86, 0xaf, 0xc1, 0xb2, 0x88, 0x17,
            0x6b, 0x76, 0xcd, 0x42, 0xa7, 0x10, 0xf0, 0xbe, 0x65, 0x76, 0x4c, 0x51, 0x8d, 0xb7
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
      0xde,
      0x3f,
      0x05,
      0x02,
      0xf5,
      0x4c,
      0x78,
      0xd9,
      0x99,
      0xbd,
      0x07,
      0x3d,
      0x24,
      0x42,
      0x03,
      0x9e
    ] => Some((
      943,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd8, 0x3e, 0x85, 0x3c, 0x7d, 0x09, 0x5a, 0xea, 0x26, 0x81, 0x73, 0x78, 0xf2, 0xff, 0x11, 0x79, 0x48, 0x8b,
            0xe8, 0x78, 0xdf, 0x87, 0xa9, 0xc4, 0x71, 0x63, 0x73, 0x6f, 0x74, 0x00, 0xee, 0x13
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
      0x92,
      0x52,
      0x9a,
      0x11,
      0x95,
      0xe1,
      0x5c,
      0xf1,
      0x1f,
      0x26,
      0xc6,
      0x41,
      0xc3,
      0x06,
      0x67,
      0x30
    ] => Some((
      944,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5b, 0xa9, 0xd6, 0x09, 0x93, 0xe3, 0xd3, 0xb0, 0x0c, 0xb3, 0xed, 0x54, 0x00, 0x7c, 0x64, 0x05, 0x5e, 0x0d,
            0x8b, 0xdd, 0x79, 0x3d, 0x2b, 0x49, 0x69, 0xe0, 0xde, 0x9f, 0x40, 0xe9, 0xe0, 0x91
          ]
        },
        argument_count: 0,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x32,
      0x74,
      0xc7,
      0x1b,
      0x11,
      0x91,
      0x18,
      0xe9,
      0xd5,
      0x1d,
      0xd5,
      0xeb,
      0x46,
      0xb0,
      0x26,
      0xc1
    ] => Some((
      945,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xff, 0x37, 0x3c, 0x53, 0xdb, 0x29, 0x7e, 0xb9, 0x67, 0x47, 0x97, 0xf0, 0x03, 0xf3, 0xd4, 0xc1, 0xd1, 0x25,
            0x23, 0x0f, 0xd0, 0x18, 0xfb, 0xd4, 0x3b, 0x4e, 0xf9, 0xb9, 0xb3, 0x46, 0x6d, 0x70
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
      0x02,
      0x4a,
      0xc1,
      0xd5,
      0x9f,
      0x1b,
      0x7e,
      0x08,
      0xc9,
      0x45,
      0x97,
      0xb8,
      0xc2,
      0xf4,
      0xbb,
      0x9c
    ] => Some((
      946,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x75, 0xed, 0x9b, 0x8c, 0x13, 0x2e, 0xd0, 0xb2, 0xaa, 0x07, 0x23, 0x07, 0xbd, 0xdd, 0x18, 0x0b, 0x30, 0xca,
            0xa1, 0x9e, 0xe4, 0xb1, 0xe5, 0x19, 0xef, 0xa7, 0xe9, 0x37, 0x10, 0x79, 0xb1, 0xf8
          ]
        },
        argument_count: 0,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x68,
      0xca,
      0x36,
      0xdf,
      0x76,
      0x4c,
      0x0c,
      0x2a,
      0x31,
      0xe2,
      0x70,
      0x75,
      0x16,
      0x56,
      0xb0,
      0x83
    ] => Some((
      947,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x92, 0xe6, 0x33, 0xff, 0xab, 0x9f, 0x32, 0xc0, 0x1f, 0x5a, 0x61, 0x76, 0xc4, 0xd8, 0x08, 0x4b, 0x4c, 0xae,
            0x01, 0x49, 0x6b, 0xc8, 0x21, 0x32, 0x5d, 0x13, 0x1a, 0xd7, 0x30, 0x84, 0xa9, 0xea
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
      0x5c,
      0x3e,
      0x82,
      0xf2,
      0x08,
      0x71,
      0x88,
      0xe8,
      0x4e,
      0x5e,
      0x87,
      0x8f,
      0xad,
      0xbc,
      0xec,
      0x50
    ] => Some((
      948,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0d, 0xad, 0xde, 0xe0, 0x0d, 0x4f, 0x88, 0x34, 0x89, 0xde, 0x1a, 0xc0, 0x98, 0xfd, 0x6b, 0x23, 0x57, 0x55,
            0x34, 0x64, 0xd2, 0xdd, 0x78, 0xa1, 0x63, 0xbf, 0xb9, 0x1b, 0x5b, 0xee, 0x98, 0xa8
          ]
        },
        argument_count: 3,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x29,
      0x13,
      0xf0,
      0x6f,
      0x02,
      0xab,
      0x13,
      0xb6,
      0xb8,
      0xe6,
      0x17,
      0x0c,
      0x5e,
      0xd8,
      0x84,
      0x93
    ] => Some((
      949,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc1, 0x3d, 0x4d, 0x90, 0x16, 0x6d, 0x49, 0x2e, 0xf4, 0x48, 0x05, 0x2b, 0x68, 0x0d, 0xfb, 0x93, 0x9b, 0xfb,
            0x76, 0x84, 0x41, 0xf3, 0x68, 0xbe, 0x6c, 0x22, 0x87, 0xac, 0x46, 0xb9, 0xfa, 0x63
          ]
        },
        argument_count: 3,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x83,
      0x08,
      0x70,
      0x8c,
      0x87,
      0x8f,
      0xe8,
      0x91,
      0xf8,
      0x63,
      0x99,
      0x4d,
      0x2a,
      0xeb,
      0x07,
      0x9a
    ] => Some((
      950,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x20, 0xe4, 0x1c, 0x01, 0x1e, 0xfd, 0x53, 0x5d, 0x29, 0x5f, 0xa6, 0x2d, 0x2e, 0xcc, 0x4a, 0x6e, 0x68, 0x62,
            0xbd, 0x03, 0x06, 0x22, 0xce, 0xb3, 0xb3, 0x19, 0x0c, 0x5a, 0x8a, 0x04, 0x7e, 0xa4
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
      0x21,
      0x54,
      0xbb,
      0xbb,
      0x47,
      0x8c,
      0xb2,
      0xdb,
      0x94,
      0xfd,
      0x9d,
      0x53,
      0xbc,
      0x19,
      0xa2,
      0xf6
    ] => Some((
      951,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9c, 0x16, 0x76, 0xf7, 0x5b, 0x6b, 0xc2, 0xfd, 0x58, 0x66, 0x74, 0x2f, 0xaa, 0xdb, 0xb8, 0x88, 0x6c, 0xe6,
            0x5d, 0xe7, 0x05, 0xd5, 0xb9, 0xad, 0x49, 0x00, 0x18, 0xb7, 0xa7, 0x5e, 0x61, 0xd1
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
      0x34,
      0x06,
      0xfd,
      0x02,
      0xf1,
      0x05,
      0x95,
      0x4b,
      0xa7,
      0x90,
      0x07,
      0x01,
      0xdf,
      0xd9,
      0x7a,
      0x3b
    ] => Some((
      952,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x48, 0x45, 0x68, 0x8b, 0x99, 0xb1, 0xaa, 0xe6, 0x0d, 0x42, 0xa7, 0x26, 0x5c, 0x7e, 0x1e, 0x53, 0x94, 0xcf,
            0xcd, 0xc6, 0x20, 0xca, 0x14, 0x83, 0x14, 0x44, 0x8a, 0x38, 0x20, 0xf2, 0xea, 0xcb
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
      0xe5,
      0x95,
      0x4a,
      0x02,
      0xc7,
      0x74,
      0x8d,
      0x0b,
      0x41,
      0x9c,
      0x87,
      0x78,
      0xda,
      0xd5,
      0x27
    ] => Some((
      953,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x61, 0xe1, 0x5d, 0x73, 0xac, 0x57, 0xb3, 0x26, 0x4f, 0x61, 0x03, 0x10, 0x9e, 0x61, 0x1e, 0x72, 0xda, 0xee,
            0xaf, 0x25, 0x30, 0x55, 0x00, 0x78, 0x4e, 0xdc, 0x8e, 0x58, 0xb6, 0xe1, 0x58, 0xfd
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
      0x05,
      0xc0,
      0x50,
      0x5f,
      0xbc,
      0x6a,
      0x5a,
      0x06,
      0xe1,
      0x32,
      0x44,
      0x86,
      0x03,
      0xe3,
      0x58
    ] => Some((
      954,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7a, 0xc7, 0x19, 0x73, 0xf3, 0x0c, 0xf3, 0xd0, 0xbb, 0x4a, 0x05, 0xb1, 0x06, 0x63, 0x2d, 0x16, 0x39, 0x1b,
            0xb0, 0x85, 0xf2, 0x76, 0xc7, 0xa6, 0x30, 0x15, 0x17, 0x8f, 0x9d, 0xef, 0x74, 0x7d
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
      0x2c,
      0x38,
      0x40,
      0x23,
      0xbb,
      0x61,
      0xee,
      0xa0,
      0x3a,
      0x5b,
      0xcf,
      0x25,
      0x91,
      0x38,
      0x1f,
      0x4e
    ] => Some((
      955,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe8, 0xc1, 0x71, 0x65, 0x7b, 0x33, 0x31, 0x06, 0x0c, 0x57, 0xf9, 0x27, 0xc8, 0x89, 0xf0, 0x12, 0x9d, 0xa5,
            0x0a, 0x95, 0x09, 0xca, 0xab, 0xa4, 0xd1, 0x12, 0x7b, 0xdb, 0x2d, 0xe5, 0xc1, 0xac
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
      0x6a,
      0x3f,
      0x77,
      0xa9,
      0xee,
      0x59,
      0x9a,
      0xf3,
      0x57,
      0x69,
      0xff,
      0xd6,
      0x33,
      0x4d,
      0xed,
      0x76
    ] => Some((
      956,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9c, 0xbd, 0xa4, 0xaa, 0xbc, 0x10, 0x95, 0x9c, 0x4e, 0xce, 0xfd, 0x23, 0x8f, 0x91, 0xed, 0xb2, 0xa3, 0xd8,
            0xed, 0xa4, 0x3b, 0x3f, 0x6a, 0x64, 0xaf, 0xa9, 0xbc, 0x72, 0x0e, 0xae, 0xd0, 0x00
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
      0x66,
      0xbd,
      0x25,
      0x45,
      0xde,
      0x5d,
      0xe8,
      0xc6,
      0xd9,
      0x4b,
      0x98,
      0xe7,
      0x19,
      0x52,
      0x8b,
      0x36
    ] => Some((
      957,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb3, 0xc3, 0xc9, 0x7f, 0xbe, 0x65, 0x29, 0x84, 0x32, 0x0c, 0x30, 0x94, 0xac, 0xa3, 0xaf, 0xc1, 0x8c, 0xb1,
            0xf7, 0x37, 0x97, 0x71, 0xa1, 0x2a, 0x63, 0xe3, 0xf8, 0xf5, 0x0e, 0xf0, 0xf9, 0x28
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
      0x61,
      0x98,
      0x6d,
      0x98,
      0x04,
      0x99,
      0x0e,
      0x03,
      0x88,
      0x0f,
      0xef,
      0xbb,
      0xcf,
      0x48,
      0x92,
      0x54
    ] => Some((
      958,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6c, 0xff, 0xb0, 0xb4, 0x0f, 0xa9, 0xa7, 0xa2, 0x62, 0x37, 0xc9, 0x66, 0xa1, 0x3e, 0x62, 0xb9, 0xfc, 0xa4,
            0xbc, 0x40, 0x83, 0x52, 0xbe, 0x37, 0xdf, 0xd5, 0xa7, 0xce, 0x8f, 0x7f, 0xea, 0x7e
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
      0xb8,
      0xce,
      0x22,
      0x7b,
      0x1a,
      0x70,
      0x71,
      0x35,
      0x8a,
      0x49,
      0x09,
      0x54,
      0x58,
      0x40,
      0x48,
      0x4f
    ] => Some((
      959,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb7, 0xa2, 0x25, 0x2c, 0x87, 0x59, 0x4e, 0xaa, 0x4f, 0xc1, 0x62, 0xa9, 0x55, 0x3b, 0x61, 0x8b, 0xcf, 0xcf,
            0xdf, 0x90, 0x64, 0x07, 0xf6, 0x8f, 0x19, 0x13, 0x30, 0xd5, 0xe3, 0xdc, 0xeb, 0x61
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
    928 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::physics::CollisionSphere::ctor_d0b87251d8(
        receiver as *mut crate::native::client::graphics::physics::CollisionSphere,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    929 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::physics::CollisionThreePointPlane::ctor_14d878abd8(
        receiver as *mut crate::native::client::graphics::physics::CollisionThreePointPlane,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    930 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::physics::ConstraintAttract::ctor_d3a033d168(
        receiver as *mut crate::native::client::graphics::physics::ConstraintAttract,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    931 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::physics::ConstraintBase::dtor_35b17aa5f4(
        receiver as *mut crate::native::client::graphics::physics::ConstraintBase,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    932 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::physics::ConstraintBase::reset_skeleton_f03c668784(
        receiver as *mut crate::native::client::graphics::physics::ConstraintBase,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    933 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::physics::ConstraintBase::set_skeleton_f08b9a0454(
        receiver as *mut crate::native::client::graphics::physics::ConstraintBase,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::render::Skeleton
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    934 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::physics::ConstraintPin::ctor_af8fbf4813(
        receiver as *mut crate::native::client::graphics::physics::ConstraintPin,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    935 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::physics::ConstraintSpring::ctor_c0bdedee29(
        receiver as *mut crate::native::client::graphics::physics::ConstraintSpring,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    936 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::post_effect::PostEffectColorFilterDarkBlend::update_lut_c36c0f1cce(
        receiver as *mut crate::native::client::graphics::post_effect::PostEffectColorFilterDarkBlend,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    937 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::graphics::post_effect::PostEffectManager::instance_f35531e0bd(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    938 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::post_effect::PostEffectPart::draw_fbf300b8dc(
        receiver as *mut crate::native::client::graphics::post_effect::PostEffectPart,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    939 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::post_effect::PostEffectPart::is_valid_23889f21cc(
        receiver as *mut crate::native::client::graphics::post_effect::PostEffectPart,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    940 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::post_effect::PostEffectPart::resolve_46ada289c6(
        receiver as *mut crate::native::client::graphics::post_effect::PostEffectPart,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    941 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::graphics::post_effect::PostEffectResources::instance_4132fa1138(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    942 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::graphics::primitive::Release::instance_d2d11561fa(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    943 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::ReferencedClassBase::cleanup_de3f0502f5(
        receiver as *mut crate::native::client::graphics::ReferencedClassBase,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    944 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::ReferencedClassBase::dec_ref_92529a1195(
        receiver as *mut crate::native::client::graphics::ReferencedClassBase,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    945 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::ReferencedClassBase::dtor_3274c71b11(
        receiver as *mut crate::native::client::graphics::ReferencedClassBase,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    946 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::ReferencedClassBase::inc_ref_024ac1d59f(
        receiver as *mut crate::native::client::graphics::ReferencedClassBase,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    947 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::graphics::render::GraphicsConfig::instance_68ca36df76(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    948 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::render::Model::model_draw_init_5c3e82f208(
        receiver as *mut crate::native::client::graphics::render::Model,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::resource::handle::ModelResourceHandle,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::graphics::render::model_renderer_members::Callback,
        (check(args, 2, 11, 8)?) as *mut crate::native::client::graphics::render::model_renderer_members::Callback
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    949 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::render::ModelRenderer::on_render_material_2913f06f02(
        receiver as *mut crate::native::client::graphics::render::ModelRenderer,
        context,
        (check(args, 0, 11, 8)?)
          as *mut crate::native::client::graphics::render::model_renderer_members::OnRenderMaterialParams2,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::graphics::render::Material,
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    950 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::graphics::render::OffscreenRenderingManager::instance_8308708c87(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    951 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::render::RenderTargetManager::get_chara_view_texture_2154bbbb47(
        receiver as *mut crate::native::client::graphics::render::RenderTargetManager,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    952 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::graphics::render::RenderTargetManager::instance_3406fd02f1(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    953 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::render::Skeleton::finish_animation_97e5954a02(
        receiver as *mut crate::native::client::graphics::render::Skeleton,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    954 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::graphics::render::Skeleton::sorted_skeleton_count_7c05c0505f(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    955 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::graphics::render::Skeleton::sorted_skeletons_2c384023bb(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    956 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::render::Skeleton::update_animations_6a3f77a9ee(
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::render::Skeleton,
        f32::from_bits((check(args, 1, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    957 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::render::SkeletonHelper::sync_model_space_poses_66bd2545de(
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::render::Skeleton
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    958 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::render::SkeletonUpdater::append_skeleton_61986d9804(
        receiver as *mut crate::native::client::graphics::render::SkeletonUpdater,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::render::Skeleton
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    959 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::graphics::render::SkeletonUpdater::instance_b8ce227b1a(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
