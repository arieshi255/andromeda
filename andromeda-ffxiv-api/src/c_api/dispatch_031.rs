use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xc2,
      0xe7,
      0x15,
      0x2d,
      0xca,
      0x0b,
      0x4a,
      0xde,
      0x2c,
      0xb8,
      0xf1,
      0xa5,
      0x3f,
      0xdd,
      0xea,
      0x7a
    ] => Some((
      992,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc1, 0x06, 0xc5, 0x28, 0x48, 0x61, 0x18, 0xc2, 0x4f, 0x92, 0x9c, 0xb1, 0x92, 0x05, 0x32, 0x29, 0x03, 0xc1,
            0xef, 0x1d, 0xdc, 0xf4, 0x23, 0x91, 0xea, 0x27, 0x98, 0x3b, 0xe5, 0x28, 0x82, 0xff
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
      0xa4,
      0x47,
      0x84,
      0x5c,
      0x97,
      0x88,
      0x75,
      0x1d,
      0xde,
      0x58,
      0x95,
      0xac,
      0x23,
      0x2d,
      0x73,
      0x61
    ] => Some((
      993,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb4, 0xc8, 0x3a, 0x5d, 0x19, 0x78, 0x64, 0x42, 0x0c, 0x07, 0xe8, 0xbd, 0x70, 0x49, 0x92, 0x73, 0x53, 0xc5,
            0x00, 0x05, 0xa0, 0x25, 0x67, 0xea, 0x54, 0xbe, 0xc1, 0x75, 0x5d, 0xaa, 0xa1, 0x5f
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
      0x29,
      0x93,
      0xef,
      0x37,
      0xb5,
      0x38,
      0x94,
      0xcc,
      0x38,
      0x21,
      0x0d,
      0x0d,
      0x5e,
      0x26,
      0x54,
      0x39
    ] => Some((
      994,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc7, 0xf5, 0x87, 0x45, 0x05, 0xdc, 0x58, 0xe0, 0xe5, 0x39, 0x27, 0xc4, 0x0b, 0x1d, 0xef, 0x5b, 0x05, 0xd8,
            0x41, 0x3b, 0x14, 0x18, 0xb4, 0xff, 0x15, 0x8b, 0x32, 0xde, 0x4b, 0xfd, 0xad, 0x6c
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
      0xb6,
      0x43,
      0x52,
      0x0f,
      0xb3,
      0x26,
      0xb2,
      0x2f,
      0xc8,
      0xfd,
      0xd7,
      0x56,
      0xb5,
      0x1d,
      0x75,
      0x0b
    ] => Some((
      995,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x30, 0xb2, 0x2c, 0xb7, 0x5e, 0xcb, 0xae, 0x85, 0x3a, 0x48, 0x7e, 0xc2, 0x05, 0x02, 0x3d, 0x43, 0x8c, 0x45,
            0x8b, 0x48, 0x0f, 0x04, 0xc3, 0x77, 0x6b, 0x14, 0x96, 0x9f, 0xf6, 0xd8, 0x65, 0x84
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
      0xfb,
      0x7e,
      0xc2,
      0x2f,
      0x6c,
      0xe0,
      0x1b,
      0x08,
      0x1f,
      0xb6,
      0x1e,
      0x4c,
      0xef,
      0xa0,
      0xa1,
      0x55
    ] => Some((
      996,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf4, 0x13, 0xde, 0xf3, 0x5d, 0xfa, 0xd2, 0x38, 0xd5, 0x49, 0x8f, 0x89, 0x4b, 0x0d, 0xd2, 0x14, 0x32, 0x04,
            0x1a, 0xc0, 0x5d, 0x5f, 0xdb, 0xb2, 0x3d, 0xe8, 0x43, 0xe4, 0x9b, 0x41, 0x77, 0xdf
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
      0x91,
      0x9e,
      0xc7,
      0x97,
      0x8f,
      0xf4,
      0xab,
      0xc9,
      0xd5,
      0x49,
      0xb7,
      0xc0,
      0xad,
      0x0e,
      0x7c,
      0xd2
    ] => Some((
      997,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4c, 0x86, 0xcb, 0x02, 0x20, 0x85, 0xe5, 0x77, 0x37, 0x1a, 0x02, 0xe1, 0xf8, 0xaf, 0x6c, 0x06, 0xd3, 0x1c,
            0x49, 0x74, 0x1d, 0x20, 0x93, 0x2e, 0x19, 0x7a, 0x34, 0xe1, 0x35, 0xb9, 0xfe, 0x59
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
      0xaf,
      0x6b,
      0xf9,
      0x82,
      0xd7,
      0x6c,
      0x37,
      0x08,
      0x23,
      0x95,
      0x17,
      0x45,
      0xc0,
      0x53,
      0x0a,
      0xe8
    ] => Some((
      998,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdb, 0x7f, 0xac, 0x8d, 0xbb, 0x19, 0x2b, 0x8e, 0xb7, 0x6a, 0xc7, 0x70, 0x97, 0x7c, 0xc0, 0x8d, 0x51, 0x75,
            0x41, 0x99, 0xe7, 0x55, 0xb3, 0x1c, 0xd0, 0x7f, 0x02, 0x62, 0x4e, 0x59, 0xe3, 0x05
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
      0x02,
      0x46,
      0xb3,
      0x87,
      0x39,
      0xb4,
      0xc8,
      0x2e,
      0x76,
      0x56,
      0x58,
      0x80,
      0xf6,
      0xc9,
      0xa9,
      0x16
    ] => Some((
      999,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x29, 0x3c, 0x73, 0x16, 0x02, 0x07, 0xde, 0xb5, 0x35, 0x37, 0x5f, 0x6b, 0x16, 0xed, 0x32, 0x7a, 0xc8, 0x0d,
            0xab, 0xcd, 0x31, 0xd6, 0x4d, 0xc5, 0xd1, 0xc7, 0x52, 0x29, 0xad, 0x2a, 0xc0, 0xbc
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
      0x62,
      0x13,
      0x9c,
      0xec,
      0x18,
      0x71,
      0xbc,
      0xd4,
      0x53,
      0x12,
      0xd2,
      0xca,
      0x07,
      0x59,
      0xbf,
      0x0b
    ] => Some((
      1000,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x00, 0x2f, 0xbc, 0x70, 0xba, 0x16, 0x3e, 0x66, 0x50, 0x25, 0x88, 0xec, 0xfc, 0xc8, 0xb6, 0x2d, 0x3c, 0x30,
            0x43, 0x5d, 0x92, 0x9f, 0xa3, 0x39, 0xd0, 0x02, 0xdc, 0xe2, 0xaf, 0x2b, 0x8b, 0x7f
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
      0x30,
      0xf4,
      0xbe,
      0x29,
      0xbf,
      0x2b,
      0x16,
      0x64,
      0xe0,
      0x8f,
      0x83,
      0x84,
      0xba,
      0x24,
      0xd0
    ] => Some((
      1001,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xad, 0x0a, 0xcd, 0xc0, 0xf1, 0x3b, 0xfb, 0x35, 0x5b, 0x3b, 0xf4, 0x97, 0x19, 0xcc, 0x13, 0x7c, 0x80, 0x76,
            0x16, 0xb1, 0xfe, 0xba, 0x5a, 0x73, 0x03, 0x6c, 0x2b, 0xfa, 0xfe, 0x6a, 0x52, 0x3c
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
      0xf7,
      0x24,
      0x39,
      0xca,
      0xfb,
      0xcd,
      0x54,
      0xe5,
      0x3e,
      0x46,
      0xf0,
      0x9a,
      0xda,
      0x3a,
      0x90
    ] => Some((
      1002,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3a, 0x91, 0x9c, 0x35, 0xb4, 0x8d, 0x7c, 0x8e, 0x02, 0x90, 0x69, 0xda, 0x95, 0x41, 0xff, 0xc0, 0xa6, 0x41,
            0xe2, 0xf1, 0x4a, 0xe8, 0xc1, 0xf8, 0x66, 0x0e, 0x6c, 0xbf, 0xe9, 0xbb, 0xa7, 0xb2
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
      0x49,
      0x2f,
      0x85,
      0x5e,
      0x11,
      0xb1,
      0xd4,
      0xa6,
      0x4e,
      0x5e,
      0x13,
      0xa1,
      0xea,
      0x31,
      0xdf,
      0x88
    ] => Some((
      1003,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5b, 0x30, 0x60, 0x41, 0x6e, 0x3a, 0xc5, 0x17, 0x82, 0x15, 0x45, 0x96, 0x03, 0x08, 0xcd, 0xd6, 0xc4, 0x1b,
            0x9c, 0x91, 0x44, 0x25, 0xb2, 0xb2, 0x0f, 0x34, 0x91, 0xbd, 0x93, 0xde, 0xb9, 0x15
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
      0x62,
      0xcf,
      0x08,
      0xc7,
      0x4c,
      0x36,
      0xc8,
      0xb5,
      0xce,
      0x5f,
      0x6a,
      0xb2,
      0x7a,
      0x19,
      0x80,
      0x1d
    ] => Some((
      1004,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd6, 0x10, 0x46, 0xb6, 0x76, 0xbe, 0x08, 0xd7, 0x30, 0xe5, 0x13, 0x67, 0x2a, 0x96, 0x1b, 0xa6, 0xb1, 0xfc,
            0x32, 0x4c, 0x13, 0xa0, 0x30, 0xff, 0x15, 0x61, 0x51, 0x20, 0x17, 0xad, 0xf7, 0x25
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
      0x5a,
      0x11,
      0xb6,
      0x39,
      0x06,
      0x26,
      0x90,
      0x6c,
      0x7b,
      0x24,
      0x24,
      0xd5,
      0x66,
      0xf0,
      0x72,
      0x8b
    ] => Some((
      1005,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x79, 0x30, 0xab, 0x78, 0x6c, 0x91, 0x66, 0x91, 0x1b, 0xee, 0x72, 0xed, 0x60, 0xdc, 0xa0, 0xd7, 0x78, 0x95,
            0x58, 0xea, 0xc0, 0x19, 0x8b, 0x45, 0x56, 0x9e, 0x9c, 0x82, 0xa3, 0x9e, 0x0a, 0x87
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
      0x0e,
      0x08,
      0x12,
      0x41,
      0xd3,
      0x7f,
      0x29,
      0x88,
      0xe1,
      0x3e,
      0x9f,
      0x05,
      0x73,
      0x1e,
      0xab,
      0xf6
    ] => Some((
      1006,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6c, 0x16, 0x68, 0xd0, 0x62, 0x13, 0x27, 0x90, 0x45, 0x1b, 0x62, 0x8a, 0xb9, 0xee, 0x63, 0x73, 0xf9, 0xb2,
            0xb0, 0xc9, 0xd9, 0xd5, 0x84, 0xad, 0xb2, 0xc3, 0xe1, 0x7f, 0xb5, 0xac, 0x5c, 0x93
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
      0x0a,
      0x8d,
      0x10,
      0x66,
      0xf9,
      0x07,
      0x29,
      0x86,
      0x2a,
      0x03,
      0x1f,
      0xd2,
      0x8f,
      0x6a,
      0x9e,
      0xe1
    ] => Some((
      1007,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x92, 0x78, 0x36, 0xfa, 0xc7, 0xb9, 0xf2, 0x36, 0xcf, 0x92, 0xe8, 0xf6, 0xa3, 0xd3, 0xc2, 0xa3, 0x84, 0x8d,
            0x8d, 0xad, 0xf7, 0x08, 0xd5, 0x2a, 0x0f, 0xd3, 0xd8, 0x31, 0xcd, 0x2c, 0x25, 0x79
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
      0x9e,
      0xf0,
      0x34,
      0x58,
      0x2c,
      0x65,
      0x2b,
      0x9b,
      0x5b,
      0x23,
      0x8c,
      0xa4,
      0xd6,
      0x13,
      0x2c,
      0x65
    ] => Some((
      1008,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc4, 0x8a, 0xf8, 0x51, 0x97, 0x23, 0xf4, 0x32, 0x1a, 0xd3, 0x95, 0x65, 0xe1, 0x2d, 0x96, 0xeb, 0x1d, 0xff,
            0x5d, 0x7e, 0x47, 0x49, 0xb1, 0xa0, 0x86, 0x8f, 0x5c, 0x87, 0x93, 0x1b, 0x5b, 0xae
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
      0xfb,
      0xe5,
      0x98,
      0xc8,
      0xe9,
      0xdf,
      0x4e,
      0x9e,
      0xa9,
      0xfc,
      0x2c,
      0x1c,
      0x8b,
      0xe5,
      0x46,
      0x3b
    ] => Some((
      1009,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc4, 0x0b, 0x89, 0x4f, 0x07, 0xce, 0x6c, 0xd9, 0xbc, 0x2a, 0x29, 0xcb, 0x9f, 0x51, 0xba, 0x09, 0x22, 0xe5,
            0xe4, 0xc9, 0x1f, 0xdb, 0x4f, 0xe4, 0x0f, 0x8e, 0x56, 0x2b, 0x26, 0x5a, 0x03, 0x8a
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
      0xef,
      0x4d,
      0x82,
      0xcb,
      0x12,
      0x97,
      0xce,
      0x60,
      0x76,
      0xc5,
      0x4c,
      0x9f,
      0x83,
      0x46,
      0x9e,
      0x1e
    ] => Some((
      1010,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd5, 0x8d, 0x1b, 0x29, 0x10, 0x77, 0xd0, 0x17, 0xa5, 0x5c, 0x06, 0x53, 0xdf, 0x0b, 0xa3, 0x8e, 0x21, 0x31,
            0x68, 0x44, 0xf0, 0x3e, 0x21, 0x73, 0x76, 0xe3, 0x87, 0x07, 0x7c, 0x64, 0xec, 0x37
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
      0x8b,
      0x08,
      0x7e,
      0xc3,
      0x68,
      0xcf,
      0xe1,
      0xcd,
      0x85,
      0x84,
      0x20,
      0xc4,
      0x4c,
      0x7c,
      0xe1,
      0xfb
    ] => Some((
      1011,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7f, 0xea, 0x89, 0x48, 0x08, 0x21, 0xdc, 0xe7, 0x76, 0x56, 0x9e, 0x14, 0x5a, 0xdd, 0xbf, 0x47, 0x20, 0x2c,
            0x93, 0x9e, 0xe1, 0x7d, 0x97, 0xff, 0xfa, 0xae, 0x1b, 0x4b, 0x2b, 0xca, 0x52, 0xb0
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
      0x88,
      0x13,
      0x5d,
      0x14,
      0x8e,
      0x0e,
      0xa6,
      0x49,
      0x13,
      0xdf,
      0x40,
      0x38,
      0xa8,
      0xd8,
      0x59,
      0x52
    ] => Some((
      1012,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x13, 0x06, 0x3b, 0x43, 0x88, 0xd4, 0x9d, 0x84, 0x36, 0x86, 0xab, 0x38, 0x5b, 0xa5, 0xa5, 0xa3, 0xdc, 0x3f,
            0x97, 0x0c, 0x25, 0x00, 0x55, 0x98, 0xbd, 0xfa, 0xc2, 0x1f, 0xd7, 0xf5, 0x3a, 0xb3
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
      0x79,
      0xfe,
      0x74,
      0x27,
      0x26,
      0x1e,
      0xd4,
      0x77,
      0x4c,
      0x82,
      0xa2,
      0x14,
      0x25,
      0x8c,
      0x02,
      0x40
    ] => Some((
      1013,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x81, 0xbc, 0x46, 0x26, 0x30, 0x0a, 0x3c, 0x82, 0x84, 0x69, 0xf0, 0xd2, 0xd7, 0x0c, 0x21, 0x87, 0x7b, 0x3a,
            0x64, 0x2c, 0x11, 0xf4, 0xa6, 0xc0, 0x71, 0xcb, 0x00, 0xe9, 0xe1, 0x89, 0x9e, 0x7d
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
      0x51,
      0x7e,
      0x1c,
      0xdf,
      0xfd,
      0xa6,
      0x37,
      0x3f,
      0xbb,
      0xd5,
      0xc7,
      0x12,
      0x55,
      0x3c,
      0x1e,
      0x24
    ] => Some((
      1014,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf3, 0x82, 0x7b, 0xe9, 0x1e, 0x5b, 0xa7, 0xce, 0x6d, 0x89, 0x94, 0x66, 0xbb, 0xef, 0x7c, 0x30, 0xae, 0x4a,
            0xb9, 0x81, 0x3f, 0xd2, 0xc6, 0xfe, 0x21, 0x88, 0x37, 0x21, 0x5a, 0x68, 0xec, 0x21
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
      0xdb,
      0x79,
      0x77,
      0x4b,
      0xbd,
      0xce,
      0x36,
      0x75,
      0xe9,
      0x8d,
      0x51,
      0xd8,
      0x15,
      0x8c,
      0xaf,
      0xf0
    ] => Some((
      1015,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x76, 0x8e, 0x1c, 0x22, 0x55, 0x34, 0x73, 0xb2, 0x82, 0xdc, 0x90, 0x13, 0x3f, 0x16, 0x8b, 0x7c, 0x67, 0x07,
            0xe9, 0x7f, 0x81, 0x42, 0xd5, 0x28, 0x57, 0xda, 0x16, 0x9c, 0xe1, 0x6b, 0x62, 0x41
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
      0xe9,
      0xd9,
      0x8e,
      0xb9,
      0x7c,
      0xbb,
      0x34,
      0x6e,
      0x41,
      0xfb,
      0x43,
      0xe7,
      0x4e,
      0x37,
      0x96,
      0xd2
    ] => Some((
      1016,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd0, 0x63, 0x88, 0xac, 0x30, 0xdc, 0x73, 0xd7, 0xa8, 0xcd, 0x29, 0xde, 0x4d, 0xc7, 0x1e, 0xff, 0xba, 0xf0,
            0x0d, 0xde, 0x3b, 0x43, 0x53, 0x7e, 0xf2, 0xa0, 0x7a, 0xd2, 0x99, 0x04, 0xc6, 0x9b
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
      0x1b,
      0xbd,
      0x4a,
      0x4f,
      0xec,
      0x4d,
      0x2b,
      0x61,
      0x6c,
      0xc9,
      0xf7,
      0x69,
      0x3c,
      0x3e,
      0x7d,
      0xf7
    ] => Some((
      1017,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x55, 0x2d, 0xbb, 0x7a, 0xa2, 0x4b, 0xb1, 0x6c, 0x62, 0x5a, 0x7e, 0x96, 0xc2, 0xa0, 0xf7, 0x57, 0x27, 0xb4,
            0x52, 0x6e, 0x4e, 0x1c, 0xb9, 0x57, 0xf9, 0x75, 0xa8, 0xf9, 0x11, 0xba, 0x15, 0xb8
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
      0x4c,
      0x70,
      0x12,
      0xfd,
      0xd4,
      0x03,
      0xdf,
      0xb0,
      0x7c,
      0x1b,
      0x6a,
      0x5e,
      0x3b,
      0x6d,
      0x00,
      0x58
    ] => Some((
      1018,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xeb, 0xe3, 0x11, 0x60, 0x21, 0xf3, 0x82, 0x54, 0x34, 0xfb, 0xd4, 0x5f, 0x6e, 0xc3, 0x04, 0x17, 0xb2, 0x80,
            0x9b, 0xab, 0xf0, 0x3e, 0x8c, 0x87, 0xd6, 0xc9, 0x3c, 0x93, 0x77, 0x59, 0x73, 0x5d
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
      0x32,
      0xb9,
      0x50,
      0x51,
      0x2e,
      0x65,
      0x07,
      0xca,
      0xf6,
      0xe2,
      0xec,
      0x4c,
      0xb7,
      0x5b,
      0x3e,
      0x63
    ] => Some((
      1019,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf2, 0xc3, 0x98, 0xad, 0x76, 0x06, 0x3c, 0xf8, 0xdb, 0x01, 0xc0, 0x89, 0xf7, 0x6b, 0xe3, 0xd8, 0x78, 0x31,
            0x76, 0x47, 0xd6, 0x44, 0x61, 0x90, 0xda, 0xfb, 0xa8, 0xa9, 0xe5, 0x8a, 0x20, 0xe8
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
      0x72,
      0x61,
      0xb6,
      0x2b,
      0x84,
      0xbb,
      0x42,
      0xcf,
      0x5b,
      0x09,
      0x91,
      0xfa,
      0x14,
      0x36,
      0x91,
      0x5d
    ] => Some((
      1020,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x27, 0x39, 0x51, 0x5c, 0xef, 0x37, 0x17, 0x1c, 0x07, 0x75, 0x49, 0xd7, 0xcf, 0xe6, 0x9f, 0x3e, 0xdf, 0xde,
            0x0a, 0x57, 0x9c, 0x9e, 0x1e, 0x05, 0xfb, 0xff, 0x7d, 0xda, 0x77, 0x10, 0x6b, 0xca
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
      0x08,
      0xf4,
      0xfe,
      0x29,
      0x2b,
      0x27,
      0x49,
      0xc4,
      0x5b,
      0xb1,
      0x25,
      0x45,
      0x30,
      0xdf,
      0x04,
      0xac
    ] => Some((
      1021,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x39, 0x94, 0xad, 0x26, 0x05, 0xd0, 0x02, 0x20, 0xeb, 0x5a, 0x85, 0x12, 0xa4, 0x58, 0xab, 0xa5, 0x59, 0x6f,
            0x70, 0x74, 0x80, 0x4e, 0xf1, 0x39, 0x8d, 0x34, 0x80, 0x63, 0x88, 0xae, 0x8a, 0xd7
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
      0x23,
      0x5d,
      0x45,
      0x2c,
      0xeb,
      0xf5,
      0xfe,
      0x6d,
      0x9a,
      0xab,
      0xb8,
      0x06,
      0xab,
      0xa0,
      0x83,
      0x9a
    ] => Some((
      1022,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3d, 0x98, 0x23, 0x40, 0x17, 0x66, 0x45, 0xfa, 0x46, 0xaf, 0x9a, 0x22, 0x19, 0x7c, 0xc1, 0x80, 0xe8, 0x3a,
            0x6f, 0x22, 0x9a, 0x97, 0x01, 0x98, 0x6b, 0xaa, 0x6e, 0xb2, 0x01, 0x95, 0x1f, 0x4d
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
      0xac,
      0xb7,
      0xae,
      0x29,
      0x8d,
      0x56,
      0x59,
      0xcd,
      0x8b,
      0x81,
      0xe7,
      0x96,
      0xba,
      0x2c,
      0x09,
      0x6d
    ] => Some((
      1023,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb9, 0x1b, 0x53, 0x46, 0x41, 0x71, 0xfc, 0xdf, 0xcd, 0x1a, 0xa2, 0x83, 0x92, 0x5f, 0x14, 0x5a, 0xbe, 0xd1,
            0x8e, 0xc5, 0x10, 0x5f, 0x5e, 0xef, 0xae, 0xa9, 0xbd, 0x1a, 0x18, 0x99, 0x3a, 0x14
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
    992 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::DrawObject::get_attach_bone_local_location_c2e7152dca(
        receiver as *mut crate::native::client::graphics::scene::DrawObject,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::math::Vector3,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    993 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::DrawObject::get_attach_bone_world_location_a447845c97(
        receiver as *mut crate::native::client::graphics::scene::DrawObject,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    994 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::DrawObject::get_attach_bone_world_transform_2993ef37b5(
        receiver as *mut crate::native::client::graphics::scene::DrawObject,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::math::Matrix4x4,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    995 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::DrawObject::get_target_status_b643520fb3(
        receiver as *mut crate::native::client::graphics::scene::DrawObject,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    996 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::DrawObject::get_transparency_fb7ec22f6c(
        receiver as *mut crate::native::client::graphics::scene::DrawObject,
        context
      )
      .map(|result| value(VALUE_F32, result.to_bits() as u64))
      .map_err(status)
    }
    997 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::DrawObject::has_attach_bone_919ec7978f(
        receiver as *mut crate::native::client::graphics::scene::DrawObject,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    998 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::DrawObject::hit_test_bounds_af6bf982d7(
        receiver as *mut crate::native::client::graphics::scene::DrawObject,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::Ray,
        (check(args, 1, 11, 8)?) as *mut crate::native::common::math::Vector3
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    999 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::DrawObject::hit_test_bounds_no_output_0246b38739(
        receiver as *mut crate::native::client::graphics::scene::DrawObject,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::Ray
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1000 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::DrawObject::set_target_status_62139cec18(
        receiver as *mut crate::native::client::graphics::scene::DrawObject,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1001 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::DrawObject::set_transparency_6530f4be29(
        receiver as *mut crate::native::client::graphics::scene::DrawObject,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1002 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::DrawObject::update_culling_c2f72439ca(
        receiver as *mut crate::native::client::graphics::scene::DrawObject,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1003 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::DrawObject::update_materials_492f855e11(
        receiver as *mut crate::native::client::graphics::scene::DrawObject,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1004 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::DrawObject::update_transforms_62cf08c74c(
        receiver as *mut crate::native::client::graphics::scene::DrawObject,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1005 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::EnvLocation::try_create_5a11b63906(context)
        .map(|result| value(VALUE_ADDRESS, result as u64))
        .map_err(status)
    }
    1006 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::EnvLocation::try_destroy_0e081241d3(
        context,
        (check(args, 0, 11, 8)?) as *mut *mut crate::native::client::graphics::scene::EnvLocation
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1007 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::EnvScene::add_location_0a8d1066f9(
        receiver as *mut crate::native::client::graphics::scene::EnvScene,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::scene::EnvLocation
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1008 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::EnvScene::remove_location_9ef034582c(
        receiver as *mut crate::native::client::graphics::scene::EnvScene,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::scene::EnvLocation
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1009 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::Human::ctor_fbe598c8e9(
        receiver as *mut crate::native::client::graphics::scene::Human,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1010 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::human_members::DrawData::ctor_ef4d82cb12(
        receiver as *mut crate::native::client::graphics::scene::human_members::DrawData,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1011 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::Human::setup_from_character_data_8b087ec368(
        receiver as *mut crate::native::client::graphics::scene::Human,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::scene::human_members::DrawData
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1012 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::Human::setup_visor_88135d148e(
        receiver as *mut crate::native::client::graphics::scene::Human,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check_bool(args, 1)?) as u8
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    1013 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::Human::update_draw_data_79fe742726(
        receiver as *mut crate::native::client::graphics::scene::Human,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::scene::human_members::DrawData,
        (check_bool(args, 1)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1014 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::Monster::ctor_517e1cdffd(
        receiver as *mut crate::native::client::graphics::scene::Monster,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1015 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::monster_members::DrawData::ctor_db79774bbd(
        receiver as *mut crate::native::client::graphics::scene::monster_members::DrawData,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1016 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::monster_members::DrawData::set_load_mount_animations_e9d98eb97c(
        receiver as *mut crate::native::client::graphics::scene::monster_members::DrawData,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1017 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::monster_members::DrawData::set_load_ornament_animations_1bbd4a4fec(
        receiver as *mut crate::native::client::graphics::scene::monster_members::DrawData,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1018 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::Monster::setup_from_data_4c7012fdd4(
        receiver as *mut crate::native::client::graphics::scene::Monster,
        context,
        (check(args, 0, 11, 8)?) as *mut u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1019 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::Object::add_child_32b950512e(
        receiver as *mut crate::native::client::graphics::scene::Object,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::scene::Object
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1020 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::Object::cleanup_render_7261b62b84(
        receiver as *mut crate::native::client::graphics::scene::Object,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1021 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::Object::dtor_08f4fe292b(
        receiver as *mut crate::native::client::graphics::scene::Object,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1022 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::Object::on_added_to_world_235d452ceb(
        receiver as *mut crate::native::client::graphics::scene::Object,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1023 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::scene::Object::update_render_acb7ae298d(
        receiver as *mut crate::native::client::graphics::scene::Object,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
