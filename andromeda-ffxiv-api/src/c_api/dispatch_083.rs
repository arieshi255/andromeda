use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x35,
      0x0c,
      0xdd,
      0xca,
      0xd8,
      0xab,
      0xf0,
      0x29,
      0x8d,
      0x7e,
      0x1a,
      0x73,
      0x10,
      0xa1,
      0xd6,
      0xf9
    ] => Some((
      2656,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x53, 0x87, 0x70, 0x11, 0xcc, 0x14, 0xa4, 0x49, 0x9c, 0xf5, 0x2a, 0xc6, 0xb0, 0x1c, 0xe9, 0x1d, 0xbf, 0xf8,
            0x5c, 0xef, 0xb0, 0x99, 0xe0, 0xd8, 0x6a, 0x80, 0x12, 0xda, 0x5c, 0x1d, 0x59, 0x48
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
      0x3b,
      0xbe,
      0x49,
      0x11,
      0x14,
      0x0d,
      0x44,
      0xdc,
      0x24,
      0x57,
      0x63,
      0x12,
      0x1f,
      0xc0,
      0x86,
      0x1e
    ] => Some((
      2657,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd7, 0x31, 0x6f, 0x04, 0x0e, 0xb3, 0xcf, 0x6b, 0x71, 0x00, 0xa1, 0x15, 0xad, 0x22, 0x6e, 0x89, 0xdc, 0x1d,
            0x0f, 0xc8, 0xc9, 0x16, 0x06, 0x40, 0x77, 0x07, 0xc6, 0x90, 0x34, 0x7a, 0xa4, 0x0b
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
      0xa8,
      0xa6,
      0xc5,
      0x1f,
      0x83,
      0xa3,
      0xb4,
      0x1b,
      0xb0,
      0xa1,
      0xda,
      0x3c,
      0x49,
      0x2c,
      0xa2,
      0x7a
    ] => Some((
      2658,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdb, 0xc2, 0xf5, 0x0f, 0x53, 0x09, 0xb3, 0x02, 0x9e, 0xfc, 0x53, 0x64, 0x89, 0xd7, 0xc1, 0x6f, 0x08, 0x81,
            0x97, 0xa3, 0xef, 0x5d, 0xf3, 0x99, 0xf4, 0x34, 0x66, 0x68, 0x99, 0x2e, 0x47, 0x33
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
      0xbb,
      0x5f,
      0x42,
      0xdf,
      0x49,
      0x9e,
      0x31,
      0x73,
      0x3d,
      0xc6,
      0xb3,
      0x8b,
      0x2b,
      0x2e,
      0x74,
      0x58
    ] => Some((
      2659,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xeb, 0xcc, 0xf3, 0xf0, 0xa3, 0x97, 0xcb, 0xcf, 0xd1, 0x7b, 0x53, 0xae, 0x1e, 0xac, 0x73, 0xad, 0x26, 0xb1,
            0x9e, 0x4d, 0x90, 0xd2, 0x3e, 0x36, 0xbf, 0x67, 0x19, 0x49, 0x73, 0xde, 0x71, 0x22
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
      0x46,
      0xa4,
      0x5a,
      0x75,
      0x93,
      0xfb,
      0x31,
      0x10,
      0xc9,
      0x4c,
      0xbb,
      0x9e,
      0x87,
      0x11,
      0x3d,
      0x7d
    ] => Some((
      2660,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x45, 0x74, 0x29, 0x2f, 0x14, 0x4f, 0x9c, 0x90, 0x75, 0x72, 0xef, 0x16, 0xe4, 0xf3, 0x33, 0xfe, 0x03, 0x7c,
            0x2e, 0x99, 0xf2, 0xfb, 0xfa, 0xdb, 0x5d, 0x79, 0xef, 0x36, 0x5d, 0x82, 0xee, 0x2d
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
      0xb3,
      0xdc,
      0x08,
      0xba,
      0xba,
      0x4b,
      0xa2,
      0x09,
      0xf6,
      0xb3,
      0xdc,
      0x46,
      0x02,
      0x97,
      0x39,
      0x84
    ] => Some((
      2661,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbb, 0x02, 0xdc, 0x6f, 0xe2, 0x9a, 0x98, 0x58, 0xa0, 0xe7, 0x90, 0xb9, 0xb0, 0x69, 0x66, 0x28, 0xd5, 0x78,
            0xe2, 0x1f, 0xdb, 0x83, 0x6b, 0x9c, 0x18, 0x1e, 0xdb, 0x86, 0x29, 0x50, 0x1e, 0x84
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
      0x0f,
      0x31,
      0xd8,
      0x3b,
      0x85,
      0xd5,
      0xaa,
      0xe4,
      0x1d,
      0xad,
      0xa7,
      0x31,
      0x7e,
      0xaf,
      0xc5,
      0xe7
    ] => Some((
      2662,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6c, 0x12, 0x83, 0xfd, 0x1f, 0x35, 0xce, 0xcd, 0x3d, 0x9e, 0x2c, 0xdc, 0x8e, 0xbe, 0x95, 0xda, 0x4d, 0x8d,
            0xa7, 0x88, 0x12, 0x66, 0x5a, 0xd1, 0x0c, 0x12, 0x6f, 0x2b, 0xe8, 0x56, 0x50, 0xc5
          ]
        },
        argument_count: 0,
        result_kind: 2,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xd5,
      0x3b,
      0x24,
      0x99,
      0xb5,
      0xb3,
      0xf7,
      0xb2,
      0x8e,
      0x56,
      0x8a,
      0x32,
      0x07,
      0x05,
      0x9c,
      0x05
    ] => Some((
      2663,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb8, 0x44, 0x77, 0xa5, 0xa9, 0x73, 0x86, 0x44, 0x9f, 0xfa, 0x82, 0x5d, 0x0f, 0x68, 0xea, 0x9c, 0x67, 0x50,
            0xae, 0xf4, 0xac, 0x0b, 0x00, 0x94, 0x55, 0x7c, 0x44, 0x84, 0x30, 0x1f, 0xad, 0x3e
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
      0x74,
      0xd0,
      0xc7,
      0x9d,
      0xfd,
      0x20,
      0xc8,
      0xc0,
      0xde,
      0xa6,
      0xe1,
      0x3a,
      0xcd,
      0xe4,
      0xbe,
      0x4b
    ] => Some((
      2664,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x13, 0xf5, 0x39, 0x2e, 0xe5, 0xa2, 0x05, 0xb7, 0xae, 0x20, 0x53, 0xba, 0x5d, 0x84, 0x8c, 0xff, 0x90, 0x5c,
            0xd6, 0x09, 0xdd, 0xdb, 0x00, 0x33, 0xec, 0xfa, 0x2f, 0x4e, 0x65, 0xd6, 0x40, 0x52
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
      0x79,
      0x4f,
      0x50,
      0xd3,
      0x79,
      0x02,
      0x0c,
      0x9d,
      0x3c,
      0x13,
      0xc7,
      0xf8,
      0x74,
      0x05,
      0x56,
      0x11
    ] => Some((
      2665,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8f, 0xa0, 0x44, 0x4a, 0x0c, 0xfd, 0x15, 0x0f, 0x9a, 0x8f, 0x0a, 0x06, 0xc0, 0x45, 0x2d, 0x2d, 0x32, 0xde,
            0x40, 0x58, 0xe4, 0xf9, 0x74, 0xe8, 0xa7, 0xd9, 0xf1, 0x2a, 0xe1, 0x5b, 0x98, 0xae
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
      0x90,
      0x13,
      0xc4,
      0xd1,
      0xbd,
      0x90,
      0x74,
      0xeb,
      0x81,
      0x1b,
      0xfe,
      0xef,
      0xc2,
      0x29,
      0x34,
      0x69
    ] => Some((
      2666,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x20, 0xde, 0x84, 0x4f, 0x6b, 0x86, 0x9a, 0xfa, 0xd0, 0x41, 0x3b, 0xb1, 0x81, 0xf3, 0x08, 0x4d, 0x02, 0x2e,
            0x74, 0x2d, 0xeb, 0x72, 0x07, 0xb2, 0xee, 0xef, 0xc5, 0x2d, 0xb0, 0x0c, 0xdc, 0x30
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
      0x78,
      0x09,
      0x47,
      0x9a,
      0xae,
      0x50,
      0x4c,
      0x5b,
      0x39,
      0x46,
      0x03,
      0xff,
      0xb3,
      0x45,
      0xa9,
      0x3a
    ] => Some((
      2667,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe0, 0xe5, 0x4f, 0xab, 0x72, 0x37, 0x0f, 0x9b, 0xd3, 0x34, 0xbf, 0x90, 0x62, 0xec, 0xd7, 0xf9, 0x5b, 0x1f,
            0xca, 0xa4, 0x51, 0x6a, 0x93, 0x07, 0x3f, 0x49, 0xca, 0x4d, 0xbf, 0xbb, 0x28, 0xe5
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
      0xa6,
      0xcc,
      0xc6,
      0xcc,
      0x5a,
      0xa3,
      0xf2,
      0x39,
      0x25,
      0x8c,
      0x14,
      0x9c,
      0xc7,
      0x54,
      0xa9,
      0xb5
    ] => Some((
      2668,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x79, 0xa4, 0x27, 0x4e, 0x48, 0x6e, 0x6b, 0x41, 0x62, 0xfe, 0xf4, 0x97, 0xde, 0x38, 0x9c, 0x00, 0x92, 0x30,
            0x04, 0xe9, 0x70, 0x2c, 0x09, 0x21, 0x79, 0xeb, 0x7e, 0x0d, 0xdb, 0x0c, 0x4e, 0xf4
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
      0xbb,
      0x7c,
      0x88,
      0x53,
      0xb3,
      0xe5,
      0xe4,
      0xf7,
      0xb6,
      0x3f,
      0x4a,
      0xe8,
      0xa3,
      0xbf,
      0xae,
      0x6b
    ] => Some((
      2669,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x51, 0x2f, 0xef, 0x86, 0x0a, 0xe7, 0xad, 0x39, 0xe8, 0x67, 0x03, 0x23, 0xd0, 0xc4, 0x15, 0x66, 0xa5, 0x5a,
            0x6b, 0xff, 0xa3, 0xac, 0xc8, 0x13, 0xd6, 0x90, 0x3e, 0x62, 0x16, 0xde, 0xdc, 0x45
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
      0xe3,
      0xde,
      0x76,
      0x8e,
      0xe3,
      0x7e,
      0x2f,
      0x5c,
      0xdc,
      0x3d,
      0x3f,
      0x20,
      0x3e,
      0x4b,
      0xe8,
      0x64
    ] => Some((
      2670,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1a, 0x6b, 0x12, 0x41, 0x10, 0xa2, 0x89, 0xef, 0xb6, 0x73, 0xae, 0xa2, 0xf9, 0x4e, 0x8d, 0xdc, 0xd8, 0xc9,
            0xb4, 0xe1, 0x14, 0xd3, 0x51, 0xcd, 0xe7, 0x53, 0x81, 0xf9, 0xc1, 0x2f, 0x72, 0x73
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
      0xfb,
      0xd2,
      0x9e,
      0x8f,
      0x31,
      0xac,
      0x0e,
      0x49,
      0xd8,
      0x0d,
      0xa9,
      0x83,
      0xfd,
      0x75,
      0xf6,
      0x35
    ] => Some((
      2671,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x75, 0x24, 0xe9, 0xe1, 0x12, 0x71, 0x2e, 0xf8, 0x8e, 0x75, 0xc9, 0x2c, 0x11, 0xa2, 0xf2, 0x70, 0x1b, 0x9a,
            0xf1, 0xcd, 0x2a, 0xd5, 0x7b, 0xbd, 0xcf, 0x6a, 0x85, 0x6a, 0xdc, 0x2b, 0x82, 0x30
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
      0x93,
      0x0e,
      0x03,
      0x65,
      0xd7,
      0xfa,
      0x48,
      0x90,
      0x60,
      0x90,
      0x2b,
      0xcf,
      0x8a,
      0x09,
      0x4d,
      0xd7
    ] => Some((
      2672,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x06, 0x05, 0xdc, 0xf6, 0xc1, 0xc5, 0x67, 0x92, 0x0b, 0xa5, 0x35, 0x71, 0x16, 0x36, 0x5f, 0x07, 0xc0, 0xcf,
            0xb6, 0x55, 0x6e, 0x1d, 0x7b, 0xa7, 0xe1, 0xd6, 0x25, 0x07, 0xad, 0x32, 0x44, 0xff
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
      0x1b,
      0x5c,
      0x86,
      0xc3,
      0x13,
      0xcb,
      0x4f,
      0x52,
      0x02,
      0xf4,
      0x38,
      0xbf,
      0x24,
      0x25,
      0x52,
      0xa0
    ] => Some((
      2673,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf8, 0x4b, 0x7c, 0x60, 0xd7, 0x16, 0x0d, 0x23, 0x67, 0xd9, 0xee, 0x4f, 0x1d, 0xc7, 0xa5, 0x5b, 0x04, 0x81,
            0xc9, 0x8f, 0x9f, 0x39, 0x1a, 0x6f, 0xa6, 0x03, 0xf2, 0x83, 0x64, 0x5d, 0x9b, 0x97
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
      0x0e,
      0xdf,
      0x18,
      0xc0,
      0xd2,
      0x83,
      0x88,
      0xdf,
      0x58,
      0x6e,
      0xf5,
      0xdd,
      0xd1,
      0x10,
      0xe9,
      0xb9
    ] => Some((
      2674,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x42, 0x38, 0xfd, 0x8d, 0x26, 0x3d, 0xf7, 0x9b, 0x4c, 0x60, 0x7d, 0xa2, 0x39, 0x58, 0xdf, 0xb6, 0x64, 0x1a,
            0x7b, 0x05, 0x78, 0xbf, 0x66, 0xc3, 0xb0, 0xa4, 0x36, 0x2e, 0x92, 0x34, 0x11, 0x23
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
      0x04,
      0x45,
      0x83,
      0x92,
      0x1f,
      0x18,
      0x5c,
      0xff,
      0x7f,
      0x3f,
      0xf8,
      0xd7,
      0x48,
      0xcc,
      0xee,
      0xdc
    ] => Some((
      2675,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb0, 0x26, 0xa7, 0xf2, 0x00, 0xe8, 0xd5, 0x9a, 0x6a, 0x74, 0x19, 0xe7, 0x40, 0x7c, 0xc3, 0x19, 0xd0, 0xb5,
            0x57, 0x66, 0x9a, 0x60, 0x1a, 0xde, 0x73, 0xc4, 0xf0, 0xae, 0x58, 0x4f, 0x50, 0x3c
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
      0x73,
      0x72,
      0x99,
      0x7d,
      0x96,
      0x67,
      0xe5,
      0x20,
      0x20,
      0x1f,
      0xca,
      0x92,
      0xc8,
      0xf4,
      0x01,
      0x01
    ] => Some((
      2676,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb3, 0x4f, 0xa3, 0x54, 0x1e, 0x4c, 0x87, 0x4f, 0xc2, 0xbe, 0x44, 0x00, 0x7b, 0xff, 0xdd, 0xa9, 0xb1, 0x40,
            0xce, 0xc6, 0x58, 0x8d, 0xe7, 0xae, 0x60, 0xbd, 0xc5, 0xab, 0xea, 0x1d, 0x81, 0x1c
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
      0x67,
      0x25,
      0x20,
      0x51,
      0xc1,
      0x98,
      0xb4,
      0x66,
      0xdf,
      0xa5,
      0x94,
      0x3b,
      0x17,
      0xc3,
      0xd3,
      0xa8
    ] => Some((
      2677,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb9, 0xfe, 0x4d, 0x59, 0xb4, 0x98, 0x9d, 0x5e, 0x9e, 0xe1, 0x13, 0x68, 0x6a, 0xe6, 0x6e, 0x85, 0x1d, 0xe6,
            0x8a, 0xa7, 0x48, 0xc7, 0x3a, 0x9e, 0xcd, 0x3d, 0xaf, 0xc3, 0x1e, 0xda, 0x5f, 0x62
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
      0x31,
      0x51,
      0xeb,
      0x11,
      0xed,
      0x0b,
      0x96,
      0xfc,
      0x0e,
      0x84,
      0x7b,
      0x50,
      0x4b,
      0xb2,
      0x2a,
      0xfd
    ] => Some((
      2678,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x53, 0xa5, 0x24, 0x6f, 0x5c, 0xe0, 0xbe, 0x02, 0x95, 0x3c, 0x15, 0xac, 0x07, 0x2a, 0x69, 0xdb, 0x7f, 0xf4,
            0x22, 0x31, 0x23, 0x67, 0xf8, 0x5f, 0x65, 0x15, 0x6e, 0x71, 0x89, 0x5d, 0x2c, 0xa9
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
      0xe9,
      0x63,
      0xc4,
      0xcf,
      0x4b,
      0xfd,
      0x30,
      0xa2,
      0x78,
      0xd4,
      0xec,
      0x84,
      0xb9,
      0x70,
      0xfd,
      0x63
    ] => Some((
      2679,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x17, 0x6d, 0xc2, 0xae, 0x00, 0x48, 0xf8, 0x3c, 0xcb, 0xab, 0xbb, 0x61, 0x90, 0x30, 0x6f, 0xe0, 0x65, 0xc5,
            0x6f, 0x8c, 0xad, 0x8f, 0x67, 0x25, 0xde, 0xf4, 0xd0, 0x39, 0x7b, 0xce, 0xa9, 0xae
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
      0x90,
      0x50,
      0xf3,
      0xde,
      0xf7,
      0x96,
      0xdc,
      0x2a,
      0x0d,
      0x85,
      0xfa,
      0x66,
      0xba,
      0xb7,
      0x84,
      0xc0
    ] => Some((
      2680,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x17, 0x19, 0x9a, 0xed, 0x3f, 0x9d, 0x1f, 0xf7, 0x40, 0xb8, 0x4b, 0xc3, 0x92, 0x85, 0x18, 0xa6, 0x61, 0xd4,
            0x78, 0x7b, 0x30, 0x5e, 0x25, 0x03, 0x05, 0x1f, 0x10, 0xd0, 0x14, 0xe7, 0x59, 0x1f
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
      0xec,
      0x0e,
      0xa7,
      0x8e,
      0xa9,
      0x7f,
      0xa3,
      0xe3,
      0x48,
      0xa1,
      0x39,
      0x21,
      0x3d,
      0xef,
      0x4a,
      0x14
    ] => Some((
      2681,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x59, 0x5e, 0x33, 0x77, 0x2b, 0x44, 0xc7, 0x9a, 0x17, 0x27, 0xbf, 0x2f, 0x8d, 0xe9, 0x18, 0x5f, 0xcf, 0xff,
            0x7f, 0xfa, 0x8d, 0x70, 0xb8, 0x25, 0x4d, 0xb6, 0x66, 0xa7, 0x0d, 0xf8, 0xe2, 0x88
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
      0xaa,
      0x8d,
      0xdc,
      0xd3,
      0xe4,
      0x77,
      0xd1,
      0x1b,
      0xbd,
      0xcc,
      0xac,
      0xfc,
      0x63,
      0xb3,
      0x05,
      0xee
    ] => Some((
      2682,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xad, 0x49, 0x0f, 0xde, 0xd0, 0x9d, 0x0e, 0x75, 0x6d, 0x98, 0xc5, 0xd9, 0x7d, 0x55, 0xa2, 0x1c, 0x39, 0xa7,
            0x5f, 0x9b, 0x04, 0x33, 0xb8, 0x5d, 0xa4, 0x1b, 0xe2, 0xc2, 0xf1, 0xcd, 0x2d, 0x09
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
      0xc1,
      0x53,
      0x4c,
      0xd4,
      0x46,
      0xa0,
      0x86,
      0x21,
      0x9e,
      0xa8,
      0xcc,
      0x86,
      0x98,
      0x7f,
      0xa5,
      0x52
    ] => Some((
      2683,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x90, 0x3d, 0x99, 0x7a, 0xc8, 0x66, 0x75, 0x7a, 0xdf, 0x65, 0xe3, 0x05, 0x38, 0x8e, 0xe9, 0xca, 0x91, 0x5a,
            0x31, 0x9d, 0x8b, 0x72, 0x53, 0x7f, 0xad, 0xa1, 0x7f, 0xd1, 0xf6, 0x67, 0xb4, 0x49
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
      0xc4,
      0x80,
      0x73,
      0xbc,
      0x28,
      0xbe,
      0xd2,
      0x32,
      0xa9,
      0x7e,
      0x34,
      0xc3,
      0x30,
      0x4e,
      0x65,
      0x3f
    ] => Some((
      2684,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xee, 0x00, 0x93, 0x01, 0x5d, 0xb1, 0x83, 0x89, 0xa0, 0xe9, 0xfa, 0x03, 0x11, 0xd2, 0xa2, 0xbc, 0xce, 0xde,
            0x1d, 0x63, 0xd3, 0xbb, 0x24, 0x22, 0x08, 0xc8, 0xf0, 0x31, 0x39, 0x3e, 0x72, 0xe5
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
      0xdb,
      0x1d,
      0x70,
      0x81,
      0xa1,
      0x4f,
      0xe8,
      0x1c,
      0x83,
      0x0e,
      0x6c,
      0x5e,
      0xe7,
      0xf8,
      0x2d,
      0x26
    ] => Some((
      2685,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x50, 0xa8, 0xff, 0x36, 0x23, 0xb1, 0xa3, 0x56, 0xde, 0x0d, 0x6b, 0x0a, 0xb5, 0xc5, 0xaa, 0xa1, 0x40, 0x4f,
            0xe4, 0x59, 0xf4, 0xa9, 0x7e, 0x67, 0xaf, 0xff, 0xa7, 0x4d, 0xe7, 0x5f, 0x1d, 0x8e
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
      0xa6,
      0x33,
      0xb3,
      0x4b,
      0x76,
      0x56,
      0x3d,
      0xe0,
      0xb6,
      0x52,
      0xb6,
      0xaf,
      0x6d,
      0xff,
      0x8f,
      0xe9
    ] => Some((
      2686,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x12, 0x24, 0x14, 0x14, 0xfd, 0x45, 0xe9, 0x5d, 0xef, 0xff, 0x74, 0xf1, 0x48, 0x59, 0x3b, 0xc7, 0x84, 0x7e,
            0xda, 0x7e, 0xb5, 0xf4, 0x36, 0x39, 0xde, 0xe9, 0x14, 0xc4, 0x44, 0xb7, 0xb4, 0x8d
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
      0x1f,
      0x3b,
      0x38,
      0xd5,
      0xed,
      0xbc,
      0xe6,
      0x24,
      0x59,
      0xc4,
      0xe2,
      0xac,
      0x0f,
      0xba,
      0x14,
      0x38
    ] => Some((
      2687,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb6, 0xf0, 0x82, 0x50, 0x82, 0x06, 0x9d, 0x36, 0xbb, 0xc9, 0x6a, 0x17, 0xd2, 0x1c, 0x07, 0xbc, 0x9b, 0xee,
            0x3c, 0xbb, 0xb5, 0xf3, 0x60, 0x09, 0x95, 0x66, 0x70, 0x73, 0xbf, 0xed, 0x03, 0x83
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
    2656 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::set_depth_layer_350cddcad8(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2657 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::set_focus_node_3bbe491114(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkResNode,
        (check_bool(args, 1)?) as u8,
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2658 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::set_open_transition_a8a6c51f83(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32),
        (check(args, 1, 4, 16)?) as i16,
        (check(args, 2, 4, 16)?) as i16,
        f32::from_bits((check(args, 3, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2659 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::set_operation_guide_bb5f42df49(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::OperationGuide
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2660 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::set_position_46a45a7593(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 4, 16)?) as i16,
        (check(args, 1, 4, 16)?) as i16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2661 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::set_scale_b3dc08baba(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32),
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2662 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::set_scale_to_hud_layout_scale_0f31d83b85(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context
      )
      .map(|result| value(2, result as u64))
      .map_err(status)
    }
    2663 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::set_size_d53b2499b5(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2664 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::set_size_from_config_74d0c79dfd(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32),
        f32::from_bits((check(args, 1, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2665 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::set_x_794f50d379(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 4, 16)?) as i16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2666 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::set_y_9013c4d1bd(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 4, 16)?) as i16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2667 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::should_allow_cursor_focus_7809479aae(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2668 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::should_collide_with_window_a6ccc6cc5a(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkCollisionNode
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2669 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::should_ignore_inputs_bb7c8853b3(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2670 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::show_e3de768ee3(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check_bool(args, 0)?) as u8,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2671 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::subscribe_atk_array_data_fbd29e8f31(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2672 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::unsubscribe_atk_array_data_930e0365d7(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 1, 8)?) as u8,
        (check_bool(args, 2)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2673 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::update_1b5c86c313(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2674 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::update_applied_visibility_state_0edf18c0d2(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2675 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::update_collision_node_list_044583921f(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2676 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitManager::addon_request_update_by_id_7372997d96(
        receiver as *mut crate::native::component::gui::AtkUnitManager,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 11, 8)?) as *mut *mut crate::native::component::gui::NumberArrayData,
        (check(args, 2, 11, 8)?) as *mut *mut crate::native::component::gui::StringArrayData,
        (check_bool(args, 3)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2677 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitManager::get_addon_by_id_67252051c1(
        receiver as *mut crate::native::component::gui::AtkUnitManager,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2678 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitManager::get_addon_by_node_3151eb11ed(
        receiver as *mut crate::native::component::gui::AtkUnitManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkResNode
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2679 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitManager::get_addon_collision_e963c4cf4b(
        receiver as *mut crate::native::component::gui::AtkUnitManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AddonCollision,
        (check(args, 1, 4, 16)?) as i16,
        (check(args, 2, 4, 16)?) as i16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2680 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitManager::refresh_addon_9050f3def7(
        receiver as *mut crate::native::component::gui::AtkUnitManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkUnitBase,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 11, 8)?) as *mut crate::native::component::gui::AtkValue
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2681 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitManager::set_addon_depth_layer_ec0ea78ea9(
        receiver as *mut crate::native::component::gui::AtkUnitManager,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2682 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitManager::set_addon_depth_layer_and_order_aa8ddcd3e4(
        receiver as *mut crate::native::component::gui::AtkUnitManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkUnitBase,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 3, 16)?) as u16,
        (check(args, 3, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2683 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitManager::set_addon_order_after_c1534cd446(
        receiver as *mut crate::native::component::gui::AtkUnitManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkUnitBase,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::AtkUnitBase,
        (check_bool(args, 2)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2684 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitManager::set_addon_visibility_c48073bc28(
        receiver as *mut crate::native::component::gui::AtkUnitManager,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check_bool(args, 1)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2685 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitManager::should_apply_screen_text_base_scale_db1d7081a1(
        receiver as *mut crate::native::component::gui::AtkUnitManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkUnitBase
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2686 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitManager::should_apply_ui_base_scale_a633b34b76(
        receiver as *mut crate::native::component::gui::AtkUnitManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkUnitBase
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2687 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitManager::update_cursor_1f3b38d5ed(
        receiver as *mut crate::native::component::gui::AtkUnitManager,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
