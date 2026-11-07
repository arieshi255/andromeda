use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x52,
      0xbd,
      0x29,
      0x36,
      0x37,
      0xf1,
      0xe7,
      0xfb,
      0xe0,
      0x06,
      0x82,
      0x4d,
      0xf9,
      0x69,
      0x16,
      0x7e
    ] => Some((
      2592,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7b, 0x06, 0x54, 0x92, 0xd4, 0x0e, 0x54, 0xa8, 0x0b, 0x1e, 0xbc, 0x10, 0x6d, 0xb2, 0xbb, 0x20, 0x10, 0x07,
            0x1e, 0x74, 0xc1, 0xe6, 0xea, 0x51, 0xc7, 0x81, 0x72, 0x76, 0xc7, 0xea, 0xf4, 0x18
          ]
        },
        argument_count: 10,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xea,
      0xe8,
      0xa9,
      0xf7,
      0x94,
      0x16,
      0xb8,
      0x8d,
      0x74,
      0x02,
      0x2d,
      0xd2,
      0xb7,
      0x6c,
      0xa0,
      0xbb
    ] => Some((
      2593,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xec, 0x7e, 0xe0, 0xf9, 0xef, 0x2d, 0xcb, 0xa4, 0xc9, 0xeb, 0x9f, 0x0a, 0x36, 0xbf, 0x90, 0xd4, 0x5d, 0x5f,
            0xb8, 0x1c, 0xdb, 0xc8, 0xb4, 0x15, 0xab, 0x8e, 0x44, 0xdd, 0xff, 0xe1, 0xaf, 0x04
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
      0x20,
      0xa2,
      0xe4,
      0xcf,
      0x0f,
      0x52,
      0xca,
      0xb9,
      0xad,
      0x3d,
      0x35,
      0x45,
      0x63,
      0xf9,
      0x8d,
      0x42
    ] => Some((
      2594,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x18, 0x0e, 0x9f, 0x38, 0xbc, 0x4a, 0x6e, 0xfa, 0x0f, 0x7e, 0xc6, 0x9b, 0x4a, 0x94, 0x0a, 0xd9, 0x56, 0x6c,
            0xbb, 0xf1, 0x53, 0x01, 0x26, 0x0c, 0xe6, 0xe8, 0xd1, 0x82, 0xcd, 0x75, 0x8b, 0x26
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
      0x4b,
      0x4c,
      0x3c,
      0xd3,
      0x08,
      0x59,
      0xe8,
      0xd7,
      0x06,
      0x21,
      0xce,
      0x3f,
      0xcf,
      0x87,
      0xd7
    ] => Some((
      2595,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc3, 0xfd, 0x6d, 0xf7, 0xbf, 0xd7, 0xfa, 0x58, 0xb2, 0x98, 0xba, 0x3c, 0x00, 0x01, 0xe0, 0x0b, 0x3e, 0x06,
            0x9f, 0xa6, 0x00, 0xd9, 0xa3, 0x80, 0x7f, 0x31, 0x13, 0x2d, 0xe2, 0x67, 0x8e, 0x1d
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
      0x7d,
      0xc7,
      0xc1,
      0x7a,
      0x40,
      0x2d,
      0x2a,
      0x9d,
      0x01,
      0x5e,
      0x1b,
      0x35,
      0xdf,
      0x63,
      0x5c,
      0x16
    ] => Some((
      2596,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3a, 0x69, 0xa8, 0xba, 0x50, 0x72, 0x58, 0x1a, 0x61, 0xb4, 0x5a, 0xbc, 0x2c, 0x2e, 0x6d, 0xbd, 0xf5, 0xbc,
            0xbe, 0x8f, 0xb2, 0x9d, 0x7a, 0xa6, 0x5e, 0xe7, 0xbc, 0x66, 0x47, 0x55, 0x67, 0x49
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
      0x49,
      0xe6,
      0xca,
      0xe5,
      0xcd,
      0x9b,
      0x2e,
      0x4f,
      0xd3,
      0x37,
      0xec,
      0xe8,
      0xb0,
      0x5f,
      0x36,
      0xf8
    ] => Some((
      2597,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1b, 0x2b, 0x8f, 0x73, 0xa8, 0x1d, 0x4f, 0x21, 0xc1, 0xe7, 0xaa, 0x85, 0x8c, 0xb5, 0x2e, 0x0e, 0x83, 0xfc,
            0x24, 0x67, 0xc1, 0x71, 0xa8, 0xe0, 0x37, 0x33, 0x9a, 0x48, 0xa8, 0xe4, 0xfa, 0x43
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
      0xba,
      0x6d,
      0x0c,
      0x5b,
      0x89,
      0x94,
      0x3f,
      0x20,
      0xcb,
      0x83,
      0xc2,
      0xbf,
      0xcd,
      0x73,
      0x9f,
      0xb3
    ] => Some((
      2598,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd1, 0xac, 0x12, 0xa7, 0x9b, 0xed, 0x85, 0x31, 0xb9, 0x63, 0x89, 0xa8, 0xf7, 0xe7, 0x5b, 0xb7, 0xe2, 0x86,
            0x0b, 0xd2, 0xde, 0x89, 0x43, 0x71, 0x94, 0x15, 0xd4, 0x55, 0x18, 0xd9, 0xd2, 0xc1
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
      0x5a,
      0x79,
      0x5c,
      0x1b,
      0x96,
      0x10,
      0x4f,
      0x80,
      0xb6,
      0xa6,
      0xa6,
      0x7c,
      0x99,
      0x12,
      0x5a,
      0xd9
    ] => Some((
      2599,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2f, 0xd9, 0x22, 0x76, 0x16, 0x04, 0xc1, 0x04, 0x0e, 0x00, 0xbd, 0x1a, 0x0f, 0x5b, 0x93, 0x18, 0x50, 0xd3,
            0xc9, 0x79, 0x7f, 0x83, 0xc6, 0x8c, 0xcb, 0xb9, 0x54, 0xee, 0x19, 0xec, 0xc6, 0x0f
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
      0xa7,
      0x24,
      0x1d,
      0x8f,
      0xed,
      0xce,
      0x09,
      0x4a,
      0x4a,
      0x13,
      0x81,
      0x80,
      0x0a,
      0x93,
      0x59,
      0xe9
    ] => Some((
      2600,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x36, 0xd8, 0xa4, 0x41, 0x75, 0x33, 0x74, 0x4e, 0x6f, 0x2e, 0x35, 0xd3, 0xc2, 0x18, 0x5a, 0x21, 0xe8, 0x4c,
            0x67, 0x94, 0x29, 0x91, 0x08, 0x3a, 0x7e, 0xbf, 0x49, 0x79, 0x69, 0xea, 0x80, 0x67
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
      0xb2,
      0x8c,
      0x33,
      0xed,
      0x59,
      0x9b,
      0x13,
      0xf3,
      0x42,
      0x7e,
      0x19,
      0x27,
      0xf9,
      0x51,
      0x38,
      0xd2
    ] => Some((
      2601,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1f, 0x27, 0x88, 0x31, 0x73, 0x87, 0x3a, 0xce, 0xc6, 0x9d, 0xe5, 0xce, 0xe2, 0x66, 0x08, 0x71, 0x51, 0x2b,
            0xa3, 0xf9, 0x28, 0x2a, 0x57, 0x85, 0xa6, 0xa1, 0x84, 0xb3, 0x5d, 0x62, 0x9e, 0x92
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
      0x59,
      0xc5,
      0xb4,
      0x59,
      0x45,
      0x29,
      0x93,
      0x5e,
      0x90,
      0x89,
      0xe8,
      0x83,
      0x7f,
      0x15,
      0x3c,
      0xe1
    ] => Some((
      2602,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb4, 0xea, 0x5a, 0x09, 0x30, 0xbc, 0x6c, 0x57, 0x6a, 0xe8, 0x0d, 0xa0, 0xee, 0x2e, 0xe7, 0xdc, 0x1d, 0xb8,
            0xa0, 0x7e, 0x51, 0x09, 0x3d, 0xce, 0xf7, 0x27, 0x10, 0xc7, 0x83, 0xde, 0x14, 0x75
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
      0x45,
      0x70,
      0xc7,
      0x0d,
      0x95,
      0x73,
      0x70,
      0x73,
      0x34,
      0x28,
      0x14,
      0x49,
      0x00,
      0x2b,
      0x11,
      0x22
    ] => Some((
      2603,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x22, 0x73, 0xf9, 0xe1, 0xc2, 0x99, 0xd6, 0x67, 0x89, 0x97, 0xe3, 0x4e, 0x14, 0xb0, 0x9d, 0xf2, 0xcc, 0x5f,
            0x9d, 0xaa, 0x5f, 0x7c, 0x72, 0x5b, 0x0e, 0xb4, 0x67, 0xf6, 0xaf, 0xd9, 0x65, 0x63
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
      0x0e,
      0xd9,
      0xc5,
      0xc9,
      0x71,
      0xde,
      0x0b,
      0x0f,
      0x6e,
      0x4b,
      0x26,
      0x5e,
      0x2b,
      0x80,
      0x41,
      0xb1
    ] => Some((
      2604,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8d, 0x76, 0xbd, 0xb8, 0xb3, 0x5a, 0xb7, 0x06, 0xac, 0x49, 0x83, 0x99, 0x37, 0xaf, 0x55, 0x70, 0xfc, 0x8e,
            0x33, 0x68, 0x64, 0x66, 0x5e, 0x61, 0xa7, 0xfa, 0xea, 0x1c, 0x36, 0xcf, 0x5f, 0xf9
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
      0xd6,
      0xf6,
      0x1f,
      0x87,
      0x57,
      0x13,
      0xb5,
      0x35,
      0x9f,
      0xf4,
      0x0e,
      0xe3,
      0x38,
      0xe2,
      0x12,
      0xcb
    ] => Some((
      2605,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7a, 0xac, 0xcf, 0x32, 0x88, 0xe7, 0xf1, 0x49, 0x46, 0xc4, 0xd7, 0x51, 0x5a, 0x93, 0x3d, 0x9e, 0x9a, 0x2f,
            0x1a, 0xf9, 0xa8, 0x03, 0x7d, 0xc5, 0x08, 0x27, 0x84, 0x0b, 0xb4, 0x24, 0x60, 0x93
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
      0xf2,
      0x9b,
      0x3b,
      0xfa,
      0x35,
      0x88,
      0x8b,
      0xa0,
      0x38,
      0x8a,
      0xcd,
      0xf9,
      0x87,
      0x91,
      0x2f,
      0xe5
    ] => Some((
      2606,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3b, 0x57, 0x66, 0x67, 0x97, 0x43, 0x4f, 0x7c, 0x80, 0x2f, 0x55, 0x7a, 0x6a, 0xdd, 0x97, 0xaa, 0xf3, 0xea,
            0x5a, 0x9d, 0xbb, 0x2a, 0x60, 0x4c, 0xb3, 0x3a, 0xeb, 0x3e, 0xfc, 0xc3, 0x95, 0x7a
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
      0x00,
      0x7d,
      0x01,
      0xa8,
      0xe9,
      0xe5,
      0x29,
      0xc3,
      0xf5,
      0xf2,
      0x4e,
      0x73,
      0x63,
      0x7d,
      0xea,
      0xbf
    ] => Some((
      2607,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9e, 0xa6, 0xed, 0x9d, 0x92, 0x1f, 0xd2, 0x30, 0x14, 0x4f, 0x9e, 0xb1, 0x1b, 0x0e, 0x62, 0x36, 0x10, 0x4c,
            0x25, 0x82, 0xae, 0x28, 0xf4, 0x02, 0x0a, 0x17, 0x16, 0x50, 0x47, 0xc6, 0xc1, 0x7d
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
      0x38,
      0x04,
      0xb1,
      0x77,
      0x4d,
      0x77,
      0x2d,
      0xdb,
      0xf7,
      0x50,
      0x48,
      0xae,
      0x64,
      0x9d,
      0x65,
      0x47
    ] => Some((
      2608,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x13, 0x65, 0x66, 0xdf, 0xa7, 0xe0, 0xc4, 0xa2, 0xdf, 0x44, 0x52, 0x3d, 0xc7, 0xc2, 0xce, 0xf3, 0xfb, 0xaa,
            0x17, 0x7b, 0x92, 0x0c, 0xb4, 0x1c, 0x21, 0x93, 0xbb, 0x0d, 0xb0, 0x41, 0x4e, 0x79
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
      0xf3,
      0x66,
      0xff,
      0x23,
      0xb2,
      0x3b,
      0x0f,
      0x70,
      0xad,
      0xea,
      0xb3,
      0xff,
      0x04,
      0xbc,
      0x12,
      0x46
    ] => Some((
      2609,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc8, 0x79, 0x87, 0xfe, 0x26, 0x82, 0xc7, 0x6d, 0x66, 0x41, 0x81, 0xb1, 0x74, 0x7a, 0x95, 0x34, 0x32, 0x67,
            0x2a, 0xac, 0xf1, 0x3a, 0x14, 0x01, 0x02, 0x61, 0xa3, 0x9b, 0xa9, 0x90, 0xd5, 0xf4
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
      0x25,
      0x66,
      0x7c,
      0x4a,
      0x8c,
      0x4a,
      0x7e,
      0xa4,
      0xca,
      0x62,
      0xab,
      0x1a,
      0xda,
      0x88,
      0x35,
      0x39
    ] => Some((
      2610,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x27, 0xc8, 0xd9, 0x52, 0x2b, 0xdb, 0x50, 0x14, 0x8e, 0x18, 0x19, 0xc8, 0xa0, 0x2d, 0x14, 0xb8, 0x2c, 0x4d,
            0xe4, 0xb0, 0xe4, 0x7e, 0x11, 0xb8, 0x90, 0xb6, 0x3e, 0xf7, 0x95, 0x09, 0xaa, 0x82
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
      0xcf,
      0xf9,
      0x59,
      0xc8,
      0xdd,
      0xe7,
      0xba,
      0x90,
      0x57,
      0xf3,
      0x41,
      0xac,
      0x07,
      0xba,
      0x88,
      0xb5
    ] => Some((
      2611,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x07, 0xfc, 0x73, 0xb6, 0x47, 0x15, 0x2d, 0xe3, 0x62, 0xce, 0x61, 0x82, 0x56, 0x1f, 0x3d, 0x65, 0x27, 0x2a,
            0x88, 0x93, 0x5f, 0x8e, 0xaa, 0xc2, 0x54, 0x53, 0x03, 0xf1, 0x6c, 0x06, 0xca, 0x5d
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
      0xa3,
      0x95,
      0xfd,
      0x1c,
      0x7a,
      0xbf,
      0xe5,
      0x6a,
      0x29,
      0x63,
      0xfd,
      0x18,
      0x57,
      0x5b,
      0x45,
      0x55
    ] => Some((
      2612,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xca, 0x47, 0x4e, 0xfa, 0xea, 0xa1, 0x2a, 0x29, 0x03, 0xe7, 0x8a, 0x92, 0xf6, 0x59, 0x28, 0x1a, 0x36, 0xeb,
            0x90, 0x9c, 0x4c, 0x13, 0x50, 0x62, 0x05, 0xf5, 0xde, 0xcb, 0xfe, 0xfa, 0x4e, 0x22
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
      0xd8,
      0x82,
      0x1d,
      0xce,
      0x15,
      0xbf,
      0x8b,
      0xb7,
      0x31,
      0x47,
      0xe0,
      0x7e,
      0x15,
      0x47,
      0x2f,
      0x8c
    ] => Some((
      2613,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa3, 0x14, 0x34, 0x21, 0xff, 0xaf, 0xb3, 0x8a, 0xde, 0x08, 0x2d, 0xe8, 0x23, 0xb0, 0x50, 0x25, 0x5b, 0x78,
            0x57, 0xa9, 0xe5, 0x60, 0x9b, 0x84, 0xef, 0x00, 0x59, 0x72, 0x22, 0x32, 0x0f, 0x55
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
      0xa2,
      0xfd,
      0x53,
      0x19,
      0x0a,
      0xb4,
      0xc2,
      0x9e,
      0x11,
      0x2c,
      0xe6,
      0x2d,
      0x76,
      0xc6,
      0x91,
      0xe2
    ] => Some((
      2614,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8f, 0xce, 0xe7, 0xda, 0x9f, 0x7a, 0xd8, 0x97, 0x57, 0xb0, 0xaf, 0xce, 0xde, 0x59, 0x36, 0x1d, 0x95, 0x73,
            0x70, 0x95, 0x5b, 0x0b, 0xbe, 0xd4, 0x55, 0xcb, 0x36, 0x25, 0x00, 0x9a, 0xf2, 0x64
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
      0x08,
      0xc1,
      0x5f,
      0x5b,
      0xad,
      0x30,
      0xe0,
      0x0e,
      0x20,
      0x45,
      0x68,
      0x95,
      0x81,
      0x94,
      0x1b,
      0xa6
    ] => Some((
      2615,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa7, 0xfe, 0x6c, 0x07, 0x38, 0x57, 0x2c, 0xb3, 0x29, 0x00, 0x2f, 0x71, 0x98, 0x45, 0x2e, 0x96, 0x84, 0x20,
            0x27, 0x14, 0x3a, 0x32, 0xf1, 0x12, 0x78, 0xd8, 0x1a, 0xa1, 0x7f, 0x2f, 0x38, 0x6a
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
      0xc0,
      0x79,
      0x04,
      0x4c,
      0xbc,
      0x08,
      0xcd,
      0x55,
      0x18,
      0x22,
      0xc4,
      0xc6,
      0x14,
      0x13,
      0x55,
      0xf2
    ] => Some((
      2616,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb1, 0xdc, 0x39, 0x79, 0x3e, 0x06, 0xba, 0x2b, 0x09, 0x80, 0x7f, 0xca, 0x78, 0xed, 0xfc, 0x63, 0xb3, 0x8a,
            0x41, 0x93, 0xce, 0x42, 0x05, 0x03, 0x4c, 0x0b, 0xc6, 0x9e, 0xb6, 0x57, 0x79, 0x52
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
      0xca,
      0x17,
      0x54,
      0x66,
      0x30,
      0xce,
      0x90,
      0x4f,
      0x4a,
      0xbd,
      0x73,
      0x2b,
      0x5d,
      0xb7,
      0x0f,
      0xaf
    ] => Some((
      2617,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc0, 0x5c, 0x81, 0x6d, 0x3c, 0x39, 0xd3, 0x49, 0x25, 0x26, 0xe6, 0x11, 0x02, 0x23, 0x70, 0xc7, 0x7e, 0xfe,
            0xbd, 0x13, 0x7b, 0x0e, 0x8c, 0x51, 0xf2, 0x99, 0x9c, 0x2f, 0x04, 0x86, 0x36, 0x8c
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
      0xba,
      0x11,
      0x98,
      0x76,
      0x27,
      0x85,
      0xee,
      0x59,
      0x47,
      0x5c,
      0x04,
      0x0c,
      0xa9,
      0xb0,
      0x75,
      0x65
    ] => Some((
      2618,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x38, 0xb4, 0x52, 0x36, 0x80, 0x0d, 0xd7, 0xb3, 0xc3, 0x43, 0x36, 0xd3, 0xda, 0x88, 0x84, 0x2c, 0x9e, 0x26,
            0x27, 0x85, 0xfe, 0xee, 0x13, 0xa4, 0xcf, 0x7f, 0xd5, 0x61, 0xfd, 0x4b, 0x4e, 0xaa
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
      0x77,
      0x17,
      0xda,
      0x1a,
      0x06,
      0xa3,
      0xff,
      0x01,
      0x42,
      0x2e,
      0xd1,
      0x43,
      0x01,
      0x5d,
      0x1f,
      0x16
    ] => Some((
      2619,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x93, 0xc4, 0x06, 0x52, 0x2c, 0xbf, 0xf0, 0x49, 0xa5, 0x5d, 0x28, 0x10, 0x68, 0x55, 0x92, 0xd7, 0x66, 0xc2,
            0x0a, 0xd7, 0xf3, 0x86, 0x77, 0x95, 0xd3, 0xef, 0x76, 0xd9, 0x8a, 0x16, 0x03, 0x93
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
      0xfc,
      0x33,
      0x40,
      0xcb,
      0xef,
      0x9b,
      0xac,
      0x82,
      0x72,
      0xa8,
      0x1b,
      0x0d,
      0x94,
      0x6c,
      0xd8,
      0x31
    ] => Some((
      2620,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6a, 0xed, 0x96, 0xa8, 0x52, 0xe3, 0x41, 0x4b, 0x03, 0x54, 0x62, 0x27, 0xeb, 0xc8, 0x14, 0x52, 0xa5, 0xde,
            0xbc, 0x21, 0xa1, 0x7c, 0x5b, 0x2e, 0x30, 0x41, 0x68, 0x1d, 0xcb, 0xf1, 0xde, 0x10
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
      0x66,
      0x26,
      0x20,
      0x6f,
      0x47,
      0xaf,
      0x34,
      0x84,
      0x95,
      0x96,
      0x12,
      0xf7,
      0x39,
      0x13,
      0x0f,
      0x82
    ] => Some((
      2621,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdc, 0x9b, 0x4f, 0x93, 0xfc, 0x72, 0xf1, 0x30, 0x25, 0x11, 0x5a, 0x34, 0x37, 0x98, 0x79, 0xac, 0x84, 0xca,
            0x9b, 0x8d, 0xe4, 0x37, 0x4b, 0xf7, 0x9b, 0xd5, 0x1d, 0x8c, 0x99, 0x24, 0xbf, 0xd0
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
      0x17,
      0xf3,
      0x84,
      0xa8,
      0x36,
      0x03,
      0xa1,
      0xd1,
      0xe8,
      0xb5,
      0x15,
      0xad,
      0x58,
      0x3f,
      0xad,
      0xd5
    ] => Some((
      2622,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x55, 0x39, 0x4c, 0xd0, 0x48, 0xab, 0xa5, 0xda, 0xc6, 0x4a, 0xb0, 0x6d, 0x4a, 0x9c, 0x7d, 0x7c, 0xdb, 0xeb,
            0xbc, 0xf9, 0x3e, 0x17, 0x2e, 0x9b, 0xb1, 0x4c, 0x1c, 0x30, 0xbb, 0x0d, 0x45, 0x93
          ]
        },
        argument_count: 1,
        result_kind: 9,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xab,
      0x0c,
      0xf8,
      0x7f,
      0x8a,
      0xac,
      0x17,
      0xbd,
      0x87,
      0xdc,
      0xd5,
      0xf6,
      0x17,
      0x69,
      0x7f,
      0x09
    ] => Some((
      2623,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x62, 0x38, 0xaa, 0xda, 0xda, 0x1f, 0x48, 0x35, 0x2a, 0x8e, 0xbf, 0x81, 0xa5, 0xcb, 0x3a, 0xc9, 0xc1, 0xf9,
            0x50, 0x1f, 0x78, 0xed, 0x47, 0x16, 0xec, 0x6d, 0x8d, 0x68, 0x57, 0x4e, 0xe0, 0x3e
          ]
        },
        argument_count: 1,
        result_kind: 9,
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
    2592 => {
      if args.len() != 10 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUldManager::setup_component_from_uld_resource_handle_52bd293637(
        receiver as *mut crate::native::component::gui::AtkUldManager,
        context,
        (check(args, 0, 11, 8)?) as *mut u8,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 11, 8)?) as *mut u16,
        (check(args, 3, 11, 8)?) as *mut crate::native::component::gui::AtkUldAsset,
        (check(args, 4, 11, 8)?) as *mut crate::native::component::gui::AtkUldPartsList,
        (check(args, 5, 3, 16)?) as u16,
        (check(args, 6, 3, 16)?) as u16,
        (check(args, 7, 11, 8)?) as *mut crate::native::component::gui::AtkResourceRendererManager,
        (check_bool(args, 8)?) as u8,
        (check_bool(args, 9)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2593 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUldManager::setup_component_timeline_from_uld_resource_handle_eae8a9f794(
        receiver as *mut crate::native::component::gui::AtkUldManager,
        context,
        (check(args, 0, 11, 8)?) as *mut u8,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 11, 8)?) as *mut crate::native::component::gui::AtkTimelineManager,
        (check(args, 3, 11, 8)?) as *mut crate::native::component::gui::AtkResNode
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2594 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUldManager::setup_from_uld_resource_handle_20a2e4cf0f(
        receiver as *mut crate::native::component::gui::AtkUldManager,
        context,
        (check(args, 0, 11, 8)?) as *mut u8,
        (check(args, 1, 11, 8)?) as *mut u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2595 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUldManager::setup_text_ac4b4c3cd3(
        receiver as *mut crate::native::component::gui::AtkUldManager,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2596 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUldManager::setup_text_recursive_7dc7c17a40(
        receiver as *mut crate::native::component::gui::AtkUldManager,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2597 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUldManager::setup_texture_49e6cae5cd(
        receiver as *mut crate::native::component::gui::AtkUldManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::memory::IMemorySpace,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::AtkResNode,
        (check(args, 2, 11, 8)?) as *mut *mut crate::native::component::gui::AtkUldPartsList,
        (check(args, 3, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2598 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUldManager::setup_timeline_from_uld_resource_handle_ba6d0c5b89(
        receiver as *mut crate::native::component::gui::AtkUldManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::memory::IMemorySpace,
        (check(args, 1, 11, 8)?) as *mut u8,
        (check(args, 2, 11, 8)?) as *mut u8,
        (check(args, 3, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2599 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUldManager::update_draw_node_list_5a795c1b96(
        receiver as *mut crate::native::component::gui::AtkUldManager,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2600 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::check_window_collision_at_coords_a7241d8fed(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 4, 16)?) as i16,
        (check(args, 1, 4, 16)?) as i16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2601 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::clear_operation_guide_b28c33ed59(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2602 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::close_59c5b45945(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2603 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::contains_node_4570c70d95(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkResNode
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2604 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::ctor_0ed9c5c971(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2605 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::destructor_d6f61f8757(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2606 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::draw_f29b3bfa35(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2607 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::finalizer_007d01a8e9(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2608 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::fire_callback_3804b1774d(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::AtkValue,
        (check_bool(args, 2)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2609 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::fire_callback_int_f366ff23b2(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2610 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::fire_callback_with_result_25667c4a8c(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkValue,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 11, 8)?) as *mut crate::native::component::gui::AtkValue
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2611 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::fire_close_callback_cff959c8dd(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2612 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::focus_a395fd1c7a(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2613 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::get_component_button_by_id_d8821dce15(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2614 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::get_component_by_node_id_a2fd53190a(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2615 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::get_component_list_by_id_08c15f5bad(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2616 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::get_global_ui_scale_c079044cbc(context)
        .map(|result| value(VALUE_F32, result.to_bits() as u64))
        .map_err(status)
    }
    2617 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::get_image_node_by_id_ca17546630(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2618 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::get_node_by_id_ba11987627(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2619 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::get_position_7717da1a06(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 11, 8)?) as *mut i16,
        (check(args, 1, 11, 8)?) as *mut i16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2620 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::get_root_bounds_fc3340cbef(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::math::Bounds
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2621 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::get_root_node_6626206f47(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2622 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::get_scaled_height_17f384a836(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    2623 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::get_scaled_width_ab0cf87f8a(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
