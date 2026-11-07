use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xed,
      0xd3,
      0x7c,
      0xfc,
      0x26,
      0x70,
      0x45,
      0x5d,
      0xb6,
      0x17,
      0xd7,
      0x35,
      0x1e,
      0x86,
      0xe9,
      0xeb
    ] => Some((
      160,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x56, 0x8b, 0xc7, 0x99, 0x29, 0x6e, 0x75, 0xfe, 0x90, 0xcc, 0x08, 0x66, 0xc5, 0x17, 0x6b, 0x9b, 0xd8, 0xa7,
            0xbd, 0x20, 0x2f, 0x46, 0xa7, 0xe2, 0xc6, 0x05, 0x89, 0x3d, 0x5a, 0xe1, 0x67, 0x32
          ]
        },
        argument_count: 5,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x71,
      0x51,
      0xd9,
      0xa6,
      0xc7,
      0x14,
      0x65,
      0x83,
      0x51,
      0x0f,
      0x26,
      0x9c,
      0x5f,
      0x2d,
      0xf8,
      0xdc
    ] => Some((
      161,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x15, 0x46, 0x90, 0xb2, 0x43, 0x08, 0xe7, 0x9a, 0xe0, 0xfa, 0x86, 0x0a, 0x05, 0x2c, 0x88, 0x35, 0xca, 0x31,
            0x29, 0xd3, 0x02, 0xa8, 0xfd, 0x09, 0xb6, 0x0e, 0xcf, 0xbc, 0x5e, 0x01, 0x94, 0x2d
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
      0xc7,
      0x2a,
      0x51,
      0xfb,
      0x20,
      0xe7,
      0xc7,
      0x1b,
      0x25,
      0xc3,
      0xe0,
      0xc1,
      0x92,
      0x47,
      0xe5,
      0x1a
    ] => Some((
      162,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x65, 0x49, 0x7d, 0x8a, 0xb1, 0xf5, 0x46, 0xa8, 0xfe, 0x96, 0x85, 0x4f, 0x4e, 0xcd, 0x71, 0xf9, 0x98, 0x18,
            0x71, 0x2a, 0xa5, 0xa4, 0xa7, 0x9a, 0xb0, 0x09, 0xf3, 0x91, 0xcb, 0x93, 0x4f, 0x7c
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
      0xcf,
      0x47,
      0x4e,
      0x84,
      0xe8,
      0xa8,
      0x72,
      0xaa,
      0x06,
      0x60,
      0x13,
      0xf6,
      0x03,
      0xc3,
      0x65,
      0xc5
    ] => Some((
      163,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x68, 0xdf, 0xe3, 0xc7, 0xbd, 0xa3, 0xb3, 0x3b, 0xad, 0x6c, 0x86, 0x4a, 0xe3, 0xcf, 0xf4, 0xb3, 0x85, 0xf6,
            0xb1, 0x8a, 0x3f, 0xa2, 0x0e, 0x2e, 0xb9, 0xd6, 0x0b, 0x66, 0x07, 0xb0, 0x65, 0xa1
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
      0x35,
      0x28,
      0xd9,
      0xe2,
      0x93,
      0xba,
      0xb1,
      0x0a,
      0xd7,
      0xae,
      0x02,
      0x68,
      0xa9,
      0xbd,
      0xc9
    ] => Some((
      164,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb8, 0x13, 0x0e, 0xe0, 0x6f, 0xe3, 0x9a, 0xad, 0xc5, 0x11, 0xcf, 0x40, 0xc3, 0xe0, 0xee, 0xb3, 0xc6, 0xa2,
            0x97, 0x76, 0xb3, 0x85, 0x22, 0x57, 0x03, 0xe4, 0xfa, 0xcd, 0xe0, 0xb2, 0xe8, 0xb1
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
      0x42,
      0x71,
      0xa6,
      0x94,
      0x2b,
      0xee,
      0x21,
      0x03,
      0x41,
      0x2a,
      0xb4,
      0x2d,
      0xfc,
      0x63,
      0x27,
      0x56
    ] => Some((
      165,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x72, 0x5d, 0x7d, 0xdf, 0xd3, 0x1e, 0x7b, 0x8f, 0x29, 0x6e, 0xc9, 0x70, 0x84, 0x99, 0x20, 0x95, 0x3d, 0x07,
            0x9c, 0xaa, 0x92, 0x30, 0x13, 0x06, 0x88, 0xed, 0x35, 0x41, 0x9c, 0x7c, 0xdd, 0x88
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
      0xad,
      0x2c,
      0xe6,
      0xe2,
      0x4e,
      0x8e,
      0xf2,
      0xe1,
      0x8a,
      0xac,
      0xbe,
      0xc7,
      0x2d,
      0x1e,
      0xb6,
      0xc6
    ] => Some((
      166,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0a, 0x3b, 0x8c, 0x39, 0x2a, 0xb4, 0x72, 0xeb, 0x56, 0xd1, 0x5d, 0x81, 0x0e, 0xba, 0xfd, 0xb5, 0x56, 0x0f,
            0xe6, 0x2f, 0x26, 0xdb, 0x27, 0x61, 0xec, 0x86, 0xed, 0x5d, 0xe7, 0x11, 0xd7, 0x3b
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
      0xaf,
      0x64,
      0x7c,
      0x2b,
      0xb8,
      0x41,
      0xb6,
      0xdb,
      0x91,
      0x26,
      0xe7,
      0xb7,
      0x4a,
      0x71,
      0x68,
      0x0e
    ] => Some((
      167,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x55, 0x2d, 0x0e, 0xc8, 0xf6, 0x83, 0xc1, 0x86, 0xa8, 0x6a, 0xcb, 0xb3, 0xf4, 0x3e, 0xcf, 0x8e, 0x67, 0xc0,
            0x7c, 0x36, 0x10, 0x9a, 0x81, 0x09, 0x2c, 0xbd, 0xa6, 0xdf, 0xd4, 0xc2, 0x92, 0xe0
          ]
        },
        argument_count: 7,
        result_kind: 8,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x33,
      0xa3,
      0x70,
      0x25,
      0xe8,
      0x96,
      0x8c,
      0x72,
      0x9c,
      0x5d,
      0x3b,
      0x41,
      0x2c,
      0x41,
      0x27,
      0x27
    ] => Some((
      168,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdb, 0xfe, 0x8e, 0x7e, 0x1a, 0x63, 0xea, 0x24, 0xd7, 0xb4, 0x15, 0x15, 0xfe, 0x6a, 0x96, 0x95, 0x4d, 0x8e,
            0xaf, 0x0e, 0xd2, 0xa1, 0x07, 0xe6, 0x77, 0xc5, 0x5e, 0x37, 0x18, 0xca, 0xc8, 0x5b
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
      0xa8,
      0x36,
      0xf4,
      0x4d,
      0x32,
      0x48,
      0x7e,
      0xf9,
      0x74,
      0x79,
      0x97,
      0x1b,
      0x53,
      0x55,
      0xe7,
      0xfb
    ] => Some((
      169,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x31, 0xdc, 0x44, 0xc0, 0x71, 0xad, 0xea, 0x69, 0x27, 0x98, 0x85, 0x90, 0xb7, 0xb4, 0x52, 0x3c, 0x76, 0x2b,
            0xdf, 0xf8, 0xfe, 0xa3, 0x3d, 0xe4, 0x30, 0xba, 0xa8, 0xb8, 0x26, 0x81, 0x44, 0x63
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
      0xb4,
      0x14,
      0xda,
      0xd7,
      0x4a,
      0x3a,
      0xf3,
      0x63,
      0x1d,
      0x58,
      0x6d,
      0x2c,
      0x4b,
      0xcc,
      0x99,
      0x69
    ] => Some((
      170,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb9, 0xbb, 0x9b, 0xbe, 0xa0, 0xd3, 0x77, 0xb0, 0xd6, 0xc6, 0x3a, 0x4b, 0x66, 0x5c, 0xbb, 0xbd, 0x4c, 0xb9,
            0x4e, 0x31, 0x88, 0x6c, 0xf1, 0x14, 0xda, 0x62, 0xfb, 0xc9, 0x3a, 0x75, 0x54, 0x38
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
      0x42,
      0x8b,
      0x46,
      0x20,
      0x21,
      0xcf,
      0x1a,
      0xcb,
      0xa4,
      0x23,
      0x46,
      0x70,
      0x3f,
      0x65,
      0x44,
      0xb0
    ] => Some((
      171,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc2, 0xf1, 0x90, 0xb8, 0x2f, 0x2f, 0x00, 0xc5, 0x33, 0xfb, 0x01, 0x8d, 0x15, 0x40, 0xb8, 0x8d, 0x19, 0x32,
            0x88, 0x1f, 0xb1, 0xac, 0xd0, 0x92, 0xf0, 0x09, 0xe1, 0xf3, 0xf5, 0x79, 0xda, 0x79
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
      0x5b,
      0xbb,
      0x88,
      0xcb,
      0x3f,
      0xf3,
      0xc4,
      0x8a,
      0xb2,
      0x55,
      0x79,
      0x50,
      0x3b,
      0xe9,
      0xbf,
      0x92
    ] => Some((
      172,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf1, 0xd9, 0x74, 0xfe, 0x22, 0x49, 0xf2, 0x76, 0x9d, 0x6d, 0x7e, 0xc6, 0xfe, 0xf0, 0x32, 0x58, 0x61, 0x4c,
            0xa4, 0x4f, 0x49, 0x5d, 0xe3, 0xb9, 0x7a, 0xaa, 0xca, 0x03, 0x32, 0x78, 0x06, 0xed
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
      0xbe,
      0xb9,
      0xae,
      0x87,
      0xf6,
      0xeb,
      0xd2,
      0x18,
      0x56,
      0x1d,
      0x11,
      0xfd,
      0x35,
      0x79,
      0xf7,
      0x86
    ] => Some((
      173,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9b, 0xe9, 0x0f, 0x31, 0x9d, 0xfd, 0xfe, 0x16, 0xb7, 0x8a, 0xcc, 0x3a, 0xad, 0x1a, 0x93, 0x70, 0x38, 0x08,
            0x9d, 0xad, 0x4d, 0x3d, 0xdf, 0xe5, 0xeb, 0xba, 0x91, 0x68, 0xa3, 0x1a, 0xc6, 0x4f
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
      0x4e,
      0xd5,
      0xd8,
      0x2f,
      0x4f,
      0x4a,
      0x9b,
      0xb4,
      0x0b,
      0x51,
      0xd7,
      0x93,
      0xf5,
      0x98,
      0x15,
      0x6c
    ] => Some((
      174,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x48, 0x75, 0x1c, 0x79, 0xde, 0xa2, 0xc2, 0x04, 0xd7, 0xcb, 0x8b, 0xcf, 0x51, 0x18, 0x55, 0xe9, 0x1f, 0xe4,
            0x61, 0xf2, 0x08, 0x5b, 0x53, 0xf2, 0x80, 0x30, 0xa5, 0x3d, 0xa0, 0xf6, 0xb8, 0x8e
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
      0x2c,
      0x55,
      0x13,
      0xdd,
      0x87,
      0x7a,
      0x56,
      0xae,
      0x64,
      0x04,
      0xb5,
      0x0a,
      0x14,
      0x01,
      0xef,
      0x1f
    ] => Some((
      175,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf3, 0x71, 0xad, 0xd8, 0x8f, 0x61, 0x87, 0xf0, 0xde, 0x74, 0xbc, 0xce, 0x83, 0xaf, 0x88, 0x17, 0x65, 0x0e,
            0x28, 0xa3, 0xc6, 0x47, 0x55, 0xb1, 0x0d, 0xc1, 0x16, 0x11, 0x80, 0x88, 0x58, 0x36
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
      0x94,
      0xca,
      0xd3,
      0xa3,
      0x77,
      0x2e,
      0xd8,
      0x0b,
      0xc0,
      0x44,
      0xc7,
      0x70,
      0x8d,
      0x12,
      0x17,
      0x15
    ] => Some((
      176,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x43, 0xde, 0xde, 0x18, 0x0a, 0xb0, 0x96, 0x5f, 0x07, 0x55, 0xf1, 0xe3, 0x3a, 0x7c, 0xf5, 0x60, 0x57, 0xb8,
            0xdd, 0x90, 0x34, 0xe3, 0x6b, 0x79, 0x0d, 0xab, 0x45, 0x0b, 0xef, 0x29, 0x49, 0xd7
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
      0xe9,
      0x3d,
      0x5e,
      0x27,
      0x1d,
      0x91,
      0x8a,
      0x62,
      0xf1,
      0x04,
      0xfc,
      0x51,
      0xec,
      0x8e,
      0x87,
      0xfc
    ] => Some((
      177,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x92, 0xc4, 0x07, 0x87, 0x1a, 0xb6, 0x84, 0xf8, 0x40, 0x05, 0x50, 0xd9, 0x76, 0xf2, 0x76, 0x2f, 0x4c, 0x0b,
            0xae, 0xae, 0x81, 0x59, 0x94, 0x94, 0xd6, 0x3e, 0x1f, 0x5d, 0xa6, 0xc2, 0x74, 0xbc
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
      0xc2,
      0xba,
      0x6f,
      0x4c,
      0xcd,
      0x21,
      0x2b,
      0x6d,
      0xf7,
      0x2a,
      0xaa,
      0x43,
      0x7d,
      0xb0,
      0x12,
      0xdb
    ] => Some((
      178,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xae, 0x48, 0x0c, 0x9a, 0xa1, 0x61, 0xef, 0xf9, 0x01, 0x25, 0x72, 0xaf, 0xb5, 0x67, 0xb5, 0xfc, 0x79, 0xc0,
            0x4b, 0x0b, 0xad, 0x53, 0x2d, 0xab, 0xfc, 0x13, 0x6f, 0xcb, 0xdc, 0xa1, 0x4e, 0x53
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
      0xe0,
      0x47,
      0x2b,
      0xa7,
      0x3d,
      0x1c,
      0x18,
      0x99,
      0x72,
      0x9e,
      0xcb,
      0x5d,
      0xf3,
      0x7d,
      0xb5,
      0xdc
    ] => Some((
      179,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf9, 0x11, 0xaf, 0xcd, 0x7c, 0x2f, 0x1a, 0x5e, 0x54, 0xd2, 0x97, 0x7b, 0xb4, 0xf7, 0x5a, 0x13, 0x15, 0x4f,
            0x7a, 0x1e, 0x2e, 0xe0, 0x2f, 0x4b, 0x72, 0x78, 0xc7, 0x41, 0xfc, 0xf2, 0x4f, 0x5f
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
      0x90,
      0x5c,
      0x87,
      0xcc,
      0x82,
      0x0b,
      0xdb,
      0x74,
      0x2d,
      0x57,
      0x80,
      0x9c,
      0x3e,
      0xac,
      0x78,
      0xcc
    ] => Some((
      180,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x24, 0xc9, 0x8f, 0xd6, 0x8c, 0x4f, 0x42, 0x55, 0x2c, 0xb5, 0xe3, 0x18, 0x21, 0x38, 0xad, 0x5d, 0x33, 0x07,
            0xd0, 0x69, 0x3d, 0x7d, 0x29, 0x11, 0x3e, 0xb8, 0x9f, 0xcb, 0x1d, 0x02, 0xf6, 0x53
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
      0x98,
      0xd7,
      0xc3,
      0xc3,
      0x14,
      0x40,
      0x43,
      0xc3,
      0xec,
      0x08,
      0xc2,
      0x6d,
      0x73,
      0xd7,
      0x84,
      0x72
    ] => Some((
      181,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbc, 0x6f, 0x34, 0x13, 0xc2, 0xe6, 0xf1, 0xcd, 0x14, 0xd2, 0x75, 0x11, 0xd6, 0x5f, 0x4c, 0x10, 0x32, 0x51,
            0x23, 0xfd, 0x68, 0xe2, 0x4b, 0x9d, 0x99, 0xea, 0xfe, 0xe4, 0xa8, 0x98, 0x1a, 0x07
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
      0x37,
      0x17,
      0x48,
      0xf4,
      0x84,
      0x15,
      0x1e,
      0x6f,
      0x3e,
      0x27,
      0xe8,
      0xff,
      0xf7,
      0x62,
      0x04,
      0x01
    ] => Some((
      182,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x24, 0x4f, 0x61, 0xc8, 0x7f, 0x6e, 0x34, 0xaf, 0xe2, 0xaa, 0x00, 0xaa, 0x48, 0xf1, 0x9a, 0x22, 0x34, 0x87,
            0xa4, 0x7d, 0xf2, 0xf0, 0x53, 0x7a, 0x2a, 0x2a, 0xf8, 0x96, 0x53, 0x6c, 0x92, 0xab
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
      0x69,
      0xe2,
      0xbd,
      0x6b,
      0x1b,
      0xec,
      0xd3,
      0x42,
      0x41,
      0xb0,
      0x21,
      0x9d,
      0x2f,
      0x78,
      0x9e,
      0xf9
    ] => Some((
      183,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4f, 0xc7, 0x77, 0x8a, 0x93, 0x65, 0x37, 0x16, 0x82, 0x71, 0x7a, 0xbf, 0x7b, 0x62, 0x2b, 0x36, 0x5d, 0x08,
            0x8e, 0xc9, 0x4d, 0x5d, 0xbe, 0x5f, 0x1a, 0xdb, 0x94, 0x09, 0xe5, 0x82, 0x42, 0x80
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
      0x96,
      0x14,
      0xbf,
      0x40,
      0xa7,
      0x98,
      0xe5,
      0xeb,
      0x48,
      0xee,
      0xb4,
      0x62,
      0x24,
      0x23,
      0x0b,
      0x47
    ] => Some((
      184,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x07, 0x67, 0xd1, 0x94, 0x7e, 0x97, 0x81, 0x60, 0x1f, 0x95, 0x22, 0xfe, 0x34, 0x60, 0x01, 0x34, 0x15, 0x7f,
            0xa2, 0x9c, 0x24, 0x1f, 0xfc, 0x6f, 0x2b, 0xd3, 0x47, 0xa7, 0x57, 0x49, 0xcf, 0xdc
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
      0x2b,
      0x7f,
      0x43,
      0x46,
      0x58,
      0x96,
      0x0e,
      0xb6,
      0xcc,
      0x3d,
      0xfc,
      0xf2,
      0x22,
      0xfb,
      0x64,
      0xf3
    ] => Some((
      185,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1c, 0x25, 0x54, 0x37, 0xca, 0x7e, 0x47, 0x13, 0x0a, 0x96, 0x88, 0x4d, 0x5c, 0xe8, 0x7b, 0x40, 0xf2, 0xfb,
            0x0a, 0x11, 0xd6, 0xaa, 0x66, 0x03, 0x52, 0x6f, 0x73, 0xed, 0xe6, 0x34, 0x50, 0x76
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
      0xd9,
      0x42,
      0x4c,
      0x2e,
      0x3f,
      0xf1,
      0x33,
      0xbd,
      0xd6,
      0x1b,
      0xbc,
      0xf9,
      0x67,
      0xa0,
      0x15,
      0x47
    ] => Some((
      186,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4d, 0xf1, 0x97, 0xa8, 0x0f, 0x4f, 0xe4, 0xa1, 0x5f, 0x58, 0xfc, 0xa5, 0x18, 0x04, 0x64, 0xbe, 0xae, 0x35,
            0x4e, 0x93, 0x98, 0x9e, 0x62, 0x4c, 0xbc, 0x02, 0xa2, 0x62, 0xd7, 0x98, 0x60, 0x48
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
      0xec,
      0xaf,
      0xf8,
      0x9f,
      0x2f,
      0x36,
      0x28,
      0x72,
      0x7d,
      0xb9,
      0x3e,
      0x97,
      0x27,
      0x0d,
      0x2c,
      0x5c
    ] => Some((
      187,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3f, 0xcf, 0xef, 0x10, 0x72, 0xbb, 0xc3, 0x37, 0xf2, 0x8d, 0xdc, 0xca, 0x55, 0x08, 0x82, 0x0e, 0x92, 0xc8,
            0x4a, 0xf3, 0x08, 0xc5, 0x16, 0x5c, 0x30, 0xea, 0x81, 0x15, 0xc0, 0x36, 0x1b, 0x7a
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
      0xc8,
      0x3e,
      0x17,
      0x0b,
      0x97,
      0x61,
      0x62,
      0x14,
      0x92,
      0xf5,
      0x44,
      0xd3,
      0xcd,
      0x36,
      0x71,
      0xcf
    ] => Some((
      188,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xeb, 0x4f, 0x21, 0xd3, 0x87, 0xb1, 0x9c, 0xb4, 0xa4, 0x19, 0xc6, 0xe5, 0x8d, 0xa7, 0x6e, 0x6c, 0x70, 0xe9,
            0x12, 0x74, 0x59, 0x48, 0x07, 0xe4, 0xdf, 0x07, 0xcb, 0xdc, 0x54, 0x61, 0x04, 0xe0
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
      0x5d,
      0x32,
      0xad,
      0xb3,
      0x7f,
      0x6e,
      0x3c,
      0xe4,
      0xb5,
      0x6c,
      0x98,
      0x8d,
      0xdd,
      0xcb,
      0xdd,
      0x58
    ] => Some((
      189,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9c, 0x75, 0x44, 0x45, 0x72, 0x60, 0x25, 0x96, 0xd9, 0xaf, 0xf4, 0xa9, 0x61, 0x2d, 0xb7, 0xa5, 0xdb, 0x91,
            0x09, 0x1d, 0x04, 0x13, 0x62, 0x2b, 0x19, 0xaa, 0xb5, 0x3c, 0xe2, 0x18, 0xdc, 0xb6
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
      0xc9,
      0x57,
      0x76,
      0x0b,
      0x2e,
      0xbb,
      0x83,
      0x04,
      0x3c,
      0xa0,
      0x51,
      0x2f,
      0xcc,
      0x97,
      0x8a,
      0xea
    ] => Some((
      190,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb2, 0xfa, 0x45, 0x8b, 0x7d, 0xed, 0x7f, 0x81, 0xc9, 0x00, 0x2f, 0xd1, 0x72, 0xee, 0x53, 0xab, 0x63, 0x78,
            0xe9, 0x14, 0x75, 0x94, 0xb8, 0x07, 0xfc, 0x7d, 0x7a, 0xc6, 0x3a, 0x08, 0x0a, 0xf2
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
      0xd9,
      0x6c,
      0xa7,
      0xc2,
      0xb1,
      0xe8,
      0x8d,
      0x42,
      0xd2,
      0x58,
      0x72,
      0xec,
      0x84,
      0xed,
      0xa8,
      0x48
    ] => Some((
      191,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc7, 0xa5, 0x2b, 0x44, 0x02, 0xed, 0x98, 0x2d, 0x05, 0x0d, 0xb6, 0xe5, 0xf0, 0x39, 0x8a, 0xaa, 0xb0, 0xd8,
            0x99, 0x2e, 0xed, 0xc4, 0x29, 0x89, 0xa4, 0x79, 0x92, 0x37, 0x22, 0x16, 0x5e, 0x55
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
    160 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::CurrencyManager::set_item_data_edd37cfc26(
        receiver as *mut crate::native::client::game::CurrencyManager,
        context,
        (check(args, 0, 2, 8)?) as i8,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 5, 32)?) as u32,
        (check(args, 3, 5, 32)?) as u32,
        (check_bool(args, 4)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    161 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::DomanEnclaveManager::instance_7151d9a6c7(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    162 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::DutyActionManager::get_duty_action_id_c72a51fb20(
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    163 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::DutyActionManager::get_instance_if_ready_cf474e84e8(context)
        .map(|result| value(VALUE_ADDRESS, result as u64))
        .map_err(status)
    }
    164 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::ActionTimelineCallbackInterface::dtor_d33528d9e2(
        receiver as *mut crate::native::client::game::event::ActionTimelineCallbackInterface,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    165 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::ActionTimelineCallbackInterface::handle_callback_4271a6942b(
        receiver as *mut crate::native::client::game::event::ActionTimelineCallbackInterface,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::character::Character,
        (check(args, 1, 3, 16)?) as u16,
        (check(args, 2, 7, 64)?) as u64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    166 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::CraftEventHandler::end_crafting_mode_ad2ce6e24e(
        receiver as *mut crate::native::client::game::event::CraftEventHandler,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    167 => {
      if args.len() != 7 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::DailyQuestMap::calculate_available_quests_af647c2bb8(receiver as *mut crate::native::client::game::event::DailyQuestMap, context, (check(args, 0, 11, 8)?) as *mut crate::native::client::game::character::Character, (check(args, 1, 11, 8)?) as *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::ffxiv_members::client_members::game_members::event_members::daily_quest_map_members::entry_uint_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::ffxiv_members::client_members::game_members::event_members::daily_quest_map_members::entry__members::Node__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_ffxiv_client_game_event_dailyquestmap_entry__uint__ffxivclientstr_b7d16ede, (check(args, 2, 1, 8)?) as u8, (check_bool(args, 3)?) as u8, (check(args, 4, 1, 8)?) as u8, (check_bool(args, 5)?) as u8, (check(args, 6, 11, 8)?) as *mut *mut crate::native::client::game::event::QuestEventHandler).map(|result| value(8, result as u64)).map_err(status)
    }
    168 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::Director::populate_map_markers_33a37025e8(
        receiver as *mut crate::native::client::game::event::Director,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 11, 8)?)
          as *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_ui_mapmarkerdata
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    169 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventFramework::can_leave_current_content_a836f44d32(context)
        .map(|result| result as u64)
        .map_err(status)
        .and_then(bool_result)
    }
    170 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventFramework::check_interact_range_b414dad74a(
        receiver as *mut crate::native::client::game::event::EventFramework,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::object::GameObject,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::game::object::GameObject,
        (check(args, 2, 1, 8)?) as u8,
        (check_bool(args, 3)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    171 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventFramework::get_content_director_428b462021(
        receiver as *mut crate::native::client::game::event::EventFramework,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    172 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventFramework::get_current_content_id_5bbb88cb3f(context)
        .map(|result| value(5, result as u64))
        .map_err(status)
    }
    173 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventFramework::get_event_handler_by_id_beb9ae87f6(
        receiver as *mut crate::native::client::game::event::EventFramework,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    174 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventFramework::get_event_map_markers_4ed5d82f4f(
        receiver as *mut crate::native::client::game::event::EventFramework,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 11, 8)?)
          as *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_ui_mapmarkerdata
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    175 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::event::EventFramework::get_initializing_scene_data_2c5513dd87(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    176 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventFramework::get_instance_content_director_94cad3a377(
        receiver as *mut crate::native::client::game::event::EventFramework,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    177 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventFramework::get_massive_pc_content_director_e93d5e271d(
        receiver as *mut crate::native::client::game::event::EventFramework,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    178 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventFramework::get_public_content_director_c2ba6f4ccd(
        receiver as *mut crate::native::client::game::event::EventFramework,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    179 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::event::EventFramework::instance_e0472ba73d(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    180 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventFramework::interact_with_handler_from_selector_905c87cc82(
        receiver as *mut crate::native::client::game::event::EventFramework,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    181 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventFramework::interact_with_reaction_event_object_98d7c3c314(
        receiver as *mut crate::native::client::game::event::EventFramework,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::object::GameObject
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    182 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventFramework::leave_current_content_371748f484(
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    183 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventFramework::set_territory_type_id_69e2bd6b1b(
        receiver as *mut crate::native::client::game::event::EventFramework,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    184 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventGPoseController::add_character_to_g_pose_9614bf40a7(
        receiver as *mut crate::native::client::game::event::EventGPoseController,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::character::Character,
        (check(args, 1, 7, 64)?) as u64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    185 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventGPoseController::disable_camera_light_2b7f434658(
        receiver as *mut crate::native::client::game::event::EventGPoseController,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    186 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventGPoseController::enable_camera_light_d9424c2e3f(
        receiver as *mut crate::native::client::game::event::EventGPoseController,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    187 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventGPoseController::is_face_camera_enabled_ecaff89f2f(
        receiver as *mut crate::native::client::game::event::EventGPoseController,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    188 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventGPoseController::is_gaze_camera_enabled_c83e170b97(
        receiver as *mut crate::native::client::game::event::EventGPoseController,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    189 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventGPoseController::remove_character_from_g_pose_5d32adb37f(
        receiver as *mut crate::native::client::game::event::EventGPoseController,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::character::Character
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    190 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventGPoseController::toggle_face_camera_c957760b2e(
        receiver as *mut crate::native::client::game::event::EventGPoseController,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    191 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventGPoseController::toggle_gaze_camera_d96ca7c2b1(
        receiver as *mut crate::native::client::game::event::EventGPoseController,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
