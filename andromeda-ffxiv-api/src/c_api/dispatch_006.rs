use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x6e,
      0x36,
      0xae,
      0x93,
      0xc1,
      0x64,
      0x97,
      0x38,
      0x9f,
      0x62,
      0xd4,
      0x99,
      0x6a,
      0x56,
      0x65,
      0xb2
    ] => Some((
      192,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x11, 0x34, 0x92, 0x9b, 0xe6, 0x6e, 0x9c, 0xc3, 0x8a, 0xa7, 0xb4, 0x4f, 0x04, 0xb9, 0x45, 0x2b, 0xa5, 0x56,
            0x88, 0x33, 0xf5, 0xc1, 0x6a, 0xa4, 0x79, 0x4c, 0xaf, 0xc0, 0xf8, 0x33, 0x00, 0xb8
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
      0xce,
      0xcb,
      0x24,
      0x05,
      0x2e,
      0x60,
      0xc2,
      0x2d,
      0x32,
      0x5d,
      0x4d,
      0xa7,
      0x03,
      0xa9,
      0x0d,
      0x6a
    ] => Some((
      193,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x52, 0x30, 0x83, 0x78, 0x5a, 0x70, 0xbd, 0xf6, 0x2d, 0xc2, 0x3a, 0x79, 0x05, 0x28, 0xe7, 0x68, 0x45, 0x55,
            0xe2, 0x22, 0x01, 0x66, 0x1f, 0x3f, 0xd7, 0x31, 0x87, 0x02, 0x15, 0xf0, 0x31, 0xec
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
      0x31,
      0x0b,
      0x3f,
      0x84,
      0x8d,
      0x86,
      0xeb,
      0xf6,
      0x28,
      0x0d,
      0x85,
      0xfd,
      0xab,
      0x8a,
      0x92,
      0xa3
    ] => Some((
      194,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc4, 0xde, 0x2f, 0x42, 0x3c, 0x0d, 0x6c, 0xb6, 0xd4, 0xc8, 0x45, 0x7d, 0x33, 0xe5, 0x23, 0x02, 0xe3, 0x23,
            0x7d, 0xc0, 0x62, 0xf8, 0x55, 0x6a, 0x18, 0x41, 0x0f, 0x1c, 0x14, 0x76, 0x5a, 0x49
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
      0xbd,
      0x92,
      0x8e,
      0xb6,
      0xb2,
      0x41,
      0x59,
      0xeb,
      0x7e,
      0x57,
      0x9c,
      0x9b,
      0x33,
      0x5b,
      0x4d,
      0x0c
    ] => Some((
      195,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbd, 0xd8, 0x32, 0x49, 0x6a, 0xd7, 0x10, 0x50, 0xf2, 0x26, 0x3f, 0x72, 0x91, 0x40, 0x7a, 0x8e, 0xbf, 0x18,
            0xeb, 0x0e, 0x0e, 0xb9, 0xe6, 0x87, 0xfa, 0x71, 0x15, 0xba, 0x49, 0x35, 0xb4, 0x8c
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
      0xbf,
      0xea,
      0xaf,
      0x56,
      0xec,
      0x33,
      0x18,
      0xe4,
      0xc6,
      0x39,
      0x34,
      0x81,
      0x33,
      0xd9,
      0x74,
      0x2e
    ] => Some((
      196,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x65, 0x33, 0xb6, 0x54, 0x6c, 0x31, 0x51, 0x6a, 0x45, 0x20, 0xb6, 0x5f, 0xa2, 0x41, 0x24, 0x3c, 0x14, 0xca,
            0xa5, 0x5e, 0xc9, 0x93, 0x51, 0x5e, 0x16, 0x99, 0xc0, 0xf2, 0x71, 0x3c, 0x17, 0x9a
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
      0xe3,
      0xb0,
      0xf0,
      0x80,
      0x90,
      0x6e,
      0xd1,
      0xd5,
      0xaf,
      0x7e,
      0xce,
      0xc3,
      0xf5,
      0xda,
      0xa3,
      0xed
    ] => Some((
      197,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbe, 0x61, 0x5e, 0x64, 0xe2, 0x21, 0x72, 0x0a, 0x5b, 0x61, 0x6b, 0xf2, 0xc2, 0x2d, 0xca, 0x5e, 0x13, 0xde,
            0x71, 0xe7, 0x02, 0x0b, 0x31, 0x5a, 0x45, 0x88, 0xd0, 0x2f, 0xda, 0x0e, 0x83, 0x66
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
      0x51,
      0x5c,
      0xc8,
      0xd4,
      0xb7,
      0x28,
      0xff,
      0xb5,
      0x5c,
      0xe9,
      0xc9,
      0x27,
      0xab,
      0x85,
      0xd3,
      0x44
    ] => Some((
      198,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc3, 0x35, 0x0c, 0xd4, 0x44, 0x0b, 0xae, 0xea, 0xd8, 0xed, 0x8f, 0xb3, 0x79, 0x56, 0x5b, 0xa7, 0xf0, 0x54,
            0x66, 0xa2, 0x6d, 0xb4, 0xec, 0xe9, 0xe0, 0xc1, 0x85, 0x60, 0x58, 0xe3, 0x21, 0xb6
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
      0xcd,
      0xc6,
      0x20,
      0xda,
      0x75,
      0x59,
      0xa6,
      0x1d,
      0x09,
      0x0a,
      0xdc,
      0x55,
      0xab,
      0xd8,
      0x3c,
      0x71
    ] => Some((
      199,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa2, 0xab, 0x49, 0x08, 0x02, 0x2a, 0xee, 0x05, 0xe5, 0x31, 0x32, 0x57, 0x92, 0xc9, 0xc0, 0xb7, 0xe7, 0x95,
            0x8d, 0xd9, 0xa6, 0x74, 0x9d, 0x08, 0xee, 0x60, 0xe2, 0x02, 0xff, 0xd0, 0x6f, 0xba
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
      0xac,
      0xf0,
      0xb2,
      0x3d,
      0x40,
      0xad,
      0x12,
      0xb5,
      0x79,
      0x10,
      0xc8,
      0x6d,
      0xac,
      0xac,
      0xaa,
      0x26
    ] => Some((
      200,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa1, 0x03, 0x2d, 0x88, 0x33, 0xad, 0x50, 0x83, 0x9d, 0x69, 0xa4, 0x92, 0xf2, 0x7f, 0xdc, 0x43, 0xdb, 0x3f,
            0xfc, 0x23, 0xc0, 0x51, 0x3f, 0x59, 0x58, 0x77, 0x78, 0x74, 0x5d, 0x20, 0xc8, 0x95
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
      0x63,
      0x57,
      0xcd,
      0xc3,
      0x96,
      0x24,
      0xce,
      0x14,
      0x4b,
      0xd2,
      0xd8,
      0x79,
      0xf6,
      0xfb,
      0x73,
      0x6a
    ] => Some((
      201,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x03, 0x37, 0xe5, 0x1c, 0x7b, 0xe0, 0xc7, 0xa8, 0x30, 0x08, 0x5c, 0xc3, 0x3e, 0x68, 0x7e, 0x48, 0x9b, 0x71,
            0xdb, 0xbd, 0xf9, 0x67, 0x04, 0xf1, 0x1d, 0x6d, 0xd0, 0x2b, 0x34, 0xa7, 0x23, 0xf1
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
      0x66,
      0x6a,
      0x64,
      0xaa,
      0x0f,
      0x6e,
      0x33,
      0x17,
      0x3d,
      0x95,
      0xeb,
      0xdd,
      0xd0,
      0x2d,
      0x1b,
      0x04
    ] => Some((
      202,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x86, 0xab, 0x9a, 0x61, 0xb6, 0x9f, 0x0e, 0xf7, 0x31, 0xc5, 0x5c, 0x44, 0xaf, 0xba, 0x64, 0xbd, 0x27, 0xd0,
            0xce, 0xcc, 0xc6, 0xd1, 0x7c, 0x1d, 0x65, 0x92, 0xae, 0xa3, 0x7d, 0x91, 0xca, 0xce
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
      0xbd,
      0xd8,
      0x34,
      0xf6,
      0x69,
      0xd9,
      0xf6,
      0x1c,
      0xb5,
      0x07,
      0x82,
      0x96,
      0xc1,
      0x96,
      0x1c,
      0x97
    ] => Some((
      203,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3f, 0x6a, 0x9d, 0x78, 0x9a, 0x91, 0xe4, 0x72, 0x48, 0x12, 0xf7, 0xee, 0xf0, 0x11, 0x3b, 0xf7, 0xfb, 0x91,
            0xfe, 0xc8, 0x4a, 0x9d, 0x9e, 0x96, 0xa4, 0x60, 0xc5, 0xfa, 0xa8, 0x64, 0x99, 0x75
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
      0x67,
      0x0a,
      0x46,
      0xa1,
      0x89,
      0x20,
      0xad,
      0x2d,
      0xc6,
      0x4b,
      0xd9,
      0x2d,
      0xd1,
      0x24,
      0x9f,
      0xfa
    ] => Some((
      204,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbd, 0x32, 0x67, 0x89, 0x40, 0xd6, 0xbf, 0x28, 0x23, 0xd6, 0x63, 0xa0, 0x5b, 0x84, 0x1c, 0x0a, 0x0c, 0xc0,
            0xed, 0xe9, 0x4c, 0x3c, 0x2b, 0x82, 0x83, 0x75, 0x94, 0xd0, 0x20, 0x7e, 0x6c, 0x13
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
      0x95,
      0x7d,
      0x90,
      0x13,
      0x3d,
      0x1e,
      0xaa,
      0x59,
      0x07,
      0x55,
      0x65,
      0xdb,
      0xa4,
      0x11,
      0x42
    ] => Some((
      205,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x64, 0xda, 0xe6, 0x3a, 0x52, 0x29, 0x56, 0x6e, 0xce, 0xe7, 0xf6, 0x66, 0xae, 0x88, 0x24, 0x48, 0xcd, 0x4f,
            0x9c, 0xa5, 0x11, 0x19, 0x0d, 0x4a, 0x48, 0x04, 0x72, 0x63, 0x30, 0x07, 0xc0, 0x15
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
      0x72,
      0xc2,
      0x8d,
      0x68,
      0xfa,
      0x12,
      0x59,
      0x74,
      0x2c,
      0x91,
      0x82,
      0x85,
      0xc0,
      0x66,
      0x5b,
      0x87
    ] => Some((
      206,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdf, 0x4d, 0x2f, 0x81, 0x9e, 0x13, 0xb3, 0x45, 0x9b, 0x50, 0x6b, 0xce, 0x6d, 0xd9, 0x98, 0x7a, 0xb1, 0x7a,
            0x53, 0xea, 0xf2, 0x55, 0xee, 0x15, 0x8c, 0x19, 0x1f, 0xcb, 0xaf, 0xb3, 0x91, 0xb4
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
      0x2f,
      0xee,
      0x96,
      0xbc,
      0xb2,
      0xef,
      0x3d,
      0xde,
      0xb9,
      0xd7,
      0x52,
      0xca,
      0x8c,
      0x78,
      0x5e,
      0x0d
    ] => Some((
      207,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x58, 0xc9, 0xe8, 0x7a, 0x94, 0x5d, 0x80, 0x42, 0xfc, 0xb0, 0x16, 0xb1, 0x98, 0x26, 0xea, 0xdb, 0x8d, 0x0b,
            0x80, 0xe4, 0xaf, 0x6f, 0x45, 0x37, 0x20, 0x82, 0xbc, 0x04, 0x0c, 0x3f, 0xd4, 0x9e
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
      0x33,
      0xd9,
      0x1a,
      0xe1,
      0xf7,
      0xad,
      0xb4,
      0xd8,
      0xda,
      0xcb,
      0x9a,
      0x3b,
      0x88,
      0xa6,
      0x2d
    ] => Some((
      208,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x43, 0xb3, 0x2a, 0x35, 0x67, 0xf6, 0xb3, 0x47, 0xa9, 0xd5, 0x3d, 0x8d, 0xb8, 0x5e, 0x8a, 0xd5, 0xc0, 0x88,
            0x09, 0xc4, 0x30, 0xff, 0xd0, 0x73, 0xc0, 0x20, 0xbf, 0x5d, 0xc3, 0xb4, 0xe8, 0x92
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
      0x51,
      0xb4,
      0x05,
      0xfc,
      0x7c,
      0x28,
      0x43,
      0x4d,
      0xc5,
      0xde,
      0x31,
      0x3e,
      0xaf,
      0x16,
      0x98,
      0x67
    ] => Some((
      209,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x59, 0x03, 0x19, 0xa5, 0xa2, 0x38, 0x90, 0x43, 0x3d, 0xda, 0x01, 0xa4, 0x0a, 0xd3, 0xa2, 0x1e, 0xe8, 0xb9,
            0xb5, 0x5d, 0x18, 0x6d, 0xb4, 0xdb, 0x61, 0x0d, 0x0e, 0x63, 0x50, 0x9b, 0xe9, 0x7e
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
      0x8e,
      0x17,
      0x5e,
      0xf4,
      0x0d,
      0x66,
      0x01,
      0x1c,
      0x2b,
      0x20,
      0x29,
      0x48,
      0xc9,
      0x2b,
      0xfa,
      0x0e
    ] => Some((
      210,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa9, 0x8c, 0x71, 0x4c, 0x20, 0x94, 0x2b, 0x35, 0xac, 0x6d, 0x0c, 0xea, 0x64, 0x68, 0xce, 0xe6, 0xb3, 0x0f,
            0x68, 0x14, 0xc9, 0x67, 0x2f, 0x60, 0x09, 0x17, 0x9e, 0xdf, 0x3e, 0x20, 0x26, 0x31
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
      0x5c,
      0x6a,
      0x22,
      0xf3,
      0x9b,
      0xd8,
      0x7b,
      0x70,
      0xa6,
      0xec,
      0xc0,
      0x94,
      0x9f,
      0xa4,
      0x1c,
      0x71
    ] => Some((
      211,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x72, 0x31, 0x36, 0x5d, 0x93, 0x7a, 0x93, 0x81, 0xfb, 0xfb, 0x36, 0xc7, 0x01, 0xee, 0xf0, 0x9c, 0x20, 0x57,
            0x25, 0xe1, 0xe8, 0x0a, 0x4a, 0x53, 0x83, 0xcb, 0x83, 0xba, 0xb0, 0x2e, 0x82, 0xcb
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
      0xec,
      0x87,
      0xc4,
      0xcf,
      0x61,
      0x20,
      0x83,
      0x1b,
      0xf1,
      0xc3,
      0x83,
      0xb2,
      0xaf,
      0x9c,
      0x37
    ] => Some((
      212,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x65, 0x72, 0x9d, 0x33, 0xee, 0xf3, 0xdd, 0xd1, 0x53, 0x1b, 0xaa, 0xfd, 0x05, 0x5a, 0xbc, 0x0b, 0x9d, 0xa1,
            0xf3, 0x40, 0x3f, 0xbe, 0x7a, 0xc5, 0xef, 0x0c, 0xbe, 0x78, 0xfc, 0x42, 0xd7, 0x2d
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
      0x62,
      0x1d,
      0x6a,
      0x4b,
      0x9c,
      0x04,
      0xe9,
      0x66,
      0x65,
      0x95,
      0x66,
      0x5a,
      0x35,
      0x8a,
      0xbb,
      0x28
    ] => Some((
      213,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9c, 0xa7, 0xa8, 0x2b, 0x0f, 0x8c, 0x5f, 0x15, 0xba, 0x1d, 0x1f, 0x12, 0x34, 0x5b, 0x63, 0x66, 0xd6, 0x47,
            0xd7, 0x0b, 0x32, 0x94, 0x2e, 0x37, 0xba, 0xec, 0xf1, 0x7b, 0x18, 0xd1, 0x52, 0x15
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
      0x88,
      0x02,
      0xb9,
      0x29,
      0xd9,
      0xe2,
      0xa8,
      0x4e,
      0x9f,
      0xa5,
      0x7d,
      0x20,
      0xbf,
      0xb6,
      0xc0,
      0x21
    ] => Some((
      214,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4b, 0x74, 0x58, 0x24, 0xc5, 0x62, 0x20, 0xfd, 0xe3, 0x19, 0x67, 0x7b, 0x76, 0x43, 0x36, 0xc7, 0xbd, 0x1c,
            0x5c, 0x45, 0x88, 0x38, 0x8c, 0xc1, 0x23, 0x57, 0x3c, 0xad, 0x8e, 0xa5, 0x2d, 0xba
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
      0x70,
      0x70,
      0xc1,
      0xbc,
      0x57,
      0xbf,
      0x40,
      0xdb,
      0xac,
      0xdc,
      0xd2,
      0x49,
      0x19,
      0x43,
      0x38,
      0xbc
    ] => Some((
      215,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4b, 0xb9, 0xe0, 0x2c, 0x98, 0x0f, 0x3d, 0x5a, 0xe6, 0xe0, 0xb0, 0x6a, 0x79, 0x11, 0x5d, 0xa3, 0x74, 0x5d,
            0x36, 0x0e, 0x24, 0x38, 0xda, 0x95, 0xda, 0xaf, 0x93, 0xbe, 0xd4, 0x4e, 0x3f, 0xa7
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
      0x4e,
      0x1e,
      0x91,
      0xc7,
      0x18,
      0x0b,
      0x38,
      0xab,
      0x39,
      0xd7,
      0x7d,
      0x42,
      0xf3,
      0x48,
      0x5c,
      0xda
    ] => Some((
      216,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfb, 0x60, 0x8d, 0xe6, 0xf6, 0x73, 0xe7, 0x1f, 0xe8, 0xaa, 0xd8, 0xce, 0x91, 0xa9, 0xbd, 0x01, 0x00, 0xb0,
            0x0d, 0x29, 0xe6, 0x70, 0x1c, 0x97, 0x28, 0xaf, 0x70, 0xab, 0xa7, 0x13, 0xdb, 0x1e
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
      0x6e,
      0x29,
      0x49,
      0x44,
      0x53,
      0x36,
      0xd7,
      0x69,
      0xc8,
      0x53,
      0x78,
      0x1e,
      0x31,
      0x0b,
      0x5a,
      0x48
    ] => Some((
      217,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf6, 0xe1, 0x59, 0x0c, 0x0f, 0xc5, 0x33, 0x48, 0xa8, 0x71, 0x90, 0xbf, 0x08, 0x33, 0x8e, 0xb3, 0xee, 0x5f,
            0x9e, 0x58, 0x58, 0xc3, 0xbf, 0x20, 0xc9, 0x68, 0x13, 0x3d, 0x27, 0xb8, 0xf3, 0x48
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
      0xd3,
      0xba,
      0x78,
      0x69,
      0x02,
      0x2b,
      0x98,
      0xe4,
      0xa4,
      0x3d,
      0x85,
      0x30,
      0x23,
      0x0a,
      0xd1,
      0x90
    ] => Some((
      218,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1d, 0xa9, 0x2f, 0xad, 0x67, 0x30, 0xe7, 0xf9, 0x03, 0x71, 0x1e, 0xbc, 0x48, 0xe9, 0x32, 0x1e, 0x75, 0x48,
            0xe8, 0x4b, 0xe9, 0xfa, 0xa6, 0xa0, 0xff, 0x4a, 0x07, 0x16, 0x3c, 0xdc, 0x35, 0xf5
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
      0x50,
      0x3c,
      0x24,
      0x48,
      0x05,
      0x2b,
      0x86,
      0x7d,
      0x54,
      0x9d,
      0x65,
      0xa0,
      0x05,
      0x83,
      0xd3,
      0x79
    ] => Some((
      219,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4c, 0x32, 0x4c, 0x19, 0x23, 0x64, 0xc6, 0x33, 0xfb, 0x83, 0x04, 0xcb, 0x6d, 0x2d, 0xb5, 0xeb, 0xb0, 0x32,
            0x91, 0xbb, 0xfc, 0x37, 0xe9, 0x23, 0xe7, 0x2a, 0x0a, 0x47, 0xe6, 0x97, 0x37, 0x84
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
      0xc8,
      0xa3,
      0xb7,
      0x94,
      0x00,
      0xed,
      0x26,
      0xf5,
      0xd8,
      0xb4,
      0xb4,
      0xff,
      0x98,
      0xdf,
      0x16,
      0x98
    ] => Some((
      220,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6d, 0xa3, 0x42, 0xd0, 0x13, 0xd9, 0x9d, 0x15, 0xd1, 0x10, 0xb5, 0x55, 0x9a, 0x6a, 0xb6, 0xbb, 0x75, 0xed,
            0x34, 0xf5, 0x68, 0xd9, 0x4f, 0x9d, 0x56, 0xe2, 0x6a, 0xb2, 0xf6, 0x8e, 0x58, 0xba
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
      0xe0,
      0xf9,
      0xf5,
      0xa3,
      0xc8,
      0xf2,
      0x20,
      0x16,
      0x9e,
      0x4a,
      0x8d,
      0xa4,
      0x9b,
      0xde,
      0xf9,
      0x13
    ] => Some((
      221,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x34, 0xef, 0xf9, 0x13, 0x58, 0x0c, 0x95, 0xb2, 0xff, 0xac, 0x47, 0xb2, 0x8c, 0x38, 0x64, 0x0f, 0x01, 0x14,
            0xed, 0x96, 0x54, 0x16, 0x7b, 0x0f, 0x92, 0x71, 0x44, 0x0d, 0xbc, 0xeb, 0x50, 0x14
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
      0xc9,
      0xdb,
      0xb0,
      0x7b,
      0x15,
      0x0c,
      0x95,
      0x07,
      0x20,
      0x0b,
      0x72,
      0xa1,
      0xd9,
      0xed,
      0x43,
      0xc1
    ] => Some((
      222,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9b, 0x6e, 0x1b, 0x60, 0x92, 0x64, 0xab, 0x1b, 0x01, 0x03, 0xe5, 0x34, 0x87, 0x99, 0xec, 0x9d, 0x22, 0xd6,
            0x6e, 0x86, 0x4c, 0x19, 0x14, 0xf7, 0x55, 0x93, 0x38, 0x07, 0xca, 0xc4, 0xd8, 0x9f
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
      0x31,
      0x4a,
      0x91,
      0x0e,
      0xce,
      0x0d,
      0x7d,
      0x66,
      0xf2,
      0x43,
      0x55,
      0x65,
      0x2e,
      0x79,
      0xa3,
      0x69
    ] => Some((
      223,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbd, 0x37, 0x09, 0x61, 0x38, 0x50, 0xd8, 0xa7, 0xfe, 0x51, 0x2a, 0x17, 0xcb, 0x40, 0x52, 0x46, 0x2b, 0x76,
            0x49, 0xe0, 0xaf, 0x0d, 0xa4, 0xd4, 0x4b, 0x93, 0x46, 0x0e, 0x72, 0x13, 0xa2, 0x6d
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
    192 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventGPoseController::toggle_motion_freeze_6e36ae93c1(
        receiver as *mut crate::native::client::game::event::EventGPoseController,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    193 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::cancel_by_player_movement_cecb24052e(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context,
        (check_bool(args, 0)?) as u8,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    194 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::cancel_interaction_310b3f848d(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    195 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::dtor_bd928eb6b2(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    196 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::end_event_bfeaaf56ec(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context,
        (check_bool(args, 0)?) as u8,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    197 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::enter_event_e3b0f08090(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::object::GameObject,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    198 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::get_description_515cc8d4b7(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    199 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::get_director_todos_cdc620da75(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    200 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::get_event_item_id_acf0b23d40(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    201 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::get_massive_pc_content_todos_6357cdc396(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    202 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::get_nameplate_icon_for_object_666a64aa0f(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::object::GameObject
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    203 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::get_recommended_level_bdd834f669(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    204 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::get_relief_text_670a46a189(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    205 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::get_time_remaining_33957d9013(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    206 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::get_title_72c28d68fa(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    207 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::handle_menu_result_2fee96bcb2(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    208 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::handle_start_or_end_command_0833d91ae1(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    209 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::has_timer_51b405fc7c(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    210 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::is_active_8e175ef40d(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::object::GameObject
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    211 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::process_action_timeline_callback_5c6a22f39b(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::character::Character,
        (check(args, 1, 3, 16)?) as u16,
        (check(args, 2, 7, 64)?) as u64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    212 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::process_director_update_efec87c4cf(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context,
        (check(args, 0, 11, 8)?) as *mut u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    213 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::process_enter_territory_621d6a4b9c(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    214 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::process_event_scene_task_8802b929d9(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    215 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::process_event_specific_director_update_7070c1bc57(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 5, 32)?) as u32,
        (check(args, 3, 5, 32)?) as u32,
        (check(args, 4, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    216 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::process_format_string_callback_4e1e91c718(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context,
        (check_bool(args, 0)?) as u8,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 2, 7, 64)?) as u64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    217 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::process_yield_6e29494453(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context,
        (check(args, 0, 4, 16)?) as i16,
        (check(args, 1, 1, 8)?) as u8,
        (check(args, 2, 11, 8)?) as *mut i32,
        (check(args, 3, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    218 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::queue_action_timeline_callback_d3ba786902(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::character::Character,
        (check(args, 1, 3, 16)?) as u16,
        (check(args, 2, 7, 64)?) as u64
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    219 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::queue_format_string_callback_503c244805(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 1, 11, 8)?)
          as *mut crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter,
        (check(args, 2, 7, 64)?) as u64
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    220 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::reset_state_c8a3b79400(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::object::GameObject
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    221 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::should_dismiss_ornament_e0f9f5a3c8(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    222 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::update_shared_timeline_state_c9dbb07b15(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::object::GameObject,
        (check(args, 1, 3, 16)?) as u16,
        (check(args, 2, 3, 16)?) as u16,
        (check(args, 3, 7, 64)?) as u64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    223 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::event::EventHandler::update_targetable_status_314a910ece(
        receiver as *mut crate::native::client::game::event::EventHandler,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
