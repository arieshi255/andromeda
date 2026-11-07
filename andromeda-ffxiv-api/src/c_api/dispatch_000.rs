use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xd0,
      0x08,
      0xb0,
      0x5c,
      0xe9,
      0x03,
      0xa5,
      0x3f,
      0x98,
      0x88,
      0x5b,
      0x03,
      0x4f,
      0xfe,
      0x9e,
      0x3b
    ] => Some((
      0,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x38, 0x28, 0x9a, 0x96, 0xd4, 0xce, 0xe7, 0xe7, 0x97, 0x1d, 0xcb, 0xeb, 0x0c, 0x0d, 0xee, 0x82, 0x66, 0x43,
            0xc6, 0xe1, 0x5b, 0x8e, 0x0a, 0x5d, 0x92, 0x73, 0x91, 0x79, 0x96, 0x1f, 0x44, 0xcf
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
      0xa0,
      0x3f,
      0x77,
      0xa8,
      0x15,
      0xe1,
      0xed,
      0x85,
      0x7b,
      0xe5,
      0xe9,
      0xe7,
      0xfc,
      0x8d,
      0xf8,
      0xe2
    ] => Some((
      1,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa9, 0xa7, 0xad, 0x64, 0x51, 0x8f, 0x5d, 0x70, 0xe8, 0xd2, 0x70, 0x20, 0x3e, 0xa3, 0xba, 0xa7, 0x5b, 0x16,
            0xf0, 0x20, 0x7b, 0x63, 0x6e, 0x9d, 0x53, 0xf8, 0xa6, 0xf0, 0x65, 0x0f, 0x66, 0x5e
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
      0xaa,
      0xf5,
      0xef,
      0x35,
      0x08,
      0x94,
      0xaf,
      0xa7,
      0x0a,
      0x2b,
      0xd8,
      0x42,
      0x62,
      0x98,
      0xed,
      0xd5
    ] => Some((
      2,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf1, 0xff, 0x1d, 0x93, 0x77, 0x67, 0xd4, 0xf2, 0xfe, 0xbf, 0x16, 0x8a, 0x45, 0x7e, 0xe6, 0x15, 0x39, 0xfa,
            0x7b, 0x79, 0xaa, 0xd7, 0xa0, 0xde, 0xdd, 0x79, 0x7b, 0x0a, 0xdb, 0x34, 0xce, 0x37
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
      0xe5,
      0x18,
      0xdc,
      0xa0,
      0xfd,
      0x1c,
      0x04,
      0xe8,
      0x68,
      0x5a,
      0xd2,
      0x63,
      0x28,
      0x22,
      0x0e,
      0x95
    ] => Some((
      3,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfc, 0x77, 0x2b, 0xaf, 0xc6, 0xc9, 0x44, 0xc1, 0xbf, 0x33, 0x02, 0x39, 0xe1, 0x78, 0xdd, 0xf7, 0x0d, 0x7e,
            0x2b, 0x97, 0x92, 0xef, 0x2c, 0x7f, 0x11, 0xbc, 0x4e, 0x1c, 0xab, 0x7b, 0x07, 0xee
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
      0x1d,
      0xb5,
      0x94,
      0xfa,
      0x2b,
      0x27,
      0xb5,
      0xd7,
      0x4b,
      0xf8,
      0x1d,
      0x0d,
      0x0c,
      0xb1,
      0x25,
      0xf4
    ] => Some((
      4,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9a, 0xce, 0x28, 0x7b, 0x0b, 0x6a, 0x34, 0xa5, 0xfb, 0x37, 0x32, 0xbb, 0xfc, 0xe9, 0xaa, 0x3c, 0x6c, 0xd3,
            0x91, 0x70, 0x00, 0x16, 0x2c, 0x37, 0x1f, 0xd8, 0xa0, 0xc0, 0x4c, 0x91, 0x6e, 0x65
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
      0xa6,
      0x3e,
      0xda,
      0xd4,
      0x03,
      0x60,
      0x2c,
      0x43,
      0x40,
      0xf5,
      0x35,
      0x97,
      0x82,
      0x8f,
      0xc0,
      0xa2
    ] => Some((
      5,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x34, 0xc1, 0xf0, 0x71, 0x82, 0x62, 0xbb, 0x9c, 0x20, 0x34, 0x57, 0x74, 0x00, 0xfa, 0x7f, 0x90, 0x3c, 0xcc,
            0x3f, 0xda, 0xbf, 0x9f, 0x84, 0x57, 0xe0, 0xc9, 0x51, 0x3e, 0x77, 0x08, 0x26, 0xee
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
      0x18,
      0x8b,
      0xb0,
      0xd4,
      0x26,
      0x5d,
      0x61,
      0xcd,
      0x37,
      0x15,
      0xf9,
      0xfc,
      0x02,
      0x05,
      0xef,
      0xbb
    ] => Some((
      6,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x11, 0xc8, 0x97, 0x79, 0x34, 0x65, 0xbf, 0x7e, 0x97, 0x88, 0x52, 0xf3, 0x80, 0x42, 0x5b, 0x17, 0xce, 0x67,
            0xe4, 0x99, 0x8b, 0x54, 0xca, 0xb2, 0xda, 0x29, 0xe7, 0x6c, 0xb2, 0x11, 0xa2, 0x1a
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
      0xf8,
      0xd7,
      0x4c,
      0xc5,
      0xfc,
      0x2f,
      0x9d,
      0xe0,
      0xd3,
      0xf2,
      0x5c,
      0xb5,
      0x90,
      0xa3,
      0xd3,
      0xf9
    ] => Some((
      7,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x91, 0xa4, 0xea, 0xb7, 0xb7, 0xd9, 0x75, 0x0f, 0x80, 0x6a, 0x6e, 0xfb, 0x57, 0x06, 0x09, 0x0d, 0x33, 0x41,
            0x4b, 0x5c, 0x53, 0x6d, 0x39, 0x87, 0x37, 0x41, 0x72, 0x45, 0x51, 0xbf, 0x12, 0xd5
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
      0x35,
      0xaf,
      0x92,
      0x2e,
      0x13,
      0x2c,
      0x70,
      0x8b,
      0x9e,
      0xcc,
      0xb1,
      0xd0,
      0x52,
      0x51,
      0x23,
      0xab
    ] => Some((
      8,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb2, 0x62, 0x63, 0xc2, 0xc1, 0xae, 0x2e, 0x66, 0x03, 0x92, 0x0d, 0x3c, 0x80, 0xc1, 0x3c, 0xcc, 0x8e, 0xe0,
            0x5d, 0xc4, 0xf3, 0x23, 0x4a, 0xf2, 0x7d, 0x33, 0x75, 0xf6, 0xae, 0x02, 0xd7, 0xc1
          ]
        },
        argument_count: 3,
        result_kind: 5,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xc4,
      0x7a,
      0xf6,
      0x53,
      0xcb,
      0xea,
      0xf8,
      0xf5,
      0x58,
      0x1c,
      0x3a,
      0x0a,
      0x16,
      0x8e,
      0x36,
      0xb6
    ] => Some((
      9,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xed, 0x56, 0xe5, 0x52, 0x0e, 0x2b, 0xbc, 0xa8, 0xcd, 0x0d, 0xe4, 0x81, 0x19, 0x1a, 0xdb, 0x16, 0x6b, 0xfe,
            0x1d, 0x86, 0x36, 0x77, 0x73, 0x39, 0x07, 0x7c, 0x52, 0x9c, 0x36, 0x76, 0x4a, 0x85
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
      0xe4,
      0x27,
      0x61,
      0xe8,
      0xd1,
      0x8e,
      0x2f,
      0x9a,
      0xef,
      0xa7,
      0xe6,
      0x59,
      0xa6,
      0xda,
      0x2c,
      0x2d
    ] => Some((
      10,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa8, 0x8a, 0x29, 0x6f, 0x76, 0xe8, 0x92, 0x56, 0x63, 0xa1, 0x31, 0xd3, 0xc1, 0x82, 0x35, 0x08, 0xb9, 0x79,
            0x16, 0xee, 0xcc, 0xbb, 0x5c, 0x72, 0x25, 0x68, 0x80, 0xcd, 0x6b, 0x0a, 0xe0, 0x68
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
      0x21,
      0xfb,
      0x2f,
      0x39,
      0x69,
      0xfd,
      0xcf,
      0x3a,
      0x74,
      0xc4,
      0x3f,
      0xab,
      0xce,
      0x25,
      0x8e,
      0xeb
    ] => Some((
      11,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa0, 0x04, 0x49, 0x85, 0xff, 0xbd, 0x70, 0x6e, 0xc8, 0x49, 0x8f, 0x0a, 0xac, 0x65, 0x5e, 0x34, 0x36, 0x9e,
            0xd5, 0xb6, 0x1b, 0x25, 0x0d, 0x3c, 0x63, 0x49, 0x04, 0xf9, 0xcf, 0x00, 0x3e, 0x7a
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
      0xa6,
      0x0f,
      0x1f,
      0x51,
      0xf7,
      0xe2,
      0x09,
      0x47,
      0xd1,
      0xa2,
      0x08,
      0x39,
      0x04,
      0x55,
      0x36,
      0x3f
    ] => Some((
      12,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf7, 0x23, 0x23, 0x17, 0x02, 0x67, 0x2b, 0x67, 0x1e, 0x55, 0xd5, 0xff, 0x28, 0x9d, 0xda, 0x89, 0xd6, 0x43,
            0x8a, 0x8a, 0xf1, 0xcd, 0xb4, 0x0e, 0x25, 0x07, 0xb5, 0x2e, 0xc6, 0xec, 0x07, 0x36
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
      0x6f,
      0x18,
      0xdc,
      0x62,
      0xb6,
      0x2a,
      0xc1,
      0x07,
      0x24,
      0xf0,
      0x51,
      0x5f,
      0x16,
      0x7f,
      0xdd,
      0xbe
    ] => Some((
      13,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf8, 0xe9, 0x87, 0x2e, 0xe9, 0x73, 0x60, 0x06, 0xb1, 0xfc, 0xf0, 0x7c, 0x8c, 0xa7, 0x62, 0xb4, 0x54, 0xd0,
            0x78, 0xa5, 0x93, 0x6f, 0xa3, 0x6f, 0xba, 0xb0, 0x12, 0x1b, 0xa2, 0x92, 0xf8, 0x89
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
      0x18,
      0xa1,
      0xae,
      0xba,
      0xe5,
      0x62,
      0x7f,
      0xe8,
      0xd9,
      0x5d,
      0x8e,
      0xa8,
      0x9c,
      0xd5,
      0xdd,
      0x73
    ] => Some((
      14,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x89, 0x2a, 0x56, 0x25, 0x14, 0x44, 0xea, 0x5c, 0xea, 0xca, 0x26, 0xa3, 0x8b, 0xb0, 0xdc, 0xca, 0x11, 0x3d,
            0xa6, 0x61, 0x19, 0xb6, 0x1b, 0xf3, 0x94, 0x1e, 0xdc, 0xa3, 0x3d, 0x22, 0xa8, 0x14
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
      0x87,
      0x87,
      0x55,
      0xd6,
      0x4d,
      0x41,
      0x46,
      0xd3,
      0x0f,
      0x39,
      0x0f,
      0xaa,
      0x7d,
      0x98,
      0x01,
      0x3c
    ] => Some((
      15,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x60, 0x06, 0xee, 0xf2, 0x44, 0xc8, 0x51, 0xb3, 0x5b, 0x00, 0x27, 0x0f, 0xff, 0x07, 0x30, 0xcf, 0xd4, 0xac,
            0x1e, 0x96, 0x46, 0x08, 0x6b, 0xfc, 0xf1, 0x4c, 0x81, 0x78, 0x1a, 0xb3, 0xf8, 0x66
          ]
        },
        argument_count: 2,
        result_kind: 3,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x71,
      0x02,
      0xdb,
      0x5a,
      0xa3,
      0x17,
      0x5e,
      0x94,
      0xb2,
      0x22,
      0x54,
      0x54,
      0x27,
      0x9d,
      0x51,
      0x81
    ] => Some((
      16,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x23, 0x3b, 0xce, 0x71, 0x8c, 0x00, 0x1d, 0xc0, 0xc8, 0xb3, 0xaf, 0x03, 0xc5, 0x9a, 0xd7, 0xc7, 0x89, 0x31,
            0xb0, 0xb2, 0xd1, 0x3b, 0x11, 0xaf, 0x6b, 0x41, 0x30, 0xe6, 0xb8, 0x0a, 0x11, 0x9a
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
      0x21,
      0xbe,
      0x38,
      0xc6,
      0x3a,
      0x60,
      0x28,
      0xf5,
      0x77,
      0x97,
      0xc4,
      0x8b,
      0xec,
      0x3c,
      0x63,
      0x86
    ] => Some((
      17,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcc, 0xf8, 0xd9, 0x4c, 0xe9, 0x1c, 0x7e, 0x29, 0x5a, 0x8e, 0x8f, 0x40, 0x4e, 0x90, 0xb1, 0x1f, 0x30, 0xd8,
            0xc4, 0x8d, 0xc3, 0xbf, 0x49, 0x20, 0x00, 0xbd, 0xf5, 0xae, 0x86, 0xa2, 0x4a, 0xd9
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
      0x09,
      0x6e,
      0x20,
      0xee,
      0x48,
      0xb8,
      0xa0,
      0x97,
      0x67,
      0x30,
      0x6a,
      0x7d,
      0x7d,
      0x88,
      0x23,
      0x0a
    ] => Some((
      18,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8d, 0xdc, 0x15, 0x76, 0x7e, 0x4a, 0xce, 0x47, 0xd5, 0x19, 0xf8, 0xfc, 0x54, 0x19, 0x93, 0x65, 0x52, 0xee,
            0x75, 0x47, 0x12, 0xa8, 0xb1, 0x1d, 0xdc, 0x2c, 0xf7, 0xf8, 0x25, 0x74, 0x27, 0x29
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
      0xe7,
      0xc4,
      0x1f,
      0xa3,
      0xbc,
      0xea,
      0x9f,
      0x36,
      0x78,
      0x5d,
      0x88,
      0x63,
      0x41,
      0x3b,
      0xfd,
      0xa2
    ] => Some((
      19,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x39, 0x84, 0xc5, 0xc3, 0x48, 0x13, 0x94, 0xca, 0x73, 0xc2, 0xd6, 0xbd, 0x9f, 0xbc, 0x8b, 0x18, 0x27, 0x95,
            0x26, 0x11, 0xf8, 0xd6, 0x84, 0x97, 0xca, 0x32, 0x7e, 0x16, 0xf3, 0x7d, 0xb0, 0x81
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
      0xf9,
      0xab,
      0x03,
      0x2d,
      0x70,
      0x1c,
      0x30,
      0x45,
      0xa1,
      0xa3,
      0x20,
      0xba,
      0xd6,
      0x8e,
      0x6a,
      0x22
    ] => Some((
      20,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xda, 0x85, 0xfc, 0x2a, 0x37, 0x5a, 0x9b, 0x20, 0x62, 0x79, 0x3c, 0xc3, 0x66, 0xd1, 0x43, 0xcf, 0xa8, 0x19,
            0x95, 0xe7, 0xfc, 0xcb, 0x01, 0xdc, 0xc2, 0xb6, 0x8d, 0x87, 0x8b, 0xca, 0xc8, 0x3a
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
      0x88,
      0x6f,
      0xbb,
      0xd0,
      0x75,
      0x61,
      0x9f,
      0x29,
      0xda,
      0x11,
      0x06,
      0x5a,
      0x5a,
      0x8e,
      0xde,
      0xe2
    ] => Some((
      21,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xff, 0x1c, 0x8e, 0xde, 0x84, 0x65, 0x88, 0x59, 0x23, 0x54, 0x5e, 0x19, 0xd9, 0xb8, 0xdc, 0xa2, 0xa6, 0x16,
            0xfa, 0xbc, 0x85, 0xfe, 0xb1, 0x1e, 0xfa, 0x99, 0x43, 0x24, 0xde, 0x26, 0x72, 0x00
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
      0x22,
      0x4c,
      0xc8,
      0xcd,
      0x94,
      0xb4,
      0x8d,
      0x18,
      0x2f,
      0xab,
      0xf3,
      0x1a,
      0xcc,
      0x31,
      0xe6,
      0xa6
    ] => Some((
      22,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa4, 0xf4, 0xe0, 0x14, 0xf7, 0x32, 0x26, 0x35, 0x1c, 0xd0, 0xd7, 0xfe, 0x36, 0xe8, 0xca, 0xc6, 0xd6, 0x5c,
            0xa2, 0x1f, 0x84, 0x76, 0xeb, 0x36, 0xa8, 0x4b, 0xc5, 0x7d, 0x71, 0xcf, 0x63, 0xcf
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
      0x0a,
      0x56,
      0x66,
      0x85,
      0x31,
      0x47,
      0x56,
      0x2e,
      0xa7,
      0x5e,
      0xa0,
      0xd6,
      0x2c,
      0x9f,
      0xdf,
      0xf4
    ] => Some((
      23,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9a, 0xf2, 0x6d, 0x85, 0x99, 0x52, 0xcd, 0x72, 0x9e, 0x5d, 0xae, 0x84, 0x71, 0xae, 0x8f, 0x54, 0x7e, 0x4f,
            0xab, 0x22, 0x75, 0xe2, 0x93, 0x9b, 0x3e, 0x5f, 0x87, 0x37, 0x9f, 0xa6, 0x94, 0x44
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
      0x90,
      0x4a,
      0xc1,
      0x75,
      0x38,
      0x39,
      0xe0,
      0x41,
      0xb5,
      0x58,
      0x6b,
      0x95,
      0x4a,
      0x1a,
      0xad,
      0xb3
    ] => Some((
      24,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7b, 0xa2, 0x24, 0xce, 0xf5, 0x71, 0x45, 0xdf, 0xb1, 0xeb, 0x44, 0x16, 0x9e, 0x3a, 0x39, 0x08, 0x57, 0x71,
            0x4e, 0x27, 0xd7, 0xce, 0xdc, 0xfa, 0xd4, 0xeb, 0x80, 0xb0, 0x36, 0x5d, 0x62, 0x2d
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
      0xd1,
      0x0e,
      0x47,
      0x1d,
      0xee,
      0x15,
      0x5d,
      0x31,
      0x4f,
      0xec,
      0x8a,
      0xa3,
      0xf9,
      0x67,
      0x5e,
      0x24
    ] => Some((
      25,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x50, 0x3f, 0xa8, 0xbe, 0x95, 0x54, 0x11, 0xea, 0xd3, 0x80, 0x16, 0x71, 0x8f, 0x97, 0x3b, 0x08, 0xdc, 0x2d,
            0xb7, 0x09, 0xd0, 0xf2, 0xba, 0x82, 0xd9, 0xf7, 0xf0, 0xd4, 0xa2, 0x21, 0xb9, 0x3a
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
      0x0c,
      0x0e,
      0xba,
      0xd8,
      0xb7,
      0xc6,
      0x68,
      0x76,
      0xc5,
      0x56,
      0x35,
      0xfa,
      0xa2,
      0xe4,
      0xda,
      0x84
    ] => Some((
      26,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x97, 0x62, 0xad, 0xbb, 0xa5, 0xa6, 0x61, 0xcf, 0x57, 0xa2, 0x66, 0x90, 0xcb, 0xfc, 0xa0, 0x6b, 0x03, 0x56,
            0xda, 0xf5, 0xe7, 0x1c, 0x35, 0x09, 0xc1, 0x0d, 0x56, 0x0f, 0xd6, 0x39, 0x58, 0xb2
          ]
        },
        argument_count: 10,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x25,
      0x35,
      0xb2,
      0x5e,
      0x6f,
      0xe5,
      0xf9,
      0x9f,
      0x8a,
      0xc6,
      0xf0,
      0x79,
      0x86,
      0x5b,
      0xe1,
      0xb6
    ] => Some((
      27,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x57, 0x99, 0x9c, 0x1d, 0x7e, 0x21, 0xdd, 0x45, 0xae, 0xcd, 0x52, 0x5a, 0xb8, 0xc9, 0x4d, 0x48, 0x9f, 0xe8,
            0x33, 0x92, 0x76, 0x41, 0xd8, 0x7e, 0xc5, 0x05, 0x36, 0x63, 0x03, 0xd9, 0xcd, 0x8e
          ]
        },
        argument_count: 7,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x7d,
      0x0a,
      0xfd,
      0xaf,
      0xd9,
      0xa5,
      0x86,
      0x8e,
      0xbf,
      0x04,
      0x5b,
      0x25,
      0x4b,
      0x91,
      0xad,
      0x83
    ] => Some((
      28,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6a, 0x5c, 0x02, 0xa4, 0x2d, 0x7c, 0xa1, 0x26, 0x39, 0xb5, 0x9e, 0xe4, 0x5c, 0x8e, 0x99, 0x03, 0xea, 0xcf,
            0x94, 0x92, 0x38, 0xa0, 0x05, 0x63, 0xe5, 0x44, 0x8b, 0xa1, 0xf0, 0x29, 0x13, 0xc6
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
      0xb4,
      0xdb,
      0x93,
      0xc8,
      0xd1,
      0xea,
      0xc8,
      0x09,
      0x38,
      0xf7,
      0xa3,
      0x40,
      0x4d,
      0x81,
      0xe9,
      0x37
    ] => Some((
      29,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfa, 0xb9, 0x02, 0xec, 0xbf, 0x17, 0xa9, 0xca, 0x0c, 0x17, 0xf8, 0xa1, 0x83, 0x81, 0x4a, 0x91, 0x03, 0x6c,
            0x24, 0xfd, 0x03, 0xff, 0xd1, 0xab, 0xd1, 0x94, 0xea, 0x17, 0x81, 0xb9, 0xd9, 0xd7
          ]
        },
        argument_count: 8,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xb0,
      0x37,
      0xf0,
      0x05,
      0xf6,
      0xc6,
      0xba,
      0xdc,
      0x39,
      0xbb,
      0x2e,
      0x66,
      0x1b,
      0xbf,
      0x7c,
      0x85
    ] => Some((
      30,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa2, 0x53, 0x83, 0x71, 0xeb, 0x5a, 0xf3, 0xe6, 0xdf, 0x59, 0x4b, 0x00, 0xf6, 0xbc, 0xdb, 0x25, 0xe7, 0xd9,
            0x12, 0x70, 0x74, 0x58, 0x15, 0x41, 0x87, 0x7b, 0x52, 0xf0, 0xde, 0x00, 0x8a, 0x47
          ]
        },
        argument_count: 9,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x1f,
      0xa4,
      0xa3,
      0xb5,
      0x5d,
      0xcf,
      0x82,
      0x44,
      0xe5,
      0x5a,
      0x6f,
      0x71,
      0xea,
      0x07,
      0x6a,
      0x4e
    ] => Some((
      31,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf1, 0x75, 0x2b, 0xf0, 0x77, 0xf7, 0x21, 0xaa, 0x6f, 0x79, 0xc2, 0x03, 0x4a, 0x79, 0x7a, 0xca, 0xb1, 0xae,
            0x18, 0x52, 0x66, 0x61, 0xec, 0x8e, 0x9d, 0x33, 0x86, 0xfa, 0x0c, 0x08, 0x94, 0xdb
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
    0 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::application::network::lobby_client::LobbyRequestCallback::dtor_d008b05ce9(
        receiver as *mut crate::native::application::network::lobby_client::LobbyRequestCallback,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::application::network::lobby_client::LobbyRequestCallback::report_error_a03f77a815(
        receiver as *mut crate::native::application::network::lobby_client::LobbyRequestCallback,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::application::network::lobby_client::LobbyStatusCode
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::application::network::LogoutCallbackInterface::on_logout_aaf5ef3508(
        receiver as *mut crate::native::application::network::LogoutCallbackInterface,
        context,
        (check(args, 0, 11, 8)?)
          as *mut crate::native::application::network::logout_callback_interface_members::LogoutParams
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    3 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::application::network::ZoneClient::send_packet_e518dca0fd(
        receiver as *mut crate::native::application::network::ZoneClient,
        context,
        (check(args, 0, 11, 8)?) as isize,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 5, 32)?) as u32,
        (check_bool(args, 3)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    4 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::application::network::ZoneLoginCallbackInterface::on_zone_login_1db594fa2b(
        receiver as *mut crate::native::application::network::ZoneLoginCallbackInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    5 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ActionManager::assign_blue_mage_action_to_slot_a63edad403(
        receiver as *mut crate::native::client::game::ActionManager,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    6 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ActionManager::auto_face_target_position_188bb0d426(
        receiver as *mut crate::native::client::game::ActionManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::interop::framework::Vector3,
        (check(args, 1, 7, 64)?) as u64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    7 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ActionManager::can_use_action_on_target_f8d74cc5fc(
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::game::object::GameObject
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    8 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ActionManager::get_action_in_range_or_lo_s_35af922e13(
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::game::object::GameObject,
        (check(args, 2, 11, 8)?) as *mut crate::native::client::game::object::GameObject
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    9 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ActionManager::get_action_range_c47af653cb(context, (check(args, 0, 5, 32)?) as u32)
        .map(|result| value(VALUE_F32, result.to_bits() as u64))
        .map_err(status)
    }
    10 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ActionManager::get_active_blue_mage_action_in_slot_e42761e8d1(
        receiver as *mut crate::native::client::game::ActionManager,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    11 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ActionManager::get_adjusted_action_id_21fb2f3969(
        receiver as *mut crate::native::client::game::ActionManager,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    12 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ActionManager::get_current_charges_a60f1f51f7(
        receiver as *mut crate::native::client::game::ActionManager,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    13 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ActionManager::get_extra_param_for_summon_action_6f18dc62b6(
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    14 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ActionManager::get_ground_position_for_cursor_18a1aebae5(
        receiver as *mut crate::native::client::game::ActionManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::interop::framework::Vector3
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    15 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ActionManager::get_max_charges_878755d64d(
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    16 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ActionManager::get_recast_group_7102db5aa3(
        receiver as *mut crate::native::client::game::ActionManager,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    17 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ActionManager::get_recast_group_detail_21be38c63a(
        receiver as *mut crate::native::client::game::ActionManager,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    18 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ActionManager::get_recast_time_for_group_096e20ee48(
        receiver as *mut crate::native::client::game::ActionManager,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    19 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::ActionManager::instance_e7c41fa3bc(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    20 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ActionManager::on_cast_cancelled_f9ab032d70(
        receiver as *mut crate::native::client::game::ActionManager,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    21 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ActionManager::set_blue_mage_actions_886fbbd075(
        receiver as *mut crate::native::client::game::ActionManager,
        context,
        (check(args, 0, 11, 8)?) as *mut u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    22 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ActionManager::swap_blue_mage_action_slots_224cc8cd94(
        receiver as *mut crate::native::client::game::ActionManager,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    23 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ActionManager::update_0a56668531(
        receiver as *mut crate::native::client::game::ActionManager,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    24 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::BGMSystem::instance_904ac17538(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    25 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::BGMSystem::reset_bgm_d10e471dee(
        receiver as *mut crate::native::client::game::BGMSystem,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    26 => {
      if args.len() != 10 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::BGMSystem::set_bgm_0c0ebad8b7(
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 1, 8)?) as u8,
        (check_bool(args, 3)?) as u8,
        (check(args, 4, 5, 32)?) as u32,
        (check(args, 5, 5, 32)?) as u32,
        (check(args, 6, 5, 32)?) as u32,
        (check(args, 7, 1, 8)?) as u8,
        (check(args, 8, 1, 8)?) as u8,
        f32::from_bits((check(args, 9, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    27 => {
      if args.len() != 7 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::BattleLog::add_log_message_2535b25e6f(
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::game::character::BattleChara,
        (check(args, 2, 6, 32)?) as i32,
        (check(args, 3, 6, 32)?) as i32,
        (check(args, 4, 6, 32)?) as i32,
        (check(args, 5, 6, 32)?) as i32,
        f32::from_bits((check(args, 6, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    28 => {
      if args.len() != 6 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::BattleLog::add_log_message3_params_7d0afdafd9(
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::game::character::BattleChara,
        (check(args, 2, 6, 32)?) as i32,
        (check(args, 3, 6, 32)?) as i32,
        (check(args, 4, 6, 32)?) as i32,
        f32::from_bits((check(args, 5, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    29 => {
      if args.len() != 8 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::BattleLog::add_to_screen_log_with_log_message_id_b4db93c8d1(
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::character::BattleChara,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::game::character::BattleChara,
        (check(args, 2, 6, 32)?) as i32,
        (check(args, 3, 1, 8)?) as u8,
        (check(args, 4, 5, 32)?) as u32,
        (check(args, 5, 6, 32)?) as i32,
        (check(args, 6, 6, 32)?) as i32,
        (check(args, 7, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    30 => {
      if args.len() != 9 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::BattleLog::add_to_screen_log_with_screen_log_kind_b037f005f6(
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::character::BattleChara,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::game::character::BattleChara,
        (check(args, 2, 6, 32)?) as i32,
        (check(args, 3, 1, 8)?) as u8,
        (check(args, 4, 1, 8)?) as u8,
        (check(args, 5, 5, 32)?) as u32,
        (check(args, 6, 6, 32)?) as i32,
        (check(args, 7, 6, 32)?) as i32,
        (check(args, 8, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    31 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::CSBonusManager::instance_1fa4a3b55d(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
