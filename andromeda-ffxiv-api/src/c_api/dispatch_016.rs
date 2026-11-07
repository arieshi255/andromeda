use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x9b,
      0xdc,
      0x4d,
      0x84,
      0x6b,
      0xa1,
      0x37,
      0x23,
      0x99,
      0x61,
      0x30,
      0x47,
      0xfe,
      0x9d,
      0xe8,
      0x79
    ] => Some((
      512,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5a, 0x49, 0x62, 0x82, 0x29, 0x6f, 0x55, 0x2d, 0xe8, 0x27, 0x8b, 0xd6, 0x3b, 0xa2, 0xc2, 0x4f, 0x48, 0x39,
            0x9a, 0x5d, 0x5e, 0xc2, 0x93, 0x5e, 0x83, 0x08, 0x66, 0x60, 0x13, 0xfd, 0x91, 0x86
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
      0x55,
      0xe5,
      0xe9,
      0x95,
      0xf1,
      0xf7,
      0x32,
      0x02,
      0x26,
      0x71,
      0x45,
      0xd8,
      0x21,
      0x0e,
      0x97,
      0xa2
    ] => Some((
      513,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x02, 0x0d, 0x0e, 0x4b, 0x96, 0x19, 0x91, 0xee, 0xbb, 0xaa, 0xbf, 0x4f, 0x2d, 0x54, 0x8f, 0xd7, 0xe8, 0xea,
            0x0b, 0x19, 0x2b, 0x5a, 0xe1, 0xe2, 0xd2, 0xad, 0x51, 0x3e, 0x0e, 0xe8, 0x54, 0xac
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
      0x19,
      0x41,
      0x1b,
      0xec,
      0x08,
      0x73,
      0x11,
      0x34,
      0xeb,
      0xc1,
      0xc6,
      0x6e,
      0x7e,
      0x60,
      0xc5,
      0xc7
    ] => Some((
      514,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0a, 0x4d, 0xbc, 0x62, 0xbf, 0xa6, 0x94, 0xf1, 0xe8, 0xdb, 0x03, 0x76, 0xc7, 0x7a, 0x1e, 0xd1, 0xc5, 0x79,
            0xd5, 0x23, 0x1d, 0xf2, 0xbb, 0xac, 0x84, 0x81, 0x0a, 0xa2, 0x82, 0x07, 0xf7, 0x9c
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
      0xe4,
      0x58,
      0xd9,
      0x74,
      0xd1,
      0x98,
      0x70,
      0x80,
      0x3b,
      0x16,
      0x36,
      0xf5,
      0xc0,
      0xca,
      0x95,
      0x1e
    ] => Some((
      515,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x69, 0xc5, 0x7b, 0x05, 0xa3, 0x67, 0xc7, 0xaa, 0x4b, 0xcb, 0xea, 0x7b, 0x7b, 0x73, 0x0b, 0xc5, 0x8a, 0xd7,
            0x03, 0x55, 0xdd, 0x4e, 0x09, 0x83, 0x97, 0xc6, 0xce, 0xed, 0x41, 0x6b, 0x87, 0x08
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
      0xf5,
      0x03,
      0x47,
      0x35,
      0x4a,
      0xa9,
      0xb9,
      0xfd,
      0x33,
      0x4d,
      0x52,
      0x98,
      0x10,
      0x94,
      0x37,
      0xe1
    ] => Some((
      516,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe8, 0x58, 0x8b, 0xf9, 0xbb, 0xa7, 0x81, 0x70, 0x3f, 0x4f, 0x5e, 0xe7, 0xc0, 0x48, 0x1e, 0x6a, 0x0d, 0xc7,
            0x5b, 0xa6, 0x33, 0x46, 0x8c, 0x2b, 0xbb, 0x6d, 0x63, 0x01, 0x08, 0x54, 0x54, 0x0d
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
      0x6d,
      0x30,
      0xc2,
      0x1e,
      0xbd,
      0x14,
      0xea,
      0x09,
      0x8f,
      0x19,
      0xbb,
      0xb9,
      0x6b,
      0xad,
      0x16,
      0xc2
    ] => Some((
      517,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xae, 0x87, 0x23, 0x00, 0x6e, 0x9d, 0xa2, 0x72, 0x90, 0x90, 0x55, 0x28, 0xbc, 0xe7, 0xae, 0xb6, 0xef, 0xf9,
            0x96, 0x4e, 0xba, 0x23, 0xbd, 0xb3, 0x2e, 0x6b, 0xa7, 0xd8, 0x8d, 0x11, 0x1c, 0xfc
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
      0x51,
      0xb6,
      0x85,
      0x7f,
      0x16,
      0x17,
      0x15,
      0x91,
      0x45,
      0xa4,
      0x0a,
      0xa4,
      0x66,
      0xdd,
      0xba,
      0xc9
    ] => Some((
      518,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd2, 0xa8, 0x0d, 0x1d, 0xaf, 0xf8, 0xbc, 0xa8, 0xc8, 0xdb, 0x3f, 0xe2, 0x2a, 0x1a, 0x01, 0x8b, 0x96, 0x86,
            0xee, 0x5f, 0x4c, 0xe1, 0x6d, 0x65, 0x79, 0x99, 0x3b, 0x12, 0x79, 0x5a, 0xaa, 0xa8
          ]
        },
        argument_count: 3,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xde,
      0xb0,
      0x55,
      0xd2,
      0x57,
      0xc7,
      0xd9,
      0xfc,
      0xc9,
      0xba,
      0x45,
      0x31,
      0x68,
      0x1d,
      0x40,
      0xfb
    ] => Some((
      519,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0d, 0xac, 0x05, 0xf6, 0xbe, 0x6b, 0x95, 0x90, 0xad, 0x8d, 0xa4, 0xaf, 0x12, 0xf7, 0x05, 0xfd, 0xab, 0x24,
            0x6d, 0xc5, 0x33, 0xf3, 0x49, 0x48, 0x0d, 0x5c, 0x4d, 0xed, 0xd6, 0xe3, 0xa4, 0x37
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
      0xd3,
      0x86,
      0x2d,
      0x05,
      0x3d,
      0xa0,
      0x4f,
      0xf3,
      0xe0,
      0x6a,
      0xc7,
      0x6e,
      0xd2,
      0xf1,
      0x54,
      0x68
    ] => Some((
      520,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x19, 0x17, 0x66, 0xab, 0xdf, 0xf6, 0xf4, 0x0f, 0xd8, 0x8d, 0x5c, 0xe7, 0xd5, 0x1c, 0x9c, 0x50, 0x8d, 0xc8,
            0x2c, 0xf4, 0xfd, 0x73, 0x95, 0x1b, 0x40, 0xf5, 0xd3, 0xf7, 0x35, 0xd5, 0xef, 0xfd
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
      0x38,
      0xa1,
      0xda,
      0x95,
      0x82,
      0xc6,
      0xfc,
      0x81,
      0xa4,
      0xe1,
      0xc3,
      0x3d,
      0x5d,
      0xf1,
      0x55,
      0x01
    ] => Some((
      521,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2f, 0xdb, 0x4c, 0xc3, 0xef, 0x33, 0x4a, 0x9f, 0x14, 0xfc, 0x83, 0x3a, 0x99, 0x95, 0x4b, 0x26, 0x4b, 0x9f,
            0x14, 0x99, 0xb2, 0xd6, 0xd0, 0x92, 0xf3, 0x1f, 0x4d, 0x8c, 0x84, 0xe5, 0x37, 0x5c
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
      0x55,
      0x50,
      0x58,
      0xc7,
      0x25,
      0x22,
      0x64,
      0x9c,
      0x30,
      0xd0,
      0x84,
      0x4b,
      0xc2,
      0xfd,
      0xe2,
      0x93
    ] => Some((
      522,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x49, 0xd6, 0x54, 0x77, 0xc7, 0x3f, 0x55, 0x0a, 0x4b, 0x16, 0x96, 0xb7, 0x5e, 0x8b, 0x30, 0xb2, 0x27, 0x73,
            0x62, 0x82, 0x73, 0x26, 0xd2, 0xe6, 0xdb, 0xdf, 0x7b, 0x38, 0xb3, 0xbd, 0x47, 0x3f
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
      0x34,
      0xa6,
      0x8a,
      0xdc,
      0xc5,
      0x77,
      0x48,
      0x62,
      0xff,
      0xf5,
      0x5d,
      0x96,
      0xf3,
      0x9f,
      0x92,
      0x86
    ] => Some((
      523,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7e, 0x48, 0x03, 0xc3, 0xa2, 0x35, 0x5d, 0xe0, 0x5c, 0xaa, 0x5b, 0xc0, 0x56, 0x28, 0x00, 0x99, 0x50, 0x10,
            0x68, 0xa0, 0x71, 0xf3, 0x12, 0x20, 0x44, 0xc8, 0x1f, 0x6c, 0xdc, 0x7e, 0xba, 0xb6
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
      0x3c,
      0x02,
      0x35,
      0xa0,
      0x01,
      0xef,
      0xc0,
      0xee,
      0xa5,
      0xd0,
      0x19,
      0xa3,
      0xa4,
      0x90,
      0xab,
      0x7e
    ] => Some((
      524,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb8, 0x64, 0xc5, 0x81, 0x33, 0x8f, 0xbe, 0x91, 0x2b, 0x69, 0x0f, 0x9c, 0x2c, 0x0d, 0xe4, 0x6c, 0x15, 0xd1,
            0x32, 0x39, 0x18, 0xcf, 0x6d, 0x0e, 0xfe, 0x07, 0x2a, 0xfd, 0x36, 0x1d, 0x6f, 0x44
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
      0x0a,
      0x4b,
      0x39,
      0xcf,
      0xa3,
      0xd8,
      0xf5,
      0xa1,
      0xe7,
      0x63,
      0xd4,
      0x6a,
      0xe0,
      0xb3,
      0xba,
      0xfe
    ] => Some((
      525,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4a, 0x7f, 0xf7, 0x84, 0xdc, 0x31, 0x08, 0x87, 0xd9, 0x27, 0x0f, 0xfe, 0x01, 0x3d, 0xb1, 0x97, 0xe1, 0xb7,
            0x96, 0x4f, 0x4e, 0xc7, 0xe3, 0x00, 0x42, 0xcc, 0xb2, 0xf7, 0x9f, 0xdd, 0xa4, 0x44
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
      0x8e,
      0x3a,
      0x9b,
      0xd0,
      0xea,
      0x5a,
      0xd7,
      0xf3,
      0xfc,
      0x3e,
      0x2a,
      0xd4,
      0x87,
      0x56,
      0x99
    ] => Some((
      526,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xff, 0xd2, 0x86, 0xc1, 0xf6, 0x33, 0xa5, 0x7a, 0x2f, 0x72, 0xba, 0xf8, 0x32, 0xb6, 0xff, 0x57, 0x92, 0xcd,
            0x3b, 0x22, 0xfc, 0x91, 0x46, 0x3d, 0xc4, 0x2d, 0xe6, 0x57, 0x62, 0xd5, 0x26, 0x80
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
      0x2b,
      0xd4,
      0x4b,
      0xe8,
      0x99,
      0xaf,
      0xef,
      0xed,
      0xac,
      0x29,
      0x66,
      0x46,
      0xa3,
      0x36,
      0x32
    ] => Some((
      527,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4e, 0x46, 0x5a, 0x8d, 0xd8, 0xfc, 0xbe, 0x87, 0x95, 0x5d, 0xce, 0xff, 0x3c, 0x7f, 0x9e, 0x9a, 0x46, 0x1e,
            0x60, 0x4a, 0xb4, 0x86, 0x72, 0xb3, 0xf5, 0xa7, 0x45, 0x9a, 0x3d, 0xda, 0x60, 0x04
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
      0x2f,
      0xf3,
      0xc1,
      0xe7,
      0xab,
      0x43,
      0x2b,
      0x7f,
      0x8d,
      0x2b,
      0xca,
      0x4a,
      0xca,
      0x58,
      0xb1,
      0x54
    ] => Some((
      528,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xce, 0xe4, 0x2a, 0x2c, 0x13, 0xb0, 0x77, 0x05, 0x7a, 0x41, 0x62, 0xfd, 0xd4, 0xfd, 0x53, 0xda, 0x63, 0x24,
            0xcb, 0x91, 0x91, 0xec, 0x16, 0x87, 0x98, 0x8f, 0x46, 0xf0, 0x41, 0x27, 0xbd, 0x61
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
      0x7b,
      0xc1,
      0xe4,
      0xd7,
      0x81,
      0xe6,
      0x66,
      0x04,
      0x0b,
      0x4a,
      0x16,
      0x98,
      0x6f,
      0x11,
      0x48,
      0xbb
    ] => Some((
      529,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x90, 0x39, 0xec, 0x46, 0xed, 0x98, 0x76, 0x1e, 0xd9, 0x49, 0xec, 0x0f, 0x7a, 0xae, 0xbf, 0x43, 0x53, 0x55,
            0x96, 0xd4, 0xd8, 0xb0, 0xc0, 0xb5, 0x29, 0x97, 0x96, 0xd9, 0xed, 0xf4, 0xd9, 0x8a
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
      0x05,
      0xd9,
      0x02,
      0x5f,
      0x79,
      0x68,
      0x13,
      0x1a,
      0x7a,
      0x0c,
      0x33,
      0x23,
      0xd3,
      0x6e,
      0xde,
      0x66
    ] => Some((
      530,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x32, 0x59, 0x20, 0x3b, 0x9e, 0xaf, 0x03, 0x0a, 0xa9, 0x3a, 0x93, 0x5a, 0x68, 0x0b, 0xa2, 0x78, 0xdc, 0x16,
            0x07, 0xef, 0xf3, 0x30, 0x22, 0xb0, 0xea, 0x1f, 0xfd, 0x75, 0xdf, 0xb0, 0x69, 0x26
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
      0x75,
      0x82,
      0xe3,
      0x42,
      0xe2,
      0x5d,
      0x0c,
      0x96,
      0xd5,
      0xa0,
      0x35,
      0x80,
      0x00,
      0xc4,
      0x39,
      0x72
    ] => Some((
      531,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x54, 0xc7, 0xd5, 0xfc, 0x96, 0x6e, 0xd2, 0x1c, 0x23, 0xe8, 0x17, 0xae, 0xde, 0xad, 0xef, 0x3e, 0x0b, 0x4e,
            0x66, 0x8a, 0xd3, 0xd0, 0xf2, 0xcd, 0x67, 0xbf, 0x82, 0x35, 0x7f, 0xb4, 0x85, 0x48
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
      0x54,
      0x7d,
      0xa8,
      0x64,
      0xb5,
      0x78,
      0x1a,
      0x23,
      0x12,
      0xe5,
      0xd9,
      0x71,
      0xc7,
      0x2d,
      0x4a,
      0x05
    ] => Some((
      532,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x21, 0xd2, 0xbd, 0x0d, 0x55, 0x86, 0x51, 0xb9, 0x7d, 0xeb, 0x25, 0x03, 0xda, 0xa0, 0xaa, 0xf0, 0x3e, 0x70,
            0xcc, 0xf9, 0x27, 0x3c, 0xbc, 0x52, 0x94, 0x95, 0x2f, 0x7b, 0x46, 0x4b, 0x15, 0x14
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
      0x28,
      0x64,
      0x7b,
      0x72,
      0x15,
      0x29,
      0x82,
      0xb7,
      0xb1,
      0x46,
      0x5b,
      0xa9,
      0x77,
      0x15,
      0x4f,
      0xea
    ] => Some((
      533,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7d, 0x90, 0x23, 0x79, 0x21, 0x08, 0x1e, 0x68, 0xb6, 0xa1, 0x70, 0xbc, 0x8a, 0x3f, 0x8a, 0x0e, 0xab, 0xc9,
            0x90, 0xaa, 0x3c, 0x6b, 0xc3, 0x5b, 0xd1, 0xe6, 0x0a, 0x66, 0x3c, 0x44, 0x34, 0x11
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
      0x8d,
      0xd5,
      0xed,
      0xb9,
      0xbb,
      0xb7,
      0xa8,
      0x4d,
      0x02,
      0xcf,
      0x3a,
      0xcb,
      0xbb,
      0x4e,
      0xbe,
      0x2f
    ] => Some((
      534,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9e, 0x33, 0x3c, 0xfa, 0x67, 0x42, 0x05, 0x3e, 0x91, 0xf9, 0x16, 0x00, 0xad, 0xc7, 0x61, 0x29, 0xfe, 0xca,
            0xbe, 0x1b, 0xe7, 0xa1, 0xc9, 0x35, 0x4d, 0xf1, 0x31, 0x3e, 0xfa, 0xda, 0x63, 0x22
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
      0x22,
      0x71,
      0x29,
      0xb6,
      0x52,
      0xc7,
      0x28,
      0xd8,
      0x74,
      0xb1,
      0x6a,
      0xf6,
      0x3b,
      0x36,
      0x5d,
      0xc4
    ] => Some((
      535,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x25, 0x43, 0x45, 0xba, 0xa9, 0xe4, 0xef, 0x4d, 0xca, 0x19, 0xaa, 0x66, 0x3d, 0x2f, 0x3b, 0xc0, 0xcd, 0x99,
            0x0a, 0xf0, 0x2d, 0x7b, 0xc9, 0x61, 0xd4, 0xc7, 0xb1, 0xc5, 0x8f, 0x07, 0x86, 0xc7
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
      0xcb,
      0x70,
      0xfe,
      0x12,
      0x16,
      0x62,
      0x7f,
      0x4c,
      0x35,
      0x51,
      0x68,
      0xd1,
      0x4f,
      0x80,
      0x9a,
      0x21
    ] => Some((
      536,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb4, 0x97, 0x74, 0x64, 0x63, 0x06, 0xe1, 0x81, 0x7b, 0x88, 0x8b, 0x79, 0x0b, 0xc9, 0x87, 0x7e, 0xba, 0x0e,
            0x77, 0xac, 0x2d, 0xb1, 0x3a, 0xe3, 0xda, 0x63, 0x43, 0x9d, 0x38, 0xa2, 0x34, 0x3d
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
      0xb0,
      0xf7,
      0xc7,
      0x39,
      0xe7,
      0x9a,
      0x18,
      0xac,
      0x73,
      0xb2,
      0x83,
      0xac,
      0x49,
      0xa2,
      0x59
    ] => Some((
      537,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xda, 0x7f, 0x49, 0x39, 0xeb, 0x81, 0x6e, 0x88, 0x14, 0x8c, 0x15, 0xdd, 0x1b, 0x6a, 0x4b, 0x37, 0x7f, 0xaa,
            0x21, 0xab, 0x4b, 0x1e, 0x4a, 0x07, 0xf8, 0x77, 0x62, 0xc4, 0xcd, 0xd3, 0x56, 0xc7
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
      0x9a,
      0x79,
      0xf5,
      0xb5,
      0x4c,
      0x1b,
      0xed,
      0xe4,
      0xb4,
      0x19,
      0x79,
      0x98,
      0x73,
      0xa0,
      0x34,
      0x65
    ] => Some((
      538,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6d, 0xcf, 0x22, 0x88, 0xbb, 0x7c, 0x6f, 0x93, 0xc3, 0xf1, 0x3a, 0x75, 0x66, 0x2a, 0xa1, 0xd1, 0xdf, 0x3d,
            0x10, 0xe9, 0x5e, 0x2a, 0x29, 0x0c, 0xb9, 0x27, 0xe2, 0xa2, 0x3d, 0x2b, 0xa8, 0x6e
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
      0xca,
      0x55,
      0x67,
      0xd3,
      0x5e,
      0x40,
      0x84,
      0x98,
      0x53,
      0x46,
      0xa8,
      0x05,
      0xaf,
      0x54,
      0x03,
      0x2b
    ] => Some((
      539,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2c, 0xfa, 0x57, 0xbf, 0x4a, 0xd8, 0xee, 0x12, 0x0f, 0x14, 0xf0, 0x3b, 0x4c, 0x3a, 0xa7, 0x50, 0x7f, 0x7a,
            0x0f, 0x33, 0x09, 0x8b, 0x6d, 0xfe, 0x69, 0x74, 0x03, 0xee, 0x25, 0x3f, 0xf1, 0xd4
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
      0x69,
      0x6b,
      0x58,
      0x97,
      0x0f,
      0x5a,
      0xcd,
      0x43,
      0x0a,
      0x79,
      0x05,
      0x9c,
      0xac,
      0x8b,
      0xc8,
      0x7e
    ] => Some((
      540,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8f, 0x16, 0x2a, 0xe7, 0x89, 0x77, 0x57, 0xe7, 0x30, 0x06, 0xe0, 0x3b, 0xe0, 0x41, 0x37, 0x0e, 0x49, 0x41,
            0x96, 0x6a, 0x4c, 0xa5, 0x9c, 0x98, 0xac, 0x8f, 0x39, 0xf2, 0xfb, 0xc9, 0xbf, 0x24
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
      0xca,
      0x40,
      0x86,
      0x98,
      0x75,
      0x1b,
      0xce,
      0xd8,
      0x85,
      0xcf,
      0xe6,
      0x48,
      0xa0,
      0x20,
      0x2a,
      0x32
    ] => Some((
      541,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2f, 0xc0, 0x06, 0x74, 0xdb, 0x47, 0x42, 0x8f, 0x79, 0xe2, 0x8f, 0x0c, 0x8d, 0xed, 0x10, 0x7e, 0x7e, 0x0c,
            0xc6, 0x0e, 0x44, 0xa8, 0x8e, 0x34, 0xc8, 0xe7, 0xb4, 0x70, 0x61, 0xca, 0x5a, 0x82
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
      0x94,
      0x07,
      0x10,
      0x7a,
      0xba,
      0x27,
      0x43,
      0x01,
      0x5f,
      0x38,
      0x43,
      0xe7,
      0x6d,
      0x32,
      0x2f,
      0xde
    ] => Some((
      542,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x59, 0x0b, 0xd1, 0x65, 0x16, 0x22, 0x2b, 0x07, 0x5d, 0xf4, 0x83, 0xbf, 0xce, 0x00, 0x4c, 0xb7, 0x39, 0xa7,
            0x36, 0xdb, 0x50, 0xaf, 0x84, 0xc8, 0xa2, 0x85, 0xf6, 0x74, 0x06, 0xae, 0x6d, 0x9a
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
      0xad,
      0x43,
      0x55,
      0x02,
      0x9b,
      0x71,
      0x2c,
      0x03,
      0x3d,
      0x5b,
      0xa6,
      0x27,
      0x9d,
      0xa4,
      0xf4,
      0x6f
    ] => Some((
      543,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x99, 0xee, 0xf5, 0x32, 0x9a, 0xfe, 0x54, 0xa3, 0xa1, 0xf2, 0x12, 0x54, 0x8d, 0x43, 0x53, 0x6d, 0x9a, 0xbb,
            0x02, 0xd7, 0xa4, 0x07, 0x38, 0x8b, 0xb5, 0xe7, 0x8e, 0x99, 0x0b, 0x68, 0xa3, 0x33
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
    512 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::OrchestrionSampleState::instance_9bdc4d846b(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    513 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::QuestCustomTodoManager::get_progress_55e5e995f1(
        receiver as *mut crate::native::client::game::QuestCustomTodoManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::QuestCustomTodoProgress,
        (check(args, 1, 3, 16)?) as u16,
        (check(args, 2, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    514 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::QuestCustomTodoManager::instance_19411bec08(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    515 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::QuestCustomTodoManager::is_complete_e458d974d1(
        receiver as *mut crate::native::client::game::QuestCustomTodoManager,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    516 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::QuestEffectBase::dtor_f50347354a(
        receiver as *mut crate::native::client::game::QuestEffectBase,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    517 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::QuestEffectBase::get_log_message_id_6d30c21ebd(
        receiver as *mut crate::native::client::game::QuestEffectBase,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    518 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::QuestEffectBase::get_result_51b6857f16(
        receiver as *mut crate::native::client::game::QuestEffectBase,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 3, 16)?) as u16
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    519 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::QuestEffectBase::suppress_log_message_deb055d257(
        receiver as *mut crate::native::client::game::QuestEffectBase,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    520 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::QuestEffectManager::instance_d3862d053d(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    521 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::QuestManager::get_beast_tribe_allowance_38a1da9582(
        receiver as *mut crate::native::client::game::QuestManager,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    522 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::QuestManager::get_next_leve_allowances_timestamp_555058c725(context)
        .map(|result| value(6, result as u64))
        .map_err(status)
    }
    523 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::QuestManager::get_quest_sequence_34a68adcc5(context, (check(args, 0, 3, 16)?) as u16)
        .map(|result| value(1, result as u64))
        .map_err(status)
    }
    524 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::QuestManager::instance_3c0235a001(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    525 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::QuestManager::is_gathering_item_gathered_0a4b39cfa3(
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    526 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::QuestManager::is_levequest_complete_bb8e3a9bd0(
        receiver as *mut crate::native::client::game::QuestManager,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    527 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::QuestManager::is_quest_accepted_2c2bd44be8(
        receiver as *mut crate::native::client::game::QuestManager,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    528 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::QuestManager::is_quest_complete_2ff3c1e7ab(context, (check(args, 0, 3, 16)?) as u16)
        .map(|result| result as u64)
        .map_err(status)
        .and_then(bool_result)
    }
    529 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::QuestManager::is_quest_repeat_flag_set_7bc1e4d781(
        receiver as *mut crate::native::client::game::QuestManager,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    530 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::QuestManager::is_recipe_complete_05d9025f79(context, (check(args, 0, 5, 32)?) as u32)
        .map(|result| result as u64)
        .map_err(status)
        .and_then(bool_result)
    }
    531 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::RaceChocoboManager::get_attributes_current_7582e342e2(
        receiver as *mut crate::native::client::game::RaceChocoboManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::RaceChocoboAttributeValues
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    532 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::RaceChocoboManager::get_attributes_maximum_547da864b5(
        receiver as *mut crate::native::client::game::RaceChocoboManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::RaceChocoboAttributeValues
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    533 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::RaceChocoboManager::get_attributes_stars_28647b7215(
        receiver as *mut crate::native::client::game::RaceChocoboManager,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::RaceChocoboAttributeValues
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    534 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::RaceChocoboManager::get_pedigree_level_8dd5edb9bb(
        receiver as *mut crate::native::client::game::RaceChocoboManager,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    535 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::RaceChocoboManager::get_rating_227129b652(
        receiver as *mut crate::native::client::game::RaceChocoboManager,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    536 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::RaceChocoboManager::instance_cb70fe1216(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    537 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::RepairManager::instance_e1b0f7c739(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    538 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::RepairManager::repair_all_items_9a79f5b54c(
        receiver as *mut crate::native::client::game::RepairManager,
        context,
        (check_bool(args, 0)?) as u8,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    539 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::RepairManager::repair_equipped_ca5567d35e(
        receiver as *mut crate::native::client::game::RepairManager,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check_bool(args, 1)?) as u8,
        (check(args, 2, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    540 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::RetainerManager::get_active_retainer_696b58970f(
        receiver as *mut crate::native::client::game::RetainerManager,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    541 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::RetainerManager::get_retainer_by_sorted_index_ca40869875(
        receiver as *mut crate::native::client::game::RetainerManager,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    542 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::RetainerManager::get_retainer_count_9407107aba(
        receiver as *mut crate::native::client::game::RetainerManager,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    543 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::RetainerManager::instance_ad4355029b(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
