use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x79,
      0x21,
      0x58,
      0x54,
      0xf1,
      0x3b,
      0x23,
      0x23,
      0xb2,
      0xd7,
      0xb4,
      0x95,
      0x6f,
      0x38,
      0xa5,
      0x99
    ] => Some((
      1824,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x41, 0x71, 0xa9, 0xff, 0x9c, 0x4f, 0xb2, 0xcd, 0xe3, 0x9d, 0x70, 0xe0, 0xe9, 0xb9, 0x64, 0xfd, 0x88, 0xcc,
            0x32, 0x25, 0xd4, 0x95, 0x12, 0x8a, 0xd0, 0x2f, 0x86, 0x49, 0x5f, 0x02, 0x46, 0xf9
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
      0xbc,
      0xbc,
      0x03,
      0xea,
      0x2d,
      0xf8,
      0x1b,
      0xe9,
      0x7d,
      0xf8,
      0x0a,
      0x05,
      0xf8,
      0x99,
      0x49,
      0x20
    ] => Some((
      1825,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc9, 0xf1, 0x6c, 0x97, 0xa6, 0xbc, 0xda, 0x06, 0x59, 0xee, 0x1d, 0xd7, 0x64, 0x71, 0x54, 0x05, 0x06, 0x29,
            0x87, 0x0a, 0x00, 0xaf, 0x91, 0x05, 0x54, 0x98, 0x33, 0x6d, 0xd3, 0x8b, 0x5f, 0x13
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
      0xd1,
      0x60,
      0x12,
      0xd9,
      0x2e,
      0x20,
      0x59,
      0x1a,
      0x4a,
      0x4d,
      0xd1,
      0x18,
      0xdf,
      0x05,
      0x83,
      0x39
    ] => Some((
      1826,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x15, 0xda, 0xe4, 0xae, 0x44, 0xd6, 0x63, 0x2d, 0xfd, 0xfd, 0x2d, 0xb5, 0x6b, 0xbb, 0x35, 0xa2, 0xa9, 0x5e,
            0x3f, 0xa7, 0xb3, 0x3b, 0xb8, 0x7e, 0x5c, 0x6e, 0xa2, 0x15, 0x9b, 0x5a, 0xce, 0x87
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
      0x6f,
      0x56,
      0x87,
      0x00,
      0x77,
      0xce,
      0x31,
      0x32,
      0x02,
      0x4c,
      0xf5,
      0x9c,
      0x31,
      0x5b,
      0x1c,
      0x2c
    ] => Some((
      1827,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9b, 0xf7, 0xaa, 0x2e, 0x5f, 0x83, 0xc1, 0xbb, 0x16, 0x4b, 0x47, 0xe7, 0x2a, 0xfc, 0xe7, 0xa1, 0x2b, 0x70,
            0x53, 0xd9, 0x2a, 0x5e, 0x70, 0x89, 0x30, 0x26, 0x32, 0x3c, 0x29, 0xa3, 0xe4, 0x3f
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
      0x20,
      0xb7,
      0x8a,
      0x31,
      0xba,
      0xbb,
      0x69,
      0xb0,
      0x31,
      0xae,
      0x36,
      0x6b,
      0xe4,
      0xd6,
      0xad,
      0xc2
    ] => Some((
      1828,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x03, 0x89, 0xe1, 0xb0, 0x7b, 0x0d, 0x30, 0x40, 0x75, 0xbf, 0xf9, 0x31, 0x32, 0x19, 0x84, 0xbe, 0xb4, 0x83,
            0x91, 0x2b, 0x50, 0x0a, 0xc3, 0xbf, 0xc7, 0x4c, 0x5b, 0xfe, 0x5a, 0x53, 0x47, 0x67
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
      0x04,
      0xa1,
      0xe5,
      0x0a,
      0xa2,
      0x70,
      0xbd,
      0x40,
      0x50,
      0xd7,
      0x7d,
      0xcd,
      0xbc,
      0xb3,
      0xfa,
      0xe0
    ] => Some((
      1829,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x16, 0x15, 0x7d, 0x27, 0x89, 0x2c, 0x17, 0x5e, 0xc1, 0xa4, 0x65, 0xb3, 0xb2, 0x35, 0x87, 0x1e, 0xcc, 0x7c,
            0xb2, 0x92, 0x97, 0x0c, 0xf1, 0x8d, 0xbc, 0x75, 0x23, 0x86, 0x23, 0x75, 0xb1, 0x92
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
      0x08,
      0x98,
      0xca,
      0x7c,
      0x1c,
      0xe9,
      0x6e,
      0x33,
      0x86,
      0x7c,
      0x22,
      0xf1,
      0xdf,
      0xd3,
      0xeb,
      0x1c
    ] => Some((
      1830,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf7, 0x02, 0x3b, 0x03, 0xee, 0x64, 0x38, 0xaa, 0x25, 0xfe, 0x00, 0x94, 0x6e, 0xf1, 0xfb, 0x48, 0x20, 0xa3,
            0xa8, 0x95, 0xff, 0x40, 0xb2, 0xa2, 0xe0, 0xe6, 0xbf, 0x63, 0xea, 0xfc, 0x13, 0x6e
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
      0xf7,
      0x93,
      0x99,
      0xd9,
      0x1c,
      0x04,
      0x98,
      0xbd,
      0xa5,
      0x2a,
      0x42,
      0x21,
      0xdb,
      0xa8,
      0x72,
      0x55
    ] => Some((
      1831,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x78, 0x27, 0xaa, 0x00, 0x80, 0x53, 0x2c, 0xec, 0xb7, 0x48, 0x38, 0x99, 0x4e, 0x3e, 0x17, 0x0b, 0x05, 0x0e,
            0x1c, 0x35, 0x8a, 0xa1, 0x13, 0x57, 0x6c, 0xc6, 0xe5, 0x69, 0x22, 0x41, 0x27, 0x90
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
      0xdb,
      0x17,
      0xa9,
      0xc4,
      0x15,
      0xa9,
      0xab,
      0xed,
      0x86,
      0x30,
      0x20,
      0x55,
      0xa3,
      0xbb,
      0x15,
      0x0c
    ] => Some((
      1832,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe8, 0x7f, 0x78, 0xb7, 0xe2, 0x2c, 0xd1, 0x6e, 0x78, 0x2f, 0xa9, 0xd5, 0xd6, 0x08, 0xbd, 0x9d, 0x69, 0x57,
            0xfa, 0x04, 0x17, 0x4f, 0x48, 0xb3, 0xe6, 0xaa, 0xf4, 0x0f, 0x0c, 0x7b, 0xa4, 0x29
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
      0x26,
      0x49,
      0xfa,
      0x75,
      0x4f,
      0x9d,
      0x00,
      0x59,
      0x34,
      0x61,
      0xb5,
      0xd8,
      0x56,
      0x2b,
      0x4c,
      0x43
    ] => Some((
      1833,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa8, 0x63, 0xfb, 0xee, 0xa6, 0x3a, 0x2a, 0xdc, 0x71, 0x83, 0xc0, 0xee, 0x5c, 0x5b, 0x48, 0x51, 0xa3, 0x0f,
            0x25, 0x23, 0x24, 0xb3, 0xc2, 0x34, 0xbe, 0xba, 0x19, 0xcd, 0xe2, 0x08, 0x09, 0x19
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
      0xba,
      0x7b,
      0xdb,
      0xd7,
      0xe9,
      0x53,
      0x0a,
      0x1e,
      0x73,
      0x37,
      0xce,
      0x41,
      0x05,
      0xcb,
      0x70,
      0xc9
    ] => Some((
      1834,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2f, 0x4a, 0xc1, 0x59, 0x0f, 0xd7, 0xc2, 0xde, 0x61, 0x51, 0x13, 0xc6, 0x68, 0xf3, 0xb6, 0xe8, 0xd5, 0xa7,
            0xdf, 0xab, 0xf6, 0xb7, 0x80, 0x86, 0xbb, 0x26, 0xeb, 0xba, 0x77, 0x86, 0xdc, 0x2c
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
      0x40,
      0xae,
      0x59,
      0xfb,
      0x2b,
      0xa9,
      0xff,
      0xbc,
      0x4b,
      0x77,
      0xf3,
      0x59,
      0x01,
      0xea,
      0xe5,
      0x81
    ] => Some((
      1835,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x81, 0xd6, 0x36, 0xae, 0x88, 0x2e, 0x31, 0x18, 0x16, 0x89, 0xa8, 0xc4, 0x4c, 0xeb, 0xca, 0x03, 0x35, 0xe3,
            0x85, 0x9b, 0xd2, 0xc2, 0x9c, 0x42, 0xee, 0xcf, 0xdf, 0x21, 0xd8, 0x3a, 0x96, 0xf8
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
      0x3b,
      0xee,
      0xd5,
      0x6b,
      0xaa,
      0xbe,
      0x2e,
      0x00,
      0xda,
      0xc0,
      0x4d,
      0x9a,
      0x8a,
      0x57,
      0xf5,
      0xec
    ] => Some((
      1836,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6d, 0x5f, 0x1b, 0x2b, 0xe9, 0x63, 0x17, 0xee, 0x64, 0x24, 0x79, 0x70, 0xfb, 0xd3, 0xe0, 0xdd, 0xd7, 0xaa,
            0x2e, 0x0d, 0xf2, 0xbd, 0x6b, 0x0c, 0xb3, 0x45, 0x4d, 0x1d, 0xc7, 0x67, 0x06, 0x1e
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
      0xb0,
      0x80,
      0xe3,
      0xe0,
      0xb2,
      0x86,
      0x45,
      0xa1,
      0x58,
      0xb5,
      0x7f,
      0xa7,
      0xba,
      0x26,
      0x11,
      0x07
    ] => Some((
      1837,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x67, 0x60, 0xed, 0x01, 0x65, 0x5c, 0xe1, 0xfa, 0x45, 0xc4, 0xb3, 0xf7, 0x14, 0x8f, 0x01, 0x28, 0x53, 0xc2,
            0xb0, 0x01, 0xcb, 0x12, 0x21, 0x51, 0xc9, 0xea, 0x7f, 0x66, 0x3d, 0xa2, 0x0f, 0xb1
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
      0xb9,
      0x54,
      0x4e,
      0x60,
      0xc1,
      0xcb,
      0xd2,
      0x6d,
      0xfe,
      0x42,
      0x1f,
      0x27,
      0x8f,
      0xc0,
      0xe9,
      0x8a
    ] => Some((
      1838,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xda, 0x7a, 0xf7, 0x74, 0x52, 0x19, 0x6c, 0xff, 0x51, 0xa3, 0xf7, 0xd8, 0x4f, 0x6d, 0xd2, 0x6b, 0x4c, 0x10,
            0xfb, 0x43, 0xea, 0x9f, 0x71, 0x85, 0x93, 0x65, 0xb3, 0xd4, 0x2b, 0xac, 0x4e, 0x84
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
      0x94,
      0x27,
      0x67,
      0xfc,
      0xd6,
      0x90,
      0xf6,
      0x52,
      0x9c,
      0xc5,
      0xa2,
      0x6d,
      0x55,
      0x87,
      0x04,
      0x28
    ] => Some((
      1839,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3e, 0x20, 0x9d, 0x52, 0xeb, 0xc6, 0x4f, 0x86, 0x52, 0xaa, 0xc7, 0x82, 0x4a, 0x18, 0x40, 0x4f, 0x5f, 0x08,
            0x46, 0x64, 0xb7, 0x85, 0x3c, 0x34, 0x1f, 0x90, 0x10, 0x72, 0x18, 0xe4, 0xf3, 0x02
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
      0x00,
      0xfb,
      0x7f,
      0x9d,
      0x1b,
      0x4e,
      0xb6,
      0x61,
      0x3f,
      0x3f,
      0xcf,
      0x30,
      0x15,
      0x15,
      0xe3,
      0x11
    ] => Some((
      1840,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc1, 0x40, 0x09, 0xc2, 0xb4, 0x8b, 0x5a, 0x67, 0x5d, 0xf5, 0xa6, 0x88, 0x1c, 0xc9, 0xc0, 0x7e, 0xf1, 0xcd,
            0x10, 0x95, 0xf9, 0xca, 0x4e, 0xf4, 0xd3, 0xc4, 0x2f, 0x73, 0xa0, 0x3e, 0x6f, 0x0a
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
      0x46,
      0xca,
      0x71,
      0x9c,
      0xd9,
      0x05,
      0x72,
      0xbd,
      0xee,
      0xe7,
      0x66,
      0x70,
      0xcc,
      0x3f,
      0xb1,
      0xc8
    ] => Some((
      1841,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x44, 0x8a, 0xd9, 0xf5, 0x60, 0xdc, 0xf2, 0xda, 0x3c, 0x88, 0xf9, 0xdd, 0x35, 0x88, 0x19, 0xcf, 0x2b, 0xff,
            0x32, 0x3b, 0x5d, 0x3d, 0x33, 0x2d, 0x53, 0x3e, 0x42, 0x02, 0x90, 0x42, 0xac, 0x3a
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
      0xe1,
      0xe5,
      0x10,
      0x58,
      0x28,
      0xa0,
      0x69,
      0xa4,
      0x7c,
      0x57,
      0xc0,
      0x0a,
      0x2e,
      0xd6,
      0xf0,
      0x62
    ] => Some((
      1842,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x05, 0x97, 0xac, 0xe2, 0x7c, 0x3e, 0x60, 0x11, 0xc5, 0x2d, 0x6f, 0xc4, 0xb5, 0xeb, 0x80, 0x52, 0xa7, 0xf4,
            0x3c, 0xce, 0xb3, 0x31, 0xac, 0x86, 0xc0, 0x7f, 0xbe, 0xa4, 0x52, 0x68, 0x48, 0xa6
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
      0x26,
      0xcb,
      0xa9,
      0x08,
      0xbb,
      0x13,
      0xd5,
      0xc2,
      0x09,
      0xf7,
      0xd8,
      0x2f,
      0x9b,
      0x9f,
      0x9b,
      0xe9
    ] => Some((
      1843,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa9, 0xf2, 0x1e, 0xec, 0xda, 0x76, 0xc3, 0x82, 0x90, 0x76, 0x98, 0x79, 0xba, 0x3d, 0x7d, 0x03, 0x45, 0xe8,
            0xd9, 0x5c, 0x22, 0x45, 0x4f, 0x41, 0xf8, 0x64, 0x91, 0xb1, 0x6c, 0x70, 0x92, 0x3d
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
      0xfc,
      0x1a,
      0xcb,
      0x3b,
      0x8f,
      0x9d,
      0x6a,
      0xb9,
      0x1e,
      0x8e,
      0x95,
      0x4c,
      0xc2,
      0x25,
      0x64,
      0x89
    ] => Some((
      1844,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x33, 0x56, 0xcb, 0x46, 0x6d, 0xbc, 0xd3, 0x88, 0x6c, 0xd2, 0xc8, 0x9c, 0x72, 0xaa, 0xf7, 0x22, 0x6e, 0xc7,
            0x68, 0xb3, 0x46, 0x93, 0x25, 0x2d, 0xa6, 0x4d, 0xb3, 0x63, 0x31, 0xd7, 0xaf, 0xa9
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
      0x2c,
      0x52,
      0x9c,
      0xdf,
      0x9b,
      0x73,
      0x9a,
      0x4e,
      0x9b,
      0x33,
      0xdd,
      0x34,
      0x9a,
      0x63,
      0xa2,
      0xf2
    ] => Some((
      1845,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x40, 0xbc, 0x63, 0x8c, 0xfc, 0x20, 0x6e, 0xd9, 0x7e, 0x19, 0xbf, 0x2c, 0xcc, 0x8c, 0x08, 0xa5, 0x90, 0xfb,
            0x3a, 0xb6, 0x05, 0xe2, 0x6f, 0x3b, 0x82, 0x51, 0xa8, 0x10, 0xa3, 0xcc, 0xf8, 0x45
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
      0x6c,
      0xe1,
      0x79,
      0xaf,
      0x78,
      0x9f,
      0xe7,
      0x6b,
      0x5f,
      0x11,
      0x0e,
      0x09,
      0x10,
      0xf2,
      0x00,
      0xde
    ] => Some((
      1846,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb2, 0x12, 0x41, 0x5f, 0x3d, 0xf2, 0xfc, 0xca, 0xe3, 0x52, 0x86, 0x16, 0xfd, 0xe7, 0xbc, 0x29, 0x06, 0xe9,
            0x98, 0xb0, 0x14, 0x91, 0x71, 0xaa, 0x27, 0x3a, 0xe1, 0xf4, 0xaf, 0x02, 0xfd, 0xa3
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
      0xb4,
      0xf4,
      0x34,
      0x8a,
      0xf7,
      0x95,
      0x50,
      0xd1,
      0xcb,
      0xcd,
      0x9c,
      0x66,
      0x98,
      0xa6,
      0x99,
      0x21
    ] => Some((
      1847,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6d, 0xc1, 0x2f, 0x53, 0xa9, 0xbe, 0x87, 0x62, 0x58, 0x64, 0xf3, 0x18, 0x8c, 0x0d, 0xef, 0x7f, 0xc4, 0x09,
            0x56, 0xa6, 0x20, 0xd2, 0x6d, 0xcd, 0x6b, 0x28, 0xa7, 0x94, 0x8e, 0x59, 0x2d, 0x5a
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
      0x73,
      0xc4,
      0x3d,
      0xec,
      0x54,
      0x72,
      0x55,
      0x6e,
      0xaf,
      0x19,
      0x6e,
      0x18,
      0x95,
      0xb6,
      0x94,
      0x94
    ] => Some((
      1848,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x73, 0x6f, 0x56, 0xf2, 0x9a, 0x7f, 0x77, 0x5f, 0x15, 0x99, 0x18, 0x74, 0xa9, 0xe9, 0xe5, 0xc0, 0xfa, 0xfb,
            0xc0, 0x9f, 0x5b, 0xc7, 0x3c, 0x47, 0x80, 0xb9, 0xcc, 0x79, 0x84, 0xb9, 0x2e, 0x17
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
      0xe4,
      0x22,
      0x33,
      0xa3,
      0xf1,
      0x9a,
      0x73,
      0xc3,
      0xdd,
      0xb7,
      0xa0,
      0x27,
      0xfe,
      0x0f,
      0x58,
      0x0f
    ] => Some((
      1849,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0e, 0x68, 0x09, 0x02, 0xeb, 0xd4, 0x9e, 0x8e, 0x46, 0x0b, 0x70, 0xe5, 0x5f, 0x06, 0x4f, 0x12, 0x07, 0x8b,
            0x7a, 0xd3, 0x3a, 0xbd, 0xc9, 0x4b, 0x48, 0x16, 0xca, 0x83, 0x78, 0x93, 0x3a, 0x7c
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
      0x4c,
      0xbd,
      0xf9,
      0xb3,
      0xa2,
      0x9b,
      0xf6,
      0xdc,
      0x0e,
      0x37,
      0xf5,
      0x51,
      0xea,
      0x8a,
      0xb9,
      0x93
    ] => Some((
      1850,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc3, 0x41, 0x22, 0x9c, 0xc7, 0x6b, 0x45, 0xe4, 0xad, 0x24, 0xb8, 0xba, 0xf1, 0x18, 0x57, 0xa1, 0xe0, 0x67,
            0x94, 0x5b, 0x98, 0x49, 0x98, 0x19, 0xc5, 0x4a, 0x63, 0x26, 0x9d, 0xe5, 0xff, 0x40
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
      0xc2,
      0x77,
      0x54,
      0x43,
      0x15,
      0xe4,
      0x03,
      0xac,
      0x1d,
      0x16,
      0x0a,
      0x8e,
      0xa1,
      0xf9,
      0x87,
      0x1c
    ] => Some((
      1851,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xea, 0x38, 0xae, 0x71, 0x46, 0xa2, 0xcd, 0x12, 0x6c, 0xe9, 0x2e, 0x62, 0xce, 0x50, 0x38, 0xb0, 0x8a, 0x01,
            0x12, 0xa2, 0x61, 0xa5, 0x0b, 0x06, 0x1c, 0xae, 0xef, 0xb5, 0xe1, 0x30, 0xb4, 0x8f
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
      0x67,
      0xed,
      0xc8,
      0x08,
      0xc6,
      0x34,
      0x03,
      0xf1,
      0x94,
      0xbb,
      0x34,
      0x8d,
      0x17,
      0x36,
      0x7a,
      0xe3
    ] => Some((
      1852,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x61, 0x2a, 0x49, 0xac, 0xbb, 0x5f, 0x46, 0x17, 0x1f, 0x04, 0x15, 0x98, 0x69, 0xe2, 0xef, 0xdd, 0xe4, 0xf9,
            0xc9, 0xf7, 0x3e, 0x47, 0xbc, 0xbe, 0x7f, 0x48, 0x1b, 0x78, 0xb7, 0x8c, 0x0e, 0xea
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
      0xaa,
      0x82,
      0xf2,
      0x86,
      0xf6,
      0xc1,
      0x2b,
      0xbb,
      0x3c,
      0x20,
      0x83,
      0x8e,
      0xe2,
      0xf6,
      0x0e,
      0xc9
    ] => Some((
      1853,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1b, 0xef, 0xf0, 0x18, 0xe3, 0x31, 0xf8, 0x69, 0x67, 0x32, 0x27, 0xd1, 0x0a, 0x10, 0xf8, 0xc8, 0xb0, 0xf4,
            0x74, 0xda, 0xed, 0xe3, 0x66, 0x8f, 0x0c, 0xf9, 0xaa, 0x08, 0x4a, 0x2e, 0xc0, 0x6d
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
      0x07,
      0x1a,
      0x16,
      0x77,
      0xc8,
      0xf9,
      0x34,
      0xad,
      0x21,
      0xc1,
      0x84,
      0x2d,
      0xf2,
      0x60,
      0x22,
      0xdc
    ] => Some((
      1854,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbd, 0xc6, 0x14, 0xbd, 0xf2, 0x63, 0x2e, 0x6f, 0xf0, 0xd6, 0x90, 0xd0, 0xff, 0x27, 0x1c, 0xe3, 0x2a, 0x66,
            0x46, 0x9f, 0x13, 0xf9, 0x95, 0xf2, 0xac, 0xeb, 0x65, 0x20, 0x29, 0xa7, 0x94, 0xfe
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
      0x5d,
      0x2b,
      0x7a,
      0xf1,
      0xa1,
      0xc5,
      0xeb,
      0xee,
      0x93,
      0x91,
      0x11,
      0xab,
      0x3d,
      0x92,
      0x72,
      0x75
    ] => Some((
      1855,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5a, 0xd0, 0xc4, 0x6f, 0x00, 0x32, 0x86, 0x7a, 0x3b, 0xb0, 0x33, 0xb5, 0x59, 0x9c, 0x3e, 0xb1, 0xd2, 0x9b,
            0x87, 0x11, 0x9f, 0xeb, 0x7d, 0x51, 0x14, 0xa3, 0xaa, 0x13, 0x26, 0x80, 0x07, 0xf7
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
    1824 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::EmoteHistoryModule::is_unseen_79215854f1(
        receiver as *mut crate::native::client::ui::misc::EmoteHistoryModule,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1825 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::EmoteHistoryModule::remove_from_history_bcbc03ea2d(
        receiver as *mut crate::native::client::ui::misc::EmoteHistoryModule,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1826 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::EmoteHistoryModule::set_favorite_d16012d92e(
        receiver as *mut crate::native::client::ui::misc::EmoteHistoryModule,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1827 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::EmoteHistoryModule::set_seen_6f56870077(
        receiver as *mut crate::native::client::ui::misc::EmoteHistoryModule,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1828 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::EmoteHistoryModule::swap_favorites_20b78a31ba(
        receiver as *mut crate::native::client::ui::misc::EmoteHistoryModule,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1829 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::ExtraCommandHelper::can_execute_extra_command_04a1e50aa2(
        receiver as *mut crate::native::client::ui::misc::ExtraCommandHelper,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1830 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::ExtraCommandHelper::execute_extra_command_0898ca7c1c(
        receiver as *mut crate::native::client::ui::misc::ExtraCommandHelper,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1831 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::GoldSaucerModule::add_unseen_card_f79399d91c(
        receiver as *mut crate::native::client::ui::misc::GoldSaucerModule,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1832 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::GoldSaucerModule::get_deck_db17a9c415(
        receiver as *mut crate::native::client::ui::misc::GoldSaucerModule,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1833 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::GoldSaucerModule::get_hotbar_minion_2649fa754f(
        receiver as *mut crate::native::client::ui::misc::GoldSaucerModule,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    1834 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::GoldSaucerModule::is_unseen_card_ba7bdbd7e9(
        receiver as *mut crate::native::client::ui::misc::GoldSaucerModule,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1835 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::GoldSaucerModule::remove_unseen_card_40ae59fb2b(
        receiver as *mut crate::native::client::ui::misc::GoldSaucerModule,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1836 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::GoldSaucerModule::set_deck_card_3beed56baa(
        receiver as *mut crate::native::client::ui::misc::GoldSaucerModule,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1837 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::GoldSaucerModule::set_hotbar_minion_b080e3e0b2(
        receiver as *mut crate::native::client::ui::misc::GoldSaucerModule,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1838 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::HelperInterface::on_login_b9544e60c1(
        receiver as *mut crate::native::client::ui::misc::HelperInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1839 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::HelperInterface::on_logout_942767fcd6(
        receiver as *mut crate::native::client::ui::misc::HelperInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1840 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::HelperInterface::update_00fb7f9d1b(
        receiver as *mut crate::native::client::ui::misc::HelperInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1841 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::ui::misc::HudLayoutAddon::get_array_pointer_46ca719cd9(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    1842 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::HudLayoutAddon::get_length_e1e5105828(context)
        .map(|result| value(6, result as u64))
        .map_err(status)
    }
    1843 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::ItemContextCustomizeModule::reset_all_26cba908bb(
        receiver as *mut crate::native::client::ui::misc::ItemContextCustomizeModule,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1844 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::ItemFinderModule::is_retainer_current_fc1acb3b8f(
        receiver as *mut crate::native::client::ui::misc::ItemFinderModule,
        context,
        (check(args, 0, 7, 64)?) as u64
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1845 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::ItemFinderModule::search_for_item_2c529cdf9b(
        receiver as *mut crate::native::client::ui::misc::ItemFinderModule,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1846 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::ItemOrderModule::get_active_retainer_sorter_6ce179af78(
        receiver as *mut crate::native::client::ui::misc::ItemOrderModule,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1847 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::MinionListModule::add_to_favorites_b4f4348af7(
        receiver as *mut crate::native::client::ui::misc::MinionListModule,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1848 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::MinionListModule::add_to_unseen_companions_73c43dec54(
        receiver as *mut crate::native::client::ui::misc::MinionListModule,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1849 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::MinionListModule::has_any_favorites_e42233a3f1(
        receiver as *mut crate::native::client::ui::misc::MinionListModule,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1850 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::MinionListModule::has_free_favorite_slots_4cbdf9b3a2(
        receiver as *mut crate::native::client::ui::misc::MinionListModule,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1851 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::MinionListModule::is_favorite_c277544315(
        receiver as *mut crate::native::client::ui::misc::MinionListModule,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1852 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::MinionListModule::remove_from_favorites_67edc808c6(
        receiver as *mut crate::native::client::ui::misc::MinionListModule,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1853 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::MinionListModule::remove_from_unseen_companions_aa82f286f6(
        receiver as *mut crate::native::client::ui::misc::MinionListModule,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1854 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::MinionListModule::swap_favorites_071a1677c8(
        receiver as *mut crate::native::client::ui::misc::MinionListModule,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1855 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::MountListModule::add_to_favorites_5d2b7af1a1(
        receiver as *mut crate::native::client::ui::misc::MountListModule,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
