use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x30,
      0x2a,
      0xd1,
      0xed,
      0x65,
      0x20,
      0xff,
      0xd0,
      0x24,
      0x82,
      0x82,
      0x8f,
      0x37,
      0x87,
      0x0a,
      0xac
    ] => Some((
      2400,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7d, 0xd9, 0x29, 0x8b, 0x32, 0x44, 0xfc, 0xca, 0xdf, 0x3a, 0x15, 0xae, 0x87, 0x3e, 0x4b, 0x4d, 0xaf, 0x21,
            0x7c, 0xce, 0x36, 0x99, 0x5e, 0x2a, 0xa1, 0xb7, 0xf4, 0x2d, 0x85, 0xc9, 0xa7, 0xce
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
      0x5c,
      0xf5,
      0xd9,
      0x19,
      0xa4,
      0xc7,
      0xef,
      0x1d,
      0xe9,
      0xb7,
      0x91,
      0xcb,
      0xf3,
      0xa5,
      0x01,
      0x4e
    ] => Some((
      2401,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6c, 0xf1, 0x27, 0x46, 0xb3, 0xcd, 0xf1, 0x4f, 0x6c, 0x08, 0x76, 0xce, 0x6c, 0xf7, 0xf6, 0xef, 0x14, 0x66,
            0xd5, 0x10, 0x66, 0xac, 0x36, 0xad, 0xd9, 0x55, 0xd1, 0xe9, 0xb5, 0x53, 0x55, 0x0c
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
      0xf1,
      0x37,
      0xed,
      0xe4,
      0xcc,
      0x41,
      0x13,
      0x21,
      0xd3,
      0x89,
      0x55,
      0x09,
      0x04,
      0xb8,
      0xff,
      0x3a
    ] => Some((
      2402,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcf, 0xc2, 0x30, 0x47, 0x20, 0xaa, 0xa2, 0x66, 0xaa, 0x80, 0x67, 0x85, 0xb5, 0xd3, 0x98, 0xa4, 0xea, 0xe1,
            0x63, 0x09, 0x8c, 0x4c, 0x4f, 0xf8, 0x24, 0x4f, 0x94, 0x12, 0x68, 0x09, 0x6a, 0xfa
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
      0x8e,
      0x19,
      0xd6,
      0xf3,
      0xa7,
      0xf6,
      0x7f,
      0x7f,
      0x4e,
      0xb9,
      0x09,
      0x15,
      0x34,
      0x26,
      0xc8,
      0xaa
    ] => Some((
      2403,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x60, 0x69, 0xd1, 0x3b, 0xcb, 0xab, 0x98, 0x74, 0x3c, 0x63, 0x90, 0xa0, 0xc8, 0x8a, 0x23, 0xec, 0x15, 0x74,
            0x97, 0x94, 0xc5, 0xfc, 0x8d, 0x4c, 0x81, 0xea, 0xf8, 0xc2, 0xcb, 0xb0, 0x41, 0xb2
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
      0xe9,
      0xe6,
      0xe4,
      0xc1,
      0x05,
      0x48,
      0x79,
      0xb0,
      0x31,
      0x37,
      0xdb,
      0x9d,
      0xcc,
      0x93,
      0x9f,
      0xda
    ] => Some((
      2404,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4e, 0x89, 0x82, 0x66, 0x44, 0x42, 0x30, 0x59, 0xa5, 0xf8, 0x15, 0x65, 0x8b, 0x23, 0xc9, 0xd4, 0x10, 0x58,
            0xcf, 0x29, 0xe4, 0x59, 0xcf, 0xf3, 0x14, 0x0c, 0x92, 0x67, 0x7a, 0x29, 0x8b, 0x43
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
      0x48,
      0x20,
      0x2c,
      0x9a,
      0xe8,
      0x93,
      0x18,
      0xae,
      0x4b,
      0xb5,
      0x71,
      0xf4,
      0x57,
      0x57,
      0x9e,
      0xb8
    ] => Some((
      2405,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1a, 0xe3, 0x92, 0x1c, 0xfd, 0xf9, 0xc9, 0x7d, 0x53, 0x8c, 0x28, 0xde, 0x81, 0x81, 0x57, 0x95, 0x59, 0x71,
            0x13, 0xfc, 0x09, 0x15, 0x14, 0x3a, 0x61, 0x9d, 0x37, 0x52, 0x0f, 0xf7, 0xf6, 0x56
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
    [
      0xe7,
      0x81,
      0x57,
      0xcb,
      0x1d,
      0xf3,
      0xd8,
      0x9f,
      0x8e,
      0x67,
      0x2e,
      0x1b,
      0x87,
      0x6b,
      0x1b,
      0x2b
    ] => Some((
      2406,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x54, 0x0d, 0xb7, 0x00, 0xed, 0x2b, 0x6c, 0x55, 0xe5, 0xaf, 0x26, 0xbe, 0x69, 0x0a, 0x6d, 0xb8, 0x9c, 0xf6,
            0x3f, 0x22, 0x57, 0x97, 0xc1, 0xcf, 0x34, 0x25, 0x53, 0x3e, 0xb7, 0x90, 0x8d, 0x0b
          ]
        },
        argument_count: 4,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xbb,
      0x2f,
      0xfa,
      0x28,
      0xbc,
      0x75,
      0x65,
      0x69,
      0x70,
      0xda,
      0xd1,
      0xf3,
      0x16,
      0x58,
      0x0c,
      0x61
    ] => Some((
      2407,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfc, 0x09, 0xd9, 0x64, 0x0d, 0x29, 0x5c, 0x9c, 0x7b, 0xe4, 0x7a, 0x67, 0xd5, 0x95, 0x24, 0xb7, 0xf9, 0x19,
            0x72, 0x10, 0x6a, 0x5e, 0x5a, 0xeb, 0x9c, 0x2b, 0x8a, 0x96, 0x9e, 0xcf, 0x3f, 0xd2
          ]
        },
        argument_count: 5,
        result_kind: 5,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x71,
      0xc2,
      0xf3,
      0xc9,
      0xb2,
      0xb6,
      0x0e,
      0x19,
      0xc4,
      0x7b,
      0x9b,
      0x89,
      0x89,
      0x95,
      0xb2,
      0xb1
    ] => Some((
      2408,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xeb, 0x36, 0x2c, 0x7d, 0x86, 0x6a, 0x98, 0x8a, 0x4d, 0x36, 0x9a, 0xa5, 0xda, 0x83, 0xf9, 0x2d, 0x83, 0x66,
            0x7f, 0x78, 0x9e, 0x9e, 0xf2, 0x82, 0x66, 0x6b, 0x70, 0x1a, 0xb4, 0xc9, 0x40, 0xa5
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
      0xc9,
      0x55,
      0xa6,
      0x1c,
      0xfc,
      0xd2,
      0x4f,
      0x42,
      0xcb,
      0x91,
      0x75,
      0x1f,
      0xe2,
      0xee,
      0x21,
      0xf5
    ] => Some((
      2409,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd8, 0xa0, 0xf0, 0x08, 0x7d, 0xc1, 0x07, 0x03, 0x42, 0x67, 0xf0, 0x8f, 0x2a, 0x0a, 0x69, 0xf2, 0x70, 0xf9,
            0xc8, 0x68, 0xf6, 0x52, 0x58, 0x27, 0x06, 0x18, 0x5a, 0xc7, 0xc4, 0x95, 0x48, 0x3b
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
    [
      0x29,
      0x1e,
      0xb4,
      0xd2,
      0x7a,
      0x70,
      0x74,
      0x08,
      0x7a,
      0x10,
      0xc0,
      0xba,
      0x3f,
      0xa4,
      0xa1,
      0x5b
    ] => Some((
      2410,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x88, 0xbf, 0x4b, 0x39, 0x58, 0xb1, 0xb6, 0xc3, 0xbd, 0x2a, 0x73, 0xe0, 0x2c, 0xff, 0xda, 0x96, 0x2e, 0x9c,
            0xce, 0xe8, 0x72, 0x40, 0xe8, 0xf9, 0x8c, 0x47, 0xc6, 0xe9, 0xd2, 0x2a, 0xa3, 0x84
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
      0x5c,
      0xff,
      0xd5,
      0x38,
      0xc5,
      0xd8,
      0x37,
      0x6a,
      0x52,
      0x92,
      0x91,
      0x3e,
      0xf4,
      0x22,
      0xfe,
      0xb6
    ] => Some((
      2411,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x90, 0xf4, 0x0c, 0x77, 0x84, 0x88, 0x43, 0x92, 0x71, 0x42, 0x67, 0x51, 0x9a, 0xf7, 0x78, 0x48, 0x2a, 0xbe,
            0x2d, 0x81, 0x48, 0xb7, 0x82, 0x98, 0xf4, 0x50, 0xfa, 0xe1, 0x6f, 0x60, 0x9f, 0xaa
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
      0x76,
      0x74,
      0x1c,
      0xd3,
      0xc8,
      0x1d,
      0xc4,
      0x2c,
      0xbd,
      0x56,
      0xc3,
      0x72,
      0xcd,
      0xb2,
      0xec,
      0x4f
    ] => Some((
      2412,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x57, 0xf1, 0x12, 0x7e, 0xa0, 0x2a, 0x41, 0xe0, 0xab, 0x2d, 0x0c, 0x58, 0x40, 0xe3, 0x0f, 0xca, 0xea, 0x63,
            0xe4, 0xda, 0x12, 0xcc, 0x02, 0x05, 0x6b, 0x59, 0xd5, 0x48, 0x1b, 0x33, 0x4e, 0x92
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
      0x07,
      0xae,
      0x40,
      0x59,
      0xcf,
      0xc0,
      0xbc,
      0x55,
      0xd2,
      0x09,
      0x70,
      0x56,
      0xff,
      0xa6,
      0xb3,
      0x49
    ] => Some((
      2413,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe3, 0xe2, 0x15, 0x8d, 0x60, 0x92, 0x7d, 0xe7, 0x8f, 0xec, 0x74, 0x05, 0xc6, 0x87, 0x42, 0xf4, 0x6a, 0x89,
            0xe6, 0x4c, 0xb8, 0xb7, 0x76, 0xe1, 0x36, 0x40, 0x3c, 0x30, 0x95, 0x58, 0xe5, 0x75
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
      0xfb,
      0x9b,
      0x67,
      0x6b,
      0xa8,
      0xbb,
      0x3f,
      0x06,
      0x5e,
      0xe6,
      0x21,
      0xe4,
      0xc0,
      0x95,
      0xd2,
      0xdf
    ] => Some((
      2414,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x60, 0x95, 0x12, 0x6e, 0x4d, 0x73, 0x29, 0xd9, 0x98, 0xc6, 0xcb, 0xe9, 0x9c, 0xa0, 0x5f, 0xdf, 0x51, 0xb7,
            0x34, 0xd6, 0x11, 0x4a, 0x3a, 0x7c, 0x8f, 0x16, 0x92, 0x07, 0xc3, 0x05, 0x9d, 0xa1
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
      0xc4,
      0x6d,
      0x4d,
      0xf5,
      0x53,
      0xb3,
      0x7d,
      0x6c,
      0x88,
      0x6f,
      0x48,
      0xdf,
      0x55,
      0x11,
      0x1f,
      0x72
    ] => Some((
      2415,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x86, 0xbf, 0x3b, 0x6b, 0xcc, 0x6c, 0x4b, 0x45, 0xad, 0xd1, 0x74, 0x84, 0xed, 0xff, 0xd0, 0xe8, 0x56, 0xf2,
            0xb2, 0x65, 0x98, 0xe2, 0x25, 0x70, 0x66, 0x53, 0x3d, 0xf8, 0x77, 0x39, 0x50, 0xa3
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
      0x17,
      0xa3,
      0x19,
      0x49,
      0xfc,
      0xd4,
      0x12,
      0x30,
      0xb9,
      0x49,
      0xd4,
      0x9f,
      0x6d,
      0xa2,
      0xaf,
      0x41
    ] => Some((
      2416,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1c, 0x03, 0x13, 0xc6, 0x0c, 0x46, 0x18, 0xa2, 0x37, 0xc5, 0xb2, 0xa0, 0x79, 0x1b, 0xf7, 0x82, 0x1e, 0x0c,
            0x5c, 0xf9, 0xef, 0x20, 0xf5, 0x60, 0x18, 0x2d, 0xd5, 0xfd, 0x11, 0x90, 0xba, 0x3c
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
      0xa3,
      0x94,
      0x1c,
      0x04,
      0x2e,
      0xd9,
      0xb7,
      0xa4,
      0x5a,
      0x4a,
      0xaf,
      0xfe,
      0x22,
      0xc1,
      0x6f,
      0x38
    ] => Some((
      2417,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8b, 0x4c, 0x72, 0x9a, 0x5c, 0x03, 0xfc, 0x16, 0xcb, 0x9d, 0x2b, 0x30, 0x04, 0xe9, 0xc1, 0x62, 0x90, 0xa9,
            0xc4, 0xde, 0xc0, 0xc6, 0xcc, 0xd5, 0xfe, 0x2b, 0xcd, 0x9e, 0x6d, 0x9f, 0x47, 0x2e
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
      0x78,
      0xc3,
      0xf3,
      0xa5,
      0xf6,
      0xfe,
      0x35,
      0x6b,
      0x27,
      0xaa,
      0x71,
      0xc6,
      0xfc,
      0xf5,
      0xdf,
      0x9c
    ] => Some((
      2418,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc9, 0x6e, 0x01, 0x24, 0x9d, 0x3e, 0xbd, 0x69, 0xe8, 0xc3, 0xf6, 0xf8, 0x9f, 0x97, 0x3c, 0x76, 0xff, 0x43,
            0x34, 0x31, 0xa1, 0x59, 0xc4, 0x90, 0xae, 0xcd, 0x7d, 0x59, 0xa1, 0xc4, 0x95, 0x83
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
      0xd2,
      0x18,
      0xe0,
      0x8f,
      0x0b,
      0xde,
      0x2f,
      0x4c,
      0x7f,
      0x5f,
      0x7c,
      0xc0,
      0xd0,
      0xd8,
      0xf3,
      0xbf
    ] => Some((
      2419,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x41, 0x3e, 0xc7, 0x60, 0x5b, 0x7c, 0xd2, 0x31, 0x0f, 0x12, 0xf4, 0x3b, 0x74, 0x39, 0x03, 0x42, 0x72, 0xb1,
            0x5a, 0x70, 0x6a, 0xf6, 0xc1, 0x43, 0x52, 0x88, 0x2b, 0xc0, 0xa2, 0x94, 0x6c, 0xe7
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
      0x44,
      0x5c,
      0xde,
      0x7d,
      0x49,
      0x47,
      0x5f,
      0x57,
      0x78,
      0x0c,
      0x51,
      0x8c,
      0xaf,
      0xed,
      0x51,
      0x57
    ] => Some((
      2420,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe2, 0x2f, 0x56, 0x63, 0x72, 0x4b, 0xec, 0xd4, 0x34, 0xdd, 0xcf, 0x8e, 0x6b, 0xc6, 0x33, 0xb4, 0x10, 0x7b,
            0xd1, 0xaf, 0x55, 0x51, 0xa9, 0x3d, 0xc4, 0xdf, 0xab, 0x9f, 0x67, 0x32, 0x5b, 0xac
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
      0xdd,
      0x02,
      0xd6,
      0x00,
      0x08,
      0xf3,
      0xa1,
      0x56,
      0xa4,
      0x29,
      0x93,
      0xda,
      0x2a,
      0x81,
      0x5d,
      0xb3
    ] => Some((
      2421,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x46, 0x6f, 0xe3, 0xbc, 0x8f, 0xba, 0x62, 0xab, 0xae, 0x97, 0x25, 0xf6, 0xd6, 0xb5, 0x01, 0x7e, 0xf3, 0x56,
            0x71, 0x84, 0xca, 0xb9, 0x23, 0x40, 0x3c, 0x5b, 0x00, 0x82, 0xf2, 0x00, 0xca, 0xd9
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
      0x12,
      0x43,
      0xc5,
      0xd1,
      0xf4,
      0xea,
      0xed,
      0x70,
      0x45,
      0xe1,
      0x63,
      0xff,
      0xc8,
      0x42,
      0xe1,
      0x62
    ] => Some((
      2422,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x28, 0x88, 0xa6, 0x79, 0xfa, 0xdd, 0x9e, 0x95, 0xe1, 0x60, 0x05, 0x18, 0xe6, 0x5f, 0xbf, 0x54, 0x52, 0x0b,
            0xff, 0x4b, 0x3c, 0xda, 0x12, 0x34, 0x08, 0x43, 0x33, 0x2d, 0x53, 0xad, 0x34, 0x55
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
      0x74,
      0xe3,
      0x4c,
      0xb1,
      0xcd,
      0xe8,
      0x09,
      0x1b,
      0x85,
      0x85,
      0x58,
      0x9b,
      0xe2,
      0xa3,
      0xcf,
      0xcb
    ] => Some((
      2423,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x25, 0xd0, 0xca, 0xc6, 0x69, 0x62, 0x6a, 0x65, 0x9a, 0x44, 0x1f, 0xaf, 0xd0, 0x95, 0xf2, 0xc9, 0x76, 0x4b,
            0x9c, 0x35, 0x47, 0xcc, 0x19, 0xfe, 0x08, 0x0e, 0x0a, 0x65, 0xc8, 0xe9, 0xd5, 0x33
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
      0xf8,
      0x73,
      0x05,
      0x1a,
      0xd8,
      0x5a,
      0xf5,
      0xce,
      0x70,
      0xf6,
      0x0e,
      0x2b,
      0xf5,
      0x68,
      0xd9,
      0x73
    ] => Some((
      2424,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5f, 0x21, 0xc9, 0x0c, 0x82, 0x2b, 0xab, 0xc3, 0x18, 0x7b, 0xc0, 0x03, 0x33, 0x65, 0x92, 0xb5, 0x53, 0xa1,
            0x44, 0x5a, 0x1f, 0x0e, 0x32, 0xf8, 0x68, 0xcf, 0xf8, 0x22, 0xca, 0xe0, 0x08, 0x08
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
      0x01,
      0xe3,
      0xb0,
      0xcf,
      0xdf,
      0xe6,
      0x92,
      0x3c,
      0xa0,
      0x0f,
      0x5f,
      0x9f,
      0x39,
      0x24,
      0xe7,
      0xe0
    ] => Some((
      2425,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb7, 0xba, 0x85, 0xbc, 0xce, 0xff, 0x07, 0x0a, 0x7d, 0x86, 0x08, 0xb9, 0xe4, 0x98, 0x0c, 0xea, 0xab, 0xc5,
            0xf7, 0x93, 0x87, 0x60, 0xe7, 0x79, 0xff, 0x11, 0xcf, 0x2d, 0x1f, 0x09, 0x2a, 0xd7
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
      0xe6,
      0x88,
      0xe8,
      0x73,
      0x90,
      0xe1,
      0x96,
      0xe1,
      0x30,
      0xbd,
      0xcc,
      0x8c,
      0xc7,
      0x9e,
      0x43,
      0xa1
    ] => Some((
      2426,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfc, 0xa3, 0xf7, 0x02, 0x06, 0x06, 0x01, 0xd3, 0xfd, 0x91, 0xd0, 0xfd, 0x5e, 0x7b, 0x5b, 0x84, 0x5b, 0x60,
            0x88, 0xd7, 0xf4, 0x2e, 0x76, 0xfa, 0xc6, 0x8d, 0x4a, 0xfa, 0x5f, 0xf7, 0xed, 0xb0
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
      0x6e,
      0x17,
      0xec,
      0xfe,
      0x70,
      0xa5,
      0x21,
      0x3e,
      0x5c,
      0x08,
      0x93,
      0x78,
      0xe0,
      0xc6,
      0x4d,
      0x5e
    ] => Some((
      2427,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3e, 0x9d, 0x09, 0x74, 0x1c, 0x4e, 0x19, 0xf2, 0xec, 0xbc, 0x7a, 0x9f, 0xe4, 0x85, 0xb5, 0xcd, 0x73, 0x16,
            0x2c, 0xf2, 0x44, 0xdc, 0x6c, 0xae, 0x47, 0xee, 0xf3, 0x44, 0x16, 0x42, 0x60, 0x7e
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
      0x06,
      0x75,
      0xbd,
      0x50,
      0x0c,
      0xa0,
      0x52,
      0x25,
      0x79,
      0x9a,
      0x47,
      0xaa,
      0x42,
      0x4d,
      0x27,
      0x56
    ] => Some((
      2428,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x81, 0x8e, 0xfc, 0xde, 0x0e, 0x03, 0x87, 0x12, 0x05, 0x0e, 0x97, 0x7c, 0x9b, 0x40, 0x1b, 0x0c, 0x19, 0x93,
            0xd7, 0xf3, 0x07, 0x57, 0x09, 0x5c, 0xe2, 0x59, 0x44, 0x18, 0xc3, 0x98, 0xc7, 0x31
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
      0xb0,
      0xb2,
      0xb1,
      0x6b,
      0xa2,
      0x11,
      0xb8,
      0x7d,
      0xc7,
      0x1c,
      0x1e,
      0xe2,
      0x18,
      0x3d,
      0xf1,
      0xea
    ] => Some((
      2429,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2b, 0xb5, 0x84, 0x75, 0x09, 0xa9, 0x09, 0xfb, 0x25, 0xd6, 0xf6, 0x89, 0x3e, 0xc8, 0x9b, 0xcf, 0x10, 0x4a,
            0x09, 0x28, 0x12, 0x7a, 0x26, 0xd6, 0x5c, 0x52, 0x6c, 0xe9, 0xda, 0x28, 0xa5, 0x13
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
      0xdd,
      0xb6,
      0xb8,
      0xb7,
      0x7b,
      0xf0,
      0xaa,
      0xfa,
      0x81,
      0x02,
      0x34,
      0xab,
      0x21,
      0x7b,
      0xbf,
      0xf9
    ] => Some((
      2430,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x86, 0x73, 0xb8, 0x68, 0xa6, 0x3d, 0xee, 0xe4, 0x9f, 0x7a, 0xd1, 0x77, 0xd4, 0xf4, 0xb6, 0x16, 0xdf, 0x38,
            0x7b, 0x19, 0x23, 0xfa, 0x7c, 0xc9, 0x06, 0xcf, 0x8a, 0x59, 0x26, 0x07, 0x0e, 0x6c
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
      0xf4,
      0x55,
      0x8c,
      0xc4,
      0x79,
      0xa0,
      0xbf,
      0x47,
      0x71,
      0x67,
      0x9a,
      0xd4,
      0x3b,
      0x76,
      0x83,
      0x5f
    ] => Some((
      2431,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa0, 0x49, 0x95, 0xbd, 0xf8, 0x09, 0x6b, 0x45, 0x75, 0x19, 0xa5, 0x09, 0xae, 0x79, 0xd5, 0x19, 0x38, 0xb6,
            0xa3, 0x13, 0x6f, 0x37, 0x63, 0x4c, 0x0d, 0x70, 0x3a, 0xae, 0xcd, 0x78, 0x06, 0x86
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
    2400 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkEventDispatcher::remove_event_302ad1ed65(
        receiver as *mut crate::native::component::gui::AtkEventDispatcher,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkEvent
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2401 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkEventListener::dtor_5cf5d919a4(
        receiver as *mut crate::native::component::gui::AtkEventListener,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2402 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkEventManager::clear_events_f137ede4cc(
        receiver as *mut crate::native::component::gui::AtkEventManager,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2403 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkExternalInterface::call_handler_8e19d6f3a7(
        receiver as *mut crate::native::component::gui::AtkExternalInterface,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkValue,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 5, 32)?) as u32,
        (check(args, 3, 11, 8)?) as *mut crate::native::component::gui::AtkValue
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2404 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkExternalInterface::play_sound_effect_e9e6e4c105(
        receiver as *mut crate::native::component::gui::AtkExternalInterface,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkValue,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2405 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkFontAnalyzerBase::lay_out_character_48202c9ae8(
        receiver as *mut crate::native::component::gui::AtkFontAnalyzerBase,
        context,
        (check(args, 0, 11, 8)?) as *mut *mut u8,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::AtkFontAnalyzerState
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2406 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkFontCodeModule::fit_units_e78157cb1d(
        receiver as *mut crate::native::component::gui::AtkFontCodeModule,
        context,
        (check(args, 0, 11, 8)?) as *mut u8,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 6, 32)?) as i32,
        (check(args, 3, 11, 8)?) as *mut i32
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    2407 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkFontCodeModule::split_word_bb2ffa28bc(
        receiver as *mut crate::native::component::gui::AtkFontCodeModule,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 11, 8)?) as *mut u8,
        (check(args, 3, 11, 8)?) as *mut u8,
        (check_bool(args, 4)?) as u8
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    2408 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkFontManager::build_font_71c2f3c9b2(
        receiver as *mut crate::native::component::gui::AtkFontManager,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    2409 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::atk_font_manager_members::FontSet::get_glyph_c955a61cfc(
        receiver as *mut crate::native::component::gui::atk_font_manager_members::FontSet,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::atk_font_manager_members::Font
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2410 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::atk_font_manager_members::FontSet::pick_font_291eb4d27a(
        receiver as *mut crate::native::component::gui::atk_font_manager_members::FontSet,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2411 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::component::gui::AtkFontManager::game_font_table_5cffd538c5(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    2412 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::component::gui::AtkFontManager::lobby_font_table_high_resolution_76741cd3c8(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    2413 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::component::gui::AtkFontManager::lobby_font_table_standard_resolution_07ae4059cf(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    2414 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkFontManager::unload_fonts_fb9b676ba8(
        receiver as *mut crate::native::component::gui::AtkFontManager,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    2415 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkImageNode::load_icon_texture_c46d4df553(
        receiver as *mut crate::native::component::gui::AtkImageNode,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2416 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkImageNode::unload_texture_17a31949fc(
        receiver as *mut crate::native::component::gui::AtkImageNode,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2417 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkInputManager::handle_focus_a3941c042e(
        receiver as *mut crate::native::component::gui::AtkInputManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::RaptureAtkUnitManager,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::atk_input_manager_members::FocusEntry,
        (check(args, 2, 11, 8)?) as *mut crate::native::component::gui::atk_event_dispatcher_members::Event
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2418 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkInputManager::handle_input_78c3f3a5f6(
        receiver as *mut crate::native::component::gui::AtkInputManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkUnitManager,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::AtkCollisionManager
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2419 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkInputManager::set_focus_d218e08f0b(
        receiver as *mut crate::native::component::gui::AtkInputManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkResNode,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::AtkUnitBase,
        (check(args, 2, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2420 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkManagedInterface::get_managed_unit_base_445cde7d49(
        receiver as *mut crate::native::component::gui::AtkManagedInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2421 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkManagedInterface::managed_hide_dd02d60008(
        receiver as *mut crate::native::component::gui::AtkManagedInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2422 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkManagedInterface::managed_invoke_1243c5d1f4(
        receiver as *mut crate::native::component::gui::AtkManagedInterface,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut core::ffi::c_void,
        (check(args, 2, 11, 8)?) as *mut crate::native::component::gui::AtkResNode
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2423 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkModule::handle_addon_agent_callback_74e34cb1cd(
        receiver as *mut crate::native::component::gui::AtkModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkValue,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::AtkValue,
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2424 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkModule::handle_input_f873051ad8(
        receiver as *mut crate::native::component::gui::AtkModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::UIInputData,
        (check_bool(args, 1)?) as u8
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    2425 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkModule::is_addon_focused_01e3b0cfdf(
        receiver as *mut crate::native::component::gui::AtkModule,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2426 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkModule::is_text_input_active_e688e87390(
        receiver as *mut crate::native::component::gui::AtkModule,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2427 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkModule::set_addon_depth_layer_6e17ecfe70(
        receiver as *mut crate::native::component::gui::AtkModule,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2428 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkModule::update_0675bd500c(
        receiver as *mut crate::native::component::gui::AtkModule,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2429 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkModuleEvent::call_handler_b0b2b16ba2(
        receiver as *mut crate::native::component::gui::AtkModuleEvent,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkValue,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 11, 8)?) as *mut crate::native::component::gui::AtkValue,
        (check(args, 3, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2430 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::atk_module_interface_members::AtkEventInterface::receive_event_ddb6b8b77b(
        receiver as *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkValue,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::AtkValue,
        (check(args, 2, 5, 32)?) as u32,
        (check(args, 3, 7, 64)?) as u64
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2431 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::atk_module_interface_members::AtkEventInterface::receive_event_with_result_f4558cc479(receiver as *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface, context, (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkValue, (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::AtkValue, (check(args, 2, 5, 32)?) as u32, (check(args, 3, 7, 64)?) as u64).map(|result| value(VALUE_ADDRESS, result as u64)).map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
