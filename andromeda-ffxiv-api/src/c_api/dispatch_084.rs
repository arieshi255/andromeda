use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x95,
      0xe9,
      0xe4,
      0xf7,
      0x71,
      0x36,
      0xfd,
      0x7d,
      0x1c,
      0xf6,
      0xb7,
      0xe9,
      0x83,
      0xd2,
      0x78,
      0x55
    ] => Some((
      2688,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe5, 0x60, 0x89, 0xfd, 0x39, 0xb3, 0x69, 0xed, 0x6f, 0x4a, 0x87, 0xbc, 0x5a, 0x09, 0x42, 0x64, 0x02, 0x66,
            0x72, 0x2f, 0xe3, 0x20, 0x89, 0xfd, 0xb7, 0x61, 0x8f, 0x3a, 0x03, 0xac, 0xd4, 0x4a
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
      0x6c,
      0xd6,
      0x88,
      0x51,
      0x78,
      0xc7,
      0xe4,
      0xdc,
      0xba,
      0x2b,
      0xc1,
      0xd7,
      0x81,
      0x95,
      0x78,
      0xf5
    ] => Some((
      2689,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe8, 0x68, 0x01, 0xd7, 0x2a, 0xa4, 0xfd, 0x21, 0x12, 0x44, 0xef, 0xc8, 0x59, 0x6e, 0x07, 0x6c, 0x91, 0x73,
            0xa4, 0xeb, 0xba, 0x41, 0x26, 0x39, 0x4e, 0x0c, 0xb7, 0x0e, 0x9a, 0xce, 0x77, 0x77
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
      0x67,
      0x99,
      0x81,
      0xd5,
      0xa0,
      0xf8,
      0x1d,
      0x84,
      0x8f,
      0x52,
      0x33,
      0xc8,
      0xa0,
      0x6a,
      0x83,
      0x31
    ] => Some((
      2690,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xca, 0xb6, 0xc7, 0x86, 0xd1, 0xbc, 0x52, 0x84, 0xa1, 0xd2, 0xf7, 0x70, 0x66, 0x37, 0xa7, 0xe1, 0xd7, 0xfd,
            0x78, 0x38, 0x3b, 0xb6, 0x3f, 0x1a, 0x6a, 0x8f, 0x38, 0x40, 0x1a, 0x60, 0x5c, 0x1b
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
      0x45,
      0xc4,
      0xa2,
      0x11,
      0x1e,
      0x56,
      0xa7,
      0xaf,
      0xde,
      0x7e,
      0x67,
      0x47,
      0x6c,
      0x6b,
      0xc5,
      0xec
    ] => Some((
      2691,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xec, 0x77, 0x3a, 0x18, 0x04, 0x01, 0xbe, 0x6e, 0x44, 0x9d, 0xea, 0x8e, 0x27, 0x5c, 0x74, 0xf1, 0xe9, 0xc4,
            0xbb, 0xf2, 0xe6, 0x55, 0xb5, 0xf0, 0x31, 0x15, 0x1b, 0x2a, 0x48, 0xfd, 0x5f, 0x7c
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
      0xb6,
      0xd6,
      0xfa,
      0x62,
      0xe9,
      0xe0,
      0x64,
      0x9b,
      0x5d,
      0xaf,
      0x61,
      0x18,
      0xc3,
      0xa2,
      0xfe,
      0x2e
    ] => Some((
      2692,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xea, 0xb2, 0x19, 0xd7, 0xce, 0xa5, 0x7e, 0x8a, 0xfc, 0x31, 0xdd, 0x97, 0xdd, 0x1e, 0xb5, 0x1e, 0x1a, 0x23,
            0x36, 0xec, 0xcf, 0x73, 0xfb, 0x91, 0x00, 0x2f, 0x5f, 0x4b, 0x4d, 0xbc, 0xbc, 0x4a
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
      0xb6,
      0x3e,
      0xac,
      0x2b,
      0xfb,
      0xc8,
      0xe5,
      0xd4,
      0xe0,
      0xb1,
      0xe4,
      0x8f,
      0x47,
      0x8c,
      0xe5,
      0x3f
    ] => Some((
      2693,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcd, 0x5b, 0xf1, 0xb2, 0xe8, 0xbe, 0x97, 0x79, 0x77, 0x18, 0x5c, 0x2e, 0x91, 0xa4, 0x5f, 0x2e, 0xb7, 0xd4,
            0xf7, 0xef, 0xbe, 0xc1, 0xed, 0xc9, 0x0e, 0x03, 0x7e, 0xbc, 0xc5, 0x09, 0x42, 0x5d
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
      0x4b,
      0x28,
      0x63,
      0x1f,
      0xbc,
      0x9f,
      0x20,
      0x71,
      0xcb,
      0xe0,
      0xcb,
      0x7b,
      0x07,
      0xf8,
      0xe5,
      0x65
    ] => Some((
      2694,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x85, 0x74, 0x1b, 0x77, 0xd2, 0xda, 0x04, 0x8e, 0x49, 0x2e, 0x55, 0x87, 0x7c, 0x30, 0x16, 0xd8, 0xdf, 0x36,
            0xaf, 0x5c, 0x20, 0xba, 0xf0, 0xe3, 0x49, 0xc6, 0x4c, 0x10, 0xbe, 0xf8, 0x52, 0xd8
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
      0xd6,
      0x7c,
      0xd7,
      0x47,
      0xce,
      0xe5,
      0x7c,
      0x22,
      0x97,
      0x84,
      0xd4,
      0x73,
      0xee,
      0xdf,
      0x71
    ] => Some((
      2695,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7c, 0xcf, 0x18, 0x4b, 0x9e, 0xe2, 0xed, 0x46, 0x58, 0xd1, 0x91, 0xd4, 0xad, 0x49, 0x7b, 0xee, 0x15, 0xc9,
            0xea, 0x58, 0x9c, 0x42, 0x65, 0x75, 0xb7, 0x64, 0x85, 0x3a, 0x55, 0x9d, 0x0a, 0x63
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
      0x73,
      0x49,
      0x9f,
      0xd9,
      0x18,
      0xe9,
      0x07,
      0x00,
      0xb7,
      0x03,
      0x7e,
      0x53,
      0xe3,
      0xf9,
      0x93,
      0xa9
    ] => Some((
      2696,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9e, 0x00, 0x13, 0x0b, 0x8a, 0x91, 0xf9, 0xc7, 0x41, 0x80, 0x1f, 0x2b, 0xaf, 0xfb, 0x6b, 0xa4, 0x9f, 0x5c,
            0x96, 0x1a, 0x6c, 0x93, 0x14, 0x19, 0xab, 0xfa, 0x6b, 0xba, 0x65, 0x04, 0xb1, 0x21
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
      0x2b,
      0x0d,
      0xc3,
      0x71,
      0x01,
      0x4f,
      0xa3,
      0xc1,
      0x60,
      0xcf,
      0xf2,
      0x0f,
      0x0f,
      0xaf,
      0xe3,
      0x77
    ] => Some((
      2697,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x02, 0xe0, 0x6f, 0x5c, 0x9f, 0x6f, 0x7d, 0x09, 0xf4, 0x2c, 0x35, 0x7b, 0x1e, 0xe0, 0xb2, 0xb0, 0xb2, 0x5c,
            0x05, 0x6c, 0xcb, 0x71, 0xd3, 0x2a, 0xd0, 0x88, 0xc2, 0xef, 0x1a, 0xa4, 0x54, 0xac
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
      0xf8,
      0xfe,
      0xd2,
      0xa9,
      0xc9,
      0x4f,
      0xbf,
      0xc8,
      0xed,
      0x23,
      0xc0,
      0xa0,
      0x99,
      0xc0,
      0xc4,
      0xc5
    ] => Some((
      2698,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x37, 0x65, 0xa7, 0x46, 0x21, 0x4c, 0x0f, 0x62, 0xc8, 0xda, 0x51, 0x9a, 0xb8, 0xba, 0xfa, 0xad, 0x58, 0x06,
            0x5a, 0x8e, 0x4a, 0x9e, 0xaa, 0xb7, 0x5b, 0xa9, 0x8f, 0x7b, 0xaf, 0xd9, 0xb7, 0xb4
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
      0x01,
      0x65,
      0xf3,
      0x6c,
      0xf3,
      0xa4,
      0xce,
      0x84,
      0x11,
      0x48,
      0xc2,
      0x50,
      0xa8,
      0xca,
      0x8b,
      0x12
    ] => Some((
      2699,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4f, 0xcc, 0x65, 0x83, 0xab, 0x59, 0x5b, 0xe6, 0x2c, 0x13, 0x25, 0x57, 0xd3, 0x69, 0x81, 0xb9, 0xd6, 0x53,
            0xc7, 0xa8, 0xd7, 0x7e, 0xda, 0x37, 0x06, 0xd9, 0x3a, 0xa2, 0x47, 0x13, 0x70, 0x57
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
      0x61,
      0xb0,
      0x0d,
      0x72,
      0x6d,
      0x45,
      0x7a,
      0x26,
      0x35,
      0x8f,
      0x2c,
      0x81,
      0x81,
      0x49,
      0x8f,
      0xed
    ] => Some((
      2700,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1b, 0xbd, 0xa6, 0x2d, 0x47, 0x91, 0xa6, 0x9a, 0x0b, 0x57, 0x4a, 0xa4, 0x36, 0x97, 0xfe, 0x9f, 0x4d, 0x7b,
            0x89, 0x28, 0x55, 0x16, 0xf8, 0xd5, 0x6d, 0x46, 0xe2, 0x75, 0x58, 0xd2, 0x9a, 0xd7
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
      0xfa,
      0x05,
      0xb7,
      0x3d,
      0xd7,
      0x2c,
      0x13,
      0x4a,
      0x39,
      0x16,
      0xed,
      0xd1,
      0xca,
      0xc5,
      0x2a
    ] => Some((
      2701,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x46, 0x6b, 0xb9, 0xeb, 0x07, 0x29, 0x48, 0xd4, 0x77, 0x51, 0x62, 0xf7, 0x0c, 0xdf, 0xa1, 0x9a, 0x31, 0xa9,
            0x04, 0x05, 0x42, 0x17, 0x43, 0xf7, 0xd6, 0xfd, 0x09, 0x85, 0x40, 0x25, 0x41, 0xd6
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
      0x9b,
      0x6e,
      0x1d,
      0xe8,
      0xb7,
      0x59,
      0x12,
      0x4a,
      0xd4,
      0x53,
      0x74,
      0xcc,
      0x0e,
      0x57,
      0x2f,
      0xc4
    ] => Some((
      2702,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x28, 0x55, 0xb9, 0xeb, 0x73, 0x9d, 0x82, 0x66, 0x69, 0xfd, 0x7a, 0xcb, 0x2f, 0xd4, 0xe8, 0xa0, 0x75, 0xe5,
            0x29, 0x74, 0x7c, 0xfa, 0x33, 0xab, 0xa8, 0xca, 0x9d, 0x66, 0xeb, 0xf7, 0x49, 0x58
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
      0x5e,
      0x2e,
      0xaa,
      0x34,
      0x23,
      0x87,
      0x01,
      0xb4,
      0xc7,
      0x68,
      0x7b,
      0xf1,
      0xc9,
      0xcd,
      0x5c,
      0xc5
    ] => Some((
      2703,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x49, 0x31, 0xc0, 0x1f, 0x75, 0x84, 0xb2, 0x68, 0x20, 0xc0, 0x31, 0x79, 0xd8, 0xab, 0x91, 0x02, 0x82, 0x15,
            0x96, 0x4f, 0x22, 0x7c, 0xa3, 0xa8, 0x9c, 0x9f, 0x8a, 0x6b, 0x7b, 0x48, 0x4a, 0xc7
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
      0x6d,
      0xba,
      0xd5,
      0xdc,
      0xd8,
      0xd8,
      0x4f,
      0xb8,
      0x24,
      0x48,
      0x10,
      0x37,
      0x04,
      0x05,
      0x26,
      0xb3
    ] => Some((
      2704,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x91, 0x98, 0x8e, 0x92, 0x75, 0xf7, 0xb5, 0xaa, 0x84, 0xa6, 0x03, 0xd6, 0xec, 0x4f, 0xed, 0xdf, 0x7a, 0x7e,
            0x1e, 0xc3, 0xfb, 0x97, 0x07, 0x60, 0x16, 0x15, 0x44, 0x4a, 0x90, 0xa9, 0x10, 0x0d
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
      0x40,
      0x3d,
      0x4f,
      0xf2,
      0x82,
      0x78,
      0x0d,
      0x8c,
      0x64,
      0x59,
      0x9a,
      0xdd,
      0xe8,
      0xab,
      0xf9,
      0x4a
    ] => Some((
      2705,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb1, 0xcc, 0x89, 0xd4, 0xa4, 0x16, 0x6e, 0x03, 0x80, 0x84, 0x21, 0xda, 0xa6, 0x1a, 0xf9, 0xd9, 0x8b, 0xa5,
            0xd5, 0xc7, 0xd3, 0xd1, 0xb4, 0xb4, 0x1c, 0x19, 0x30, 0xf4, 0xe5, 0x68, 0x93, 0x3c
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
      0x0b,
      0x82,
      0x71,
      0x49,
      0xbf,
      0xd3,
      0xa1,
      0x08,
      0x1a,
      0x37,
      0xa5,
      0x24,
      0xea,
      0xba,
      0x50,
      0x71
    ] => Some((
      2706,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc8, 0x00, 0x26, 0xfb, 0x48, 0x8a, 0x96, 0x7b, 0xff, 0x3e, 0x57, 0x66, 0x8f, 0x68, 0x79, 0x5e, 0xfb, 0x4f,
            0x32, 0x3e, 0xf6, 0xb2, 0x3a, 0xd7, 0x4d, 0x39, 0x86, 0x45, 0x86, 0x2f, 0x12, 0x2b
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
      0xe6,
      0xcd,
      0x4f,
      0x85,
      0xa8,
      0xa5,
      0x34,
      0xec,
      0x71,
      0xf8,
      0x01,
      0xd1,
      0xb0,
      0x79,
      0x53,
      0x72
    ] => Some((
      2707,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdf, 0xc1, 0xc4, 0xd0, 0xca, 0xe5, 0x69, 0x77, 0x63, 0x01, 0xcb, 0xde, 0x7a, 0x44, 0x9f, 0xc1, 0x1e, 0x44,
            0x64, 0x68, 0x58, 0x14, 0xc1, 0x39, 0x51, 0xa4, 0xb5, 0xab, 0x92, 0xe9, 0x9b, 0xa9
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
      0x04,
      0x42,
      0x57,
      0xf4,
      0x2b,
      0xf7,
      0x7e,
      0x7f,
      0x1e,
      0x83,
      0x23,
      0x82,
      0xf8,
      0xdc,
      0x6f,
      0x9a
    ] => Some((
      2708,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x90, 0x97, 0x7d, 0xd6, 0xf7, 0xed, 0x60, 0x8d, 0xbe, 0xda, 0x6b, 0xf4, 0x92, 0xc2, 0xe8, 0xec, 0x80, 0x4e,
            0x0f, 0x71, 0x5b, 0x0c, 0x8d, 0x9d, 0x56, 0xb8, 0xbe, 0xe9, 0xcc, 0x22, 0x4b, 0x6c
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
      0x56,
      0x30,
      0x43,
      0xa5,
      0x26,
      0x8c,
      0x47,
      0x40,
      0xca,
      0x31,
      0xa2,
      0x97,
      0x9d,
      0x4b,
      0x4f,
      0xda
    ] => Some((
      2709,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x19, 0x89, 0x9e, 0xf6, 0x34, 0x00, 0x1c, 0x26, 0xfa, 0x0c, 0x52, 0x4a, 0x7d, 0x61, 0xcf, 0xbe, 0x9e, 0xf4,
            0x61, 0x1c, 0xc2, 0xea, 0x9f, 0xb4, 0xbd, 0x56, 0xa8, 0x29, 0xc9, 0xb1, 0x46, 0x4b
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
      0x95,
      0x5f,
      0x4f,
      0x50,
      0xea,
      0xce,
      0xed,
      0x70,
      0x96,
      0x77,
      0xa1,
      0x9e,
      0x84,
      0x35,
      0x9a,
      0xb3
    ] => Some((
      2710,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc2, 0xbe, 0xa6, 0xe9, 0x7b, 0x32, 0x19, 0x4b, 0x60, 0xa8, 0xb9, 0x76, 0x84, 0xa6, 0x48, 0x69, 0x38, 0x18,
            0x2d, 0xfb, 0x1f, 0x70, 0xda, 0xc8, 0xb8, 0x30, 0x26, 0xa6, 0xed, 0xe1, 0x53, 0xc4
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
      0x4e,
      0x05,
      0xb1,
      0x3b,
      0xe5,
      0x04,
      0xfe,
      0x5d,
      0x67,
      0x29,
      0x1d,
      0x31,
      0x8e,
      0x58,
      0xd3,
      0xed
    ] => Some((
      2711,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x91, 0x51, 0xa2, 0xbd, 0x37, 0x6a, 0x41, 0x3d, 0x03, 0x65, 0xc1, 0xf6, 0x19, 0x70, 0x7e, 0x65, 0x34, 0x89,
            0xdf, 0x80, 0x16, 0x91, 0xbd, 0x35, 0x58, 0x7c, 0x6c, 0x0e, 0x33, 0x3e, 0x61, 0x3a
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
      0x08,
      0x71,
      0x53,
      0x15,
      0x4e,
      0xb4,
      0xa6,
      0x44,
      0xee,
      0x7f,
      0x82,
      0xcf,
      0xa4,
      0xdb,
      0x1e,
      0x94
    ] => Some((
      2712,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x49, 0x38, 0xb0, 0x7c, 0x0d, 0x85, 0x0c, 0xb6, 0xb3, 0x20, 0xde, 0x68, 0x78, 0x66, 0x56, 0x6d, 0xfd, 0x45,
            0xd1, 0xfa, 0xf6, 0x9f, 0x31, 0x13, 0xa5, 0x79, 0xd6, 0xde, 0xee, 0x27, 0x36, 0x08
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
      0x81,
      0xca,
      0xa0,
      0x39,
      0x2a,
      0xcd,
      0x37,
      0x04,
      0xa6,
      0x08,
      0x3a,
      0x14,
      0x21,
      0x31,
      0x67,
      0x39
    ] => Some((
      2713,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcf, 0xa7, 0x9b, 0x7b, 0x99, 0x7a, 0x1c, 0x1e, 0x82, 0x72, 0xc5, 0x93, 0x51, 0xe6, 0x52, 0x3d, 0x11, 0x29,
            0x0f, 0x6a, 0xb5, 0x53, 0xaf, 0x79, 0x03, 0x13, 0x9f, 0x6d, 0x18, 0x2b, 0xfe, 0x32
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
      0x93,
      0x8c,
      0x92,
      0xf3,
      0xc2,
      0xa9,
      0x68,
      0xff,
      0xaf,
      0xbd,
      0x98,
      0xe1,
      0x98,
      0xef,
      0x72,
      0xf8
    ] => Some((
      2714,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfc, 0x8a, 0xd2, 0x0b, 0x6d, 0x01, 0x13, 0x6c, 0xad, 0xf9, 0xcb, 0x44, 0xf3, 0x08, 0x15, 0x89, 0x95, 0x08,
            0x3a, 0xc6, 0xa2, 0xb1, 0xda, 0x0b, 0x30, 0xa9, 0xb8, 0xdd, 0x24, 0x68, 0xfa, 0x35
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
      0x1e,
      0x1b,
      0x3d,
      0x23,
      0x99,
      0xfe,
      0x7a,
      0x18,
      0x12,
      0x74,
      0xc1,
      0x0b,
      0xbc,
      0xc7,
      0xd7,
      0xb3
    ] => Some((
      2715,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x53, 0x69, 0xfa, 0x52, 0x4b, 0x91, 0x4f, 0x9a, 0xe1, 0x60, 0x17, 0xa6, 0xbe, 0x81, 0x1d, 0x17, 0x18, 0xb3,
            0x86, 0xfa, 0x23, 0xb0, 0xe0, 0x55, 0xec, 0x78, 0x47, 0x0b, 0x6d, 0xfa, 0x21, 0x6a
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
      0xc0,
      0xbe,
      0x2c,
      0x9c,
      0x65,
      0x8d,
      0xcb,
      0x9c,
      0xec,
      0xd1,
      0x03,
      0xbc,
      0xed,
      0x8b,
      0x8d,
      0xed
    ] => Some((
      2716,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1c, 0x3f, 0x16, 0x11, 0x7d, 0xb9, 0xb1, 0xba, 0xe1, 0x42, 0xcb, 0x3d, 0xbd, 0x3a, 0x38, 0xaa, 0x34, 0xa2,
            0x15, 0xfb, 0x21, 0x04, 0x67, 0xda, 0x9d, 0x54, 0x63, 0xdc, 0x65, 0x02, 0xfb, 0x8a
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
      0x71,
      0xc6,
      0x00,
      0x1b,
      0xe9,
      0x8a,
      0x8f,
      0x72,
      0xa2,
      0x3a,
      0x17,
      0x2f,
      0x88,
      0xb5,
      0xcd,
      0x98
    ] => Some((
      2717,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3a, 0x39, 0xe6, 0x05, 0x78, 0x6e, 0x51, 0x02, 0x7f, 0xc3, 0x38, 0xf3, 0x74, 0xfd, 0xf5, 0xac, 0x50, 0x5a,
            0x8b, 0x70, 0x46, 0xc6, 0x97, 0x3b, 0xf9, 0x8c, 0x7c, 0x5e, 0xd7, 0xe8, 0xfa, 0x65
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
      0xaf,
      0xea,
      0x2b,
      0x35,
      0x7c,
      0xf3,
      0x10,
      0x99,
      0xf4,
      0x0c,
      0xda,
      0xe6,
      0x7a,
      0xad,
      0x78,
      0x79
    ] => Some((
      2718,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x52, 0xce, 0xa0, 0x26, 0x95, 0x30, 0xb6, 0x2b, 0x08, 0xc0, 0x80, 0xef, 0x9b, 0x84, 0x4c, 0x1d, 0xb0, 0x45,
            0xe1, 0x93, 0x65, 0x41, 0x82, 0xa9, 0x69, 0xbd, 0x4a, 0x32, 0x09, 0xd4, 0x3b, 0x69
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
      0x6b,
      0x37,
      0x46,
      0x18,
      0x00,
      0x40,
      0x40,
      0x87,
      0x2b,
      0xfb,
      0xe2,
      0x35,
      0x65,
      0x67,
      0x59,
      0xe1
    ] => Some((
      2719,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf2, 0xc5, 0xa4, 0x84, 0x83, 0xc0, 0x8c, 0x07, 0x50, 0x3f, 0x85, 0xe0, 0x67, 0x0f, 0x9b, 0xf5, 0x8a, 0x7c,
            0x03, 0xc9, 0x32, 0x76, 0x68, 0x85, 0xe8, 0xa9, 0xf3, 0xc5, 0xca, 0x57, 0xa3, 0xb7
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
    2688 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitManager::update_draw_order_indexes_95e9e4f771(
        receiver as *mut crate::native::component::gui::AtkUnitManager,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2689 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkValue::copy_6cd6885178(
        receiver as *mut crate::native::component::gui::AtkValue,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkValue
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2690 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkValue::copy_vector_value_679981d5a0(
        receiver as *mut crate::native::component::gui::AtkValue,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::AtkValue
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2691 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkValue::create_vector_45c4a2111e(
        receiver as *mut crate::native::component::gui::AtkValue,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2692 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkValue::ctor_copy_b6d6fa62e9(
        receiver as *mut crate::native::component::gui::AtkValue,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkValue
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2693 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkValue::dtor_b63eac2bfb(
        receiver as *mut crate::native::component::gui::AtkValue,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2694 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkValue::equal_to_4b28631fbc(
        receiver as *mut crate::native::component::gui::AtkValue,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkValue
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2695 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkValue::get_int_18d67cd747(
        receiver as *mut crate::native::component::gui::AtkValue,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    2696 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkValue::get_vector_size_73499fd918(
        receiver as *mut crate::native::component::gui::AtkValue,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    2697 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkValue::get_vector_value_2b0dc37101(
        receiver as *mut crate::native::component::gui::AtkValue,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2698 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkValue::release_managed_memory_internal_f8fed2a9c9(
        receiver as *mut crate::native::component::gui::AtkValue,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2699 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkValue::set_string_0165f36cf3(
        receiver as *mut crate::native::component::gui::AtkValue,
        context,
        (check(args, 0, 11, 8)?) as *mut u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2700 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkValue::set_vector_size_61b00d726d(
        receiver as *mut crate::native::component::gui::AtkValue,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2701 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkValue::set_vector_value_b2fa05b73d(
        receiver as *mut crate::native::component::gui::AtkValue,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::AtkValue
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2702 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::ListComponentCallBackInterface::dtor_9b6e1de8b7(
        receiver as *mut crate::native::component::gui::ListComponentCallBackInterface,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2703 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::NumberArrayData::initialize_5e2eaa3423(
        receiver as *mut crate::native::component::gui::NumberArrayData,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2704 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::NumberArrayData::set_value_6dbad5dcd8(
        receiver as *mut crate::native::component::gui::NumberArrayData,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32,
        (check_bool(args, 2)?) as u8,
        (check_bool(args, 3)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2705 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::NumberArrayData::set_value_forced_403d4ff282(
        receiver as *mut crate::native::component::gui::NumberArrayData,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2706 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::NumberArrayData::set_value_if_different_0b827149bf(
        receiver as *mut crate::native::component::gui::NumberArrayData,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2707 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::NumberArrayData::set_value_unsuppressable_e6cd4f85a8(
        receiver as *mut crate::native::component::gui::NumberArrayData,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32,
        (check_bool(args, 2)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2708 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::StringArrayData::set_value_and_update_utf8_044257f42b(
        receiver as *mut crate::native::component::gui::StringArrayData,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check_bool(args, 2)?) as u8,
        (check_bool(args, 3)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2709 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::StringArrayData::set_value_forced_563043a526(
        receiver as *mut crate::native::component::gui::StringArrayData,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut u8,
        (check_bool(args, 2)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2710 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::StringArrayData::set_value_forced_utf8_955f4f50ea(
        receiver as *mut crate::native::component::gui::StringArrayData,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check_bool(args, 2)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2711 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::StringArrayData::set_value_if_different_4e05b13be5(
        receiver as *mut crate::native::component::gui::StringArrayData,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2712 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::StringArrayData::set_value_if_different_utf8_087153154e(
        receiver as *mut crate::native::component::gui::StringArrayData,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::system::string::Utf8String
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2713 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::StringArrayData::set_value_utf8_81caa0392a(
        receiver as *mut crate::native::component::gui::StringArrayData,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check_bool(args, 2)?) as u8,
        (check_bool(args, 3)?) as u8,
        (check_bool(args, 4)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2714 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::log::LogModule::add_log_message_raw_string_938c92f3c2(
        receiver as *mut crate::native::component::log::LogModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    2715 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::log::LogModule::clear_log_1e1b3d2399(
        receiver as *mut crate::native::component::log::LogModule,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2716 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::log::LogModule::get_current_log_index_c0be2c9c65(
        receiver as *mut crate::native::component::log::LogModule,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    2717 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::log::LogModule::get_log_message_count_71c6001be9(
        receiver as *mut crate::native::component::log::LogModule,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    2718 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::log::LogModule::get_log_message_overflow_afea2b357c(
        receiver as *mut crate::native::component::log::LogModule,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    2719 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::log::LogModule::get_log_message_raw_6b37461800(
        receiver as *mut crate::native::component::log::LogModule,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
