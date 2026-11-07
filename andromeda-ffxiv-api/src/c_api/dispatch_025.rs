use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x0c,
      0x09,
      0x7f,
      0xce,
      0xfc,
      0x9a,
      0x8d,
      0xea,
      0x71,
      0x35,
      0xbc,
      0xa4,
      0x44,
      0x32,
      0x55,
      0x73
    ] => Some((
      800,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfb, 0xe9, 0x2c, 0xb5, 0xc3, 0x16, 0x14, 0xec, 0xb7, 0x2a, 0x87, 0x46, 0x85, 0xd9, 0x1f, 0x5a, 0x33, 0x8a,
            0x94, 0x32, 0x55, 0x55, 0xdf, 0x77, 0x18, 0x1e, 0x0d, 0xe4, 0xef, 0x59, 0x0e, 0x75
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
      0xf1,
      0x7b,
      0x35,
      0x1d,
      0x79,
      0x37,
      0x14,
      0xb3,
      0xa5,
      0x83,
      0xd3,
      0x6c,
      0x39,
      0x82,
      0x4b,
      0xdf
    ] => Some((
      801,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb7, 0xb3, 0xa1, 0x6a, 0x97, 0x73, 0x09, 0xbd, 0x8d, 0x46, 0x1b, 0x24, 0xcc, 0x17, 0x9b, 0x6b, 0x20, 0xbd,
            0xec, 0x8b, 0xb7, 0xfc, 0x7d, 0x55, 0x15, 0xd6, 0x1f, 0xb9, 0x3f, 0x6d, 0x48, 0x55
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
      0xc4,
      0x5a,
      0x53,
      0xa5,
      0x25,
      0xe9,
      0xf5,
      0x62,
      0x8f,
      0xa1,
      0xd9,
      0xe3,
      0xd6,
      0x89,
      0x66,
      0x8c
    ] => Some((
      802,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x28, 0x40, 0x84, 0x44, 0xa7, 0x58, 0xa9, 0x98, 0x73, 0xd2, 0xd5, 0xdf, 0x63, 0xc2, 0xe7, 0xeb, 0x89, 0x82,
            0xac, 0xfc, 0xcd, 0xa6, 0x85, 0x52, 0xdb, 0xfa, 0xb9, 0xfe, 0xa8, 0x57, 0xc7, 0xd0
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
      0xb6,
      0xf6,
      0x76,
      0x12,
      0xa0,
      0x8b,
      0x3a,
      0x21,
      0x68,
      0xa9,
      0x95,
      0x6c,
      0x15,
      0x6b,
      0xa3,
      0x8f
    ] => Some((
      803,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5e, 0x86, 0x2e, 0xfc, 0x8a, 0x93, 0xed, 0x07, 0x1a, 0x54, 0xfc, 0xe4, 0x5d, 0x6e, 0xdc, 0x2e, 0x62, 0x44,
            0xfe, 0xa7, 0xb7, 0xbc, 0x37, 0xe9, 0x02, 0x03, 0xb5, 0xbb, 0x46, 0x12, 0x53, 0x57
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
      0x83,
      0x86,
      0x36,
      0xbd,
      0x39,
      0x48,
      0x25,
      0xe8,
      0x64,
      0xb9,
      0x20,
      0xab,
      0x55,
      0x3c,
      0x4f,
      0x7c
    ] => Some((
      804,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc4, 0x14, 0x47, 0x82, 0xe5, 0xe5, 0x6e, 0x16, 0x0d, 0xa5, 0xdd, 0xad, 0x33, 0xb5, 0x34, 0xb9, 0x52, 0x52,
            0x36, 0x1c, 0x0d, 0x68, 0xb0, 0x92, 0x23, 0xa9, 0xf8, 0xf4, 0x79, 0x44, 0xe1, 0x7c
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
      0x0c,
      0x89,
      0xbe,
      0x90,
      0x71,
      0x58,
      0xe8,
      0xfe,
      0x72,
      0x50,
      0x5c,
      0x80,
      0x42,
      0x88,
      0xd3,
      0xab
    ] => Some((
      805,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4e, 0xdb, 0x14, 0x25, 0x1a, 0x65, 0xc6, 0xf2, 0xd4, 0x77, 0xc9, 0x1e, 0xfb, 0x68, 0x2f, 0x29, 0x0d, 0x61,
            0xb1, 0x5e, 0x2c, 0xd9, 0xe3, 0x72, 0xa0, 0xf4, 0x26, 0xbe, 0xaa, 0x43, 0xb2, 0xc1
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
      0x84,
      0xdd,
      0x4f,
      0xcd,
      0xbd,
      0x8e,
      0x0b,
      0xa4,
      0xc2,
      0xb9,
      0xc7,
      0x5a,
      0x60,
      0xdb,
      0x2d,
      0x5e
    ] => Some((
      806,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0f, 0xc9, 0x19, 0xb4, 0xb6, 0x6d, 0xf1, 0xa2, 0xf9, 0x92, 0x54, 0xe6, 0x80, 0x3d, 0x85, 0x49, 0x72, 0x8d,
            0x3a, 0x95, 0x88, 0x63, 0xc4, 0x5a, 0x9c, 0x58, 0x60, 0x67, 0xcb, 0x0a, 0xaa, 0xa6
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
      0xee,
      0x86,
      0xc8,
      0xb0,
      0x14,
      0x0e,
      0xce,
      0xa4,
      0xa7,
      0x85,
      0xd5,
      0x13,
      0xd6,
      0x3a,
      0x7b,
      0xf6
    ] => Some((
      807,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd7, 0x94, 0xcf, 0x2e, 0x81, 0xe7, 0x9e, 0x13, 0xe4, 0x09, 0x6a, 0xe8, 0x9f, 0x8d, 0x4a, 0x52, 0x9c, 0x44,
            0xb7, 0xd5, 0x59, 0x76, 0x00, 0x91, 0x94, 0x7e, 0x66, 0xf7, 0xf9, 0x3e, 0x5e, 0x38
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
      0xa7,
      0x9c,
      0x5c,
      0x4a,
      0x2a,
      0xb6,
      0x98,
      0x83,
      0xec,
      0xe9,
      0x70,
      0x55,
      0xd0,
      0xdb,
      0x61,
      0x46
    ] => Some((
      808,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa8, 0xb1, 0xc5, 0x6a, 0x22, 0xd9, 0x2a, 0x2b, 0x15, 0xc5, 0x51, 0x35, 0x49, 0x92, 0x2b, 0xa7, 0x87, 0xad,
            0x00, 0xe3, 0xba, 0x63, 0x8e, 0x1c, 0x87, 0x6e, 0xa7, 0x46, 0x07, 0x57, 0x48, 0x1b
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
      0x4c,
      0x57,
      0xf4,
      0x7c,
      0xda,
      0x73,
      0x1c,
      0x77,
      0x18,
      0x31,
      0x19,
      0xa0,
      0xd1,
      0x93,
      0x4f
    ] => Some((
      809,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8c, 0x83, 0x94, 0xda, 0xc1, 0x14, 0xeb, 0x71, 0x52, 0xf4, 0xdf, 0x76, 0x26, 0x21, 0x7d, 0x42, 0x62, 0xe9,
            0xbe, 0x39, 0x1e, 0xb2, 0xd1, 0x59, 0xcd, 0xc4, 0xbe, 0x80, 0xd0, 0x8e, 0x26, 0x87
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
      0x44,
      0xea,
      0x9f,
      0x5b,
      0x56,
      0xe8,
      0x75,
      0x18,
      0x93,
      0x19,
      0x5d,
      0xb2,
      0x53,
      0x9e,
      0x57,
      0xde
    ] => Some((
      810,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5a, 0x60, 0x45, 0x4e, 0xee, 0xeb, 0x5d, 0x7c, 0x78, 0x61, 0xde, 0x57, 0x52, 0xe2, 0x48, 0x45, 0x8c, 0xda,
            0x96, 0xed, 0x28, 0x9e, 0xfe, 0xe3, 0x70, 0xcd, 0xaf, 0xc8, 0x44, 0x83, 0xf5, 0xb8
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
      0x14,
      0xae,
      0x14,
      0x29,
      0xe3,
      0x4d,
      0x89,
      0xc4,
      0xc8,
      0xdc,
      0x2d,
      0xc2,
      0x98,
      0xdb,
      0xc3,
      0xe5
    ] => Some((
      811,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x45, 0x27, 0x5e, 0x45, 0x0d, 0x1a, 0xad, 0x64, 0x7c, 0xf9, 0xf5, 0x79, 0xce, 0x9d, 0x88, 0x44, 0x0f, 0x31,
            0x13, 0x1e, 0xdf, 0xac, 0xa3, 0x47, 0x42, 0x95, 0xc4, 0x3b, 0x23, 0x22, 0xf2, 0x48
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
      0x00,
      0x94,
      0x47,
      0x5e,
      0xb3,
      0x90,
      0x7f,
      0xd9,
      0x3e,
      0x5f,
      0x5d,
      0x17,
      0x23,
      0xbb,
      0x14,
      0x42
    ] => Some((
      812,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbd, 0xac, 0x0b, 0x28, 0xfc, 0x65, 0x22, 0x48, 0x9e, 0x21, 0xce, 0x37, 0xd0, 0x05, 0x50, 0x51, 0x2a, 0x4a,
            0x14, 0x45, 0x5f, 0xb3, 0xc5, 0xb7, 0xd0, 0x41, 0xcc, 0x57, 0xa5, 0x8a, 0xd8, 0xea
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
      0x7f,
      0x12,
      0x45,
      0x6a,
      0x2f,
      0xa9,
      0xe2,
      0x5a,
      0xf0,
      0x3f,
      0xb6,
      0xd3,
      0x25,
      0xdc,
      0x5d,
      0x12
    ] => Some((
      813,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xde, 0x7c, 0x92, 0x16, 0x6c, 0xea, 0x40, 0xed, 0xa4, 0x2e, 0x2c, 0xeb, 0x01, 0x08, 0xe2, 0xe5, 0x29, 0xd1,
            0x68, 0xba, 0xe6, 0xae, 0x37, 0x14, 0x57, 0x6e, 0x86, 0x6e, 0x6e, 0x01, 0x84, 0xbe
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
      0x13,
      0x0f,
      0x6f,
      0x28,
      0x62,
      0xcd,
      0xce,
      0xc8,
      0x54,
      0x41,
      0xc9,
      0xee,
      0x03,
      0x68,
      0xdb,
      0x76
    ] => Some((
      814,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x30, 0x1e, 0x26, 0x2b, 0x85, 0x8d, 0x86, 0xeb, 0x37, 0xe2, 0xd9, 0x3a, 0x96, 0x82, 0x3c, 0x28, 0x19, 0xe8,
            0xe6, 0xc8, 0x93, 0x75, 0xf9, 0x48, 0xcb, 0xf3, 0xe2, 0x3b, 0xe1, 0xf4, 0x2d, 0x75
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
      0x22,
      0x52,
      0x84,
      0xde,
      0x26,
      0xa5,
      0x72,
      0xd3,
      0x78,
      0x0c,
      0x0b,
      0xb0,
      0x0e,
      0x9d,
      0x9c,
      0x57
    ] => Some((
      815,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xba, 0xbf, 0xbf, 0x48, 0x10, 0xcb, 0x0c, 0x2d, 0xd8, 0xab, 0xe4, 0x08, 0xb1, 0xb2, 0xc0, 0xc0, 0x8d, 0x09,
            0xbe, 0x68, 0x3d, 0x67, 0x30, 0x0f, 0xa5, 0xa4, 0x12, 0xf1, 0xc6, 0x5e, 0xf0, 0xcc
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
      0x69,
      0x62,
      0xf3,
      0x15,
      0x7a,
      0x54,
      0x3e,
      0xcd,
      0x3b,
      0x33,
      0xce,
      0x36,
      0x4a,
      0x80,
      0x0f,
      0x3d
    ] => Some((
      816,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x27, 0xc4, 0x0b, 0x23, 0x7b, 0x94, 0x86, 0xa1, 0x56, 0x3c, 0x14, 0xf9, 0xd0, 0xc9, 0x4c, 0xba, 0x16, 0xf5,
            0x6a, 0x54, 0x2b, 0x2b, 0xfc, 0xa0, 0xd9, 0x5e, 0x5b, 0x07, 0x51, 0x66, 0x09, 0x1a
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
      0x0f,
      0x8f,
      0xa6,
      0x6a,
      0x32,
      0x5c,
      0x89,
      0xd1,
      0x48,
      0x60,
      0xea,
      0x0e,
      0xcc,
      0x97,
      0x89,
      0xb0
    ] => Some((
      817,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x25, 0x78, 0x4d, 0x30, 0xa5, 0xd7, 0xe6, 0xd9, 0x89, 0x0b, 0x5c, 0x36, 0x20, 0x44, 0xd0, 0x65, 0xda, 0x89,
            0xfd, 0x92, 0xfb, 0x1e, 0x90, 0x9e, 0x6e, 0xc4, 0xaf, 0xbe, 0xea, 0x3c, 0x89, 0x56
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
      0x0b,
      0x71,
      0x5d,
      0x7d,
      0x03,
      0x85,
      0x03,
      0x34,
      0xcb,
      0xe7,
      0x53,
      0x39,
      0x45,
      0x89,
      0x35,
      0x42
    ] => Some((
      818,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6d, 0xd7, 0xc4, 0xe9, 0x36, 0x5a, 0x75, 0x7c, 0xf7, 0xc0, 0x86, 0x7f, 0x58, 0x1a, 0x40, 0x8c, 0x5f, 0x78,
            0x96, 0xfe, 0x95, 0x00, 0x24, 0x90, 0xf6, 0x4d, 0x73, 0xd9, 0xe8, 0x4f, 0x95, 0x5a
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
      0x0d,
      0x16,
      0xe1,
      0x11,
      0x02,
      0x50,
      0xe5,
      0xa8,
      0x4e,
      0x53,
      0xde,
      0x36,
      0xbe,
      0x99,
      0x27,
      0x9c
    ] => Some((
      819,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x10, 0x27, 0x5d, 0x45, 0xd9, 0x8b, 0x98, 0xaa, 0x47, 0xa0, 0xfd, 0xdf, 0xb3, 0xc0, 0x88, 0x46, 0x59, 0x8e,
            0x3c, 0x4b, 0xf8, 0x14, 0xf0, 0x72, 0x1b, 0xfb, 0x16, 0x08, 0xe8, 0x1b, 0xb7, 0xc8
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
      0xb1,
      0xbd,
      0x6c,
      0xc7,
      0x2b,
      0xae,
      0x1c,
      0x43,
      0x00,
      0x6e,
      0x04,
      0xbd,
      0x62,
      0x77,
      0x55,
      0xa2
    ] => Some((
      820,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x67, 0xc8, 0x08, 0x32, 0x22, 0x9c, 0x71, 0x4c, 0x8d, 0x4c, 0x77, 0xa3, 0xd8, 0x4d, 0xef, 0xbc, 0xdd, 0xf9,
            0x6a, 0xb8, 0x60, 0x3d, 0xd6, 0xfe, 0xe2, 0xe4, 0x40, 0x21, 0x9a, 0x18, 0xa7, 0x43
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
      0x2b,
      0x23,
      0xe7,
      0x57,
      0x33,
      0x5e,
      0x65,
      0xde,
      0x10,
      0x39,
      0x36,
      0x67,
      0x77,
      0x95,
      0xba,
      0x64
    ] => Some((
      821,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4c, 0xb9, 0xd1, 0x90, 0xbc, 0x61, 0x76, 0xa7, 0x51, 0x5b, 0xb8, 0x60, 0xfe, 0x01, 0x07, 0xf3, 0x14, 0x3e,
            0x5c, 0xf9, 0xf1, 0x99, 0x96, 0x21, 0xbb, 0x61, 0x5b, 0x38, 0x0d, 0x55, 0x5d, 0x08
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
      0x4f,
      0x6c,
      0x35,
      0x19,
      0xfe,
      0xfb,
      0xe6,
      0xbe,
      0xf1,
      0x07,
      0xba,
      0xd6,
      0xfe,
      0xb2,
      0xe7,
      0x10
    ] => Some((
      822,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x32, 0x53, 0x7e, 0x08, 0x46, 0x8a, 0x83, 0x65, 0xa3, 0x3e, 0xa9, 0x63, 0x16, 0xb4, 0xa3, 0xc9, 0xc7, 0x5b,
            0x3d, 0x74, 0xae, 0x60, 0xd8, 0x18, 0x77, 0x6b, 0x3d, 0x2b, 0x14, 0x67, 0x5c, 0xcd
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
      0xa0,
      0x46,
      0x01,
      0x8d,
      0xdd,
      0x65,
      0x59,
      0xb3,
      0xea,
      0x40,
      0x0f,
      0xc0,
      0xf1,
      0x05,
      0xc1,
      0xdb
    ] => Some((
      823,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x92, 0x6c, 0x39, 0x4c, 0xf6, 0x07, 0x91, 0xed, 0x29, 0xf9, 0x76, 0x64, 0x32, 0xae, 0x76, 0x89, 0xe0, 0x76,
            0x98, 0x0a, 0x57, 0x0e, 0x4b, 0xcb, 0xa9, 0x50, 0x68, 0x33, 0x98, 0xf8, 0x61, 0x30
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
      0x8f,
      0x7b,
      0x12,
      0xf2,
      0x1c,
      0xf3,
      0x73,
      0xfc,
      0x86,
      0xde,
      0x90,
      0xd1,
      0x00,
      0xb6,
      0xb4,
      0xee
    ] => Some((
      824,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4e, 0xf2, 0x5d, 0xb4, 0x35, 0x10, 0x18, 0x78, 0x47, 0xeb, 0xb6, 0x87, 0x69, 0xdd, 0x00, 0xff, 0x75, 0x6a,
            0xb3, 0x74, 0xe1, 0x6d, 0x8f, 0xb4, 0x27, 0xaa, 0xb1, 0x27, 0x2e, 0xb8, 0xc6, 0xe4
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
      0x1b,
      0x7b,
      0xe7,
      0xdf,
      0x1b,
      0x45,
      0x5a,
      0xdd,
      0x63,
      0x79,
      0x7a,
      0xe9,
      0x48,
      0xa0,
      0x77,
      0x63
    ] => Some((
      825,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf0, 0x34, 0xc7, 0x37, 0xe4, 0x92, 0xd6, 0xcf, 0x97, 0x85, 0x48, 0x09, 0xeb, 0x4d, 0x15, 0x76, 0xe5, 0x47,
            0x99, 0xdf, 0x69, 0x61, 0x74, 0x8e, 0xff, 0x4a, 0x45, 0x22, 0x3f, 0x4a, 0xee, 0x3a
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
      0x05,
      0x54,
      0x9d,
      0x8d,
      0x18,
      0x97,
      0xf1,
      0xd8,
      0x6b,
      0x66,
      0x90,
      0xf8,
      0x0b,
      0x65,
      0xbd,
      0xb6
    ] => Some((
      826,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1c, 0x28, 0xa6, 0x85, 0xe1, 0x98, 0xc3, 0x97, 0xde, 0x97, 0x52, 0x70, 0x32, 0x30, 0x5c, 0x38, 0xea, 0x47,
            0x41, 0xcb, 0x68, 0x7a, 0xe3, 0xcf, 0x03, 0xe5, 0x2b, 0x39, 0xdf, 0xd4, 0x54, 0xb8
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
      0xb1,
      0xed,
      0x0d,
      0xd0,
      0xdb,
      0x3d,
      0xb6,
      0x59,
      0x4e,
      0xde,
      0x56,
      0xff,
      0xea,
      0xbe,
      0x1b,
      0x01
    ] => Some((
      827,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xac, 0x5c, 0xa7, 0x0a, 0xdf, 0x1c, 0x82, 0x24, 0x38, 0x3d, 0xba, 0x65, 0xb6, 0xdf, 0x0f, 0x78, 0xd1, 0xcd,
            0x3e, 0x48, 0x5c, 0xa5, 0x7c, 0xb2, 0x23, 0x7b, 0xc5, 0xcf, 0x1a, 0x5b, 0x8f, 0x82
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
      0xfb,
      0x1f,
      0x5c,
      0xc2,
      0xa1,
      0x50,
      0x39,
      0x8b,
      0x31,
      0x19,
      0xbe,
      0xef,
      0x81,
      0x3e,
      0x59,
      0x59
    ] => Some((
      828,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9c, 0xfc, 0xb7, 0x16, 0x50, 0x39, 0xa8, 0xf6, 0xa2, 0x10, 0x5b, 0x77, 0x1d, 0x61, 0x63, 0x43, 0x42, 0x64,
            0x4b, 0x10, 0x0c, 0xa0, 0x04, 0xa0, 0x64, 0xab, 0x45, 0x8d, 0x02, 0x8c, 0xfc, 0xd1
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
      0x05,
      0xaa,
      0xb1,
      0x7b,
      0x45,
      0xd8,
      0x7a,
      0xb7,
      0xa7,
      0xa2,
      0xe8,
      0xe1,
      0xf7,
      0x1a,
      0xb8
    ] => Some((
      829,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x92, 0x1b, 0x40, 0xa9, 0x1d, 0x37, 0x5c, 0xb6, 0x0c, 0x9d, 0x4f, 0x61, 0x66, 0x0f, 0xac, 0xa4, 0x03, 0xaa,
            0xd3, 0x94, 0x06, 0xf4, 0xc5, 0xac, 0x9d, 0x86, 0xfe, 0xc5, 0x27, 0xef, 0x1d, 0xa5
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
      0xcd,
      0x62,
      0x26,
      0xdf,
      0xe0,
      0x85,
      0x1f,
      0x1c,
      0x25,
      0xc3,
      0x7d,
      0x8d,
      0xb4,
      0xe8,
      0x9b,
      0x60
    ] => Some((
      830,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb0, 0xc0, 0x5d, 0x30, 0xf2, 0xed, 0x86, 0x24, 0xb8, 0xe6, 0x03, 0x13, 0xdb, 0x82, 0x22, 0x58, 0x16, 0xfc,
            0xfd, 0xe3, 0x05, 0x18, 0x82, 0x4a, 0x54, 0x66, 0xb3, 0xbb, 0x11, 0x77, 0x1e, 0x4a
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
      0x68,
      0x4f,
      0xa1,
      0x20,
      0xab,
      0x68,
      0x9c,
      0x52,
      0x8d,
      0xe8,
      0x37,
      0xd8,
      0xb6,
      0x1c,
      0x12,
      0x1f
    ] => Some((
      831,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdd, 0x9e, 0xf9, 0x0f, 0x3e, 0x3b, 0x26, 0x7a, 0x56, 0x63, 0xdf, 0x74, 0x76, 0x29, 0xc2, 0xb5, 0x45, 0xe6,
            0x44, 0x0b, 0x9b, 0x0c, 0x2e, 0x1f, 0x33, 0xdf, 0xca, 0xc6, 0x94, 0x82, 0x6b, 0xcb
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
    800 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::wks::WKSModuleBase::dtor_0c097fcefc(
        receiver as *mut crate::native::client::game::wks::WKSModuleBase,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    801 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::wks::WKSModuleBase::process_packet_f17b351d79(
        receiver as *mut crate::native::client::game::wks::WKSModuleBase,
        context,
        (check(args, 0, 11, 8)?) as *mut u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    802 => {
      if args.len() != 6 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::wks::WKSModuleBase::set_int_data_c45a53a525(
        receiver as *mut crate::native::client::game::wks::WKSModuleBase,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 6, 32)?) as i32,
        (check(args, 3, 6, 32)?) as i32,
        (check(args, 4, 6, 32)?) as i32,
        (check(args, 5, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    803 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::wks::WKSResearchModule::get_current_analysis_b6f67612a0(
        receiver as *mut crate::native::client::game::wks::WKSResearchModule,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    804 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::wks::WKSResearchModule::get_max_analysis_838636bd39(
        receiver as *mut crate::native::client::game::wks::WKSResearchModule,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    805 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::wks::WKSResearchModule::get_needed_analysis_0c89be9071(
        receiver as *mut crate::native::client::game::wks::WKSResearchModule,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    806 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::wks::WKSResearchModule::is_type_available_84dd4fcdbd(
        receiver as *mut crate::native::client::game::wks::WKSResearchModule,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    807 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::WeatherManager::get_current_weather_ee86c8b014(
        receiver as *mut crate::native::client::game::WeatherManager,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    808 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::WeatherManager::get_individual_weather_a79c5c4a2a(
        receiver as *mut crate::native::client::game::WeatherManager,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    809 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::WeatherManager::get_weather_for_daytime_a34c57f47c(
        receiver as *mut crate::native::client::game::WeatherManager,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    810 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::WeatherManager::get_weather_for_hour_44ea9f5b56(
        receiver as *mut crate::native::client::game::WeatherManager,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    811 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::WeatherManager::has_individual_weather_14ae1429e3(
        receiver as *mut crate::native::client::game::WeatherManager,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    812 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::WeatherManager::instance_0094475eb3(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    813 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::weather_manager_members::WeatherInterface::dtor_7f12456a2f(
        receiver as *mut crate::native::client::game::weather_manager_members::WeatherInterface,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    814 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::weather_manager_members::WeatherInterface::get_current_weather_id_130f6f2862(
        receiver as *mut crate::native::client::game::weather_manager_members::WeatherInterface,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    815 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::weather_manager_members::WeatherInterface::get_daytime_fade_length_225284de26(
        receiver as *mut crate::native::client::game::weather_manager_members::WeatherInterface,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    816 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::weather_manager_members::WeatherInterface::get_is_current_weather_forced_6962f3157a(
        receiver as *mut crate::native::client::game::weather_manager_members::WeatherInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    817 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::weather_manager_members::WeatherInterface::get_is_next_weather_forced_0f8fa66a32(
        receiver as *mut crate::native::client::game::weather_manager_members::WeatherInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    818 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::weather_manager_members::WeatherInterface::get_next_weather_id_0b715d7d03(
        receiver as *mut crate::native::client::game::weather_manager_members::WeatherInterface,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    819 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::weather_manager_members::WeatherInterface::is_active_0d16e11102(
        receiver as *mut crate::native::client::game::weather_manager_members::WeatherInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    820 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::weather_manager_members::WeatherInterface::set_next_weather_b1bd6cc72b(
        receiver as *mut crate::native::client::game::weather_manager_members::WeatherInterface,
        context,
        (check(args, 0, 1, 8)?) as u8,
        f32::from_bits((check(args, 1, 9, 32)?) as u32),
        (check_bool(args, 2)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    821 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::weather_manager_members::WeatherInterface::update_2b23e75733(
        receiver as *mut crate::native::client::game::weather_manager_members::WeatherInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    822 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::XBMManager::handle_pet_list_packet_4f6c3519fe(
        receiver as *mut crate::native::client::game::XBMManager,
        context,
        (check(args, 0, 11, 8)?) as isize
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    823 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::XBMManager::instance_a046018ddd(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    824 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::XBMManager::is_pet_unlocked_8f7b12f21c(
        receiver as *mut crate::native::client::game::XBMManager,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    825 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::XBMManager::set_pet_unlocked_1b7be7df1b(
        receiver as *mut crate::native::client::game::XBMManager,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    826 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ZoneSharedGroupManager::refresh_05549d8d18(
        receiver as *mut crate::native::client::game::ZoneSharedGroupManager,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    827 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::AllocatorManager::cleanup_b1ed0dd0db(
        receiver as *mut crate::native::client::graphics::AllocatorManager,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    828 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::AllocatorManager::dtor_fb1f5cc2a1(
        receiver as *mut crate::native::client::graphics::AllocatorManager,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    829 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::AllocatorManager::initialize_1905aab17b(
        receiver as *mut crate::native::client::graphics::AllocatorManager,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    830 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::graphics::AllocatorManager::instance_cd6226dfe0(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    831 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::animation::AnimationController::apply_intro_check_684fa120ab(
        receiver as *mut crate::native::client::graphics::animation::AnimationController,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
