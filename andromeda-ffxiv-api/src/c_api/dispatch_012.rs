use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x99,
      0x16,
      0x26,
      0x80,
      0xd1,
      0x90,
      0x66,
      0xcd,
      0x7b,
      0x45,
      0x36,
      0xe1,
      0x92,
      0x97,
      0x72,
      0x40
    ] => Some((
      384,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xda, 0x3a, 0x9d, 0x9b, 0xbd, 0xba, 0x6d, 0x4d, 0x8f, 0x1d, 0x8c, 0x0e, 0x54, 0x0c, 0x57, 0x28, 0xe1, 0xab,
            0x9c, 0xbc, 0x7f, 0x05, 0xd6, 0xbd, 0xda, 0xd5, 0x97, 0xfb, 0x10, 0x3b, 0xde, 0xa4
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
      0x86,
      0x28,
      0xb8,
      0x4d,
      0x0c,
      0x9a,
      0xc8,
      0x29,
      0xc9,
      0x68,
      0x99,
      0x35,
      0x53,
      0xe4,
      0x72,
      0xf6
    ] => Some((
      385,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x78, 0xa8, 0x20, 0x43, 0x1b, 0x35, 0x11, 0x8d, 0x76, 0x88, 0x35, 0xcc, 0x9c, 0x8e, 0xc7, 0xed, 0x82, 0xb7,
            0x08, 0xe7, 0x35, 0x72, 0x84, 0xb5, 0x1d, 0x64, 0x50, 0x1e, 0x6b, 0xae, 0xbc, 0x7d
          ]
        },
        argument_count: 8,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x75,
      0xa2,
      0xf2,
      0x76,
      0x9b,
      0xb7,
      0x49,
      0xf9,
      0x49,
      0x6d,
      0x39,
      0xf4,
      0x33,
      0x35,
      0x5e,
      0x89
    ] => Some((
      386,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x81, 0xd4, 0x34, 0x99, 0xb2, 0xd9, 0x01, 0x43, 0xbc, 0x84, 0x6b, 0x3d, 0x71, 0x85, 0x24, 0x42, 0x0e, 0x80,
            0x82, 0x05, 0xfd, 0x0b, 0x96, 0xc3, 0xcf, 0x96, 0x17, 0xe4, 0x0d, 0xd1, 0x4e, 0x79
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
      0x3e,
      0x7e,
      0x92,
      0x6d,
      0x04,
      0x59,
      0x78,
      0x32,
      0x14,
      0xc7,
      0x3a,
      0x71,
      0x17,
      0xe2,
      0xef,
      0xe2
    ] => Some((
      387,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xda, 0x70, 0xca, 0x65, 0xb9, 0x7e, 0xa7, 0xc1, 0xf2, 0x52, 0x3f, 0x84, 0xb2, 0x85, 0xe4, 0xe2, 0x61, 0xb1,
            0xca, 0x7a, 0xa4, 0x69, 0x0e, 0xf2, 0x56, 0x79, 0xf6, 0xb1, 0xb5, 0xd9, 0xc4, 0xfd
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
      0xc6,
      0x84,
      0xfe,
      0xf6,
      0x80,
      0x1b,
      0x99,
      0x44,
      0x43,
      0xbf,
      0xfa,
      0xb2,
      0xe4,
      0x3d,
      0x7e,
      0x1d
    ] => Some((
      388,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbf, 0xc3, 0xda, 0xf7, 0xbf, 0x98, 0xfb, 0x8f, 0x48, 0x76, 0xe3, 0xbd, 0xb8, 0xfb, 0xec, 0x85, 0x65, 0x62,
            0xf9, 0xdd, 0x92, 0x1f, 0x00, 0x8c, 0xec, 0x6a, 0x7f, 0x08, 0x14, 0x36, 0x46, 0xbb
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
      0xa4,
      0x9e,
      0x84,
      0xd8,
      0xb5,
      0x3d,
      0x79,
      0x70,
      0x94,
      0x79,
      0x8f,
      0xea,
      0xad,
      0x1b,
      0xb7,
      0x4f
    ] => Some((
      389,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xaf, 0xee, 0xb5, 0xa3, 0x3a, 0xff, 0x81, 0xa7, 0x6d, 0x46, 0x1e, 0xd0, 0x5a, 0x89, 0x9f, 0xc5, 0x90, 0xdf,
            0x21, 0xed, 0xcb, 0x7e, 0xce, 0xce, 0x6d, 0x63, 0x54, 0xea, 0xe7, 0x21, 0x34, 0x9f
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
      0xa5,
      0xaf,
      0xcd,
      0xb3,
      0x8a,
      0xf4,
      0x3c,
      0xdf,
      0x30,
      0x41,
      0x7a,
      0x22,
      0x24,
      0x31,
      0x4e,
      0x05
    ] => Some((
      390,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x82, 0xb5, 0x91, 0xca, 0xc5, 0x10, 0xdd, 0x89, 0x7f, 0xbf, 0x36, 0x78, 0x35, 0x44, 0xb6, 0x11, 0xd1, 0xbb,
            0xda, 0x3d, 0x3f, 0x94, 0x24, 0xa6, 0xff, 0x87, 0xa1, 0x8f, 0xff, 0x83, 0x68, 0x7c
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
      0xd7,
      0xbb,
      0x7b,
      0xb6,
      0x82,
      0xa3,
      0xb4,
      0x86,
      0xc5,
      0x5f,
      0x86,
      0xbc,
      0x2b,
      0xc4,
      0x53,
      0x84
    ] => Some((
      391,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb6, 0xde, 0x68, 0x94, 0x7a, 0xd6, 0x46, 0xb1, 0x4f, 0x55, 0x11, 0x74, 0xf3, 0xf0, 0xc3, 0xdd, 0x87, 0xdb,
            0xf8, 0xe0, 0x9d, 0x84, 0xbd, 0x0c, 0x17, 0xa6, 0x4f, 0x1f, 0xed, 0xde, 0x96, 0xb4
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
      0x03,
      0xab,
      0x37,
      0x11,
      0xf5,
      0xba,
      0xf4,
      0x6d,
      0x97,
      0x56,
      0x82,
      0x84,
      0xc2,
      0x6f,
      0xc7,
      0x92
    ] => Some((
      392,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x29, 0xf5, 0x05, 0x3c, 0xa7, 0x60, 0x3b, 0x50, 0x5b, 0x76, 0x87, 0x82, 0x29, 0x96, 0x9e, 0xe0, 0xe6, 0x06,
            0x68, 0x68, 0x1f, 0xd6, 0x04, 0x15, 0xa0, 0xec, 0x18, 0xc2, 0xc5, 0xd1, 0x4f, 0x3e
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
      0x2c,
      0xa0,
      0xc5,
      0xa5,
      0x7c,
      0x36,
      0xd1,
      0xdc,
      0xf5,
      0x57,
      0xd8,
      0x3e,
      0x00,
      0xa2,
      0xdd,
      0x8a
    ] => Some((
      393,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x22, 0x77, 0x00, 0x5f, 0x83, 0x9f, 0x33, 0x61, 0x17, 0x63, 0xe1, 0xda, 0xd1, 0x48, 0x43, 0xb2, 0x75, 0xa6,
            0x36, 0x50, 0x2a, 0xf9, 0x91, 0xbc, 0x06, 0xd0, 0xc1, 0xc3, 0xc0, 0xbd, 0xf1, 0xd0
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
      0xbe,
      0x20,
      0x41,
      0x6e,
      0xc6,
      0xc6,
      0x69,
      0xa8,
      0xff,
      0xdb,
      0xfd,
      0x59,
      0x1f,
      0xef,
      0xd2,
      0xc1
    ] => Some((
      394,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x99, 0x95, 0xb8, 0x35, 0x9e, 0xee, 0x8f, 0x27, 0xa0, 0xe6, 0xff, 0xd9, 0x87, 0xaf, 0x6e, 0x7d, 0x2b, 0x1b,
            0xc1, 0xba, 0x73, 0x6d, 0x98, 0x56, 0x1f, 0xd0, 0xa8, 0xe7, 0x85, 0x4e, 0x18, 0xb0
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
      0x46,
      0x73,
      0xc6,
      0x0f,
      0xfc,
      0x94,
      0x17,
      0xa1,
      0x62,
      0x4e,
      0xd9,
      0x48,
      0xc1,
      0xc2,
      0xed,
      0xfa
    ] => Some((
      395,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9f, 0x16, 0xb6, 0x52, 0x83, 0x33, 0xb1, 0xa7, 0xb0, 0x17, 0x85, 0xc7, 0xf8, 0x17, 0x85, 0xe3, 0xf0, 0x8f,
            0xf1, 0x51, 0x4d, 0x5c, 0x6d, 0x19, 0x3c, 0x82, 0x59, 0x3f, 0x04, 0x9e, 0x4f, 0xd1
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
      0x73,
      0x7b,
      0x8e,
      0x7b,
      0x6e,
      0x8e,
      0xbc,
      0x36,
      0xdf,
      0xdf,
      0xfd,
      0x62,
      0x79,
      0xd2,
      0x0b,
      0x19
    ] => Some((
      396,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcc, 0xf2, 0x33, 0xd8, 0x36, 0x97, 0xfd, 0x2d, 0xa3, 0x55, 0x77, 0x6a, 0x82, 0x8f, 0xb5, 0xac, 0x0d, 0xc9,
            0xc8, 0x28, 0x33, 0x8a, 0x7e, 0xf1, 0x8e, 0xe5, 0x1d, 0x28, 0x68, 0x48, 0xd8, 0xf2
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
      0x09,
      0x4b,
      0x06,
      0x83,
      0x9e,
      0x86,
      0x86,
      0x4d,
      0x59,
      0x1a,
      0xb9,
      0xab,
      0x9e,
      0x8e,
      0x4e,
      0xa3
    ] => Some((
      397,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc6, 0x54, 0x53, 0x0e, 0xaf, 0x04, 0xbd, 0x14, 0x9f, 0xb6, 0xb5, 0x9a, 0xc7, 0x6f, 0x59, 0x1d, 0xa3, 0xc9,
            0x11, 0xb2, 0x4b, 0x36, 0x46, 0x5e, 0xdc, 0x50, 0x52, 0x45, 0x36, 0x72, 0x1a, 0xe0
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
      0xdb,
      0xec,
      0x97,
      0x0e,
      0x63,
      0xe0,
      0x4d,
      0x48,
      0x49,
      0x88,
      0xe7,
      0x9e,
      0x98,
      0xb3,
      0x78,
      0xa3
    ] => Some((
      398,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5d, 0x18, 0x37, 0x48, 0x34, 0xd6, 0xdd, 0xa2, 0xf2, 0x5b, 0xf3, 0x48, 0xc3, 0x5e, 0x79, 0xb1, 0x6f, 0xdf,
            0xcc, 0xe7, 0x3c, 0x18, 0x4e, 0x2a, 0x96, 0x54, 0xcf, 0xe6, 0xaf, 0x84, 0xc3, 0x51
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
      0xed,
      0xe9,
      0xb1,
      0x45,
      0x9f,
      0x3a,
      0x5b,
      0x5e,
      0xe3,
      0xa2,
      0x2e,
      0x07,
      0xcc,
      0x2c,
      0x86,
      0xeb
    ] => Some((
      399,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x34, 0xd6, 0x36, 0x2d, 0xb6, 0xb9, 0x24, 0x12, 0x01, 0x2d, 0x89, 0x98, 0x55, 0x95, 0x07, 0x0d, 0x6f, 0xda,
            0xde, 0x6f, 0xe6, 0xae, 0x1c, 0x80, 0x80, 0xdd, 0x77, 0xde, 0xed, 0xf9, 0x3d, 0x9e
          ]
        },
        argument_count: 1,
        result_kind: 7,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xab,
      0x33,
      0x4a,
      0x3c,
      0xe6,
      0x8e,
      0xe5,
      0xaf,
      0x70,
      0x52,
      0x43,
      0xba,
      0xb2,
      0xe7,
      0x78,
      0x47
    ] => Some((
      400,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x03, 0x7f, 0x43, 0xb1, 0x64, 0x46, 0xdd, 0x61, 0xdc, 0x69, 0xf6, 0x06, 0x53, 0x99, 0x6c, 0x8a, 0x21, 0x24,
            0xde, 0x2b, 0xb9, 0x1e, 0x00, 0xe2, 0xe4, 0x3a, 0x4f, 0x0f, 0x12, 0x4e, 0x67, 0xf9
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
      0xb4,
      0xe9,
      0xbc,
      0xf1,
      0xa8,
      0xb7,
      0xc8,
      0x0b,
      0x58,
      0x5f,
      0x7e,
      0x5c,
      0xc2,
      0xdc,
      0x95,
      0xc8
    ] => Some((
      401,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x51, 0x50, 0xe9, 0xdf, 0xf6, 0xee, 0x1a, 0xe7, 0x20, 0xb2, 0x8c, 0x23, 0xb0, 0x4a, 0xaa, 0x14, 0x52, 0xe0,
            0xf5, 0xae, 0xce, 0x3f, 0x97, 0x97, 0x7b, 0x68, 0x8b, 0xab, 0xa4, 0x9f, 0x8d, 0x95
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
      0x7e,
      0x37,
      0xb4,
      0x3c,
      0xd9,
      0x4d,
      0x38,
      0x88,
      0xda,
      0x72,
      0x77,
      0x57,
      0xdb,
      0xbb,
      0x6f,
      0xd2
    ] => Some((
      402,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x54, 0x2d, 0xeb, 0xa2, 0x68, 0x27, 0x22, 0xe2, 0xa0, 0x40, 0xa5, 0x12, 0x15, 0x85, 0xa9, 0xc6, 0x7a, 0xe1,
            0x07, 0x96, 0x9e, 0xa0, 0x21, 0xc5, 0x6b, 0x28, 0x21, 0x57, 0x16, 0x1a, 0x29, 0xc2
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
      0x07,
      0xd8,
      0x38,
      0x1e,
      0xed,
      0x87,
      0xbe,
      0x0f,
      0x0d,
      0xce,
      0xf2,
      0x8c,
      0x29,
      0x05,
      0xe4,
      0x5f
    ] => Some((
      403,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb9, 0xd9, 0x21, 0x22, 0xa4, 0xe6, 0x4f, 0xdf, 0x1e, 0xef, 0xe3, 0x5c, 0xd0, 0x32, 0xf2, 0xd2, 0x85, 0x93,
            0x68, 0x1b, 0x21, 0x4e, 0xed, 0xb6, 0xa2, 0x88, 0x28, 0x4d, 0x0c, 0x7f, 0xeb, 0xc2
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
      0xb7,
      0x47,
      0xcb,
      0x5f,
      0xb0,
      0x8b,
      0xf4,
      0x1d,
      0xc1,
      0xb7,
      0xe2,
      0x52,
      0xa3,
      0xd4,
      0xee
    ] => Some((
      404,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x04, 0x37, 0xde, 0x8a, 0x64, 0x6b, 0x83, 0xf9, 0x1a, 0xde, 0x8f, 0xe8, 0x35, 0x25, 0xaf, 0xf7, 0x4b, 0xb2,
            0x83, 0xe2, 0x18, 0x48, 0x73, 0x39, 0xe9, 0x42, 0xd9, 0xe7, 0x55, 0x69, 0xe6, 0x15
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
      0x41,
      0xbb,
      0xa6,
      0x97,
      0x79,
      0x1b,
      0xa1,
      0x2b,
      0x21,
      0x44,
      0x39,
      0x53,
      0xa4,
      0x48,
      0x20,
      0xf4
    ] => Some((
      405,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x77, 0xb3, 0xb7, 0x8e, 0x2a, 0xbc, 0xbe, 0xb2, 0x51, 0x6a, 0x86, 0x7f, 0x24, 0x07, 0x38, 0x27, 0xca, 0x83,
            0x1a, 0x42, 0x9e, 0x1d, 0x9d, 0x3f, 0x5b, 0xae, 0x71, 0x89, 0x31, 0x25, 0x85, 0x94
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
      0xa7,
      0xf8,
      0x44,
      0x42,
      0xb7,
      0x5a,
      0x8b,
      0xd4,
      0xc5,
      0x27,
      0x05,
      0x38,
      0x23,
      0x71,
      0x0d,
      0x40
    ] => Some((
      406,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe2, 0x52, 0x8f, 0x7c, 0x3d, 0x0c, 0x59, 0xe8, 0x70, 0xdf, 0x4b, 0x2f, 0xe0, 0x00, 0x7d, 0x19, 0x6d, 0x40,
            0xed, 0x92, 0x17, 0xa9, 0xcd, 0x64, 0x62, 0x7b, 0x1c, 0x60, 0x38, 0x3b, 0x7b, 0xdd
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
      0x05,
      0x5f,
      0xca,
      0x2f,
      0x65,
      0xf9,
      0x10,
      0x80,
      0x62,
      0x47,
      0x2f,
      0x08,
      0xbd,
      0x17,
      0x2e,
      0xfd
    ] => Some((
      407,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0f, 0x2a, 0x42, 0x26, 0x9b, 0x81, 0x4a, 0x05, 0x8e, 0xd3, 0xa8, 0xb8, 0x0d, 0x43, 0x58, 0x83, 0x40, 0x7d,
            0x92, 0x0f, 0x83, 0x0e, 0x74, 0x88, 0xc4, 0xa3, 0x7a, 0xca, 0xe1, 0x2f, 0x7e, 0x89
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
      0x09,
      0x32,
      0xa3,
      0x1e,
      0x2d,
      0x1c,
      0x7c,
      0xa5,
      0xfd,
      0x59,
      0xf7,
      0xfc,
      0xdd,
      0xf7,
      0x00,
      0xfa
    ] => Some((
      408,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x70, 0x01, 0x30, 0xd0, 0xb7, 0x59, 0xda, 0xfa, 0x71, 0xab, 0x18, 0xa7, 0x3c, 0x6d, 0x3f, 0xd5, 0x41, 0x87,
            0xb6, 0x21, 0x35, 0x3a, 0xd6, 0x11, 0x11, 0x06, 0x81, 0xda, 0x28, 0x13, 0x91, 0x70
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
      0x3a,
      0x8e,
      0x0d,
      0xff,
      0xed,
      0x50,
      0x03,
      0x26,
      0x3b,
      0xaa,
      0x62,
      0x90,
      0xd2,
      0x4b,
      0x04,
      0xd6
    ] => Some((
      409,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb0, 0x1e, 0xbe, 0xe2, 0x1c, 0x37, 0x13, 0x99, 0xb0, 0x6f, 0xe7, 0x89, 0x17, 0xe7, 0x0a, 0x09, 0x13, 0x4d,
            0x2c, 0xbb, 0x44, 0x17, 0xab, 0x6b, 0x62, 0x4b, 0x64, 0x0b, 0xe0, 0x24, 0xae, 0x2f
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
      0x98,
      0xe4,
      0x92,
      0xb7,
      0x33,
      0x75,
      0x3f,
      0x4f,
      0x28,
      0xd2,
      0xc3,
      0xc7,
      0x25,
      0x5c,
      0xc4,
      0x3a
    ] => Some((
      410,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd3, 0x70, 0x58, 0x13, 0x1a, 0x47, 0x9f, 0xdf, 0x32, 0x4f, 0x20, 0xf4, 0xe8, 0x84, 0x5c, 0x1a, 0x64, 0xb2,
            0x9a, 0xbe, 0xbd, 0xc5, 0x5a, 0xb3, 0x98, 0x10, 0xb1, 0x07, 0x55, 0x32, 0x22, 0x97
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
      0x9c,
      0x6d,
      0x89,
      0xd2,
      0x63,
      0x34,
      0xf4,
      0xed,
      0x58,
      0xcb,
      0x6b,
      0x75,
      0x9e,
      0x92,
      0xb7,
      0x91
    ] => Some((
      411,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0f, 0x5b, 0xf4, 0x3a, 0x00, 0x2f, 0x5d, 0x15, 0x30, 0xad, 0xf9, 0xce, 0x30, 0xda, 0xde, 0x30, 0x25, 0xba,
            0x0d, 0x5b, 0x3e, 0x6a, 0x4a, 0x21, 0x8f, 0x54, 0xd7, 0xf3, 0xfa, 0x10, 0x38, 0xcd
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
      0x9d,
      0x96,
      0x3a,
      0xd8,
      0x2c,
      0xb8,
      0x93,
      0x83,
      0x01,
      0xdb,
      0xc9,
      0xe1,
      0x02,
      0x8c,
      0x57,
      0x5b
    ] => Some((
      412,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x17, 0x29, 0x31, 0xea, 0xc5, 0xac, 0x9b, 0x0a, 0x0e, 0x06, 0x17, 0x15, 0x5a, 0x0f, 0xc1, 0xc5, 0xc9, 0x73,
            0x93, 0xf1, 0xbd, 0xf5, 0x12, 0x59, 0x79, 0xbf, 0x3e, 0x2b, 0xf6, 0x4a, 0xe1, 0xd9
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
      0x64,
      0x43,
      0x66,
      0xf5,
      0x78,
      0xd3,
      0x22,
      0xe2,
      0xb2,
      0x34,
      0xe5,
      0xda,
      0x50,
      0x51,
      0xb1,
      0x82
    ] => Some((
      413,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7b, 0x2d, 0xa0, 0x02, 0x39, 0xe5, 0x6b, 0x84, 0x52, 0xb2, 0xf7, 0x81, 0xf4, 0xc7, 0x2f, 0x91, 0x20, 0xbc,
            0x11, 0x01, 0x3b, 0x05, 0xbf, 0xc0, 0x74, 0x55, 0xeb, 0x4d, 0x9b, 0xbc, 0x80, 0x6e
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
      0xc6,
      0xb8,
      0x1d,
      0x16,
      0x9c,
      0xad,
      0x58,
      0xe2,
      0xec,
      0xcf,
      0xbb,
      0x88,
      0x75,
      0x0f,
      0xa0,
      0xc3
    ] => Some((
      414,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x69, 0x21, 0xc2, 0x3f, 0xce, 0x6c, 0x25, 0x29, 0xf5, 0x00, 0xd0, 0x5d, 0x28, 0xad, 0x84, 0x91, 0x3e, 0x67,
            0x54, 0xa0, 0x4d, 0x06, 0xfa, 0xc7, 0xda, 0x02, 0x24, 0xa9, 0x17, 0x54, 0xc5, 0x22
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
      0x9f,
      0xd1,
      0x40,
      0x2a,
      0x36,
      0xc2,
      0x68,
      0x33,
      0x9a,
      0x30,
      0xf9,
      0x9f,
      0x80,
      0x88,
      0x61,
      0x67
    ] => Some((
      415,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf7, 0x5b, 0x03, 0x8f, 0xf9, 0x95, 0x17, 0xe4, 0xba, 0x46, 0x63, 0xe3, 0x9a, 0xc7, 0xb6, 0x74, 0x33, 0xbd,
            0x89, 0xed, 0xcc, 0x8b, 0x8c, 0xee, 0x33, 0xad, 0x04, 0xae, 0x9e, 0x5d, 0x94, 0xc9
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
    384 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::set_spiritbond_or_collectability_99162680d1(
        receiver as *mut crate::native::client::game::InventoryItem,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    385 => {
      if args.len() != 8 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryManager::can_equip_8628b84d0c(
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 1, 8)?) as u8,
        (check(args, 2, 1, 8)?) as u8,
        (check(args, 3, 3, 16)?) as u16,
        (check(args, 4, 1, 8)?) as u8,
        (check(args, 5, 1, 8)?) as u8,
        (check(args, 6, 1, 8)?) as u8,
        (check(args, 7, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    386 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryManager::get_allied_seals_75a2f2769b(
        receiver as *mut crate::native::client::game::InventoryManager,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    387 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryManager::get_company_seals_3e7e926d04(
        receiver as *mut crate::native::client::game::InventoryManager,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    388 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryManager::get_empty_slots_in_bag_c684fef680(
        receiver as *mut crate::native::client::game::InventoryManager,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    389 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryManager::get_equipped_item_id_for_slot_a49e84d8b5(
        receiver as *mut crate::native::client::game::InventoryManager,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    390 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryManager::get_free_company_gil_a5afcdb38a(
        receiver as *mut crate::native::client::game::InventoryManager,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    391 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryManager::get_gil_d7bb7bb682(
        receiver as *mut crate::native::client::game::InventoryManager,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    392 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryManager::get_gold_saucer_coin_03ab3711f5(
        receiver as *mut crate::native::client::game::InventoryManager,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    393 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryManager::get_inventory_item_count_2ca0c5a57c(
        receiver as *mut crate::native::client::game::InventoryManager,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check_bool(args, 1)?) as u8,
        (check_bool(args, 2)?) as u8,
        (check_bool(args, 3)?) as u8,
        (check(args, 4, 4, 16)?) as i16
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    394 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryManager::get_limited_tomestone_count_be20416ec6(
        receiver as *mut crate::native::client::game::InventoryManager,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    395 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryManager::get_limited_tomestone_weekly_limit_4673c60ffc(context)
        .map(|result| value(6, result as u64))
        .map_err(status)
    }
    396 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryManager::get_max_company_seals_737b8e7b6e(
        receiver as *mut crate::native::client::game::InventoryManager,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    397 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryManager::get_permitted_gearset_count_094b06839e(
        receiver as *mut crate::native::client::game::InventoryManager,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    398 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryManager::get_retainer_gil_dbec970e63(
        receiver as *mut crate::native::client::game::InventoryManager,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    399 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryManager::get_retainer_market_price_ede9b1459f(
        receiver as *mut crate::native::client::game::InventoryManager,
        context,
        (check(args, 0, 4, 16)?) as i16
      )
      .map(|result| value(7, result as u64))
      .map_err(status)
    }
    400 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryManager::get_special_item_id_ab334a3ce6(
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    401 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryManager::get_tomestone_count_b4e9bcf1a8(
        receiver as *mut crate::native::client::game::InventoryManager,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    402 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryManager::get_wolf_marks_7e37b43cd9(
        receiver as *mut crate::native::client::game::InventoryManager,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    403 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::InventoryManager::instance_07d8381eed(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    404 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryManager::refuse_trade_d2b747cb5f(
        receiver as *mut crate::native::client::game::InventoryManager,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    405 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryManager::send_trade_request_41bba69779(
        receiver as *mut crate::native::client::game::InventoryManager,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    406 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryManager::set_retainer_market_price_a7f84442b7(
        receiver as *mut crate::native::client::game::InventoryManager,
        context,
        (check(args, 0, 4, 16)?) as i16,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    407 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryManager::set_trade_gil_amount_055fca2f65(
        receiver as *mut crate::native::client::game::InventoryManager,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    408 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::JobGaugeManager::instance_0932a31e2d(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    409 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::mji::MJIFarmState::collect_all_3a8e0dffed(
        receiver as *mut crate::native::client::game::mji::MJIFarmState,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    410 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::mji::MJIFarmState::collect_single_98e492b733(
        receiver as *mut crate::native::client::game::mji::MJIFarmState,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    411 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::mji::MJIFarmState::collect_single_and_dismiss_9c6d89d263(
        receiver as *mut crate::native::client::game::mji::MJIFarmState,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    412 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::mji::MJIFarmState::dismiss_9d963ad82c(
        receiver as *mut crate::native::client::game::mji::MJIFarmState,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    413 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::mji::MJIFarmState::entrust_644366f578(
        receiver as *mut crate::native::client::game::mji::MJIFarmState,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    414 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::mji::MJIFarmState::update_expected_total_yield_c6b81d169c(
        receiver as *mut crate::native::client::game::mji::MJIFarmState,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    415 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::mji::MJIGranariesState::collect_resources_9fd1402a36(
        receiver as *mut crate::native::client::game::mji::MJIGranariesState,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
