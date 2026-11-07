use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x4d,
      0x21,
      0xa1,
      0x87,
      0xe1,
      0x0b,
      0x92,
      0xec,
      0x40,
      0xfb,
      0xc7,
      0x8a,
      0x55,
      0x8f,
      0xcc,
      0xe8
    ] => Some((
      768,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6d, 0x39, 0xed, 0xe8, 0x18, 0xad, 0x52, 0x37, 0x10, 0x71, 0x14, 0x76, 0xa9, 0x78, 0xda, 0x67, 0x12, 0x24,
            0xf9, 0xb5, 0xd5, 0x47, 0x9f, 0x15, 0xb5, 0x1e, 0xa6, 0x4d, 0x4f, 0x88, 0x8d, 0x68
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
      0x96,
      0x68,
      0x09,
      0xdd,
      0x0b,
      0x71,
      0x5e,
      0xe8,
      0x26,
      0xbb,
      0x2d,
      0x6d,
      0x8a,
      0x02,
      0x61,
      0xd8
    ] => Some((
      769,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb7, 0x96, 0x0d, 0xf0, 0x23, 0x67, 0xd2, 0x99, 0x3d, 0xc9, 0x13, 0xc3, 0x5d, 0x7a, 0x4a, 0x44, 0x20, 0x23,
            0xf8, 0xf1, 0xd4, 0xe6, 0x8f, 0xc3, 0x62, 0x81, 0x0b, 0x22, 0x43, 0xea, 0x08, 0x29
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
      0x39,
      0xad,
      0x1b,
      0x6a,
      0x3d,
      0x2b,
      0xb6,
      0x4a,
      0x33,
      0xba,
      0x36,
      0xda,
      0x80,
      0x56,
      0xc9,
      0x6c
    ] => Some((
      770,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbb, 0x4d, 0xa1, 0x28, 0xcb, 0x8d, 0x6c, 0x16, 0x48, 0x61, 0x28, 0x59, 0xef, 0xc6, 0xad, 0x09, 0x67, 0x82,
            0xf5, 0xfd, 0x9f, 0xa6, 0x61, 0x33, 0x2e, 0x1a, 0xd9, 0xed, 0xef, 0xd6, 0xeb, 0x40
          ]
        },
        argument_count: 1,
        result_kind: 3,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xde,
      0x02,
      0x52,
      0x1b,
      0x57,
      0xe7,
      0x24,
      0x7a,
      0xe1,
      0x9d,
      0x87,
      0xde,
      0x8c,
      0x5d,
      0xd0,
      0x4d
    ] => Some((
      771,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4b, 0x2e, 0x0f, 0x55, 0x9c, 0xb3, 0xc5, 0x94, 0x96, 0xa7, 0x30, 0x7c, 0x2b, 0x22, 0x54, 0xd1, 0x06, 0x14,
            0x90, 0x32, 0x50, 0xca, 0x0b, 0xf8, 0x3f, 0xc6, 0xab, 0x9b, 0x0f, 0x48, 0xb0, 0xf0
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
      0x74,
      0xe2,
      0xf6,
      0x86,
      0x0f,
      0x0c,
      0x6f,
      0x78,
      0x8f,
      0x08,
      0x9c,
      0xa2,
      0xad,
      0x6c,
      0x59,
      0x46
    ] => Some((
      772,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc2, 0xc1, 0xb5, 0x86, 0x0b, 0x7a, 0x79, 0xb0, 0xc4, 0xa9, 0x3e, 0xff, 0x5d, 0x8f, 0x3d, 0x03, 0x49, 0x7c,
            0x8a, 0x1d, 0x71, 0xa8, 0x1e, 0x57, 0xb2, 0x4f, 0xfa, 0xe2, 0xd1, 0x13, 0x1b, 0x88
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
      0x52,
      0x39,
      0x05,
      0x1b,
      0x04,
      0xc9,
      0xbf,
      0x21,
      0xc9,
      0x71,
      0x3d,
      0x62,
      0x0c,
      0xee,
      0xb1,
      0xf1
    ] => Some((
      773,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd9, 0xd0, 0xeb, 0xd9, 0x67, 0x87, 0x96, 0xfe, 0xe2, 0x1a, 0x68, 0xb7, 0xd2, 0x87, 0x1b, 0xde, 0x6a, 0x41,
            0x81, 0xba, 0x14, 0x50, 0xf8, 0x7e, 0x4c, 0xe8, 0x3a, 0x1e, 0x4d, 0xaa, 0x2e, 0x36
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
      0x2e,
      0x5a,
      0x6b,
      0xc0,
      0x9e,
      0xf9,
      0xe7,
      0x6b,
      0xa5,
      0x0d,
      0x53,
      0x8f,
      0x22,
      0xa6,
      0x29,
      0xa6
    ] => Some((
      774,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x14, 0xa2, 0x0b, 0xc6, 0xe5, 0x18, 0x1b, 0x21, 0x3d, 0xf4, 0x71, 0x7f, 0x04, 0x12, 0x09, 0x84, 0xca, 0x7a,
            0xaa, 0x93, 0xff, 0xbc, 0xdd, 0xed, 0xce, 0xd2, 0x2f, 0x25, 0x16, 0x94, 0x3d, 0x6f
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
      0x21,
      0x67,
      0xc0,
      0xe3,
      0x69,
      0x56,
      0xb7,
      0x21,
      0x34,
      0xcc,
      0xda,
      0xcd,
      0xd1,
      0x49,
      0xa0
    ] => Some((
      775,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x60, 0x06, 0x7c, 0xa2, 0xef, 0xe3, 0x37, 0x2a, 0x4d, 0x1d, 0xee, 0x9e, 0x14, 0x9b, 0x63, 0x04, 0x72, 0xdd,
            0x02, 0xc8, 0xa0, 0xcf, 0x0c, 0x09, 0x3d, 0x90, 0xc9, 0xfd, 0xa0, 0xb9, 0x2d, 0x8f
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
      0x97,
      0x71,
      0xcd,
      0x4b,
      0x12,
      0xc6,
      0x9c,
      0x31,
      0xfa,
      0x33,
      0xd2,
      0x7b,
      0x45,
      0x16,
      0x9f
    ] => Some((
      776,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x81, 0x2b, 0xd6, 0x87, 0x06, 0x09, 0x3c, 0xe3, 0x93, 0x8f, 0xe7, 0x48, 0x34, 0xa1, 0xdd, 0xdf, 0x92, 0x6d,
            0x25, 0xf2, 0x20, 0x99, 0x98, 0x72, 0x51, 0xa2, 0x97, 0x1a, 0xe9, 0x91, 0x02, 0xad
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
      0x7c,
      0x65,
      0xcd,
      0xd0,
      0x6d,
      0xc8,
      0x09,
      0x69,
      0x34,
      0xd6,
      0x37,
      0xc7,
      0xca,
      0xb2,
      0xca,
      0xb9
    ] => Some((
      777,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe9, 0xb2, 0x80, 0xf0, 0x58, 0xc3, 0xa1, 0x3a, 0xc3, 0xc1, 0x38, 0x39, 0x04, 0x7a, 0xf0, 0xf9, 0xb0, 0xc0,
            0x34, 0xef, 0xbf, 0x72, 0xd6, 0x13, 0x72, 0xd9, 0x7c, 0x8f, 0x93, 0xf1, 0xa0, 0x02
          ]
        },
        argument_count: 4,
        result_kind: 5,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xa9,
      0x04,
      0x81,
      0x94,
      0xff,
      0x14,
      0xab,
      0xcd,
      0xab,
      0xaa,
      0xa0,
      0x51,
      0x85,
      0xd4,
      0x47,
      0x6a
    ] => Some((
      778,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x43, 0x71, 0x5b, 0x05, 0x08, 0xa0, 0x1e, 0x04, 0x31, 0x85, 0x0a, 0x7a, 0xef, 0xef, 0x5d, 0xed, 0xec, 0x02,
            0xf8, 0xa0, 0xac, 0x0c, 0x22, 0x73, 0xb2, 0x56, 0x4f, 0xbe, 0xe9, 0x43, 0xd7, 0x3e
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
      0x89,
      0x74,
      0xfa,
      0x76,
      0x51,
      0x8b,
      0x04,
      0xa5,
      0x8c,
      0x6e,
      0xa8,
      0xf6,
      0xe5,
      0x7e,
      0x72,
      0x39
    ] => Some((
      779,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0a, 0x86, 0x7a, 0xcc, 0x93, 0xd1, 0x56, 0x8d, 0x93, 0x56, 0x27, 0x22, 0xe3, 0x4b, 0x07, 0x41, 0x9f, 0x4a,
            0xa3, 0xef, 0xc8, 0x89, 0xb7, 0x1f, 0x5d, 0xd0, 0xb4, 0x70, 0x36, 0x99, 0x5b, 0x1d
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
      0x50,
      0x19,
      0xda,
      0x10,
      0xf2,
      0x10,
      0xd3,
      0x49,
      0x17,
      0xd9,
      0xbe,
      0x25,
      0x1e,
      0x62,
      0xde
    ] => Some((
      780,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x74, 0xf6, 0x28, 0x56, 0x3c, 0x5f, 0x3c, 0xe4, 0x42, 0xba, 0x8d, 0x36, 0x20, 0x48, 0xd7, 0x42, 0xe7, 0x54,
            0xf0, 0x27, 0x7f, 0xc3, 0x81, 0xee, 0x54, 0x21, 0xbb, 0x80, 0x46, 0xe4, 0x3f, 0x9b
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
      0x91,
      0xe0,
      0xe3,
      0x16,
      0x1c,
      0x4f,
      0xfd,
      0x9a,
      0x14,
      0x57,
      0x74,
      0xf6,
      0xbd,
      0x35,
      0x13,
      0xf7
    ] => Some((
      781,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe7, 0x5f, 0x59, 0x8b, 0x38, 0xbc, 0x34, 0x0c, 0x19, 0xfa, 0x5a, 0x7f, 0xdd, 0x0d, 0x14, 0xa2, 0xcf, 0x0c,
            0xde, 0x4e, 0xf1, 0x6c, 0x2b, 0x47, 0x11, 0x7a, 0x5e, 0x8d, 0x4e, 0x06, 0x3b, 0x68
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
      0xfa,
      0xe1,
      0x95,
      0x4e,
      0x2c,
      0xda,
      0x1d,
      0x62,
      0xbd,
      0x82,
      0x26,
      0x22,
      0x5f,
      0x73,
      0xfa,
      0x33
    ] => Some((
      782,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0a, 0xc1, 0x65, 0x73, 0xa9, 0xa6, 0x4f, 0x95, 0x72, 0x08, 0x62, 0x57, 0x77, 0xfd, 0x14, 0x8f, 0xa3, 0xa3,
            0x53, 0xfb, 0xab, 0x85, 0x86, 0xf6, 0xdb, 0x02, 0xf2, 0x02, 0x1e, 0x3c, 0x36, 0x46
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
      0x4a,
      0x13,
      0x50,
      0x55,
      0xd5,
      0x89,
      0x99,
      0xa6,
      0x19,
      0x64,
      0x68,
      0x79,
      0x1a,
      0x82,
      0x0c
    ] => Some((
      783,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc1, 0xec, 0x3e, 0x2d, 0xe7, 0xed, 0xa8, 0x37, 0x36, 0xd9, 0x2f, 0x5e, 0x71, 0xdf, 0xc9, 0x06, 0x6c, 0x64,
            0x5f, 0xba, 0x15, 0x57, 0xdf, 0x1d, 0xac, 0x43, 0x26, 0xf8, 0x6f, 0x20, 0x4d, 0xf0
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
      0xd5,
      0x0f,
      0x41,
      0xf6,
      0x10,
      0xab,
      0x53,
      0x24,
      0xa2,
      0xbf,
      0x6e,
      0xbc,
      0x73,
      0x69,
      0x99,
      0xc8
    ] => Some((
      784,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x34, 0x08, 0x98, 0x04, 0xa7, 0x87, 0x9f, 0x9d, 0x1e, 0xe2, 0x26, 0xd0, 0x72, 0xcf, 0x55, 0x74, 0xef, 0x55,
            0xae, 0xd0, 0x8a, 0x1b, 0x85, 0x1d, 0x0b, 0xaf, 0xfd, 0x8b, 0xca, 0x27, 0xe6, 0xd6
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
      0x76,
      0xc7,
      0xac,
      0x8b,
      0x7b,
      0xc4,
      0xc1,
      0xf7,
      0xa4,
      0x06,
      0x24,
      0x04,
      0x11,
      0x2d,
      0x38,
      0x3c
    ] => Some((
      785,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x62, 0xc8, 0xcf, 0xac, 0x09, 0xb0, 0x16, 0x39, 0xbf, 0x25, 0x73, 0x52, 0x2a, 0x0c, 0x81, 0xc7, 0xf7, 0xf6,
            0x28, 0xba, 0x0d, 0xd0, 0x3f, 0x90, 0xaa, 0x60, 0x72, 0xab, 0xd5, 0x5c, 0x1a, 0x9b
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
      0x16,
      0xf4,
      0xef,
      0x96,
      0x16,
      0xb9,
      0xa8,
      0x89,
      0x57,
      0x9e,
      0xb7,
      0xb3,
      0xee,
      0x79,
      0x86
    ] => Some((
      786,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd2, 0x30, 0x53, 0x4c, 0xc4, 0xcc, 0xb9, 0xf6, 0x4c, 0x39, 0x29, 0x04, 0xda, 0x50, 0xd9, 0xdc, 0xf9, 0xe2,
            0xcd, 0xb6, 0x4d, 0x69, 0x0a, 0xc0, 0x8f, 0x2f, 0xac, 0x74, 0xbb, 0x86, 0xbb, 0xf6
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
      0x96,
      0xb9,
      0xc8,
      0xf7,
      0x7d,
      0x19,
      0x8d,
      0x9f,
      0x2c,
      0x55,
      0x60,
      0x47,
      0xd5,
      0xc9,
      0x09,
      0x04
    ] => Some((
      787,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0a, 0xda, 0x24, 0x00, 0xbe, 0x97, 0xca, 0x85, 0x4c, 0xd8, 0x2e, 0x37, 0x83, 0x63, 0x95, 0x15, 0x74, 0xae,
            0xb5, 0x5d, 0x72, 0xe8, 0x06, 0x9b, 0x75, 0xd2, 0x2e, 0x36, 0xa4, 0x15, 0x0a, 0xd7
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
      0x17,
      0x21,
      0xe2,
      0x07,
      0xab,
      0x80,
      0xa1,
      0xfa,
      0x04,
      0xc5,
      0x5d,
      0xb7,
      0x72,
      0xfe,
      0xcd,
      0xda
    ] => Some((
      788,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe3, 0xd7, 0xea, 0x8c, 0xb5, 0x17, 0x42, 0x36, 0x1f, 0xc1, 0x96, 0xc9, 0x7f, 0x01, 0x1f, 0xdb, 0xc8, 0x48,
            0xa4, 0x52, 0x7c, 0x66, 0xa3, 0x44, 0x2f, 0x34, 0xc0, 0xd0, 0x83, 0x32, 0x51, 0x50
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
      0x2e,
      0x4e,
      0x3b,
      0x75,
      0x85,
      0x9c,
      0xcd,
      0x03,
      0x1f,
      0x86,
      0x89,
      0x1c,
      0x93,
      0x62,
      0x77,
      0xc8
    ] => Some((
      789,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcd, 0xf7, 0x75, 0x52, 0x45, 0x10, 0x3f, 0x4c, 0x31, 0x47, 0x49, 0xc5, 0xdb, 0x7b, 0x9e, 0x91, 0x06, 0x0a,
            0xf5, 0x0b, 0x35, 0x29, 0x7c, 0x69, 0xd0, 0x18, 0x6e, 0xff, 0xe1, 0x76, 0x19, 0x47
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
      0x1c,
      0x05,
      0xea,
      0x79,
      0x8a,
      0x81,
      0x47,
      0x37,
      0x9b,
      0xff,
      0x93,
      0x9e,
      0x0b,
      0x5d,
      0xc3,
      0xaa
    ] => Some((
      790,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7f, 0x97, 0x15, 0xa3, 0xba, 0xae, 0x80, 0x5b, 0x39, 0x4a, 0x6b, 0x65, 0xbd, 0xe7, 0x43, 0xdd, 0x87, 0x1e,
            0xc4, 0x2f, 0xe6, 0x49, 0x97, 0xdb, 0x70, 0x1a, 0xb8, 0x52, 0xb5, 0x1d, 0x3e, 0x44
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
      0x2b,
      0xeb,
      0xbc,
      0x04,
      0x6a,
      0x7b,
      0xd8,
      0xbc,
      0xe4,
      0x8d,
      0x49,
      0x47,
      0x44,
      0x44,
      0xe8,
      0x81
    ] => Some((
      791,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0a, 0xea, 0xee, 0x0d, 0xb2, 0x01, 0x74, 0x6e, 0xfa, 0xa5, 0x8c, 0x58, 0x75, 0x45, 0xd6, 0x2c, 0x60, 0x59,
            0x28, 0x1a, 0x34, 0x69, 0x6e, 0x78, 0xec, 0x8d, 0x9f, 0xa0, 0x0a, 0x22, 0xaa, 0x11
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
      0x12,
      0x75,
      0x69,
      0x19,
      0x98,
      0xb8,
      0xc3,
      0x8e,
      0x17,
      0xe1,
      0x67,
      0xc1,
      0x70,
      0xbd,
      0x11,
      0x32
    ] => Some((
      792,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x77, 0xbf, 0x78, 0xfb, 0xc1, 0xf8, 0x39, 0x45, 0x43, 0x33, 0xee, 0xba, 0x2c, 0xd5, 0x5b, 0x0d, 0x2c, 0x71,
            0x1d, 0x89, 0x90, 0xe9, 0x72, 0x01, 0x00, 0x4b, 0x35, 0xea, 0xa8, 0xf3, 0xc1, 0x25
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
      0x63,
      0x47,
      0x56,
      0xdb,
      0xae,
      0x05,
      0xfd,
      0x5a,
      0x56,
      0xb6,
      0x3e,
      0xc0,
      0x34,
      0xce,
      0x7d,
      0x12
    ] => Some((
      793,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x10, 0xe6, 0xe7, 0xf7, 0x56, 0xa8, 0xde, 0x17, 0xf9, 0x2a, 0xd5, 0xfb, 0x49, 0xa2, 0x6b, 0x6d, 0x60, 0x20,
            0xaa, 0xe4, 0x18, 0xc3, 0x7b, 0x30, 0x95, 0x2d, 0xf5, 0xad, 0xd9, 0x3d, 0xbb, 0xea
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
      0x2e,
      0x03,
      0x0f,
      0xd6,
      0x37,
      0xea,
      0x4f,
      0x3f,
      0x84,
      0x94,
      0x22,
      0xd8,
      0xbc,
      0xbe,
      0x14,
      0x97
    ] => Some((
      794,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0a, 0x78, 0x54, 0x3c, 0x8e, 0x2f, 0x4c, 0xe2, 0x12, 0x40, 0x35, 0x66, 0x55, 0xc7, 0xbc, 0xbb, 0x28, 0xf6,
            0x6f, 0xab, 0x38, 0x76, 0xd3, 0x99, 0xe3, 0xef, 0x5a, 0xd8, 0xac, 0xce, 0xe6, 0xd9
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
      0x30,
      0xbd,
      0xaa,
      0x48,
      0x0a,
      0xed,
      0x4f,
      0x8c,
      0x9f,
      0xbc,
      0x08,
      0xc2,
      0x8d,
      0xda,
      0x78,
      0x88
    ] => Some((
      795,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x90, 0x7b, 0x94, 0x34, 0x47, 0x67, 0x00, 0xec, 0x1f, 0x80, 0x3a, 0x46, 0xd5, 0x2a, 0x66, 0xd6, 0x0a, 0x92,
            0x11, 0x88, 0xef, 0x3d, 0xc0, 0x3d, 0x57, 0xcc, 0xe2, 0xb3, 0xcf, 0x09, 0x12, 0xd1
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
      0xc7,
      0x21,
      0x1f,
      0xf9,
      0xf1,
      0x59,
      0xe7,
      0xb2,
      0xcc,
      0xb2,
      0x66,
      0x91,
      0x46,
      0x0b,
      0x66,
      0x35
    ] => Some((
      796,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcb, 0x1f, 0x91, 0xd3, 0x86, 0xe2, 0xc8, 0x3b, 0x4a, 0x3c, 0xdb, 0x28, 0x13, 0xe0, 0x8b, 0x3e, 0x9b, 0x2c,
            0x2e, 0xcd, 0xc5, 0x8c, 0xb8, 0x43, 0xe6, 0x99, 0x67, 0xfd, 0x42, 0xbd, 0xb8, 0x7c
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
      0x34,
      0x9d,
      0xb3,
      0x67,
      0x38,
      0x9a,
      0x6b,
      0xea,
      0x52,
      0xad,
      0xd8,
      0x55,
      0xbf,
      0x5a,
      0xbb,
      0xa3
    ] => Some((
      797,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x01, 0xca, 0x49, 0x47, 0xfd, 0x15, 0xeb, 0xa8, 0xfa, 0x09, 0x64, 0x88, 0xa4, 0x19, 0x91, 0xa4, 0x56, 0xa4,
            0x88, 0xc5, 0xe4, 0xc1, 0x30, 0xda, 0x0d, 0xfd, 0x71, 0x51, 0x98, 0xbf, 0x83, 0x20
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
      0x01,
      0xa7,
      0xb3,
      0x71,
      0x97,
      0xaa,
      0xd4,
      0x74,
      0x18,
      0x84,
      0x3d,
      0xc9,
      0xf7,
      0x0d,
      0x2f,
      0x2b
    ] => Some((
      798,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x25, 0x7c, 0x80, 0x1f, 0xb2, 0xf8, 0xbb, 0x55, 0x20, 0xf8, 0xe6, 0x50, 0xb5, 0x2f, 0x19, 0x8c, 0x21, 0xc9,
            0xae, 0xb7, 0x96, 0x95, 0xd9, 0xea, 0xff, 0x54, 0xf9, 0x5d, 0xb9, 0x65, 0x6b, 0x06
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
      0x58,
      0xaa,
      0xdf,
      0x1e,
      0x82,
      0xb8,
      0xdf,
      0x33,
      0x94,
      0xa0,
      0x08,
      0x9b,
      0x40,
      0x7b,
      0x0c,
      0x74
    ] => Some((
      799,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x67, 0x1a, 0x10, 0x08, 0xe0, 0xd3, 0xd8, 0x98, 0x49, 0xff, 0xb0, 0xd9, 0x50, 0x7b, 0x52, 0xf6, 0x26, 0x39,
            0xb4, 0x0e, 0xd5, 0xfd, 0xd5, 0x36, 0x7a, 0x47, 0x73, 0x37, 0x59, 0x87, 0x9f, 0x41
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
    768 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::PvPProfile::has_previous_series_rank_4d21a187e1(
        receiver as *mut crate::native::client::game::ui::PvPProfile,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    769 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::ui::PvPProfile::instance_966809dd0b(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    770 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::RecipeNote::get_craft_type_level_39ad1b6a3d(
        receiver as *mut crate::native::client::game::ui::RecipeNote,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    771 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::RecipeNote::get_note_book_division_id_by_recipe_de02521b57(
        receiver as *mut crate::native::client::game::ui::RecipeNote,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    772 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::RecipeNote::initialize_recipe_list_74e2f6860f(
        receiver as *mut crate::native::client::game::ui::RecipeNote,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    773 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::ui::RecipeNote::instance_5239051b04(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    774 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::RecipeNote::is_recipe_unlocked_2e5a6bc09e(
        receiver as *mut crate::native::client::game::ui::RecipeNote,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    775 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::ui::RelicNote::instance_592167c0e3(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    776 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::RelicNote::is_monster_note_target_179771cd4b(
        receiver as *mut crate::native::client::game::ui::RelicNote,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::character::Character
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    777 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::Telepo::get_teleport_cost_7c65cdd06d(
        receiver as *mut crate::native::client::game::ui::Telepo,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void,
        (check(args, 1, 4, 16)?) as i16,
        (check_bool(args, 2)?) as u8,
        (check_bool(args, 3)?) as u8
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    778 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::ui::Telepo::instance_a9048194ff(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    779 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::telepo_members::SelectUseTicketInvoker::teleport_with_tickets_8974fa7651(
        receiver as *mut crate::native::client::game::ui::telepo_members::SelectUseTicketInvoker,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    780 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::Telepo::teleport_ee5019da10(
        receiver as *mut crate::native::client::game::ui::Telepo,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    781 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::Telepo::update_aetheryte_list_91e0e3161c(
        receiver as *mut crate::native::client::game::ui::Telepo,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    782 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::ui::TerritoryInfo::instance_fae1954e2c(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    783 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::TerritoryInfo::load_area_vfx_to_local_player_924a135055(
        receiver as *mut crate::native::client::game::ui::TerritoryInfo,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    784 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::WarpInfo::complete_warp_d50f41f610(
        receiver as *mut crate::native::client::game::ui::WarpInfo,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    785 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::ui::WarpInfo::instance_76c7ac8b7b(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    786 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::WeaponState::can_auto_sheathe_2116f4ef96(
        receiver as *mut crate::native::client::game::ui::WeaponState,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    787 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::WeaponState::extend_auto_sheathe_timer_96b9c8f77d(
        receiver as *mut crate::native::client::game::ui::WeaponState,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    788 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::WeaponState::on_actor_control_weapon_drawn_1721e207ab(
        receiver as *mut crate::native::client::game::ui::WeaponState,
        context,
        (check_bool(args, 0)?) as u8,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    789 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::WeaponState::set_unsheathed_2e4e3b7585(
        receiver as *mut crate::native::client::game::ui::WeaponState,
        context,
        (check_bool(args, 0)?) as u8,
        (check_bool(args, 1)?) as u8,
        (check_bool(args, 2)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    790 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::WeaponState::set_unsheathed2_1c05ea798a(
        receiver as *mut crate::native::client::game::ui::WeaponState,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    791 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::WeaponState::tick_2bebbc046a(
        receiver as *mut crate::native::client::game::ui::WeaponState,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    792 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::wks::WKSContentInventoryContainer::clear_items_1275691998(
        receiver as *mut crate::native::client::game::wks::WKSContentInventoryContainer,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    793 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::wks::WKSManager::instance_634756dbae(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    794 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::wks::WKSManager::is_function_unlocked_2e030fd637(
        receiver as *mut crate::native::client::game::wks::WKSManager,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    795 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::wks::WKSManager::load_30bdaa480a(
        receiver as *mut crate::native::client::game::wks::WKSManager,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    796 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::wks::WKSMechaEventStageHandlerBase::get_stage_index_c7211ff9f1(
        receiver as *mut crate::native::client::game::wks::WKSMechaEventStageHandlerBase,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    797 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::wks::WKSMissionModule::abandon_mission_349db36738(
        receiver as *mut crate::native::client::game::wks::WKSMissionModule,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    798 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::wks::WKSMissionModule::initiate_mission_01a7b37197(
        receiver as *mut crate::native::client::game::wks::WKSMissionModule,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    799 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::wks::WKSMissionModule::report_mission_58aadf1e82(
        receiver as *mut crate::native::client::game::wks::WKSMissionModule,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
