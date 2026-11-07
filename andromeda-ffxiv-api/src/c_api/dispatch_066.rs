use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xfb,
      0x50,
      0xd2,
      0x8c,
      0xd6,
      0xf0,
      0xfd,
      0x9b,
      0xe6,
      0x22,
      0xda,
      0x45,
      0x08,
      0x0c,
      0x3c,
      0x8c
    ] => Some((
      2112,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1e, 0xab, 0xf4, 0x79, 0xc9, 0x34, 0xae, 0x60, 0x04, 0xb9, 0x10, 0xff, 0x21, 0x89, 0x13, 0xf1, 0x8e, 0x07,
            0x26, 0xf9, 0x19, 0xca, 0x90, 0x04, 0xac, 0x2f, 0x57, 0x20, 0xd3, 0x10, 0x2c, 0x2e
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
      0xe4,
      0x0a,
      0x97,
      0x3c,
      0x14,
      0x0b,
      0xa1,
      0x0a,
      0xd0,
      0x32,
      0xb4,
      0xc6,
      0xef,
      0xdc,
      0x80,
      0xce
    ] => Some((
      2113,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x25, 0xa7, 0x09, 0xa9, 0x18, 0x39, 0xc2, 0xd2, 0x8e, 0xd7, 0x01, 0x80, 0xbe, 0x70, 0x28, 0xff, 0xfd, 0x54,
            0xfb, 0xaf, 0xfb, 0x3a, 0x50, 0xac, 0x6d, 0x39, 0x7d, 0x51, 0x2a, 0x85, 0x9a, 0x66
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
      0xcd,
      0x84,
      0x2a,
      0xb9,
      0x4b,
      0x9f,
      0xf1,
      0x39,
      0xa6,
      0x2a,
      0xd2,
      0x56,
      0x76,
      0xa6,
      0x5c,
      0x0c
    ] => Some((
      2114,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x83, 0xec, 0x51, 0x2f, 0xff, 0xf8, 0x3f, 0x8f, 0xdd, 0xdf, 0x12, 0xc4, 0x4c, 0x41, 0xa2, 0x1c, 0x0e, 0x4f,
            0x2c, 0x2b, 0x57, 0xe2, 0x31, 0xa3, 0xed, 0x69, 0xcb, 0x86, 0xbf, 0x9f, 0x97, 0x2e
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
      0xd2,
      0xa3,
      0x3d,
      0x18,
      0x5c,
      0xe7,
      0x29,
      0xd0,
      0x1f,
      0xf4,
      0x65,
      0xad,
      0x69,
      0x72,
      0x05,
      0x4c
    ] => Some((
      2115,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x21, 0x0a, 0x41, 0xe0, 0x51, 0x93, 0x6e, 0xe0, 0xfb, 0x20, 0xbe, 0xb3, 0x3f, 0xe2, 0xd5, 0x00, 0xa0, 0xf1,
            0xfb, 0x57, 0x28, 0x0a, 0xe0, 0xb7, 0x63, 0xd6, 0x11, 0xbb, 0x03, 0xfa, 0xd9, 0xc5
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
      0xa8,
      0x81,
      0x12,
      0x8c,
      0xfc,
      0x7b,
      0x03,
      0x57,
      0x59,
      0x39,
      0x0c,
      0x80,
      0x68,
      0x05,
      0x1d,
      0xec
    ] => Some((
      2116,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa0, 0xd0, 0x1f, 0x55, 0xb9, 0x7b, 0x71, 0x06, 0x1f, 0x2a, 0xc3, 0x01, 0x3b, 0x21, 0x64, 0xc0, 0x29, 0x6a,
            0x39, 0x76, 0x54, 0x05, 0x24, 0xc2, 0x55, 0x1c, 0x38, 0x8c, 0x4b, 0x9d, 0x0b, 0x46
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
      0xc9,
      0x7f,
      0xcb,
      0x42,
      0x90,
      0x27,
      0xfe,
      0x1d,
      0xdb,
      0xd0,
      0x8b,
      0x70,
      0x01,
      0xac,
      0x63,
      0x09
    ] => Some((
      2117,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x67, 0x48, 0xd1, 0x21, 0x66, 0x00, 0xb4, 0xb5, 0x33, 0x56, 0x91, 0x58, 0xdc, 0x4b, 0xfd, 0x4a, 0x83, 0xc4,
            0x6c, 0x0d, 0xd3, 0x70, 0xa0, 0x9f, 0xad, 0xce, 0x49, 0xe9, 0x47, 0x54, 0x48, 0x1b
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
      0x8a,
      0xe2,
      0x47,
      0xb8,
      0x32,
      0xf1,
      0x72,
      0x7b,
      0x48,
      0xbc,
      0x12,
      0xd9,
      0x18,
      0xd0,
      0x06,
      0xad
    ] => Some((
      2118,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3f, 0x0d, 0x2d, 0xcb, 0xfe, 0x8a, 0x12, 0x36, 0x2b, 0x73, 0xeb, 0xad, 0x90, 0xd6, 0xf7, 0x40, 0xd0, 0x69,
            0x2d, 0x6a, 0x15, 0x86, 0xb2, 0xec, 0x2f, 0x38, 0xa5, 0x40, 0x44, 0x3a, 0x5f, 0x33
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
      0x2f,
      0x44,
      0x1e,
      0x05,
      0x09,
      0x77,
      0xbd,
      0xc0,
      0x1b,
      0xda,
      0x70,
      0x87,
      0x8a,
      0xfb,
      0xd5
    ] => Some((
      2119,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x33, 0xbd, 0x0d, 0x21, 0x8d, 0xeb, 0x5f, 0x3a, 0xf8, 0x33, 0x9a, 0x12, 0xce, 0x8b, 0x0f, 0x9c, 0x07, 0xa6,
            0x36, 0xc6, 0x3d, 0x3e, 0x0e, 0xd8, 0xc0, 0x63, 0xa9, 0x5f, 0xee, 0xa7, 0x45, 0x5f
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
      0x85,
      0x9d,
      0x1e,
      0xeb,
      0xfa,
      0x25,
      0x8d,
      0x40,
      0x4e,
      0x58,
      0xf9,
      0x54,
      0x18,
      0x2c,
      0xc8,
      0xb3
    ] => Some((
      2120,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xaa, 0xba, 0x0d, 0x83, 0xfa, 0xc7, 0x07, 0x37, 0x1b, 0x9b, 0xeb, 0x3a, 0xfb, 0xb0, 0xec, 0x74, 0x08, 0x49,
            0x02, 0x77, 0x19, 0x62, 0x57, 0x63, 0x6e, 0x2d, 0xb5, 0x34, 0x35, 0x5b, 0xe9, 0xc5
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
      0x1f,
      0x8e,
      0xe1,
      0x59,
      0x73,
      0x7b,
      0x10,
      0xab,
      0x16,
      0x08,
      0x69,
      0xc3,
      0x76,
      0x33,
      0xa4,
      0xda
    ] => Some((
      2121,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe1, 0xa6, 0x52, 0xba, 0xba, 0xca, 0xf8, 0x33, 0xb2, 0x6b, 0x56, 0xbf, 0x89, 0xb8, 0x56, 0x96, 0xee, 0xb3,
            0x66, 0xb6, 0x98, 0x7e, 0x44, 0xcb, 0x60, 0xf8, 0xe6, 0x71, 0x22, 0xa4, 0x9c, 0x18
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
      0xad,
      0x4a,
      0x6b,
      0xd3,
      0xd7,
      0xd4,
      0x92,
      0xed,
      0xbc,
      0x1d,
      0x32,
      0xee,
      0xf4,
      0x4a,
      0x88
    ] => Some((
      2122,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x48, 0xca, 0xbd, 0x8d, 0x2e, 0xc4, 0xd1, 0xc9, 0x27, 0x32, 0x4d, 0x56, 0x5a, 0x80, 0x3f, 0x31, 0x34, 0x65,
            0x42, 0x54, 0xa3, 0xb0, 0xd5, 0xa8, 0x38, 0x91, 0x4c, 0xd9, 0x29, 0xe8, 0xf4, 0x90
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
      0xda,
      0x0c,
      0xf1,
      0x9c,
      0xb8,
      0xe4,
      0xcb,
      0x90,
      0x22,
      0xa9,
      0x23,
      0x59,
      0xf7,
      0xa7,
      0x75,
      0x48
    ] => Some((
      2123,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf1, 0x28, 0xed, 0x80, 0xe7, 0xfd, 0xe8, 0xdb, 0xea, 0xbf, 0xff, 0xc4, 0x64, 0xf1, 0x2c, 0x4d, 0xae, 0x31,
            0x1f, 0x94, 0xf0, 0x93, 0xb6, 0x9b, 0x1b, 0x90, 0x17, 0x7c, 0x46, 0xa3, 0x5e, 0x48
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
      0x2b,
      0xbb,
      0x8b,
      0x77,
      0x5f,
      0x7c,
      0xed,
      0x58,
      0xd4,
      0x4c,
      0xe4,
      0xb0,
      0x9b,
      0x8e,
      0xfb,
      0x4b
    ] => Some((
      2124,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x67, 0x54, 0xe3, 0xd2, 0x94, 0x16, 0x31, 0x8a, 0x0b, 0x8d, 0x08, 0x4d, 0x9a, 0x0a, 0x09, 0x9e, 0x8d, 0xef,
            0xc3, 0xc9, 0x55, 0xf1, 0xbe, 0x5c, 0xea, 0x09, 0x8e, 0xa6, 0x0b, 0x19, 0xeb, 0x30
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
      0x7b,
      0xdd,
      0x8d,
      0xa1,
      0x73,
      0x70,
      0x26,
      0x19,
      0x0b,
      0x40,
      0xf4,
      0x38,
      0xd0,
      0xa2,
      0x4b,
      0x0e
    ] => Some((
      2125,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xad, 0x46, 0x45, 0x47, 0xe0, 0x08, 0xf4, 0xd1, 0xef, 0x42, 0x82, 0x9b, 0x8c, 0x71, 0x53, 0x1e, 0x4a, 0x39,
            0x38, 0xb0, 0x29, 0x96, 0xfb, 0x77, 0x9d, 0x92, 0x78, 0x55, 0x79, 0xaa, 0xb7, 0x80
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
      0x29,
      0x16,
      0xdf,
      0xa2,
      0x57,
      0x47,
      0x56,
      0x7a,
      0xf4,
      0x66,
      0x83,
      0x1f,
      0xe7,
      0x44,
      0xb5,
      0xe5
    ] => Some((
      2126,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4d, 0x37, 0xad, 0x8c, 0x2f, 0x7d, 0x71, 0x88, 0xbb, 0xb0, 0xb7, 0xe2, 0x8a, 0xa3, 0xf5, 0xc1, 0x4a, 0x4e,
            0x68, 0xfe, 0x81, 0x87, 0x71, 0x97, 0xb2, 0x15, 0x95, 0x72, 0x2c, 0xa5, 0x80, 0xb4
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
      0x05,
      0x4c,
      0xce,
      0xb3,
      0x79,
      0xa6,
      0x21,
      0xfb,
      0x2e,
      0x07,
      0x15,
      0x93,
      0x0e,
      0x2e,
      0xb1,
      0xb8
    ] => Some((
      2127,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4a, 0xc1, 0x4e, 0x4e, 0xb4, 0xae, 0xa6, 0x00, 0x34, 0x6c, 0x27, 0xea, 0xe7, 0xba, 0x7c, 0x99, 0x02, 0x8e,
            0x5e, 0xc6, 0xb8, 0x2e, 0x89, 0x66, 0x81, 0x98, 0xae, 0x00, 0xa6, 0x11, 0xe0, 0x32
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
      0xa1,
      0x23,
      0x56,
      0x00,
      0x1d,
      0x8c,
      0xa1,
      0xe6,
      0xd8,
      0x5e,
      0x6a,
      0x79,
      0x0b,
      0x2a,
      0xab,
      0xbd
    ] => Some((
      2128,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x98, 0x51, 0x41, 0x6c, 0x2b, 0x29, 0xe5, 0xa6, 0x6f, 0x7b, 0x52, 0x1d, 0xb8, 0x77, 0x68, 0x3c, 0xbd, 0x72,
            0x83, 0x67, 0xbb, 0x27, 0x70, 0x8a, 0xf8, 0xae, 0x5d, 0x1a, 0xf7, 0x9c, 0x39, 0x44
          ]
        },
        argument_count: 0,
        result_kind: 3,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xe9,
      0x58,
      0x10,
      0xab,
      0xd1,
      0xad,
      0x54,
      0x91,
      0x31,
      0x0e,
      0xf0,
      0x36,
      0x83,
      0x36,
      0xb7,
      0x64
    ] => Some((
      2129,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6c, 0xec, 0x84, 0xe0, 0x61, 0x88, 0x8f, 0xea, 0xe8, 0x9e, 0x06, 0x8c, 0x7e, 0x0f, 0x70, 0xa0, 0x54, 0xe1,
            0x25, 0x42, 0x7b, 0xaa, 0xd9, 0x56, 0xbc, 0x2d, 0x57, 0xf4, 0x04, 0x6c, 0x25, 0xb6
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
      0xe0,
      0x24,
      0x37,
      0x8d,
      0xe4,
      0x2b,
      0xe4,
      0x17,
      0xc7,
      0xe7,
      0xde,
      0xdd,
      0xa2,
      0x79,
      0x58,
      0x42
    ] => Some((
      2130,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x59, 0xbd, 0xfb, 0x07, 0x6a, 0x0c, 0x27, 0x74, 0x1a, 0x59, 0xa2, 0x5b, 0x0b, 0x34, 0x9f, 0x87, 0x9b, 0x22,
            0x78, 0x7f, 0xac, 0x31, 0x6a, 0x05, 0x1b, 0x59, 0x24, 0xf8, 0x00, 0x98, 0x2a, 0x90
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
      0x4c,
      0xcc,
      0xd9,
      0xe8,
      0xeb,
      0xb8,
      0x3a,
      0xf2,
      0x3e,
      0xd8,
      0x0e,
      0xb5,
      0xb7,
      0x37,
      0xab,
      0x77
    ] => Some((
      2131,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x58, 0xc6, 0x12, 0x24, 0x00, 0xdd, 0x7e, 0xc3, 0xec, 0x0a, 0x0c, 0x46, 0xd8, 0x88, 0x07, 0x53, 0xf9, 0x8b,
            0xe7, 0xae, 0x26, 0x76, 0x0d, 0x32, 0x6c, 0xd5, 0x74, 0x37, 0xf1, 0xb7, 0x67, 0x73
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
      0x28,
      0xaf,
      0x7e,
      0x19,
      0x50,
      0xca,
      0x99,
      0x9e,
      0xa1,
      0xf0,
      0x0d,
      0x72,
      0xd1,
      0x49,
      0x71,
      0xba
    ] => Some((
      2132,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x72, 0x3b, 0xad, 0xf6, 0x40, 0x5a, 0x53, 0x64, 0x7f, 0x03, 0x50, 0x88, 0xae, 0xcd, 0x47, 0xbf, 0x3a, 0x03,
            0xb9, 0x82, 0xfa, 0xc1, 0x7c, 0x48, 0xbe, 0x46, 0xfc, 0x3d, 0x0f, 0x5b, 0x08, 0xe7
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
      0x5f,
      0x64,
      0xc8,
      0x59,
      0x38,
      0xcd,
      0x06,
      0x79,
      0xd3,
      0xcc,
      0x5b,
      0x30,
      0x6b,
      0xcf,
      0xc6,
      0x58
    ] => Some((
      2133,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa9, 0x2c, 0x7f, 0x95, 0x1e, 0xde, 0x7f, 0x23, 0x22, 0x26, 0x95, 0xf9, 0x2c, 0x1b, 0xba, 0x55, 0x5a, 0xf4,
            0xfb, 0xfa, 0x63, 0x86, 0xf3, 0x12, 0x91, 0xf5, 0x3b, 0x8a, 0x5f, 0xff, 0xd7, 0xa1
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
      0x9f,
      0x54,
      0x77,
      0xc5,
      0x0a,
      0xac,
      0x94,
      0x07,
      0x6f,
      0x7f,
      0xe8,
      0x19,
      0x4a,
      0x94,
      0x16
    ] => Some((
      2134,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xaf, 0x13, 0x40, 0x19, 0x63, 0xf1, 0xda, 0x1f, 0x8f, 0xa3, 0x16, 0xbf, 0x9c, 0x6f, 0x87, 0xa0, 0xcc, 0x40,
            0x3c, 0xf6, 0xa7, 0xdb, 0x4f, 0xd8, 0x08, 0xba, 0x2e, 0x16, 0x2f, 0xd0, 0x49, 0x2d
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
      0xa3,
      0xe6,
      0xdb,
      0xaa,
      0x53,
      0xc4,
      0x56,
      0xbe,
      0xbb,
      0xa7,
      0x57,
      0xc9,
      0x54,
      0x99,
      0x58,
      0x7c
    ] => Some((
      2135,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc0, 0xa6, 0x82, 0xe4, 0xd4, 0x6a, 0xbd, 0xbc, 0xe1, 0xe5, 0x65, 0xae, 0xcd, 0xe1, 0xfb, 0x1d, 0xc9, 0xc6,
            0x3a, 0x17, 0x8a, 0x8e, 0x84, 0xbc, 0x27, 0xd8, 0x04, 0xfa, 0x7d, 0x5b, 0x86, 0x62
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
      0x0c,
      0xb5,
      0x5a,
      0x10,
      0x07,
      0xfe,
      0xbc,
      0x97,
      0x2c,
      0x77,
      0xe6,
      0xeb,
      0x73,
      0xa1,
      0x9c,
      0xc8
    ] => Some((
      2136,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x61, 0xfd, 0xba, 0x4f, 0xb6, 0xd8, 0xbf, 0x02, 0x97, 0x6c, 0xab, 0x42, 0x64, 0x88, 0x12, 0xcb, 0x49, 0x30,
            0x72, 0x35, 0x4a, 0xb9, 0xbc, 0x5b, 0x2d, 0xfe, 0xcf, 0xc7, 0xd0, 0x93, 0x95, 0x40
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
      0x64,
      0xbf,
      0xef,
      0x36,
      0x19,
      0x2d,
      0xfb,
      0xcf,
      0xea,
      0x14,
      0x8e,
      0xfd,
      0x3f,
      0x80,
      0xc3,
      0xb2
    ] => Some((
      2137,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x30, 0xa0, 0xdb, 0x7f, 0x6c, 0x26, 0xee, 0x3d, 0x98, 0xaa, 0x7c, 0xc8, 0xb1, 0x50, 0xeb, 0xa9, 0x1c, 0xe5,
            0x9b, 0xbc, 0x61, 0xdb, 0xd1, 0x3a, 0xce, 0xff, 0x81, 0xd5, 0x9c, 0xc3, 0x43, 0x2d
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
      0x90,
      0x9f,
      0xbf,
      0x0a,
      0xb3,
      0x5f,
      0x06,
      0xca,
      0x7f,
      0xb7,
      0xf0,
      0xad,
      0x21,
      0x72,
      0x02,
      0xd7
    ] => Some((
      2138,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa1, 0x88, 0x89, 0xe1, 0x2d, 0x09, 0xb4, 0xc3, 0x92, 0x7d, 0x84, 0x14, 0xcc, 0x22, 0x1b, 0xad, 0xf2, 0x79,
            0x81, 0xfc, 0xff, 0x13, 0x3e, 0xd0, 0xe5, 0x15, 0x8b, 0x74, 0x6b, 0x62, 0xe3, 0x7e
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
      0x27,
      0x7b,
      0xd8,
      0x8c,
      0x16,
      0x99,
      0xae,
      0x7b,
      0x83,
      0x79,
      0xe6,
      0x95,
      0x8b,
      0xf1,
      0x77,
      0x84
    ] => Some((
      2139,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8d, 0xd4, 0xec, 0xa4, 0x4e, 0x60, 0x6d, 0xa0, 0x33, 0xde, 0x58, 0x87, 0x69, 0x97, 0x34, 0x40, 0xc2, 0xa7,
            0x5f, 0xd6, 0x8b, 0x87, 0x6f, 0xa0, 0x65, 0x5e, 0x38, 0x9b, 0xa3, 0x2f, 0xeb, 0x55
          ]
        },
        argument_count: 4,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x09,
      0xb2,
      0x8b,
      0x62,
      0xac,
      0xd2,
      0x08,
      0xac,
      0x3f,
      0x37,
      0xd6,
      0x08,
      0xb2,
      0xf1,
      0xa7,
      0xcc
    ] => Some((
      2140,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7f, 0x59, 0xbe, 0x2b, 0x8c, 0x4e, 0xa8, 0x02, 0x8c, 0xbd, 0xb4, 0xdf, 0x97, 0x24, 0x04, 0xa4, 0xab, 0x8a,
            0x13, 0x42, 0x90, 0x52, 0x3c, 0x44, 0x08, 0xce, 0x98, 0x9e, 0x24, 0xed, 0xea, 0x6a
          ]
        },
        argument_count: 4,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xce,
      0xa4,
      0xd4,
      0x91,
      0xa8,
      0x90,
      0xe3,
      0xfa,
      0xe8,
      0x48,
      0xf3,
      0xe9,
      0x3d,
      0xba,
      0x90,
      0x38
    ] => Some((
      2141,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x59, 0xac, 0x03, 0xda, 0xa2, 0x9f, 0x15, 0x8f, 0xf5, 0xe9, 0x8f, 0x0d, 0xd1, 0xf8, 0x99, 0x3b, 0x76, 0xb7,
            0xa0, 0x43, 0xc6, 0xca, 0xec, 0x5c, 0xb5, 0x47, 0xa4, 0xdd, 0x12, 0x4f, 0x0f, 0xa2
          ]
        },
        argument_count: 6,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x0b,
      0xb8,
      0xfd,
      0xc3,
      0x07,
      0x77,
      0x20,
      0x0c,
      0x0b,
      0xd0,
      0x40,
      0x31,
      0xbe,
      0xa2,
      0x8a,
      0xc8
    ] => Some((
      2142,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x14, 0xd8, 0xd8, 0x1a, 0xdd, 0x53, 0xbb, 0x91, 0xff, 0xea, 0x04, 0x55, 0xfa, 0xa2, 0xec, 0x89, 0x46, 0xb8,
            0xfe, 0x57, 0xe4, 0x38, 0x20, 0x90, 0x8b, 0xe0, 0x95, 0x25, 0x8d, 0x94, 0xc2, 0x52
          ]
        },
        argument_count: 4,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x94,
      0xc1,
      0xa0,
      0xbf,
      0x20,
      0x3e,
      0xcc,
      0x47,
      0x20,
      0x83,
      0x23,
      0xb0,
      0x02,
      0xad,
      0xa7,
      0x2f
    ] => Some((
      2143,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb8, 0xfd, 0x59, 0x36, 0x32, 0x9f, 0x96, 0x83, 0xd0, 0x34, 0xdb, 0xbf, 0x13, 0x85, 0xab, 0xb8, 0x1b, 0x1a,
            0xd3, 0xd5, 0x77, 0x74, 0xb3, 0xd2, 0x23, 0x0c, 0xe5, 0xf1, 0xd3, 0xc8, 0xa9, 0x60
          ]
        },
        argument_count: 4,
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
    2112 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::show_fate_reward_fb50d28cd6(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::network::FateRewardPacket,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::game::network::fate_reward_packet_members::ItemReward,
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2113 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::show_gold_saucer_reward_e40a973c14(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 5, 32)?) as u32,
        (check(args, 3, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2114 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::show_grand_company_rank_up_cd842ab94b(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32,
        (check_bool(args, 2)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2115 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::show_housing_harvest_d2a33d185c(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2116 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::show_image_a881128cfc(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check_bool(args, 1)?) as u8,
        (check(args, 2, 6, 32)?) as i32,
        (check_bool(args, 3)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2117 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::show_location_title_c97fcb4290(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check_bool(args, 1)?) as u8,
        (check_bool(args, 2)?) as u8,
        (check(args, 3, 11, 8)?) as *mut i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2118 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::show_streak_8ae247b832(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2119 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::show_talk_subtitle_f62f441e05(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        f32::from_bits((check(args, 1, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2120 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::show_text_chain_859d1eebfa(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2121 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::show_text_class_change_1f8ee15973(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2122 => {
      if args.len() != 6 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::BGCollisionModule::raycast_material_filter_87ad4a6bd3(
        receiver as *mut crate::native::common::component::bg_collision::BGCollisionModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::component::bg_collision::RaycastHit,
        (check(args, 1, 11, 8)?) as *mut crate::native::interop::framework::Vector3,
        (check(args, 2, 11, 8)?) as *mut crate::native::interop::framework::Vector3,
        f32::from_bits((check(args, 3, 9, 32)?) as u32),
        (check(args, 4, 6, 32)?) as i32,
        (check(args, 5, 11, 8)?) as *mut i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2123 => {
      if args.len() != 6 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::BGCollisionModule::sweep_sphere_material_filter_da0cf19cb8(
        receiver as *mut crate::native::common::component::bg_collision::BGCollisionModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::component::bg_collision::RaycastHit,
        (check(args, 1, 11, 8)?) as *mut crate::native::interop::framework::Vector3,
        (check(args, 2, 11, 8)?) as *mut crate::native::interop::framework::Vector3,
        f32::from_bits((check(args, 3, 9, 32)?) as u32),
        (check(args, 4, 6, 32)?) as i32,
        (check(args, 5, 11, 8)?) as *mut i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2124 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::Mesh::gather_vertices_2bbb8b775f(
        receiver as *mut crate::native::common::component::bg_collision::Mesh,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::interop::framework::Matrix4x4,
        (check(args, 1, 11, 8)?) as *mut crate::native::interop::framework::Vector3
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2125 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::Mesh::get_aabb_7bdd8da173(
        receiver as *mut crate::native::common::component::bg_collision::Mesh,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::component::bg_collision::math::AABB
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2126 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::Mesh::get_bounds_max_2916dfa257(
        receiver as *mut crate::native::common::component::bg_collision::Mesh,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2127 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::Mesh::get_bounds_min_054cceb379(
        receiver as *mut crate::native::common::component::bg_collision::Mesh,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2128 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::Mesh::get_num_primitives_a12356001d(
        receiver as *mut crate::native::common::component::bg_collision::Mesh,
        context
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    2129 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::Mesh::get_num_vertices_e95810abd1(
        receiver as *mut crate::native::common::component::bg_collision::Mesh,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    2130 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::Mesh::get_primitives_e024378de4(
        receiver as *mut crate::native::common::component::bg_collision::Mesh,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2131 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::Mesh::intersect_4cccd9e8eb(
        receiver as *mut crate::native::common::component::bg_collision::Mesh,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::interop::framework::Matrix4x4,
        (check(args, 1, 11, 8)?) as *mut crate::native::common::component::bg_collision::RaycastHit,
        (check(args, 2, 11, 8)?) as *mut crate::native::common::component::bg_collision::RaycastParams
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2132 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::Object::dtor_28af7e1950(
        receiver as *mut crate::native::common::component::bg_collision::Object,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2133 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::Resource::dtor_5f64c85938(
        receiver as *mut crate::native::common::component::bg_collision::Resource,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2134 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::Resource::get_data_779f5477c5(
        receiver as *mut crate::native::common::component::bg_collision::Resource,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2135 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::Resource::get_size_a3e6dbaa53(
        receiver as *mut crate::native::common::component::bg_collision::Resource,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    2136 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::Resource::load_failed_0cb55a1007(
        receiver as *mut crate::native::common::component::bg_collision::Resource,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2137 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::Resource::load_succeeded_64bfef3619(
        receiver as *mut crate::native::common::component::bg_collision::Resource,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2138 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::SceneManager::dtor_909fbf0ab3(
        receiver as *mut crate::native::common::component::bg_collision::SceneManager,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2139 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::SceneWrapper::add_collider_box_277bd88c16(
        receiver as *mut crate::native::common::component::bg_collision::SceneWrapper,
        context,
        (check(args, 0, 7, 64)?) as u64,
        (check(args, 1, 11, 8)?) as *mut crate::native::interop::framework::Vector3,
        (check(args, 2, 11, 8)?) as *mut crate::native::interop::framework::Vector3,
        (check(args, 3, 11, 8)?) as *mut crate::native::interop::framework::Vector3
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2140 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::SceneWrapper::add_collider_cylinder_09b28b62ac(
        receiver as *mut crate::native::common::component::bg_collision::SceneWrapper,
        context,
        (check(args, 0, 7, 64)?) as u64,
        (check(args, 1, 11, 8)?) as *mut crate::native::interop::framework::Vector3,
        (check(args, 2, 11, 8)?) as *mut crate::native::interop::framework::Vector3,
        (check(args, 3, 11, 8)?) as *mut crate::native::interop::framework::Vector3
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2141 => {
      if args.len() != 6 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::SceneWrapper::add_collider_mesh_cea4d491a8(
        receiver as *mut crate::native::common::component::bg_collision::SceneWrapper,
        context,
        (check(args, 0, 7, 64)?) as u64,
        (check(args, 1, 11, 8)?) as *mut u8,
        (check_bool(args, 2)?) as u8,
        (check(args, 3, 11, 8)?) as *mut crate::native::interop::framework::Vector3,
        (check(args, 4, 11, 8)?) as *mut crate::native::interop::framework::Vector3,
        (check(args, 5, 11, 8)?) as *mut crate::native::interop::framework::Vector3
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2142 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::SceneWrapper::add_collider_mesh_cylinder_0bb8fdc307(
        receiver as *mut crate::native::common::component::bg_collision::SceneWrapper,
        context,
        (check(args, 0, 7, 64)?) as u64,
        (check(args, 1, 11, 8)?) as *mut crate::native::interop::framework::Vector3,
        (check(args, 2, 11, 8)?) as *mut crate::native::interop::framework::Vector3,
        (check(args, 3, 11, 8)?) as *mut crate::native::interop::framework::Vector3
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2143 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::common::component::bg_collision::SceneWrapper::add_collider_plane_94c1a0bf20(
        receiver as *mut crate::native::common::component::bg_collision::SceneWrapper,
        context,
        (check(args, 0, 7, 64)?) as u64,
        (check(args, 1, 11, 8)?) as *mut crate::native::interop::framework::Vector3,
        (check(args, 2, 11, 8)?) as *mut crate::native::interop::framework::Vector3,
        (check(args, 3, 11, 8)?) as *mut crate::native::interop::framework::Vector3
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
