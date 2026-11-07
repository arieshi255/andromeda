use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x88,
      0x6e,
      0x65,
      0xc4,
      0xe7,
      0x79,
      0x9c,
      0xb4,
      0x79,
      0x03,
      0x3a,
      0x2b,
      0xed,
      0x00,
      0xe0,
      0xec
    ] => Some((
      2784,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc4, 0xff, 0x8f, 0x40, 0x53, 0x60, 0x0f, 0x6e, 0xfe, 0xc8, 0xa6, 0x8e, 0x5f, 0x7c, 0xaf, 0xad, 0x14, 0x3d,
            0xb7, 0xbc, 0x26, 0xf8, 0xe4, 0x74, 0x25, 0x05, 0xe5, 0xc7, 0x78, 0xe2, 0xf2, 0xdb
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
      0xf8,
      0xc2,
      0xe4,
      0xca,
      0x82,
      0x90,
      0xf1,
      0x21,
      0x49,
      0xe6,
      0x74,
      0x3e,
      0x77,
      0x7e,
      0x20,
      0xd9
    ] => Some((
      2785,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8f, 0x43, 0xbc, 0x13, 0x1d, 0x7a, 0x7c, 0x64, 0x74, 0x82, 0xe7, 0xa8, 0x63, 0x7e, 0x3f, 0x68, 0xe9, 0x47,
            0xeb, 0xbc, 0x2b, 0x0e, 0x2f, 0x6f, 0x56, 0x0a, 0x49, 0x54, 0x70, 0xd7, 0x8c, 0x38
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
      0x52,
      0xb8,
      0x02,
      0x16,
      0x3c,
      0x63,
      0x13,
      0x2a,
      0xcc,
      0x6e,
      0xc4,
      0xe6,
      0x5f,
      0x19,
      0xe0,
      0x94
    ] => Some((
      2786,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x38, 0x4f, 0xcb, 0xa7, 0xea, 0xfb, 0x0b, 0x05, 0xc7, 0x23, 0x6a, 0x45, 0x96, 0x08, 0x75, 0x87, 0x9e, 0x9b,
            0x2e, 0x4e, 0xaf, 0x8b, 0x2f, 0x95, 0x8a, 0x00, 0x10, 0x44, 0xe3, 0xfb, 0xa6, 0x0a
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
      0x4a,
      0x45,
      0xe3,
      0x17,
      0x26,
      0xff,
      0x36,
      0x35,
      0x5c,
      0xd1,
      0x97,
      0x32,
      0x57,
      0x2b,
      0x5f,
      0xf9
    ] => Some((
      2787,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb1, 0x63, 0x8b, 0xab, 0x9a, 0x07, 0xa7, 0xd7, 0x9a, 0x30, 0x14, 0xff, 0x55, 0xe1, 0x7b, 0xe9, 0xfc, 0x52,
            0x19, 0xce, 0x81, 0xfa, 0xef, 0xbc, 0x96, 0x18, 0x2d, 0x29, 0x14, 0x40, 0x18, 0x0f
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
      0x73,
      0x45,
      0x04,
      0x03,
      0xec,
      0xd8,
      0xcf,
      0x40,
      0x55,
      0x8d,
      0xec,
      0xb5,
      0x25,
      0xdf,
      0xf8,
      0x19
    ] => Some((
      2788,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbb, 0xd6, 0x9b, 0xab, 0x51, 0x04, 0xad, 0x39, 0xc1, 0xaa, 0xb8, 0x53, 0x45, 0xb6, 0xae, 0x8b, 0x78, 0xe0,
            0x72, 0x33, 0xb4, 0x7e, 0xaa, 0xad, 0x16, 0xe3, 0x13, 0xe0, 0x1b, 0xbd, 0x03, 0x5e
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
      0x30,
      0xe4,
      0xd6,
      0x6d,
      0x1c,
      0xaa,
      0x94,
      0x48,
      0x4d,
      0x79,
      0x06,
      0x25,
      0x6b,
      0x12,
      0x0c,
      0xa4
    ] => Some((
      2789,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x60, 0xbe, 0x76, 0x1e, 0x23, 0x4d, 0x6a, 0x6d, 0x69, 0xd7, 0x59, 0x83, 0xa3, 0x68, 0xc0, 0x7d, 0x4b, 0xaf,
            0x89, 0x9c, 0xb2, 0x5d, 0x13, 0xfd, 0x93, 0x0e, 0x56, 0x99, 0x34, 0x84, 0x90, 0xdc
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
      0x00,
      0x66,
      0x9f,
      0xc7,
      0xa3,
      0x9b,
      0xf9,
      0x48,
      0x55,
      0xe1,
      0xdd,
      0xc4,
      0x54,
      0x27,
      0x42,
      0x29
    ] => Some((
      2790,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1e, 0xbe, 0x58, 0x97, 0xbb, 0x27, 0x26, 0xd0, 0xed, 0x86, 0xdb, 0x3f, 0xf5, 0x60, 0x75, 0x4e, 0x28, 0xa7,
            0xbd, 0xcd, 0x1e, 0x94, 0xf4, 0x70, 0xea, 0x01, 0xa9, 0x5f, 0xf8, 0x0e, 0xdb, 0x8e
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
      0x4c,
      0xda,
      0xd1,
      0x64,
      0x39,
      0x6f,
      0x92,
      0x13,
      0xe0,
      0x00,
      0x3c,
      0xb2,
      0xfb,
      0x44,
      0xc5,
      0x32
    ] => Some((
      2791,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc1, 0x19, 0xa2, 0xb2, 0x0b, 0x14, 0xe9, 0x46, 0x86, 0x04, 0xd2, 0x8e, 0x21, 0xf5, 0x53, 0x62, 0xbf, 0x9f,
            0xca, 0xc6, 0xa5, 0xbd, 0x87, 0x2f, 0x08, 0xfc, 0x14, 0x70, 0x2d, 0x66, 0x1c, 0x8d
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
      0xf7,
      0xb9,
      0x8b,
      0x7d,
      0x93,
      0x06,
      0xca,
      0xd2,
      0x87,
      0xee,
      0x25,
      0x39,
      0xed,
      0x52,
      0xb8,
      0xbf
    ] => Some((
      2792,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x10, 0x12, 0x7e, 0x99, 0x85, 0x87, 0xff, 0xab, 0xdd, 0x7c, 0x63, 0x68, 0x62, 0xdc, 0x1c, 0xb4, 0x81, 0xad,
            0x0c, 0xac, 0x60, 0xce, 0x5c, 0x95, 0x9d, 0x78, 0x12, 0x61, 0x70, 0x64, 0x2a, 0x52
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
      0x6e,
      0xd8,
      0x95,
      0x13,
      0xa3,
      0xae,
      0x72,
      0x1b,
      0x67,
      0xef,
      0x1d,
      0x2e,
      0x4f,
      0xed,
      0x2d,
      0x81
    ] => Some((
      2793,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9b, 0xa3, 0x29, 0x56, 0x6c, 0x3c, 0xc8, 0xb6, 0x7b, 0xbb, 0x0a, 0xa6, 0x93, 0xb3, 0x76, 0xe4, 0x83, 0xc3,
            0x74, 0x6a, 0x88, 0xe6, 0x63, 0x36, 0x90, 0x5c, 0x6f, 0xd2, 0xb2, 0x10, 0x67, 0x76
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
      0x7d,
      0xda,
      0xfb,
      0x64,
      0x29,
      0x36,
      0x5e,
      0xfc,
      0xaf,
      0x77,
      0xfb,
      0xc6,
      0xc6,
      0x2d,
      0xe6,
      0x57
    ] => Some((
      2794,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdb, 0xc8, 0x5a, 0xc2, 0xe8, 0x42, 0x54, 0xe5, 0xe6, 0x68, 0xff, 0x92, 0x6c, 0x60, 0x10, 0x37, 0x50, 0x3d,
            0x1d, 0x9f, 0x10, 0x8b, 0xf2, 0x1f, 0x95, 0xf9, 0x17, 0xd5, 0x49, 0xce, 0xd5, 0xea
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
      0xeb,
      0x1d,
      0xb7,
      0xce,
      0x4c,
      0x35,
      0xe0,
      0x31,
      0x90,
      0xbd,
      0xfa,
      0x8e,
      0xaf,
      0x4b,
      0xa8,
      0x17
    ] => Some((
      2795,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc7, 0xe9, 0xab, 0x07, 0x6f, 0xe8, 0x1f, 0xc6, 0x7b, 0x28, 0x0c, 0x72, 0x05, 0x58, 0xe3, 0xa1, 0x8c, 0xe7,
            0xae, 0xba, 0x7c, 0xb3, 0x8a, 0x34, 0x29, 0xa3, 0x83, 0x26, 0xde, 0x68, 0xae, 0x43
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
      0xef,
      0x48,
      0x0a,
      0xb8,
      0x2e,
      0xc8,
      0xd7,
      0xcd,
      0x93,
      0x17,
      0xf1,
      0x16,
      0x2c,
      0xd0,
      0x5c,
      0x24
    ] => Some((
      2796,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x95, 0xd8, 0x77, 0x21, 0x37, 0x1d, 0xf0, 0xd9, 0xd1, 0x70, 0xa7, 0x4f, 0x58, 0x4f, 0x51, 0x2a, 0x9f, 0xd7,
            0xcb, 0x5d, 0x24, 0x08, 0x2d, 0x79, 0xcc, 0x7e, 0x09, 0x1f, 0xe2, 0x42, 0xc8, 0xae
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
      0xc3,
      0xc9,
      0x32,
      0x95,
      0x3e,
      0xb9,
      0x95,
      0xa0,
      0xd1,
      0x33,
      0x6f,
      0x3f,
      0x2d,
      0x5f,
      0xdd,
      0x41
    ] => Some((
      2797,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xda, 0x20, 0x6f, 0xb8, 0x70, 0xf8, 0x0d, 0x48, 0x9b, 0x01, 0xe0, 0x63, 0x97, 0x1d, 0x3d, 0xe9, 0x18, 0xe8,
            0x26, 0x4c, 0x0a, 0xe1, 0xf1, 0x85, 0xa9, 0x5d, 0xbe, 0x54, 0xdf, 0x07, 0x84, 0x8b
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
      0xcb,
      0x9b,
      0x9a,
      0xa7,
      0x0a,
      0x1d,
      0xa7,
      0x82,
      0x0f,
      0xb1,
      0x37,
      0x52,
      0x0d,
      0x7b,
      0x32,
      0x37
    ] => Some((
      2798,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x37, 0x55, 0x7c, 0xc9, 0xe3, 0x27, 0xba, 0x73, 0xec, 0xb3, 0x7e, 0xac, 0xc6, 0xbe, 0x4a, 0x90, 0x09, 0x59,
            0xe0, 0xff, 0x78, 0x3f, 0xaa, 0x36, 0x21, 0xb6, 0xb4, 0xa1, 0xa4, 0xce, 0x05, 0x4c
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
      0x09,
      0x26,
      0x4d,
      0xc9,
      0xc7,
      0x55,
      0xdc,
      0x2a,
      0x69,
      0x8d,
      0x45,
      0x6c,
      0x9f,
      0xce,
      0x10,
      0xa2
    ] => Some((
      2799,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf9, 0x06, 0xfc, 0xa9, 0x85, 0xb5, 0x54, 0xa9, 0x8f, 0x65, 0x84, 0x19, 0x3f, 0x4b, 0x18, 0x5b, 0x2a, 0xd7,
            0x1f, 0x30, 0xff, 0x75, 0xab, 0xb1, 0xd3, 0x04, 0x2c, 0xea, 0xd6, 0xc0, 0x12, 0x7d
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
      0x31,
      0xd1,
      0xf7,
      0x2c,
      0x16,
      0xeb,
      0x90,
      0xc9,
      0xd7,
      0x65,
      0x46,
      0x84,
      0x77,
      0x14,
      0xe6,
      0xe9
    ] => Some((
      2800,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9e, 0x42, 0xf3, 0x73, 0x57, 0x89, 0xe7, 0x7d, 0xe9, 0xfb, 0xcf, 0xcc, 0x1f, 0x1a, 0x38, 0x99, 0x98, 0xc8,
            0xc2, 0x4c, 0x05, 0xf0, 0x88, 0x5b, 0x5e, 0x37, 0x09, 0xa2, 0x9c, 0xb6, 0xd5, 0xc1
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
      0xd6,
      0x73,
      0x69,
      0x43,
      0xd4,
      0xcb,
      0x67,
      0x17,
      0xeb,
      0x88,
      0xd0,
      0x67,
      0x62,
      0x9f,
      0xb7,
      0x0a
    ] => Some((
      2801,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3e, 0x11, 0xb8, 0xf0, 0x60, 0x89, 0xb2, 0xd1, 0x0e, 0x0c, 0xf4, 0xf4, 0x88, 0x94, 0xfc, 0xf3, 0x3e, 0x42,
            0xb7, 0x71, 0x80, 0x6b, 0xcd, 0x4b, 0x92, 0xd5, 0x82, 0x99, 0xe6, 0xfd, 0x93, 0xc0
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
      0xfa,
      0x01,
      0xec,
      0x75,
      0xb3,
      0x37,
      0x3b,
      0xe5,
      0x52,
      0x3a,
      0x39,
      0x6d,
      0x37,
      0xd6,
      0x44,
      0x15
    ] => Some((
      2802,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xaf, 0x95, 0x35, 0x5e, 0x0e, 0x73, 0x46, 0x38, 0xd8, 0x96, 0x68, 0xf0, 0x56, 0x34, 0x9d, 0xe6, 0x6f, 0x22,
            0x7f, 0xd1, 0xfb, 0x97, 0x32, 0x3e, 0x33, 0xea, 0x3b, 0xe2, 0xe0, 0x43, 0x0c, 0x12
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
      0xb6,
      0x16,
      0x4f,
      0x46,
      0x26,
      0x9f,
      0x13,
      0xe9,
      0xc8,
      0x3c,
      0x10,
      0x5a,
      0xa2,
      0x25,
      0xfa,
      0x48
    ] => Some((
      2803,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf2, 0xc1, 0x75, 0xd1, 0x1a, 0xcb, 0x8a, 0x54, 0x67, 0x55, 0xd5, 0x34, 0xce, 0xde, 0x87, 0xe6, 0x8a, 0x19,
            0x11, 0x7a, 0x0e, 0x21, 0xa9, 0x54, 0x13, 0x77, 0x77, 0x66, 0xf3, 0x7f, 0xf6, 0x18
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
      0x1d,
      0x4d,
      0x74,
      0xae,
      0x8d,
      0xbd,
      0xef,
      0x3d,
      0xc2,
      0xa3,
      0xa8,
      0xc3,
      0x8b,
      0x80,
      0x4b,
      0xde
    ] => Some((
      2804,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x38, 0x03, 0xb4, 0x38, 0xa6, 0x98, 0x99, 0xd4, 0x16, 0x99, 0x87, 0xbc, 0x1f, 0xce, 0x95, 0x46, 0x14, 0xab,
            0x8f, 0xb2, 0x11, 0x58, 0x88, 0x07, 0x0e, 0x5f, 0x2e, 0xac, 0x4d, 0x74, 0x66, 0xff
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
      0xe5,
      0x6c,
      0xda,
      0x70,
      0xd0,
      0xdd,
      0x88,
      0x0e,
      0xa1,
      0xae,
      0xf9,
      0x79,
      0x3f,
      0xa5,
      0x6f,
      0x71
    ] => Some((
      2805,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x51, 0xb4, 0x08, 0x42, 0x0d, 0x16, 0xa8, 0x9a, 0x25, 0x30, 0xce, 0x8c, 0x5e, 0xdb, 0x89, 0xd4, 0xdb, 0x75,
            0xd3, 0x72, 0x9a, 0xba, 0xc8, 0x25, 0x63, 0x26, 0xcd, 0x13, 0xa0, 0x44, 0x6d, 0x6a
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
      0xb5,
      0xbc,
      0xb6,
      0x07,
      0x68,
      0xa1,
      0x17,
      0xd4,
      0x59,
      0xcd,
      0x1f,
      0x64,
      0x76,
      0xef,
      0xfd,
      0x81
    ] => Some((
      2806,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa4, 0xb8, 0xaa, 0x86, 0x6e, 0xfa, 0xeb, 0x1a, 0x38, 0x3d, 0xcd, 0x94, 0x04, 0x89, 0x19, 0x44, 0xf3, 0xdd,
            0x2e, 0xc8, 0x1e, 0xbf, 0x30, 0x0b, 0x4e, 0x5b, 0xd8, 0x43, 0xc6, 0xdd, 0xec, 0x50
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
      0xf3,
      0x1e,
      0x86,
      0x4d,
      0x16,
      0xd8,
      0x0d,
      0xa8,
      0x15,
      0x27,
      0x07,
      0x79,
      0x5f,
      0x74,
      0x70,
      0xa3
    ] => Some((
      2807,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa4, 0x59, 0xd4, 0x7d, 0xc3, 0xf9, 0x6c, 0xb4, 0xae, 0x01, 0x20, 0xc4, 0x6b, 0x84, 0x17, 0x9f, 0xb3, 0xba,
            0x24, 0xd5, 0xa6, 0xab, 0x73, 0x9a, 0x4b, 0x44, 0x3e, 0x48, 0x7c, 0x8f, 0xa9, 0x9b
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
      0x91,
      0x04,
      0x2b,
      0x31,
      0x17,
      0x67,
      0xd2,
      0x34,
      0x68,
      0x14,
      0x4a,
      0xa9,
      0x4c,
      0xcc,
      0x2f,
      0x65
    ] => Some((
      2808,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa5, 0x4a, 0xed, 0x2b, 0xe2, 0xd9, 0x51, 0x20, 0x91, 0x58, 0x45, 0x96, 0xea, 0x40, 0xb8, 0x9f, 0x71, 0xd3,
            0x76, 0xe2, 0x5f, 0xe9, 0x2f, 0x54, 0xc1, 0x9e, 0xd1, 0x4d, 0xff, 0x25, 0x4e, 0x3b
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
      0xc0,
      0xc6,
      0x90,
      0x63,
      0xff,
      0xc2,
      0x64,
      0x65,
      0x70,
      0x2b,
      0xa9,
      0x37,
      0xee,
      0xda,
      0x6b,
      0x87
    ] => Some((
      2809,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3a, 0x45, 0x1b, 0xa8, 0x0b, 0x9f, 0x67, 0xad, 0xa8, 0xd1, 0xe0, 0x7a, 0xc8, 0xaa, 0x9e, 0x14, 0xbe, 0x64,
            0x43, 0x6b, 0xc3, 0xdf, 0x9d, 0x1c, 0x44, 0xfa, 0x45, 0xfb, 0x5f, 0x31, 0xca, 0x68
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
      0x9a,
      0x71,
      0x5b,
      0x9f,
      0x82,
      0x79,
      0xde,
      0x42,
      0xd5,
      0xfb,
      0x82,
      0x95,
      0x3f,
      0x2e,
      0xdd,
      0x42
    ] => Some((
      2810,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdd, 0x47, 0xfe, 0xf1, 0x10, 0x4a, 0x05, 0xf1, 0x30, 0x24, 0xb9, 0xa8, 0x85, 0xeb, 0x72, 0xa6, 0x31, 0xda,
            0x82, 0x5f, 0xb8, 0xd6, 0x88, 0x06, 0x96, 0x69, 0xb5, 0x4b, 0x23, 0x60, 0x6e, 0x91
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
      0x2d,
      0x83,
      0xff,
      0x40,
      0x77,
      0x0f,
      0xa9,
      0x83,
      0xef,
      0x37,
      0x1e,
      0x67,
      0x91,
      0xdb,
      0xf1,
      0x55
    ] => Some((
      2811,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb6, 0x9e, 0x8e, 0x0c, 0xd6, 0xc0, 0xec, 0x59, 0x1d, 0x51, 0x7f, 0x1a, 0xde, 0x94, 0xa5, 0x07, 0x78, 0xc2,
            0xcd, 0x7e, 0x57, 0xe7, 0x08, 0xd1, 0x94, 0xa6, 0x42, 0x07, 0x7d, 0xa2, 0x90, 0x23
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
      0xc4,
      0x30,
      0x7a,
      0xee,
      0xaa,
      0xa1,
      0x4e,
      0xdd,
      0x31,
      0x23,
      0xcf,
      0x90,
      0xc2,
      0xdb,
      0xc3,
      0xce
    ] => Some((
      2812,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe7, 0xe9, 0x55, 0x5d, 0x3f, 0x64, 0x9b, 0x9a, 0x52, 0x4b, 0x8a, 0xc0, 0x3b, 0xde, 0x4a, 0x27, 0xfc, 0xa7,
            0xd4, 0x18, 0x93, 0x37, 0x73, 0xc1, 0xd2, 0x28, 0x68, 0x8f, 0x0d, 0xc3, 0x87, 0x2a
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
      0x70,
      0x05,
      0x61,
      0xb2,
      0x28,
      0xea,
      0x2a,
      0x03,
      0x98,
      0x5b,
      0xe9,
      0x92,
      0xd0,
      0x47,
      0x13,
      0x0e
    ] => Some((
      2813,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x49, 0xac, 0xfb, 0xc9, 0xae, 0x27, 0x6a, 0x3e, 0x17, 0xc2, 0xf4, 0xef, 0x90, 0x4f, 0x6f, 0x1d, 0x18, 0x65,
            0xe2, 0x5f, 0x9f, 0x94, 0xcd, 0x65, 0xa6, 0x76, 0x53, 0x02, 0xbb, 0xd3, 0x2d, 0xcf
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
      0x39,
      0x29,
      0xaf,
      0x4a,
      0x2c,
      0x34,
      0x7e,
      0xcc,
      0x25,
      0xae,
      0x28,
      0x5b,
      0xba,
      0x60,
      0x60,
      0xd4
    ] => Some((
      2814,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xca, 0x96, 0xb0, 0x55, 0xe1, 0x7f, 0x5a, 0xa3, 0x1a, 0x76, 0x9f, 0x22, 0x4c, 0xff, 0x90, 0xce, 0x41, 0x8f,
            0x0a, 0x9a, 0xa2, 0xce, 0x98, 0x3a, 0x1a, 0xcc, 0xe7, 0x08, 0x32, 0x64, 0x6a, 0xbb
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
      0x45,
      0xe4,
      0x6b,
      0x79,
      0x07,
      0x43,
      0x18,
      0x8d,
      0xfb,
      0x63,
      0x6c,
      0x6d,
      0x34,
      0xe4,
      0xe3,
      0xff
    ] => Some((
      2815,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5c, 0x20, 0xab, 0x24, 0x82, 0x52, 0xe5, 0xb4, 0x5a, 0x82, 0xce, 0x02, 0x23, 0x99, 0x78, 0x2f, 0x9a, 0x13,
            0x3b, 0xa8, 0x59, 0xad, 0xe2, 0xc7, 0x2e, 0xd1, 0x69, 0xa1, 0x58, 0xd2, 0xb1, 0x35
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
    2784 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::rig::hkaPose::enforce_skeleton_constraints_model_space_886e65c4e7(
        receiver as *mut crate::native::havok::animation::rig::hkaPose,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2785 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::rig::hkaPose::get_model_space_aabb_f8c2e4ca82(
        receiver as *mut crate::native::havok::animation::rig::hkaPose,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::havok::common::base::types::geometry::hkAabb
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2786 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::rig::hkaPose::get_synced_pose_local_space_52b802163c(
        receiver as *mut crate::native::havok::animation::rig::hkaPose,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2787 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::rig::hkaPose::get_synced_pose_model_space_4a45e31726(
        receiver as *mut crate::native::havok::animation::rig::hkaPose,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2788 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::rig::hkaPose::set_pose_local_space_73450403ec(receiver as *mut crate::native::havok::animation::rig::hkaPose, context, (check(args, 0, 11, 8)?) as *mut crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf).map(|_| value(VALUE_VOID, 0)).map_err(status)
    }
    2789 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::rig::hkaPose::set_pose_model_space_30e4d66d1c(receiver as *mut crate::native::havok::animation::rig::hkaPose, context, (check(args, 0, 11, 8)?) as *mut crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf).map(|_| value(VALUE_VOID, 0)).map_err(status)
    }
    2790 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::rig::hkaPose::set_to_reference_pose_00669fc7a3(
        receiver as *mut crate::native::havok::animation::rig::hkaPose,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2791 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::rig::hkaPose::sync_local_space_4cdad16439(
        receiver as *mut crate::native::havok::animation::rig::hkaPose,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2792 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::rig::hkaPose::sync_model_space_f7b98b7d93(
        receiver as *mut crate::native::havok::animation::rig::hkaPose,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2793 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::rig::hkaSkeletonUtils::calc_aabb_6ed89513a3(
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        (check(args, 2, 11, 8)?) as *mut i16,
        (check(args, 3, 11, 8)?) as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        (check(args, 4, 11, 8)?) as *mut crate::native::havok::common::base::types::geometry::hkAabb
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2794 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::rig::hkaSkeletonUtils::enforce_pose_constraints_model_space_7ddafb6429(
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::havok::animation::rig::hkaSkeleton,
        (check(args, 1, 11, 8)?) as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        (check(args, 2, 11, 8)?) as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2795 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::rig::hkaSkeletonUtils::get_ancestors_eb1db7ce4c(
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::havok::animation::rig::hkaSkeleton,
        (check(args, 1, 4, 16)?) as i16,
        (check(args, 2, 11, 8)?) as *mut crate::native::havok::common::base::container::array::hkArray__short
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2796 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::rig::hkaSkeletonUtils::has_valid_partitions_ef480ab82e(
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::havok::animation::rig::hkaSkeleton
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    2797 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::rig::hkaSkeletonUtils::mark_descendants_c3c932953e(
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::havok::animation::rig::hkaSkeleton,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 11, 8)?) as *mut u8,
        (check_bool(args, 3)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2798 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::rig::hkaSkeletonUtils::transform_local_pose_to_model_pose_cb9b9aa70a(
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut i16,
        (check(args, 2, 11, 8)?) as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        (check(args, 3, 11, 8)?) as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2799 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::rig::hkaSkeletonUtils::transform_local_pose_to_world_pose_09264dc9c7(
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut i16,
        (check(args, 2, 11, 8)?) as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        (check(args, 3, 11, 8)?) as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        (check(args, 4, 11, 8)?) as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2800 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::rig::hkaSkeletonUtils::transform_model_pose_to_local_pose_31d1f72c16(
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut i16,
        (check(args, 2, 11, 8)?) as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        (check(args, 3, 11, 8)?) as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2801 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::animation::rig::hkaSkeletonUtils::transform_world_pose_to_local_pose_d6736943d4(
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut i16,
        (check(args, 2, 11, 8)?) as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        (check(args, 3, 11, 8)?) as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        (check(args, 4, 11, 8)?) as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2802 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::common::base::math::qs_transform::hkQsTransformf::fast_renormalize_batch1_fa01ec75b3(
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        (check(args, 1, 11, 8)?) as *mut f32,
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2803 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::common::base::math::qs_transform::hkQsTransformf::fast_renormalize_batch2_b6164f4626(
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        f32::from_bits((check(args, 1, 9, 32)?) as u32),
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2804 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::common::base::math::qs_transform::hkQsTransformf::fast_renormalize_quaternion_batch_1d4d74ae8d(context, (check(args, 0, 11, 8)?) as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf, (check(args, 1, 5, 32)?) as u32).map(|_| value(VALUE_VOID, 0)).map_err(status)
    }
    2805 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::common::base::math::qs_transform::hkQsTransformf::get4x4_column_major_e56cda70d0(
        receiver as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        context,
        (check(args, 0, 11, 8)?) as *mut f32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2806 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::common::base::math::qs_transform::hkQsTransformf::is_ok_b5bcb60768(
        receiver as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2807 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::common::base::math::qs_transform::hkQsTransformf::set_f31e864d16(
        receiver as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::havok::common::base::math::matrix::hkMatrix4f
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2808 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::common::base::math::qs_transform::hkQsTransformf::set4x4_column_major_91042b3117(
        receiver as *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
        context,
        (check(args, 0, 11, 8)?) as *mut f32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2809 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::common::base::math::quaternion::hkQuaternionf::is_ok_c0c69063ff(
        receiver as *mut crate::native::havok::common::base::math::quaternion::hkQuaternionf,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    2810 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::common::base::math::quaternion::hkQuaternionf::set_axis_angle1_9a715b9f82(
        receiver as *mut crate::native::havok::common::base::math::quaternion::hkQuaternionf,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::havok::common::base::math::vector::hkVector4f,
        f32::from_bits((check(args, 1, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2811 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::common::base::math::quaternion::hkQuaternionf::set_from_euler_angles1_2d83ff4077(
        receiver as *mut crate::native::havok::common::base::math::quaternion::hkQuaternionf,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32),
        f32::from_bits((check(args, 1, 9, 32)?) as u32),
        f32::from_bits((check(args, 2, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2812 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::common::base::math::quaternion::hkQuaternionf::set_from_euler_angles2_c4307aeeaa(
        receiver as *mut crate::native::havok::common::base::math::quaternion::hkQuaternionf,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::havok::common::base::math::vector::hkSimdFloat32,
        (check(args, 1, 11, 8)?) as *mut crate::native::havok::common::base::math::vector::hkSimdFloat32,
        (check(args, 2, 11, 8)?) as *mut crate::native::havok::common::base::math::vector::hkSimdFloat32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2813 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::common::base::math::quaternion::hkQuaternionf::set_slerp_700561b228(
        receiver as *mut crate::native::havok::common::base::math::quaternion::hkQuaternionf,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::havok::common::base::math::quaternion::hkQuaternionf,
        (check(args, 1, 11, 8)?) as *mut crate::native::havok::common::base::math::quaternion::hkQuaternionf,
        (check(args, 2, 11, 8)?) as *mut crate::native::havok::common::base::math::vector::hkSimdFloat32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2814 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::common::base::object::hkBaseObject::virt_dtor_3929af4a2c(
        receiver as *mut crate::native::havok::common::base::object::hkBaseObject,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2815 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::havok::common::base::object::hkReferencedObject::remove_reference_45e46b7907(
        receiver as *mut crate::native::havok::common::base::object::hkReferencedObject,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
