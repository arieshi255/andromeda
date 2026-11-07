use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xbf,
      0x03,
      0x81,
      0x19,
      0x0a,
      0x12,
      0xb1,
      0x9c,
      0xe4,
      0x40,
      0x48,
      0x72,
      0xfb,
      0x0f,
      0x96,
      0x8c
    ] => Some((
      544,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5f, 0x2e, 0x79, 0x34, 0x3a, 0x6c, 0xaf, 0xa1, 0x1c, 0xa8, 0x58, 0xa4, 0x99, 0xc8, 0x11, 0x42, 0xfe, 0x5b,
            0x23, 0xdb, 0xd4, 0xe9, 0xd4, 0xdc, 0xa9, 0x4d, 0x76, 0xc8, 0xca, 0x9f, 0x10, 0x53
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
      0x9a,
      0xa4,
      0xd4,
      0xed,
      0x02,
      0xb5,
      0x17,
      0x03,
      0xac,
      0xc5,
      0xa1,
      0xa5,
      0x24,
      0x7f,
      0x08,
      0x57
    ] => Some((
      545,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xff, 0xc1, 0x0c, 0xe9, 0xbb, 0x8b, 0xf7, 0x81, 0xd1, 0xb9, 0x73, 0xcf, 0x1a, 0x43, 0xc7, 0xf9, 0x33, 0x3f,
            0x0f, 0x80, 0x50, 0x61, 0xc3, 0xf4, 0x51, 0x2d, 0x9c, 0x5b, 0xd4, 0xcd, 0x6e, 0x3f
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
      0x75,
      0x3e,
      0xa7,
      0x4b,
      0x28,
      0xe2,
      0x9e,
      0x30,
      0xdb,
      0x9e,
      0xad,
      0xba,
      0xd1,
      0x0a,
      0x70,
      0x09
    ] => Some((
      546,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa4, 0x56, 0xf7, 0x95, 0xbc, 0x3a, 0xeb, 0x3d, 0x25, 0x7e, 0x60, 0xbc, 0x83, 0x81, 0x5b, 0x96, 0x08, 0xae,
            0x3e, 0x4b, 0x7b, 0xe0, 0x5b, 0x03, 0x34, 0x76, 0x12, 0xd5, 0x38, 0x4e, 0xc2, 0xd3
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
      0xb4,
      0x25,
      0x74,
      0x13,
      0xe5,
      0xb5,
      0x0d,
      0x08,
      0x4a,
      0x84,
      0xd6,
      0xce,
      0x2f,
      0x79,
      0xe5,
      0x99
    ] => Some((
      547,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa9, 0x11, 0x1e, 0x51, 0xee, 0x83, 0xbf, 0x0c, 0x8b, 0x0c, 0xa7, 0x4f, 0xfa, 0xd7, 0x86, 0xa2, 0x9d, 0x40,
            0xe3, 0xc0, 0x80, 0x4a, 0x1a, 0x23, 0x7a, 0xdd, 0x93, 0xae, 0xda, 0x6b, 0x6f, 0x56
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
      0xf1,
      0x58,
      0xb1,
      0x3b,
      0x5e,
      0x2b,
      0x9c,
      0x6e,
      0xfc,
      0x17,
      0xf8,
      0xbc,
      0xb2,
      0x9b,
      0xfd,
      0xff
    ] => Some((
      548,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xac, 0x93, 0x06, 0x70, 0x9b, 0x59, 0xc8, 0x53, 0x4f, 0x24, 0x09, 0x13, 0x71, 0x92, 0x39, 0x24, 0x8a, 0xf7,
            0x35, 0xa9, 0xac, 0xd8, 0x46, 0xe4, 0x5e, 0xc3, 0x72, 0xf4, 0xe0, 0x6a, 0xf2, 0x4e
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
      0x22,
      0x16,
      0x89,
      0x9a,
      0x83,
      0xfc,
      0xcb,
      0x2f,
      0xd5,
      0x73,
      0xae,
      0x3d,
      0xac,
      0xd5,
      0xda
    ] => Some((
      549,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc4, 0x3a, 0x65, 0xc9, 0x88, 0xab, 0xb1, 0x28, 0xac, 0xae, 0x9b, 0x4a, 0xa6, 0x6c, 0x6e, 0x5c, 0x3c, 0x99,
            0x3f, 0xb8, 0x53, 0xcc, 0x73, 0xb9, 0x59, 0xa9, 0x78, 0x92, 0x23, 0x9e, 0x9e, 0x90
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
      0x66,
      0x48,
      0x99,
      0xc9,
      0x54,
      0xa6,
      0xfa,
      0x52,
      0x91,
      0x5e,
      0xfe,
      0x08,
      0xc2,
      0x64,
      0x25,
      0x99
    ] => Some((
      550,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc2, 0xf9, 0x19, 0xc0, 0x20, 0x89, 0x47, 0x67, 0x04, 0xe3, 0xb6, 0xc4, 0xa9, 0x04, 0xbe, 0x51, 0x2f, 0x08,
            0xb7, 0x71, 0x44, 0x6f, 0x08, 0x29, 0x38, 0x3c, 0x0f, 0x7c, 0x99, 0x39, 0xb0, 0x95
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
      0x8a,
      0x32,
      0xf7,
      0x7f,
      0x9e,
      0x88,
      0xb0,
      0x2c,
      0x2a,
      0xb0,
      0x30,
      0x6b,
      0xd8,
      0xd0,
      0x5b,
      0x3a
    ] => Some((
      551,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x59, 0xf4, 0x78, 0xbd, 0x30, 0x07, 0x49, 0xd9, 0xdf, 0xe6, 0x8c, 0x32, 0x84, 0x6f, 0x86, 0xf2, 0xb5, 0xe3,
            0x02, 0xdf, 0x02, 0xca, 0xe1, 0xab, 0xa2, 0x55, 0x9c, 0x0b, 0x64, 0x89, 0x68, 0x8f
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
      0x80,
      0x32,
      0x78,
      0xb7,
      0xc0,
      0x04,
      0x87,
      0x84,
      0x0b,
      0x39,
      0x46,
      0xe1,
      0xf2,
      0xb0,
      0xe4,
      0x5c
    ] => Some((
      552,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x35, 0xba, 0x3f, 0x67, 0xd7, 0x7e, 0x2b, 0xa3, 0xb7, 0x03, 0xe6, 0x8b, 0x85, 0xd9, 0xf5, 0x26, 0x54, 0xf5,
            0x76, 0x90, 0xa0, 0xf4, 0x4a, 0xdf, 0x94, 0x9a, 0xe8, 0xbb, 0xae, 0x5a, 0x11, 0x24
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
      0x94,
      0x3c,
      0xac,
      0xb9,
      0xf0,
      0xb8,
      0x23,
      0x69,
      0xc8,
      0x44,
      0xc9,
      0x22,
      0x13,
      0x0d,
      0x63,
      0x53
    ] => Some((
      553,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x38, 0x74, 0x9a, 0x67, 0xb1, 0x08, 0x03, 0x30, 0x68, 0xcf, 0xf6, 0x61, 0x63, 0xa5, 0xfb, 0x89, 0x80, 0x6a,
            0x5b, 0x25, 0xfe, 0x18, 0x72, 0xce, 0x17, 0x91, 0x77, 0xd3, 0xbd, 0x6c, 0x53, 0x07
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
      0x85,
      0x5e,
      0x0c,
      0x51,
      0x1d,
      0xa8,
      0x77,
      0xbe,
      0x9f,
      0xcf,
      0xbd,
      0x7c,
      0x0c,
      0xd1,
      0x40
    ] => Some((
      554,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xde, 0x7c, 0x4b, 0x75, 0xaf, 0x5b, 0x23, 0x60, 0xdd, 0x40, 0xf2, 0xcc, 0x48, 0xb1, 0xc4, 0xfe, 0xa3, 0xeb,
            0x83, 0x3d, 0x05, 0x30, 0x0c, 0x92, 0xc9, 0x36, 0x54, 0xfd, 0x41, 0x3e, 0x3b, 0xc7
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
      0xef,
      0x82,
      0xbd,
      0xf3,
      0x99,
      0xba,
      0x12,
      0x26,
      0xd1,
      0xe7,
      0x07,
      0x51,
      0x56,
      0x28,
      0xb0,
      0xe6
    ] => Some((
      555,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x59, 0x19, 0xe4, 0x26, 0x68, 0xfb, 0x25, 0xf7, 0x66, 0x72, 0x57, 0xb6, 0x14, 0x86, 0x9b, 0xa0, 0x44, 0x54,
            0x85, 0xef, 0xe8, 0xa3, 0x46, 0x32, 0x7c, 0x20, 0x8e, 0x7e, 0xea, 0xac, 0x24, 0x74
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
      0x4e,
      0x59,
      0x50,
      0x53,
      0x64,
      0x59,
      0x5d,
      0xc8,
      0x27,
      0xac,
      0xf8,
      0x92,
      0x52,
      0xbb,
      0x82,
      0x72
    ] => Some((
      556,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbd, 0x6c, 0x2e, 0x6c, 0x8f, 0x6a, 0x17, 0x77, 0x43, 0x56, 0x3a, 0x39, 0x4d, 0x5b, 0xff, 0x0b, 0xcc, 0x97,
            0x2f, 0xb9, 0x47, 0x1b, 0x5e, 0x30, 0x4a, 0xed, 0x52, 0xd0, 0x22, 0x2e, 0x55, 0x8f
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
      0xf6,
      0x3a,
      0x31,
      0x34,
      0x51,
      0x79,
      0xfa,
      0x60,
      0x92,
      0xc7,
      0x9e,
      0x5e,
      0xc7,
      0x34,
      0x4d,
      0xd9
    ] => Some((
      557,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4b, 0xc0, 0x55, 0xed, 0xf7, 0xd2, 0xba, 0x6a, 0x71, 0x21, 0xe5, 0x4c, 0x2a, 0x8a, 0x97, 0x24, 0x67, 0xab,
            0xf3, 0xba, 0x56, 0xf5, 0xa7, 0xcf, 0x48, 0x57, 0xdd, 0x7c, 0x62, 0xf3, 0x20, 0xa8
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
      0x3a,
      0x4f,
      0x5d,
      0x5e,
      0x15,
      0x20,
      0x16,
      0xb6,
      0x75,
      0xda,
      0x36,
      0x33,
      0x6a,
      0xbd,
      0xa7,
      0xde
    ] => Some((
      558,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9c, 0x5f, 0x62, 0x95, 0x05, 0xda, 0x47, 0x96, 0xc2, 0xc6, 0x86, 0x0b, 0xd8, 0x6b, 0x35, 0x36, 0x48, 0xb3,
            0xd4, 0x9d, 0xd9, 0xce, 0xcd, 0xdf, 0x15, 0x80, 0x6c, 0x6b, 0x8f, 0xdb, 0xb7, 0xf6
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
      0x19,
      0xbf,
      0xbe,
      0x7f,
      0x0e,
      0x9b,
      0x2c,
      0xcb,
      0xb8,
      0x0a,
      0xbe,
      0xe2,
      0xf7,
      0x7f,
      0x93,
      0x2b
    ] => Some((
      559,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa0, 0x20, 0xf9, 0x14, 0x42, 0x7a, 0x10, 0xa9, 0x40, 0x58, 0x34, 0xda, 0x69, 0x84, 0x46, 0xf4, 0x94, 0xd1,
            0x4a, 0xa1, 0xd2, 0x30, 0x67, 0x96, 0x5a, 0x78, 0xdc, 0xe4, 0x3b, 0x06, 0x9c, 0xb5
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
      0x0f,
      0x97,
      0xa7,
      0x5a,
      0x15,
      0x2d,
      0x4d,
      0x01,
      0xb6,
      0xd6,
      0x1c,
      0xd6,
      0xb9,
      0x71,
      0x4e,
      0x29
    ] => Some((
      560,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe6, 0x24, 0xc4, 0x90, 0x30, 0xa3, 0x9e, 0xc2, 0x9a, 0x9f, 0x7e, 0xbe, 0x5f, 0x42, 0x0d, 0x46, 0x00, 0x87,
            0x1e, 0xa9, 0x83, 0xad, 0xfa, 0x26, 0xbb, 0xf5, 0x23, 0xcb, 0x35, 0x06, 0x69, 0x94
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
      0x65,
      0x23,
      0x6a,
      0x4b,
      0x93,
      0xc1,
      0x4e,
      0xdc,
      0xe8,
      0xf6,
      0x04,
      0x94,
      0xed,
      0xb5,
      0x09,
      0xb7
    ] => Some((
      561,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2e, 0x74, 0x80, 0xd4, 0x6e, 0xfd, 0xd0, 0xab, 0x50, 0xe9, 0x2b, 0x3f, 0xb6, 0x06, 0x8e, 0xfd, 0x83, 0x1d,
            0x59, 0x9f, 0x0f, 0xaa, 0x69, 0xbb, 0xde, 0xa6, 0x27, 0xd7, 0xa0, 0x06, 0x50, 0x8b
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
      0x08,
      0xc6,
      0x4c,
      0xfd,
      0x31,
      0xbe,
      0x46,
      0x77,
      0x59,
      0xc7,
      0x03,
      0xd6,
      0x04,
      0x19,
      0x88,
      0xdf
    ] => Some((
      562,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xde, 0xae, 0xf2, 0x80, 0x4d, 0x0f, 0x78, 0xbe, 0xd0, 0x4b, 0x64, 0xae, 0x32, 0x07, 0xd0, 0x2d, 0xdf, 0xa5,
            0x48, 0x13, 0xe3, 0xa2, 0x45, 0xe2, 0x91, 0x45, 0x39, 0x6b, 0x83, 0xff, 0xa1, 0x73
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
      0x37,
      0x61,
      0x85,
      0x08,
      0x0c,
      0x66,
      0x51,
      0x08,
      0x95,
      0x97,
      0xda,
      0x24,
      0xc4,
      0x70,
      0x62,
      0xff
    ] => Some((
      563,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x89, 0xde, 0x6e, 0xae, 0x22, 0x7e, 0x7a, 0xa6, 0x05, 0xeb, 0x2e, 0xf3, 0x67, 0xae, 0x4a, 0x67, 0x5e, 0x2b,
            0x7a, 0x1a, 0xcd, 0x12, 0x82, 0x16, 0x66, 0x92, 0x4c, 0xbe, 0xf9, 0xb6, 0x7c, 0x5a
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
      0xa4,
      0xb7,
      0x9b,
      0x7c,
      0x21,
      0x4a,
      0x7e,
      0xcd,
      0x39,
      0x36,
      0x98,
      0x24,
      0x4a,
      0xc4,
      0x56,
      0xac
    ] => Some((
      564,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf7, 0x5f, 0x63, 0x84, 0x16, 0x0b, 0xcd, 0xe2, 0xb0, 0xf3, 0xa4, 0x7c, 0x1c, 0x11, 0xba, 0xfe, 0x87, 0x3f,
            0x34, 0xbb, 0xe8, 0x4c, 0xb0, 0xb5, 0x9e, 0x75, 0x37, 0xad, 0x48, 0xe4, 0x2e, 0x44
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
      0x9d,
      0xe1,
      0xe2,
      0x11,
      0x0d,
      0xf5,
      0x13,
      0x9b,
      0xf7,
      0xdd,
      0x8e,
      0x73,
      0x9e,
      0x6d,
      0x10,
      0xf3
    ] => Some((
      565,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x99, 0x99, 0xa7, 0xa7, 0x41, 0x9c, 0x29, 0xe0, 0x7c, 0x47, 0x90, 0x2e, 0xfc, 0x2d, 0xf2, 0x8b, 0xb7, 0x00,
            0x35, 0xcc, 0x6a, 0x63, 0xac, 0x40, 0x5a, 0x97, 0x33, 0x3b, 0x1e, 0xbd, 0x3b, 0xae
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
      0xcb,
      0xca,
      0x85,
      0x45,
      0xed,
      0xe6,
      0xeb,
      0xc7,
      0x60,
      0x38,
      0x41,
      0x49,
      0x74,
      0x9c,
      0xe0,
      0x1d
    ] => Some((
      566,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x12, 0x5e, 0x2d, 0xea, 0x48, 0xc2, 0x1a, 0xa9, 0xb9, 0xe8, 0x6f, 0x57, 0xce, 0xf9, 0xf7, 0x43, 0x69, 0x59,
            0xbf, 0x31, 0x22, 0xdb, 0xa4, 0x80, 0xa3, 0xc0, 0x7b, 0x20, 0xd1, 0xcd, 0xbd, 0x8e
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
      0xdf,
      0x7e,
      0x4f,
      0xbc,
      0xf0,
      0x7f,
      0x5a,
      0xe6,
      0x05,
      0x86,
      0xcf,
      0x0e,
      0x73,
      0x7d,
      0x92,
      0x29
    ] => Some((
      567,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x95, 0x29, 0x1f, 0x04, 0xba, 0xfa, 0xe2, 0xec, 0x8c, 0x7d, 0xf3, 0x80, 0x29, 0xe0, 0x7d, 0x82, 0x6d, 0xba,
            0xaa, 0x64, 0x4b, 0x22, 0x5b, 0x3f, 0xb8, 0x89, 0xae, 0x7b, 0x5b, 0x7c, 0x3b, 0xd4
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
      0xe4,
      0xe8,
      0x5c,
      0x59,
      0x36,
      0x1f,
      0x08,
      0xd1,
      0x87,
      0x4d,
      0x45,
      0xbb,
      0x81,
      0x62,
      0xec,
      0x2e
    ] => Some((
      568,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x76, 0x01, 0xf0, 0x42, 0x46, 0xcd, 0x00, 0x4a, 0x97, 0xa2, 0xfa, 0x8e, 0xe8, 0x98, 0x65, 0x5d, 0x54, 0x57,
            0xa6, 0x16, 0xfc, 0x9d, 0x08, 0xc7, 0x72, 0xe7, 0xdf, 0xde, 0xec, 0x76, 0x98, 0x1a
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
      0xea,
      0x5d,
      0xd1,
      0x77,
      0x04,
      0xf7,
      0x1f,
      0xe0,
      0x6c,
      0x7d,
      0x64,
      0x5f,
      0x85,
      0xe7,
      0x1a,
      0x97
    ] => Some((
      569,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd2, 0xd8, 0xc0, 0x92, 0xc6, 0xfe, 0x29, 0x52, 0xcf, 0xcf, 0x33, 0x38, 0x65, 0x62, 0x07, 0x8b, 0xa4, 0x27,
            0x1d, 0x8c, 0xd4, 0x66, 0x43, 0xf5, 0x25, 0x32, 0xd5, 0x5b, 0x9a, 0xfd, 0x66, 0x76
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
      0x95,
      0xd9,
      0x07,
      0x1a,
      0x4e,
      0x9f,
      0x67,
      0x84,
      0x7d,
      0xaa,
      0x64,
      0xc2,
      0x6b,
      0x45,
      0x3b,
      0x2e
    ] => Some((
      570,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf9, 0xe5, 0xd3, 0x45, 0xf3, 0xc3, 0x7f, 0x73, 0x64, 0x2a, 0xff, 0xa1, 0x54, 0x3b, 0x94, 0x22, 0x71, 0x80,
            0xd0, 0x94, 0xed, 0xc9, 0x3b, 0x7e, 0xd6, 0x1c, 0x5a, 0x53, 0x56, 0x1f, 0xea, 0x73
          ]
        },
        argument_count: 6,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x6c,
      0x89,
      0xe7,
      0x0f,
      0xe7,
      0x60,
      0x83,
      0x9d,
      0xd4,
      0x0d,
      0x68,
      0x14,
      0x9f,
      0x70,
      0xd4,
      0xdc
    ] => Some((
      571,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb5, 0x70, 0x0c, 0xd6, 0x2a, 0xa9, 0xb2, 0x5f, 0x3c, 0xc4, 0xa5, 0xa7, 0x7e, 0xef, 0xb1, 0xb0, 0x8e, 0x51,
            0x57, 0x7c, 0x7b, 0xd1, 0x49, 0xaf, 0x97, 0x38, 0x8e, 0x39, 0x72, 0x7e, 0x3a, 0xaa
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
      0xb1,
      0x56,
      0xe2,
      0x42,
      0x17,
      0x85,
      0xaa,
      0x18,
      0x9e,
      0x5d,
      0x8e,
      0x06,
      0x3c,
      0x13,
      0x84,
      0xf6
    ] => Some((
      572,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xac, 0x17, 0x84, 0xf4, 0xb5, 0x3d, 0x78, 0xd2, 0xcf, 0x67, 0x27, 0x73, 0x32, 0x79, 0xe6, 0x7d, 0xa5, 0x96,
            0xb4, 0x3f, 0xad, 0x22, 0x8d, 0x4d, 0xe4, 0xa4, 0xe5, 0x60, 0x89, 0x90, 0x04, 0x5e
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
      0x3b,
      0xb1,
      0x45,
      0xa5,
      0x4a,
      0x4f,
      0x83,
      0xfe,
      0x56,
      0xf4,
      0x3c,
      0x44,
      0x57,
      0xa3,
      0x3a,
      0x14
    ] => Some((
      573,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3e, 0x2f, 0x83, 0x08, 0x24, 0x51, 0xf0, 0x97, 0x11, 0x42, 0xaa, 0x20, 0x5e, 0xf0, 0x28, 0xc7, 0x3f, 0x78,
            0x0d, 0xdc, 0x39, 0x0d, 0x81, 0x54, 0xa5, 0x44, 0x36, 0x31, 0x44, 0x1f, 0x08, 0x2f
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
      0x9b,
      0x30,
      0x6c,
      0xb9,
      0x2e,
      0x5d,
      0xcb,
      0xde,
      0xf4,
      0x8e,
      0x99,
      0x44,
      0xa1,
      0xbe,
      0x0f,
      0x01
    ] => Some((
      574,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1b, 0x73, 0x25, 0x82, 0xb4, 0x24, 0x9d, 0xc1, 0xeb, 0xad, 0x29, 0x47, 0x7c, 0x4d, 0x29, 0x87, 0xc8, 0xa2,
            0x1f, 0x20, 0xb0, 0xe1, 0x4a, 0x52, 0x1e, 0xf4, 0x53, 0x04, 0xd2, 0xb5, 0xd9, 0xac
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
      0x66,
      0x89,
      0xc7,
      0xe0,
      0x36,
      0x78,
      0x3b,
      0x94,
      0xdd,
      0xa5,
      0x92,
      0x78,
      0x6e,
      0xa4,
      0x33,
      0x38
    ] => Some((
      575,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe8, 0x9e, 0xa9, 0x44, 0x20, 0x21, 0x85, 0xcf, 0x45, 0xa9, 0x79, 0x0e, 0xbb, 0x7e, 0x4a, 0x40, 0x52, 0x16,
            0x0d, 0xb0, 0x14, 0xbb, 0xd2, 0x64, 0x51, 0x24, 0xc9, 0xa9, 0x88, 0x4d, 0xa9, 0x39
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
    544 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::RetainerManager::request_ventures_timers_bf0381190a(
        receiver as *mut crate::native::client::game::RetainerManager,
        context,
        (check(args, 0, 11, 8)?) as isize
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    545 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::SatisfactionSupplyManager::get_reset_timestamp_9aa4d4ed02(
        receiver as *mut crate::native::client::game::SatisfactionSupplyManager,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    546 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::SatisfactionSupplyManager::get_used_allowances_753ea74b28(
        receiver as *mut crate::native::client::game::SatisfactionSupplyManager,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    547 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::SatisfactionSupplyManager::instance_b4257413e5(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    548 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::SavedAppearanceManager::get_slot_f158b13b5e(
        receiver as *mut crate::native::client::game::SavedAppearanceManager,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    549 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::SavedAppearanceManager::get_slot_count_bb2216899a(
        receiver as *mut crate::native::client::game::SavedAppearanceManager,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    550 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::SavedAppearanceManager::is_slot_created_664899c954(
        receiver as *mut crate::native::client::game::SavedAppearanceManager,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    551 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ServerRequestCallbackInterface::dtor_8a32f77f9e(
        receiver as *mut crate::native::client::game::ServerRequestCallbackInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    552 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ServerRequestCallbackInterface::on_receive_packet_803278b7c0(
        receiver as *mut crate::native::client::game::ServerRequestCallbackInterface,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut core::ffi::c_void,
        (check(args, 2, 11, 8)?) as usize
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    553 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::ServerRequestCallbackManager::instance_943cacb9f0(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    554 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ServerRequestCallbackManager::process_packet_b3855e0c51(
        receiver as *mut crate::native::client::game::ServerRequestCallbackManager,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 11, 8)?) as *mut core::ffi::c_void,
        (check(args, 3, 11, 8)?) as usize
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    555 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ServerRequestCallbackManager::request_ef82bdf399(
        receiver as *mut crate::native::client::game::ServerRequestCallbackManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::ServerRequestCallbackInterface,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 11, 8)?) as *mut i32,
        (check(args, 3, 11, 8)?) as usize
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    556 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ServerRequestCallbackManager::request_simple_4e59505364(
        receiver as *mut crate::native::client::game::ServerRequestCallbackManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::ServerRequestCallbackInterface,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 6, 32)?) as i32,
        (check(args, 3, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    557 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::SpectatorManager::initialize_f63a313451(
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 1, 8)?) as u8,
        (check(args, 3, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    558 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::SpectatorManager::instance_3a4f5d5e15(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    559 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::SpectatorManager::read_spectator_row_19bfbe7f0e(
        receiver as *mut crate::native::client::game::SpectatorManager,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    560 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::SpectatorManager::should_show_spectator_ui_0f97a75a15(
        receiver as *mut crate::native::client::game::SpectatorManager,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    561 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::SpectatorManager::show_spectator_ui_65236a4b93(
        receiver as *mut crate::native::client::game::SpectatorManager,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    562 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::SpectatorManager::update_08c64cfd31(
        receiver as *mut crate::native::client::game::SpectatorManager,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    563 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::StatusManager::add_status_376185080c(
        receiver as *mut crate::native::client::game::StatusManager,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 3, 16)?) as u16,
        (check(args, 2, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    564 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::StatusManager::execute_status_off_a4b79b7c21(
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    565 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::StatusManager::get_remaining_time_9de1e2110d(
        receiver as *mut crate::native::client::game::StatusManager,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    566 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::StatusManager::get_source_id_cbca8545ed(
        receiver as *mut crate::native::client::game::StatusManager,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    567 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::StatusManager::get_status_id_df7e4fbcf0(
        receiver as *mut crate::native::client::game::StatusManager,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    568 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::StatusManager::get_status_index_e4e85c5936(
        receiver as *mut crate::native::client::game::StatusManager,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    569 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::StatusManager::has_status_ea5dd17704(
        receiver as *mut crate::native::client::game::StatusManager,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    570 => {
      if args.len() != 6 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::StatusManager::process_hot_dot_95d9071a4e(
        receiver as *mut crate::native::client::game::StatusManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::character::BattleChara,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 6, 32)?) as i32,
        (check(args, 3, 5, 32)?) as u32,
        (check(args, 4, 5, 32)?) as u32,
        (check(args, 5, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    571 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::StatusManager::remove_status_6c89e70fe7(
        receiver as *mut crate::native::client::game::StatusManager,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    572 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::TitleController::send_title_id_update_b156e24217(
        receiver as *mut crate::native::client::game::TitleController,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    573 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::TitleList::is_title_unlocked_3bb145a54a(
        receiver as *mut crate::native::client::game::TitleList,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    574 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::TitleList::request_title_list_9b306cb92e(
        receiver as *mut crate::native::client::game::TitleList,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    575 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::TitleList::set_title_unlocked_6689c7e036(
        receiver as *mut crate::native::client::game::TitleList,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
