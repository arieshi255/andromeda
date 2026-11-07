use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x09,
      0x7d,
      0xb3,
      0x52,
      0x05,
      0x83,
      0x8d,
      0x63,
      0xa9,
      0xd6,
      0x04,
      0x79,
      0xad,
      0x14,
      0x78,
      0x1b
    ] => Some((
      352,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x32, 0x37, 0xb5, 0x32, 0xa7, 0x28, 0x43, 0xaf, 0xed, 0x99, 0xd2, 0x80, 0x75, 0x18, 0x36, 0xa4, 0x3a, 0x05,
            0xe2, 0x37, 0x1b, 0x32, 0xee, 0xef, 0x74, 0x74, 0x2c, 0x19, 0xa1, 0x1b, 0xf3, 0x87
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
      0xdc,
      0xcc,
      0xc5,
      0xa3,
      0xcd,
      0xcd,
      0x37,
      0xc2,
      0xb6,
      0xa4,
      0x42,
      0x72,
      0x8c,
      0xfd,
      0x07,
      0x5d
    ] => Some((
      353,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x21, 0xc2, 0x8f, 0x72, 0x5f, 0x6f, 0x82, 0x92, 0x84, 0xa2, 0x42, 0xc9, 0x96, 0x84, 0x7b, 0x84, 0x4c, 0x9b,
            0x62, 0x3c, 0x2d, 0xab, 0x77, 0xf0, 0x0d, 0x9e, 0xa1, 0x01, 0x98, 0xbc, 0x76, 0x13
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
      0x1f,
      0x0b,
      0xcd,
      0x19,
      0x6b,
      0xfc,
      0x20,
      0x19,
      0x1b,
      0x61,
      0x21,
      0x3a,
      0x7a,
      0xbd,
      0x6f,
      0x6f
    ] => Some((
      354,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd3, 0x67, 0xec, 0x78, 0x4b, 0x35, 0x17, 0xab, 0x60, 0xca, 0xbf, 0xd4, 0x63, 0x45, 0x2c, 0x62, 0x1f, 0x53,
            0xf0, 0x55, 0x1d, 0xbd, 0xf0, 0x3d, 0x44, 0x96, 0xe0, 0xdd, 0x61, 0x26, 0x7e, 0x57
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
      0xcf,
      0xd1,
      0xb2,
      0x0d,
      0x1d,
      0xac,
      0x82,
      0xce,
      0x6d,
      0x28,
      0x12,
      0x8f,
      0x60,
      0x54,
      0xf9,
      0x3d
    ] => Some((
      355,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x69, 0x5a, 0xf9, 0x94, 0xe2, 0xc4, 0xaa, 0x97, 0xb5, 0x4a, 0x83, 0xc9, 0xbf, 0xda, 0x71, 0xbc, 0xf9, 0x95,
            0xad, 0xc9, 0x6b, 0xac, 0x7e, 0xf6, 0xac, 0x6d, 0xd8, 0x0a, 0x94, 0x0b, 0x7e, 0x8a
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
      0x32,
      0x77,
      0x15,
      0xec,
      0x50,
      0x28,
      0x19,
      0xfe,
      0x16,
      0x19,
      0x5a,
      0x99,
      0x45,
      0x23,
      0x02,
      0xcb
    ] => Some((
      356,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x22, 0xd7, 0x94, 0x93, 0x73, 0x52, 0x07, 0xa2, 0x6d, 0xaa, 0x35, 0x59, 0x61, 0xf8, 0xe4, 0x98, 0x61, 0x80,
            0xa5, 0x1c, 0xe0, 0xfb, 0x93, 0x10, 0xfb, 0x1e, 0xf9, 0x6e, 0x79, 0xa7, 0xef, 0xba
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
      0x41,
      0x9c,
      0x87,
      0x54,
      0x1e,
      0xb1,
      0xd5,
      0xaa,
      0xa4,
      0x9f,
      0x5e,
      0x21,
      0xf9,
      0xce,
      0xb7,
      0x41
    ] => Some((
      357,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdf, 0xa0, 0x30, 0x33, 0xb3, 0x48, 0x06, 0xb9, 0x9f, 0x4d, 0x82, 0x05, 0x4a, 0x42, 0xb5, 0x92, 0x86, 0x4d,
            0x09, 0x91, 0xa1, 0xce, 0x56, 0x5d, 0xc0, 0x59, 0x33, 0x19, 0x65, 0x20, 0x41, 0x02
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
      0x17,
      0x6d,
      0x09,
      0x13,
      0x2e,
      0xa9,
      0x4c,
      0xdc,
      0x9d,
      0x67,
      0xd8,
      0x3f,
      0x85,
      0x4f,
      0x51,
      0x80
    ] => Some((
      358,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf7, 0xac, 0x05, 0xaf, 0x59, 0xeb, 0x7d, 0xa4, 0xa5, 0x31, 0x51, 0x05, 0x4a, 0x6f, 0x96, 0x88, 0x51, 0xd9,
            0xd1, 0xd0, 0x30, 0x55, 0x5b, 0xd3, 0x0a, 0x90, 0x63, 0xab, 0x3b, 0x17, 0xe1, 0x3d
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
      0xa5,
      0xd9,
      0x7f,
      0xff,
      0xbc,
      0xb7,
      0xab,
      0x4c,
      0xcc,
      0xc4,
      0xa7,
      0xa4,
      0x2b,
      0xdb,
      0x3a,
      0x8d
    ] => Some((
      359,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xca, 0x87, 0x6e, 0x08, 0x9a, 0x96, 0xb3, 0x70, 0x68, 0xe1, 0x24, 0xe2, 0x35, 0x1c, 0x11, 0x55, 0x32, 0xf0,
            0x48, 0xb3, 0x8b, 0x85, 0xab, 0x00, 0x1e, 0xde, 0xc5, 0xfb, 0xd5, 0xa0, 0x48, 0x70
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
      0x7b,
      0x63,
      0x3b,
      0x47,
      0xea,
      0xb0,
      0x07,
      0xa6,
      0xfe,
      0xc5,
      0x69,
      0xac,
      0xb4,
      0x45,
      0xcb,
      0x64
    ] => Some((
      360,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf1, 0x71, 0x6f, 0xf2, 0xeb, 0xaf, 0xc3, 0x63, 0x52, 0x1f, 0x6a, 0xfa, 0xb0, 0x6d, 0xce, 0xfa, 0xa1, 0x5a,
            0xee, 0xe4, 0x6a, 0x2a, 0xb9, 0xd2, 0x9f, 0x43, 0x46, 0xb5, 0x24, 0x0a, 0x12, 0x46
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
      0xcc,
      0x66,
      0xab,
      0x97,
      0x59,
      0xe7,
      0x42,
      0x81,
      0x8e,
      0xd3,
      0x31,
      0x0c,
      0xe4,
      0x8b,
      0x07,
      0xfe
    ] => Some((
      361,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x15, 0x7e, 0xe3, 0xf1, 0x86, 0x88, 0x92, 0x03, 0x7e, 0x61, 0x4a, 0xea, 0xe2, 0xc7, 0x9c, 0xe1, 0xfa, 0xc3,
            0x8a, 0x90, 0xf7, 0x64, 0xd9, 0x8f, 0xc8, 0xe8, 0x04, 0x6f, 0xeb, 0x51, 0xfb, 0xe8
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
      0xab,
      0xa4,
      0x36,
      0x1e,
      0xb1,
      0xcb,
      0x4b,
      0x90,
      0xdd,
      0xba,
      0xcc,
      0x9a,
      0x1f,
      0x49,
      0x6f,
      0x4e
    ] => Some((
      362,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb9, 0x81, 0x22, 0xa7, 0x8a, 0x7a, 0x83, 0xd4, 0xd5, 0x21, 0xe7, 0x5b, 0xef, 0xfa, 0xa2, 0x1f, 0x6d, 0x38,
            0x54, 0xb3, 0x68, 0x5a, 0xe3, 0x0a, 0xca, 0x17, 0xb3, 0x6f, 0x92, 0x08, 0x2e, 0x08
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
      0x27,
      0x1a,
      0x2a,
      0xa3,
      0x4a,
      0xa0,
      0xb8,
      0x2b,
      0x79,
      0xb0,
      0xa1,
      0xe0,
      0xed,
      0x4c,
      0xd5,
      0xa7
    ] => Some((
      363,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7e, 0x10, 0xd4, 0x76, 0x5d, 0x00, 0xd0, 0xee, 0xe9, 0x0c, 0x21, 0x64, 0x11, 0x22, 0x75, 0x0d, 0x28, 0xe9,
            0xe1, 0x53, 0x2e, 0x7e, 0x89, 0x5a, 0x14, 0xa1, 0x3e, 0xa4, 0x71, 0x25, 0xa8, 0x3f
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
      0x59,
      0x36,
      0xe8,
      0x86,
      0x90,
      0xf0,
      0x0a,
      0x49,
      0x28,
      0x4b,
      0x8d,
      0x46,
      0xb9,
      0xaa,
      0x65,
      0x0d
    ] => Some((
      364,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc1, 0x6a, 0x7b, 0x7a, 0xee, 0x7c, 0x33, 0xe6, 0xf3, 0xbb, 0x58, 0x94, 0x05, 0x46, 0x69, 0xb4, 0x13, 0x3f,
            0xdd, 0xc3, 0x42, 0xfd, 0xff, 0x6d, 0x72, 0xc1, 0xa6, 0xad, 0x77, 0x98, 0x12, 0x0c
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
      0xf9,
      0x05,
      0xa6,
      0x86,
      0x9a,
      0x5b,
      0x9a,
      0x72,
      0x50,
      0xfb,
      0xfb,
      0xc3,
      0xfd,
      0x62,
      0x94,
      0x49
    ] => Some((
      365,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xde, 0xf0, 0x55, 0x16, 0x3c, 0xd8, 0x3a, 0xc5, 0xfc, 0x11, 0x40, 0x4f, 0xbe, 0x47, 0x22, 0x75, 0xb7, 0xef,
            0x52, 0xd2, 0xaf, 0xc9, 0xd6, 0x8e, 0xdb, 0xd9, 0xd8, 0xd7, 0xa7, 0x18, 0xfd, 0xd3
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
      0x7d,
      0x0f,
      0x31,
      0x34,
      0x3d,
      0xe1,
      0x9c,
      0xed,
      0xa6,
      0x01,
      0x2c,
      0x46,
      0xf7,
      0x2e,
      0x14
    ] => Some((
      366,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd2, 0xa8, 0x41, 0xc3, 0x85, 0x64, 0x92, 0x90, 0x13, 0x93, 0x79, 0x5a, 0x5a, 0xba, 0x61, 0x58, 0x90, 0x7a,
            0xde, 0xb1, 0xf7, 0xfe, 0xeb, 0x13, 0x64, 0x6a, 0x2a, 0xfc, 0x23, 0x49, 0xc7, 0xbb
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
      0x47,
      0x52,
      0x38,
      0x5c,
      0xec,
      0xd7,
      0x86,
      0xd7,
      0x31,
      0xb8,
      0xdb,
      0x3a,
      0xa7,
      0x8a,
      0x8e,
      0xe5
    ] => Some((
      367,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xca, 0x3a, 0x0a, 0x87, 0x20, 0x0d, 0x6b, 0x63, 0xee, 0x7f, 0x84, 0x53, 0x16, 0x59, 0x69, 0x0a, 0x22, 0x9d,
            0xce, 0x96, 0x56, 0x99, 0xbc, 0xd0, 0x14, 0x60, 0xa7, 0x6f, 0x1e, 0x26, 0x7f, 0xf2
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
      0x78,
      0x28,
      0xc2,
      0x36,
      0xf9,
      0xb3,
      0xd2,
      0x5f,
      0x78,
      0x80,
      0x60,
      0x96,
      0x87,
      0xfa,
      0xd1,
      0xdd
    ] => Some((
      368,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9d, 0x2b, 0xb1, 0xa6, 0x91, 0x83, 0x7e, 0xbf, 0xc1, 0x4d, 0x8a, 0x6c, 0x5b, 0xef, 0xcb, 0x29, 0x5e, 0x42,
            0x34, 0x47, 0x08, 0x8e, 0xc8, 0x9d, 0xaa, 0x1b, 0x1e, 0x89, 0x32, 0xcb, 0xad, 0xde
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
      0xf7,
      0xce,
      0x29,
      0x24,
      0x92,
      0x3c,
      0xa5,
      0x67,
      0x88,
      0xfb,
      0x2c,
      0xad,
      0x1b,
      0xd0,
      0x0d,
      0x5e
    ] => Some((
      369,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb3, 0x1c, 0x8f, 0xfa, 0xd3, 0xde, 0x39, 0xf4, 0x6e, 0xff, 0x61, 0x03, 0x03, 0x3d, 0x94, 0x08, 0x4c, 0xc8,
            0x89, 0xac, 0x7d, 0xe1, 0xd4, 0xf9, 0xa3, 0xbf, 0x14, 0x4d, 0xb2, 0xb4, 0x5e, 0x59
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
      0xf1,
      0xb3,
      0x46,
      0xc4,
      0xbd,
      0xcc,
      0x73,
      0x4d,
      0xe2,
      0x74,
      0x80,
      0xf1,
      0xd4,
      0x69,
      0x4d,
      0x04
    ] => Some((
      370,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xda, 0xbc, 0x60, 0xae, 0xa8, 0x8d, 0x3f, 0x5d, 0xf3, 0xa2, 0xb5, 0xc4, 0x96, 0xc5, 0x0e, 0x83, 0x49, 0xad,
            0x34, 0x3a, 0x18, 0x14, 0x8e, 0xad, 0x45, 0x4c, 0xe2, 0xe2, 0x36, 0xfb, 0xf4, 0x3b
          ]
        },
        argument_count: 2,
        result_kind: 5,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xb8,
      0xe4,
      0x22,
      0x2f,
      0x14,
      0x10,
      0x1f,
      0x13,
      0x73,
      0x62,
      0x7f,
      0x10,
      0xc0,
      0x7f,
      0x44,
      0x81
    ] => Some((
      371,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x78, 0xd8, 0x93, 0x5e, 0xbd, 0xd4, 0xcc, 0xbf, 0x7c, 0x02, 0xf1, 0x86, 0x11, 0x05, 0xc8, 0x12, 0x36, 0x73,
            0x49, 0x7b, 0x8b, 0x6a, 0xb5, 0x82, 0x0c, 0xfe, 0xe6, 0x1d, 0x55, 0x7d, 0x44, 0x31
          ]
        },
        argument_count: 6,
        result_kind: 5,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xd2,
      0xf2,
      0xa2,
      0x82,
      0x72,
      0x61,
      0xb0,
      0xfc,
      0x4e,
      0x54,
      0xfb,
      0x0b,
      0xda,
      0xac,
      0xc4,
      0xe0
    ] => Some((
      372,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcc, 0x70, 0xd5, 0x7b, 0x3a, 0xbc, 0x11, 0x4d, 0xd8, 0x56, 0x38, 0xeb, 0x65, 0x5b, 0xda, 0x0a, 0xa1, 0xa4,
            0x26, 0xca, 0x11, 0x0e, 0xd2, 0x2b, 0x33, 0x6d, 0xc2, 0x3e, 0x36, 0xa4, 0x81, 0xb2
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
      0x0e,
      0x7c,
      0xa2,
      0x21,
      0xf8,
      0x21,
      0xfc,
      0x77,
      0xae,
      0xde,
      0x88,
      0x5f,
      0x27,
      0x01,
      0x54,
      0xea
    ] => Some((
      373,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xff, 0xb5, 0xfd, 0x9c, 0xf6, 0x18, 0x11, 0xbe, 0xdd, 0x82, 0x52, 0x8e, 0xad, 0x97, 0x60, 0x84, 0x45, 0x8e,
            0xe2, 0x86, 0xd9, 0x48, 0x2b, 0xc6, 0x8e, 0xa2, 0x1e, 0x68, 0x34, 0x96, 0x89, 0xd1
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
      0x34,
      0x74,
      0x9b,
      0xe7,
      0x68,
      0xcb,
      0x26,
      0xf8,
      0x96,
      0xf2,
      0x3b,
      0x24,
      0x0a,
      0xbd,
      0xde,
      0x3d
    ] => Some((
      374,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x54, 0x4a, 0x91, 0xff, 0xf2, 0x9f, 0x8e, 0xed, 0x2e, 0x1b, 0xe4, 0x8e, 0x9e, 0xf6, 0x5e, 0x21, 0x87, 0xd9,
            0xf9, 0x56, 0x36, 0xd0, 0x21, 0x98, 0xde, 0x15, 0x9b, 0x80, 0xa8, 0x7a, 0x36, 0x10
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
      0x04,
      0xa6,
      0x58,
      0x32,
      0xff,
      0xe6,
      0xa2,
      0x88,
      0xc5,
      0x58,
      0x22,
      0x5a,
      0xbd,
      0xd2,
      0xce,
      0xb8
    ] => Some((
      375,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9a, 0x4b, 0x5f, 0xf2, 0x04, 0x23, 0x90, 0xdf, 0xcc, 0xc2, 0xa5, 0x21, 0x12, 0xcd, 0x56, 0xa0, 0x92, 0x95,
            0x1b, 0x10, 0x23, 0xc7, 0x32, 0xca, 0xfb, 0x22, 0x39, 0x83, 0x00, 0x41, 0x17, 0x3c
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
      0xe0,
      0x0e,
      0xfb,
      0x76,
      0x58,
      0x3d,
      0x86,
      0xae,
      0xca,
      0x9e,
      0x52,
      0x7e,
      0x7b,
      0xbc,
      0x99,
      0x41
    ] => Some((
      376,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe2, 0xec, 0xdb, 0x3c, 0xc2, 0xb5, 0x05, 0xc3, 0xd1, 0x17, 0x3c, 0x99, 0x33, 0x92, 0xa6, 0x79, 0xf7, 0x17,
            0x7c, 0xd8, 0x24, 0xa0, 0x8a, 0x27, 0xa1, 0x07, 0x3f, 0x35, 0xe9, 0x18, 0xfb, 0xc5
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
      0x11,
      0x5d,
      0xe5,
      0xe0,
      0x7b,
      0xdf,
      0x4c,
      0x7e,
      0x20,
      0xc4,
      0xc9,
      0xe5,
      0x6a,
      0xa5,
      0x56
    ] => Some((
      377,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc5, 0xd1, 0x1c, 0x14, 0x5f, 0x32, 0xc7, 0x9e, 0xd4, 0xf5, 0x45, 0xd5, 0x76, 0xf2, 0x25, 0xa6, 0xf6, 0xa8,
            0x0f, 0x45, 0x51, 0xad, 0xc4, 0x01, 0xb0, 0xbb, 0xe3, 0xc0, 0xeb, 0x4f, 0x1c, 0x90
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
      0x99,
      0x57,
      0x54,
      0x8a,
      0x4e,
      0xdf,
      0xe5,
      0xc3,
      0x7a,
      0xd1,
      0xc7,
      0x30,
      0x7b,
      0x5d,
      0x2b,
      0xcd
    ] => Some((
      378,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0c, 0x01, 0xbd, 0x77, 0xbd, 0xbc, 0x06, 0x41, 0x4a, 0x38, 0x2d, 0x44, 0xa6, 0x02, 0x44, 0x9f, 0x85, 0xae,
            0x96, 0x84, 0x56, 0xfc, 0xbd, 0x13, 0xe0, 0xb4, 0x27, 0x45, 0x08, 0x88, 0x60, 0x04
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
      0x9d,
      0x5e,
      0x1c,
      0xa7,
      0x17,
      0xc9,
      0xd3,
      0x9c,
      0xca,
      0xbf,
      0x46,
      0xe5,
      0x9b,
      0xc0,
      0xd8,
      0x70
    ] => Some((
      379,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x93, 0xf1, 0xbe, 0x8f, 0x6c, 0x31, 0x9c, 0x9f, 0xf6, 0x39, 0x36, 0xc3, 0x70, 0x8d, 0xa3, 0xc6, 0xcf, 0x57,
            0x75, 0x60, 0x67, 0x28, 0xa9, 0xca, 0xd3, 0x1d, 0x0a, 0xda, 0xfb, 0xdf, 0xa3, 0x12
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
      0x85,
      0xa8,
      0x94,
      0x30,
      0xba,
      0xec,
      0x4d,
      0x69,
      0xcf,
      0xa8,
      0xca,
      0x14,
      0xc1,
      0x98,
      0xd0,
      0x9d
    ] => Some((
      380,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xeb, 0x88, 0x92, 0x72, 0xd1, 0x42, 0x85, 0x11, 0xe4, 0xc5, 0x93, 0x0c, 0x94, 0x22, 0x28, 0x16, 0xb6, 0x98,
            0x16, 0x9b, 0xe7, 0x4e, 0x5b, 0x9e, 0x2a, 0xb4, 0x18, 0x24, 0xbd, 0xa4, 0x97, 0xfc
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
      0x55,
      0xec,
      0x1c,
      0x4f,
      0x23,
      0x3b,
      0x65,
      0x7c,
      0xc7,
      0x6f,
      0x2a,
      0x2d,
      0x43,
      0x58,
      0xa1,
      0xf9
    ] => Some((
      381,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa5, 0x81, 0x72, 0x41, 0xcf, 0x99, 0xda, 0x22, 0x39, 0x52, 0xcd, 0x1c, 0x41, 0x61, 0x7c, 0xed, 0xc0, 0xdb,
            0x16, 0xc5, 0x67, 0x52, 0xe5, 0xb0, 0x27, 0x28, 0x68, 0xb7, 0x77, 0xc0, 0xc5, 0x9a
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
      0x97,
      0x89,
      0x7b,
      0x1f,
      0xad,
      0x22,
      0x0e,
      0x08,
      0x1e,
      0x77,
      0xe3,
      0xf4,
      0x91,
      0xa4,
      0x7f,
      0x18
    ] => Some((
      382,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x10, 0xd0, 0x19, 0xad, 0xb0, 0xbb, 0xc5, 0xfe, 0x50, 0xb9, 0x83, 0x0c, 0xfb, 0xf5, 0x4c, 0xb2, 0x11, 0xaa,
            0x39, 0x4a, 0x1e, 0x7f, 0x0a, 0x90, 0x70, 0x19, 0xaa, 0xae, 0x54, 0x08, 0x87, 0x57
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
      0xf5,
      0x60,
      0x9e,
      0x63,
      0x6a,
      0xfa,
      0x2d,
      0x6e,
      0x81,
      0x4e,
      0xf2,
      0xff,
      0xe6,
      0x6b,
      0x32,
      0xf3
    ] => Some((
      383,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x35, 0xb1, 0xf1, 0xf8, 0x69, 0xa3, 0x7a, 0x3c, 0x59, 0x9e, 0x7c, 0xea, 0xce, 0xed, 0x2c, 0xa9, 0x5b, 0x53,
            0x37, 0xaa, 0xb4, 0x48, 0x9c, 0xa8, 0x41, 0x89, 0x90, 0xbd, 0x3f, 0x4d, 0x59, 0x76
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
    352 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryContainer::get_inventory_slot_097db35205(
        receiver as *mut crate::native::client::game::InventoryContainer,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    353 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryContainer::get_size_dcccc5a3cd(
        receiver as *mut crate::native::client::game::InventoryContainer,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    354 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::clear_1f0bcd196b(
        receiver as *mut crate::native::client::game::InventoryItem,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    355 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::copy_cfd1b20d1d(
        receiver as *mut crate::native::client::game::InventoryItem,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::InventoryItem
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    356 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::ctor_327715ec50(
        receiver as *mut crate::native::client::game::InventoryItem,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    357 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::dtor_419c87541e(
        receiver as *mut crate::native::client::game::InventoryItem,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    358 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::equal_to_176d09132e(
        receiver as *mut crate::native::client::game::InventoryItem,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::InventoryItem
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    359 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::get_base_item_id_a5d97fffbc(
        receiver as *mut crate::native::client::game::InventoryItem,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    360 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::get_collectability_7b633b47ea(
        receiver as *mut crate::native::client::game::InventoryItem,
        context
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    361 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::get_condition_percentage_cc66ab9759(
        receiver as *mut crate::native::client::game::InventoryItem,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    362 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::get_condition_aba4361eb1(
        receiver as *mut crate::native::client::game::InventoryItem,
        context
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    363 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::get_crafter_content_id_271a2aa34a(
        receiver as *mut crate::native::client::game::InventoryItem,
        context
      )
      .map(|result| value(7, result as u64))
      .map_err(status)
    }
    364 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::get_glamour_id_5936e88690(
        receiver as *mut crate::native::client::game::InventoryItem,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    365 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::get_item_id_f905a6869a(
        receiver as *mut crate::native::client::game::InventoryItem,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    366 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::get_linked_item_077d0f3134(
        receiver as *mut crate::native::client::game::InventoryItem,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    367 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::get_materia_count_4752385cec(
        receiver as *mut crate::native::client::game::InventoryItem,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    368 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::get_materia_grade_7828c236f9(
        receiver as *mut crate::native::client::game::InventoryItem,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    369 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::get_materia_id_f7ce292492(
        receiver as *mut crate::native::client::game::InventoryItem,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    370 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::get_parameter_max_value_f1b346c4bd(
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    371 => {
      if args.len() != 6 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::get_parameter_value_b8e4222f14(
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::game::InventoryItem,
        (check_bool(args, 2)?) as u8,
        (check_bool(args, 3)?) as u8,
        (check_bool(args, 4)?) as u8,
        (check_bool(args, 5)?) as u8
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    372 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::get_quantity_d2f2a28272(
        receiver as *mut crate::native::client::game::InventoryItem,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    373 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::get_slot_0e7ca221f8(
        receiver as *mut crate::native::client::game::InventoryItem,
        context
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    374 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::get_spiritbond_or_collectability_34749be768(
        receiver as *mut crate::native::client::game::InventoryItem,
        context
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    375 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::get_stain_04a65832ff(
        receiver as *mut crate::native::client::game::InventoryItem,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    376 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::is_collectable_e00efb7658(
        receiver as *mut crate::native::client::game::InventoryItem,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    377 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::is_empty_71115de5e0(
        receiver as *mut crate::native::client::game::InventoryItem,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    378 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::is_high_quality_9957548a4e(
        receiver as *mut crate::native::client::game::InventoryItem,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    379 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::set_collectability_9d5e1ca717(
        receiver as *mut crate::native::client::game::InventoryItem,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    380 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::set_is_high_quality_85a89430ba(
        receiver as *mut crate::native::client::game::InventoryItem,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    381 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::set_item_id_55ec1c4f23(
        receiver as *mut crate::native::client::game::InventoryItem,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    382 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::set_quantity_97897b1fad(
        receiver as *mut crate::native::client::game::InventoryItem,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    383 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::InventoryItem::set_slot_f5609e636a(
        receiver as *mut crate::native::client::game::InventoryItem,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
