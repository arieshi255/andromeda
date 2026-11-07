use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xff,
      0x3a,
      0xf8,
      0xd4,
      0xff,
      0x83,
      0x4d,
      0xaf,
      0xbe,
      0xa9,
      0xbc,
      0x2c,
      0x6a,
      0x42,
      0xd9,
      0xf2
    ] => Some((
      2272,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x03, 0x95, 0x58, 0xfc, 0x51, 0xe2, 0x93, 0x3f, 0xe1, 0x82, 0xd0, 0xf8, 0x6b, 0xa5, 0x7a, 0x97, 0x8b, 0x89,
            0xa4, 0x1c, 0x75, 0x3c, 0x69, 0xf4, 0x8e, 0x17, 0x97, 0x21, 0xfb, 0x9d, 0xe5, 0xf3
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
      0x22,
      0x61,
      0x02,
      0x64,
      0x9c,
      0xf9,
      0x5b,
      0xad,
      0xcd,
      0xe7,
      0x4a,
      0x39,
      0x71,
      0x5f,
      0x32,
      0x1c
    ] => Some((
      2273,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa4, 0x0e, 0x98, 0x37, 0x16, 0x1a, 0x72, 0x85, 0x01, 0xe4, 0x7c, 0xc5, 0x53, 0x60, 0xc6, 0x64, 0x29, 0xef,
            0xd9, 0xad, 0x3e, 0x1d, 0x12, 0x37, 0x21, 0x99, 0x57, 0x22, 0xc3, 0x63, 0xc6, 0x86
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
      0xf6,
      0xfe,
      0x37,
      0x55,
      0x9b,
      0x41,
      0xa5,
      0x99,
      0xfa,
      0xde,
      0xf1,
      0x83,
      0x4f,
      0x56,
      0xd2,
      0x01
    ] => Some((
      2274,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x00, 0xad, 0xb8, 0xd8, 0xb5, 0x07, 0x10, 0xf2, 0x73, 0x92, 0x77, 0x82, 0x21, 0xfe, 0xec, 0xba, 0x53, 0x03,
            0x07, 0xd2, 0xa8, 0x59, 0xf8, 0x81, 0xfe, 0xb8, 0xf6, 0xce, 0xc8, 0xf3, 0x5f, 0x65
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
      0xf6,
      0x6f,
      0xa0,
      0x8f,
      0x50,
      0xe9,
      0x9f,
      0xd4,
      0xa5,
      0x2f,
      0x5b,
      0xed,
      0xc3,
      0x5d,
      0x6e,
      0x9b
    ] => Some((
      2275,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb0, 0xa9, 0x3b, 0xc8, 0x89, 0x99, 0x33, 0x78, 0x40, 0x82, 0x36, 0x19, 0xc4, 0x50, 0x6c, 0x82, 0xc0, 0x0a,
            0x56, 0xa2, 0x61, 0xc3, 0x0d, 0x40, 0xff, 0x32, 0xf3, 0xc4, 0x85, 0x2d, 0x70, 0xb8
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
      0x96,
      0x26,
      0x1a,
      0xbe,
      0x54,
      0xa9,
      0x75,
      0xe0,
      0x49,
      0x77,
      0xd4,
      0xdf,
      0x2c,
      0x4b,
      0x29
    ] => Some((
      2276,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd3, 0x76, 0x8d, 0xe4, 0xc2, 0x71, 0xc8, 0x65, 0x78, 0x85, 0x9b, 0x9f, 0xa1, 0x9e, 0xca, 0xea, 0xde, 0xf6,
            0x4e, 0x7b, 0x17, 0xae, 0x71, 0x97, 0xbe, 0x3f, 0x92, 0x87, 0x0f, 0x7f, 0x1c, 0x1e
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
      0x00,
      0x92,
      0xcf,
      0xb8,
      0x68,
      0x80,
      0xa3,
      0x14,
      0x89,
      0xb0,
      0x2d,
      0x6f,
      0x65,
      0xcb,
      0xe3
    ] => Some((
      2277,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2b, 0x7a, 0xf6, 0x4d, 0xd0, 0x43, 0x1e, 0x64, 0xf1, 0x35, 0xd9, 0xcc, 0x8e, 0x4d, 0xc3, 0x88, 0x03, 0x5c,
            0xdd, 0x1d, 0xa8, 0xff, 0x7c, 0x46, 0x65, 0x98, 0x1e, 0x37, 0x5b, 0x54, 0x89, 0xce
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
      0x22,
      0x32,
      0x55,
      0x37,
      0xee,
      0x2f,
      0xa8,
      0x12,
      0x3f,
      0x46,
      0x9a,
      0x3f,
      0x69,
      0x42,
      0x55,
      0x3a
    ] => Some((
      2278,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbf, 0x79, 0x89, 0x09, 0xfe, 0x06, 0x5d, 0xd1, 0x66, 0x02, 0xc7, 0x59, 0x55, 0x7f, 0xcb, 0xaa, 0xbd, 0x06,
            0x78, 0xea, 0x61, 0x72, 0xcb, 0x7c, 0xf1, 0xbf, 0xfe, 0xb0, 0xeb, 0xa9, 0x85, 0xd5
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
      0xd8,
      0x93,
      0x8f,
      0x29,
      0xee,
      0x54,
      0x1e,
      0x34,
      0xf7,
      0x62,
      0xe0,
      0x0a,
      0xc5,
      0x4b,
      0x83,
      0xe9
    ] => Some((
      2279,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc8, 0x09, 0xb3, 0x5a, 0x9b, 0xb3, 0xf9, 0x50, 0xf8, 0x70, 0xcb, 0x06, 0xf6, 0x7d, 0xb0, 0x54, 0x03, 0xa8,
            0x02, 0xf8, 0x2d, 0x7d, 0x75, 0xbc, 0xbd, 0x0d, 0x2d, 0x99, 0xbe, 0xe8, 0xa9, 0x55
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
      0xa2,
      0x50,
      0x33,
      0xc5,
      0x11,
      0x89,
      0x0d,
      0x3d,
      0x63,
      0x22,
      0xb8,
      0x32,
      0x6c,
      0xec,
      0x45,
      0x40
    ] => Some((
      2280,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x89, 0xea, 0x53, 0x01, 0x4d, 0x02, 0x4e, 0xb3, 0xe6, 0x70, 0x03, 0x83, 0xd9, 0x13, 0xa7, 0x59, 0x30, 0x75,
            0x9c, 0xea, 0x3e, 0x02, 0x17, 0x81, 0x30, 0x5d, 0x1d, 0x4e, 0xd9, 0x2e, 0xef, 0xf6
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
      0x75,
      0x38,
      0xba,
      0x25,
      0x2a,
      0xb3,
      0xed,
      0xfd,
      0x10,
      0x4c,
      0xb5,
      0x8f,
      0x33,
      0x52,
      0xf0,
      0x9e
    ] => Some((
      2281,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdf, 0xdc, 0x0f, 0xa2, 0x5f, 0xf8, 0xb6, 0xb7, 0x32, 0x21, 0x2d, 0xeb, 0x8e, 0xb5, 0xbc, 0x94, 0x01, 0x1a,
            0xf6, 0x05, 0xa4, 0xcc, 0x04, 0x6c, 0x2a, 0x77, 0xba, 0x0f, 0x53, 0x73, 0x53, 0x6e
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
      0x6a,
      0x62,
      0x9d,
      0x08,
      0x6c,
      0x16,
      0x2e,
      0x76,
      0x4f,
      0x97,
      0xb9,
      0xfd,
      0x64,
      0xa2,
      0x90,
      0x4a
    ] => Some((
      2282,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc9, 0x4c, 0x95, 0x1a, 0xa7, 0xcf, 0x3f, 0xbc, 0x37, 0x93, 0xfb, 0xa3, 0xf4, 0x39, 0xcc, 0xf0, 0x56, 0xc7,
            0xae, 0xde, 0x82, 0xd6, 0xfe, 0xde, 0x42, 0x76, 0x11, 0x11, 0x6a, 0x41, 0xc8, 0x62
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
      0xff,
      0x07,
      0x27,
      0x32,
      0x89,
      0x53,
      0x9b,
      0x98,
      0xb8,
      0x2c,
      0xd4,
      0x20,
      0x4d,
      0x3f,
      0x1c,
      0x18
    ] => Some((
      2283,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4b, 0xfc, 0xde, 0x4d, 0x8e, 0x4c, 0x04, 0xda, 0x54, 0x6e, 0x43, 0x6e, 0xa1, 0x34, 0xb4, 0xbc, 0xb8, 0x38,
            0x92, 0xe9, 0xdd, 0xac, 0x6a, 0x6e, 0xa4, 0xe6, 0x5d, 0x7f, 0x08, 0xa8, 0x7d, 0x39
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
      0x03,
      0x8c,
      0x1f,
      0x6f,
      0xef,
      0x09,
      0xbd,
      0x0f,
      0xf4,
      0xcd,
      0x03,
      0x97,
      0xf4,
      0xea,
      0xf6
    ] => Some((
      2284,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x92, 0xb3, 0x7d, 0x61, 0xbc, 0x19, 0x49, 0xf2, 0x2e, 0x44, 0xff, 0x1d, 0x38, 0x65, 0xa9, 0x44, 0x4c, 0x85,
            0xcd, 0x96, 0xe1, 0xc8, 0xeb, 0x46, 0x75, 0xb2, 0x49, 0x57, 0x0d, 0x88, 0x26, 0x36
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
      0x83,
      0x13,
      0xfd,
      0x95,
      0xd8,
      0x5f,
      0x30,
      0xa3,
      0x4b,
      0x7d,
      0x8c,
      0x76,
      0x36,
      0x4a,
      0x19,
      0x42
    ] => Some((
      2285,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3a, 0x8f, 0x05, 0x8c, 0x68, 0x4e, 0x18, 0x40, 0x8d, 0xac, 0xb0, 0x9d, 0x73, 0x58, 0xc2, 0x46, 0x34, 0x6b,
            0xbe, 0xfe, 0x72, 0xf2, 0xb2, 0x86, 0x76, 0x97, 0x24, 0xf3, 0xe3, 0xd3, 0xf4, 0xfe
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
      0xf2,
      0x27,
      0x9f,
      0xe5,
      0x8c,
      0xb4,
      0x41,
      0x37,
      0x2f,
      0xe9,
      0x93,
      0x42,
      0x15,
      0xc4,
      0xd4,
      0x1e
    ] => Some((
      2286,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb5, 0x34, 0x81, 0xe5, 0x0b, 0x20, 0x1d, 0x25, 0x9d, 0x8d, 0x25, 0x23, 0x6f, 0x08, 0xf4, 0x90, 0x0b, 0x09,
            0xe6, 0xfd, 0x19, 0x92, 0xd0, 0x88, 0x9d, 0x7d, 0xce, 0xa2, 0xb5, 0xf0, 0x9b, 0x4a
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
      0x95,
      0xe6,
      0x4c,
      0xbb,
      0x73,
      0xc2,
      0x17,
      0xba,
      0x07,
      0x4d,
      0x3c,
      0xb6,
      0xad,
      0x08,
      0xf3,
      0x3a
    ] => Some((
      2287,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x27, 0x89, 0xd5, 0x55, 0xd9, 0x7a, 0xd7, 0x92, 0xf5, 0xcd, 0xb5, 0x34, 0xd9, 0x88, 0xf4, 0x2a, 0x02, 0x91,
            0x28, 0x85, 0x5e, 0x48, 0x64, 0x85, 0xfd, 0xb9, 0x0a, 0x49, 0xe2, 0xe4, 0xb4, 0x5c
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
      0xc8,
      0x2a,
      0xc9,
      0xee,
      0xeb,
      0xf1,
      0xce,
      0xea,
      0x37,
      0x65,
      0x38,
      0xad,
      0x91,
      0x46,
      0x4f,
      0x2a
    ] => Some((
      2288,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x40, 0xca, 0x8e, 0xb9, 0xbd, 0xa7, 0x8b, 0x62, 0x9f, 0x1a, 0x23, 0x97, 0xa2, 0x86, 0xc1, 0xe9, 0xce, 0x1e,
            0xa9, 0x6f, 0x90, 0x3f, 0xca, 0xe4, 0xce, 0xe0, 0xb2, 0x93, 0x50, 0xdf, 0xe9, 0xa4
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
      0x42,
      0xd0,
      0xe0,
      0xe9,
      0xf5,
      0x7d,
      0xc9,
      0x31,
      0xc6,
      0x39,
      0xc0,
      0xa9,
      0xa0,
      0x0b,
      0xd3,
      0xff
    ] => Some((
      2289,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x63, 0x2d, 0x72, 0xfc, 0x2e, 0xea, 0x64, 0xc2, 0x02, 0x57, 0x63, 0x6e, 0x0d, 0xa3, 0xb0, 0xf7, 0xc1, 0xae,
            0xe5, 0x4f, 0xe2, 0x83, 0x00, 0x63, 0x24, 0x01, 0x7a, 0xf5, 0x43, 0x45, 0x1d, 0xa5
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
      0xcb,
      0x65,
      0xfc,
      0x0d,
      0x28,
      0xf6,
      0x51,
      0xa7,
      0xbc,
      0x63,
      0xaa,
      0x91,
      0x1f,
      0x54,
      0x9b,
      0xa1
    ] => Some((
      2290,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2c, 0x9d, 0x08, 0x48, 0x8c, 0x8c, 0x9d, 0x9a, 0x48, 0x65, 0xe0, 0xae, 0xd4, 0x8b, 0x6a, 0x07, 0x90, 0x4a,
            0x90, 0x5a, 0xcc, 0x3d, 0xbc, 0x44, 0x03, 0x66, 0xf9, 0x39, 0x26, 0x14, 0x98, 0x9c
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
      0x9b,
      0x50,
      0x01,
      0x20,
      0xbf,
      0x72,
      0x9f,
      0x75,
      0x51,
      0xa4,
      0x17,
      0x02,
      0x4a,
      0x76,
      0xbd,
      0xf8
    ] => Some((
      2291,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe6, 0x56, 0x28, 0x21, 0x90, 0xd4, 0x0c, 0x6e, 0x5b, 0x52, 0x85, 0x01, 0xff, 0x3c, 0x2c, 0xa9, 0x90, 0x56,
            0x6c, 0x47, 0x0a, 0xd0, 0x91, 0x66, 0x0e, 0x07, 0xf4, 0x69, 0x67, 0xee, 0x70, 0x65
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
      0x8a,
      0x17,
      0xa4,
      0x74,
      0x52,
      0x84,
      0xfb,
      0x22,
      0xdf,
      0x8f,
      0x1b,
      0xe2,
      0x07,
      0x34,
      0xe9,
      0xce
    ] => Some((
      2292,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd7, 0x16, 0xe8, 0xd9, 0x56, 0xf3, 0x8b, 0x7c, 0x11, 0x1d, 0xeb, 0x74, 0xa6, 0x57, 0x69, 0x50, 0x16, 0xd1,
            0xf4, 0x6c, 0xd9, 0x70, 0xc6, 0x9b, 0x5f, 0xb9, 0x7a, 0xe0, 0x10, 0x6a, 0x14, 0xe0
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
      0x0e,
      0x3b,
      0x9e,
      0x30,
      0xe3,
      0x1a,
      0x69,
      0xd1,
      0x91,
      0x6f,
      0xd0,
      0x69,
      0x6e,
      0x11,
      0xf6,
      0x5d
    ] => Some((
      2293,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7a, 0x7e, 0xb4, 0x04, 0x1a, 0x91, 0xad, 0xab, 0x7c, 0xd1, 0x1e, 0x8d, 0x8b, 0x8a, 0xe9, 0x6c, 0x4e, 0x18,
            0xea, 0x16, 0x3c, 0xd3, 0x2b, 0x59, 0x85, 0xff, 0xf0, 0x4a, 0x4a, 0xf0, 0xa0, 0x48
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
      0xe6,
      0x06,
      0xc1,
      0x8d,
      0x24,
      0x37,
      0x34,
      0x80,
      0xc2,
      0x47,
      0x7f,
      0x6e,
      0x7a,
      0xa2,
      0xdf,
      0x96
    ] => Some((
      2294,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb5, 0xbf, 0x13, 0xda, 0x6e, 0x71, 0x5a, 0x3a, 0xb8, 0xd1, 0x7d, 0xf8, 0xc9, 0x52, 0xb3, 0x62, 0x9a, 0x5d,
            0x2d, 0xd6, 0x85, 0x43, 0x84, 0xa5, 0x28, 0x80, 0x34, 0x36, 0x87, 0xa2, 0x56, 0xa2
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
      0xc9,
      0x35,
      0x65,
      0x51,
      0x2b,
      0x55,
      0x07,
      0xf9,
      0xc6,
      0xba,
      0x3e,
      0xcf,
      0xd6,
      0x31,
      0xb2,
      0x5c
    ] => Some((
      2295,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x55, 0xdd, 0xf2, 0x79, 0xb9, 0x0b, 0xf3, 0x41, 0x08, 0x33, 0xb8, 0xed, 0x63, 0x20, 0x11, 0xae, 0x6b, 0xcf,
            0x96, 0xc8, 0x23, 0x73, 0x11, 0x8c, 0xe7, 0xbb, 0xc7, 0xe5, 0x6b, 0x95, 0x78, 0x96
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
      0x22,
      0x0b,
      0x4c,
      0xb8,
      0x02,
      0x98,
      0xc2,
      0x32,
      0x0e,
      0xb7,
      0x4f,
      0xb5,
      0xf5,
      0x51,
      0x9d,
      0x49
    ] => Some((
      2296,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2b, 0xc6, 0x43, 0x87, 0x88, 0x95, 0x00, 0x10, 0x43, 0xa4, 0x37, 0x13, 0x33, 0x1e, 0xf6, 0xae, 0xd3, 0xc2,
            0xa6, 0x20, 0x3e, 0xe6, 0xa7, 0x28, 0x5f, 0x52, 0xbc, 0x21, 0xe1, 0xce, 0xab, 0x80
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
      0x38,
      0x60,
      0x0d,
      0xa9,
      0xb1,
      0x6a,
      0x77,
      0xa7,
      0x3b,
      0x5c,
      0xb5,
      0x5c,
      0x11,
      0x1e,
      0x5e,
      0x2b
    ] => Some((
      2297,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x84, 0xf8, 0x4a, 0xe0, 0xb1, 0x58, 0x68, 0x40, 0x32, 0xdd, 0xb1, 0x84, 0x39, 0xbc, 0x2a, 0xa0, 0xcb, 0x49,
            0x46, 0x82, 0x05, 0xd1, 0xee, 0x43, 0x7c, 0x17, 0xa6, 0x68, 0xe7, 0x68, 0x94, 0x8e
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
      0x46,
      0xf5,
      0xa5,
      0xae,
      0x12,
      0x89,
      0xfa,
      0xec,
      0x1f,
      0x19,
      0x7b,
      0xde,
      0x79,
      0xb1,
      0x7a,
      0x8b
    ] => Some((
      2298,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfc, 0xee, 0xce, 0x1f, 0x91, 0xe9, 0xd5, 0x64, 0xc3, 0x36, 0x97, 0x41, 0x0c, 0xfb, 0x69, 0x6d, 0xfa, 0x71,
            0xbf, 0x58, 0x6e, 0x3c, 0x2b, 0x95, 0x9e, 0xcb, 0x91, 0x93, 0x02, 0x4a, 0x20, 0x65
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
      0x84,
      0x9a,
      0x4d,
      0x75,
      0x66,
      0xdb,
      0x8b,
      0x2a,
      0x5f,
      0xc3,
      0xf9,
      0xa0,
      0xea,
      0x05,
      0xd3,
      0xaa
    ] => Some((
      2299,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x87, 0x30, 0xbe, 0x8c, 0xe0, 0xa3, 0xb2, 0x5b, 0x65, 0x8e, 0x03, 0x3d, 0xc9, 0x60, 0xd7, 0x13, 0x7a, 0x18,
            0xf6, 0x9b, 0x8d, 0x41, 0x93, 0x3e, 0x30, 0x32, 0x9e, 0x38, 0x43, 0x9c, 0x8b, 0x37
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
      0xae,
      0x1b,
      0xed,
      0x0c,
      0x6c,
      0x04,
      0x75,
      0xcd,
      0xd8,
      0x7d,
      0x66,
      0xf1,
      0x70,
      0x12,
      0xe2,
      0x9c
    ] => Some((
      2300,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xab, 0x9c, 0x4b, 0xa1, 0x90, 0xc9, 0xb4, 0x7f, 0x80, 0xa2, 0xe6, 0x4c, 0x1f, 0x1c, 0x84, 0x81, 0xf4, 0x8a,
            0x26, 0x82, 0xd3, 0x19, 0xb4, 0x4d, 0xac, 0xac, 0xdb, 0x0b, 0x98, 0xa2, 0xe4, 0x36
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
      0xc5,
      0xd6,
      0xa9,
      0x35,
      0xa1,
      0x95,
      0xe7,
      0xb7,
      0x41,
      0xbd,
      0x3b,
      0xc0,
      0xc8,
      0xb0,
      0x03,
      0xc5
    ] => Some((
      2301,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x64, 0x6b, 0xaa, 0x51, 0x6f, 0x46, 0xac, 0xe4, 0x8c, 0x36, 0xf2, 0xf0, 0xe4, 0x50, 0x4f, 0x42, 0x48, 0x2a,
            0x24, 0x5d, 0x9e, 0x2c, 0xe9, 0xc1, 0x1e, 0x41, 0x82, 0x67, 0x69, 0x87, 0x4b, 0x4c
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
      0x4a,
      0x1d,
      0x34,
      0x31,
      0x52,
      0xff,
      0xc6,
      0x18,
      0x57,
      0xab,
      0x13,
      0x31,
      0xf1,
      0x71,
      0xdc,
      0x75
    ] => Some((
      2302,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc5, 0xc3, 0x4c, 0x75, 0x50, 0x2e, 0x74, 0x2b, 0x97, 0xda, 0x22, 0xe2, 0xe6, 0xee, 0x30, 0x85, 0x6e, 0xb7,
            0xe6, 0xb9, 0x20, 0xad, 0x97, 0xf8, 0x07, 0x82, 0xb3, 0xee, 0x91, 0x16, 0x9a, 0xc9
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
      0xb5,
      0x2e,
      0x8f,
      0x96,
      0x1f,
      0xc0,
      0x2a,
      0xb6,
      0xed,
      0xbd,
      0x58,
      0xfc,
      0xdc,
      0x9e,
      0xe0,
      0x1f
    ] => Some((
      2303,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0f, 0x9c, 0x22, 0x97, 0xf9, 0x31, 0x4a, 0x23, 0xf4, 0x5f, 0x52, 0x01, 0x74, 0x8d, 0x50, 0x89, 0x30, 0x6a,
            0xaa, 0xbc, 0xd6, 0xc3, 0xc2, 0x2a, 0x7d, 0x95, 0x87, 0x35, 0x1b, 0x2b, 0x96, 0x2b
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
    2272 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentIcon::set_combo_border_ff3af8d4ff(
        receiver as *mut crate::native::component::gui::AtkComponentIcon,
        context,
        (check_bool(args, 0)?) as u8,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2273 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentIcon::set_combo_level_226102649c(
        receiver as *mut crate::native::component::gui::AtkComponentIcon,
        context,
        (check_bool(args, 0)?) as u8,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2274 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentIcon::set_cooldown_progress_f6fe37559b(
        receiver as *mut crate::native::component::gui::AtkComponentIcon,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2275 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentIcon::set_frame_label_id_f66fa08f50(
        receiver as *mut crate::native::component::gui::AtkComponentIcon,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2276 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentIcon::set_has_first_dye_channel_a796261abe(
        receiver as *mut crate::native::component::gui::AtkComponentIcon,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2277 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentIcon::set_has_second_dye_channel_9a0092cfb8(
        receiver as *mut crate::native::component::gui::AtkComponentIcon,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2278 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentIcon::set_icon_image_disable_state_22325537ee(
        receiver as *mut crate::native::component::gui::AtkComponentIcon,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2279 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentIcon::set_is_command_panel_shortcut_d8938f29ee(
        receiver as *mut crate::native::component::gui::AtkComponentIcon,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2280 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentIcon::set_is_dye_locked_a25033c511(
        receiver as *mut crate::native::component::gui::AtkComponentIcon,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2281 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentIcon::set_is_glamoured_7538ba252a(
        receiver as *mut crate::native::component::gui::AtkComponentIcon,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2282 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentIcon::set_is_macro_6a629d086c(
        receiver as *mut crate::native::component::gui::AtkComponentIcon,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2283 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentIcon::set_is_recipe_ff07273289(
        receiver as *mut crate::native::component::gui::AtkComponentIcon,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2284 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentIcon::set_outer_res_node_98038c1f6f(
        receiver as *mut crate::native::component::gui::AtkComponentIcon,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkResNode
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2285 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentIcon::set_timeline_state_8313fd95d8(
        receiver as *mut crate::native::component::gui::AtkComponentIcon,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2286 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentIcon::set_unk14_f2279fe58c(
        receiver as *mut crate::native::component::gui::AtkComponentIcon,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2287 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentIcon::unload_icon_95e64cbb73(
        receiver as *mut crate::native::component::gui::AtkComponentIcon,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2288 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentIcon::update_indicator_c82ac9eeeb(
        receiver as *mut crate::native::component::gui::AtkComponentIcon,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2289 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentIconText::ctor_42d0e0e9f5(
        receiver as *mut crate::native::component::gui::AtkComponentIconText,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2290 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentJournalCanvas::ctor_cb65fc0d28(
        receiver as *mut crate::native::component::gui::AtkComponentJournalCanvas,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2291 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::cancel_drag_drop_9b500120bf(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2292 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::center_scroll_on_item_8a17a47452(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check(args, 0, 4, 16)?) as i16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2293 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::ctor_0e3b9e30e3(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2294 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::deselect_item_e606c18d24(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2295 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::get_item_count_c93565512b(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    2296 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::get_item_disabled_state_220b4cb802(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2297 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::get_item_highlighted_state_38600da9b1(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2298 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::get_item_renderer_46f5a5ae12(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2299 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::get_selected_item_atk_res_node_849a4d7566(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2300 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::handle_button_press_ae1bed0c6c(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkEvent,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::atk_event_data_members::AtkInputData,
        (check(args, 2, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2301 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::handle_focus_start_c5d6a935a1(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkEvent,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::atk_event_data_members::AtkFocusData
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2302 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::handle_focus_stop_4a1d343152(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkEvent,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::atk_event_data_members::AtkFocusData
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2303 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::handle_input_b52e8f961f(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::atk_event_data_members::AtkInputData,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 11, 8)?) as *mut crate::native::component::gui::AtkEvent,
        (check(args, 3, 11, 8)?) as *mut crate::native::component::gui::AtkComponentListItemRenderer
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
