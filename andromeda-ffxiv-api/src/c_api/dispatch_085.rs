use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x43,
      0x89,
      0x46,
      0xfd,
      0x9b,
      0xae,
      0x2c,
      0x02,
      0xfa,
      0x06,
      0x7d,
      0x2e,
      0x62,
      0xe5,
      0x1c,
      0x43
    ] => Some((
      2720,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x33, 0xde, 0x13, 0xbc, 0x39, 0x91, 0x98, 0xda, 0x13, 0x45, 0xf0, 0x63, 0x87, 0xee, 0x8d, 0x8a, 0x6f, 0xe9,
            0x34, 0x26, 0xe8, 0x45, 0xc5, 0x76, 0x5e, 0xf4, 0x7e, 0xfa, 0x8c, 0xa5, 0x8c, 0x72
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
      0x4a,
      0xc7,
      0x76,
      0x13,
      0x26,
      0x37,
      0x4f,
      0xe9,
      0x1a,
      0xe1,
      0x6d,
      0xd1,
      0x54,
      0x7f,
      0x84,
      0x54
    ] => Some((
      2721,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4e, 0x3d, 0xea, 0x05, 0x40, 0x53, 0x2e, 0x0c, 0x26, 0x0a, 0x8c, 0xe5, 0xdf, 0x4c, 0x29, 0xb0, 0xbc, 0x96,
            0xf4, 0x2f, 0x0b, 0x49, 0xd2, 0x9a, 0xb4, 0x0e, 0x6f, 0xdd, 0xc8, 0x55, 0xf4, 0x8d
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
      0x85,
      0x1b,
      0xbc,
      0x7d,
      0xd7,
      0x85,
      0x00,
      0x34,
      0x1a,
      0x5b,
      0x7b,
      0x91,
      0xa1,
      0xfc,
      0xf7,
      0x4c
    ] => Some((
      2722,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfe, 0x9a, 0xd9, 0x88, 0x11, 0x2d, 0x71, 0x0d, 0xa2, 0x56, 0xcb, 0x22, 0xdc, 0x44, 0xe4, 0x0d, 0xb9, 0x37,
            0xb6, 0x9a, 0x9f, 0x82, 0xa7, 0x10, 0x04, 0x5f, 0x81, 0xa5, 0xda, 0x55, 0x53, 0xb4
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
      0x80,
      0xd3,
      0x38,
      0xfa,
      0x25,
      0x42,
      0x7e,
      0x7a,
      0x76,
      0xd9,
      0xd4,
      0x7a,
      0x68,
      0x99,
      0xb0,
      0x5d
    ] => Some((
      2723,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x72, 0xb9, 0x6b, 0x85, 0x6d, 0xeb, 0x58, 0x34, 0xd4, 0x36, 0x60, 0x91, 0x92, 0xba, 0x1b, 0x9d, 0x6b, 0xa1,
            0x65, 0x6e, 0xd6, 0xe1, 0xb0, 0x56, 0xeb, 0x09, 0xa1, 0x02, 0xf2, 0x04, 0x72, 0xd6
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
      0xd3,
      0x42,
      0x1d,
      0xf5,
      0x5c,
      0xbf,
      0x07,
      0xff,
      0x64,
      0xf8,
      0x82,
      0x7d,
      0x8b,
      0x94,
      0xe0,
      0x4b
    ] => Some((
      2724,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa7, 0xea, 0x1f, 0x03, 0xfa, 0xfa, 0x3e, 0xd8, 0xc6, 0x6f, 0x47, 0x3e, 0x77, 0x92, 0xfc, 0xc7, 0x04, 0xc8,
            0xb6, 0x00, 0x2e, 0x17, 0x0c, 0xfb, 0x8a, 0x57, 0x1d, 0x34, 0x71, 0x03, 0xf1, 0xc0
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
      0x6a,
      0x5b,
      0xf4,
      0xed,
      0xe9,
      0x11,
      0x9b,
      0x3e,
      0x05,
      0xc2,
      0xc0,
      0x41,
      0x44,
      0x28,
      0xdc,
      0x18
    ] => Some((
      2725,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd4, 0x28, 0xca, 0x62, 0x28, 0x9e, 0xf4, 0x5c, 0x5d, 0x80, 0x05, 0xda, 0x5f, 0xaa, 0xc7, 0xab, 0x78, 0x03,
            0x08, 0xe1, 0x67, 0x9d, 0x7c, 0xe3, 0x47, 0xbc, 0xa6, 0x19, 0x52, 0x75, 0xf0, 0xc6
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
      0x5b,
      0xd0,
      0xfd,
      0x77,
      0x72,
      0xc6,
      0x12,
      0xff,
      0x9d,
      0x3d,
      0x24,
      0xb7,
      0xbd,
      0x9a,
      0x4e,
      0x27
    ] => Some((
      2726,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc2, 0xe6, 0x06, 0x82, 0x4b, 0x64, 0xfc, 0x09, 0x41, 0x39, 0xd4, 0x62, 0x11, 0x8b, 0x2d, 0x97, 0xcf, 0xb7,
            0xa2, 0x9a, 0x09, 0x1e, 0xff, 0xd7, 0x43, 0x90, 0xb9, 0x49, 0x4f, 0x04, 0x2a, 0x96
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
      0x2a,
      0x30,
      0xf5,
      0x4f,
      0xca,
      0xd1,
      0x5d,
      0xc0,
      0x67,
      0x0f,
      0xeb,
      0x21,
      0xe7,
      0xd0,
      0xb6,
      0x1b
    ] => Some((
      2727,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4a, 0xa9, 0xc3, 0x17, 0xa7, 0x16, 0xcd, 0xf5, 0x81, 0x58, 0x8e, 0xcf, 0x6b, 0x64, 0xd8, 0x33, 0xa2, 0xdf,
            0x0a, 0x82, 0x7f, 0x7d, 0xd3, 0x1e, 0xee, 0x0b, 0x67, 0x1a, 0x01, 0xf5, 0xf1, 0x91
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
      0xb5,
      0xbc,
      0x5c,
      0x30,
      0xa1,
      0xb5,
      0x0f,
      0x1a,
      0x18,
      0x7d,
      0xca,
      0x07,
      0xf4,
      0x51,
      0xa8,
      0x5f
    ] => Some((
      2728,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x11, 0xdf, 0x45, 0x88, 0xca, 0x14, 0x17, 0x47, 0x9d, 0x7c, 0x9a, 0xb8, 0xf9, 0x7a, 0x35, 0xec, 0x9f, 0xae,
            0xc4, 0x0b, 0x53, 0xd6, 0x1b, 0x00, 0xad, 0x0b, 0xca, 0xc3, 0xa9, 0xa1, 0x31, 0x30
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
      0xa0,
      0x19,
      0x57,
      0xd5,
      0xd1,
      0x4d,
      0x0a,
      0x54,
      0xdc,
      0x9b,
      0x42,
      0x43,
      0x48,
      0x49,
      0x01,
      0x65
    ] => Some((
      2729,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x11, 0xa7, 0xf6, 0x4b, 0xec, 0x77, 0x57, 0x1c, 0x70, 0x2c, 0x5d, 0xb9, 0x74, 0xc3, 0x6e, 0xe0, 0x67, 0x71,
            0x91, 0x68, 0x84, 0x96, 0x96, 0xbd, 0xaa, 0x4d, 0x16, 0xed, 0x78, 0x57, 0xbd, 0xc4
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
      0x2d,
      0x34,
      0xc9,
      0xcf,
      0x01,
      0x94,
      0x11,
      0x21,
      0x39,
      0x65,
      0xe1,
      0xba,
      0xe1,
      0x19,
      0xab,
      0x79
    ] => Some((
      2730,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x83, 0x2b, 0x26, 0x16, 0xbc, 0xdb, 0x86, 0x2d, 0x7d, 0xce, 0x4b, 0xdc, 0xb0, 0x16, 0x60, 0x00, 0x96, 0x23,
            0xab, 0xfe, 0x1d, 0xa3, 0xfc, 0xa8, 0x59, 0x5a, 0x8a, 0xd7, 0x59, 0xed, 0x8d, 0x93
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
      0xa0,
      0x59,
      0x33,
      0x78,
      0xad,
      0x66,
      0x68,
      0x1e,
      0x98,
      0x8d,
      0xc6,
      0x63,
      0x6c,
      0xdc,
      0xd6,
      0x02
    ] => Some((
      2731,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb5, 0xb7, 0xdb, 0x39, 0x4d, 0xd8, 0xcc, 0xe0, 0x4f, 0xab, 0x67, 0x00, 0xe0, 0x0c, 0x6c, 0x84, 0x37, 0x10,
            0xf4, 0x3b, 0xe9, 0x33, 0x9c, 0xc1, 0xa2, 0x3b, 0x86, 0x45, 0xec, 0xb2, 0xfc, 0xe9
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
      0xd0,
      0xb8,
      0xb7,
      0x16,
      0x5a,
      0x7f,
      0xa5,
      0x6b,
      0x60,
      0x90,
      0xd1,
      0x24,
      0x06,
      0x77,
      0x6a,
      0x19
    ] => Some((
      2732,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe8, 0xda, 0x88, 0x6e, 0xe0, 0xd5, 0xef, 0x8b, 0x1f, 0x98, 0xa6, 0x07, 0xaa, 0xf4, 0x8c, 0x09, 0x92, 0xcc,
            0xe0, 0x5f, 0x1e, 0x48, 0x01, 0x1a, 0x38, 0x02, 0x82, 0x26, 0x09, 0x2f, 0x81, 0xa6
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
      0xfd,
      0xec,
      0x20,
      0x01,
      0x97,
      0x1f,
      0x6d,
      0xf7,
      0xeb,
      0xf9,
      0x8f,
      0x99,
      0x94,
      0x87,
      0xc3,
      0xa7
    ] => Some((
      2733,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb0, 0x9d, 0x9f, 0x0a, 0x7f, 0x26, 0xab, 0x38, 0xc0, 0x68, 0x27, 0xcf, 0xe6, 0x1e, 0x74, 0x61, 0x44, 0xad,
            0x8e, 0x61, 0x6f, 0xd1, 0xf8, 0x34, 0xa2, 0xd3, 0x51, 0x74, 0x46, 0x1e, 0xf4, 0x4b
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
      0x93,
      0x3c,
      0xf4,
      0x45,
      0xdc,
      0xb4,
      0xb1,
      0xde,
      0x48,
      0xde,
      0xae,
      0x5d,
      0xb5,
      0xb0,
      0xe7,
      0x2b
    ] => Some((
      2734,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xeb, 0xc6, 0x10, 0x3d, 0x6e, 0xb2, 0x62, 0xd6, 0x88, 0x13, 0x14, 0xcc, 0xd0, 0xb4, 0xf1, 0x14, 0xe1, 0xb9,
            0xb0, 0xd9, 0x2b, 0x73, 0x87, 0xcc, 0x3c, 0x38, 0x74, 0x07, 0xe5, 0x25, 0x25, 0xda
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
      0xf4,
      0x01,
      0xbf,
      0x59,
      0x95,
      0xda,
      0x86,
      0x18,
      0xf7,
      0x22,
      0x21,
      0xe7,
      0x08,
      0x0a,
      0x98,
      0xce
    ] => Some((
      2735,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x21, 0xcc, 0x8a, 0x5c, 0x46, 0xc5, 0xd5, 0xca, 0x0b, 0x1a, 0x70, 0x89, 0xfe, 0x51, 0xc4, 0x8b, 0xf0, 0xf1,
            0xdb, 0xc4, 0xba, 0x15, 0xc7, 0x28, 0x45, 0xa8, 0x77, 0x1d, 0x9e, 0x26, 0xdd, 0x91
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
      0x5d,
      0x17,
      0x13,
      0x5f,
      0x96,
      0x47,
      0x7a,
      0x14,
      0xf7,
      0xe4,
      0x6e,
      0x93,
      0x5d,
      0xac,
      0xab
    ] => Some((
      2736,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x52, 0xdf, 0xd0, 0x89, 0xae, 0x1e, 0xc0, 0xf7, 0x2a, 0x3d, 0x67, 0x64, 0x19, 0x84, 0x4f, 0xd7, 0xbb, 0xdc,
            0x61, 0xd7, 0x65, 0x5e, 0x09, 0x6e, 0xf0, 0x5b, 0x2a, 0xd6, 0xff, 0x95, 0x88, 0x71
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
      0x6d,
      0xb5,
      0xce,
      0x63,
      0xe8,
      0xec,
      0x54,
      0xce,
      0x06,
      0xc5,
      0xb9,
      0x68,
      0x60,
      0x6f,
      0xd4,
      0xf7
    ] => Some((
      2737,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc4, 0x88, 0x43, 0xb8, 0x83, 0x10, 0x8c, 0xef, 0x84, 0xa3, 0xfb, 0x24, 0x00, 0xd1, 0xdf, 0xa4, 0x7a, 0xb8,
            0x5d, 0x04, 0x01, 0xb3, 0x76, 0xea, 0xfd, 0xcc, 0x6c, 0x2c, 0x60, 0xfd, 0x2d, 0x4b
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
      0xe7,
      0x05,
      0x3c,
      0x96,
      0x9a,
      0x2b,
      0xb5,
      0xe6,
      0x5b,
      0xa4,
      0x17,
      0x79,
      0x6c,
      0x30,
      0x89,
      0x8a
    ] => Some((
      2738,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x23, 0x60, 0xb1, 0x9f, 0xda, 0xb9, 0xab, 0x7c, 0xe1, 0xd2, 0x53, 0x8a, 0x25, 0x0d, 0xe8, 0x59, 0xa3, 0x24,
            0x1f, 0x53, 0x5f, 0xa0, 0xac, 0x5d, 0x12, 0xa5, 0xd8, 0xb8, 0x90, 0xfd, 0x13, 0xc3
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
      0x44,
      0x43,
      0x92,
      0xe9,
      0xcf,
      0x3e,
      0x64,
      0x2c,
      0x6a,
      0x88,
      0x57,
      0x02,
      0xe7,
      0xb4,
      0x2c,
      0xb0
    ] => Some((
      2739,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x21, 0x3c, 0xce, 0xfc, 0xbb, 0x5e, 0xcb, 0xd3, 0x68, 0x54, 0x49, 0xbe, 0x7b, 0xb0, 0x4e, 0x36, 0x0c, 0x29,
            0xfd, 0x39, 0x65, 0xc0, 0x41, 0x15, 0xb6, 0xef, 0xae, 0xe5, 0xda, 0xd4, 0x26, 0xeb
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
      0xfc,
      0xb6,
      0x67,
      0xbc,
      0x91,
      0xdc,
      0x5a,
      0x69,
      0x98,
      0x0b,
      0x5c,
      0xfd,
      0x54,
      0xdb,
      0xbd,
      0x77
    ] => Some((
      2740,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcf, 0x9d, 0x62, 0xf3, 0xc2, 0xd9, 0x84, 0xf5, 0x64, 0xea, 0x68, 0x85, 0x08, 0x85, 0xcd, 0x4c, 0x54, 0x3b,
            0xd8, 0x27, 0xd0, 0x2a, 0x6f, 0x6f, 0x9a, 0x6d, 0x54, 0x1d, 0xf3, 0xae, 0xce, 0x74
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
      0xb9,
      0xe3,
      0x38,
      0xc3,
      0x50,
      0x6c,
      0x1c,
      0x1e,
      0x16,
      0x8a,
      0x45,
      0xa3,
      0xa3,
      0xb1,
      0xf8,
      0x83
    ] => Some((
      2741,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc9, 0x87, 0x8a, 0x48, 0xbb, 0x57, 0x6f, 0x4e, 0xf0, 0x5c, 0x3a, 0x86, 0xe9, 0x4f, 0xc8, 0xde, 0x4e, 0x6c,
            0xba, 0xc4, 0x05, 0xd5, 0xd5, 0x53, 0xf7, 0x8e, 0xd5, 0xa9, 0x20, 0xe2, 0xdd, 0x96
          ]
        },
        argument_count: 1,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xbd,
      0xad,
      0x79,
      0x53,
      0x39,
      0xca,
      0xbd,
      0xa8,
      0x81,
      0xd9,
      0x98,
      0xff,
      0xa5,
      0x85,
      0x7a,
      0x05
    ] => Some((
      2742,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x16, 0x7a, 0xdf, 0x2c, 0x48, 0x16, 0xf5, 0x22, 0x60, 0xb1, 0x0f, 0x04, 0x8d, 0x53, 0x64, 0xb7, 0x4e, 0x0d,
            0xa0, 0x94, 0xbc, 0xea, 0xad, 0x06, 0xd5, 0xb5, 0x72, 0x2d, 0x97, 0x72, 0x6d, 0x62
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
      0x46,
      0xc9,
      0xf8,
      0x53,
      0x88,
      0x17,
      0x2e,
      0xa0,
      0xf4,
      0x0e,
      0x69,
      0x86,
      0x99,
      0x40,
      0x48,
      0x0c
    ] => Some((
      2743,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3a, 0x7d, 0xb1, 0x97, 0x34, 0x10, 0x90, 0x94, 0x30, 0xa1, 0x34, 0x50, 0x34, 0xba, 0x76, 0x84, 0x1b, 0x74,
            0xdb, 0x3b, 0x77, 0xb9, 0xfa, 0x57, 0x44, 0x75, 0x13, 0x52, 0x61, 0x93, 0xfd, 0x85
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
      0xe0,
      0x61,
      0xc7,
      0xb5,
      0x5e,
      0xad,
      0x55,
      0xf6,
      0x90,
      0xc4,
      0xce,
      0xe2,
      0xeb,
      0x9b,
      0xb4,
      0xfe
    ] => Some((
      2744,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x88, 0x62, 0x7f, 0xd9, 0xc0, 0xb6, 0x51, 0x5a, 0xf4, 0x97, 0x7d, 0x5a, 0x46, 0x98, 0x32, 0xc8, 0xd1, 0xe0,
            0xd2, 0xc9, 0xf1, 0x90, 0x05, 0x2e, 0xcf, 0xb9, 0x18, 0x63, 0x60, 0x91, 0xbc, 0x6e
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
      0x7b,
      0xd5,
      0x51,
      0x52,
      0x90,
      0x50,
      0x6f,
      0x00,
      0xe5,
      0xaa,
      0x46,
      0xb2,
      0x8c,
      0x46,
      0x67,
      0x42
    ] => Some((
      2745,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x97, 0x83, 0xb0, 0x43, 0x45, 0xd4, 0x12, 0x51, 0x78, 0xfe, 0xbc, 0xd1, 0x3b, 0xd8, 0x09, 0x7f, 0x94, 0x56,
            0xb8, 0x6d, 0x7f, 0x81, 0xe0, 0x5a, 0x69, 0x82, 0x4f, 0xe7, 0x3b, 0xe1, 0xec, 0xb6
          ]
        },
        argument_count: 4,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xab,
      0xca,
      0x9d,
      0x27,
      0x1b,
      0xe8,
      0x36,
      0x23,
      0xa4,
      0x60,
      0x51,
      0xf6,
      0x3b,
      0x6c,
      0xf6,
      0xd1
    ] => Some((
      2746,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x44, 0x9c, 0xca, 0xbe, 0x3c, 0xe5, 0xce, 0x00, 0x0e, 0xad, 0xd6, 0xb8, 0x51, 0xc5, 0xb2, 0x7c, 0xea, 0x03,
            0x27, 0xe9, 0x19, 0x62, 0xab, 0xcf, 0x23, 0xc4, 0xc5, 0x01, 0xf7, 0xba, 0x0d, 0xe4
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
      0x7c,
      0x53,
      0x78,
      0xc0,
      0xc4,
      0x33,
      0xbe,
      0x94,
      0xf0,
      0x89,
      0xd7,
      0x51,
      0x65,
      0xa1,
      0x3f,
      0x0d
    ] => Some((
      2747,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x59, 0x99, 0xeb, 0x1e, 0x2b, 0x23, 0x6f, 0x56, 0x30, 0x21, 0x00, 0x0a, 0xe0, 0x90, 0xe7, 0x73, 0xcf, 0xf2,
            0x2e, 0x21, 0xe9, 0x12, 0xe0, 0x2b, 0x33, 0xb7, 0x38, 0xe0, 0x3b, 0x84, 0x50, 0x84
          ]
        },
        argument_count: 6,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x2f,
      0x24,
      0x20,
      0x5a,
      0x90,
      0x7a,
      0x84,
      0x3a,
      0xc3,
      0x6b,
      0x4a,
      0x41,
      0x69,
      0x5b,
      0xfd,
      0xad
    ] => Some((
      2748,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd4, 0x51, 0x78, 0x71, 0x22, 0x4b, 0x3e, 0xef, 0xdb, 0x94, 0xe9, 0x3a, 0x28, 0xf9, 0x14, 0x50, 0x1b, 0x2c,
            0x4e, 0xde, 0x1b, 0x83, 0x2d, 0x58, 0xe5, 0x7f, 0x03, 0x64, 0xa4, 0x61, 0x56, 0x41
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
      0x5e,
      0x0e,
      0x94,
      0x7d,
      0x6d,
      0x13,
      0x27,
      0x3c,
      0xa9,
      0x5c,
      0x00,
      0xc4,
      0x72,
      0x49,
      0x84,
      0xb5
    ] => Some((
      2749,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb7, 0x50, 0xbd, 0xe8, 0x31, 0x7e, 0xd8, 0xa4, 0x2a, 0x2c, 0x56, 0x9a, 0x89, 0xa9, 0x24, 0x40, 0xce, 0x7e,
            0x91, 0xc9, 0x2b, 0x65, 0x90, 0x94, 0xf6, 0xe3, 0xea, 0x62, 0xb4, 0x6b, 0x70, 0xb9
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
      0xb0,
      0x2b,
      0x2b,
      0xa1,
      0xf8,
      0xcb,
      0x16,
      0x15,
      0xd7,
      0xde,
      0x71,
      0x57,
      0x28,
      0x26,
      0x73,
      0xdb
    ] => Some((
      2750,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3a, 0x23, 0xec, 0xbd, 0x9e, 0xe2, 0x89, 0x84, 0x1d, 0xff, 0x72, 0x84, 0x3b, 0xfb, 0x54, 0xad, 0xf3, 0x96,
            0x6c, 0xe7, 0x4f, 0xba, 0x93, 0x36, 0xe3, 0x21, 0xc7, 0x14, 0x7f, 0xbf, 0x46, 0x68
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
      0x02,
      0x44,
      0x7f,
      0x23,
      0x5c,
      0x41,
      0xc5,
      0x05,
      0x89,
      0xe0,
      0x73,
      0xa6,
      0x2f,
      0xc6,
      0x82,
      0xd0
    ] => Some((
      2751,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x47, 0x01, 0xcc, 0x76, 0x4e, 0xb1, 0xc1, 0x6d, 0x6f, 0x79, 0xf4, 0xd1, 0x48, 0x0f, 0xf1, 0x84, 0x41, 0xeb,
            0xb2, 0x32, 0x55, 0x72, 0xf3, 0x18, 0xa0, 0xe2, 0xfb, 0x56, 0xb1, 0xdd, 0x14, 0xec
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
    2720 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::log::LogModule::get_log_message_raw_string_438946fd9b(
        receiver as *mut crate::native::component::log::LogModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2721 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::log::LogModule::set_content_id_4ac7761326(
        receiver as *mut crate::native::component::log::LogModule,
        context,
        (check(args, 0, 7, 64)?) as u64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2722 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::shell::ShellCommandInterface::execute_command_851bbc7dd7(
        receiver as *mut crate::native::component::shell::ShellCommandInterface,
        context,
        (check(args, 0, 11, 8)?)
          as *mut crate::native::component::shell::shell_command_interface_members::CommandContext,
        (check(args, 1, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    2723 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::shell::ShellCommandModule::evaluate_text_command_80d338fa25(
        receiver as *mut crate::native::component::shell::ShellCommandModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 1, 11, 8)?)
          as *mut crate::native::component::shell::shell_command_interface_members::CommandContext,
        (check(args, 2, 4, 16)?) as i16
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    2724 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::shell::ShellCommandModule::execute_command_inner_d3421df55c(
        receiver as *mut crate::native::component::shell::ShellCommandModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::ui::UIModule
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2725 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::shell::ShellCommands::try_invoke_debug_command_6a5bf4ede9(
        receiver as *mut crate::native::component::shell::ShellCommands,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::ui::UIModule
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    2726 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::component::steam_api::interface::ISteamApps::instance_5bd0fd7772(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    2727 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::component::steam_api::interface::ISteamFriends::instance_2a30f54fca(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    2728 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::component::steam_api::interface::ISteamUser::instance_b5bc5c30a1(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    2729 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::component::steam_api::interface::ISteamUtils::instance_a01957d5d1(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    2730 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::steam_api::SteamApi::ctor_2d34c9cf01(
        receiver as *mut crate::native::component::steam_api::SteamApi,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2731 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::steam_api::SteamApi::dtor_a0593378ad(
        receiver as *mut crate::native::component::steam_api::SteamApi,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2732 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::steam_api::SteamApi::get_steam_server_time_d0b8b7165a(
        receiver as *mut crate::native::component::steam_api::SteamApi,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    2733 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::steam_api::SteamApi::is_running_on_steam_deck_fdec200197(
        receiver as *mut crate::native::component::steam_api::SteamApi,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2734 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::steam_api::SteamApi::show_floating_gamepad_text_input_933cf445dc(
        receiver as *mut crate::native::component::steam_api::SteamApi,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 6, 32)?) as i32,
        (check(args, 3, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2735 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::steam_api::SteamApi::show_gamepad_text_input_f401bf5995(
        receiver as *mut crate::native::component::steam_api::SteamApi,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2736 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::steam_api::SteamCallbackBase::dtor_e85d17135f(
        receiver as *mut crate::native::component::steam_api::SteamCallbackBase,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2737 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::steam_api::SteamCallbackBase::get_size_6db5ce63e8(
        receiver as *mut crate::native::component::steam_api::SteamCallbackBase,
        context
      )
      .map(|result| value(11, result as u64))
      .map_err(status)
    }
    2738 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::steam_api::SteamCallbackBase::run_e7053c969a(
        receiver as *mut crate::native::component::steam_api::SteamCallbackBase,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2739 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::steam_api::SteamCallbackBase::run_extended_444392e9cf(
        receiver as *mut crate::native::component::steam_api::SteamCallbackBase,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void,
        (check_bool(args, 1)?) as u8,
        (check(args, 2, 8, 64)?) as i64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2740 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::text::localize_members::Noun::dtor_fcb667bc91(
        receiver as *mut crate::native::component::text::localize_members::Noun,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2741 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::text::localize_members::Noun::get_column_offset_b9e338c350(
        receiver as *mut crate::native::component::text::localize_members::Noun,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    2742 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::text::localize_members::Noun::resolve_bdad795339(
        receiver as *mut crate::native::component::text::localize_members::Noun,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::text::localize_members::NounParams,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::system::string::Utf8String
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2743 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::text::Localize::process_noun_46c9f85388(
        receiver as *mut crate::native::component::text::Localize,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::text::localize_members::NounParams,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::system::string::Utf8String
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2744 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::component::text::MacroDecoder::get_macro_time_e061c7b55e(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    2745 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::text::MacroEncoder::encode_parameter_7bd5515290(
        receiver as *mut crate::native::component::text::MacroEncoder,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 2, 1, 8)?) as u8,
        (check(args, 3, 11, 8)?) as *mut i32
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    2746 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::text::text_checker_members::ExecNonMacroFunc::process_string_abca9d271b(
        receiver as *mut crate::native::component::text::text_checker_members::ExecNonMacroFunc,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2747 => {
      if args.len() != 6 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::text::TextModule::format_sheet_value_7c5378c0c4(
        receiver as *mut crate::native::component::text::TextModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::component::excel::ExcelSheet,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 6, 32)?) as i32,
        (check(args, 3, 11, 8)?)
          as *mut crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter,
        (check(args, 4, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check_bool(args, 5)?) as u8
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    2748 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::text::TextModuleInterface::encode_string_2f24205a90(
        receiver as *mut crate::native::component::text::TextModuleInterface,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::system::string::Utf8String
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2749 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::text::TextModuleInterface::format_utf8_string_5e0e947d6d(
        receiver as *mut crate::native::component::text::TextModuleInterface,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 1, 11, 8)?)
          as *mut crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter,
        (check(args, 2, 11, 8)?) as *mut crate::native::client::system::string::Utf8String
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2750 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::text::TextModuleInterface::get_global_parameters_b02b2ba1f8(
        receiver as *mut crate::native::component::text::TextModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2751 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::text::TextModuleInterface::set_fixed_sheet_interface_02447f235c(
        receiver as *mut crate::native::component::text::TextModuleInterface,
        context,
        (check(args, 0, 11, 8)?)
          as *mut crate::native::component::text::text_module_interface_members::FixedSheetInterface
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
