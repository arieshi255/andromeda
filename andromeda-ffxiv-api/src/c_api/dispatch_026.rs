use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x92,
      0xf3,
      0xed,
      0x80,
      0xee,
      0xfe,
      0xf1,
      0x37,
      0xbc,
      0xb7,
      0x94,
      0xfb,
      0x01,
      0xd2,
      0xbe,
      0xf2
    ] => Some((
      832,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x33, 0xbf, 0x04, 0x6f, 0x0c, 0xd6, 0xbf, 0x4c, 0xc3, 0xe5, 0xa0, 0x4d, 0xbd, 0x9a, 0x8b, 0x6a, 0x5b, 0xfc,
            0xf5, 0xee, 0x67, 0xb6, 0xd0, 0x71, 0x42, 0xd9, 0x1e, 0x05, 0xb8, 0x2b, 0x0e, 0x5a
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
      0xfd,
      0x69,
      0x96,
      0x88,
      0x9b,
      0xdf,
      0x81,
      0xf0,
      0x9d,
      0x5c,
      0xec,
      0xf2,
      0x82,
      0x73,
      0x22,
      0x43
    ] => Some((
      833,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x68, 0x27, 0x79, 0x5e, 0xcb, 0x43, 0x91, 0xa9, 0xe3, 0x4d, 0xfd, 0x76, 0x5f, 0x8e, 0x96, 0xb5, 0xd9, 0xbb,
            0xb3, 0xc6, 0x09, 0x11, 0x70, 0xbf, 0x89, 0xdb, 0x40, 0x82, 0x0a, 0x99, 0xf4, 0x01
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
      0x4a,
      0x78,
      0x64,
      0x66,
      0xa1,
      0xc8,
      0xf6,
      0x69,
      0xdc,
      0xac,
      0xd6,
      0xa9,
      0xc7,
      0xc8,
      0xb2
    ] => Some((
      834,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xda, 0x09, 0x42, 0x0d, 0xc5, 0xc6, 0xc9, 0xc8, 0x95, 0x93, 0x7a, 0xab, 0x9c, 0x0f, 0xfc, 0xe9, 0xda, 0xa7,
            0x51, 0xb5, 0xf4, 0xeb, 0x3a, 0x39, 0xbb, 0xb9, 0xb2, 0x10, 0x4a, 0x34, 0x35, 0xcc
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
      0x33,
      0x8f,
      0xbc,
      0x27,
      0xc0,
      0x6f,
      0xfd,
      0x20,
      0x60,
      0xbb,
      0xe7,
      0x1a,
      0xf8,
      0xc7,
      0xaa,
      0x79
    ] => Some((
      835,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x05, 0x65, 0x55, 0x88, 0xf0, 0x11, 0x3c, 0x2a, 0x79, 0xf2, 0xa6, 0xc6, 0xff, 0xbd, 0x1a, 0xb0, 0xf0, 0xca,
            0x22, 0xe8, 0x0f, 0x67, 0x6c, 0x30, 0x2e, 0x92, 0xd0, 0x24, 0x62, 0xbe, 0xbe, 0xa4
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
      0x01,
      0x41,
      0x90,
      0xcd,
      0xca,
      0xb2,
      0x61,
      0x89,
      0x4b,
      0x3b,
      0x78,
      0xc1,
      0xba,
      0xc1,
      0x7e,
      0x0c
    ] => Some((
      836,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe8, 0x2f, 0x1f, 0xbf, 0x52, 0x0d, 0x8c, 0xe5, 0x62, 0x31, 0x40, 0x28, 0x06, 0xab, 0x6c, 0x82, 0x99, 0xe6,
            0x4b, 0xce, 0x75, 0x4a, 0xc8, 0x5f, 0xa4, 0xc8, 0x0d, 0xa1, 0x57, 0x9e, 0x3b, 0x1c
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
      0x40,
      0xae,
      0x04,
      0x45,
      0x58,
      0x49,
      0x0b,
      0xe3,
      0xa4,
      0xe0,
      0x9e,
      0x11,
      0x7b,
      0xae,
      0xff,
      0xe2
    ] => Some((
      837,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x17, 0xe9, 0x63, 0x2b, 0xac, 0x73, 0xc1, 0xf2, 0x20, 0xa7, 0x43, 0x60, 0x7f, 0xae, 0x30, 0x36, 0xbb, 0x01,
            0xeb, 0x20, 0x99, 0xdd, 0x0f, 0xd5, 0x72, 0x5b, 0x66, 0x7b, 0x83, 0x69, 0x5b, 0xd6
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
      0x96,
      0x8a,
      0x57,
      0x86,
      0x48,
      0x4d,
      0x21,
      0xe1,
      0xd6,
      0x65,
      0x03,
      0xdb,
      0x8a,
      0xed,
      0xf1
    ] => Some((
      838,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd0, 0x66, 0x9b, 0x68, 0xf9, 0x11, 0x00, 0x12, 0xd1, 0x95, 0xf0, 0x71, 0x6a, 0xc1, 0x4e, 0xfa, 0xa3, 0x92,
            0xed, 0x96, 0x27, 0x5a, 0x5f, 0x93, 0xb8, 0x0f, 0x39, 0xfd, 0xb5, 0xd6, 0xbe, 0xc4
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
      0x9c,
      0x00,
      0xe6,
      0xa0,
      0x61,
      0xcb,
      0x27,
      0x96,
      0x83,
      0xbd,
      0x43,
      0xf6,
      0xe5,
      0x66,
      0x8c,
      0x75
    ] => Some((
      839,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdb, 0xee, 0x5f, 0x86, 0xa7, 0xd1, 0x5d, 0x96, 0x91, 0xcd, 0xa3, 0xb9, 0x46, 0x34, 0x9c, 0x61, 0x1e, 0x57,
            0x81, 0xbe, 0xf0, 0x83, 0x4f, 0x3b, 0xd5, 0xd6, 0xe5, 0x4e, 0x76, 0x22, 0xe8, 0x6a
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
      0x34,
      0x86,
      0x9d,
      0xce,
      0x95,
      0xca,
      0xfb,
      0x23,
      0x5b,
      0x8e,
      0x99,
      0x94,
      0x59,
      0xc3,
      0xe0,
      0x9c
    ] => Some((
      840,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd6, 0xac, 0x26, 0x95, 0xa0, 0xb8, 0x36, 0x67, 0xc2, 0x6f, 0x02, 0xc9, 0x20, 0xda, 0x8c, 0x3c, 0x6b, 0x09,
            0x24, 0x6d, 0x36, 0x99, 0x6d, 0xb3, 0x67, 0x86, 0x72, 0x6a, 0x9d, 0x66, 0x75, 0x23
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
      0xab,
      0x57,
      0x62,
      0x29,
      0x90,
      0xfc,
      0x52,
      0x3d,
      0x64,
      0x3d,
      0x62,
      0x57,
      0x2f,
      0xda,
      0x98,
      0xd6
    ] => Some((
      841,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x96, 0xfc, 0x65, 0x71, 0x32, 0x22, 0xbd, 0x09, 0xbc, 0x41, 0xdc, 0x71, 0xc8, 0xae, 0xf9, 0x36, 0x55, 0xed,
            0xef, 0xff, 0x9a, 0x6a, 0xc4, 0x76, 0x1f, 0xcd, 0xe5, 0x1e, 0x8f, 0x7a, 0x65, 0x12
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
      0xc2,
      0x13,
      0x2a,
      0xd2,
      0xbc,
      0x3b,
      0x26,
      0x56,
      0x4d,
      0x6f,
      0x55,
      0xaf,
      0x43,
      0xfa,
      0x46,
      0xb4
    ] => Some((
      842,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x24, 0x77, 0x4c, 0x41, 0x2f, 0x8c, 0xc2, 0x77, 0x76, 0x5e, 0x62, 0xfd, 0xe3, 0xdd, 0xc3, 0x9c, 0xa9, 0xea,
            0x24, 0x11, 0x04, 0x85, 0x42, 0xb3, 0x3d, 0xcb, 0x25, 0x19, 0x3f, 0xff, 0x0b, 0xa1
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
      0x75,
      0x77,
      0xc4,
      0x98,
      0x33,
      0x45,
      0xc9,
      0x40,
      0x24,
      0x40,
      0x49,
      0x93,
      0x98,
      0xb4,
      0x18,
      0x4c
    ] => Some((
      843,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfe, 0x9a, 0x33, 0x49, 0xd0, 0xd1, 0x78, 0xcb, 0x03, 0x5f, 0x43, 0x63, 0xcf, 0x1d, 0xa2, 0x23, 0xce, 0x44,
            0x4a, 0xeb, 0x02, 0x1b, 0xc0, 0xa0, 0x4c, 0x59, 0xa0, 0x47, 0xea, 0x6e, 0x84, 0x60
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
      0xfe,
      0xab,
      0x01,
      0xf2,
      0x5c,
      0x8d,
      0x0e,
      0xb6,
      0x98,
      0x62,
      0x28,
      0x8f,
      0x1b,
      0x23,
      0xe5,
      0x60
    ] => Some((
      844,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x13, 0xe1, 0xc4, 0xcc, 0x44, 0xc1, 0x5f, 0x72, 0xad, 0xd7, 0xc1, 0x1b, 0x7f, 0xb0, 0xfc, 0x03, 0xbc, 0x2f,
            0x83, 0x15, 0x78, 0x7e, 0x52, 0xad, 0xfa, 0x44, 0xd2, 0x19, 0x15, 0x0d, 0x83, 0x35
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
      0xde,
      0xec,
      0xf6,
      0xa9,
      0x85,
      0x5f,
      0x73,
      0xa5,
      0x9d,
      0x5c,
      0xf7,
      0x48,
      0xa9,
      0x00,
      0x61,
      0xfa
    ] => Some((
      845,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb5, 0xb4, 0x97, 0x90, 0x40, 0x45, 0x30, 0xf6, 0x0d, 0x12, 0xb5, 0x2c, 0x84, 0xc7, 0x57, 0x97, 0xb8, 0x65,
            0x14, 0xa8, 0xdf, 0x0a, 0xbe, 0xec, 0x88, 0xd3, 0x77, 0x71, 0x81, 0xf5, 0xe5, 0xcf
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
      0x2d,
      0x1e,
      0xf0,
      0xe4,
      0x23,
      0x85,
      0x85,
      0x6b,
      0x7b,
      0xbc,
      0x9b,
      0xee,
      0xa0,
      0x3e,
      0x39,
      0x3c
    ] => Some((
      846,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x63, 0xb1, 0x69, 0x00, 0x6c, 0x29, 0x7a, 0x54, 0x1b, 0xe6, 0x55, 0x19, 0x60, 0x5c, 0xc8, 0x15, 0xf6, 0x5e,
            0x1f, 0x42, 0x14, 0x71, 0xc3, 0xd8, 0x8f, 0xd7, 0x85, 0xc5, 0x75, 0x71, 0x35, 0x5a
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
      0x8f,
      0x49,
      0xcd,
      0xa8,
      0x18,
      0x62,
      0xad,
      0x06,
      0xd8,
      0xd7,
      0x9d,
      0x93,
      0x72,
      0xd4,
      0x4e,
      0xc7
    ] => Some((
      847,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x40, 0xe7, 0x81, 0x7d, 0x89, 0x6d, 0xb3, 0xbc, 0x51, 0x69, 0x1f, 0xd7, 0xfd, 0xb5, 0x5e, 0x4d, 0xcc, 0xac,
            0x6f, 0xd3, 0x62, 0x3c, 0xab, 0x3b, 0xd8, 0x3d, 0xe1, 0x54, 0xf4, 0xb9, 0x4c, 0x28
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
      0x3a,
      0x79,
      0x4e,
      0x84,
      0x2b,
      0x77,
      0xd2,
      0xe3,
      0xe7,
      0xb7,
      0x3a,
      0xb4,
      0xbc,
      0xa9,
      0xf2,
      0x33
    ] => Some((
      848,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x54, 0xed, 0x63, 0xa4, 0xed, 0x99, 0x23, 0x39, 0xde, 0x3a, 0x95, 0x54, 0xcf, 0x90, 0x8b, 0x51, 0xe2, 0x8d,
            0xc5, 0x1f, 0x75, 0x7f, 0x23, 0xe1, 0x0e, 0x8a, 0x7c, 0x6d, 0x5a, 0xe2, 0x16, 0xf2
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
      0x64,
      0x0d,
      0x24,
      0xcc,
      0x5c,
      0x25,
      0xdd,
      0xe6,
      0xcc,
      0xe1,
      0xa6,
      0xeb,
      0x01,
      0x1c,
      0x59,
      0xde
    ] => Some((
      849,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7e, 0xc3, 0x69, 0x6c, 0xc0, 0x0a, 0x63, 0x84, 0x58, 0x14, 0x47, 0xae, 0x10, 0xc8, 0x86, 0x7c, 0x7f, 0x29,
            0x1a, 0x9e, 0xac, 0xf8, 0xc9, 0xc2, 0x27, 0x74, 0x90, 0x0b, 0x96, 0xba, 0x41, 0x1b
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
      0x73,
      0x84,
      0x5c,
      0xd5,
      0x4b,
      0xfb,
      0xc6,
      0x55,
      0xd4,
      0xa7,
      0x7d,
      0x11,
      0x4b,
      0x46,
      0xea,
      0x80
    ] => Some((
      850,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x97, 0x49, 0x8e, 0xa8, 0x6c, 0xc6, 0x00, 0xee, 0xc8, 0x93, 0xe3, 0x31, 0x39, 0x08, 0x41, 0x0d, 0xab, 0x28,
            0xb8, 0x59, 0x2d, 0x19, 0x26, 0xba, 0x83, 0xc6, 0x70, 0x5a, 0xe6, 0x5b, 0x0b, 0x34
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
      0x69,
      0x82,
      0xe2,
      0x49,
      0x07,
      0xce,
      0x90,
      0x18,
      0x62,
      0x7f,
      0x9a,
      0x28,
      0x07,
      0x90,
      0xf7,
      0x9b
    ] => Some((
      851,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb6, 0x00, 0xda, 0x4e, 0x0a, 0xdf, 0x4c, 0x5f, 0x31, 0x40, 0x16, 0xab, 0xef, 0xdd, 0xab, 0x0a, 0xc1, 0xb7,
            0x8d, 0x28, 0xf5, 0x44, 0x49, 0x6d, 0x31, 0xdf, 0x29, 0xa7, 0x32, 0xb8, 0xf2, 0x20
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
      0x9e,
      0xc7,
      0xf5,
      0xa5,
      0x55,
      0x04,
      0xb6,
      0x0f,
      0x7f,
      0x7d,
      0xae,
      0xae,
      0x31,
      0x0a,
      0x20,
      0x06
    ] => Some((
      852,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x17, 0x42, 0xf9, 0x01, 0xd8, 0xb2, 0x2e, 0x92, 0x80, 0x50, 0x13, 0xa7, 0x78, 0x74, 0x4d, 0x71, 0x55, 0x2f,
            0x8d, 0xd6, 0x69, 0x6e, 0x98, 0x21, 0x16, 0x2b, 0x9a, 0xb7, 0x53, 0x39, 0x2e, 0x60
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
      0x48,
      0xa3,
      0xa4,
      0x52,
      0xa0,
      0xda,
      0xfe,
      0x01,
      0x0a,
      0xff,
      0x2a,
      0x95,
      0x3d,
      0xc1,
      0x3d
    ] => Some((
      853,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbf, 0x60, 0x7a, 0x3b, 0x31, 0xd5, 0xb5, 0x68, 0xd8, 0xd4, 0xbb, 0xdb, 0xd4, 0x11, 0x0e, 0x33, 0xf3, 0x8c,
            0x16, 0x86, 0x6c, 0x57, 0xef, 0x07, 0x09, 0x0a, 0x5f, 0xea, 0x45, 0xbc, 0xd7, 0x1b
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
      0x40,
      0xa1,
      0xa8,
      0x6a,
      0x67,
      0x27,
      0xae,
      0x11,
      0x03,
      0x2d,
      0xef,
      0x79,
      0x7e,
      0x02,
      0xba,
      0xf4
    ] => Some((
      854,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc3, 0x94, 0xfb, 0x0c, 0x60, 0x3a, 0xac, 0x8a, 0x08, 0x87, 0xe6, 0xc7, 0x21, 0x15, 0xf8, 0xba, 0xb6, 0xbc,
            0x98, 0x59, 0x98, 0x97, 0x4b, 0xb9, 0xad, 0x32, 0xe8, 0x3a, 0x11, 0x28, 0x77, 0x6f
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
      0xde,
      0xac,
      0x10,
      0x69,
      0x0d,
      0xae,
      0x1e,
      0xbe,
      0x1e,
      0x0b,
      0x59,
      0x3e,
      0xd8,
      0x7a,
      0x85,
      0x53
    ] => Some((
      855,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x14, 0x8c, 0x3d, 0xb3, 0xef, 0x53, 0x23, 0xb5, 0x7c, 0xcd, 0xf9, 0x57, 0x40, 0x16, 0x44, 0x85, 0xd2, 0x76,
            0x41, 0xe0, 0x74, 0x82, 0x10, 0x61, 0x22, 0x33, 0x91, 0xa5, 0xd0, 0xe6, 0x80, 0x69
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
      0x36,
      0xb0,
      0x78,
      0x6e,
      0x5f,
      0xba,
      0xb2,
      0x17,
      0xf5,
      0xf0,
      0x42,
      0x53,
      0x9a,
      0x2d,
      0x07,
      0xa9
    ] => Some((
      856,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xea, 0xc4, 0x52, 0x69, 0x22, 0xbb, 0x88, 0x41, 0x4a, 0x1a, 0x59, 0x3a, 0x3f, 0x63, 0x9b, 0x2b, 0xa0, 0xc5,
            0xcc, 0xab, 0xe9, 0x94, 0x11, 0x38, 0xfb, 0xb6, 0xd3, 0x6c, 0x82, 0x3f, 0x01, 0x94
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
      0x11,
      0xc8,
      0x28,
      0x7e,
      0xb7,
      0xf0,
      0x3c,
      0xd9,
      0xd8,
      0x1c,
      0x92,
      0x58,
      0x30,
      0xeb,
      0x65,
      0xa4
    ] => Some((
      857,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa9, 0x03, 0xc5, 0x92, 0xc5, 0xf3, 0x37, 0x5b, 0xd5, 0x33, 0x51, 0x26, 0x8f, 0x0e, 0x21, 0x2c, 0x63, 0xb2,
            0x6d, 0xb6, 0x27, 0x0a, 0xb7, 0x80, 0x25, 0xc8, 0x58, 0x91, 0x21, 0xec, 0x25, 0xf9
          ]
        },
        argument_count: 1,
        result_kind: 8,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xc3,
      0x2e,
      0x97,
      0xff,
      0x54,
      0x62,
      0x92,
      0x9b,
      0x5f,
      0x2d,
      0x9a,
      0x92,
      0xdb,
      0x3c,
      0x2b,
      0x66
    ] => Some((
      858,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbf, 0x65, 0xa6, 0x49, 0xaa, 0xbf, 0x93, 0x99, 0x7f, 0xe2, 0xed, 0x71, 0xf0, 0x7b, 0x70, 0x87, 0x5a, 0xb5,
            0x45, 0x8e, 0x00, 0x68, 0x55, 0x28, 0xad, 0x82, 0x7c, 0xcd, 0xbb, 0x2b, 0xa1, 0x99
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
      0x30,
      0x86,
      0xd3,
      0x01,
      0x1b,
      0xd9,
      0x58,
      0x8f,
      0x4a,
      0xbf,
      0xd9,
      0x3c,
      0xd6,
      0xcc,
      0x43,
      0x59
    ] => Some((
      859,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x45, 0xaa, 0x67, 0x10, 0x07, 0xd1, 0xa2, 0x7e, 0xda, 0xa0, 0x82, 0x7b, 0xb0, 0x9a, 0xd6, 0x15, 0x41, 0xee,
            0x17, 0x85, 0x10, 0xa4, 0x7c, 0xa6, 0xe7, 0x0c, 0xd7, 0xcf, 0x37, 0x16, 0x11, 0x80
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
      0x18,
      0x0d,
      0x00,
      0x3a,
      0xae,
      0x82,
      0xfb,
      0xae,
      0xc0,
      0xb9,
      0x0e,
      0x41,
      0x10,
      0x38,
      0xee,
      0xb8
    ] => Some((
      860,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6d, 0x3e, 0xe1, 0x29, 0x4e, 0x2e, 0x16, 0x42, 0x0f, 0x4b, 0x06, 0xc8, 0x48, 0xd6, 0x72, 0xcb, 0xae, 0xca,
            0x1c, 0x5d, 0x7a, 0x49, 0x12, 0x42, 0xd6, 0xd3, 0x15, 0xfa, 0xf9, 0x3f, 0x82, 0x2b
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
      0xb0,
      0x42,
      0x68,
      0x42,
      0xf0,
      0xbd,
      0x2a,
      0x70,
      0x56,
      0xd4,
      0x19,
      0x60,
      0xea,
      0xb8,
      0x90
    ] => Some((
      861,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x33, 0x4b, 0xc9, 0x52, 0x18, 0xaa, 0x47, 0x11, 0xdd, 0x1f, 0x9a, 0x21, 0x59, 0x42, 0xc7, 0x3b, 0x1e, 0xcf,
            0xd4, 0xe7, 0xaf, 0x0a, 0x01, 0x92, 0x67, 0x1b, 0xbc, 0xda, 0xa2, 0xbd, 0xc6, 0xf3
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
      0x57,
      0x19,
      0xbf,
      0x51,
      0xd8,
      0xc9,
      0x0c,
      0xfa,
      0xfc,
      0x84,
      0x3e,
      0x9c,
      0xcc,
      0xd0,
      0xf3,
      0x98
    ] => Some((
      862,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x46, 0x79, 0xe4, 0x47, 0x28, 0x18, 0x62, 0x19, 0xc2, 0x03, 0xb0, 0x6a, 0x31, 0xd0, 0xb1, 0xae, 0xda, 0xcd,
            0xb2, 0xb3, 0x7c, 0xe6, 0x28, 0x17, 0x64, 0x89, 0xdb, 0xe6, 0xb8, 0xe9, 0xa5, 0xa7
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
      0x98,
      0xfb,
      0x2a,
      0x0b,
      0x8e,
      0x85,
      0x7f,
      0xc5,
      0x79,
      0x55,
      0x63,
      0x03,
      0xf7,
      0xed,
      0xeb,
      0xf6
    ] => Some((
      863,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x49, 0x4c, 0x9a, 0x41, 0x83, 0x8e, 0x5e, 0x1c, 0x2b, 0xb3, 0x6f, 0x01, 0x35, 0xe0, 0x55, 0x10, 0x09, 0x2c,
            0xbe, 0xea, 0x96, 0x1a, 0x1b, 0x12, 0xf3, 0xe6, 0xb3, 0x17, 0x22, 0xa0, 0xf8, 0x88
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
    832 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::animation::AnimationController::create_animation_control_92f3ed80ee(
        receiver as *mut crate::native::client::graphics::animation::AnimationController,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::havok::animation::animation::hkaAnimationBinding,
        (check_bool(args, 1)?) as u8,
        (check(args, 2, 4, 16)?) as i16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    833 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::animation::AnimationController::ease_out_fd6996889b(
        receiver as *mut crate::native::client::graphics::animation::AnimationController,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    834 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::animation::AnimationController::set_pap_resource_handle_304a786466(
        receiver as *mut crate::native::client::graphics::animation::AnimationController,
        context,
        (check(args, 0, 11, 8)?)
          as *mut crate::native::client::system::resource::handle::PartialAnimationPackResourceHandle
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    835 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::animation::AnimationController::set_play_params_338fbc27c0(
        receiver as *mut crate::native::client::graphics::animation::AnimationController,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::animation::PlayAnimationParams
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    836 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::animation::AnimationControllerHandle::add_controller_014190cdca(
        receiver as *mut crate::native::client::graphics::animation::AnimationControllerHandle,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::animation::AnimationController
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    837 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::animation::AnimationControllerHandle::ease_out_40ae044558(
        receiver as *mut crate::native::client::graphics::animation::AnimationControllerHandle,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    838 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::animation::AnimationControllerHandle::get_longest_animation_duration_ca968a5786(
        receiver as *mut crate::native::client::graphics::animation::AnimationControllerHandle,
        context
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    839 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::animation::AnimationControllerHandle::pause_9c00e6a061(
        receiver as *mut crate::native::client::graphics::animation::AnimationControllerHandle,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    840 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::animation::AnimationControllerHandle::remove_controller_34869dce95(
        receiver as *mut crate::native::client::graphics::animation::AnimationControllerHandle,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::animation::AnimationController
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    841 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::animation::AnimationControllerHandle::set_end_time_ab57622990(
        receiver as *mut crate::native::client::graphics::animation::AnimationControllerHandle,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    842 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::animation::AnimationControllerHandle::set_initial_parameters_c2132ad2bc(
        receiver as *mut crate::native::client::graphics::animation::AnimationControllerHandle,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::animation::PlayAnimationParams
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    843 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::animation::AnimationControllerHandle::set_local_time_7577c49833(
        receiver as *mut crate::native::client::graphics::animation::AnimationControllerHandle,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    844 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::animation::AnimationControllerHandle::set_overflow_count_feab01f25c(
        receiver as *mut crate::native::client::graphics::animation::AnimationControllerHandle,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    845 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::animation::AnimationControllerHandle::set_playback_speed_deecf6a985(
        receiver as *mut crate::native::client::graphics::animation::AnimationControllerHandle,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    846 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::animation::AnimationControllerHandle::set_start_time_2d1ef0e423(
        receiver as *mut crate::native::client::graphics::animation::AnimationControllerHandle,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    847 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::animation::AnimationControllerHandle::set_weight_8f49cda818(
        receiver as *mut crate::native::client::graphics::animation::AnimationControllerHandle,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    848 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::animation::AnimationControllerHandle::toggle_pause_3a794e842b(
        receiver as *mut crate::native::client::graphics::animation::AnimationControllerHandle,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    849 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::animation::AnimationControllerHandle::unpause_640d24cc5c(
        receiver as *mut crate::native::client::graphics::animation::AnimationControllerHandle,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    850 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::animation::IAnimationControllerListener::controller_created_73845cd54b(
        receiver as *mut crate::native::client::graphics::animation::IAnimationControllerListener,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::animation::AnimationController
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    851 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::animation::IAnimationControllerListener::controller_ease_in_finished_6982e24907(
        receiver as *mut crate::native::client::graphics::animation::IAnimationControllerListener,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::animation::AnimationController
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    852 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::animation::IAnimationControllerListener::controller_ease_out_finished_9ec7f5a555(
        receiver as *mut crate::native::client::graphics::animation::IAnimationControllerListener,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::animation::AnimationController
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    853 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::animation::IAnimationControllerListener::controller_loop_overflow_0048a3a452(
        receiver as *mut crate::native::client::graphics::animation::IAnimationControllerListener,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::animation::AnimationController,
        f32::from_bits((check(args, 1, 9, 32)?) as u32),
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    854 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::animation::IAnimationControllerListener::controller_loop_underflow_40a1a86a67(
        receiver as *mut crate::native::client::graphics::animation::IAnimationControllerListener,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::animation::AnimationController,
        f32::from_bits((check(args, 1, 9, 32)?) as u32),
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    855 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::animation::IAnimationControllerListener::controller_stop_deac10690d(
        receiver as *mut crate::native::client::graphics::animation::IAnimationControllerListener,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::animation::AnimationController,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::graphics::animation::StopControllerParams
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    856 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::culling::CullingManager::add_occluder_36b0786e5f(
        receiver as *mut crate::native::client::graphics::culling::CullingManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::scene::DrawObject
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    857 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::culling::CullingManager::execute_render_callback_job_11c8287eb7(
        receiver as *mut crate::native::client::graphics::culling::CullingManager,
        context,
        (check(args, 0, 11, 8)?)
          as *mut crate::native::client::graphics::culling::culling_manager_members::RenderCallbackJobItem
      )
      .map(|result| value(8, result as u64))
      .map_err(status)
    }
    858 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::graphics::culling::CullingManager::instance_c32e97ff54(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    859 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::culling::CullingManager::remove_occluder_3086d3011b(
        receiver as *mut crate::native::client::graphics::culling::CullingManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::scene::DrawObject
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    860 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::environment::EnvColorFilterParameters::build_matrix_180d003aae(
        receiver as *mut crate::native::client::graphics::environment::EnvColorFilterParameters,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::math::Matrix4x4
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    861 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::graphics::environment::EnvManager::instance_b6b0426842(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    862 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::IAllocator::allocate_5719bf51d8(
        receiver as *mut crate::native::client::graphics::IAllocator,
        context,
        (check(args, 0, 11, 8)?) as isize,
        (check(args, 1, 11, 8)?) as isize
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    863 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::IAllocator::cleanup_98fb2a0b8e(
        receiver as *mut crate::native::client::graphics::IAllocator,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
