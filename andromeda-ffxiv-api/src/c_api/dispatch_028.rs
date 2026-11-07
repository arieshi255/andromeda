use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xf8,
      0xc8,
      0x17,
      0x65,
      0x8d,
      0xb1,
      0x6d,
      0xaf,
      0x9b,
      0xc8,
      0x02,
      0xd5,
      0x85,
      0x90,
      0xae,
      0x01
    ] => Some((
      896,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8c, 0x3a, 0x57, 0xf0, 0xc3, 0x40, 0x38, 0x3e, 0xb0, 0x3d, 0xeb, 0x60, 0x9a, 0x7a, 0xc1, 0x15, 0xa8, 0xbe,
            0x47, 0xe4, 0x82, 0xa8, 0x4c, 0x79, 0x49, 0x13, 0x13, 0x3e, 0x29, 0xfc, 0xd3, 0xc0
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
      0x71,
      0xaf,
      0xda,
      0xc6,
      0x22,
      0x88,
      0xc0,
      0x3f,
      0x71,
      0x05,
      0xd9,
      0x9c,
      0xa2,
      0x69,
      0xd5,
      0xa7
    ] => Some((
      897,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x90, 0xa2, 0x24, 0x64, 0x72, 0x97, 0x1e, 0x81, 0x9f, 0x7f, 0x9c, 0x2c, 0x2d, 0xda, 0x24, 0x22, 0xd6, 0x91,
            0xd5, 0x34, 0x8c, 0xd8, 0x0e, 0x73, 0x15, 0x8e, 0x86, 0x1d, 0x7a, 0x76, 0x15, 0x62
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
      0x6d,
      0xab,
      0x33,
      0xea,
      0x76,
      0x18,
      0x32,
      0xa1,
      0xd0,
      0xd0,
      0xc4,
      0x77,
      0x39,
      0xf4,
      0x2f,
      0xc7
    ] => Some((
      898,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xaa, 0x90, 0x1e, 0xdd, 0xac, 0x09, 0x78, 0x07, 0x51, 0xe6, 0xac, 0xba, 0x80, 0x39, 0xe2, 0x6d, 0xca, 0xc4,
            0xaf, 0xd3, 0x77, 0xf6, 0x4f, 0x8f, 0x94, 0x75, 0x6c, 0x07, 0x9b, 0x04, 0xe0, 0xc5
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
      0x68,
      0x4b,
      0x0a,
      0xf8,
      0xda,
      0x55,
      0x1d,
      0x05,
      0x7b,
      0x71,
      0x52,
      0x7a,
      0x0d,
      0x9a,
      0xb7,
      0x6f
    ] => Some((
      899,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x24, 0x7a, 0x8f, 0x61, 0x41, 0xad, 0x6a, 0xce, 0xa9, 0xc4, 0x90, 0x14, 0x31, 0x98, 0xc3, 0xd8, 0xa5, 0xdc,
            0x6c, 0x02, 0xaf, 0x72, 0xa1, 0x12, 0xbc, 0xdb, 0x33, 0x1e, 0x38, 0x5d, 0x5c, 0x41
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
      0x6a,
      0x84,
      0xa7,
      0x79,
      0x49,
      0xc9,
      0xf0,
      0x3e,
      0xae,
      0xbb,
      0x67,
      0x90,
      0x85,
      0x84,
      0x3c,
      0x77
    ] => Some((
      900,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0d, 0xed, 0x82, 0x75, 0xac, 0x2c, 0x0c, 0xf2, 0xaa, 0x2b, 0x7c, 0xa1, 0xa2, 0xb4, 0x6c, 0xdc, 0x28, 0xfa,
            0xf4, 0xe8, 0xec, 0x0a, 0x66, 0x6d, 0xc3, 0xb2, 0x27, 0xe4, 0xb9, 0xb8, 0x50, 0xc4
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
      0x19,
      0x98,
      0xb5,
      0xc4,
      0x78,
      0x8e,
      0x9b,
      0x2e,
      0x87,
      0xde,
      0x75,
      0x76,
      0xab,
      0x2a,
      0x21,
      0xa9
    ] => Some((
      901,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x05, 0x1f, 0xd9, 0x33, 0x18, 0xba, 0xc7, 0xdc, 0x24, 0xe4, 0xf9, 0x84, 0x69, 0xa2, 0x5a, 0x57, 0x83, 0x86,
            0x97, 0x54, 0x6d, 0x38, 0xe8, 0xea, 0x94, 0xb9, 0x85, 0x90, 0x88, 0x57, 0x9c, 0x3a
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
      0xc3,
      0xae,
      0xb7,
      0x69,
      0x2a,
      0x7c,
      0x9a,
      0x86,
      0x12,
      0xad,
      0x82,
      0x20,
      0xe7,
      0x9b,
      0x3f,
      0xa7
    ] => Some((
      902,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xeb, 0xe3, 0x7a, 0xdc, 0x54, 0xb5, 0x57, 0xf0, 0xe4, 0xe6, 0x53, 0x9b, 0x0a, 0x2e, 0x0f, 0xf1, 0xb0, 0x9b,
            0xda, 0x22, 0xbb, 0x2d, 0x2c, 0x7c, 0x24, 0x9b, 0x61, 0x43, 0x78, 0x2e, 0xb0, 0x79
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
      0x0c,
      0x96,
      0x94,
      0x7f,
      0x28,
      0x8a,
      0xb6,
      0x13,
      0x7a,
      0xdc,
      0xb4,
      0x31,
      0xa4,
      0x4d,
      0x13,
      0x4c
    ] => Some((
      903,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4c, 0x3d, 0xe1, 0xbc, 0x36, 0xef, 0x75, 0x7e, 0xa4, 0x10, 0x3f, 0xfc, 0xe1, 0xdf, 0x6d, 0xcc, 0xdc, 0x5b,
            0x51, 0x21, 0xc7, 0x79, 0x1e, 0xe2, 0x2f, 0x19, 0x8e, 0x84, 0xc4, 0xc2, 0x99, 0x81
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
      0xa3,
      0xd6,
      0xf6,
      0x03,
      0xc6,
      0x38,
      0x6d,
      0xb3,
      0x27,
      0x2e,
      0x6e,
      0x3f,
      0xf0,
      0x36,
      0x6c,
      0xdb
    ] => Some((
      904,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x06, 0x74, 0x6d, 0x97, 0x55, 0x85, 0xc6, 0x88, 0xe2, 0xe6, 0x68, 0xea, 0x94, 0xf5, 0x6e, 0x71, 0x66, 0xb4,
            0x16, 0x46, 0x3d, 0xba, 0x20, 0x8e, 0x38, 0x7a, 0x96, 0x98, 0x61, 0xf7, 0x93, 0x3f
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
      0x01,
      0x15,
      0x7e,
      0x28,
      0xa1,
      0x67,
      0xf0,
      0x79,
      0x33,
      0xee,
      0x0a,
      0x87,
      0x7c,
      0xd6,
      0x53,
      0xcc
    ] => Some((
      905,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa8, 0xf3, 0x80, 0x67, 0xe7, 0x82, 0x63, 0x36, 0x4e, 0xc4, 0x2d, 0xe0, 0xb0, 0xb8, 0x35, 0xca, 0x3b, 0x7e,
            0x62, 0xd5, 0x09, 0x1c, 0xfd, 0x4d, 0x47, 0x60, 0x97, 0x2f, 0xdb, 0x15, 0x91, 0x80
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
      0xb5,
      0xe3,
      0x34,
      0xa1,
      0x2a,
      0x2d,
      0x0f,
      0xe0,
      0x29,
      0xb8,
      0xae,
      0x7a,
      0xe8,
      0xb9,
      0x78
    ] => Some((
      906,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa6, 0x95, 0x1a, 0x33, 0x76, 0xa2, 0x3a, 0x15, 0x3c, 0x23, 0xef, 0x89, 0x05, 0x20, 0xb4, 0x35, 0x73, 0x83,
            0xb9, 0x21, 0x3f, 0x9c, 0xf1, 0x0e, 0xbb, 0xac, 0x48, 0xef, 0x60, 0xe1, 0x8c, 0x28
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
      0x67,
      0xe7,
      0x60,
      0xbb,
      0xe8,
      0x54,
      0x3e,
      0x6a,
      0x7e,
      0x7b,
      0x00,
      0x2e,
      0xa4,
      0x2d,
      0x67,
      0xee
    ] => Some((
      907,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf7, 0x24, 0xa5, 0xb3, 0x4a, 0xb6, 0xc7, 0x93, 0xd3, 0xc5, 0x19, 0xd6, 0xd4, 0x8b, 0x57, 0xcf, 0xe7, 0x5c,
            0x75, 0x77, 0x42, 0x01, 0x18, 0x2e, 0x5b, 0x8b, 0x26, 0xcd, 0xa8, 0x3f, 0xdf, 0x06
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
      0x3a,
      0x9a,
      0x67,
      0x35,
      0x07,
      0x9c,
      0x88,
      0xd4,
      0x5e,
      0x79,
      0x67,
      0xf5,
      0x8b,
      0x8c,
      0x2c,
      0x70
    ] => Some((
      908,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x40, 0x63, 0x33, 0xbe, 0x34, 0x60, 0xcd, 0xaf, 0x83, 0x7b, 0x61, 0x35, 0x9d, 0x64, 0x0c, 0x2e, 0x96, 0xf4,
            0x62, 0x60, 0x91, 0x77, 0xe0, 0xf4, 0x96, 0xd3, 0x78, 0xee, 0x71, 0x36, 0xfd, 0x9d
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
      0xd4,
      0xc6,
      0x69,
      0xfb,
      0xe0,
      0xea,
      0x0d,
      0x4f,
      0xf0,
      0x55,
      0x43,
      0x97,
      0x9f,
      0x1a,
      0x00,
      0xb4
    ] => Some((
      909,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x00, 0xf4, 0xdf, 0x07, 0x41, 0x33, 0xb6, 0xe5, 0x1b, 0xfd, 0xed, 0x25, 0x8a, 0x4b, 0xde, 0xe8, 0xec, 0x72,
            0x40, 0x3f, 0xa6, 0x43, 0x93, 0x9e, 0x09, 0x93, 0x22, 0xf8, 0x99, 0xda, 0x3b, 0x0f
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
      0xce,
      0xd5,
      0x61,
      0x6f,
      0xcf,
      0x4b,
      0x17,
      0x36,
      0x3a,
      0xcd,
      0x2e,
      0x6a,
      0xf9,
      0xc8,
      0xa5,
      0x2e
    ] => Some((
      910,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x55, 0xe1, 0xfb, 0x52, 0x6c, 0xf7, 0x1a, 0xcf, 0xed, 0x0a, 0xec, 0xac, 0x01, 0xa7, 0xe9, 0x9f, 0x46, 0xa5,
            0x56, 0x25, 0xbf, 0x10, 0xd3, 0x66, 0x77, 0x53, 0x73, 0xfe, 0x85, 0xe0, 0x85, 0x5f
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
      0xda,
      0xa8,
      0x20,
      0x67,
      0xc8,
      0x8f,
      0x55,
      0x84,
      0xa5,
      0x92,
      0xd7,
      0xe8,
      0x0e,
      0x23,
      0x89,
      0xc0
    ] => Some((
      911,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfe, 0x54, 0x13, 0xa8, 0xd8, 0xce, 0x16, 0x5c, 0xcf, 0x16, 0x40, 0x75, 0xd4, 0x65, 0x9c, 0x00, 0x00, 0xd7,
            0x9c, 0xc5, 0x38, 0xad, 0xb7, 0x53, 0xff, 0x0a, 0xa0, 0xd6, 0x68, 0xb7, 0x7e, 0x19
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
      0x2b,
      0xf3,
      0x90,
      0x97,
      0x6f,
      0x9a,
      0x87,
      0xe4,
      0x87,
      0x6b,
      0x58,
      0x3a,
      0x8d,
      0x79,
      0x9c,
      0x20
    ] => Some((
      912,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8b, 0x5c, 0xdd, 0x63, 0xb5, 0x07, 0x43, 0x3a, 0xf1, 0x08, 0xde, 0xd4, 0x04, 0x3c, 0xbd, 0x22, 0x3c, 0xc6,
            0x7d, 0xac, 0xcf, 0xae, 0x82, 0x2b, 0xd0, 0x40, 0x0d, 0x79, 0x06, 0x9c, 0x62, 0x74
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
      0x1f,
      0x79,
      0xd6,
      0x21,
      0x61,
      0x9c,
      0x51,
      0xbf,
      0x01,
      0xb0,
      0xbd,
      0x26,
      0x85,
      0xb8,
      0x29,
      0x49
    ] => Some((
      913,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf0, 0x6e, 0x2f, 0x60, 0xab, 0x84, 0xfa, 0x82, 0xc3, 0x4a, 0x31, 0xa3, 0x09, 0xcf, 0xb8, 0x2f, 0x24, 0x2b,
            0xca, 0x19, 0x27, 0xce, 0x0a, 0xbf, 0xba, 0xa2, 0xb7, 0xbe, 0xbd, 0x30, 0xeb, 0xd6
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
      0xf3,
      0xa0,
      0x68,
      0x2c,
      0x58,
      0xac,
      0xf5,
      0x62,
      0x30,
      0x62,
      0x89,
      0x36,
      0xbe,
      0x9a,
      0x76
    ] => Some((
      914,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x34, 0xc3, 0xa7, 0xfe, 0xed, 0x05, 0xd1, 0x1f, 0x28, 0x94, 0x61, 0x42, 0xe8, 0x9a, 0x69, 0x22, 0x49, 0xa6,
            0xa5, 0x9f, 0x6a, 0x14, 0xe0, 0x7c, 0xe0, 0x89, 0x66, 0x27, 0xbc, 0xc4, 0x48, 0x4c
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
      0xd5,
      0x11,
      0xf8,
      0xde,
      0x78,
      0xf0,
      0xf4,
      0x83,
      0x0c,
      0xf5,
      0x3b,
      0x9a,
      0x84,
      0x96,
      0xaf,
      0x31
    ] => Some((
      915,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x21, 0xa1, 0x3a, 0x2b, 0x59, 0xcd, 0x2c, 0xed, 0xdf, 0x06, 0x54, 0x13, 0xf6, 0x67, 0x3f, 0xdd, 0x56, 0x84,
            0xfa, 0x2d, 0x60, 0x85, 0xe3, 0x07, 0x02, 0xbb, 0xd8, 0xb9, 0xd3, 0xd5, 0xf7, 0x0a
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
      0x02,
      0x43,
      0xf6,
      0xaa,
      0xb9,
      0x85,
      0xec,
      0xa3,
      0xa9,
      0x87,
      0x63,
      0x96,
      0xfc,
      0x0f,
      0xa7,
      0x1a
    ] => Some((
      916,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x31, 0x91, 0xf4, 0x8d, 0xd8, 0x35, 0xaf, 0x15, 0x09, 0x0f, 0x76, 0xc0, 0xdc, 0x26, 0x0b, 0x33, 0xc0, 0xe3,
            0x0a, 0xde, 0x32, 0xa0, 0xb2, 0xe6, 0x99, 0xfc, 0xa8, 0x28, 0x5d, 0xce, 0x47, 0xa8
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
      0x97,
      0x58,
      0xda,
      0x97,
      0x1e,
      0xe9,
      0x6c,
      0x5c,
      0x3c,
      0xe7,
      0x4a,
      0x4b,
      0xb5,
      0xa5,
      0xa4,
      0x7c
    ] => Some((
      917,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe0, 0xfa, 0x38, 0x2f, 0x4c, 0x30, 0x65, 0xff, 0xc2, 0x98, 0xec, 0xeb, 0x99, 0x01, 0x62, 0x48, 0x3a, 0x5d,
            0xc8, 0x7c, 0xc2, 0xb1, 0x8c, 0x00, 0xd3, 0x49, 0x83, 0x53, 0x81, 0x29, 0x0c, 0x27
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
      0xf4,
      0x6f,
      0xe4,
      0x2f,
      0x7d,
      0x5a,
      0x5b,
      0xa6,
      0x3b,
      0x05,
      0xf4,
      0x98,
      0x87,
      0xfc,
      0x57,
      0x26
    ] => Some((
      918,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xca, 0x25, 0xd7, 0x13, 0x0f, 0x0e, 0x15, 0xfd, 0x9a, 0xfd, 0x9d, 0x4b, 0xb7, 0x56, 0x52, 0xdb, 0xe6, 0x29,
            0xa3, 0x1d, 0xdd, 0x8a, 0xd0, 0x30, 0x16, 0xb0, 0x9b, 0xe2, 0x73, 0xf2, 0xc2, 0xd7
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
      0x3b,
      0x5f,
      0x7a,
      0x06,
      0xcb,
      0x05,
      0xbe,
      0x46,
      0x86,
      0x21,
      0xe6,
      0x8d,
      0xbe,
      0xea,
      0x51,
      0x84
    ] => Some((
      919,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7b, 0xa2, 0x4d, 0xf3, 0xca, 0x87, 0x6e, 0xca, 0xdf, 0x37, 0xbd, 0x29, 0xa7, 0xfb, 0x68, 0x71, 0x7f, 0x54,
            0x09, 0x91, 0x2d, 0x30, 0xfd, 0xe2, 0x30, 0x02, 0x11, 0xe2, 0x3d, 0x38, 0xb5, 0xaf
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
      0x53,
      0x76,
      0xce,
      0x1d,
      0xf5,
      0xb7,
      0x7b,
      0x4d,
      0x7e,
      0x94,
      0xaa,
      0x82,
      0x6c,
      0x56,
      0xb1,
      0xa2
    ] => Some((
      920,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3a, 0x7c, 0xe5, 0xe6, 0xe8, 0xeb, 0xdd, 0x2c, 0x0f, 0xe6, 0x8a, 0x93, 0x0c, 0x52, 0x96, 0xd2, 0x68, 0xa1,
            0x38, 0x7a, 0xf4, 0x5c, 0x06, 0xbf, 0x6e, 0xcb, 0x93, 0xac, 0xc6, 0xa1, 0xf1, 0x6e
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
      0xb9,
      0x35,
      0x96,
      0xe2,
      0x47,
      0xc1,
      0x61,
      0xe2,
      0x31,
      0xda,
      0x05,
      0x09,
      0x5b,
      0x98,
      0x2d,
      0x59
    ] => Some((
      921,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x13, 0x5c, 0x76, 0xdc, 0x0b, 0x14, 0x72, 0x6b, 0xd8, 0x3c, 0x80, 0xe9, 0x42, 0x76, 0x8c, 0x7c, 0xc7, 0x92,
            0x0e, 0xdb, 0x30, 0x98, 0xcf, 0xa9, 0x1e, 0xdd, 0x6a, 0x52, 0x74, 0xbe, 0xf5, 0x2c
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
      0x16,
      0x21,
      0x4e,
      0x0e,
      0x4f,
      0x1e,
      0x45,
      0xcb,
      0x75,
      0x18,
      0xe9,
      0xc8,
      0x85,
      0x45,
      0x13,
      0x32
    ] => Some((
      922,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9c, 0xfe, 0x25, 0x89, 0xd4, 0x6d, 0x1b, 0x42, 0xd4, 0xd1, 0x85, 0xbe, 0x13, 0x48, 0xe7, 0xbe, 0xc1, 0x87,
            0x3a, 0xd4, 0x1c, 0x62, 0x21, 0x97, 0xd4, 0x5d, 0xf5, 0x36, 0x63, 0x54, 0x52, 0x2b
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
      0xcf,
      0x98,
      0xe4,
      0x1a,
      0x19,
      0xc0,
      0x90,
      0xda,
      0x1c,
      0x45,
      0x30,
      0x48,
      0x2b,
      0x75,
      0x2a,
      0x0f
    ] => Some((
      923,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe8, 0xdb, 0x68, 0x4e, 0xd9, 0x74, 0x7d, 0x25, 0x8d, 0x0b, 0x00, 0x95, 0xc8, 0x99, 0xd9, 0x55, 0xfe, 0x4a,
            0x21, 0xc1, 0x81, 0x61, 0x45, 0x83, 0x63, 0x2e, 0xe3, 0x79, 0x14, 0xe5, 0x7d, 0xa2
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
      0x04,
      0xc5,
      0xcc,
      0x4b,
      0x6d,
      0x86,
      0x8d,
      0x94,
      0x8b,
      0x72,
      0xc3,
      0x61,
      0x98,
      0x25,
      0x71,
      0x17
    ] => Some((
      924,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2a, 0x63, 0x1a, 0xf2, 0x14, 0xf7, 0x1d, 0x76, 0x0f, 0xcc, 0x79, 0x69, 0x34, 0x9b, 0x00, 0xa9, 0xe9, 0x4d,
            0xcd, 0x03, 0xde, 0x97, 0x9c, 0x81, 0x79, 0x30, 0x73, 0x8b, 0x4c, 0xf6, 0x0e, 0xc1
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
      0x32,
      0x7f,
      0xe0,
      0xcf,
      0xce,
      0xe8,
      0xa5,
      0x3c,
      0x3f,
      0xa8,
      0x0f,
      0x42,
      0x64,
      0x01,
      0x31,
      0x29
    ] => Some((
      925,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe3, 0xfd, 0x85, 0xb8, 0x53, 0x61, 0xd5, 0xc7, 0xac, 0x76, 0x4b, 0x17, 0x80, 0x51, 0xc2, 0x16, 0x21, 0x70,
            0x34, 0xfc, 0xa6, 0xc8, 0x81, 0xa2, 0xe5, 0x70, 0xad, 0x7c, 0xb2, 0x41, 0xd7, 0xf1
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
      0xab,
      0x92,
      0x36,
      0x5d,
      0x88,
      0x14,
      0xf2,
      0x33,
      0xe8,
      0xbc,
      0x1f,
      0x98,
      0xce,
      0x25,
      0x91,
      0xa3
    ] => Some((
      926,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb3, 0xa5, 0x8b, 0x9b, 0xb5, 0x99, 0x2b, 0x15, 0x24, 0x9d, 0x98, 0x54, 0x67, 0xc7, 0xb8, 0xff, 0xf6, 0x84,
            0x7d, 0xb2, 0xb1, 0x31, 0x87, 0x11, 0xac, 0x1d, 0x38, 0xf8, 0x2a, 0xab, 0x46, 0x89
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
      0x00,
      0x3d,
      0xfd,
      0x3f,
      0x2a,
      0xd1,
      0x1c,
      0xf1,
      0xfc,
      0xf4,
      0xb5,
      0x99,
      0x88,
      0x72,
      0x6b
    ] => Some((
      927,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf1, 0x0a, 0xc2, 0x0d, 0xe9, 0xfc, 0xaf, 0x9a, 0x5a, 0x97, 0x0e, 0xa9, 0x3b, 0x1d, 0x7c, 0xf5, 0xce, 0x78,
            0x8d, 0x92, 0xe2, 0x53, 0xce, 0x72, 0x12, 0x2a, 0x1b, 0xa6, 0x3d, 0x07, 0x08, 0x77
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
    896 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::Texture::get_row_pitch_f8c817658d(
        receiver as *mut crate::native::client::graphics::kernel::Texture,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    897 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::Texture::inc_ref_71afdac622(
        receiver as *mut crate::native::client::graphics::kernel::Texture,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    898 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::Texture::initialize_contents_6dab33ea76(
        receiver as *mut crate::native::client::graphics::kernel::Texture,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    899 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::Texture::map2d_684b0af8da(
        receiver as *mut crate::native::client::graphics::kernel::Texture,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::graphics::kernel::TextureMapResult
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    900 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::Texture::map2d_array_6a84a77949(
        receiver as *mut crate::native::client::graphics::kernel::Texture,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 11, 8)?) as *mut crate::native::client::graphics::kernel::TextureMapResult
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    901 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::Texture::map3d_1998b5c478(
        receiver as *mut crate::native::client::graphics::kernel::Texture,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::graphics::kernel::TextureMapResult
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    902 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::Texture::map_cube_c3aeb7692a(
        receiver as *mut crate::native::client::graphics::kernel::Texture,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 11, 8)?) as *mut crate::native::client::graphics::kernel::TextureMapResult
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    903 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::Texture::map_cube_array_0c96947f28(
        receiver as *mut crate::native::client::graphics::kernel::Texture,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 5, 32)?) as u32,
        (check(args, 3, 11, 8)?) as *mut crate::native::client::graphics::kernel::TextureMapResult
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    904 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::Texture::unmap2d_a3d6f603c6(
        receiver as *mut crate::native::client::graphics::kernel::Texture,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    905 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::Texture::unmap2d_array_01157e28a1(
        receiver as *mut crate::native::client::graphics::kernel::Texture,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    906 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::Texture::unmap3d_adb5e334a1(
        receiver as *mut crate::native::client::graphics::kernel::Texture,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    907 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::Texture::unmap_cube_67e760bbe8(
        receiver as *mut crate::native::client::graphics::kernel::Texture,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    908 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::Texture::unmap_cube_array_3a9a673507(
        receiver as *mut crate::native::client::graphics::kernel::Texture,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    909 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::physics::BonePhysicsModule::create_job_data_d4c669fbe0(
        receiver as *mut crate::native::client::graphics::physics::BonePhysicsModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::physics::BonePhysicsUpdater
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    910 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::graphics::physics::BonePhysicsModule::get_force_override_simulation_time_ced5616fcf(
          context
        )
        .map_err(context_status)?
        .map_or(value(VALUE_ADDRESS, 0), |address| {
          value(VALUE_ADDRESS, address.address())
        })
      )
    }
    911 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::physics::BonePhysicsModule::get_simulation_time_inv_daa82067c8(
        receiver as *mut crate::native::client::graphics::physics::BonePhysicsModule,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    912 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::physics::BonePhysicsModule::get_simulation_time_2bf390976f(
        receiver as *mut crate::native::client::graphics::physics::BonePhysicsModule,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    913 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::physics::BonePhysicsModule::initialize_1f79d62161(
        receiver as *mut crate::native::client::graphics::physics::BonePhysicsModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::render::Skeleton
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    914 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::physics::BonePhysicsModule::load_a3f3a0682c(
        receiver as *mut crate::native::client::graphics::physics::BonePhysicsModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::resource::handle::BonePhysicsResourceHandle,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    915 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::physics::BonePhysicsUpdater::bone_simulator_task_d511f8de78(
        receiver as *mut crate::native::client::graphics::physics::BonePhysicsUpdater,
        context,
        (check(args, 0, 11, 8)?)
          as *mut crate::native::client::graphics::physics::bone_physics_updater_members::UpdateBoneSimulatorJobData
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    916 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::physics::BonePhysicsUpdater::collision_object_task_0243f6aab9(
        receiver as *mut crate::native::client::graphics::physics::BonePhysicsUpdater,
        context,
        (check(args, 0, 11, 8)?)
          as *mut crate::native::client::graphics::physics::bone_physics_updater_members::CollisionObjectJobData
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    917 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::physics::BoneSimulator::clear_skeleton_9758da971e(
        receiver as *mut crate::native::client::graphics::physics::BoneSimulator,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    918 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::physics::BoneSimulator::ctor_f46fe42f7d(
        receiver as *mut crate::native::client::graphics::physics::BoneSimulator,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    919 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::physics::BoneSimulator::dtor_3b5f7a06cb(
        receiver as *mut crate::native::client::graphics::physics::BoneSimulator,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    920 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::physics::BoneSimulator::finalizer_5376ce1df5(
        receiver as *mut crate::native::client::graphics::physics::BoneSimulator,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    921 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::physics::BoneSimulator::reset_b93596e247(
        receiver as *mut crate::native::client::graphics::physics::BoneSimulator,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    922 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::physics::BoneSimulator::set_skeleton_16214e0e4f(
        receiver as *mut crate::native::client::graphics::physics::BoneSimulator,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::render::Skeleton
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    923 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::physics::BoneSimulator::update_cf98e41a19(
        receiver as *mut crate::native::client::graphics::physics::BoneSimulator,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::physics::BonePhysicsModule
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    924 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::physics::BoneSimulator::update_without_integration_04c5cc4b6d(
        receiver as *mut crate::native::client::graphics::physics::BoneSimulator,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::physics::BonePhysicsModule
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    925 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::physics::CollisionCapsule::ctor_327fe0cfce(
        receiver as *mut crate::native::client::graphics::physics::CollisionCapsule,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    926 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::physics::CollisionEllipsoid::ctor_ab92365d88(
        receiver as *mut crate::native::client::graphics::physics::CollisionEllipsoid,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    927 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::physics::CollisionNormalPlane::ctor_2b003dfd3f(
        receiver as *mut crate::native::client::graphics::physics::CollisionNormalPlane,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
