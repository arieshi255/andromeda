use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x6d,
      0xef,
      0xfd,
      0x2a,
      0xfa,
      0x0e,
      0x9f,
      0xf8,
      0x6d,
      0xd2,
      0x76,
      0xcc,
      0xba,
      0x70,
      0x39,
      0x9d
    ] => Some((
      1184,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4a, 0x0e, 0x1c, 0xf2, 0xd3, 0xd1, 0x8d, 0x90, 0x61, 0x24, 0x9a, 0x0c, 0x3d, 0xdc, 0x2a, 0x98, 0x48, 0xa9,
            0xf0, 0x2c, 0x3b, 0x82, 0x0e, 0x48, 0x24, 0x20, 0xd9, 0x34, 0x0e, 0x2d, 0x82, 0xa5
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
      0x87,
      0xdc,
      0x42,
      0x22,
      0x01,
      0x26,
      0xfd,
      0x22,
      0x77,
      0x44,
      0x9d,
      0xc9,
      0x6b,
      0xed,
      0x3f,
      0x10
    ] => Some((
      1185,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x34, 0x7b, 0x39, 0x36, 0x49, 0xa5, 0x31, 0x62, 0x14, 0x6c, 0xe7, 0xe9, 0xeb, 0xfa, 0x3b, 0x0b, 0xbe, 0x07,
            0x13, 0x5f, 0xb6, 0x28, 0x51, 0x8a, 0x22, 0xa1, 0x97, 0xd2, 0x3f, 0xc2, 0x34, 0x97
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
      0x96,
      0x10,
      0x1a,
      0xbe,
      0x45,
      0x29,
      0xbb,
      0xa7,
      0xfa,
      0x5d,
      0x00,
      0x4d,
      0x0a,
      0x8b,
      0x6f,
      0x3d
    ] => Some((
      1186,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x11, 0xc8, 0x3c, 0x6a, 0x49, 0x6b, 0x63, 0x36, 0x8f, 0x53, 0x89, 0xd9, 0xb2, 0xa6, 0x29, 0x85, 0x36, 0x85,
            0xbf, 0x83, 0x0a, 0x77, 0x08, 0x97, 0xd3, 0x80, 0x95, 0x5e, 0x11, 0x68, 0x77, 0x78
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
      0x6f,
      0x04,
      0x09,
      0x85,
      0xac,
      0xa0,
      0xcb,
      0xe2,
      0x9e,
      0xad,
      0x8d,
      0x30,
      0xd4,
      0x88,
      0x20,
      0x9d
    ] => Some((
      1187,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc7, 0x4d, 0xac, 0x5c, 0x1f, 0x97, 0x41, 0xe4, 0x86, 0x08, 0xc7, 0x13, 0xd6, 0x2e, 0x0e, 0x81, 0x5a, 0x6c,
            0x64, 0xeb, 0x26, 0x94, 0xcd, 0x6f, 0xd9, 0x29, 0x0b, 0x49, 0x89, 0x9b, 0x3b, 0x1e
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
      0x45,
      0xa2,
      0xa4,
      0xd3,
      0xfb,
      0x87,
      0x5e,
      0xe7,
      0xfd,
      0x0d,
      0x97,
      0x5b,
      0x1e,
      0xe8,
      0x37,
      0xd9
    ] => Some((
      1188,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x46, 0x1b, 0x82, 0x62, 0x33, 0xd1, 0xa1, 0xf2, 0x6c, 0xf0, 0x80, 0xb8, 0xbc, 0xcb, 0xd6, 0x87, 0xc4, 0x9a,
            0xa5, 0xa4, 0x00, 0xa2, 0x29, 0x69, 0xc7, 0xbe, 0x3f, 0xc6, 0x60, 0xf7, 0x1f, 0x1a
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
      0xc7,
      0x1a,
      0xed,
      0x87,
      0x28,
      0xaa,
      0x25,
      0x17,
      0x4f,
      0x6f,
      0xb9,
      0xed,
      0x00,
      0x36,
      0xbb,
      0xda
    ] => Some((
      1189,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xec, 0x52, 0x4d, 0xb9, 0x27, 0x08, 0x9b, 0xfb, 0xa9, 0x3b, 0xb7, 0xc0, 0xe9, 0xf1, 0x54, 0x07, 0x90, 0x51,
            0xbc, 0x98, 0xd5, 0x4d, 0x01, 0x16, 0x7d, 0x08, 0x63, 0xb7, 0xa9, 0x16, 0x1e, 0xa8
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
      0x55,
      0x92,
      0xae,
      0x9a,
      0xf6,
      0x8a,
      0x51,
      0xfe,
      0x44,
      0x71,
      0x92,
      0x12,
      0x85,
      0x48,
      0xda,
      0x0a
    ] => Some((
      1190,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x38, 0x8f, 0x2d, 0x6e, 0x23, 0x85, 0x93, 0x1d, 0x24, 0x7c, 0x61, 0xa6, 0x8b, 0xb6, 0x7b, 0xe2, 0xb1, 0xd5,
            0x28, 0xac, 0x17, 0x97, 0x81, 0x67, 0x10, 0x49, 0x58, 0xdf, 0x87, 0x5e, 0x09, 0x78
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
      0x85,
      0x63,
      0xd7,
      0x03,
      0x3d,
      0x49,
      0x59,
      0x5f,
      0xa9,
      0x1b,
      0xc7,
      0x47,
      0x79,
      0x08,
      0x5b,
      0xcd
    ] => Some((
      1191,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7f, 0x1e, 0x6c, 0x80, 0xd1, 0xcd, 0x75, 0x48, 0x57, 0x49, 0x29, 0xbb, 0x78, 0x8f, 0x8e, 0x89, 0xe6, 0x92,
            0xd9, 0xc8, 0x32, 0x6d, 0xd9, 0xb0, 0xdc, 0x28, 0x0e, 0xab, 0x77, 0xa0, 0xec, 0xa3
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
      0xd5,
      0x52,
      0x55,
      0x39,
      0x89,
      0x91,
      0x7a,
      0xa9,
      0xa0,
      0x25,
      0x6a,
      0xce,
      0xd9,
      0x03,
      0xc1,
      0x68
    ] => Some((
      1192,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5c, 0x8a, 0x93, 0x03, 0x02, 0xba, 0x5a, 0x01, 0xa5, 0xeb, 0xcb, 0x92, 0x56, 0x67, 0x6a, 0x21, 0x94, 0x06,
            0x1f, 0x88, 0x1a, 0x23, 0x60, 0x84, 0x92, 0xab, 0xc1, 0xc5, 0xea, 0xaf, 0x5e, 0xd5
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
      0xb4,
      0x58,
      0x15,
      0x5b,
      0x09,
      0x62,
      0xdc,
      0x6d,
      0xd3,
      0xbc,
      0x47,
      0x31,
      0x2b,
      0x9b,
      0xd1,
      0x15
    ] => Some((
      1193,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x13, 0x5e, 0x71, 0x62, 0x31, 0xb1, 0xe6, 0x8f, 0x63, 0x06, 0x89, 0x06, 0xa5, 0x03, 0xdb, 0x21, 0x13, 0xd2,
            0x30, 0xaf, 0xdc, 0xec, 0x65, 0x3c, 0x60, 0xfb, 0x3f, 0x9b, 0x9d, 0x54, 0x8c, 0x7f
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
      0x74,
      0x3f,
      0x29,
      0x2e,
      0xab,
      0x86,
      0xc3,
      0xe1,
      0x27,
      0x27,
      0xc3,
      0xf0,
      0x63,
      0xea,
      0xb1,
      0x7f
    ] => Some((
      1194,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x26, 0xea, 0x26, 0x3d, 0xa2, 0xf7, 0x88, 0x06, 0x69, 0x3e, 0x92, 0x85, 0xcf, 0x12, 0x7e, 0xbe, 0xa6, 0x12,
            0xad, 0xd1, 0x64, 0x49, 0x4a, 0x42, 0x4f, 0x63, 0x85, 0x84, 0x61, 0x92, 0x86, 0x13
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
      0x1a,
      0x36,
      0x9a,
      0x90,
      0x26,
      0xe6,
      0x8e,
      0x08,
      0xca,
      0xe4,
      0x3f,
      0xd5,
      0x68,
      0x1e,
      0xe2,
      0xec
    ] => Some((
      1195,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xce, 0xf5, 0x7d, 0x89, 0xef, 0x2f, 0x44, 0xa1, 0x22, 0x89, 0x3a, 0xff, 0xa1, 0x74, 0xa8, 0x5b, 0xe2, 0x3d,
            0x57, 0x40, 0x44, 0x86, 0xce, 0x77, 0xc0, 0x8f, 0x4c, 0x57, 0xb1, 0xed, 0xb3, 0xf9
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
      0xf3,
      0x5c,
      0x25,
      0x01,
      0x96,
      0xa4,
      0xc8,
      0x56,
      0xb4,
      0x04,
      0x84,
      0x07,
      0xca,
      0xb2,
      0x1a,
      0xaf
    ] => Some((
      1196,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd7, 0x70, 0x53, 0xe3, 0x04, 0x9e, 0xf9, 0x32, 0x37, 0x43, 0xbd, 0xf1, 0x69, 0x79, 0x8f, 0x8a, 0xc5, 0x86,
            0x26, 0x8b, 0x38, 0x67, 0xcb, 0x87, 0xa6, 0xc3, 0xe5, 0xd8, 0x6a, 0xa3, 0xcb, 0x48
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
      0xd5,
      0x60,
      0x24,
      0x96,
      0xc0,
      0x8d,
      0x69,
      0x65,
      0x68,
      0x56,
      0x1a,
      0x6b,
      0x92,
      0x5d,
      0x53,
      0x2c
    ] => Some((
      1197,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x79, 0x5d, 0xd1, 0xdd, 0xc6, 0xa5, 0xc7, 0xb9, 0xeb, 0xef, 0x67, 0x47, 0x4e, 0xd0, 0xbe, 0x7a, 0x56, 0x84,
            0x4f, 0xea, 0x9d, 0xff, 0xf3, 0xdb, 0x05, 0x4f, 0x75, 0xf7, 0x75, 0x69, 0xcb, 0x79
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
      0x0d,
      0xd5,
      0x8d,
      0xa8,
      0xc5,
      0x26,
      0x55,
      0x3f,
      0x84,
      0x71,
      0x79,
      0xca,
      0x9a,
      0x47,
      0xb7
    ] => Some((
      1198,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6f, 0xd1, 0x86, 0xc9, 0xab, 0x41, 0x82, 0x10, 0x0f, 0xa4, 0x79, 0xf2, 0x59, 0xe9, 0x49, 0x19, 0x48, 0x06,
            0xaa, 0x66, 0x3b, 0x32, 0x87, 0xef, 0x94, 0xc4, 0x58, 0x4c, 0x46, 0xdf, 0xdd, 0x8e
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
      0xe2,
      0x22,
      0xc1,
      0xae,
      0xc2,
      0xd7,
      0x78,
      0x76,
      0x43,
      0x5d,
      0xb7,
      0x77,
      0xf1,
      0x52,
      0x5c
    ] => Some((
      1199,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcd, 0x74, 0x23, 0x16, 0x28, 0x0d, 0x37, 0xea, 0x22, 0xc6, 0xd8, 0xcc, 0x09, 0x37, 0xfe, 0xba, 0xfa, 0x4c,
            0x1c, 0x30, 0x31, 0xdf, 0xbd, 0xe3, 0x6c, 0xf1, 0x60, 0xc1, 0xb1, 0x32, 0x51, 0x09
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
      0xae,
      0x78,
      0x83,
      0x99,
      0x2d,
      0x46,
      0x7f,
      0x6e,
      0x74,
      0x4f,
      0x7e,
      0x45,
      0xd2,
      0xb5,
      0x0f,
      0xa3
    ] => Some((
      1200,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8b, 0x53, 0xc9, 0x2b, 0xf8, 0xaa, 0xd2, 0x68, 0xfb, 0x2b, 0x37, 0x7f, 0x4d, 0x40, 0xf2, 0xfb, 0xe7, 0x89,
            0x6f, 0x48, 0x30, 0x14, 0xc4, 0xea, 0x95, 0xb9, 0x1e, 0x7f, 0xbc, 0xf9, 0x8e, 0xe1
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
      0x20,
      0x5f,
      0x99,
      0x03,
      0x8d,
      0x64,
      0x88,
      0x52,
      0x21,
      0xc4,
      0xe5,
      0x25,
      0xf8,
      0xa5,
      0xa8,
      0x94
    ] => Some((
      1201,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3a, 0xc9, 0x37, 0xa9, 0x41, 0x85, 0xa4, 0x2e, 0x22, 0x25, 0xf2, 0xb8, 0x98, 0xe2, 0x3c, 0x83, 0x06, 0x9b,
            0x6f, 0x83, 0x81, 0xc8, 0xcd, 0xa2, 0x46, 0x2a, 0x1a, 0x98, 0x0f, 0x5a, 0x87, 0xf7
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
      0xbd,
      0x0e,
      0x9e,
      0x39,
      0x5e,
      0x1f,
      0xdf,
      0x5c,
      0x1d,
      0x39,
      0x89,
      0xd7,
      0x60,
      0xa4,
      0x60,
      0xa6
    ] => Some((
      1202,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcc, 0xac, 0x49, 0x22, 0xa7, 0x0d, 0x6e, 0x5d, 0x44, 0xc3, 0xc8, 0x2b, 0xe8, 0x43, 0x1f, 0xa9, 0xf3, 0x58,
            0x96, 0xac, 0x2d, 0xeb, 0x6e, 0x0a, 0x30, 0x68, 0x0e, 0x8d, 0x7e, 0xab, 0x9d, 0xca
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
      0x96,
      0x50,
      0xac,
      0x52,
      0x81,
      0x66,
      0x22,
      0x22,
      0xac,
      0xd7,
      0x8a,
      0x5e,
      0xa4,
      0x75,
      0xaf,
      0xc7
    ] => Some((
      1203,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa9, 0xbd, 0xb4, 0x4b, 0xef, 0xee, 0xc2, 0x32, 0xc2, 0x66, 0x06, 0x4f, 0x17, 0x57, 0xc4, 0x1b, 0x36, 0x9f,
            0x18, 0x93, 0xa0, 0x36, 0x4d, 0xde, 0x80, 0x6d, 0x7a, 0x32, 0x50, 0x38, 0x00, 0x1b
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
      0x49,
      0x47,
      0x1a,
      0x46,
      0xb3,
      0x9c,
      0xd5,
      0x8b,
      0x89,
      0xc6,
      0x2b,
      0x05,
      0x6b,
      0xb1,
      0xfb,
      0x91
    ] => Some((
      1204,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x51, 0x1f, 0x38, 0xa8, 0x79, 0x2e, 0xb8, 0xbb, 0x31, 0x60, 0x4d, 0x2f, 0x3d, 0x20, 0xbb, 0x20, 0x77, 0xe4,
            0x24, 0x75, 0xc3, 0xfe, 0xd9, 0x3e, 0x68, 0x8a, 0x99, 0x01, 0x1e, 0x29, 0xb2, 0xce
          ]
        },
        argument_count: 0,
        result_kind: 7,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xbf,
      0xb3,
      0x3c,
      0xc9,
      0x2e,
      0xc9,
      0xe1,
      0xf3,
      0x9b,
      0x8b,
      0xff,
      0x63,
      0x35,
      0xc2,
      0x35,
      0x3a
    ] => Some((
      1205,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x45, 0xa7, 0x24, 0x8d, 0x09, 0xd9, 0xe9, 0x2e, 0x20, 0xf2, 0x4e, 0x1b, 0x47, 0x57, 0xd9, 0xa6, 0xac, 0x4d,
            0x98, 0x7b, 0xfa, 0x93, 0xdf, 0xd2, 0x60, 0x23, 0x02, 0x3c, 0x6c, 0x42, 0x82, 0xa1
          ]
        },
        argument_count: 2,
        result_kind: 2,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x0f,
      0xa3,
      0x9c,
      0xf6,
      0xa2,
      0x1d,
      0x0b,
      0x54,
      0x10,
      0xa1,
      0x31,
      0xbb,
      0xe2,
      0x86,
      0x38,
      0xcd
    ] => Some((
      1206,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x54, 0xa3, 0x59, 0x15, 0x02, 0xa2, 0x48, 0x71, 0x55, 0x5a, 0xc3, 0x2e, 0x79, 0xed, 0xad, 0x19, 0x9b, 0x53,
            0x36, 0xb1, 0xa6, 0x49, 0x2d, 0xc1, 0x59, 0xb9, 0x89, 0x06, 0x96, 0x98, 0xa4, 0xa6
          ]
        },
        argument_count: 3,
        result_kind: 2,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x46,
      0x13,
      0x5c,
      0x3f,
      0xff,
      0x18,
      0x0b,
      0x49,
      0x2a,
      0x27,
      0x9d,
      0x87,
      0x53,
      0x42,
      0xba,
      0x90
    ] => Some((
      1207,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x74, 0xe7, 0x61, 0x77, 0xce, 0x80, 0xf3, 0x15, 0xd4, 0x47, 0x1d, 0xb0, 0x7c, 0xce, 0xf9, 0xd8, 0xcd, 0x20,
            0x54, 0x65, 0x9a, 0x57, 0xb3, 0x54, 0x23, 0x19, 0x86, 0x12, 0xea, 0x03, 0xb0, 0x97
          ]
        },
        argument_count: 2,
        result_kind: 2,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xd6,
      0x85,
      0x1b,
      0xa6,
      0x1d,
      0x2a,
      0x9d,
      0xa7,
      0x46,
      0x53,
      0x2c,
      0x03,
      0x9a,
      0xee,
      0x15,
      0x02
    ] => Some((
      1208,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x51, 0x7f, 0xfa, 0x54, 0x20, 0x83, 0xd1, 0xc6, 0x5c, 0x2c, 0xd1, 0x61, 0x35, 0xc9, 0x6d, 0x07, 0xa8, 0x52,
            0x57, 0x14, 0xd4, 0x6c, 0x83, 0x67, 0xde, 0x29, 0xf4, 0x6e, 0x08, 0x5a, 0xb5, 0x39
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
      0x69,
      0xa9,
      0x44,
      0x10,
      0x04,
      0x89,
      0x9b,
      0xaa,
      0x59,
      0x54,
      0xfb,
      0x5c,
      0x96,
      0x58,
      0xe2,
      0x74
    ] => Some((
      1209,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x44, 0x84, 0x42, 0x30, 0x3a, 0xba, 0x61, 0xe2, 0x67, 0x74, 0xd0, 0x63, 0x79, 0xf4, 0xc1, 0xa2, 0x9f, 0xb2,
            0xe8, 0xce, 0x79, 0x7a, 0xf0, 0x52, 0xdc, 0x59, 0xa6, 0x52, 0xba, 0x2b, 0x53, 0x28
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
      0xe2,
      0x64,
      0xfa,
      0x5c,
      0x31,
      0x78,
      0x20,
      0xda,
      0xff,
      0x00,
      0xaf,
      0xd6,
      0x55,
      0x6b,
      0x31,
      0x3d
    ] => Some((
      1210,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf1, 0x71, 0x29, 0x45, 0x7d, 0xd6, 0x8b, 0x55, 0xce, 0x95, 0xc1, 0x32, 0xcb, 0x25, 0x7c, 0x25, 0x47, 0x7f,
            0x89, 0x92, 0x19, 0x9f, 0xf3, 0x06, 0x0b, 0xa2, 0xea, 0xda, 0xb8, 0x48, 0x36, 0x78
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
      0xd6,
      0x74,
      0xcd,
      0xd0,
      0xc3,
      0x85,
      0xd6,
      0xa9,
      0xf8,
      0x32,
      0xb9,
      0x2a,
      0x5f,
      0x85,
      0x7a
    ] => Some((
      1211,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x50, 0x25, 0xa8, 0x7e, 0x83, 0xcc, 0x72, 0x3c, 0xb8, 0x47, 0xd8, 0x80, 0x75, 0xac, 0x06, 0x84, 0x47, 0x9e,
            0x1c, 0xd3, 0xc0, 0xb6, 0x36, 0x4b, 0x07, 0xb8, 0x9b, 0x26, 0x0a, 0x2e, 0x12, 0x4f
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
      0x63,
      0x2e,
      0x59,
      0x58,
      0xee,
      0xe8,
      0x1e,
      0x38,
      0xd0,
      0x68,
      0x59,
      0x3e,
      0x20,
      0x9b,
      0x42,
      0x76
    ] => Some((
      1212,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x95, 0x52, 0xfb, 0xed, 0xe2, 0x9e, 0x0b, 0x2b, 0xe4, 0xfd, 0x6d, 0xad, 0xbf, 0xcb, 0x72, 0xb0, 0x0c, 0x0e,
            0x35, 0xc8, 0x3f, 0x0b, 0x23, 0x54, 0x61, 0x11, 0xb3, 0x63, 0xbe, 0x1d, 0x65, 0x9d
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
      0xa5,
      0x63,
      0xb1,
      0x2d,
      0xa6,
      0xe6,
      0x42,
      0xdf,
      0x41,
      0xf5,
      0x96,
      0x02,
      0x7f,
      0xab,
      0x61,
      0x57
    ] => Some((
      1213,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x73, 0xe0, 0x29, 0xc6, 0x50, 0xfb, 0xd7, 0x6f, 0xa9, 0xf1, 0x61, 0x46, 0x5d, 0xd6, 0x34, 0x4d, 0x57, 0x16,
            0xe0, 0xfc, 0x18, 0x15, 0xd6, 0x43, 0x8b, 0xe9, 0x5d, 0x53, 0xdb, 0x6a, 0x61, 0x4c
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
      0x3d,
      0x48,
      0xf4,
      0x11,
      0x1f,
      0x38,
      0xd8,
      0x24,
      0xc7,
      0x67,
      0x4a,
      0x62,
      0x97,
      0xae,
      0x8f,
      0xb5
    ] => Some((
      1214,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa3, 0x76, 0x2c, 0x29, 0x98, 0x35, 0x93, 0x2f, 0xae, 0xfb, 0x1b, 0xa7, 0x69, 0xe5, 0x75, 0x22, 0x32, 0xfd,
            0x76, 0xca, 0x44, 0xd9, 0x0a, 0xdb, 0xfb, 0xdc, 0x57, 0x52, 0x3a, 0xac, 0x81, 0xa6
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
      0x5a,
      0x2e,
      0xdf,
      0x4b,
      0xc6,
      0x9f,
      0x08,
      0x26,
      0x03,
      0x83,
      0xfa,
      0x8e,
      0xd8,
      0x6f,
      0xee,
      0x77
    ] => Some((
      1215,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7e, 0x86, 0x63, 0x1b, 0x85, 0x63, 0x73, 0xb4, 0x52, 0xa0, 0x5a, 0x85, 0x31, 0x03, 0xc7, 0xcc, 0xfd, 0xac,
            0xd8, 0x60, 0xe7, 0xb5, 0x31, 0xe3, 0x6f, 0x36, 0xe9, 0x76, 0x81, 0x4a, 0x87, 0x6b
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
    1184 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::sound::SoundManager::set_voice_enabled_6deffd2afa(
        receiver as *mut crate::native::client::sound::SoundManager,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1185 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::support_desk::HttpConnection::close_session_87dc422201(
        receiver as *mut crate::native::client::support_desk::HttpConnection,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1186 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::support_desk::HttpConnection::dtor_96101abe45(
        receiver as *mut crate::native::client::support_desk::HttpConnection,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1187 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::support_desk::HttpConnection::open_session_6f040985ac(
        receiver as *mut crate::native::client::support_desk::HttpConnection,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1188 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::support_desk::HttpRequest::close_handle_45a2a4d3fb(
        receiver as *mut crate::native::client::support_desk::HttpRequest,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1189 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::support_desk::HttpRequest::dtor_c71aed8728(
        receiver as *mut crate::native::client::support_desk::HttpRequest,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1190 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::support_desk::HttpRequest::update_5592ae9af6(
        receiver as *mut crate::native::client::support_desk::HttpRequest,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1191 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::support_desk::HttpRequestImpl::status_callback_8563d7033d(
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::support_desk::HttpRequestImpl,
        (check(args, 2, 5, 32)?) as u32,
        (check(args, 3, 11, 8)?) as *mut core::ffi::c_void,
        (check(args, 4, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1192 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::configuration::SystemConfig::get_last_world_id_d552553989(
        receiver as *mut crate::native::client::system::configuration::SystemConfig,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    1193 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::crypt::Crc32::dtor_b458155b09(
        receiver as *mut crate::native::client::system::crypt::Crc32,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1194 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::crypt::Crc32::from_buffer_743f292eab(
        receiver as *mut crate::native::client::system::crypt::Crc32,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void,
        (check(args, 1, 7, 64)?) as u64
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1195 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::crypt::Crc32::get_digest_1a369a9026(
        receiver as *mut crate::native::client::system::crypt::Crc32,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    1196 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::file::FileDescriptor::read_f35c250196(
        receiver as *mut crate::native::client::system::file::FileDescriptor,
        context,
        (check(args, 0, 11, 8)?) as *mut u8,
        (check(args, 1, 7, 64)?) as u64,
        (check(args, 2, 7, 64)?) as u64,
        (check_bool(args, 3)?) as u8
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    1197 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::file::FileHandle::reset_d5602496c0(
        receiver as *mut crate::native::client::system::file::FileHandle,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1198 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::file::FileHandleIndex::reset_370dd58da8(
        receiver as *mut crate::native::client::system::file::FileHandleIndex,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    1199 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::file::FileHandleIndex::return_80e222c1ae(
        receiver as *mut crate::native::client::system::file::FileHandleIndex,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1200 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::system::file::FileHandleManager::instance_ae7883992d(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    1201 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::file::FileInterface::close_205f99038d(
        receiver as *mut crate::native::client::system::file::FileInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1202 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::file::FileInterface::ctor_bd0e9e395e(
        receiver as *mut crate::native::client::system::file::FileInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1203 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::file::FileInterface::dtor_9650ac5281(
        receiver as *mut crate::native::client::system::file::FileInterface,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1204 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::file::FileInterface::get_file_size_49471a46b3(
        receiver as *mut crate::native::client::system::file::FileInterface,
        context
      )
      .map(|result| value(7, result as u64))
      .map_err(status)
    }
    1205 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::file::FileInterface::read_bfb33cc92e(
        receiver as *mut crate::native::client::system::file::FileInterface,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void,
        (check(args, 1, 7, 64)?) as u64
      )
      .map(|result| value(2, result as u64))
      .map_err(status)
    }
    1206 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::file::FileInterface::read_at_0fa39cf6a2(
        receiver as *mut crate::native::client::system::file::FileInterface,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void,
        (check(args, 1, 7, 64)?) as u64,
        (check(args, 2, 7, 64)?) as u64
      )
      .map(|result| value(2, result as u64))
      .map_err(status)
    }
    1207 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::file::FileInterface::write_46135c3fff(
        receiver as *mut crate::native::client::system::file::FileInterface,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void,
        (check(args, 1, 7, 64)?) as u64
      )
      .map(|result| value(2, result as u64))
      .map_err(status)
    }
    1208 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::file::FileThread::do_file_job_d6851ba61d(
        receiver as *mut crate::native::client::system::file::FileThread,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::file::FileDescriptor,
        (check(args, 1, 6, 32)?) as i32,
        (check_bool(args, 2)?) as u8
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    1209 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::file::FileThread::read_sq_pack_69a9441004(
        receiver as *mut crate::native::client::system::file::FileThread,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::file::FileDescriptor,
        (check(args, 1, 6, 32)?) as i32,
        (check_bool(args, 2)?) as u8
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    1210 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::framework::EnvironmentManager::set_master_volume_e264fa5c31(
        receiver as *mut crate::native::client::system::framework::EnvironmentManager,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1211 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::framework::EnvironmentManager::set_volume_a8d674cdd0(
        receiver as *mut crate::native::client::system::framework::EnvironmentManager,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 6, 32)?) as i32,
        (check_bool(args, 2)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1212 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::framework::EnvironmentManager::set_window_mode_632e5958ee(
        receiver as *mut crate::native::client::system::framework::EnvironmentManager,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1213 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::framework::EnvironmentManager::set_window_mode_fullscreen_a563b12da6(
        receiver as *mut crate::native::client::system::framework::EnvironmentManager,
        context,
        (check(args, 0, 4, 16)?) as i16,
        (check(args, 1, 4, 16)?) as i16,
        (check(args, 2, 4, 16)?) as i16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1214 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::system::framework::EnvironmentManager::set_window_mode_windowed_3d48f4111f(
        receiver as *mut crate::native::client::system::framework::EnvironmentManager,
        context,
        (check(args, 0, 4, 16)?) as i16,
        (check(args, 1, 4, 16)?) as i16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1215 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::system::framework::GameWindow::instance_5a2edf4bc6(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
