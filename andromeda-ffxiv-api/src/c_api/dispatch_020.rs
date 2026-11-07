use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xc3,
      0x2b,
      0x6e,
      0x3d,
      0xd8,
      0x1a,
      0x95,
      0x04,
      0x63,
      0x76,
      0x1c,
      0xc0,
      0x69,
      0x6a,
      0x33,
      0x54
    ] => Some((
      640,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4e, 0x18, 0x4a, 0x57, 0xc6, 0x4d, 0xe2, 0xba, 0x7c, 0xfd, 0x05, 0x9b, 0xdc, 0x17, 0xbf, 0xd9, 0x07, 0xf9,
            0xf1, 0x08, 0x14, 0xfc, 0x6d, 0x64, 0xfb, 0xee, 0x91, 0x60, 0xff, 0xd6, 0x56, 0x20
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
      0x6b,
      0xa6,
      0x14,
      0x35,
      0xc9,
      0x55,
      0x78,
      0x24,
      0x6c,
      0x48,
      0xea,
      0x8f,
      0x5b,
      0x8e,
      0x45,
      0xd5
    ] => Some((
      641,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3f, 0x9b, 0x4e, 0x18, 0x79, 0xb6, 0x7d, 0x4c, 0x43, 0x22, 0x77, 0x8a, 0x63, 0x7b, 0xa0, 0xba, 0x05, 0xd1,
            0x38, 0x73, 0x87, 0xc8, 0x87, 0x10, 0xc0, 0x90, 0x39, 0xbf, 0xaf, 0x96, 0x8b, 0x02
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
      0xe2,
      0x01,
      0x29,
      0x2e,
      0x82,
      0xe5,
      0xca,
      0xa2,
      0xad,
      0xdb,
      0xfc,
      0x56,
      0x30,
      0xc8,
      0x01,
      0x85
    ] => Some((
      642,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x67, 0x1c, 0xd9, 0x24, 0xf2, 0xdf, 0x7e, 0x05, 0xa6, 0x82, 0xd1, 0x09, 0x73, 0xc7, 0x0d, 0xca, 0x1c, 0xfa,
            0x23, 0xe3, 0xf6, 0xc5, 0x6a, 0x10, 0x41, 0x25, 0x9c, 0x3b, 0x49, 0x90, 0x1f, 0x87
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
      0x2a,
      0x04,
      0xb4,
      0x3e,
      0x47,
      0xb1,
      0x61,
      0xe1,
      0xb0,
      0xb1,
      0xc9,
      0x8e,
      0x17,
      0x76,
      0x81,
      0xa9
    ] => Some((
      643,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x61, 0xd1, 0xc8, 0x9e, 0x21, 0x4b, 0x57, 0xb3, 0x6e, 0x22, 0x2b, 0x91, 0x22, 0x49, 0xb7, 0xc7, 0x94, 0x78,
            0xb7, 0x4f, 0x92, 0xa1, 0x17, 0x9d, 0x13, 0x28, 0x50, 0x4e, 0x57, 0x96, 0xe1, 0x13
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
      0xe7,
      0xfd,
      0x1a,
      0x75,
      0xef,
      0x78,
      0xc2,
      0x5e,
      0xf5,
      0xb1,
      0x68,
      0x21,
      0x4c,
      0x39,
      0xde,
      0x4f
    ] => Some((
      644,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x99, 0x0c, 0xde, 0xbb, 0xb0, 0x57, 0x8a, 0x24, 0xdd, 0xab, 0xb3, 0x4f, 0xb2, 0x7b, 0xff, 0xbc, 0x2a, 0xc4,
            0x4b, 0x8b, 0xa7, 0x97, 0x03, 0x4b, 0xee, 0xfe, 0xa5, 0x74, 0x76, 0x30, 0x5a, 0x3f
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
      0x6c,
      0x7d,
      0x20,
      0x93,
      0x0d,
      0x37,
      0x31,
      0xdc,
      0xca,
      0xe6,
      0x08,
      0xc8,
      0x41,
      0x79,
      0x59,
      0x39
    ] => Some((
      645,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x57, 0xc5, 0x95, 0xa7, 0x02, 0x34, 0xd3, 0x5e, 0xca, 0x27, 0x74, 0x5c, 0x5b, 0x3a, 0x77, 0xa2, 0x61, 0xf3,
            0xae, 0xc7, 0xba, 0x60, 0x0d, 0xa1, 0xff, 0x80, 0x98, 0xa7, 0xef, 0xf2, 0x6f, 0x96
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
      0x3e,
      0xb2,
      0x21,
      0x4f,
      0x2f,
      0xeb,
      0x48,
      0x9f,
      0x3a,
      0x83,
      0xe7,
      0xc4,
      0xb4,
      0xed,
      0x90,
      0x48
    ] => Some((
      646,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc5, 0xdd, 0xa5, 0xfb, 0xab, 0x56, 0xf8, 0x9e, 0x66, 0x0d, 0x93, 0x68, 0xea, 0x06, 0xa0, 0xd9, 0x1c, 0x4f,
            0xe1, 0x95, 0x7c, 0xb6, 0xfc, 0x15, 0xb4, 0xeb, 0x17, 0x1f, 0x2d, 0x15, 0x35, 0xe3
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
      0xdf,
      0x00,
      0xea,
      0xfd,
      0xbd,
      0xde,
      0x5a,
      0xc4,
      0x0f,
      0x04,
      0x9b,
      0x9e,
      0x41,
      0xaf,
      0x43,
      0x9d
    ] => Some((
      647,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdf, 0x32, 0x47, 0x68, 0xe0, 0x15, 0xe4, 0x94, 0xa2, 0xf9, 0xd6, 0x9d, 0x4f, 0xb3, 0x7a, 0x97, 0xf7, 0xd6,
            0x44, 0xe9, 0x34, 0x11, 0x7f, 0xde, 0xba, 0x5d, 0x87, 0x33, 0x99, 0xba, 0xff, 0x04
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
      0xfb,
      0xf4,
      0x6c,
      0xfa,
      0x14,
      0x2f,
      0x39,
      0xb8,
      0x07,
      0xed,
      0x86,
      0xd6,
      0xe8,
      0x00,
      0x07
    ] => Some((
      648,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x47, 0x5c, 0x7f, 0xa0, 0x51, 0x16, 0x24, 0xd6, 0xf2, 0x06, 0xf2, 0xb5, 0xc1, 0x56, 0x5b, 0x9a, 0x7c, 0x06,
            0x78, 0x23, 0x50, 0xf0, 0x40, 0x65, 0x41, 0x94, 0x9d, 0xee, 0x13, 0x81, 0xa8, 0x0b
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
      0xcc,
      0x1f,
      0x30,
      0xfa,
      0x29,
      0x05,
      0xbe,
      0x05,
      0x16,
      0x4c,
      0xa8,
      0x70,
      0x61,
      0xe3,
      0x80,
      0xab
    ] => Some((
      649,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8d, 0xf6, 0x12, 0x9e, 0x07, 0x41, 0x27, 0x75, 0x3d, 0x47, 0x44, 0x6d, 0xec, 0x93, 0xfa, 0x34, 0x93, 0xea,
            0xf3, 0x86, 0x8b, 0x1e, 0xb9, 0x40, 0x8a, 0x8c, 0xd8, 0x7e, 0x47, 0x2b, 0xb6, 0xc3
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
      0x77,
      0x3a,
      0x14,
      0xe6,
      0x5d,
      0xff,
      0x98,
      0x8d,
      0xe8,
      0x3c,
      0x91,
      0xfd,
      0x63,
      0x4d,
      0x3f,
      0x86
    ] => Some((
      650,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2c, 0x47, 0x70, 0x0f, 0xd8, 0xc9, 0xb3, 0x78, 0x96, 0x98, 0xbf, 0x4f, 0xa1, 0x68, 0xdc, 0x24, 0xe0, 0xd2,
            0x2a, 0x4d, 0x7e, 0x2b, 0x8a, 0x20, 0x12, 0xca, 0x6e, 0xb6, 0xc2, 0xc6, 0x99, 0x07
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
      0x5f,
      0xb4,
      0xbf,
      0xb5,
      0xee,
      0xdc,
      0x6c,
      0x1b,
      0x12,
      0xde,
      0xae,
      0x02,
      0x1b,
      0x76,
      0xb2,
      0x94
    ] => Some((
      651,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd4, 0x54, 0x6e, 0xe7, 0x6b, 0xb8, 0xd8, 0xcb, 0xbd, 0x98, 0x03, 0xaa, 0x81, 0xaa, 0xd8, 0x7d, 0xe9, 0x98,
            0x82, 0xb3, 0x7b, 0xa4, 0xf9, 0x18, 0xf6, 0x51, 0xa5, 0x05, 0x0e, 0x31, 0xd1, 0x23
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
      0x34,
      0xb5,
      0x85,
      0xbb,
      0x01,
      0x8d,
      0xb2,
      0x56,
      0xd8,
      0x28,
      0x3e,
      0x3c,
      0x1f,
      0xfd,
      0xfc,
      0x81
    ] => Some((
      652,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xef, 0x0d, 0x30, 0xa0, 0x33, 0xc1, 0xb9, 0x69, 0x74, 0x9c, 0x72, 0xff, 0x52, 0xa4, 0xd2, 0xa9, 0x42, 0x7f,
            0x7d, 0x0e, 0x28, 0xe3, 0x9c, 0x0a, 0x66, 0x7f, 0x78, 0x1e, 0x8c, 0x00, 0xe4, 0xf9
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
      0x42,
      0x0f,
      0xd1,
      0x24,
      0x96,
      0xe2,
      0xb0,
      0x79,
      0x0f,
      0x29,
      0xbb,
      0xaf,
      0x34,
      0xc4,
      0x68,
      0x85
    ] => Some((
      653,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x66, 0xce, 0xfd, 0xf2, 0xbf, 0x6e, 0xda, 0xf8, 0x11, 0xda, 0x19, 0xa6, 0x91, 0x9b, 0x92, 0xf2, 0xf6, 0x0c,
            0xe2, 0x93, 0x6a, 0xc8, 0x9b, 0x58, 0xa6, 0x36, 0x7b, 0xb4, 0x6a, 0x84, 0x5f, 0xe2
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
      0x80,
      0x0a,
      0xe1,
      0x28,
      0x16,
      0x38,
      0x33,
      0xcd,
      0x89,
      0x9d,
      0x29,
      0xae,
      0x34,
      0x39,
      0x5c,
      0x51
    ] => Some((
      654,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4f, 0x4a, 0x47, 0x63, 0x76, 0xab, 0xe0, 0xef, 0xc1, 0xed, 0xb2, 0xd5, 0x27, 0x7a, 0x30, 0x15, 0x1f, 0x24,
            0xde, 0xae, 0xa4, 0x7c, 0x60, 0xd3, 0x46, 0x77, 0x2d, 0xd7, 0x38, 0x7d, 0x67, 0x8e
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
      0x09,
      0xcb,
      0xe8,
      0x59,
      0xdf,
      0x3b,
      0x86,
      0x13,
      0x58,
      0x54,
      0xa7,
      0x6a,
      0x05,
      0xda,
      0x45,
      0x2e
    ] => Some((
      655,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x55, 0xbe, 0x94, 0xdd, 0x42, 0xdb, 0x57, 0x6c, 0xa3, 0x17, 0x98, 0x18, 0x7a, 0xc5, 0x2b, 0x85, 0x2a, 0xb1,
            0x99, 0x36, 0x24, 0x62, 0x14, 0x20, 0xf2, 0x85, 0xa0, 0x55, 0x6c, 0x7a, 0x88, 0xed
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
      0xbc,
      0xbd,
      0x74,
      0x8a,
      0xa0,
      0x09,
      0x76,
      0x55,
      0xf0,
      0xef,
      0x77,
      0x6b,
      0x27,
      0x0a,
      0x20,
      0x0b
    ] => Some((
      656,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5a, 0x93, 0x4c, 0x09, 0xe2, 0xba, 0xfc, 0x06, 0xf3, 0x64, 0x3f, 0x1d, 0x39, 0xcd, 0xd7, 0x8a, 0xca, 0xa0,
            0xeb, 0x10, 0x4a, 0xf4, 0xb2, 0xa0, 0x92, 0xf8, 0x00, 0xe2, 0x6f, 0xac, 0x02, 0x7c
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
      0x5e,
      0xb4,
      0x10,
      0x5a,
      0x09,
      0x12,
      0x8c,
      0xb3,
      0xee,
      0x4a,
      0x48,
      0x8c,
      0x1d,
      0x4a,
      0xde,
      0x33
    ] => Some((
      657,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x66, 0x9c, 0xf7, 0x01, 0x43, 0x4e, 0xda, 0x25, 0x3d, 0xcf, 0x26, 0x34, 0x33, 0x9e, 0xd0, 0xf1, 0x1f, 0x9d,
            0xea, 0x56, 0xbe, 0x2c, 0xa8, 0xbf, 0xa9, 0x0f, 0xf7, 0x97, 0x0d, 0xe0, 0x12, 0x3d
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
      0x8a,
      0xa0,
      0x56,
      0x72,
      0x99,
      0x1e,
      0x60,
      0x61,
      0xf8,
      0xa4,
      0x3d,
      0xe0,
      0x32,
      0x4b,
      0xe4,
      0x96
    ] => Some((
      658,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x82, 0x04, 0xca, 0x1a, 0x9f, 0x04, 0x15, 0x13, 0x31, 0xb1, 0xbc, 0x6d, 0xa3, 0x27, 0x5e, 0x32, 0x1d, 0x21,
            0x4b, 0xaa, 0x64, 0x25, 0x50, 0x36, 0xc4, 0xee, 0x64, 0x0d, 0x6d, 0xb3, 0x77, 0x2f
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
      0x1e,
      0xa8,
      0xff,
      0xc5,
      0x72,
      0x26,
      0x3a,
      0x93,
      0xf1,
      0xab,
      0x3f,
      0x62,
      0xc9,
      0xd4,
      0xee,
      0x6e
    ] => Some((
      659,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6d, 0x35, 0x99, 0x1f, 0x53, 0x8d, 0x2f, 0xe9, 0xce, 0xfc, 0xef, 0xe6, 0x26, 0xcf, 0x48, 0x19, 0xa3, 0xad,
            0x10, 0xcc, 0x73, 0xdd, 0xc4, 0xa9, 0x00, 0x00, 0xb1, 0x7a, 0xd7, 0x52, 0xb3, 0x87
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
      0x4a,
      0x57,
      0x4a,
      0xdf,
      0x9a,
      0x90,
      0x56,
      0xa6,
      0x99,
      0x74,
      0xff,
      0x0e,
      0x0c,
      0xd7,
      0x02
    ] => Some((
      660,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcf, 0xe9, 0x4c, 0x15, 0xb8, 0xdf, 0x9d, 0xbf, 0xe2, 0xb5, 0xdc, 0x4d, 0x2b, 0xea, 0xb9, 0xb3, 0xca, 0x05,
            0x0f, 0xe6, 0x3a, 0x11, 0x41, 0xcf, 0x11, 0xe8, 0x90, 0x17, 0x26, 0x13, 0x50, 0x94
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
      0x82,
      0x9f,
      0x4a,
      0x45,
      0x96,
      0xb4,
      0xd2,
      0xb0,
      0x35,
      0xc4,
      0x40,
      0xe3,
      0x66,
      0x0d,
      0xab,
      0xf2
    ] => Some((
      661,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5d, 0xee, 0xbe, 0xc9, 0x57, 0x6d, 0xd4, 0xce, 0x1a, 0x57, 0x78, 0x29, 0x14, 0xeb, 0xf5, 0x9d, 0xde, 0xdb,
            0x72, 0xc2, 0x62, 0x40, 0x5c, 0x71, 0xf5, 0x11, 0xe0, 0xea, 0xc8, 0x26, 0xfc, 0x90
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
      0x60,
      0x9f,
      0xab,
      0x1c,
      0x69,
      0x84,
      0xdf,
      0x4e,
      0x78,
      0x7d,
      0x9a,
      0x19,
      0x2c,
      0x2b,
      0x22
    ] => Some((
      662,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9c, 0x04, 0xae, 0xb5, 0x42, 0xed, 0x98, 0x85, 0xf2, 0xa1, 0x97, 0x0d, 0x2d, 0x66, 0x6e, 0x94, 0x81, 0x17,
            0x7a, 0x4b, 0x8d, 0x32, 0xdd, 0x58, 0xfe, 0x53, 0x24, 0xe7, 0x7e, 0xa7, 0x4f, 0xb1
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
      0xf2,
      0x4a,
      0x89,
      0x7c,
      0xa7,
      0x87,
      0x18,
      0x16,
      0x6c,
      0xd4,
      0x69,
      0x94,
      0x34,
      0x1a,
      0x92,
      0x9f
    ] => Some((
      663,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcd, 0x7b, 0x59, 0x64, 0x55, 0xe5, 0x33, 0x6c, 0xcf, 0xca, 0xf5, 0xfa, 0xa5, 0xc4, 0x80, 0x38, 0x23, 0xac,
            0x5c, 0x03, 0x2b, 0xb4, 0xdb, 0xdc, 0x57, 0x9b, 0xb6, 0x40, 0x03, 0xc8, 0x53, 0x1e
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
      0x00,
      0xd0,
      0x77,
      0x27,
      0x17,
      0x9e,
      0x40,
      0x86,
      0xdd,
      0xd0,
      0x19,
      0x15,
      0xcc,
      0x0d,
      0x62,
      0x55
    ] => Some((
      664,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x89, 0x5e, 0x69, 0x69, 0x84, 0xc7, 0xd2, 0x0d, 0x51, 0x5f, 0x73, 0xc0, 0x56, 0xbc, 0x1f, 0x1a, 0x3e, 0xda,
            0xb6, 0xbb, 0x8b, 0x09, 0x2b, 0x58, 0x36, 0x34, 0x9f, 0x6d, 0xd5, 0x88, 0x37, 0x2f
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
      0xef,
      0x3b,
      0xed,
      0xff,
      0x45,
      0xab,
      0xe0,
      0x7b,
      0x40,
      0x76,
      0xf9,
      0x87,
      0xf4,
      0x90,
      0xa4,
      0x72
    ] => Some((
      665,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7c, 0x63, 0x05, 0x2d, 0xec, 0xdf, 0xb6, 0x6e, 0xf6, 0xcb, 0x8f, 0x68, 0x7f, 0x7b, 0x3c, 0x47, 0x1d, 0xc8,
            0x16, 0x0e, 0xc5, 0x4f, 0x77, 0x93, 0x92, 0x4e, 0xba, 0xe8, 0x56, 0xb4, 0xaa, 0x34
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
      0xc5,
      0x05,
      0x20,
      0x95,
      0x98,
      0xe3,
      0x24,
      0x05,
      0xc0,
      0x8a,
      0x15,
      0x02,
      0xd3,
      0x8b,
      0x9a,
      0x9e
    ] => Some((
      666,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3a, 0x2b, 0x98, 0xb4, 0xf6, 0x91, 0x9e, 0xd6, 0x56, 0x03, 0x9e, 0x71, 0x0f, 0x12, 0x21, 0x8d, 0x69, 0x0a,
            0x2e, 0x0b, 0xb6, 0x51, 0x3d, 0x22, 0x13, 0x52, 0x40, 0xc2, 0xb1, 0x22, 0x54, 0x2e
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
      0x31,
      0xb5,
      0x94,
      0x1f,
      0xa1,
      0xe8,
      0xf4,
      0xb6,
      0x12,
      0x9a,
      0xb7,
      0xe8,
      0x80,
      0xdb,
      0x6f,
      0x4d
    ] => Some((
      667,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x08, 0xf5, 0x70, 0xc6, 0x7d, 0x11, 0x0f, 0xee, 0x60, 0x60, 0x5e, 0xf2, 0x26, 0x59, 0xa6, 0x1a, 0xe5, 0x46,
            0xde, 0xe0, 0xc4, 0x44, 0xd6, 0x4c, 0x4a, 0xe9, 0x24, 0xfe, 0x48, 0xcc, 0xf8, 0xa4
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
      0x71,
      0x72,
      0x66,
      0x71,
      0xd8,
      0x50,
      0x6a,
      0xf4,
      0x67,
      0x61,
      0xd2,
      0x58,
      0x0b,
      0x2e,
      0x1b,
      0x1d
    ] => Some((
      668,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdc, 0x94, 0x3f, 0x0f, 0x2c, 0xcc, 0x48, 0xc1, 0xb8, 0x72, 0x08, 0xe2, 0x62, 0x2c, 0x21, 0x16, 0x3e, 0xb3,
            0x1f, 0xfa, 0x72, 0x9a, 0xe6, 0x22, 0xac, 0x00, 0xec, 0x79, 0xf7, 0xca, 0xe1, 0x56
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
      0x92,
      0x70,
      0x14,
      0xe8,
      0x47,
      0xe6,
      0x05,
      0x6c,
      0x16,
      0x50,
      0xad,
      0x8c,
      0x50,
      0x07,
      0x6a,
      0x45
    ] => Some((
      669,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x89, 0x9f, 0x4b, 0x62, 0x31, 0xc6, 0x02, 0xcf, 0x9d, 0x8f, 0x0a, 0x2d, 0xcb, 0x2a, 0xbe, 0x34, 0x32, 0x07,
            0x63, 0x23, 0xec, 0xeb, 0xa4, 0xa0, 0x88, 0x78, 0x44, 0x74, 0x0f, 0x63, 0x98, 0x25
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
      0x7b,
      0xb0,
      0xaf,
      0x29,
      0x15,
      0xa8,
      0xac,
      0x27,
      0xfd,
      0xd6,
      0x63,
      0x03,
      0x54,
      0x8c,
      0x74,
      0x2e
    ] => Some((
      670,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x07, 0x7a, 0x44, 0x6e, 0x3a, 0xb5, 0xbc, 0x02, 0xdc, 0x72, 0xc6, 0xfe, 0xd8, 0x6a, 0x83, 0xd4, 0xbc, 0x83,
            0x54, 0x96, 0x5c, 0x36, 0x71, 0x9e, 0xbc, 0x6f, 0xd5, 0xa9, 0xc4, 0x01, 0x72, 0xed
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
      0x0e,
      0xfe,
      0x29,
      0x14,
      0x34,
      0x05,
      0x59,
      0x46,
      0xa2,
      0xd2,
      0x19,
      0x94,
      0x95,
      0xdd,
      0x47,
      0x8d
    ] => Some((
      671,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc4, 0x76, 0xb1, 0x8d, 0x60, 0x01, 0x82, 0x4d, 0x08, 0x0a, 0x0b, 0xee, 0x10, 0x0f, 0x4f, 0x8e, 0x62, 0x76,
            0x4c, 0xb8, 0x35, 0x87, 0xa7, 0xef, 0x21, 0x70, 0xff, 0x26, 0x86, 0x11, 0xe8, 0x28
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
    640 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::has_one_player_per_job_details_c32b6e3dd8(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    641 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_additional_loot_rules_available_6ba61435c9(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    642 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_alliance_registration_allowed_e201292e82(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    643 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_battle_mentor_with_current_certification_only_2a04b43e47(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    644 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_completed_e7fd1a75ef(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    645 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_consumable_item_allowed_6c7d20930d(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    646 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_crystalline_conflict_3eb2214f2f(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    647 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_current_unreal_df00eafdbd(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    648 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_duty_recorder_allowed_15fbf46cfa(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    649 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_explorer_mode_allowed_cc1f30fa29(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    650 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_fixed_item_level_sync_773a14e65d(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    651 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_grand_company_required_5fb4bfb5ee(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    652 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_high_end_duty_34b585bb01(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    653 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_highest_average_item_level_applied_420fd12496(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    654 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_in_duty_finder_and_is_unlocked_800ae12816(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    655 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_in_duty_finder_09cbe859df(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    656 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_limited_job_allowed_bcbd748aa0(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    657 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_limited_time_bonus_5eb4105a09(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    658 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_matching_for_alliances_unavailable_8aa0567299(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    659 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_member_required_in_every_party_1ea8ffc572(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    660 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_minimum_il_allowed_224a574adf(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    661 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_only_pv_p_team_members_829f4a4596(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    662 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_phoenix_down_allowed_8f609fab1c(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    663 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_pv_p_f24a897ca7(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    664 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_registration_allowed_from_any_data_center_00d0772717(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    665 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_registration_data_center_limited_ef3bedff45(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    666 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_registration_home_world_limited_c505209598(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    667 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_replacement_allowed_31b5941fa1(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    668 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_role_independent_71726671d8(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    669 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_separated_dps_roles_927014e847(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    670 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_separated_healer_roles_7bb0af2915(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    671 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_unlocked_0efe291434(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
