use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xb3,
      0xbd,
      0x18,
      0x52,
      0x1b,
      0x9b,
      0x1b,
      0xcc,
      0x28,
      0x22,
      0xa2,
      0xe9,
      0x7e,
      0xca,
      0xbb,
      0xe5
    ] => Some((
      2752,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9e, 0x27, 0xdc, 0x48, 0x2a, 0x3d, 0x4b, 0x5a, 0x31, 0x52, 0x04, 0x8a, 0xb9, 0xc2, 0x60, 0xdd, 0x07, 0xd3,
            0xdc, 0xea, 0x4e, 0x27, 0xb3, 0x65, 0x7b, 0xca, 0x50, 0xf7, 0xe6, 0x8c, 0x61, 0x53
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
      0x3c,
      0x6e,
      0xa7,
      0x0a,
      0xc8,
      0x9c,
      0xe4,
      0x4b,
      0x97,
      0x7f,
      0x12,
      0xe7,
      0x41,
      0xe0,
      0x91,
      0xde
    ] => Some((
      2753,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x99, 0x5a, 0xd2, 0x0b, 0xfb, 0x32, 0xfe, 0xd0, 0x27, 0x54, 0x81, 0x76, 0x33, 0xbd, 0x03, 0x03, 0x2e, 0x6c,
            0xf2, 0x76, 0xb0, 0xb9, 0xf4, 0xd8, 0xe5, 0xa4, 0xed, 0x7a, 0x20, 0xc6, 0x16, 0xfa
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
      0xb8,
      0x4f,
      0xf3,
      0x16,
      0x7f,
      0xe1,
      0x8b,
      0x62,
      0xbc,
      0x38,
      0xfb,
      0xc5,
      0xdd,
      0xad,
      0xd7,
      0x0a
    ] => Some((
      2754,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7d, 0x77, 0xe6, 0xbf, 0x08, 0xe2, 0x16, 0xfc, 0x21, 0x03, 0x5c, 0xfc, 0x83, 0x55, 0xc6, 0x1a, 0xba, 0x0e,
            0xb7, 0x0f, 0x24, 0x64, 0xb0, 0xec, 0x66, 0x30, 0xbd, 0x88, 0xca, 0x44, 0x51, 0x38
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
      0xb7,
      0x66,
      0xd3,
      0x45,
      0x43,
      0xb5,
      0x36,
      0xd4,
      0x76,
      0xda,
      0x2c,
      0x44,
      0x6b,
      0x91,
      0xac,
      0x03
    ] => Some((
      2755,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc7, 0x57, 0x8e, 0x9c, 0x71, 0x9d, 0xbf, 0x20, 0x80, 0xbf, 0x9f, 0xb9, 0xa0, 0x08, 0x0f, 0xd2, 0xdc, 0x6c,
            0x31, 0x03, 0xbc, 0x3f, 0x38, 0x47, 0x6f, 0xab, 0x39, 0x93, 0x6f, 0x36, 0xd5, 0x7a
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
      0x51,
      0x2f,
      0x1b,
      0x77,
      0xd4,
      0x53,
      0x8f,
      0x94,
      0x0d,
      0x59,
      0xd1,
      0x76,
      0xe1,
      0x3c,
      0xe0,
      0x25
    ] => Some((
      2756,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x83, 0xa6, 0x08, 0x7c, 0xe2, 0xbd, 0xa4, 0x4e, 0xe8, 0x37, 0x97, 0xee, 0x55, 0x86, 0x34, 0x78, 0x3f, 0x06,
            0xc0, 0x77, 0xe2, 0x43, 0xa7, 0xd4, 0x18, 0x22, 0x1a, 0xdc, 0x59, 0x33, 0xe9, 0x24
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
      0x2b,
      0x0c,
      0xf0,
      0x5e,
      0x17,
      0x0b,
      0xff,
      0xb7,
      0xc3,
      0xb1,
      0xa0,
      0x06,
      0xfd,
      0xd7,
      0x61,
      0x46
    ] => Some((
      2757,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x19, 0xca, 0x36, 0x9c, 0xa8, 0xc5, 0x61, 0x87, 0x52, 0x48, 0x51, 0xa5, 0xb3, 0xbe, 0xba, 0x99, 0xa1, 0x76,
            0x5d, 0xa4, 0x3b, 0x15, 0xc7, 0xce, 0x65, 0x3b, 0x65, 0x38, 0xc2, 0xfd, 0x73, 0x23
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
      0xd0,
      0x4a,
      0xdf,
      0xfd,
      0x79,
      0xa9,
      0x5c,
      0x7f,
      0xb5,
      0xad,
      0xcc,
      0x50,
      0xc3,
      0xd8,
      0x70,
      0x0a
    ] => Some((
      2758,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9a, 0xf9, 0xe7, 0x1b, 0x56, 0xa8, 0x3e, 0x97, 0xe1, 0xae, 0x12, 0xbf, 0xb3, 0xbc, 0xdd, 0x33, 0x2f, 0xb4,
            0x79, 0x84, 0x51, 0xc2, 0xba, 0x76, 0x68, 0x6e, 0xca, 0xe8, 0x98, 0x03, 0xb5, 0x52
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
      0xe2,
      0x83,
      0xae,
      0x93,
      0x60,
      0xe7,
      0x17,
      0x27,
      0xd5,
      0x3b,
      0x95,
      0x92,
      0x4a,
      0x34,
      0xb4,
      0x11
    ] => Some((
      2759,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0e, 0xb0, 0x31, 0x1d, 0x80, 0x85, 0xb7, 0xe7, 0xa8, 0xb8, 0x16, 0x9c, 0x60, 0x5b, 0x28, 0x8a, 0x71, 0xcc,
            0xd6, 0x28, 0x52, 0x12, 0xf1, 0x47, 0x4c, 0x82, 0x90, 0x44, 0x75, 0x05, 0x72, 0xd0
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
      0xce,
      0xca,
      0x6f,
      0xb9,
      0xee,
      0x88,
      0x60,
      0x33,
      0xfc,
      0xfe,
      0x91,
      0xa5,
      0xfe,
      0x7c,
      0xaf,
      0x9b
    ] => Some((
      2760,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x64, 0xf6, 0x12, 0xc6, 0xd3, 0xfe, 0x40, 0xb3, 0x3e, 0x6d, 0x3f, 0x0d, 0x49, 0xc2, 0xaa, 0x56, 0x51, 0x34,
            0xc8, 0xe5, 0xe8, 0xc2, 0x5a, 0x7b, 0xe3, 0x3e, 0x35, 0x48, 0x62, 0xbe, 0xfb, 0x5e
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
      0x8c,
      0xf8,
      0x46,
      0x09,
      0x03,
      0x43,
      0x8b,
      0xee,
      0x21,
      0x37,
      0xcb,
      0xc1,
      0x33,
      0x48,
      0x75,
      0xf2
    ] => Some((
      2761,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0f, 0x61, 0x03, 0xe5, 0x2e, 0x20, 0xc6, 0x97, 0x41, 0x89, 0x17, 0x40, 0x89, 0x81, 0xdb, 0xa2, 0x13, 0xaa,
            0x8d, 0x9a, 0x77, 0xa4, 0x13, 0x17, 0x00, 0x5f, 0xb8, 0xc5, 0x18, 0xf1, 0xc1, 0xb9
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
      0x89,
      0xf4,
      0x0c,
      0x81,
      0xf5,
      0x64,
      0xc3,
      0xa0,
      0x8e,
      0x7c,
      0x78,
      0x07,
      0x08,
      0xee,
      0xdf,
      0x04
    ] => Some((
      2762,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8c, 0xa7, 0xb3, 0x1f, 0x4d, 0x17, 0xb0, 0x9e, 0x88, 0x47, 0x70, 0x3a, 0x21, 0x31, 0x8d, 0xfb, 0xed, 0x27,
            0x7c, 0xba, 0xea, 0x63, 0x30, 0x6c, 0xbd, 0xe5, 0x34, 0xce, 0xdd, 0x81, 0xe7, 0xe3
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
      0x58,
      0x01,
      0x72,
      0xd0,
      0x40,
      0x0d,
      0xa3,
      0xe7,
      0x01,
      0x7e,
      0x06,
      0x4e,
      0xde,
      0x23,
      0x81,
      0x04
    ] => Some((
      2763,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd8, 0xe0, 0xb0, 0x55, 0x83, 0x11, 0x41, 0xac, 0xeb, 0x25, 0xd2, 0xa4, 0x90, 0x3c, 0x36, 0x2c, 0x17, 0x06,
            0xac, 0xfc, 0x4a, 0x5d, 0x39, 0x84, 0x5a, 0xe5, 0x6e, 0x4f, 0x03, 0x2f, 0xa2, 0xae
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
      0xc2,
      0x40,
      0xbe,
      0xfb,
      0xdc,
      0x70,
      0x58,
      0xe6,
      0x10,
      0x14,
      0xe8,
      0x5a,
      0x23,
      0x05,
      0x3b,
      0x49
    ] => Some((
      2764,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9f, 0x27, 0x6d, 0x08, 0x97, 0x60, 0x31, 0x9d, 0x5b, 0x98, 0x61, 0x4f, 0x78, 0x8f, 0xa2, 0x18, 0x4e, 0x52,
            0xa7, 0x7b, 0x1b, 0xb1, 0x4e, 0x65, 0x4d, 0xf5, 0x3e, 0x20, 0xbc, 0xef, 0x6b, 0x91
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
      0xb2,
      0xac,
      0x69,
      0x44,
      0x39,
      0x24,
      0x6e,
      0x59,
      0xdf,
      0x57,
      0x46,
      0x5c,
      0x1d,
      0xd2,
      0x61,
      0x81
    ] => Some((
      2765,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa5, 0x01, 0xf7, 0xe3, 0x36, 0xe7, 0xa2, 0x16, 0x9c, 0x63, 0x95, 0x88, 0x99, 0x4b, 0xd7, 0x20, 0xcf, 0x44,
            0xf6, 0xf2, 0xe8, 0xe4, 0x93, 0x6e, 0x8f, 0x26, 0x1f, 0xca, 0x1d, 0x8c, 0x6a, 0xe5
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
      0x30,
      0x7e,
      0x86,
      0x05,
      0xb6,
      0xc2,
      0xd4,
      0x45,
      0x1e,
      0x2c,
      0x6d,
      0xbb,
      0x4a,
      0x86,
      0xe3,
      0x38
    ] => Some((
      2766,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x64, 0x80, 0xac, 0xb4, 0x51, 0xdd, 0x1b, 0x26, 0xc8, 0x4e, 0x7c, 0xf6, 0x14, 0xbe, 0xf1, 0xad, 0xea, 0x6f,
            0x48, 0x37, 0x22, 0xd9, 0x4a, 0x13, 0x8c, 0xa9, 0xf5, 0x7f, 0xb8, 0xbf, 0x12, 0x6e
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
      0x4e,
      0x46,
      0x98,
      0xba,
      0xa0,
      0x8c,
      0x16,
      0x54,
      0x1e,
      0x96,
      0x5d,
      0xe6,
      0xdf,
      0x4f,
      0x7d
    ] => Some((
      2767,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x31, 0xc9, 0x8c, 0x76, 0x9c, 0xff, 0xad, 0x70, 0x08, 0x5d, 0x1e, 0x48, 0x05, 0x40, 0x6d, 0x2b, 0xc9, 0x09,
            0xe7, 0xd6, 0xc3, 0x8e, 0xe9, 0x43, 0xd9, 0xc9, 0x09, 0x51, 0xd3, 0xbb, 0xf4, 0x84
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
      0xee,
      0x44,
      0xae,
      0xe1,
      0x53,
      0xee,
      0xce,
      0x65,
      0xc7,
      0x70,
      0xac,
      0x19,
      0x34,
      0x59,
      0x72,
      0x22
    ] => Some((
      2768,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2d, 0xc1, 0x2b, 0x4d, 0xe9, 0x02, 0x96, 0x9a, 0x2f, 0xc2, 0x1b, 0xc2, 0x5e, 0xc6, 0xd4, 0x7d, 0x5a, 0x37,
            0xed, 0x10, 0x94, 0x91, 0x18, 0xd5, 0x4b, 0xde, 0x88, 0xa6, 0x88, 0x4b, 0xbf, 0x5b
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
      0x7c,
      0x2d,
      0xbc,
      0xe8,
      0x69,
      0x4c,
      0xb9,
      0xfb,
      0xbb,
      0xe6,
      0x11,
      0xaf,
      0x51,
      0x29,
      0xb5,
      0x02
    ] => Some((
      2769,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x28, 0xd1, 0x89, 0xab, 0x7b, 0xb3, 0x87, 0x8f, 0x99, 0xa7, 0xd9, 0x47, 0xfc, 0xd3, 0xa6, 0x37, 0x6c, 0x72,
            0xe9, 0xe7, 0x06, 0x31, 0xd2, 0xaf, 0x67, 0xd5, 0x4e, 0x90, 0xed, 0x59, 0x3b, 0x76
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
      0x41,
      0x9d,
      0x82,
      0x7b,
      0x60,
      0x73,
      0x46,
      0xc9,
      0xd4,
      0x88,
      0x71,
      0xfe,
      0xc4,
      0x49,
      0x42,
      0x2c
    ] => Some((
      2770,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd9, 0xde, 0xeb, 0xc0, 0x8e, 0x32, 0xeb, 0x55, 0x6f, 0x58, 0x9d, 0x91, 0x48, 0xf1, 0x75, 0x90, 0xbf, 0x4c,
            0xaf, 0x75, 0x1f, 0x79, 0xc8, 0xc3, 0x74, 0xc5, 0xc5, 0x6a, 0x24, 0xa8, 0x84, 0x65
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
      0x9b,
      0x61,
      0x07,
      0xc5,
      0x44,
      0x6d,
      0x49,
      0x40,
      0x61,
      0x4b,
      0xd4,
      0xd9,
      0xf3,
      0x35,
      0x69,
      0xf6
    ] => Some((
      2771,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x25, 0x38, 0x7d, 0x4d, 0xa2, 0xdb, 0xbf, 0x24, 0x8b, 0xb9, 0xad, 0xa4, 0xd9, 0x57, 0xa2, 0x19, 0x17, 0x85,
            0x67, 0x86, 0xec, 0xe6, 0x2d, 0xf1, 0xbc, 0x77, 0x96, 0xf6, 0x4d, 0xc5, 0x3d, 0x0a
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
      0x92,
      0xfd,
      0xfc,
      0xde,
      0x4e,
      0x9f,
      0xa8,
      0xdc,
      0x6c,
      0x9a,
      0x64,
      0x4e,
      0xfd,
      0xdb,
      0x42,
      0x4f
    ] => Some((
      2772,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x17, 0xfc, 0xea, 0x24, 0x30, 0x5f, 0xc6, 0xcb, 0x83, 0x3f, 0x62, 0xaf, 0x8f, 0x5e, 0xfa, 0xee, 0xb5, 0x95,
            0x21, 0x6d, 0xcc, 0x98, 0x29, 0xf2, 0xdb, 0xb7, 0x1d, 0x43, 0xcc, 0x8c, 0x89, 0x21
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
      0x6c,
      0xb5,
      0x4a,
      0xcd,
      0xc3,
      0x2c,
      0x21,
      0xde,
      0xa8,
      0xf5,
      0xbf,
      0x34,
      0xd0,
      0x85,
      0xa4,
      0x39
    ] => Some((
      2773,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x09, 0xfe, 0xaf, 0x25, 0x23, 0xf5, 0xe3, 0x4b, 0xbd, 0x93, 0xdd, 0xcb, 0x7a, 0xb6, 0xc9, 0xd1, 0xa2, 0x0e,
            0x16, 0x47, 0x44, 0x3d, 0x9c, 0x15, 0xe0, 0x9a, 0x48, 0xb5, 0x55, 0x56, 0xd3, 0x4a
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
      0x77,
      0x68,
      0xe1,
      0xb1,
      0x50,
      0x8e,
      0xe2,
      0xa3,
      0x58,
      0x20,
      0x34,
      0xd0,
      0x1c,
      0xad,
      0x1e,
      0x0e
    ] => Some((
      2774,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf9, 0x7b, 0xd4, 0x8b, 0x8b, 0x80, 0x47, 0x34, 0x61, 0x17, 0x14, 0x3b, 0xfc, 0x03, 0xff, 0x38, 0x63, 0xb2,
            0x46, 0x57, 0x24, 0xd6, 0xd4, 0xb0, 0x76, 0x7c, 0xee, 0xc4, 0x49, 0x14, 0xa4, 0x10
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
      0x87,
      0xbb,
      0x0f,
      0xa0,
      0x93,
      0x9e,
      0xf1,
      0x49,
      0x45,
      0x8c,
      0xd1,
      0xef,
      0x49,
      0x6e,
      0x1d,
      0x2d
    ] => Some((
      2775,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1a, 0x3d, 0xfa, 0x31, 0x66, 0x74, 0xbc, 0xbd, 0xc2, 0x2e, 0x59, 0xb9, 0x98, 0xf3, 0xa4, 0x3a, 0x50, 0xcf,
            0x92, 0x25, 0x3c, 0x7e, 0xf0, 0x73, 0xe0, 0x91, 0xb1, 0x6e, 0x0d, 0x00, 0x05, 0xe9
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
      0xb1,
      0x3c,
      0x3f,
      0xd1,
      0x0f,
      0x64,
      0x2f,
      0xff,
      0xc5,
      0x36,
      0xdd,
      0x82,
      0x9b,
      0x72,
      0x13,
      0x43
    ] => Some((
      2776,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x20, 0x4f, 0xcc, 0x48, 0xff, 0xdd, 0x4c, 0x70, 0x38, 0x55, 0xd0, 0x31, 0xc3, 0x35, 0x14, 0x89, 0xe8, 0x47,
            0xf9, 0x33, 0x15, 0x85, 0xd4, 0x9a, 0xa2, 0xf1, 0xf4, 0xc4, 0x9c, 0xa4, 0x83, 0xc4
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
      0x82,
      0x4f,
      0xeb,
      0x5e,
      0x15,
      0xb7,
      0x65,
      0x84,
      0x51,
      0xbf,
      0x52,
      0xff,
      0x31,
      0xca,
      0x7e,
      0xe1
    ] => Some((
      2777,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x08, 0x8e, 0x55, 0x55, 0xe1, 0x17, 0x03, 0x70, 0xaf, 0x42, 0xc2, 0x82, 0x1e, 0xbe, 0xd8, 0x47, 0x05, 0x8d,
            0x12, 0xf5, 0x7e, 0x0c, 0x43, 0x5b, 0x68, 0xc1, 0x9c, 0x44, 0x02, 0x48, 0x2b, 0xd3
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
      0xbb,
      0x99,
      0x0a,
      0xf4,
      0xbf,
      0xb2,
      0x0d,
      0xda,
      0x38,
      0xcf,
      0x7d,
      0xf0,
      0xfc,
      0x69,
      0xa6,
      0x40
    ] => Some((
      2778,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x01, 0xeb, 0xa1, 0x32, 0x25, 0xd2, 0xea, 0x71, 0x53, 0x3c, 0x54, 0xb2, 0x33, 0x5b, 0xd1, 0x3b, 0x06, 0x4c,
            0x3c, 0x93, 0xda, 0x76, 0x07, 0x46, 0xcb, 0xc6, 0xcc, 0x8b, 0x04, 0x82, 0x0b, 0x52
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
      0xfd,
      0x3d,
      0xa2,
      0x77,
      0x59,
      0xe4,
      0xf6,
      0xaf,
      0xd9,
      0xcc,
      0x33,
      0x42,
      0xfd,
      0xfa,
      0x20,
      0x89
    ] => Some((
      2779,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe9, 0x75, 0x0c, 0x50, 0x18, 0x97, 0x31, 0x48, 0x9e, 0x0d, 0xa4, 0xcb, 0x6c, 0xfa, 0x4e, 0x12, 0x49, 0x20,
            0x5b, 0xc1, 0xd6, 0x5b, 0xa3, 0xb9, 0xff, 0x06, 0xab, 0x1a, 0xf7, 0x16, 0x75, 0x01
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
      0xdc,
      0xff,
      0xd8,
      0x44,
      0xcf,
      0xde,
      0x59,
      0x4d,
      0x2e,
      0xb7,
      0xb3,
      0xf9,
      0x78,
      0x6f,
      0x01,
      0x74
    ] => Some((
      2780,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x95, 0xe6, 0x77, 0xfb, 0x97, 0x46, 0x0a, 0xfa, 0x17, 0xbf, 0x1a, 0x6e, 0xfd, 0xed, 0x6b, 0xc7, 0xcf, 0xc0,
            0xf4, 0xb2, 0xd8, 0x3c, 0x6a, 0xfe, 0x4f, 0x75, 0x2b, 0x50, 0xb9, 0xab, 0x31, 0x68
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
      0xf3,
      0x99,
      0x14,
      0xec,
      0x58,
      0x91,
      0xae,
      0x51,
      0x63,
      0x04,
      0x7d,
      0x99,
      0x8f,
      0x3c,
      0xb0,
      0x99
    ] => Some((
      2781,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf7, 0xb5, 0x71, 0x7b, 0xa7, 0xcd, 0x16, 0x27, 0x30, 0x98, 0x7f, 0xa2, 0x51, 0xe6, 0x47, 0xe3, 0x03, 0x90,
            0x50, 0x21, 0x3f, 0x6e, 0x10, 0x0d, 0xae, 0xbb, 0xce, 0xa6, 0xc8, 0x6d, 0x4e, 0x23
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
      0xdf,
      0x2b,
      0x60,
      0x60,
      0xf0,
      0x1b,
      0x96,
      0x9e,
      0x3f,
      0x53,
      0xa5,
      0x87,
      0x53,
      0xf5,
      0xfe,
      0x81
    ] => Some((
      2782,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2a, 0x19, 0x77, 0x6f, 0xe9, 0xe4, 0x36, 0xea, 0x16, 0x13, 0xf3, 0x8a, 0xa4, 0x47, 0xba, 0x0a, 0x3a, 0x1b,
            0x0b, 0xe1, 0x12, 0x01, 0xb3, 0x3c, 0x28, 0x46, 0x28, 0xf8, 0x38, 0xfa, 0x0a, 0x95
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
      0x1c,
      0x31,
      0xf1,
      0x2a,
      0x86,
      0x92,
      0x58,
      0x89,
      0xf2,
      0xff,
      0xee,
      0xb4,
      0x7a,
      0xe4,
      0x8a,
      0x57
    ] => Some((
      2783,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x29, 0xe5, 0x26, 0x10, 0xd9, 0x38, 0x28, 0x14, 0x8b, 0x41, 0x75, 0x39, 0x8f, 0x53, 0x7f, 0xcc, 0x78, 0xd3,
            0x64, 0x6c, 0x44, 0xee, 0xa9, 0x6e, 0x24, 0x7f, 0x15, 0x80, 0x32, 0x44, 0x57, 0x07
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
    2752 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl::ctor1_b3bd18521b(
        receiver as *mut crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl,
        context,
        (check(args, 0, 11, 8)?)
          as *mut crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2753 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener::dtor_3c6ea70ac8(receiver as *mut crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener, context, (check(args, 0, 1, 8)?) as u8).map(|result| value(VALUE_ADDRESS, result as u64)).map_err(status)
    }
    2754 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener::eased_in_callback_b84ff3167f(receiver as *mut crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener, context, (check(args, 0, 11, 8)?) as *mut crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl, f32::from_bits((check(args, 1, 9, 32)?) as u32)).map(|_| value(VALUE_VOID, 0)).map_err(status)
    }
    2755 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener::eased_out_callback_b766d34543(receiver as *mut crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener, context, (check(args, 0, 11, 8)?) as *mut crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl, f32::from_bits((check(args, 1, 9, 32)?) as u32)).map(|_| value(VALUE_VOID, 0)).map_err(status)
    }
    2756 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener::loop_overflow_callback_512f1b77d4(receiver as *mut crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener, context, (check(args, 0, 11, 8)?) as *mut crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl, f32::from_bits((check(args, 1, 9, 32)?) as u32), (check(args, 2, 5, 32)?) as u32).map(|_| value(VALUE_VOID, 0)).map_err(status)
    }
    2757 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener::loop_underflow_callback_2b0cf05e17(receiver as *mut crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener, context, (check(args, 0, 11, 8)?) as *mut crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl, f32::from_bits((check(args, 1, 9, 32)?) as u32), (check(args, 2, 5, 32)?) as u32).map(|_| value(VALUE_VOID, 0)).map_err(status)
    }
    2758 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::playback::control::hkaAnimationControl::ctor1_d04adffd79(
        receiver as *mut crate::native::havok::animation::playback::control::hkaAnimationControl,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::havok::animation::animation::hkaAnimationBinding
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2759 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::playback::control::hkaAnimationControl::remove_animation_control_listener_e283ae9360(receiver as *mut crate::native::havok::animation::playback::control::hkaAnimationControl, context, (check(args, 0, 11, 8)?) as *mut crate::native::havok::animation::playback::control::hkaAnimationControlListener).map(|_| value(VALUE_VOID, 0)).map_err(status)
    }
    2760 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::playback::control::hkaAnimationControlListener::control_deleted_callback_ceca6fb9ee(receiver as *mut crate::native::havok::animation::playback::control::hkaAnimationControlListener, context, (check(args, 0, 11, 8)?) as *mut crate::native::havok::animation::playback::control::hkaAnimationControl).map(|_| value(VALUE_VOID, 0)).map_err(status)
    }
    2761 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::playback::control::hkaAnimationControlListener::dtor_8cf8460903(
        receiver as *mut crate::native::havok::animation::playback::control::hkaAnimationControlListener,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2762 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::playback::hkaAnimatedSkeleton::ctor1_89f40c81f5(
        receiver as *mut crate::native::havok::animation::playback::hkaAnimatedSkeleton,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::havok::animation::rig::hkaSkeleton
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2763 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::playback::hkaAnimatedSkeleton::dtor_580172d040(
        receiver as *mut crate::native::havok::animation::playback::hkaAnimatedSkeleton,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2764 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::playback::hkaAnimatedSkeleton::add_animation_control_c240befbdc(
        receiver as *mut crate::native::havok::animation::playback::hkaAnimatedSkeleton,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::havok::animation::playback::control::hkaAnimationControl
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2765 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::playback::hkaAnimatedSkeleton::get_delta_reference_frame_b2ac694439(
        receiver as *mut crate::native::havok::animation::playback::hkaAnimatedSkeleton,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32),
        (check(args, 1, 11, 8)?) as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2766 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::playback::hkaAnimatedSkeleton::remove_animation_control_307e8605b6(
        receiver as *mut crate::native::havok::animation::playback::hkaAnimatedSkeleton,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::havok::animation::playback::control::hkaAnimationControl
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2767 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::playback::hkaAnimatedSkeleton::sample_and_combine_animations_294e4698ba(
        receiver as *mut crate::native::havok::animation::playback::hkaAnimatedSkeleton,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        (check(args, 1, 11, 8)?) as *mut f32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2768 => {
      if args.len() != 6 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::playback::hkaAnimatedSkeleton::sample_and_combine_individual_ee44aee153(
        receiver as *mut crate::native::havok::animation::playback::hkaAnimatedSkeleton,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut i16,
        (check(args, 2, 11, 8)?) as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        (check(args, 3, 5, 32)?) as u32,
        (check(args, 4, 11, 8)?) as *mut i16,
        (check(args, 5, 11, 8)?) as *mut f32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2769 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::playback::hkaAnimatedSkeleton::sample_and_combine_individual_bones_7c2dbce869(
        receiver as *mut crate::native::havok::animation::playback::hkaAnimatedSkeleton,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        (check(args, 1, 11, 8)?) as *mut i16,
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2770 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::playback::hkaAnimatedSkeleton::sample_and_combine_individual_slots_419d827b60(
        receiver as *mut crate::native::havok::animation::playback::hkaAnimatedSkeleton,
        context,
        (check(args, 0, 11, 8)?) as *mut f32,
        (check(args, 1, 11, 8)?) as *mut i16,
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2771 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::playback::hkaAnimatedSkeleton::sample_and_combine_internal_9b6107c544(
        receiver as *mut crate::native::havok::animation::playback::hkaAnimatedSkeleton,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 11, 8)?) as *mut f32,
        (check(args, 3, 5, 32)?) as u32,
        (check_bool(args, 4)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2772 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::playback::hkaAnimatedSkeleton::sample_and_combine_partial_animations_92fdfcde4e(
        receiver as *mut crate::native::havok::animation::playback::hkaAnimatedSkeleton,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 11, 8)?) as *mut f32,
        (check(args, 3, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2773 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::playback::hkaAnimatedSkeleton::sample_and_combine_single_bone_6cb54acdc3(
        receiver as *mut crate::native::havok::animation::playback::hkaAnimatedSkeleton,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        (check(args, 1, 4, 16)?) as i16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2774 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::playback::hkaAnimatedSkeleton::sample_and_combine_single_slot_7768e1b150(
        receiver as *mut crate::native::havok::animation::playback::hkaAnimatedSkeleton,
        context,
        (check(args, 0, 11, 8)?) as *mut f32,
        (check(args, 1, 4, 16)?) as i16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2775 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::playback::hkaAnimatedSkeleton::step_delta_time_87bb0fa093(
        receiver as *mut crate::native::havok::animation::playback::hkaAnimatedSkeleton,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2776 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::rig::hkaPose::access_bone_local_space_b13c3fd10f(
        receiver as *mut crate::native::havok::animation::rig::hkaPose,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2777 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::rig::hkaPose::access_synced_pose_local_space_824feb5e15(
        receiver as *mut crate::native::havok::animation::rig::hkaPose,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2778 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::rig::hkaPose::access_synced_pose_model_space_bb990af4bf(
        receiver as *mut crate::native::havok::animation::rig::hkaPose,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2779 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::rig::hkaPose::access_unsynced_pose_local_space_fd3da27759(
        receiver as *mut crate::native::havok::animation::rig::hkaPose,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2780 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::rig::hkaPose::calculate_bone_model_space_dcffd844cf(
        receiver as *mut crate::native::havok::animation::rig::hkaPose,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2781 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::rig::hkaPose::check_pose_transforms_validity_f39914ec58(
        receiver as *mut crate::native::havok::animation::rig::hkaPose,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    2782 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::rig::hkaPose::check_pose_validity_df2b6060f0(
        receiver as *mut crate::native::havok::animation::rig::hkaPose,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    2783 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::rig::hkaPose::enforce_skeleton_constraints_local_space_1c31f12a86(
        receiver as *mut crate::native::havok::animation::rig::hkaPose,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
