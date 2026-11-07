use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xac,
      0xf4,
      0x49,
      0xb6,
      0x8d,
      0x9b,
      0x1d,
      0x4b,
      0x1b,
      0xe3,
      0x26,
      0x22,
      0xe8,
      0xe0,
      0x7f,
      0xac
    ] => Some((
      2560,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xde, 0x7e, 0xa2, 0xb4, 0x5d, 0xc3, 0x04, 0xd9, 0x74, 0xce, 0x25, 0x99, 0xc3, 0xe8, 0x40, 0x05, 0xb0, 0x59,
            0x81, 0x3a, 0x4c, 0x71, 0x6e, 0xa5, 0x7a, 0xd1, 0x4a, 0x0d, 0x29, 0x7a, 0xc6, 0x45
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
      0xd0,
      0x45,
      0x98,
      0x13,
      0xe0,
      0xb3,
      0x6d,
      0xfb,
      0x7d,
      0x54,
      0xff,
      0xbc,
      0x1a,
      0xf0,
      0xbb,
      0xb8
    ] => Some((
      2561,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x00, 0xa2, 0x7d, 0xb5, 0x31, 0x21, 0x13, 0xc6, 0x6a, 0x4f, 0x1f, 0xcc, 0xbc, 0x24, 0xe2, 0x6c, 0x2e, 0x67,
            0x54, 0xac, 0x1d, 0xac, 0xfb, 0x28, 0x8a, 0xee, 0x7f, 0xd5, 0xe7, 0xae, 0xd9, 0x33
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
      0x90,
      0xb1,
      0x41,
      0x37,
      0x2b,
      0x02,
      0xb9,
      0xf5,
      0x06,
      0xb5,
      0x58,
      0x9d,
      0x7c,
      0x6e,
      0xac,
      0x96
    ] => Some((
      2562,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9f, 0x20, 0x48, 0x4d, 0x84, 0xd4, 0x5b, 0xd0, 0x71, 0x8f, 0x94, 0x28, 0x30, 0xc4, 0x04, 0x4a, 0x36, 0x0b,
            0x89, 0x7b, 0x2e, 0x7b, 0x48, 0x3b, 0x85, 0x95, 0xba, 0x87, 0x26, 0xca, 0xaa, 0xfd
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
      0xca,
      0x33,
      0x8d,
      0x5f,
      0x7d,
      0xd6,
      0xdd,
      0x01,
      0xa7,
      0x38,
      0xb2,
      0x06,
      0xf7,
      0x0e,
      0x62,
      0x2b
    ] => Some((
      2563,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x03, 0xba, 0x51, 0x5d, 0x49, 0x2c, 0x22, 0xa2, 0x24, 0x92, 0xcd, 0x82, 0x84, 0xc0, 0x89, 0xfa, 0x1d, 0xae,
            0x4d, 0x86, 0x41, 0x00, 0xdd, 0x85, 0x57, 0x7b, 0x0b, 0x29, 0xcb, 0xfa, 0x59, 0x10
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
      0x89,
      0x01,
      0xb4,
      0xae,
      0xc9,
      0xa1,
      0x39,
      0x25,
      0xd0,
      0x47,
      0x83,
      0x22,
      0x93,
      0x6c,
      0x9e,
      0xca
    ] => Some((
      2564,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x09, 0xc4, 0xdc, 0xe1, 0x6f, 0xd6, 0x5a, 0x32, 0x0c, 0x0f, 0x3e, 0x2e, 0x2a, 0xed, 0x72, 0x9f, 0x51, 0x82,
            0xec, 0x39, 0x99, 0xfb, 0x56, 0xbb, 0xb5, 0x60, 0x37, 0xbe, 0x4e, 0x66, 0x7a, 0xea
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
      0xb9,
      0x9d,
      0xc8,
      0xee,
      0xba,
      0x45,
      0xfb,
      0x65,
      0x60,
      0x08,
      0xb8,
      0x70,
      0xf7,
      0x3c,
      0x38,
      0x62
    ] => Some((
      2565,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x11, 0x46, 0x43, 0x3e, 0x03, 0x8e, 0xc9, 0xea, 0xce, 0xac, 0xcd, 0xd3, 0xb5, 0xad, 0x75, 0x5b, 0x9a, 0x23,
            0xd6, 0x23, 0xd8, 0xb1, 0x79, 0x34, 0x56, 0xe7, 0x4e, 0xbf, 0x92, 0xe4, 0x42, 0x88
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
      0x4d,
      0x3e,
      0x71,
      0xf4,
      0x50,
      0xa9,
      0x86,
      0x56,
      0xbc,
      0x69,
      0xa1,
      0xf1,
      0xa2,
      0x63,
      0x3d
    ] => Some((
      2566,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf7, 0x13, 0xd6, 0x58, 0x3f, 0xaf, 0x69, 0x08, 0x32, 0x15, 0x0b, 0x92, 0xe3, 0x9f, 0x53, 0xbe, 0x57, 0xb9,
            0x57, 0x9b, 0xd4, 0xd0, 0xe0, 0x37, 0xfb, 0xe5, 0x72, 0x93, 0x7e, 0xd2, 0x83, 0xd4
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
      0x91,
      0x7f,
      0x39,
      0xec,
      0xae,
      0x88,
      0xae,
      0x74,
      0x56,
      0x76,
      0xd6,
      0xa4,
      0x79,
      0xdf,
      0x13,
      0x10
    ] => Some((
      2567,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8c, 0x6a, 0xe9, 0x4f, 0x8b, 0xf0, 0x5e, 0x8f, 0x31, 0x95, 0xbb, 0xae, 0x11, 0x3f, 0x55, 0x83, 0x04, 0x2e,
            0x03, 0x35, 0xbd, 0xc8, 0xa8, 0x7d, 0xce, 0x95, 0x64, 0xe7, 0x73, 0x3e, 0xb8, 0x26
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
      0xf5,
      0x81,
      0xe1,
      0x4f,
      0x07,
      0xfc,
      0xaf,
      0xc0,
      0x94,
      0xd2,
      0xdd,
      0x58,
      0xca,
      0xac,
      0xf6,
      0x83
    ] => Some((
      2568,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa5, 0x80, 0x40, 0x2a, 0x7b, 0x64, 0x44, 0x05, 0x55, 0x6a, 0x2f, 0x0e, 0xb7, 0x38, 0x22, 0x41, 0x6b, 0xf6,
            0x6b, 0x4d, 0xc1, 0x4d, 0x5a, 0xa4, 0xd7, 0x0b, 0x9c, 0x96, 0x52, 0x9e, 0xd9, 0x5c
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
      0x62,
      0xc3,
      0x2c,
      0xbb,
      0x55,
      0x6d,
      0x69,
      0x3e,
      0xc8,
      0xe3,
      0x5d,
      0xbd,
      0x13,
      0x74,
      0x19,
      0xcf
    ] => Some((
      2569,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc3, 0x02, 0xae, 0xf9, 0x5e, 0x65, 0x3f, 0xf2, 0x19, 0x30, 0x44, 0xbc, 0xd8, 0x50, 0x3a, 0xe8, 0x1d, 0xe8,
            0x4c, 0xcf, 0x90, 0x08, 0xa8, 0x96, 0xb7, 0x6e, 0xc4, 0x0f, 0x39, 0x04, 0x86, 0x1f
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
      0xc8,
      0xca,
      0xd3,
      0x01,
      0x23,
      0x61,
      0xed,
      0xb0,
      0xf6,
      0xb4,
      0xdd,
      0x00,
      0x50,
      0xec,
      0x09,
      0x10
    ] => Some((
      2570,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcb, 0x11, 0x26, 0x8d, 0x3b, 0x1d, 0x8b, 0x96, 0xee, 0x0e, 0x35, 0x19, 0x7b, 0x7e, 0xc9, 0x93, 0x81, 0x82,
            0x7d, 0x06, 0xfd, 0x52, 0x25, 0x20, 0x5b, 0xdc, 0x87, 0x9a, 0x53, 0xd1, 0x8c, 0x7d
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
      0x2b,
      0x22,
      0x1f,
      0x80,
      0xa1,
      0x99,
      0x90,
      0xcd,
      0xd2,
      0xc7,
      0xf9,
      0x2e,
      0x44,
      0x51,
      0x14,
      0x0f
    ] => Some((
      2571,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6a, 0xb8, 0xda, 0xfc, 0x54, 0x52, 0x4b, 0x95, 0xf6, 0x6d, 0xf1, 0x02, 0x2c, 0x95, 0x42, 0x5b, 0xd2, 0x60,
            0x35, 0x0e, 0x8a, 0x5d, 0xd1, 0x21, 0xb9, 0x77, 0x84, 0x6d, 0x3b, 0xee, 0x44, 0x47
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
      0x3f,
      0xa3,
      0x06,
      0xfd,
      0xd2,
      0xd6,
      0x65,
      0x49,
      0x9b,
      0x7f,
      0xfa,
      0x7a,
      0xd3,
      0x71,
      0x0c,
      0xa5
    ] => Some((
      2572,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3d, 0x96, 0x28, 0x12, 0xff, 0x37, 0x74, 0x5f, 0xe1, 0xa2, 0xf9, 0x7c, 0x72, 0x8b, 0xb1, 0x14, 0xa8, 0x0c,
            0x14, 0xe3, 0x29, 0x69, 0xa4, 0x90, 0xaa, 0xf0, 0xc6, 0xa1, 0xe2, 0xc0, 0xc2, 0x66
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
      0xb4,
      0x82,
      0xd7,
      0x1f,
      0xc8,
      0xaa,
      0x58,
      0x6d,
      0x19,
      0x9b,
      0xc3,
      0xe9,
      0xec,
      0xa2,
      0xee,
      0x95
    ] => Some((
      2573,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x36, 0xfb, 0xf1, 0x65, 0x34, 0x56, 0xc2, 0x6f, 0xa0, 0x84, 0x1d, 0x82, 0x00, 0xb5, 0xd0, 0xc3, 0x3a, 0x6d,
            0x49, 0x30, 0x75, 0x39, 0xe9, 0x67, 0x92, 0xfd, 0x19, 0x9c, 0x6f, 0x66, 0x17, 0xb7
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
      0x65,
      0x4c,
      0x61,
      0x48,
      0x2b,
      0x94,
      0xa1,
      0xfe,
      0xe0,
      0x45,
      0x59,
      0x73,
      0x71,
      0x24,
      0x4f,
      0x85
    ] => Some((
      2574,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4f, 0xca, 0x17, 0xce, 0xc2, 0x9d, 0x45, 0xcc, 0xf6, 0x25, 0x4a, 0xcc, 0x77, 0x73, 0xcd, 0x39, 0x9b, 0x44,
            0x6c, 0x88, 0x3a, 0x21, 0x06, 0x00, 0xc4, 0x62, 0x5f, 0x97, 0xd2, 0x86, 0x4f, 0xb2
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
      0xff,
      0xad,
      0xe7,
      0x5f,
      0xcf,
      0x19,
      0xad,
      0x18,
      0xe8,
      0x8d,
      0x6b,
      0x88,
      0x24,
      0x4b,
      0xb1,
      0x11
    ] => Some((
      2575,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x20, 0xe5, 0xe7, 0xcc, 0xec, 0x7b, 0x98, 0xfe, 0xb4, 0xc3, 0xb7, 0x4b, 0xf1, 0xaf, 0x57, 0xd4, 0x8f, 0x24,
            0x37, 0x94, 0x43, 0x97, 0xae, 0xfa, 0x0f, 0xba, 0x27, 0x84, 0x56, 0xe9, 0x88, 0x00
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
      0x63,
      0xa2,
      0xaa,
      0x4c,
      0xd6,
      0xd0,
      0x7a,
      0xaa,
      0xbb,
      0xed,
      0xf7,
      0x33,
      0xc6,
      0xd5,
      0xcf,
      0x14
    ] => Some((
      2576,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4b, 0x92, 0x15, 0xa9, 0x9b, 0x7e, 0xc2, 0x0d, 0xbf, 0x62, 0x5b, 0x89, 0x79, 0x2c, 0x8a, 0x81, 0xdd, 0x68,
            0x7b, 0xa7, 0x25, 0x50, 0x8e, 0x8c, 0xc4, 0x29, 0x08, 0x79, 0xd6, 0x7a, 0x24, 0x2a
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
      0x38,
      0xc2,
      0xdc,
      0xcc,
      0xa2,
      0x29,
      0x9c,
      0x00,
      0xc0,
      0x3b,
      0x2f,
      0x70,
      0x60,
      0x0b,
      0x54
    ] => Some((
      2577,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x61, 0x3f, 0x38, 0xbc, 0x1c, 0xfb, 0x32, 0x36, 0x3c, 0x27, 0x54, 0x4c, 0x76, 0xce, 0x66, 0xab, 0xe4, 0xc8,
            0xcd, 0x93, 0xb8, 0x0b, 0x44, 0x01, 0x32, 0xa3, 0x75, 0xab, 0x6a, 0xa3, 0xd0, 0x6c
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
      0xcd,
      0xe7,
      0xa0,
      0xe0,
      0xb1,
      0x7c,
      0x7e,
      0x1c,
      0x01,
      0x74,
      0x62,
      0x4e,
      0x23,
      0x93,
      0x72,
      0x95
    ] => Some((
      2578,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdf, 0x30, 0x1e, 0x1d, 0x90, 0xb9, 0x36, 0xab, 0x61, 0x49, 0x82, 0x50, 0x06, 0x77, 0x82, 0x15, 0x85, 0xfc,
            0x25, 0x92, 0x9e, 0x5a, 0x61, 0xcd, 0x3a, 0x15, 0x5e, 0x50, 0x39, 0x9b, 0xbb, 0x60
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
      0x9b,
      0xdf,
      0x5b,
      0xbc,
      0x4e,
      0x02,
      0x56,
      0x4d,
      0xdf,
      0x4a,
      0x9e,
      0xb6,
      0x8d,
      0xff,
      0xfc,
      0x9d
    ] => Some((
      2579,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa7, 0x52, 0xe0, 0xbc, 0xa7, 0xe0, 0xb8, 0x54, 0xdf, 0xac, 0x67, 0x03, 0x37, 0x4e, 0x46, 0x0e, 0x3f, 0xe4,
            0xf6, 0xa0, 0x44, 0x99, 0xd0, 0xfd, 0xc4, 0x44, 0x04, 0xd0, 0x4b, 0x0a, 0x6e, 0x15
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
      0x9b,
      0xf3,
      0x83,
      0x1e,
      0x8f,
      0xb3,
      0xd3,
      0xc7,
      0x69,
      0x6a,
      0x8d,
      0x2b,
      0x2e,
      0xf6,
      0xae,
      0x4d
    ] => Some((
      2580,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf9, 0x7a, 0xf1, 0x43, 0xf5, 0xed, 0xb3, 0x1d, 0x1f, 0x45, 0x0d, 0xfe, 0xc9, 0x5e, 0x70, 0x87, 0x63, 0x2f,
            0x39, 0xe2, 0x18, 0xa0, 0x15, 0x7a, 0xc6, 0xbc, 0x87, 0xfe, 0x01, 0xc3, 0x12, 0x3a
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
      0x42,
      0x6b,
      0x20,
      0x13,
      0x8a,
      0xfe,
      0x78,
      0x36,
      0xaa,
      0xd0,
      0xd1,
      0xdf,
      0x3a,
      0x35,
      0x2c,
      0xdf
    ] => Some((
      2581,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfb, 0xda, 0xe6, 0x11, 0xe2, 0x9f, 0x90, 0x8b, 0x62, 0x7e, 0xef, 0x4a, 0x72, 0xb5, 0x77, 0x37, 0x3e, 0x87,
            0xb4, 0x2a, 0xc3, 0x9c, 0xab, 0xef, 0x0c, 0x78, 0x98, 0x02, 0xc1, 0xa4, 0x88, 0x88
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
      0xa6,
      0xb2,
      0xb9,
      0xac,
      0xad,
      0x45,
      0x4a,
      0x2d,
      0x7f,
      0x46,
      0x4c,
      0x05,
      0x6b,
      0x65,
      0x4f
    ] => Some((
      2582,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc7, 0xa3, 0x0f, 0x74, 0x72, 0x05, 0x4f, 0x66, 0xda, 0x98, 0x43, 0xf6, 0xab, 0xb2, 0x7b, 0xaa, 0x4e, 0x5a,
            0xb1, 0x20, 0x5d, 0xa5, 0x55, 0x39, 0xeb, 0x8c, 0xfd, 0xf5, 0x1c, 0x9e, 0x32, 0x05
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
      0x95,
      0x44,
      0x06,
      0xbb,
      0xb8,
      0x08,
      0x02,
      0x99,
      0xd1,
      0x5d,
      0x7a,
      0x3c,
      0x26,
      0x8c,
      0x7e,
      0x20
    ] => Some((
      2583,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x43, 0xfb, 0x90, 0x34, 0x22, 0x81, 0x94, 0x1c, 0x07, 0xa0, 0x2f, 0x4a, 0xfd, 0x1a, 0x96, 0x19, 0x42, 0xd6,
            0xff, 0x7d, 0x37, 0x17, 0xa7, 0xb1, 0xe4, 0x03, 0x0b, 0x10, 0x03, 0xf9, 0x1f, 0x14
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
      0x93,
      0x6b,
      0x2d,
      0x2e,
      0x5e,
      0xec,
      0x03,
      0x35,
      0x86,
      0x57,
      0xe2,
      0x2a,
      0x6b,
      0xdb,
      0x76,
      0x72
    ] => Some((
      2584,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x78, 0xc0, 0x56, 0x15, 0x16, 0xde, 0xce, 0x99, 0x04, 0xf6, 0xa8, 0x05, 0xc9, 0x0e, 0xda, 0x44, 0x59, 0x10,
            0x7a, 0x58, 0x02, 0xfd, 0x72, 0x97, 0x77, 0x8c, 0x58, 0x45, 0xbd, 0x4b, 0xec, 0xe7
          ]
        },
        argument_count: 3,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x28,
      0xde,
      0xa8,
      0x3e,
      0x8d,
      0x21,
      0x42,
      0xea,
      0xd3,
      0xc0,
      0x01,
      0xf0,
      0x8e,
      0x13,
      0x0f,
      0xc8
    ] => Some((
      2585,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdc, 0xdd, 0xe8, 0xa1, 0x29, 0x19, 0xce, 0xbb, 0x84, 0xae, 0x75, 0x9b, 0x79, 0x41, 0xc6, 0xeb, 0x62, 0xb5,
            0x87, 0x28, 0xe3, 0xa9, 0x79, 0x75, 0x0f, 0xad, 0x6a, 0x5a, 0x2c, 0x8f, 0x95, 0x2a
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
      0xad,
      0xbd,
      0x53,
      0x46,
      0xe1,
      0xb3,
      0xd6,
      0xfe,
      0x1d,
      0xfc,
      0xf1,
      0xfb,
      0x78,
      0xbf,
      0x47,
      0x32
    ] => Some((
      2586,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc5, 0xb5, 0xd1, 0xa7, 0xd0, 0x8a, 0x14, 0x41, 0xea, 0x51, 0x6e, 0xa4, 0xbc, 0x0d, 0xba, 0x29, 0xe0, 0x72,
            0x98, 0xf6, 0xb5, 0xe6, 0x14, 0x44, 0x0d, 0x4b, 0x37, 0x34, 0xd5, 0x52, 0x6a, 0xd3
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
      0xd3,
      0x3d,
      0x69,
      0x82,
      0x0f,
      0x16,
      0x39,
      0xf1,
      0x13,
      0x27,
      0x69,
      0xb2,
      0xee,
      0x89,
      0x0d,
      0xe8
    ] => Some((
      2587,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x53, 0x72, 0xb9, 0x90, 0x50, 0x68, 0xc8, 0x16, 0x0f, 0x36, 0xec, 0x70, 0xe8, 0xd5, 0x9b, 0xff, 0x17, 0x87,
            0x68, 0x5b, 0xfc, 0xd6, 0xa4, 0x56, 0xc2, 0x75, 0x37, 0x4b, 0x7e, 0x4b, 0x96, 0x33
          ]
        },
        argument_count: 3,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x8b,
      0xff,
      0xa8,
      0xe2,
      0x2d,
      0x6d,
      0xc3,
      0xf6,
      0x10,
      0xde,
      0xa7,
      0xeb,
      0xbc,
      0xef,
      0x24,
      0x95
    ] => Some((
      2588,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x29, 0xbf, 0x9e, 0x52, 0xec, 0xdd, 0xc7, 0x34, 0xf6, 0x6a, 0x18, 0x50, 0x38, 0xdd, 0x08, 0x67, 0xd7, 0x4e,
            0xc2, 0xfe, 0xae, 0x26, 0xb9, 0xe8, 0x32, 0xd1, 0xde, 0x12, 0xb8, 0x76, 0x23, 0x43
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
      0x4f,
      0xf0,
      0x3b,
      0xc6,
      0x58,
      0x45,
      0x92,
      0x5a,
      0xee,
      0x90,
      0x54,
      0xca,
      0x6e,
      0xe9,
      0x74,
      0x30
    ] => Some((
      2589,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6b, 0x47, 0x01, 0xae, 0x5d, 0xed, 0xf3, 0x82, 0xea, 0x6b, 0x16, 0xa3, 0x33, 0x05, 0x5c, 0x7f, 0xc7, 0x58,
            0x8f, 0x82, 0x17, 0xe1, 0x1b, 0xec, 0x4d, 0x7d, 0xe3, 0x70, 0xec, 0x19, 0xe5, 0x4e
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
      0xf5,
      0x65,
      0xbc,
      0x5c,
      0xad,
      0xa3,
      0x28,
      0xec,
      0x79,
      0xb8,
      0x5d,
      0xe3,
      0xc2,
      0x87,
      0xea,
      0xbe
    ] => Some((
      2590,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xef, 0x08, 0x9e, 0x0b, 0xa7, 0x2f, 0x12, 0x2b, 0x92, 0x57, 0x2f, 0x37, 0xaa, 0xb7, 0xc3, 0x3c, 0xf9, 0x9c,
            0xbb, 0x29, 0x27, 0xad, 0xa8, 0x74, 0x2f, 0xa8, 0x43, 0xcd, 0x70, 0xe2, 0x7b, 0xbb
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
      0x37,
      0xbc,
      0x2d,
      0x1d,
      0xe4,
      0xa5,
      0x98,
      0xaf,
      0x46,
      0xfe,
      0x4f,
      0x8c,
      0xb5,
      0x01,
      0x8f,
      0x92
    ] => Some((
      2591,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd0, 0xc6, 0x7a, 0x9a, 0x6f, 0xde, 0xc4, 0x77, 0xb4, 0xae, 0xaa, 0x79, 0x0b, 0x9c, 0x19, 0xd5, 0x19, 0x82,
            0x5d, 0xc9, 0x51, 0xf1, 0x6e, 0x73, 0x02, 0x2f, 0x11, 0x33, 0xcc, 0x3e, 0xe5, 0xf2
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
    2560 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkTextNode::set_number_acf449b68d(
        receiver as *mut crate::native::component::gui::AtkTextNode,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check_bool(args, 1)?) as u8,
        (check_bool(args, 2)?) as u8,
        (check(args, 3, 1, 8)?) as u8,
        (check_bool(args, 4)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2561 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkTexture::ctor_d0459813e0(
        receiver as *mut crate::native::component::gui::AtkTexture,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2562 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkTexture::destroy_90b141372b(
        receiver as *mut crate::native::component::gui::AtkTexture,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2563 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkTexture::get_kernel_texture_ca338d5f7d(
        receiver as *mut crate::native::component::gui::AtkTexture,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2564 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkTexture::get_load_state_8901b4aec9(
        receiver as *mut crate::native::component::gui::AtkTexture,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    2565 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkTexture::get_texture_height_b99dc8eeba(
        receiver as *mut crate::native::component::gui::AtkTexture,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    2566 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkTexture::get_texture_width_0e4d3e71f4(
        receiver as *mut crate::native::component::gui::AtkTexture,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    2567 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkTexture::is_texture_ready_917f39ecae(
        receiver as *mut crate::native::component::gui::AtkTexture,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2568 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkTexture::release_texture_f581e14f07(
        receiver as *mut crate::native::component::gui::AtkTexture,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    2569 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkTextureResourceManager::unload_texture_62c32cbb55(
        receiver as *mut crate::native::component::gui::AtkTextureResourceManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::resource::handle::TextureResourceHandle
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    2570 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkTimeline::update_child_timelines_c8cad30123(
        receiver as *mut crate::native::component::gui::AtkTimeline,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2571 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkTimer::ctor_2b221f80a1(
        receiver as *mut crate::native::component::gui::AtkTimer,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2572 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkTimer::dtor_3fa306fdd2(
        receiver as *mut crate::native::component::gui::AtkTimer,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2573 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkTimer::start_b482d71fc8(
        receiver as *mut crate::native::component::gui::AtkTimer,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2574 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkTimerHolder::register_timer_654c61482b(
        receiver as *mut crate::native::component::gui::AtkTimerHolder,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkTimer
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2575 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::atk_tooltip_manager_members::AtkTooltipArgs::ctor_ffade75fcf(
        receiver as *mut crate::native::component::gui::atk_tooltip_manager_members::AtkTooltipArgs,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2576 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkTooltipManager::detach_tooltip_63a2aa4cd6(
        receiver as *mut crate::native::component::gui::AtkTooltipManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkResNode
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2577 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkTooltipManager::detach_tooltip_by_addon_id_1c38c2dccc(
        receiver as *mut crate::native::component::gui::AtkTooltipManager,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2578 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkTooltipManager::hide_tooltip_cde7a0e0b1(
        receiver as *mut crate::native::component::gui::AtkTooltipManager,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2579 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUIColorHolder::get_color_9bdf5bbc4e(
        receiver as *mut crate::native::component::gui::AtkUIColorHolder,
        context,
        (check_bool(args, 0)?) as u8,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    2580 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUIColorHolder::set_active_color_theme_type_9bf3831e8f(
        receiver as *mut crate::native::component::gui::AtkUIColorHolder,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2581 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUldManager::bind_timeline_426b20138a(
        receiver as *mut crate::native::component::gui::AtkUldManager,
        context,
        (check(args, 0, 11, 8)?) as *mut u8,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::AtkUldObjectInfo,
        (check(args, 2, 11, 8)?) as *mut u8,
        (check(args, 3, 11, 8)?) as *mut crate::native::component::gui::AtkTimelineManager
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2582 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUldManager::create_atk_component_c9a6b2b9ac(
        receiver as *mut crate::native::component::gui::AtkUldManager,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2583 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUldManager::create_atk_node_954406bbb8(
        receiver as *mut crate::native::component::gui::AtkUldManager,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2584 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUldManager::duplicate_component_node_936b2d2e5e(
        receiver as *mut crate::native::component::gui::AtkUldManager,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2585 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUldManager::expand_node_list_size_28dea83e8d(
        receiver as *mut crate::native::component::gui::AtkUldManager,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2586 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUldManager::finalizer_adbd5346e1(
        receiver as *mut crate::native::component::gui::AtkUldManager,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2587 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUldManager::get_duplicated_node_d33d69820f(
        receiver as *mut crate::native::component::gui::AtkUldManager,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2588 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUldManager::get_node_count_8bffa8e22d(
        receiver as *mut crate::native::component::gui::AtkUldManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkResNode
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    2589 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUldManager::initialize_resource_renderer_manager_4ff03bc658(
        receiver as *mut crate::native::component::gui::AtkUldManager,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2590 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUldManager::read_atk_text_node_data_f565bc5cad(
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkTextNode,
        (check(args, 1, 11, 8)?) as *mut u8,
        (check_bool(args, 2)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2591 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUldManager::search_node_by_id_37bc2d1de4(
        receiver as *mut crate::native::component::gui::AtkUldManager,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
