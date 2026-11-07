use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x37,
      0x84,
      0x85,
      0xd5,
      0x17,
      0x97,
      0xea,
      0x8f,
      0xd8,
      0xbe,
      0xd7,
      0xd6,
      0x26,
      0xb5,
      0x3a,
      0x6a
    ] => Some((
      2240,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb5, 0xa5, 0xf4, 0x3c, 0x42, 0x7f, 0x93, 0x67, 0x5b, 0x47, 0x57, 0xe6, 0x58, 0xc9, 0x54, 0x12, 0xfb, 0x81,
            0x84, 0xcc, 0x7f, 0x5f, 0x96, 0x3c, 0x35, 0xc8, 0x37, 0x63, 0xfa, 0x1c, 0x14, 0x41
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
      0xd6,
      0x40,
      0xe1,
      0x9d,
      0xaf,
      0x0d,
      0x9b,
      0x8d,
      0x73,
      0x47,
      0xf4,
      0x49,
      0xb7,
      0x0c,
      0x15
    ] => Some((
      2241,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf3, 0x8a, 0x2d, 0x48, 0xa4, 0x48, 0xe2, 0x49, 0xd3, 0x04, 0x46, 0x89, 0x24, 0x4c, 0x11, 0xb2, 0x64, 0xf1,
            0x3f, 0xc7, 0xbf, 0x9e, 0x88, 0xab, 0x44, 0x53, 0x85, 0x67, 0x5e, 0x5b, 0x28, 0x61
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
      0x06,
      0xa6,
      0x37,
      0xd6,
      0xff,
      0x58,
      0x74,
      0x12,
      0x9c,
      0xa6,
      0x90,
      0xc7,
      0x4d,
      0x3e,
      0x92,
      0xb8
    ] => Some((
      2242,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0d, 0xad, 0x28, 0x35, 0xe3, 0x3b, 0x95, 0xb4, 0x1a, 0x36, 0x0a, 0xf5, 0xe1, 0x12, 0xd0, 0xd4, 0xff, 0xeb,
            0xb4, 0xeb, 0x89, 0x5b, 0x8f, 0x1c, 0xfc, 0x07, 0x41, 0xb5, 0x11, 0x5a, 0x08, 0xae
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
      0x84,
      0x78,
      0xd9,
      0xcd,
      0x08,
      0x74,
      0x3f,
      0x1a,
      0x47,
      0x86,
      0xf0,
      0x71,
      0xd2,
      0x2b,
      0x5b,
      0x00
    ] => Some((
      2243,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7a, 0xe3, 0xa6, 0x0c, 0x7c, 0x05, 0x0c, 0x98, 0x99, 0x60, 0x84, 0x26, 0x6c, 0xc7, 0x66, 0xa7, 0x74, 0x19,
            0x87, 0x8f, 0xde, 0x0f, 0x5e, 0x0d, 0xbe, 0xcb, 0xc5, 0xbe, 0x4b, 0x52, 0xe7, 0xd3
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
      0xcb,
      0xe2,
      0x65,
      0x4f,
      0xe6,
      0x51,
      0x3d,
      0x2f,
      0xff,
      0xf1,
      0x70,
      0x64,
      0xc5,
      0x7d,
      0x1d,
      0x00
    ] => Some((
      2244,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xaf, 0x99, 0x1a, 0x7c, 0x1d, 0xa1, 0x30, 0xba, 0x9b, 0xb3, 0xc4, 0x9a, 0xb1, 0x31, 0xbe, 0x9a, 0x87, 0xd4,
            0x2a, 0x2f, 0xfd, 0x30, 0x72, 0xfd, 0xac, 0xaf, 0xe4, 0xd3, 0x50, 0x2e, 0x09, 0x91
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
      0x1c,
      0x90,
      0x59,
      0x37,
      0xd8,
      0x52,
      0x93,
      0x7d,
      0xf5,
      0xfa,
      0x8f,
      0x31,
      0x8a,
      0x1f,
      0xbc,
      0x68
    ] => Some((
      2245,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7b, 0x33, 0xb2, 0x15, 0x64, 0x8b, 0x61, 0x4e, 0xb9, 0x75, 0xd2, 0x74, 0xb7, 0x12, 0x63, 0xb1, 0xb1, 0x2d,
            0x99, 0x20, 0x63, 0x6d, 0x0c, 0x2c, 0xd0, 0x48, 0x25, 0x9b, 0x54, 0x17, 0x48, 0xd4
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
      0xd6,
      0x29,
      0xbf,
      0xae,
      0xef,
      0x71,
      0x0d,
      0x14,
      0x8b,
      0xe2,
      0x22,
      0x53,
      0xd4,
      0xfa,
      0x1c,
      0x22
    ] => Some((
      2246,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x34, 0xd3, 0xb2, 0x3c, 0x0d, 0xb3, 0x5a, 0x6d, 0x7a, 0xc0, 0x78, 0xae, 0x68, 0xba, 0xd0, 0x0d, 0xed, 0x3d,
            0x95, 0xc0, 0x5f, 0xe1, 0x77, 0x0a, 0x0b, 0x9c, 0xb9, 0x4a, 0x5d, 0x2e, 0x53, 0x70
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
      0xdb,
      0xbf,
      0x27,
      0xc4,
      0x96,
      0x0c,
      0x03,
      0x4b,
      0x14,
      0x34,
      0x15,
      0xb5,
      0xc4,
      0x6b,
      0x00,
      0xa6
    ] => Some((
      2247,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x75, 0x63, 0xaf, 0x1d, 0x6d, 0xae, 0xec, 0x59, 0x6b, 0x2b, 0xc5, 0xd4, 0x0e, 0xef, 0x8e, 0x76, 0x29, 0xdd,
            0xd2, 0x2d, 0x41, 0x0c, 0x4e, 0xcc, 0xdf, 0x06, 0x7f, 0x8c, 0x0b, 0x2a, 0x35, 0xda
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
      0x59,
      0x6d,
      0x75,
      0x79,
      0x46,
      0x4b,
      0xd8,
      0x54,
      0xae,
      0x31,
      0x7d,
      0x18,
      0x40,
      0xa4,
      0x6b
    ] => Some((
      2248,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0f, 0x1c, 0xef, 0xce, 0x7a, 0xd4, 0xbc, 0x93, 0x90, 0x66, 0xca, 0xa7, 0xeb, 0x8a, 0xa1, 0xeb, 0x88, 0x32,
            0xe3, 0xfa, 0xf5, 0x94, 0x54, 0x04, 0x97, 0x90, 0x3f, 0x85, 0xbc, 0x0b, 0x62, 0xec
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
      0x1d,
      0x22,
      0x78,
      0xc5,
      0x14,
      0x96,
      0xe7,
      0xb4,
      0x3d,
      0xd0,
      0x11,
      0xad,
      0xbd,
      0xec,
      0xea,
      0x28
    ] => Some((
      2249,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb2, 0x9d, 0x99, 0x03, 0xc6, 0x49, 0xb1, 0x36, 0x45, 0xa2, 0x14, 0x68, 0xe2, 0xff, 0x57, 0xe0, 0x79, 0x59,
            0x84, 0x80, 0xc0, 0x2c, 0x30, 0x86, 0x7d, 0x52, 0x1a, 0xde, 0xec, 0x10, 0x45, 0xda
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
      0x30,
      0x37,
      0x63,
      0xda,
      0xb2,
      0xc0,
      0xa2,
      0x2b,
      0x90,
      0x89,
      0x2d,
      0x64,
      0xaa,
      0xf6,
      0x3e,
      0x2e
    ] => Some((
      2250,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x44, 0xd4, 0xd5, 0xd2, 0x3f, 0x7d, 0xd1, 0xf9, 0xaa, 0x3d, 0x3e, 0x47, 0x76, 0x75, 0x94, 0xdd, 0xf1, 0x0d,
            0xbc, 0x30, 0xd0, 0x5e, 0x9e, 0x03, 0x72, 0x8c, 0x73, 0xe7, 0x3d, 0x9f, 0xf5, 0xc5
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
      0x12,
      0x7e,
      0x02,
      0x48,
      0xec,
      0x4f,
      0x05,
      0xcf,
      0x71,
      0x0e,
      0x0e,
      0x1c,
      0xa1,
      0xb6,
      0x02
    ] => Some((
      2251,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x37, 0x6f, 0x9f, 0x64, 0x1c, 0x2a, 0x61, 0x94, 0xad, 0xbb, 0x9e, 0x75, 0x12, 0xac, 0x0f, 0x2b, 0xe8, 0x4b,
            0x9a, 0xef, 0xcf, 0x8e, 0x7c, 0xd4, 0x6e, 0x6f, 0xc2, 0x5d, 0x33, 0x4b, 0xcd, 0xa1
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
      0x62,
      0x76,
      0xae,
      0xf1,
      0x1d,
      0x36,
      0xa2,
      0x24,
      0x5d,
      0xbf,
      0x50,
      0x7d,
      0x9c,
      0xdc,
      0xd8,
      0xa6
    ] => Some((
      2252,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7f, 0x55, 0x57, 0xf9, 0xf4, 0x7a, 0x84, 0x0e, 0x9f, 0x8a, 0x54, 0x5d, 0x48, 0x73, 0xb6, 0x86, 0x19, 0x1a,
            0xe2, 0x6f, 0x02, 0x23, 0xb6, 0x9a, 0x76, 0xc3, 0x2a, 0x6a, 0x3e, 0xa2, 0xcf, 0xbc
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
      0xc5,
      0xc2,
      0x47,
      0xb0,
      0x65,
      0xfe,
      0x39,
      0x47,
      0xfe,
      0x0e,
      0x56,
      0x8e,
      0xa7,
      0xef,
      0xae,
      0xb1
    ] => Some((
      2253,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd0, 0xc3, 0x00, 0xb5, 0xad, 0xb6, 0xcb, 0x41, 0xdb, 0xa4, 0x7e, 0xa2, 0x97, 0xce, 0x28, 0x55, 0x38, 0x9f,
            0x47, 0x1c, 0x90, 0xaa, 0x75, 0x19, 0x37, 0xb8, 0xcb, 0xbe, 0xf0, 0xdc, 0xf5, 0xba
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
      0xc8,
      0x0f,
      0x86,
      0x0a,
      0x03,
      0xd1,
      0x35,
      0xcb,
      0x62,
      0x98,
      0x6b,
      0xbc,
      0xfa,
      0xaf,
      0x9e,
      0xf2
    ] => Some((
      2254,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x89, 0xed, 0x28, 0x94, 0x18, 0x5e, 0x8b, 0x0b, 0xee, 0x2e, 0x87, 0x54, 0x05, 0x5a, 0xc8, 0x79, 0xde, 0xb4,
            0xbf, 0x0f, 0x73, 0xed, 0x05, 0x1b, 0xd8, 0x77, 0x0b, 0x6c, 0x98, 0x0e, 0x9d, 0x84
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
      0x64,
      0x07,
      0x6c,
      0x0f,
      0xfd,
      0x15,
      0xf9,
      0x01,
      0x33,
      0x60,
      0x8a,
      0x35,
      0xba,
      0xa8,
      0xf8,
      0x6f
    ] => Some((
      2255,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1e, 0x4b, 0x4f, 0x1e, 0xa9, 0x42, 0xe2, 0x7a, 0x46, 0x4c, 0x7f, 0x52, 0xcd, 0x2f, 0x8c, 0xa6, 0x0d, 0x5f,
            0x99, 0xc1, 0x9c, 0xd8, 0xb3, 0x13, 0x45, 0xa3, 0x20, 0x2b, 0xb0, 0xe4, 0x97, 0xb9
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
      0x74,
      0xcd,
      0x0b,
      0xe9,
      0x12,
      0x4d,
      0x33,
      0xd9,
      0xfc,
      0x0a,
      0x39,
      0x0b,
      0x5b,
      0xb0,
      0xe0,
      0x1e
    ] => Some((
      2256,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x31, 0x73, 0xad, 0x10, 0x69, 0x5d, 0x85, 0x03, 0x41, 0x3c, 0x56, 0xb7, 0x1f, 0x22, 0x42, 0x97, 0x0a, 0xd0,
            0x15, 0x0e, 0xbe, 0x10, 0xe0, 0x33, 0x8c, 0x35, 0x1f, 0xb4, 0xad, 0x3c, 0x98, 0xb8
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
      0x62,
      0xf6,
      0x60,
      0x9c,
      0xff,
      0x6a,
      0x1d,
      0x71,
      0x36,
      0x5b,
      0x4f,
      0x7c,
      0x2e,
      0x35,
      0xa5,
      0xc6
    ] => Some((
      2257,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x57, 0xc9, 0xca, 0xe5, 0x24, 0xe6, 0x21, 0x94, 0x2c, 0xdc, 0x33, 0xb6, 0xa5, 0x58, 0x19, 0x0f, 0x41, 0xdd,
            0xd9, 0x72, 0xa7, 0x56, 0x63, 0x35, 0xd4, 0x74, 0xc4, 0xf9, 0xac, 0xeb, 0x41, 0x0e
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
      0x31,
      0xfc,
      0x6e,
      0x79,
      0xb0,
      0x54,
      0xad,
      0x3a,
      0x36,
      0x2f,
      0x50,
      0x43,
      0x40,
      0xea,
      0xe0
    ] => Some((
      2258,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x02, 0x92, 0x51, 0x74, 0x0a, 0xfd, 0xc8, 0x6c, 0x33, 0xa0, 0xe2, 0x6e, 0xe5, 0x15, 0xff, 0x9a, 0x59, 0x1b,
            0x8f, 0x02, 0xe0, 0xa8, 0x88, 0xdd, 0xdc, 0x20, 0xa4, 0x01, 0xc0, 0x40, 0x1b, 0x4b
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
      0x18,
      0xb3,
      0x7c,
      0x48,
      0x1d,
      0xf7,
      0x5b,
      0x6f,
      0xe6,
      0xd7,
      0xd1,
      0xa7,
      0x4f,
      0x36,
      0xab
    ] => Some((
      2259,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5c, 0x81, 0x95, 0x77, 0x1e, 0x0b, 0xa4, 0xeb, 0x79, 0xdc, 0x0c, 0x97, 0x62, 0x5b, 0xbf, 0xf2, 0x77, 0xc1,
            0x32, 0x15, 0x5a, 0xa7, 0x52, 0x16, 0xc8, 0x9e, 0x6a, 0x7a, 0xfe, 0xc8, 0x10, 0x85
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
      0x36,
      0x74,
      0xcd,
      0xb8,
      0x42,
      0x12,
      0x43,
      0x75,
      0x66,
      0x8c,
      0x16,
      0x25,
      0xee,
      0xbf,
      0x3e,
      0x4e
    ] => Some((
      2260,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1f, 0x99, 0xeb, 0xba, 0xe1, 0x55, 0x2a, 0x6c, 0xe2, 0xed, 0xcf, 0x0d, 0xbd, 0x66, 0xd3, 0x71, 0xa8, 0xd8,
            0x58, 0xf2, 0x5d, 0x85, 0x23, 0xd4, 0xa2, 0x8a, 0x77, 0xc3, 0x4f, 0x72, 0xdc, 0x8c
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
      0xef,
      0x9e,
      0x0f,
      0xf3,
      0xeb,
      0x7a,
      0x61,
      0xbe,
      0xe5,
      0xc5,
      0x9b,
      0x81,
      0x38,
      0xe8,
      0xa4,
      0x48
    ] => Some((
      2261,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x58, 0xa5, 0x80, 0x80, 0xff, 0x2d, 0xfb, 0x2f, 0x0a, 0x36, 0x4b, 0xe1, 0x37, 0x97, 0x28, 0xd2, 0x4e, 0x79,
            0xeb, 0x11, 0xb6, 0x54, 0x04, 0x5f, 0x60, 0x6f, 0x2a, 0xb1, 0xf0, 0xdc, 0x64, 0xa5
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
      0xdf,
      0xf3,
      0x79,
      0xce,
      0x6c,
      0x49,
      0x0d,
      0xb1,
      0xd6,
      0xe0,
      0x28,
      0x6a,
      0xe3,
      0x1e,
      0x8d,
      0x20
    ] => Some((
      2262,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x11, 0xb3, 0xf8, 0x6c, 0xbe, 0xe6, 0x56, 0x5c, 0x49, 0x24, 0x1b, 0x08, 0xde, 0x5f, 0x41, 0x5e, 0x90, 0x2c,
            0xff, 0x3d, 0x0a, 0x2e, 0x74, 0x3c, 0xf0, 0x6f, 0xa3, 0xa9, 0x4b, 0xb0, 0x23, 0x81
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
      0xfd,
      0x8d,
      0xd5,
      0x1b,
      0x43,
      0xf9,
      0x87,
      0x77,
      0xe3,
      0x51,
      0xaa,
      0x1c,
      0x8e,
      0xd4,
      0xe3,
      0x0e
    ] => Some((
      2263,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xeb, 0x76, 0x54, 0x82, 0x2a, 0x64, 0xc4, 0x24, 0x18, 0x09, 0xd0, 0xa7, 0xcc, 0xa9, 0x52, 0xde, 0xa6, 0xdc,
            0xad, 0x21, 0xbe, 0x06, 0xf3, 0x45, 0x3f, 0x15, 0x6c, 0x50, 0xed, 0x71, 0x66, 0x71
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
      0x03,
      0xf0,
      0xc0,
      0x86,
      0xfd,
      0x3f,
      0x48,
      0x89,
      0x6d,
      0xde,
      0xcb,
      0x6a,
      0xe1,
      0x6a,
      0x06,
      0x1d
    ] => Some((
      2264,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x02, 0x74, 0xbf, 0x2a, 0xf8, 0xfd, 0xe7, 0x32, 0x8b, 0xd6, 0xd2, 0x04, 0xb4, 0x8c, 0x4c, 0x89, 0xb9, 0x45,
            0x26, 0x56, 0xe4, 0xb8, 0x48, 0xaf, 0xc0, 0x42, 0x74, 0xf7, 0x36, 0x1d, 0x28, 0x1e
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
      0xed,
      0x6b,
      0x23,
      0x6a,
      0xf0,
      0x83,
      0xec,
      0xb0,
      0x39,
      0x35,
      0xc8,
      0xf4,
      0xbc,
      0x97,
      0xa0,
      0xed
    ] => Some((
      2265,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa8, 0x38, 0x2a, 0x23, 0x32, 0x36, 0x82, 0xb0, 0x12, 0x05, 0xd0, 0xea, 0xeb, 0xd5, 0xdf, 0x9e, 0x1e, 0x5c,
            0x98, 0xc6, 0xfa, 0xb9, 0x67, 0x63, 0x05, 0x76, 0xba, 0xc3, 0x5b, 0x2c, 0x1e, 0x3a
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
      0x56,
      0x9e,
      0x20,
      0x06,
      0xf7,
      0xe1,
      0xac,
      0xd8,
      0xce,
      0xe2,
      0xa3,
      0x60,
      0x2d,
      0xbd,
      0xbc,
      0x65
    ] => Some((
      2266,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc9, 0xa0, 0xe8, 0x11, 0x78, 0x86, 0x05, 0xcd, 0x61, 0x68, 0x59, 0x1a, 0xec, 0x38, 0x7d, 0x9d, 0xbf, 0x9f,
            0x0c, 0xe7, 0x86, 0x80, 0x09, 0x69, 0xb9, 0x6c, 0xdb, 0x33, 0x83, 0x75, 0x65, 0x86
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
      0xf2,
      0xd9,
      0xf4,
      0xc8,
      0x2e,
      0xf0,
      0x64,
      0x06,
      0xa4,
      0x16,
      0x7e,
      0x2a,
      0x99,
      0xe8,
      0x9f,
      0xe1
    ] => Some((
      2267,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2f, 0x08, 0x19, 0xbd, 0x31, 0xf6, 0xea, 0x01, 0x3d, 0xc8, 0xf2, 0x57, 0x25, 0x6d, 0x9b, 0xad, 0xdf, 0x1b,
            0x12, 0x88, 0xf8, 0x05, 0xbf, 0x2a, 0xe3, 0x72, 0x44, 0xa0, 0x4b, 0x94, 0x4a, 0x4e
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
      0x7e,
      0x5b,
      0xe6,
      0xc0,
      0xdc,
      0xc7,
      0x09,
      0x16,
      0x45,
      0x4a,
      0x64,
      0x79,
      0xf7,
      0xff,
      0x2b,
      0x1a
    ] => Some((
      2268,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x92, 0xc3, 0x10, 0x47, 0x5b, 0xf8, 0xc4, 0xe2, 0xb8, 0x8f, 0xae, 0x9a, 0xe5, 0x42, 0x6e, 0x41, 0xd2, 0xc8,
            0xaf, 0xa9, 0xdf, 0x20, 0xc3, 0x07, 0x7b, 0x84, 0xdb, 0xcd, 0x0c, 0xf9, 0x10, 0xc3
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
      0xf1,
      0xe3,
      0xc2,
      0xea,
      0x89,
      0xaf,
      0x69,
      0x4f,
      0x82,
      0x02,
      0x19,
      0xe6,
      0x52,
      0x8f,
      0xcc,
      0x78
    ] => Some((
      2269,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4b, 0x5f, 0xe1, 0xfe, 0xdf, 0x70, 0x43, 0x49, 0x18, 0x87, 0xb8, 0xd8, 0x4d, 0x90, 0xcc, 0x94, 0x8c, 0x84,
            0xcf, 0x99, 0x98, 0xbf, 0xc5, 0xe4, 0x27, 0x4a, 0x96, 0x83, 0x2c, 0x30, 0xba, 0x16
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
      0x58,
      0xeb,
      0x47,
      0xd5,
      0xd8,
      0xb5,
      0x02,
      0x8d,
      0x11,
      0xcb,
      0x22,
      0x85,
      0x06,
      0x67,
      0x08
    ] => Some((
      2270,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb6, 0x87, 0x74, 0xc4, 0x40, 0x11, 0xeb, 0x2a, 0xd9, 0x03, 0x4b, 0xe8, 0x69, 0x87, 0x11, 0xcb, 0xbc, 0xc1,
            0xfe, 0xdf, 0x54, 0xc6, 0x84, 0x87, 0x23, 0xae, 0x2d, 0x92, 0x07, 0x11, 0xab, 0xd5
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
      0x1d,
      0xab,
      0xea,
      0x45,
      0x74,
      0x0e,
      0xd2,
      0x60,
      0x1f,
      0xe9,
      0x4b,
      0x61,
      0x84,
      0x63,
      0xd3,
      0x2e
    ] => Some((
      2271,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4e, 0xa5, 0x23, 0x8f, 0xc3, 0x94, 0xfb, 0x0f, 0xff, 0xfa, 0xdd, 0x41, 0x17, 0x31, 0xcf, 0xa6, 0xff, 0x86,
            0x2e, 0xf4, 0x28, 0x09, 0xe6, 0xe5, 0xdc, 0x72, 0x24, 0x3d, 0x44, 0xd3, 0x5c, 0x64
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
    2240 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentBase::initialize_from_component_data_378485d517(
        receiver as *mut crate::native::component::gui::AtkComponentBase,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2241 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentBase::is_owner_node_ancestor_of_0fd640e19d(
        receiver as *mut crate::native::component::gui::AtkComponentBase,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkResNode
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2242 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentBase::play_sound_effect_06a637d6ff(
        receiver as *mut crate::native::component::gui::AtkComponentBase,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2243 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentBase::set_atk_res_node_by_id_8478d9cd08(
        receiver as *mut crate::native::component::gui::AtkComponentBase,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2244 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentBase::set_enabled_state_cbe2654fe6(
        receiver as *mut crate::native::component::gui::AtkComponentBase,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2245 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentBase::setup_1c905937d8(
        receiver as *mut crate::native::component::gui::AtkComponentBase,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2246 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentBase::update_d629bfaeef(
        receiver as *mut crate::native::component::gui::AtkComponentBase,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2247 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentButton::ctor_dbbf27c496(
        receiver as *mut crate::native::component::gui::AtkComponentButton,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2248 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentButton::set_checked_b3596d7579(
        receiver as *mut crate::native::component::gui::AtkComponentButton,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2249 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentDragDrop::begin_drag_drop_1d2278c514(
        receiver as *mut crate::native::component::gui::AtkComponentDragDrop,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::atk_event_data_members::AtkMouseData
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2250 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentDragDrop::ctor_303763dab2(
        receiver as *mut crate::native::component::gui::AtkComponentDragDrop,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2251 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentDragDrop::detach_tooltip_80127e0248(
        receiver as *mut crate::native::component::gui::AtkComponentDragDrop,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2252 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentDragDrop::dispatch_cancel_event_6276aef11d(
        receiver as *mut crate::native::component::gui::AtkComponentDragDrop,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::atk_event_data_members::AtkMouseData
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2253 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentDragDrop::get_icon_id_c5c247b065(
        receiver as *mut crate::native::component::gui::AtkComponentDragDrop,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    2254 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentDragDrop::load_icon_c80f860a03(
        receiver as *mut crate::native::component::gui::AtkComponentDragDrop,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2255 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentDragDrop::set_icon_disable_state_64076c0ffd(
        receiver as *mut crate::native::component::gui::AtkComponentDragDrop,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2256 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentDragDrop::set_icon_enabled_74cd0be912(
        receiver as *mut crate::native::component::gui::AtkComponentDragDrop,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2257 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentDragDrop::set_quantity_62f6609cff(
        receiver as *mut crate::native::component::gui::AtkComponentDragDrop,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2258 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentDropDownList::deselect_item_0831fc6e79(
        receiver as *mut crate::native::component::gui::AtkComponentDropDownList,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2259 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentDropDownList::get_selected_item_index_ae18b37c48(
        receiver as *mut crate::native::component::gui::AtkComponentDropDownList,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    2260 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentDropDownList::select_item_3674cdb842(
        receiver as *mut crate::native::component::gui::AtkComponentDropDownList,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2261 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentGaugeBar::ctor_ef9e0ff3eb(
        receiver as *mut crate::native::component::gui::AtkComponentGaugeBar,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2262 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentGaugeBar::set_gauge_range_dff379ce6c(
        receiver as *mut crate::native::component::gui::AtkComponentGaugeBar,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2263 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentGaugeBar::set_gauge_value_fd8dd51b43(
        receiver as *mut crate::native::component::gui::AtkComponentGaugeBar,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32,
        (check_bool(args, 2)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2264 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentGuildLeveCard::ctor_03f0c086fd(
        receiver as *mut crate::native::component::gui::AtkComponentGuildLeveCard,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2265 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentHoldButton::ctor_ed6b236af0(
        receiver as *mut crate::native::component::gui::AtkComponentHoldButton,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2266 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::atk_component_hold_button_members::ProgressState::start_progress_569e2006f7(
        receiver as *mut crate::native::component::gui::atk_component_hold_button_members::ProgressState,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32),
        f32::from_bits((check(args, 1, 9, 32)?) as u32),
        f32::from_bits((check(args, 2, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2267 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentIcon::ctor_f2d9f4c82e(
        receiver as *mut crate::native::component::gui::AtkComponentIcon,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2268 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentIcon::get_frame_label_id_7e5be6c0dc(
        receiver as *mut crate::native::component::gui::AtkComponentIcon,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    2269 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentIcon::is_icon_loaded_f1e3c2ea89(
        receiver as *mut crate::native::component::gui::AtkComponentIcon,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2270 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentIcon::load_icon_1e58eb47d5(
        receiver as *mut crate::native::component::gui::AtkComponentIcon,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2271 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentIcon::load_localized_icon_1dabea4574(
        receiver as *mut crate::native::component::gui::AtkComponentIcon,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::atk_component_icon_members::LocalizedIconInfo
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
