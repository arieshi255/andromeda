use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x3d,
      0xac,
      0xb8,
      0xe9,
      0xa2,
      0x28,
      0x77,
      0x72,
      0x46,
      0xb2,
      0xd8,
      0xbd,
      0x13,
      0xac,
      0xcd,
      0xb6
    ] => Some((
      608,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc3, 0xa5, 0xa7, 0x0b, 0x7a, 0xfa, 0x99, 0x74, 0xcb, 0xc6, 0xcd, 0x92, 0x8a, 0x83, 0x12, 0x28, 0x86, 0x40,
            0x67, 0xf6, 0xc3, 0x95, 0x98, 0x81, 0x57, 0x30, 0x6a, 0x2b, 0x9f, 0x13, 0x90, 0xdd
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
      0x3a,
      0x8f,
      0xe9,
      0x6f,
      0x2c,
      0x1c,
      0xfa,
      0x7e,
      0xac,
      0x74,
      0x16,
      0x4a,
      0xf8,
      0xa0,
      0x58,
      0x16
    ] => Some((
      609,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xec, 0x27, 0x1d, 0x86, 0x68, 0x4c, 0xe2, 0x4c, 0x71, 0xeb, 0x9b, 0xa7, 0xe2, 0xf1, 0x43, 0x43, 0xdf, 0x5e,
            0x97, 0x50, 0x8b, 0x56, 0xf8, 0x89, 0xdf, 0x92, 0xbd, 0xb4, 0x1b, 0xc7, 0x47, 0xbd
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
      0x11,
      0x5b,
      0x60,
      0xca,
      0xfe,
      0xed,
      0xeb,
      0xd0,
      0x27,
      0xb7,
      0x06,
      0x28,
      0x4f,
      0xaf,
      0xdd,
      0xbe
    ] => Some((
      610,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb2, 0xbf, 0xbf, 0xb9, 0xff, 0xb8, 0x88, 0x05, 0xae, 0x3f, 0x0b, 0xa9, 0x4e, 0x4d, 0x34, 0xd4, 0x6e, 0xc4,
            0xad, 0x19, 0xa1, 0xa4, 0xb4, 0xab, 0x01, 0x53, 0x8e, 0x01, 0x35, 0x33, 0x3c, 0xbe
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
      0x97,
      0x9b,
      0x02,
      0xca,
      0x3d,
      0xb8,
      0x60,
      0xbe,
      0x05,
      0x08,
      0xef,
      0xa1,
      0x08,
      0x81,
      0x9f,
      0x45
    ] => Some((
      611,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x70, 0xf2, 0x7e, 0x70, 0xee, 0xc2, 0x03, 0x49, 0x8e, 0x4d, 0x24, 0x2d, 0xca, 0x6d, 0xa7, 0xcb, 0x51, 0x26,
            0x56, 0x66, 0x14, 0xf4, 0x76, 0xfc, 0x05, 0x3a, 0x70, 0x56, 0xcf, 0x69, 0xf9, 0xd6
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
      0x11,
      0xbf,
      0xb7,
      0x00,
      0x15,
      0xa6,
      0xa3,
      0x2d,
      0xfc,
      0x64,
      0x9d,
      0x54,
      0x95,
      0x8a,
      0x1e,
      0x09
    ] => Some((
      612,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc7, 0xdd, 0x19, 0x30, 0xa9, 0xad, 0x8c, 0xa2, 0x6d, 0x0e, 0x7a, 0x11, 0x2e, 0x65, 0xca, 0x82, 0x46, 0x3b,
            0xe3, 0x62, 0x60, 0x0d, 0x01, 0x6c, 0xa7, 0x6a, 0x3c, 0x3f, 0xf7, 0xf2, 0xa6, 0x9e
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
      0xa7,
      0xde,
      0x7f,
      0x28,
      0xc0,
      0xee,
      0xc8,
      0x12,
      0xbe,
      0xcd,
      0x76,
      0xc1,
      0xf9,
      0x45,
      0x1a,
      0x93
    ] => Some((
      613,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf6, 0xae, 0x93, 0xeb, 0x10, 0xff, 0x52, 0x0d, 0x24, 0x4f, 0x94, 0x7d, 0xad, 0x2d, 0x91, 0xa7, 0x2e, 0xdd,
            0x41, 0x2e, 0x21, 0x04, 0x2f, 0xfb, 0x64, 0x4f, 0x09, 0xea, 0xc5, 0x37, 0x38, 0x34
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
      0x01,
      0x96,
      0x1a,
      0x54,
      0xa0,
      0xdc,
      0xaf,
      0x8f,
      0x8f,
      0x53,
      0x7c,
      0x3f,
      0x14,
      0x37,
      0x11,
      0xc5
    ] => Some((
      614,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x39, 0xc8, 0xc9, 0x45, 0x51, 0x68, 0x71, 0x15, 0xd5, 0x73, 0xcb, 0x79, 0x10, 0x87, 0xef, 0x88, 0xf1, 0xe3,
            0xbd, 0xb8, 0x7f, 0xd3, 0xdd, 0xcd, 0x1e, 0x92, 0x50, 0xe9, 0x0a, 0x12, 0x91, 0x5a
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
      0x79,
      0xb0,
      0x2c,
      0xa6,
      0x24,
      0x1f,
      0x79,
      0xef,
      0x4b,
      0x2d,
      0x87,
      0x43,
      0x41,
      0xb0,
      0x98,
      0xbe
    ] => Some((
      615,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2f, 0x2d, 0xdd, 0xb1, 0x48, 0x81, 0xea, 0x3c, 0x4f, 0xae, 0x28, 0x43, 0x78, 0x68, 0xf9, 0x2e, 0x4a, 0x80,
            0xf9, 0xed, 0xc9, 0x99, 0xe5, 0x1d, 0xb9, 0x62, 0x9c, 0x58, 0x8c, 0xf1, 0x6e, 0x7e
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
      0xd2,
      0xf4,
      0x1c,
      0x4b,
      0xc6,
      0x6a,
      0x71,
      0x17,
      0x05,
      0x4f,
      0x77,
      0x34,
      0x75,
      0x01,
      0x46,
      0x55
    ] => Some((
      616,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5d, 0xb3, 0x3e, 0xf9, 0xdb, 0x39, 0x8a, 0x85, 0xec, 0xe1, 0x12, 0x8d, 0x2f, 0x7e, 0xee, 0x46, 0xb4, 0x85,
            0x1b, 0xce, 0x21, 0x1c, 0xce, 0xee, 0x47, 0x7d, 0xf1, 0x0a, 0x25, 0x05, 0xcf, 0xc2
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
      0xa7,
      0x0f,
      0xd5,
      0x82,
      0x8c,
      0x92,
      0x9c,
      0x78,
      0xe2,
      0x04,
      0x23,
      0xc8,
      0x6f,
      0xd9,
      0xf0,
      0xe5
    ] => Some((
      617,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe5, 0x5f, 0x74, 0xb8, 0x21, 0xe4, 0x74, 0x04, 0x62, 0x3c, 0x0a, 0x51, 0x2f, 0x15, 0x01, 0x13, 0xca, 0x22,
            0x31, 0xdb, 0x57, 0xac, 0xea, 0x4a, 0xdb, 0x6a, 0x58, 0x85, 0x58, 0xba, 0x74, 0x58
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
      0x14,
      0x9c,
      0x14,
      0x36,
      0x0e,
      0x98,
      0x6a,
      0x5e,
      0x94,
      0xbe,
      0xa1,
      0x6b,
      0x79,
      0x68,
      0xe1,
      0xaf
    ] => Some((
      618,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfc, 0xe9, 0x6b, 0x1f, 0xe4, 0x99, 0x01, 0xfb, 0xbe, 0x02, 0xcd, 0x8a, 0x6a, 0x8a, 0xf2, 0x85, 0x47, 0x5a,
            0x6d, 0x31, 0x91, 0x64, 0x42, 0x1b, 0x2a, 0xb3, 0xe2, 0xd0, 0xed, 0x55, 0x8d, 0xf0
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
      0xda,
      0xe7,
      0x0a,
      0x4c,
      0x37,
      0x09,
      0x8b,
      0xfb,
      0x96,
      0x9c,
      0x0e,
      0xea,
      0x36,
      0x22,
      0xfb,
      0xfc
    ] => Some((
      619,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5f, 0xb7, 0x0b, 0xe6, 0xfa, 0xb1, 0x27, 0xdf, 0x09, 0xb8, 0xf9, 0xa2, 0x74, 0x2e, 0x99, 0x67, 0xa2, 0x7f,
            0x92, 0x43, 0x26, 0xd8, 0xe2, 0x37, 0xaa, 0xbb, 0x75, 0x46, 0xb6, 0x50, 0x90, 0xa5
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
      0xad,
      0x79,
      0x35,
      0xec,
      0x44,
      0xbb,
      0xfa,
      0xb7,
      0xcd,
      0x6f,
      0xc9,
      0x96,
      0x31,
      0x34,
      0x86,
      0x57
    ] => Some((
      620,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x52, 0x1d, 0x3c, 0x21, 0x02, 0x79, 0x49, 0xaf, 0x04, 0xd9, 0xa3, 0x0d, 0xf5, 0x1e, 0x4c, 0xf3, 0x7c, 0x34,
            0x9b, 0xc2, 0xb6, 0x43, 0x44, 0x91, 0x84, 0x78, 0x18, 0x3b, 0x35, 0xb2, 0x11, 0xc5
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
      0x89,
      0x8e,
      0x5d,
      0xaa,
      0x29,
      0x9d,
      0x8d,
      0x59,
      0x31,
      0x5e,
      0x53,
      0xdd,
      0x71,
      0x52,
      0x8c,
      0xa3
    ] => Some((
      621,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8a, 0xcd, 0xd2, 0x1d, 0x9d, 0x2d, 0xa4, 0x08, 0x76, 0x3e, 0x1b, 0xc1, 0x13, 0x71, 0x7b, 0xe5, 0xfe, 0xf1,
            0x59, 0xcc, 0xa9, 0xa5, 0x44, 0xaf, 0xab, 0xd9, 0x96, 0xe2, 0x3f, 0xb8, 0xbf, 0xba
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
      0xc3,
      0x5b,
      0xaa,
      0xeb,
      0x79,
      0x73,
      0xf4,
      0x30,
      0x3b,
      0xb1,
      0xf1,
      0x3c,
      0x21,
      0x4d,
      0x41,
      0xbf
    ] => Some((
      622,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1d, 0x19, 0x57, 0x10, 0xf7, 0x39, 0x49, 0xc2, 0xad, 0x00, 0xb1, 0x2d, 0x20, 0x51, 0x97, 0xe8, 0x95, 0x04,
            0x7d, 0xfc, 0x3a, 0x9a, 0x55, 0xfe, 0x61, 0x6e, 0xd8, 0xff, 0x61, 0x0c, 0xca, 0xc0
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
      0x1b,
      0x67,
      0xfa,
      0x57,
      0xac,
      0xe4,
      0x4f,
      0xa1,
      0x66,
      0x78,
      0xc3,
      0x69,
      0x9b,
      0xdb,
      0x0a,
      0x8a
    ] => Some((
      623,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb9, 0xe1, 0xf3, 0x59, 0xb7, 0x81, 0x2e, 0xca, 0x90, 0xb5, 0x76, 0x31, 0x61, 0x43, 0x29, 0x83, 0xdf, 0x24,
            0xd0, 0xcb, 0x54, 0x25, 0x47, 0x38, 0x6f, 0x73, 0xf4, 0x4e, 0x8c, 0xfb, 0x75, 0xfa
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
      0xc4,
      0x16,
      0x9a,
      0x0c,
      0x61,
      0x7c,
      0xb4,
      0xe6,
      0x1e,
      0x7f,
      0xbe,
      0xae,
      0x21,
      0x60,
      0xf5
    ] => Some((
      624,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb4, 0xa7, 0xfb, 0xdd, 0x1f, 0xb3, 0x6a, 0x1c, 0xa5, 0x77, 0x40, 0x0a, 0x41, 0xfa, 0xad, 0x1e, 0x3f, 0x7d,
            0x38, 0xd6, 0xc7, 0x29, 0x27, 0x06, 0x5a, 0x72, 0xef, 0x02, 0x88, 0xba, 0x36, 0xae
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
      0xa9,
      0xf9,
      0xb3,
      0x58,
      0xc6,
      0x5a,
      0xe0,
      0x6f,
      0x73,
      0x39,
      0xca,
      0x44,
      0xe7,
      0xfb,
      0x76,
      0x29
    ] => Some((
      625,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfe, 0x4a, 0x6b, 0x3b, 0x91, 0x5f, 0x6f, 0x00, 0x98, 0xf3, 0x45, 0x29, 0xf2, 0x30, 0xdf, 0x7b, 0xe4, 0x5d,
            0x9f, 0x77, 0x14, 0x9e, 0xa0, 0xa2, 0xa4, 0x5d, 0xa4, 0x73, 0x72, 0xd2, 0xda, 0xb6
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
      0xb9,
      0x94,
      0xfb,
      0x3c,
      0xd1,
      0x26,
      0xda,
      0x2a,
      0x39,
      0xf9,
      0x15,
      0x69,
      0x41,
      0x2c,
      0xcd,
      0x97
    ] => Some((
      626,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x08, 0x14, 0x3a, 0x43, 0xcd, 0x50, 0xd0, 0x83, 0xc4, 0xf6, 0xe4, 0x36, 0x0b, 0xf6, 0x0b, 0x8b, 0xfd, 0x14,
            0xd1, 0xa4, 0xc0, 0x17, 0xe6, 0xf4, 0xbb, 0x48, 0x19, 0xb0, 0x94, 0x37, 0xe2, 0x91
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
      0xa5,
      0x1e,
      0xb9,
      0x99,
      0xca,
      0x25,
      0x3a,
      0x05,
      0xe7,
      0x82,
      0xfc,
      0x08,
      0x43,
      0x44,
      0x12,
      0x09
    ] => Some((
      627,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3a, 0x43, 0xe6, 0x09, 0x9b, 0x14, 0xea, 0x6e, 0x32, 0x1f, 0x44, 0xd3, 0x07, 0x6c, 0x74, 0x31, 0x98, 0x15,
            0x26, 0xaf, 0x66, 0x1c, 0x5c, 0x57, 0x05, 0xc8, 0x59, 0x63, 0x23, 0x44, 0x26, 0x20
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
      0xd2,
      0xd3,
      0x29,
      0x9e,
      0x03,
      0x64,
      0xb9,
      0x2c,
      0x23,
      0xd7,
      0xcc,
      0x00,
      0x67,
      0xbc,
      0xd3
    ] => Some((
      628,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5d, 0xfb, 0x02, 0x17, 0xcc, 0xbc, 0x24, 0x36, 0x0e, 0x15, 0x97, 0xb5, 0x85, 0xcc, 0x14, 0x09, 0xfc, 0xc2,
            0xab, 0x1e, 0x1f, 0x30, 0xa5, 0x2d, 0x49, 0x6a, 0x26, 0xba, 0x16, 0x1c, 0x55, 0x49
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
      0x03,
      0xfa,
      0x45,
      0xdf,
      0x6a,
      0x90,
      0x94,
      0x99,
      0x63,
      0x21,
      0x18,
      0x9a,
      0x72,
      0xe3,
      0xb2,
      0xb3
    ] => Some((
      629,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x00, 0xa2, 0x99, 0x9a, 0x19, 0x49, 0x57, 0xda, 0xd1, 0x7f, 0x7e, 0x3a, 0xd5, 0x0b, 0x8f, 0x30, 0x8f, 0x95,
            0xc8, 0x83, 0x62, 0x13, 0xc4, 0xc0, 0xdd, 0x23, 0x28, 0x23, 0x9c, 0x96, 0x65, 0x9e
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
      0x3c,
      0x1d,
      0xaf,
      0x14,
      0x6d,
      0xa5,
      0xaf,
      0xf3,
      0xcb,
      0x61,
      0x25,
      0xba,
      0xc0,
      0x7a,
      0xbb,
      0xbc
    ] => Some((
      630,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x59, 0x17, 0x96, 0x7c, 0x49, 0x47, 0xc3, 0x99, 0x37, 0x8f, 0x87, 0x02, 0x2b, 0xe7, 0x8e, 0xb7, 0xd6, 0xc3,
            0x2f, 0x35, 0x2a, 0x84, 0x04, 0xe6, 0x11, 0xa0, 0x37, 0x5c, 0x50, 0x64, 0x38, 0x93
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
      0xd4,
      0x53,
      0xb1,
      0x3d,
      0x8c,
      0x5c,
      0x85,
      0xd3,
      0xeb,
      0xcc,
      0xd3,
      0x2a,
      0x2d,
      0xe6,
      0x7d,
      0xfa
    ] => Some((
      631,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x92, 0x19, 0x17, 0xbb, 0xd3, 0xdf, 0x92, 0x56, 0x87, 0x20, 0x07, 0x92, 0x26, 0x99, 0xd1, 0x16, 0x07, 0xe2,
            0x58, 0x98, 0x31, 0x85, 0xad, 0x5e, 0x02, 0x92, 0xc6, 0x85, 0x89, 0x3c, 0x2f, 0xf4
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
      0xc2,
      0x66,
      0xd8,
      0xcd,
      0x60,
      0x26,
      0x67,
      0x99,
      0x93,
      0x50,
      0x1a,
      0x62,
      0xdf,
      0xdf,
      0x8d,
      0x4c
    ] => Some((
      632,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc0, 0xaf, 0xfe, 0x90, 0x41, 0x6c, 0xf8, 0x6f, 0x55, 0x41, 0x4c, 0xdc, 0x66, 0xcc, 0x42, 0x5b, 0x25, 0x1e,
            0x79, 0xe2, 0x48, 0xa2, 0x7f, 0x8c, 0x5e, 0x9e, 0x23, 0xaa, 0xe1, 0xeb, 0x96, 0x44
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
      0xd4,
      0xea,
      0x6d,
      0x7e,
      0x19,
      0x93,
      0xf3,
      0xde,
      0x86,
      0x62,
      0x1f,
      0xa8,
      0x65,
      0x6e,
      0x4b,
      0xbc
    ] => Some((
      633,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc2, 0xab, 0xdc, 0x34, 0xd5, 0x8d, 0xe2, 0xbb, 0x61, 0x97, 0x23, 0x6f, 0xb7, 0x4d, 0xe7, 0x54, 0x33, 0xe8,
            0x99, 0xf6, 0x83, 0x10, 0x29, 0x4c, 0x75, 0x7a, 0xe7, 0x1b, 0x3e, 0x5e, 0x90, 0x25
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
      0xce,
      0xf8,
      0xe8,
      0xb6,
      0x30,
      0x34,
      0x73,
      0x3f,
      0x22,
      0x28,
      0xfd,
      0xcb,
      0x3e,
      0xe5,
      0xbc,
      0x29
    ] => Some((
      634,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6c, 0x56, 0xe9, 0x01, 0x4f, 0xe1, 0xe5, 0x8e, 0x67, 0x53, 0x66, 0xbe, 0xb7, 0x61, 0x1c, 0xfd, 0x49, 0xac,
            0x3a, 0x3c, 0xc7, 0x24, 0x32, 0x9c, 0x26, 0x60, 0x6c, 0x67, 0xa1, 0x40, 0x16, 0x30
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
      0x75,
      0x39,
      0x1a,
      0x09,
      0x6b,
      0x14,
      0xf7,
      0xc2,
      0x4a,
      0x83,
      0xd4,
      0xc1,
      0xc6,
      0x45,
      0x92,
      0x52
    ] => Some((
      635,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf1, 0x70, 0x08, 0xa2, 0x41, 0xcd, 0x4f, 0x3e, 0xa5, 0x7b, 0x8b, 0x4c, 0x20, 0xa3, 0xb0, 0x81, 0x6f, 0x3b,
            0x8d, 0x9e, 0x01, 0x9c, 0xff, 0x11, 0xe3, 0xc4, 0x5d, 0xae, 0xfa, 0x74, 0x9a, 0x51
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
      0xb0,
      0x51,
      0xf2,
      0x23,
      0x55,
      0x49,
      0xb3,
      0xd1,
      0x41,
      0x4e,
      0x00,
      0x71,
      0x57,
      0xd3,
      0x0d,
      0x43
    ] => Some((
      636,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xff, 0xe9, 0xcd, 0x80, 0xd1, 0x1b, 0x0b, 0xe2, 0x24, 0xf6, 0x5b, 0x71, 0xec, 0xd3, 0xe2, 0xa0, 0xf7, 0x08,
            0x2d, 0x6a, 0x2b, 0x5b, 0x57, 0x92, 0xa4, 0x9e, 0x35, 0xdc, 0x7a, 0x98, 0x2c, 0x25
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
      0x59,
      0xed,
      0xc1,
      0x90,
      0x9f,
      0xba,
      0x93,
      0x0e,
      0xaa,
      0x63,
      0x73,
      0xf2,
      0xbe,
      0xe4,
      0xfe,
      0x5a
    ] => Some((
      637,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x00, 0x93, 0x3f, 0x44, 0x05, 0x33, 0xf0, 0xeb, 0x80, 0x26, 0x8e, 0xed, 0x8d, 0x6c, 0x1d, 0x10, 0xe7, 0x6b,
            0x5c, 0xcc, 0xba, 0xb1, 0x93, 0xe9, 0x88, 0x66, 0x58, 0xba, 0xd8, 0xad, 0x4b, 0x98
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
      0x1c,
      0x98,
      0x60,
      0x99,
      0x8f,
      0x80,
      0x20,
      0x55,
      0x93,
      0xc5,
      0x3a,
      0x18,
      0xa1,
      0xb2,
      0xac
    ] => Some((
      638,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7c, 0xa9, 0xb7, 0x13, 0x0d, 0x7b, 0x3b, 0xa3, 0x99, 0x39, 0xe8, 0xb8, 0x57, 0xf7, 0x74, 0x3b, 0x65, 0x0e,
            0x06, 0x0a, 0x2f, 0x65, 0xb4, 0xd7, 0xa3, 0xb5, 0xbf, 0x01, 0x7e, 0x60, 0x46, 0xe8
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
      0x44,
      0x46,
      0x16,
      0xa3,
      0x13,
      0xfe,
      0xf6,
      0x83,
      0x71,
      0xb3,
      0x44,
      0x84,
      0x0c,
      0x8b,
      0xa7,
      0x72
    ] => Some((
      639,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa1, 0xca, 0x09, 0xc8, 0x7f, 0x2b, 0xd3, 0x37, 0xae, 0x51, 0x1f, 0x98, 0x8b, 0x1f, 0x1f, 0x8f, 0xd9, 0x30,
            0x1f, 0x38, 0xc5, 0xa4, 0x22, 0xba, 0xcf, 0xe6, 0xbc, 0xcc, 0x3e, 0x11, 0x3c, 0xc3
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
    608 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_content_ui_category_3dacb8e9a2(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    609 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_crystalline_conflict_gameplay_feature_addon_id_3a8fe96f2c(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    610 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_crystalline_conflict_gameplay_feature_count_115b60cafe(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    611 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_echo_setting_979b02ca3d(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    612 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_gold_saucer_register_condition_addon_id_11bfb70015(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    613 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_gold_saucer_register_condition_count_a7de7f28c0(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    614 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_healers_per_party_01961a54a0(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    615 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_icon_79b02ca624(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    616 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_image_d2f41c4bc6(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    617 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_item_level_required_a70fd5828c(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    618 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_item_level_sync_149c14360e(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    619 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_journal_genre_dae70a4c37(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    620 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_loot_mode_type_ad7935ec44(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    621 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_melees_per_party_898e5daa29(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    622 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_num_parties_c35baaeb79(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    623 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_party_count_1b67fa57ac(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    624 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_penalty_timestamp_array_index_1ec4169a0c(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    625 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_queue_max_players_a9f9b358c6(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    626 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_queue_min_players_b994fb3cd1(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    627 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_ranged_per_party_a51eb999ca(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    628 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_required_ex_version_90d2d3299e(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    629 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_required_level_03fa45df6a(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    630 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_reward_reset_type_3c1daf146d(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    631 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_sort_key_d453b13d8c(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    632 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_synced_level_c266d8cd60(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    633 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_tanks_per_party_d4ea6d7e19(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    634 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_territory_type_cef8e8b630(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    635 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_time_limit_max_75391a096b(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    636 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_time_limit_b051f22355(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    637 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_total_dps_per_party_59edc1909f(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    638 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_unlock_criteria_991c986099(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    639 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_unlock_type_444616a313(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
