use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x17,
      0xb6,
      0x0a,
      0xf0,
      0x6c,
      0x53,
      0xf6,
      0x9d,
      0xb5,
      0x64,
      0x3e,
      0xf0,
      0xd7,
      0x00,
      0xa9,
      0xb4
    ] => Some((
      2624,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb7, 0x82, 0xff, 0xa9, 0x8f, 0x4d, 0x4f, 0x0f, 0xb3, 0x6d, 0x61, 0x36, 0xff, 0xae, 0x29, 0x86, 0xe5, 0xae,
            0xb2, 0x52, 0x90, 0x32, 0x76, 0x7d, 0x54, 0x3d, 0xe0, 0x29, 0xee, 0x29, 0xe0, 0xfb
          ]
        },
        argument_count: 0,
        result_kind: 9,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x51,
      0x0a,
      0x3d,
      0x56,
      0xed,
      0x70,
      0xa5,
      0xb0,
      0x9f,
      0x5e,
      0x30,
      0x32,
      0x8f,
      0x81,
      0x8c,
      0xcf
    ] => Some((
      2625,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcf, 0xe6, 0x67, 0x54, 0x19, 0x1a, 0xb7, 0x8c, 0x3e, 0x9c, 0x75, 0x90, 0x8e, 0x0e, 0x71, 0x62, 0x1e, 0xa2,
            0x0d, 0xf6, 0xba, 0xb3, 0xb3, 0x72, 0x31, 0x4e, 0xce, 0x3d, 0xc1, 0xcc, 0x53, 0x94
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
      0x6c,
      0x5c,
      0xc5,
      0x6f,
      0xd6,
      0xd3,
      0xfd,
      0x02,
      0x36,
      0x95,
      0xc7,
      0x83,
      0x2c,
      0x8b,
      0xc8,
      0x52
    ] => Some((
      2626,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x60, 0xe0, 0x0a, 0xd5, 0x0e, 0x3f, 0x27, 0x7e, 0x18, 0xdf, 0xe0, 0x22, 0x3b, 0xd7, 0x52, 0xc7, 0xe4, 0x5f,
            0xd7, 0x1d, 0xd9, 0xb7, 0x49, 0x07, 0x1c, 0xcd, 0x65, 0xfc, 0x0b, 0x3b, 0xd0, 0x33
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
      0x05,
      0xa6,
      0xa8,
      0xb4,
      0xd9,
      0xdb,
      0xf4,
      0x90,
      0x04,
      0xd4,
      0x07,
      0xa8,
      0x16,
      0xa7,
      0x20,
      0x90
    ] => Some((
      2627,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3c, 0x19, 0x3a, 0x2f, 0x93, 0x87, 0xf8, 0x40, 0x55, 0xcf, 0x0e, 0x79, 0xaf, 0x05, 0xb4, 0x55, 0xe7, 0x9a,
            0xc0, 0x1e, 0x1c, 0xe2, 0xdd, 0x14, 0xa9, 0xe4, 0x5e, 0x93, 0x8e, 0x9e, 0xc7, 0x35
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
      0x5f,
      0xdb,
      0x1d,
      0x3e,
      0x67,
      0xa7,
      0x8e,
      0x90,
      0x05,
      0x4b,
      0xef,
      0xf8,
      0x63,
      0x5e,
      0x2e,
      0xc6
    ] => Some((
      2628,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8e, 0xcb, 0x00, 0xa9, 0x48, 0x32, 0xb8, 0x5f, 0x85, 0xb1, 0x8a, 0x5c, 0x99, 0x59, 0x98, 0x12, 0x6a, 0xd7,
            0x2b, 0xf2, 0x02, 0xa4, 0x13, 0xed, 0x39, 0x65, 0x6d, 0xf3, 0xc8, 0x58, 0x10, 0xe2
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
      0x61,
      0xe1,
      0xd5,
      0x78,
      0x11,
      0xdd,
      0xc1,
      0x65,
      0xd4,
      0x5f,
      0xc1,
      0xfb,
      0xa0,
      0x07,
      0x48
    ] => Some((
      2629,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xeb, 0x3f, 0x75, 0xbb, 0xc8, 0xf3, 0xb8, 0x4e, 0x4b, 0x29, 0x12, 0x40, 0x56, 0x55, 0x8a, 0xfa, 0x01, 0xbc,
            0x54, 0x81, 0x5d, 0x40, 0xe4, 0x1b, 0x90, 0x19, 0xe4, 0x5e, 0x50, 0x4f, 0x5c, 0xbb
          ]
        },
        argument_count: 0,
        result_kind: 4,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x15,
      0x75,
      0x58,
      0xb3,
      0x96,
      0x2d,
      0xb1,
      0x27,
      0xb2,
      0x94,
      0xf9,
      0x48,
      0xf2,
      0xaa,
      0x8f,
      0xa3
    ] => Some((
      2630,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x00, 0x63, 0xf8, 0xb7, 0x9b, 0x36, 0xb6, 0xaa, 0x83, 0x72, 0xea, 0x04, 0x06, 0x9d, 0xd4, 0x90, 0x42, 0x37,
            0x8a, 0x49, 0x0b, 0x2b, 0x36, 0x1e, 0x71, 0x24, 0xe8, 0xd5, 0x52, 0x7e, 0xca, 0xaa
          ]
        },
        argument_count: 0,
        result_kind: 4,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x34,
      0x5e,
      0x65,
      0x06,
      0xd4,
      0xf4,
      0x47,
      0x6e,
      0x1e,
      0x52,
      0x1f,
      0x5c,
      0x89,
      0xec,
      0x29,
      0xf5
    ] => Some((
      2631,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc0, 0x04, 0x2b, 0x27, 0xe8, 0xa9, 0x9a, 0x61, 0x5c, 0x7c, 0x97, 0x2e, 0x56, 0xc2, 0x66, 0xef, 0x79, 0x3b,
            0x39, 0xeb, 0x16, 0x2d, 0x3a, 0xa5, 0xb4, 0x3b, 0xd3, 0x87, 0x42, 0xd7, 0x04, 0x10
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
      0x12,
      0x28,
      0x17,
      0x3f,
      0x95,
      0x23,
      0x09,
      0xa7,
      0x0e,
      0xdb,
      0x7b,
      0x46,
      0x01,
      0x46,
      0x51,
      0x69
    ] => Some((
      2632,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6c, 0xe2, 0x2b, 0x03, 0xca, 0x25, 0xf8, 0xe4, 0x1c, 0xb2, 0x80, 0xb7, 0x17, 0x82, 0x48, 0x95, 0xfe, 0xe9,
            0xe2, 0x3c, 0x99, 0x1a, 0xcc, 0xff, 0xd1, 0x47, 0x6e, 0xb4, 0x9b, 0x89, 0x92, 0x17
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
      0xbc,
      0x0a,
      0xda,
      0x25,
      0x29,
      0x63,
      0x02,
      0xad,
      0x17,
      0x8e,
      0x8e,
      0xc1,
      0x9b,
      0x0f,
      0xf6,
      0xf2
    ] => Some((
      2633,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1a, 0x29, 0x5c, 0x00, 0x13, 0xaa, 0xdc, 0xb5, 0xab, 0x4f, 0x9d, 0xdf, 0x93, 0x17, 0x62, 0xc1, 0x42, 0x04,
            0xee, 0xfd, 0x76, 0xd1, 0x61, 0x70, 0x77, 0xd5, 0xc9, 0x02, 0x55, 0x4a, 0xc7, 0x4f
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
      0x45,
      0xba,
      0xb4,
      0x0f,
      0xc1,
      0x4f,
      0x0f,
      0x39,
      0xa8,
      0xe2,
      0xba,
      0xf1,
      0x74,
      0x79,
      0xed,
      0x51
    ] => Some((
      2634,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x24, 0x55, 0x52, 0x7c, 0x19, 0xa1, 0xd3, 0x72, 0xfa, 0x78, 0x97, 0xbd, 0x25, 0x82, 0xab, 0x06, 0x6d, 0xa7,
            0x69, 0xac, 0xe5, 0x70, 0xa8, 0xff, 0xbc, 0x5f, 0xaf, 0x13, 0xc5, 0x82, 0xe3, 0x69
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
      0x64,
      0x8f,
      0x5f,
      0xfb,
      0x8a,
      0x3e,
      0x0e,
      0xa4,
      0xa5,
      0xea,
      0xf0,
      0xf2,
      0x74,
      0x6d,
      0x63,
      0x4e
    ] => Some((
      2635,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf6, 0x75, 0x01, 0x28, 0xb4, 0x13, 0xa6, 0x80, 0xee, 0x8d, 0x26, 0x7c, 0x9a, 0x53, 0xcf, 0x61, 0x99, 0x09,
            0xf4, 0x65, 0x45, 0xc0, 0x93, 0xaa, 0x62, 0x93, 0x85, 0x4e, 0xa8, 0xb9, 0x92, 0x05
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
      0x61,
      0xaf,
      0xed,
      0x5b,
      0x18,
      0xc6,
      0x75,
      0x56,
      0xa9,
      0xb7,
      0xb8,
      0x82,
      0xef,
      0x66,
      0xa4,
      0xb7
    ] => Some((
      2636,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x97, 0xd6, 0x14, 0x87, 0x35, 0x7f, 0xb5, 0x07, 0xe2, 0xd4, 0x0e, 0x7d, 0x97, 0xeb, 0x68, 0x68, 0xa3, 0xcb,
            0x6c, 0x56, 0x43, 0xc5, 0x9c, 0xbb, 0x39, 0x52, 0x05, 0x68, 0x54, 0xfb, 0xf9, 0x27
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
      0xb1,
      0xb8,
      0xf4,
      0x71,
      0x02,
      0xd5,
      0xd7,
      0xbc,
      0x3d,
      0xd9,
      0xae,
      0x25,
      0xf0,
      0xa0,
      0xdc,
      0x78
    ] => Some((
      2637,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd8, 0x3c, 0xed, 0xf2, 0x9c, 0x58, 0xd1, 0x0d, 0x5b, 0x0f, 0xd1, 0x7d, 0x31, 0xec, 0x1c, 0x09, 0x88, 0x5b,
            0x35, 0x92, 0xd5, 0x69, 0xf8, 0xbe, 0x99, 0xb1, 0x82, 0x17, 0x5e, 0x41, 0xde, 0x04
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
      0x51,
      0x49,
      0x22,
      0xf4,
      0x53,
      0x07,
      0x8e,
      0x89,
      0xd0,
      0x2e,
      0xa9,
      0x08,
      0x33,
      0x0a,
      0x23,
      0xd1
    ] => Some((
      2638,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x26, 0x0c, 0x1f, 0x0a, 0xa2, 0xa7, 0x96, 0x4e, 0x89, 0x84, 0x59, 0x57, 0xd3, 0x7d, 0x1d, 0xe4, 0x71, 0x26,
            0xd1, 0xa5, 0x61, 0xd0, 0xc8, 0x1b, 0xed, 0xb6, 0x31, 0xcf, 0x52, 0x94, 0x3a, 0xc0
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
      0x3e,
      0x8d,
      0x42,
      0x39,
      0x9c,
      0x81,
      0x0c,
      0x93,
      0x7e,
      0xf1,
      0x7a,
      0x03,
      0x34,
      0xa4,
      0xe2,
      0x66
    ] => Some((
      2639,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x57, 0xe4, 0xfd, 0xb9, 0xc7, 0x9e, 0x42, 0xfa, 0xee, 0x6b, 0x0c, 0x8f, 0x31, 0x0a, 0x9b, 0x73, 0xc9, 0xbd,
            0x5b, 0x51, 0x7d, 0x1b, 0x12, 0x1a, 0x9f, 0xd8, 0x53, 0x2b, 0xc0, 0x3d, 0x8f, 0x66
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
      0x7c,
      0x65,
      0x86,
      0xad,
      0x7f,
      0x9d,
      0xe0,
      0x17,
      0xf1,
      0x2e,
      0x46,
      0x81,
      0xa1,
      0x8a,
      0x6a,
      0xc4
    ] => Some((
      2640,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x14, 0x11, 0x40, 0x8a, 0xbc, 0x76, 0x41, 0x94, 0xc8, 0x07, 0xcc, 0xcb, 0xaf, 0x80, 0x7a, 0xce, 0xbc, 0xe5,
            0x11, 0x37, 0xff, 0x00, 0x08, 0xab, 0xc2, 0xaf, 0xe1, 0x39, 0x09, 0xd5, 0xc1, 0xab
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
      0x83,
      0x5a,
      0x8c,
      0xd8,
      0xf6,
      0x80,
      0x16,
      0x6c,
      0x7d,
      0xf4,
      0xdd,
      0x1f,
      0x41,
      0x61,
      0x14,
      0x2e
    ] => Some((
      2641,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc9, 0x18, 0xdc, 0x08, 0xde, 0xf6, 0x63, 0x41, 0x47, 0xda, 0xaf, 0xdb, 0x39, 0xe0, 0x88, 0xe4, 0x11, 0xd3,
            0x3f, 0x21, 0x64, 0xfa, 0x2b, 0x3e, 0x06, 0xa2, 0xd6, 0x89, 0x40, 0xf0, 0xf5, 0x91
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
      0x63,
      0x04,
      0xef,
      0xde,
      0x2e,
      0x7d,
      0x75,
      0x81,
      0xe2,
      0xd2,
      0x49,
      0x38,
      0x75,
      0x2d,
      0x80,
      0xdc
    ] => Some((
      2642,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0f, 0x54, 0xfd, 0x99, 0x7b, 0xad, 0xf4, 0x33, 0x15, 0x0d, 0x95, 0xee, 0x5e, 0xc5, 0xd5, 0xa4, 0xc6, 0x3e,
            0x06, 0x46, 0x65, 0x7d, 0xa9, 0x9c, 0x00, 0x68, 0x6a, 0x14, 0x34, 0x13, 0xe8, 0x64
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
      0x71,
      0x65,
      0x23,
      0x19,
      0x3b,
      0x2f,
      0xd2,
      0x19,
      0x08,
      0x44,
      0xfc,
      0xc1,
      0x45,
      0x96,
      0x25,
      0xb1
    ] => Some((
      2643,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6d, 0x07, 0x81, 0x30, 0x2e, 0x13, 0x0a, 0xc2, 0xb0, 0xc2, 0xc9, 0xd9, 0xf0, 0x2b, 0x68, 0xcf, 0x63, 0xcd,
            0xec, 0x50, 0x06, 0xfb, 0xd3, 0x3a, 0xda, 0x5f, 0xd6, 0xdf, 0x38, 0x40, 0x89, 0x69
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
      0x9c,
      0x96,
      0xb9,
      0x61,
      0xb8,
      0x8e,
      0xc4,
      0x44,
      0x1c,
      0x04,
      0x7a,
      0x8e,
      0xa7,
      0x3d,
      0x46,
      0x0a
    ] => Some((
      2644,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd3, 0x81, 0xac, 0xca, 0x3e, 0x95, 0x58, 0x0a, 0xcd, 0xad, 0x30, 0x60, 0x98, 0x9b, 0xfb, 0x90, 0x1a, 0xcd,
            0xa5, 0x35, 0x48, 0x09, 0x54, 0x36, 0x83, 0xfb, 0x2b, 0x44, 0x6e, 0x14, 0xb3, 0x29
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
      0xdf,
      0x76,
      0x21,
      0x09,
      0xf5,
      0xb2,
      0xdd,
      0xc5,
      0x6a,
      0xf9,
      0x36,
      0xa4,
      0x01,
      0x2d,
      0x98,
      0x01
    ] => Some((
      2645,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x76, 0xbc, 0x5a, 0x85, 0x66, 0x14, 0x2e, 0x11, 0x00, 0x6e, 0x02, 0x8e, 0xfd, 0x19, 0x0e, 0x1f, 0xf9, 0x03,
            0x24, 0x1a, 0xad, 0x53, 0x6b, 0xeb, 0xb7, 0x60, 0xeb, 0x3d, 0x3b, 0x43, 0x4b, 0xfc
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
      0x43,
      0x51,
      0x58,
      0x59,
      0x56,
      0x8f,
      0xa8,
      0x7d,
      0xc0,
      0xae,
      0x86,
      0xb4,
      0xd0,
      0xc4,
      0x1b,
      0x2a
    ] => Some((
      2646,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3a, 0x1d, 0x6a, 0xc8, 0x31, 0x35, 0xa6, 0xb6, 0xa5, 0x57, 0x29, 0xcb, 0x98, 0x50, 0x43, 0xbc, 0xde, 0x8a,
            0xf1, 0x7d, 0x0e, 0x2b, 0xd2, 0xd2, 0xbf, 0x43, 0x59, 0x79, 0xfc, 0x2b, 0xa1, 0xed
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
      0x10,
      0xa5,
      0x53,
      0xb5,
      0x7b,
      0x8b,
      0xbb,
      0x24,
      0xc6,
      0x52,
      0x45,
      0x46,
      0x58,
      0x45,
      0x4a,
      0x5f
    ] => Some((
      2647,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb1, 0xa5, 0xac, 0xec, 0xe4, 0x4e, 0x08, 0xc6, 0xc5, 0x08, 0xfd, 0xc5, 0x27, 0x23, 0x35, 0x9a, 0xd0, 0xb3,
            0x72, 0x1f, 0x89, 0x5c, 0x86, 0xaa, 0x11, 0xb6, 0xde, 0x13, 0x3b, 0x7a, 0x02, 0x58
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
      0x9a,
      0x57,
      0x5b,
      0x7b,
      0x9c,
      0xba,
      0xb5,
      0x85,
      0xe8,
      0xd5,
      0x54,
      0xcb,
      0x43,
      0x60,
      0x88,
      0x19
    ] => Some((
      2648,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x23, 0x6a, 0x81, 0xff, 0x2f, 0x1f, 0x3b, 0x1e, 0xe4, 0xae, 0x4e, 0x51, 0xaa, 0xe1, 0xd9, 0x50, 0xa3, 0xdd,
            0x4a, 0xc0, 0xd9, 0x1d, 0xb1, 0x14, 0x77, 0xd2, 0x8e, 0x63, 0x9d, 0xd2, 0xa3, 0x4f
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
      0x4d,
      0x33,
      0x94,
      0x00,
      0x35,
      0xf1,
      0xab,
      0xa8,
      0xcc,
      0xf3,
      0x09,
      0x67,
      0xae,
      0xfb,
      0xfc
    ] => Some((
      2649,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7b, 0xc7, 0x6d, 0xf6, 0x03, 0x42, 0x87, 0x22, 0xb3, 0x3b, 0x89, 0x35, 0x82, 0xf3, 0x3a, 0x45, 0x48, 0xae,
            0x85, 0x5e, 0x2d, 0xb7, 0x65, 0x65, 0xdd, 0xaa, 0x80, 0x23, 0x20, 0xb8, 0x3b, 0x14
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
      0xba,
      0xdc,
      0xf1,
      0xe6,
      0xef,
      0x17,
      0x13,
      0x0e,
      0xbb,
      0x1b,
      0xdd,
      0x34,
      0x77,
      0xe6,
      0x4a
    ] => Some((
      2650,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdf, 0xc0, 0xde, 0x5f, 0xf6, 0xdf, 0x18, 0x61, 0x77, 0x6b, 0x9e, 0xa3, 0xc4, 0x17, 0x33, 0x5b, 0xcc, 0xb0,
            0xea, 0x2f, 0x15, 0x78, 0x39, 0x1e, 0x67, 0x1c, 0x58, 0xac, 0x28, 0x78, 0xbf, 0x38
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
      0xa4,
      0x4e,
      0x4d,
      0x0e,
      0x6a,
      0x6d,
      0xe4,
      0x38,
      0x78,
      0x77,
      0x3c,
      0x73,
      0x57,
      0x53,
      0xdf,
      0xd7
    ] => Some((
      2651,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6e, 0x30, 0x11, 0x81, 0x22, 0x38, 0x8f, 0xa8, 0xa9, 0x5e, 0x96, 0xa4, 0x04, 0x3f, 0xae, 0x62, 0x3a, 0xb5,
            0xa0, 0x20, 0x44, 0xf3, 0xf7, 0xa4, 0x7e, 0xa0, 0xf0, 0x0c, 0x36, 0x62, 0x2f, 0x8e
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
      0x8a,
      0x20,
      0x2a,
      0x2a,
      0x8f,
      0x03,
      0x22,
      0x66,
      0x42,
      0xac,
      0xfd,
      0xc6,
      0x2a,
      0xe1,
      0xcc,
      0x55
    ] => Some((
      2652,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4b, 0xfb, 0x0d, 0xad, 0xcf, 0x88, 0xc1, 0x55, 0xef, 0x01, 0x57, 0x50, 0x2f, 0x10, 0xf5, 0xd0, 0xff, 0x16,
            0xc9, 0xa1, 0x4c, 0xee, 0xf4, 0xc5, 0x3d, 0xaa, 0x01, 0x85, 0xbd, 0x95, 0x50, 0x31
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
      0x03,
      0x68,
      0x4f,
      0x52,
      0xf5,
      0xf8,
      0x9a,
      0xd5,
      0xbc,
      0xef,
      0xa9,
      0xdd,
      0x23,
      0x72,
      0x3f
    ] => Some((
      2653,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc8, 0xca, 0x81, 0x76, 0xf4, 0x77, 0x59, 0xdb, 0xfd, 0xdc, 0x79, 0x92, 0x1c, 0x64, 0x5a, 0x60, 0xee, 0xfc,
            0x5e, 0x5b, 0x7c, 0xc2, 0x6d, 0x85, 0x54, 0x8b, 0xf7, 0xe5, 0x9d, 0x1e, 0x1a, 0xf8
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
      0x40,
      0x5d,
      0xe7,
      0xea,
      0x55,
      0x94,
      0x39,
      0x32,
      0x5b,
      0xb7,
      0x23,
      0xe1,
      0x4c,
      0x0a,
      0x19,
      0x7e
    ] => Some((
      2654,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb9, 0x94, 0xb7, 0x2b, 0xd8, 0x89, 0x56, 0xac, 0x93, 0xe2, 0x39, 0x3d, 0xc4, 0x56, 0x89, 0x69, 0xbe, 0x10,
            0x47, 0x18, 0xf0, 0x8c, 0x21, 0xab, 0x7b, 0xfd, 0x27, 0x2e, 0xf0, 0xb5, 0xb4, 0x5e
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
      0x79,
      0x96,
      0x75,
      0x3c,
      0x80,
      0x69,
      0x21,
      0x5d,
      0x7d,
      0x7a,
      0xae,
      0x10,
      0xc3,
      0x55,
      0xe2,
      0xf0
    ] => Some((
      2655,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xba, 0x2f, 0x06, 0x50, 0xe1, 0x9d, 0x13, 0x83, 0x14, 0xc6, 0x5d, 0x23, 0x24, 0xae, 0x7e, 0xe1, 0x62, 0xdb,
            0xb4, 0xec, 0xda, 0xd1, 0xb1, 0x96, 0x54, 0x71, 0x86, 0x8a, 0xfe, 0x32, 0xc8, 0x5b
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
    2624 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::get_scale_17b60af06c(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    2625 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::get_size_510a3d56ed(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 11, 8)?) as *mut u16,
        (check(args, 1, 11, 8)?) as *mut u16,
        (check_bool(args, 2)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2626 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::get_text_node_by_id_6c5cc56fd6(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2627 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::get_unit_base_for_focus_05a6a8b4d9(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2628 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::get_window_bounds_5fdb1d3e67(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::math::Bounds
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2629 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::get_x_5261e1d578(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context
      )
      .map(|result| value(4, result as u64))
      .map_err(status)
    }
    2630 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::get_y_157558b396(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context
      )
      .map(|result| value(4, result as u64))
      .map_err(status)
    }
    2631 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::handle_back_button_input_345e6506d4(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check_bool(args, 1)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2632 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::handle_cursor_type_change_1228173f95(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2633 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::handle_custom_input_bc0ada2529(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::atk_event_data_members::AtkInputData
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2634 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::handle_d_pad_input_45bab40fc1(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check_bool(args, 1)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2635 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::hide_648f5ffb8a(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check_bool(args, 0)?) as u8,
        (check_bool(args, 1)?) as u8,
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2636 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::hide2_61afed5b18(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2637 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::initialize_b1b8f47102(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2638 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::is_fully_loaded_514922f453(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2639 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::load_uld_resource_handle_3e8d42399c(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2640 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::move_delta_7c6586ad7f(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 11, 8)?) as *mut i16,
        (check(args, 1, 11, 8)?) as *mut i16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2641 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::on_config_loaded_835a8cd8f6(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2642 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::on_focus_change_6304efde2e(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2643 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::on_mouse_out_716523193b(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2644 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::on_mouse_over_9c96b961b8(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2645 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::on_move_df762109f5(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2646 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::on_refresh_4351585956(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::AtkValue
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2647 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::on_requested_update_10a553b57b(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 11, 8)?) as *mut *mut crate::native::component::gui::NumberArrayData,
        (check(args, 1, 11, 8)?) as *mut *mut crate::native::component::gui::StringArrayData
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2648 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::on_screen_size_change_9a575b7b9c(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2649 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::on_setup_0f4d339400(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::AtkValue
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2650 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::open_f8badcf1e6(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2651 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::play_sound_effect_a44e4d0e6a(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2652 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::set_alpha_8a202a2a8f(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2653 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::set_atk_values_b203684f52(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::AtkValue
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2654 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::set_close_transition_405de7ea55(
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
    2655 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkUnitBase::set_component_focus_node_7996753c80(
        receiver as *mut crate::native::component::gui::AtkUnitBase,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkComponentBase
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
