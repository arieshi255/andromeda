use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x96,
      0x7c,
      0xfa,
      0xf4,
      0xf4,
      0x11,
      0x1f,
      0xb9,
      0x59,
      0x43,
      0xaa,
      0x98,
      0x21,
      0xf8,
      0x73,
      0x8a
    ] => Some((
      672,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc3, 0x82, 0xb4, 0xa5, 0x43, 0xf6, 0xb9, 0x33, 0x02, 0x84, 0xee, 0xda, 0x99, 0xc7, 0x26, 0xb8, 0xf1, 0x1a,
            0x1f, 0x35, 0xe7, 0xd9, 0xc7, 0xa2, 0x2a, 0x52, 0xa5, 0xb4, 0x5b, 0x87, 0xee, 0xa7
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
      0xcb,
      0xed,
      0x42,
      0x80,
      0xe1,
      0x77,
      0xd3,
      0x79,
      0x0b,
      0xc6,
      0x4b,
      0x48,
      0x40,
      0x94,
      0x33,
      0xcc
    ] => Some((
      673,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x58, 0xb2, 0x1b, 0x8a, 0x96, 0x5b, 0xfb, 0xd5, 0xad, 0x5d, 0xe3, 0x7c, 0x4a, 0xed, 0x35, 0x13, 0x88, 0x23,
            0xe3, 0xab, 0xfb, 0xb3, 0xf0, 0xd6, 0xd5, 0x8b, 0x7a, 0x38, 0xaa, 0x39, 0x68, 0xd2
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
      0xc8,
      0x7f,
      0xb6,
      0xa7,
      0x92,
      0x47,
      0x93,
      0x9c,
      0xde,
      0x14,
      0x0e,
      0xe1,
      0xfe,
      0x74,
      0x4b,
      0xac
    ] => Some((
      674,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf5, 0xf3, 0x9d, 0x7d, 0x50, 0xa6, 0xee, 0x83, 0x7a, 0x4d, 0x6e, 0x5e, 0x2f, 0xeb, 0x7b, 0xc0, 0x22, 0x1a,
            0x86, 0x7b, 0xd7, 0xe7, 0x40, 0x89, 0xe1, 0xf2, 0xac, 0x89, 0xb3, 0x81, 0x15, 0x80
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
      0xe5,
      0x89,
      0x42,
      0x38,
      0xef,
      0x1b,
      0x68,
      0x0e,
      0x1f,
      0xb1,
      0x17,
      0xf8,
      0x24,
      0x6e,
      0x7b,
      0xbf
    ] => Some((
      675,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x80, 0xe2, 0x8c, 0xac, 0x12, 0x0b, 0x85, 0xaa, 0x7d, 0x93, 0xa5, 0x8d, 0x81, 0xf8, 0x5f, 0xee, 0xec, 0x82,
            0xf3, 0x8a, 0x3f, 0xc5, 0xa5, 0xc9, 0xb3, 0xf1, 0x57, 0xd4, 0xd7, 0x4f, 0x09, 0xc8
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
      0x85,
      0x3d,
      0x4e,
      0x69,
      0x12,
      0xc9,
      0xf5,
      0xe4,
      0xb1,
      0x3a,
      0xac,
      0x50,
      0x21,
      0x4a,
      0xb7,
      0x41
    ] => Some((
      676,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x05, 0xa5, 0xc9, 0x06, 0x22, 0x87, 0x59, 0xe6, 0xb4, 0x2f, 0x2d, 0xcf, 0x1c, 0x46, 0x69, 0x3c, 0x84, 0x31,
            0xca, 0x83, 0x3e, 0x59, 0xf2, 0x9a, 0xb9, 0xac, 0xe2, 0xdb, 0x6d, 0x57, 0x89, 0x94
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
      0x9d,
      0xe5,
      0x34,
      0xf9,
      0x20,
      0x0f,
      0x33,
      0x2c,
      0xb7,
      0xc1,
      0xfd,
      0xb8,
      0xdd,
      0x7f,
      0xe8,
      0xd1
    ] => Some((
      677,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdd, 0x25, 0xbc, 0xc2, 0xef, 0x06, 0xe0, 0xd7, 0xaa, 0x8a, 0xe4, 0x68, 0x91, 0xcf, 0x42, 0x64, 0x84, 0x14,
            0x29, 0xfa, 0xbe, 0x60, 0x7a, 0x8f, 0x75, 0xc2, 0x7b, 0x3b, 0xaa, 0x73, 0x23, 0xe4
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
      0x3a,
      0x25,
      0xa0,
      0x10,
      0xcd,
      0x34,
      0x62,
      0x90,
      0x1f,
      0xb7,
      0x59,
      0xe0,
      0x22,
      0xd5,
      0x60,
      0x84
    ] => Some((
      678,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1e, 0x9c, 0xeb, 0x80, 0x33, 0x19, 0x49, 0x3c, 0xc5, 0x9c, 0xad, 0x50, 0x22, 0x8c, 0x7a, 0x19, 0xa3, 0xda,
            0xfd, 0xa5, 0x3c, 0x5c, 0xd3, 0x63, 0x9b, 0x0c, 0x76, 0xaa, 0x05, 0x6b, 0x4a, 0xc8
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
      0xd5,
      0x94,
      0x85,
      0x7e,
      0x68,
      0xfc,
      0xfb,
      0x77,
      0xc4,
      0x17,
      0xdc,
      0xf7,
      0x0b,
      0x1a,
      0x9e,
      0x77
    ] => Some((
      679,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa6, 0x28, 0x1b, 0x7d, 0x51, 0x50, 0x20, 0xe4, 0x20, 0x36, 0x17, 0x9d, 0xae, 0xb0, 0x9e, 0xc1, 0x13, 0x04,
            0xcb, 0xa6, 0x0e, 0x01, 0x0f, 0x03, 0x32, 0x98, 0x08, 0xc8, 0xda, 0xbf, 0xb5, 0x06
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
      0x20,
      0x99,
      0xce,
      0xf8,
      0x6f,
      0x5f,
      0x2d,
      0xea,
      0xbb,
      0x5b,
      0x3a,
      0x0c,
      0x44,
      0xa4,
      0x28,
      0xef
    ] => Some((
      680,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc0, 0x36, 0x91, 0x30, 0x3a, 0xe1, 0xdd, 0x8d, 0x4a, 0xe2, 0xcb, 0x30, 0x68, 0x7c, 0x7a, 0x26, 0x4a, 0x78,
            0x83, 0x32, 0x90, 0x77, 0xb7, 0x81, 0x38, 0x68, 0x12, 0x69, 0x5d, 0x37, 0xbc, 0x75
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
      0x32,
      0x41,
      0x2e,
      0xb2,
      0x81,
      0xec,
      0x05,
      0x2d,
      0x46,
      0x3b,
      0x2c,
      0x9e,
      0x8e,
      0x96,
      0x85,
      0xd6
    ] => Some((
      681,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd1, 0xcb, 0xbf, 0x91, 0x8e, 0x67, 0x7a, 0x31, 0xe4, 0xe0, 0xb2, 0xd8, 0xbe, 0xf1, 0x55, 0xc8, 0x0b, 0xe3,
            0xbd, 0xdb, 0x32, 0xb4, 0x8a, 0x19, 0x02, 0x8b, 0xbb, 0xe5, 0x88, 0xb5, 0xc5, 0xad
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
      0xff,
      0x79,
      0xf8,
      0xa4,
      0xc4,
      0xc1,
      0x4a,
      0x6a,
      0x2d,
      0x28,
      0x45,
      0x32,
      0x91,
      0xc6,
      0xde,
      0xd1
    ] => Some((
      682,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xab, 0xa5, 0xc9, 0xe7, 0xc3, 0xe9, 0xcf, 0xef, 0x92, 0xa4, 0x7b, 0x6c, 0x34, 0x19, 0xf2, 0xb5, 0xb7, 0x1b,
            0x0b, 0x7f, 0xfb, 0xdf, 0xad, 0x2b, 0x40, 0x2a, 0x5d, 0xd1, 0x84, 0x1a, 0x6a, 0xcf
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
      0x9b,
      0x9f,
      0x0c,
      0x91,
      0x9f,
      0x3b,
      0x22,
      0x94,
      0xfc,
      0x4a,
      0xca,
      0x53,
      0x19,
      0x79,
      0xdb,
      0x0d
    ] => Some((
      683,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x42, 0x54, 0xda, 0x25, 0x17, 0x33, 0x23, 0x3d, 0xa3, 0x0d, 0x09, 0x64, 0x6e, 0x10, 0x9a, 0xff, 0x32, 0x1b,
            0xcb, 0x13, 0x25, 0x4e, 0x08, 0x94, 0x78, 0x70, 0x6e, 0x3d, 0x8f, 0x1e, 0x1e, 0x09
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
      0xd3,
      0x99,
      0xb1,
      0xd5,
      0x92,
      0x42,
      0x47,
      0xdc,
      0x84,
      0xdd,
      0xe3,
      0x14,
      0x73,
      0xb5,
      0x16,
      0xb2
    ] => Some((
      684,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0c, 0xbc, 0x2d, 0xc7, 0x04, 0x1d, 0x60, 0xe0, 0xc1, 0xbc, 0xe5, 0x1b, 0x3e, 0xd7, 0x29, 0x92, 0x1b, 0x1c,
            0x54, 0x9e, 0xd0, 0x25, 0xc7, 0xb3, 0xc6, 0x4a, 0x3c, 0x63, 0x64, 0x69, 0xee, 0x10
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
      0x2a,
      0x1f,
      0x10,
      0x83,
      0xb9,
      0x2c,
      0x9f,
      0x65,
      0x77,
      0x2f,
      0xab,
      0x5c,
      0x04,
      0xd4,
      0xbd,
      0x74
    ] => Some((
      685,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xae, 0xd9, 0xc1, 0x45, 0xb1, 0x25, 0x0f, 0xd6, 0x89, 0xea, 0x02, 0x88, 0xb0, 0x53, 0xb6, 0xc4, 0xe6, 0x9f,
            0x49, 0x16, 0xe1, 0xfb, 0xc7, 0xe0, 0x47, 0x2e, 0xf1, 0xab, 0xf9, 0x8d, 0xb6, 0x48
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
      0xc8,
      0xb4,
      0xd8,
      0x02,
      0x89,
      0x37,
      0xb7,
      0x48,
      0x96,
      0x96,
      0x50,
      0x11,
      0xbc,
      0x0d,
      0xbd,
      0x9e
    ] => Some((
      686,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xab, 0x19, 0x2b, 0xdb, 0x0c, 0x93, 0x7d, 0x00, 0xe7, 0x97, 0xee, 0xce, 0x47, 0x11, 0x15, 0x18, 0x94, 0x5f,
            0x2c, 0x8a, 0xe9, 0x24, 0x49, 0x4d, 0x11, 0x90, 0xae, 0xa8, 0xf0, 0xfa, 0xc1, 0x57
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
      0x87,
      0x15,
      0x68,
      0xae,
      0x19,
      0x90,
      0x90,
      0x8b,
      0x91,
      0xf4,
      0xf0,
      0x77,
      0xf9,
      0x22,
      0x90,
      0x47
    ] => Some((
      687,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x45, 0x51, 0xd2, 0x17, 0x0e, 0x75, 0xb7, 0xdd, 0x56, 0x15, 0x4b, 0x49, 0x46, 0x7a, 0x71, 0x08, 0x42, 0x86,
            0x33, 0x97, 0x8c, 0x19, 0x0d, 0x24, 0xb0, 0x32, 0x81, 0x6b, 0x61, 0x19, 0xf8, 0x3c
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
      0x78,
      0xed,
      0xca,
      0xde,
      0x2a,
      0xcc,
      0x71,
      0x7b,
      0xcb,
      0xdd,
      0xcd,
      0x74,
      0x2e,
      0xe7,
      0xae
    ] => Some((
      688,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2d, 0x71, 0xeb, 0xa1, 0xbd, 0x0c, 0xfe, 0xca, 0xa5, 0xad, 0x1a, 0x26, 0xf7, 0x28, 0x5a, 0x49, 0xc2, 0x6d,
            0x84, 0x49, 0x8b, 0x8f, 0x2c, 0x4d, 0x8f, 0x9d, 0xbe, 0x45, 0x8e, 0x77, 0xde, 0xed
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
      0x33,
      0xe5,
      0x31,
      0x65,
      0x87,
      0xde,
      0x25,
      0x5d,
      0xad,
      0x8f,
      0x93,
      0xdb,
      0xb8,
      0x5a,
      0x56,
      0xd4
    ] => Some((
      689,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x53, 0x80, 0x4b, 0x55, 0x3d, 0x7f, 0xe4, 0xd1, 0x1b, 0xf6, 0xfa, 0x34, 0x78, 0xba, 0xbf, 0x2d, 0x29, 0xcd,
            0x53, 0x8a, 0x2b, 0x62, 0x3c, 0xbb, 0x84, 0x14, 0x4d, 0x74, 0xe8, 0x1f, 0x61, 0x9d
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
      0xa1,
      0xf8,
      0x30,
      0x26,
      0x96,
      0x2f,
      0xad,
      0x06,
      0x4e,
      0xbc,
      0xe3,
      0xc9,
      0x60,
      0xcc,
      0x60
    ] => Some((
      690,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5b, 0x6d, 0xf6, 0x37, 0x06, 0x09, 0x64, 0xc5, 0x1f, 0x42, 0xa3, 0x9c, 0x27, 0x9e, 0x94, 0x3e, 0x23, 0x83,
            0x2a, 0xa6, 0x3c, 0x4b, 0x3d, 0xd5, 0x91, 0x04, 0x9a, 0x41, 0xd5, 0x03, 0xbf, 0xe5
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
      0x99,
      0xf6,
      0x74,
      0x76,
      0xdb,
      0xce,
      0xe2,
      0x8a,
      0x0f,
      0x88,
      0xdc,
      0xf8,
      0xb0,
      0x33,
      0x3c,
      0xcd
    ] => Some((
      691,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x11, 0x7e, 0x14, 0x27, 0x3a, 0x51, 0x47, 0x02, 0xdf, 0xe4, 0x25, 0xcf, 0x3b, 0xd0, 0x1a, 0xbc, 0x07, 0x25,
            0xed, 0x3c, 0x59, 0xcb, 0x0b, 0xde, 0xe3, 0x0b, 0x27, 0xef, 0x43, 0x78, 0x63, 0x10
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
      0x84,
      0xf7,
      0x71,
      0x75,
      0xee,
      0x27,
      0x27,
      0xf9,
      0x84,
      0x66,
      0xe7,
      0x1b,
      0x15,
      0x25,
      0x97,
      0xfb
    ] => Some((
      692,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xce, 0x22, 0x27, 0x06, 0x7f, 0x7c, 0xec, 0x15, 0x76, 0x29, 0x49, 0xf6, 0x0e, 0xf4, 0xec, 0x24, 0x42, 0x2b,
            0x19, 0xea, 0x25, 0xe2, 0xc5, 0xd8, 0x00, 0x43, 0x1f, 0xb1, 0x8a, 0x3c, 0x74, 0x64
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
      0x04,
      0x4e,
      0xb1,
      0xd0,
      0xf6,
      0x81,
      0xfe,
      0x2c,
      0xc0,
      0x12,
      0xea,
      0x02,
      0xb8,
      0x26,
      0xb2,
      0x53
    ] => Some((
      693,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x18, 0xe7, 0xe4, 0x01, 0xbb, 0x1a, 0x34, 0x0c, 0x25, 0xfe, 0x37, 0x89, 0x9a, 0x91, 0xb5, 0x2d, 0x61, 0x39,
            0x53, 0xad, 0xc1, 0xf7, 0x16, 0x95, 0xf7, 0x8e, 0x33, 0x36, 0x65, 0x74, 0x9c, 0x3f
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
      0x94,
      0x91,
      0xac,
      0x68,
      0x1d,
      0xfa,
      0x75,
      0xc1,
      0x9d,
      0xbf,
      0x16,
      0xa3,
      0xef,
      0xec,
      0x51
    ] => Some((
      694,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9c, 0x69, 0x8e, 0x64, 0x97, 0xf9, 0x59, 0x06, 0x5e, 0x13, 0xfa, 0xed, 0xdf, 0xda, 0x46, 0x9e, 0x30, 0x6c,
            0x0b, 0xd9, 0x28, 0xee, 0x46, 0x33, 0xab, 0x70, 0x8d, 0xaf, 0x90, 0xe1, 0x50, 0xdc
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
      0x64,
      0x40,
      0x03,
      0xfe,
      0xc5,
      0xa2,
      0x4a,
      0xde,
      0x2a,
      0x95,
      0x50,
      0x25,
      0x31,
      0xee,
      0x97
    ] => Some((
      695,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x23, 0xef, 0x99, 0x96, 0x56, 0xcb, 0x2e, 0xf7, 0x65, 0x27, 0xbd, 0x2d, 0x16, 0xb6, 0x85, 0xe8, 0xbf, 0xc4,
            0x7a, 0x43, 0x70, 0x11, 0x26, 0x9d, 0x6f, 0x49, 0xa6, 0x53, 0xa3, 0xb1, 0x09, 0x84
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
      0xc9,
      0xff,
      0xf6,
      0xf6,
      0x65,
      0xa2,
      0xed,
      0xf5,
      0x22,
      0xe2,
      0xd6,
      0x08,
      0xa2,
      0xd6,
      0x50,
      0x99
    ] => Some((
      696,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xda, 0x55, 0x8c, 0x60, 0x67, 0xc3, 0x1b, 0x68, 0xdb, 0x39, 0xa0, 0x43, 0xfd, 0x43, 0xac, 0xcb, 0x1b, 0x70,
            0x2f, 0xcf, 0xc2, 0x66, 0xa4, 0xf5, 0x93, 0x6b, 0x7d, 0xcd, 0x2d, 0x76, 0x00, 0x04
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
      0xea,
      0x00,
      0x77,
      0x88,
      0x86,
      0x1a,
      0x37,
      0x33,
      0x05,
      0x80,
      0x55,
      0xf5,
      0x25,
      0xa3,
      0x92,
      0xfd
    ] => Some((
      697,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x28, 0x25, 0x44, 0x97, 0x6b, 0xee, 0xf9, 0x82, 0x00, 0x0b, 0xf5, 0xc9, 0xd2, 0xcd, 0xa2, 0x3c, 0x0c, 0xa4,
            0x09, 0x8a, 0xb6, 0x7c, 0xcc, 0xbd, 0x61, 0x51, 0x37, 0xf5, 0x4a, 0x71, 0x42, 0x94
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
      0x41,
      0x19,
      0x58,
      0x42,
      0xb4,
      0x89,
      0xf3,
      0xb7,
      0xfa,
      0x1b,
      0x2c,
      0xcb,
      0xf0,
      0x1f,
      0xe0,
      0x8f
    ] => Some((
      698,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8d, 0x93, 0x8f, 0x6f, 0xca, 0x86, 0x6b, 0xe1, 0x81, 0xe8, 0x3e, 0x96, 0xf3, 0xa6, 0xb9, 0x31, 0x6f, 0x1e,
            0xc8, 0x7f, 0x15, 0x2f, 0x4e, 0xc9, 0x70, 0xb7, 0x1b, 0xda, 0x5b, 0xf8, 0x8f, 0x6d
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
      0x52,
      0x71,
      0x15,
      0x4f,
      0x3b,
      0xc3,
      0x24,
      0x8b,
      0x43,
      0xf6,
      0xd5,
      0xb3,
      0x09,
      0xdb,
      0xb1,
      0xe9
    ] => Some((
      699,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x47, 0xd1, 0xa6, 0x36, 0x56, 0xda, 0xf8, 0x41, 0xf3, 0xf4, 0x2e, 0x30, 0x5e, 0x31, 0x97, 0xcd, 0x78, 0x45,
            0xc8, 0xc9, 0xcc, 0x10, 0x62, 0xde, 0x53, 0xb4, 0xaf, 0xe5, 0xe0, 0xaf, 0xb9, 0xd8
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
      0xb7,
      0x6a,
      0x78,
      0x8a,
      0x78,
      0x75,
      0xd8,
      0x1b,
      0x92,
      0xfe,
      0xbe,
      0xe5,
      0x2e,
      0x27,
      0x7d,
      0x16
    ] => Some((
      700,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2c, 0xb4, 0x58, 0xbf, 0xad, 0x29, 0x08, 0x80, 0x93, 0x34, 0xf8, 0xd6, 0xdf, 0x88, 0x62, 0xdd, 0xda, 0xb0,
            0x36, 0xe3, 0x05, 0x98, 0x6a, 0xbf, 0x0a, 0x99, 0xc1, 0xb4, 0x8e, 0xe8, 0x3d, 0x5a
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
      0x91,
      0xf1,
      0x46,
      0x94,
      0xae,
      0x35,
      0x31,
      0x1d,
      0x3f,
      0x0f,
      0x53,
      0x4d,
      0x6e,
      0xc8,
      0x53,
      0x55
    ] => Some((
      701,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x03, 0xe2, 0x10, 0x64, 0x72, 0x14, 0x19, 0x4e, 0xf3, 0x51, 0xc4, 0xe3, 0x5b, 0x33, 0x8c, 0x71, 0x3e, 0xb5,
            0x42, 0xa9, 0xc4, 0xc5, 0xfc, 0x3c, 0x59, 0xa3, 0x4d, 0x02, 0x14, 0xed, 0xd1, 0xdd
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
      0x59,
      0x00,
      0xca,
      0x00,
      0xca,
      0xdd,
      0x4a,
      0xac,
      0x55,
      0x3a,
      0xa7,
      0x0c,
      0x85,
      0x7b,
      0x2f,
      0xa7
    ] => Some((
      702,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x54, 0xb5, 0xc5, 0x89, 0xb5, 0x2c, 0x66, 0x52, 0x81, 0x58, 0x0a, 0x2d, 0x21, 0x25, 0x1f, 0xdc, 0x12, 0xc0,
            0xcc, 0xae, 0x10, 0x83, 0x85, 0x7a, 0xfc, 0x50, 0xbc, 0xde, 0x33, 0x5f, 0x48, 0xda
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
      0xf2,
      0x6c,
      0xa6,
      0x40,
      0xb6,
      0xcd,
      0x25,
      0xaa,
      0x77,
      0x27,
      0x0d,
      0xaf,
      0x49,
      0x35,
      0x2c,
      0x9e
    ] => Some((
      703,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x15, 0xb5, 0x94, 0x46, 0xfa, 0x14, 0x76, 0x0e, 0x06, 0x3f, 0x8c, 0xdd, 0xbf, 0x65, 0xd0, 0x2d, 0x46, 0x27,
            0xe3, 0x3b, 0x17, 0x60, 0x89, 0x04, 0x1d, 0xe1, 0x3d, 0xbf, 0xd9, 0xfa, 0x71, 0x2b
          ]
        },
        argument_count: 13,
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
    672 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::is_unrestricted_party_allowed_967cfaf4f4(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    673 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::unknown63_cbed4280e1(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    674 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentsFinder::get_queue_info_c87fb6a792(
        receiver as *mut crate::native::client::game::ui::ContentsFinder,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    675 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::ui::ContentsFinder::instance_e5894238ef(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    676 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentsFinderQueueInfo::cancel_queue_853d4e6912(
        receiver as *mut crate::native::client::game::ui::ContentsFinderQueueInfo,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    677 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentsFinderQueueInfo::on_queue_withdrawn_9de534f920(
        receiver as *mut crate::native::client::game::ui::ContentsFinderQueueInfo,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 7, 64)?) as u64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    678 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentsFinderQueueInfo::queue_duties_3a25a010cd(
        receiver as *mut crate::native::client::game::ui::ContentsFinderQueueInfo,
        context,
        (check(args, 0, 11, 8)?) as *mut u32,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    679 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentsFinderQueueInfo::queue_roulette_d594857e68(
        receiver as *mut crate::native::client::game::ui::ContentsFinderQueueInfo,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    680 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentsFinderQueueInfo::set_queued_content_finder_conditions_2099cef86f(
        receiver as *mut crate::native::client::game::ui::ContentsFinderQueueInfo,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    681 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentsFinderQueueInfo::set_queued_job_and_roulette_32412eb281(
        receiver as *mut crate::native::client::game::ui::ContentsFinderQueueInfo,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 1, 8)?) as u8,
        (check(args, 2, 1, 8)?) as u8,
        (check(args, 3, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    682 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentsFinderQueueInfo::set_queued_languages_ff79f8a4c4(
        receiver as *mut crate::native::client::game::ui::ContentsFinderQueueInfo,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    683 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::ui::ContentsNote::instance_9b9f0c919f(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    684 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::Hotbar::cancel_cast_d399b1d592(
        receiver as *mut crate::native::client::game::ui::Hotbar,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    685 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::Hotbar::reset_pv_e_hotbars_for_class_at_level_2a1f1083b9(
        receiver as *mut crate::native::client::game::ui::Hotbar,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    686 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::Hotbar::reset_pv_p_hotbars_for_class_inner_c8b4d80289(
        receiver as *mut crate::native::client::game::ui::Hotbar,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    687 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::instance_content_members::ContentUI::ctor_871568ae19(
        receiver as *mut crate::native::client::game::ui::instance_content_members::ContentUI,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    688 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::instance_content_members::ContentUI::dtor_0a78edcade(
        receiver as *mut crate::native::client::game::ui::instance_content_members::ContentUI,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    689 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::instance_content_members::ContentUI::get_content_interface_33e5316587(
        receiver as *mut crate::native::client::game::ui::instance_content_members::ContentUI,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    690 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::instance_content_members::ContentUI::load_by_content_finder_condition_id_e1a1f83026(receiver as *mut crate::native::client::game::ui::instance_content_members::ContentUI, context, (check(args, 0, 5, 32)?) as u32).map(|result| result as u64).map_err(status).and_then(bool_result)
    }
    691 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::instance_content_members::ContentUI::load_by_content_lookup_info_99f67476db(
        receiver as *mut crate::native::client::game::ui::instance_content_members::ContentUI,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::agent::ContentsId
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    692 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::InstanceContent::get_penalty_remaining_in_minutes_84f77175ee(
        receiver as *mut crate::native::client::game::ui::InstanceContent,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    693 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::ui::InstanceContent::instance_044eb1d0f6(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    694 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::InstanceContent::is_roulette_incomplete_579491ac68(
        receiver as *mut crate::native::client::game::ui::InstanceContent,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    695 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::InstanceContent::process_spectator_list_packet_e6644003fe(
        receiver as *mut crate::native::client::game::ui::InstanceContent,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::network::SpectatorListPacket
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    696 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::ui::Journal::instance_c9fff6f665(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    697 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::Journal::is_quest_accepted_ea00778886(
        receiver as *mut crate::native::client::game::ui::Journal,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    698 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::LimitBreakController::get_action_id_41195842b4(
        receiver as *mut crate::native::client::game::ui::LimitBreakController,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::character::Character,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    699 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::ui::LimitBreakController::instance_5271154f3b(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    700 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::ui::Loot::instance_b76a788a78(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    701 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::Map::add_housing_marker_91f14694ae(
        receiver as *mut crate::native::client::game::ui::Map,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 11, 8)?) as *mut crate::native::client::game::outdoor_territory_members::HousingMapMarkerInfo,
        (check(args, 3, 3, 16)?) as u16,
        (check(args, 4, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    702 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::ui::Map::instance_5900ca00ca(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    703 => {
      if args.len() != 13 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::MapMarkerData::set_data_f26ca640b6(
        receiver as *mut crate::native::client::game::ui::MapMarkerData,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 2, 5, 32)?) as u32,
        f32::from_bits((check(args, 3, 9, 32)?) as u32),
        f32::from_bits((check(args, 4, 9, 32)?) as u32),
        f32::from_bits((check(args, 5, 9, 32)?) as u32),
        f32::from_bits((check(args, 6, 9, 32)?) as u32),
        (check(args, 7, 3, 16)?) as u16,
        (check(args, 8, 5, 32)?) as u32,
        (check(args, 9, 5, 32)?) as u32,
        (check(args, 10, 5, 32)?) as u32,
        (check(args, 11, 3, 16)?) as u16,
        (check(args, 12, 2, 8)?) as i8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
