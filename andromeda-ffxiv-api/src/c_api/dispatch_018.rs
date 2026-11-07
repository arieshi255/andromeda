use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x24,
      0xb6,
      0xb1,
      0xb5,
      0xc2,
      0xa0,
      0x16,
      0x30,
      0x17,
      0x3b,
      0x70,
      0x3c,
      0x6c,
      0x2c,
      0x37,
      0x52
    ] => Some((
      576,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xce, 0xd0, 0xb4, 0x8a, 0x35, 0x55, 0x99, 0x39, 0x67, 0x79, 0xcc, 0x5c, 0xe0, 0x6b, 0xdf, 0xe4, 0x5a, 0xb5,
            0xde, 0xc0, 0x26, 0xc4, 0x0d, 0x12, 0xf4, 0xaf, 0xf2, 0x6c, 0x49, 0xfe, 0xa3, 0x58
          ]
        },
        argument_count: 1,
        result_kind: 3,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xb2,
      0xf1,
      0xce,
      0x00,
      0x3d,
      0x20,
      0x1f,
      0xc4,
      0x98,
      0x16,
      0xe6,
      0xb8,
      0x65,
      0x1c,
      0x86,
      0x9c
    ] => Some((
      577,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x59, 0xf0, 0x6a, 0x66, 0x00, 0x0c, 0xbd, 0x9a, 0x0f, 0x23, 0x51, 0x79, 0x7c, 0x6e, 0x2c, 0x41, 0xf1, 0x6b,
            0x1a, 0x1f, 0x40, 0x0d, 0x5b, 0x58, 0x3c, 0x17, 0xc5, 0x65, 0x7d, 0xb7, 0xc3, 0xa5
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
      0x97,
      0x3e,
      0x06,
      0x82,
      0x23,
      0x93,
      0x30,
      0xc0,
      0x05,
      0x44,
      0xf6,
      0xba,
      0xe6,
      0x8b,
      0xdb
    ] => Some((
      578,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbb, 0x27, 0xdc, 0x1f, 0x37, 0x69, 0xa8, 0x99, 0xd3, 0xb4, 0xe7, 0xe1, 0x30, 0x13, 0x11, 0x4e, 0x8d, 0xad,
            0x5f, 0x6a, 0x4d, 0x14, 0x4c, 0x39, 0xc5, 0xc8, 0xc4, 0xab, 0xe9, 0x93, 0x3a, 0x5b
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
      0xa2,
      0x0a,
      0x4a,
      0xf2,
      0xfd,
      0x13,
      0xd9,
      0x91,
      0xb2,
      0x5a,
      0x3c,
      0x85,
      0x47,
      0xd3,
      0xcc,
      0x1e
    ] => Some((
      579,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x78, 0xbe, 0xc9, 0x94, 0xbd, 0x27, 0x6e, 0x3e, 0x8f, 0x21, 0x78, 0x89, 0xd6, 0x61, 0xc3, 0x35, 0x1f, 0x0d,
            0xf3, 0x67, 0x3c, 0xb8, 0xc3, 0xd8, 0xa3, 0x56, 0xec, 0x32, 0x8a, 0xe6, 0xb2, 0x87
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
      0xcd,
      0x74,
      0x7c,
      0xcd,
      0xf5,
      0xb8,
      0x5a,
      0x64,
      0xc7,
      0x9c,
      0xd2,
      0xec,
      0xcb,
      0x4b,
      0x68,
      0x0a
    ] => Some((
      580,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc5, 0xf6, 0x87, 0xdb, 0x17, 0x8c, 0x65, 0xdf, 0xf3, 0x80, 0x7b, 0x1e, 0x73, 0xba, 0xde, 0x19, 0xc0, 0x46,
            0xe4, 0x99, 0x63, 0x46, 0xfb, 0x39, 0xb5, 0x89, 0xcf, 0xe8, 0xea, 0x63, 0x8b, 0x60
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
      0xe4,
      0x59,
      0x00,
      0x0d,
      0x98,
      0x7c,
      0x9e,
      0xb4,
      0x0a,
      0xcb,
      0xa1,
      0x64,
      0x73,
      0x0e,
      0x8b,
      0xc5
    ] => Some((
      581,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x34, 0x30, 0x6b, 0xbe, 0xfc, 0xa8, 0x70, 0xe3, 0xa6, 0xbb, 0xd1, 0x50, 0x6b, 0xc5, 0xc3, 0xce, 0x00, 0x0f,
            0xe5, 0xfb, 0xa0, 0x19, 0xef, 0x25, 0x4a, 0x3f, 0xf3, 0xca, 0x28, 0xf4, 0xe8, 0x92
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
      0x83,
      0x0f,
      0xd5,
      0x57,
      0x9e,
      0xc2,
      0x29,
      0x63,
      0x5f,
      0x4f,
      0x29,
      0x96,
      0x35,
      0x09,
      0x2b,
      0x3b
    ] => Some((
      582,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x95, 0xc4, 0x5b, 0x31, 0xcc, 0x9c, 0x51, 0xb6, 0x0b, 0x1c, 0x29, 0xd3, 0x64, 0x85, 0x51, 0x00, 0xe0, 0xe0,
            0x47, 0x9c, 0xf7, 0x3d, 0xd0, 0x95, 0x8d, 0x9d, 0xcb, 0x28, 0x18, 0x06, 0x40, 0xa5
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
      0xb4,
      0x18,
      0xec,
      0xee,
      0x22,
      0x6c,
      0x1b,
      0x01,
      0x4e,
      0x61,
      0x00,
      0x2c,
      0xa9,
      0x74,
      0x8e,
      0xb8
    ] => Some((
      583,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8d, 0x52, 0xc4, 0xf9, 0xac, 0x1c, 0x4b, 0xbe, 0xb9, 0x64, 0x93, 0x14, 0xc3, 0x0d, 0x2f, 0x56, 0x21, 0xa2,
            0xb7, 0xeb, 0xee, 0x2d, 0x9b, 0x72, 0x3a, 0xa1, 0x37, 0x75, 0xf4, 0x60, 0xcf, 0x44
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
      0x07,
      0xfb,
      0xea,
      0x23,
      0x29,
      0xaf,
      0x42,
      0xbf,
      0x88,
      0xed,
      0xdf,
      0xe4,
      0x96,
      0x69,
      0x48,
      0xcd
    ] => Some((
      584,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1c, 0x8e, 0x4a, 0x65, 0x13, 0xcf, 0x2a, 0xcd, 0x07, 0xc4, 0x6c, 0xb6, 0x3c, 0xfe, 0x4f, 0x13, 0x42, 0xa5,
            0xc2, 0xf4, 0x64, 0x04, 0xba, 0xb6, 0x07, 0x0b, 0xf3, 0x36, 0x37, 0x72, 0x3f, 0x64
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
      0xc1,
      0xe8,
      0x48,
      0x24,
      0x76,
      0xa3,
      0x0a,
      0x27,
      0xf1,
      0x44,
      0x54,
      0xb7,
      0x8d,
      0x1e,
      0x77,
      0x00
    ] => Some((
      585,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdb, 0x07, 0x72, 0xdf, 0xde, 0xeb, 0x8e, 0x39, 0xc7, 0x2f, 0x66, 0x7f, 0xc5, 0x50, 0x45, 0xb8, 0x8a, 0x8b,
            0x45, 0xa4, 0x9a, 0x5f, 0x58, 0x6f, 0x21, 0xf6, 0x4a, 0xd6, 0xc3, 0x1d, 0xa9, 0x7a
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
      0xd8,
      0xe3,
      0x94,
      0x79,
      0x13,
      0x46,
      0x56,
      0x0d,
      0x3c,
      0x81,
      0x6d,
      0x58,
      0xf2,
      0x5d,
      0x40,
      0xd4
    ] => Some((
      586,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xaa, 0x31, 0x09, 0xa1, 0x9c, 0x51, 0xab, 0x00, 0x41, 0xea, 0x40, 0x5a, 0x84, 0x8a, 0x12, 0x01, 0xf9, 0x73,
            0x90, 0x01, 0xb4, 0xba, 0x50, 0x2a, 0xcd, 0x0c, 0x2b, 0x14, 0x76, 0xb1, 0xfc, 0x86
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
      0x37,
      0xd1,
      0xdc,
      0xd9,
      0x6d,
      0x76,
      0x7a,
      0x2a,
      0x8b,
      0xa5,
      0x9f,
      0xad,
      0xd5,
      0x93,
      0x63
    ] => Some((
      587,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1b, 0xc1, 0x7b, 0x3c, 0xfa, 0x5a, 0x79, 0xbe, 0xae, 0xd1, 0x6a, 0xf6, 0x94, 0xa7, 0x2d, 0x3f, 0x56, 0x84,
            0xc2, 0x4f, 0x36, 0x85, 0x0d, 0x94, 0xf1, 0xac, 0x18, 0x43, 0x6c, 0xd0, 0x22, 0xcb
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
      0x3f,
      0xc8,
      0xe3,
      0x15,
      0xbc,
      0x3a,
      0xa4,
      0x2a,
      0xed,
      0xa6,
      0x76,
      0x34,
      0x5e,
      0x84,
      0xfd,
      0x13
    ] => Some((
      588,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcd, 0xef, 0xc5, 0x7f, 0x31, 0xd9, 0x4b, 0xe9, 0x08, 0x1f, 0xf3, 0x70, 0xed, 0x24, 0x39, 0xa8, 0x49, 0xea,
            0x94, 0x58, 0x91, 0x1b, 0x9a, 0xd2, 0x14, 0xfb, 0x94, 0x5d, 0x16, 0x7d, 0xbb, 0x20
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
      0x05,
      0x2c,
      0x86,
      0x14,
      0xce,
      0x59,
      0xde,
      0x35,
      0x22,
      0x0d,
      0x05,
      0x16,
      0xe4,
      0x23,
      0xaf,
      0x25
    ] => Some((
      589,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1d, 0x6d, 0xb1, 0xfc, 0xa8, 0x53, 0x2a, 0xd5, 0x18, 0x8e, 0x4c, 0x33, 0x66, 0x11, 0xca, 0x6f, 0x6a, 0xda,
            0xb2, 0x39, 0x3b, 0x1d, 0xb0, 0x46, 0x65, 0x24, 0x78, 0x7f, 0x27, 0x22, 0x4b, 0x0e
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
      0x1f,
      0x17,
      0x38,
      0x84,
      0xbe,
      0x01,
      0xfd,
      0xd2,
      0x14,
      0x1d,
      0xaa,
      0x5f,
      0x5e,
      0xbe,
      0x13,
      0x85
    ] => Some((
      590,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x93, 0x75, 0xaf, 0xac, 0xdb, 0xa6, 0x7b, 0x31, 0x0d, 0x04, 0x5f, 0x6b, 0x52, 0x96, 0xb7, 0xf1, 0xbb, 0xae,
            0x45, 0x61, 0x6d, 0x7c, 0xd5, 0x64, 0xe4, 0x92, 0xf3, 0xe8, 0x02, 0xdc, 0x2d, 0x51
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
      0x94,
      0x7e,
      0xb5,
      0x08,
      0x89,
      0xa7,
      0x16,
      0x8e,
      0xd2,
      0x33,
      0x14,
      0x3a,
      0x1f,
      0x3f,
      0x92,
      0x77
    ] => Some((
      591,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xae, 0x36, 0x71, 0x07, 0x3c, 0x4d, 0xfc, 0xf4, 0xf0, 0x19, 0xf9, 0x41, 0xbc, 0x21, 0xa2, 0x18, 0xa6, 0x3c,
            0xd2, 0x70, 0xd2, 0x00, 0x04, 0x6a, 0x32, 0xcd, 0xaf, 0x86, 0x3a, 0xbe, 0x9e, 0x6b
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
      0x65,
      0xa7,
      0x74,
      0x9a,
      0x23,
      0xb2,
      0x4b,
      0x09,
      0x22,
      0x7a,
      0x19,
      0xbe,
      0x5f,
      0x62,
      0x8e,
      0x87
    ] => Some((
      592,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x75, 0x46, 0x13, 0x78, 0xea, 0xae, 0x63, 0x65, 0x19, 0xdc, 0x66, 0x7e, 0x6c, 0x56, 0x37, 0x34, 0xae, 0x34,
            0x7a, 0xcf, 0x90, 0x47, 0x17, 0x08, 0x18, 0x08, 0x6a, 0xf4, 0x8e, 0xd6, 0x13, 0xfa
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
      0x06,
      0x3d,
      0x61,
      0x45,
      0x3d,
      0x7a,
      0x0a,
      0x17,
      0xc5,
      0xfc,
      0x49,
      0xed,
      0x35,
      0x22,
      0x3d,
      0x84
    ] => Some((
      593,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe5, 0x53, 0x46, 0xca, 0x42, 0xf9, 0xcb, 0xe8, 0x93, 0xca, 0x59, 0x83, 0x90, 0x13, 0x5b, 0x45, 0x03, 0x36,
            0x88, 0x86, 0x79, 0x30, 0x03, 0xf9, 0x2a, 0xd0, 0x31, 0xcc, 0xe5, 0x6e, 0xbe, 0x1a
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
      0xfc,
      0xb6,
      0xf7,
      0x2b,
      0x88,
      0xdb,
      0x8d,
      0xa7,
      0x04,
      0x43,
      0xf3,
      0x68,
      0xe7,
      0x8d,
      0xec,
      0x79
    ] => Some((
      594,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe6, 0x62, 0xa4, 0xa1, 0xb9, 0x67, 0x2a, 0xe0, 0x6c, 0xa6, 0xf9, 0x3f, 0x50, 0x5c, 0xca, 0x2a, 0xbb, 0x4c,
            0x57, 0xfb, 0xbf, 0x88, 0x64, 0x71, 0x4d, 0x9e, 0x2c, 0x22, 0xd3, 0xeb, 0xc2, 0x57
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
      0xb9,
      0x75,
      0x96,
      0x62,
      0x31,
      0x55,
      0xe0,
      0x34,
      0xc0,
      0x89,
      0xfc,
      0xf0,
      0x97,
      0x20,
      0x4c,
      0x1b
    ] => Some((
      595,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xce, 0xff, 0x06, 0xc1, 0x80, 0x77, 0x4f, 0xec, 0xad, 0x18, 0x69, 0xec, 0x93, 0x2b, 0x0f, 0x53, 0xd8, 0xc6,
            0x6a, 0x6f, 0x99, 0xae, 0x99, 0xb3, 0xc6, 0xc8, 0xe0, 0x78, 0x29, 0x3f, 0x5d, 0xca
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
      0x84,
      0xac,
      0x59,
      0xb9,
      0x75,
      0xb5,
      0x0c,
      0x93,
      0x1a,
      0x6b,
      0x7d,
      0xc0,
      0x6e,
      0x2c,
      0x01,
      0x1b
    ] => Some((
      596,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x69, 0xcd, 0xf9, 0xac, 0x8e, 0xfa, 0x54, 0xb7, 0xb2, 0x88, 0x99, 0x4a, 0x87, 0x57, 0x4a, 0x85, 0x88, 0xdd,
            0xe8, 0xb5, 0x49, 0x1c, 0x72, 0x51, 0x7b, 0x4e, 0xa5, 0x05, 0x0d, 0x3b, 0x41, 0xc5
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
      0x5f,
      0xa7,
      0x99,
      0x53,
      0x00,
      0x3f,
      0xb7,
      0xd8,
      0x43,
      0x5a,
      0xde,
      0x97,
      0xaf,
      0x38,
      0x2f
    ] => Some((
      597,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x59, 0xd3, 0x13, 0xee, 0x14, 0x7b, 0x16, 0x5e, 0x56, 0xd2, 0x86, 0x97, 0x08, 0xff, 0x2c, 0xbf, 0x33, 0xba,
            0x0e, 0xe3, 0xd9, 0x0c, 0x41, 0xa8, 0xf6, 0x38, 0x22, 0x55, 0x92, 0x20, 0x05, 0xaf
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
      0xa9,
      0xd4,
      0x54,
      0x0b,
      0xea,
      0x59,
      0x37,
      0xad,
      0xbb,
      0xac,
      0x70,
      0x55,
      0x3b,
      0x6a,
      0xe9,
      0xe5
    ] => Some((
      598,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc1, 0xb3, 0xae, 0xb5, 0x76, 0xc1, 0x49, 0x1d, 0x06, 0x5a, 0xaf, 0xab, 0x3c, 0xd5, 0x61, 0x7b, 0x10, 0x0c,
            0x94, 0x0a, 0xd5, 0x3f, 0xad, 0xb9, 0x9e, 0xc5, 0xb9, 0xcf, 0x53, 0xc5, 0xc6, 0x82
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
      0x05,
      0x62,
      0x09,
      0x31,
      0xf6,
      0x36,
      0x12,
      0x4c,
      0x3b,
      0x43,
      0x90,
      0x1c,
      0x2c,
      0xb5,
      0x3f,
      0x86
    ] => Some((
      599,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc9, 0xe8, 0x4e, 0x6f, 0xe6, 0x2c, 0x81, 0xe2, 0x4c, 0x05, 0x14, 0xa4, 0x83, 0x47, 0xfa, 0x69, 0x49, 0xcc,
            0x67, 0x26, 0xd5, 0x38, 0x02, 0x51, 0x76, 0x54, 0x85, 0xf9, 0x14, 0xb0, 0x2d, 0x8e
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
      0xc1,
      0x7b,
      0x66,
      0x85,
      0xd6,
      0x24,
      0xc2,
      0xf0,
      0x6a,
      0xaa,
      0xc6,
      0x1a,
      0x71,
      0x84,
      0xe6,
      0x43
    ] => Some((
      600,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe1, 0x69, 0x11, 0xe8, 0x67, 0x39, 0x6b, 0x2d, 0x71, 0xb1, 0xf9, 0x40, 0x76, 0xab, 0x90, 0x38, 0xba, 0x52,
            0x3d, 0xe5, 0x35, 0x79, 0xfb, 0x87, 0xee, 0x14, 0xee, 0x9d, 0xa5, 0x8d, 0x8f, 0x97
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
      0x71,
      0xc7,
      0x26,
      0x57,
      0x77,
      0x6b,
      0x43,
      0x5c,
      0x9a,
      0x1b,
      0x73,
      0xda,
      0xf1,
      0x6e,
      0xfb,
      0x1c
    ] => Some((
      601,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x24, 0x09, 0x41, 0x50, 0x9b, 0x41, 0x1a, 0x8e, 0x6e, 0x6c, 0x8c, 0x42, 0xc7, 0xc4, 0xcc, 0x8e, 0xb1, 0x76,
            0xb7, 0x88, 0x77, 0x6d, 0x5a, 0xbd, 0x50, 0x7e, 0x68, 0x7b, 0x40, 0x18, 0xe5, 0xb7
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
      0x53,
      0x1c,
      0x2b,
      0xf0,
      0xd9,
      0x67,
      0x16,
      0x75,
      0x44,
      0x95,
      0xfa,
      0x01,
      0x35,
      0x9e,
      0x34,
      0xcb
    ] => Some((
      602,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x05, 0x81, 0x1e, 0x26, 0xe1, 0x4c, 0x95, 0x25, 0xe9, 0x04, 0xeb, 0x23, 0x54, 0xfa, 0xf9, 0x78, 0x0b, 0xa6,
            0x89, 0xa3, 0x72, 0x7f, 0x32, 0x9d, 0x8f, 0x40, 0x2b, 0x32, 0x30, 0x38, 0xb7, 0x62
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
      0x54,
      0xb2,
      0x2a,
      0x67,
      0x47,
      0x5a,
      0xef,
      0x19,
      0x45,
      0x72,
      0x9f,
      0xb2,
      0x0a,
      0x6f,
      0x86,
      0xe1
    ] => Some((
      603,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7c, 0x09, 0x28, 0xb1, 0x7a, 0x08, 0x1b, 0x77, 0x88, 0x82, 0xf1, 0x98, 0x01, 0xe7, 0x94, 0xf6, 0xbd, 0x9b,
            0xe2, 0x79, 0xd0, 0x57, 0x90, 0x37, 0x16, 0xa0, 0x53, 0xda, 0xaa, 0x1e, 0x2a, 0x6c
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
      0xa6,
      0x8e,
      0xc8,
      0x9f,
      0xe8,
      0x40,
      0xb7,
      0xc3,
      0x5e,
      0xf8,
      0x67,
      0x96,
      0x46,
      0x15,
      0xd7,
      0x93
    ] => Some((
      604,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe4, 0x52, 0x47, 0xb8, 0x7b, 0x2d, 0x1e, 0x34, 0x32, 0x01, 0xdb, 0xf4, 0x69, 0x54, 0xfb, 0xa5, 0xc1, 0x5b,
            0x5c, 0x0b, 0xc9, 0xd5, 0xab, 0x35, 0x25, 0xfa, 0x1d, 0x3a, 0x88, 0xef, 0x0c, 0x8c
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
      0x12,
      0x34,
      0x91,
      0x60,
      0x0a,
      0x89,
      0x65,
      0x56,
      0xd2,
      0x0b,
      0xd7,
      0xd1,
      0xb7,
      0x73,
      0x08,
      0x41
    ] => Some((
      605,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x77, 0x53, 0xde, 0x42, 0x66, 0xbc, 0x03, 0x1d, 0x01, 0xfd, 0x2e, 0x8c, 0xeb, 0x6e, 0xaf, 0xbf, 0x3f, 0xbd,
            0x00, 0x03, 0x57, 0xe2, 0xde, 0xad, 0xa0, 0x3e, 0x08, 0xd9, 0x62, 0xf9, 0x9e, 0xb1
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
      0x64,
      0x79,
      0xcc,
      0xc8,
      0x24,
      0x59,
      0xf1,
      0x0e,
      0xf4,
      0x34,
      0x10,
      0xaf,
      0x9b,
      0x74,
      0xfe,
      0xcc
    ] => Some((
      606,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xed, 0x47, 0x39, 0x16, 0x5f, 0x97, 0xef, 0x02, 0x29, 0x84, 0xec, 0x40, 0xec, 0x75, 0xa3, 0x5f, 0xbf, 0xe6,
            0xd9, 0x9e, 0x95, 0x68, 0xd0, 0x35, 0x7a, 0x6d, 0x4f, 0xeb, 0x0d, 0xd2, 0x86, 0x6e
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
      0x83,
      0x67,
      0x28,
      0x2a,
      0x27,
      0xe1,
      0x5e,
      0x4f,
      0xec,
      0x37,
      0xc2,
      0x82,
      0x9f,
      0x49,
      0xac,
      0xff
    ] => Some((
      607,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xca, 0xf7, 0xd9, 0xf0, 0x5f, 0xee, 0x81, 0xe7, 0xfa, 0x72, 0xc8, 0x11, 0x11, 0x6f, 0x2b, 0x44, 0xd5, 0xc5,
            0xf8, 0x94, 0x5b, 0x07, 0x79, 0x0f, 0x32, 0x17, 0x29, 0xee, 0x82, 0xf8, 0x35, 0x88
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
    576 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::Achievement::get_history_entry_24b6b1b5c2(
        receiver as *mut crate::native::client::game::ui::Achievement,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(3, result as u64))
      .map_err(status)
    }
    577 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::ui::Achievement::instance_b2f1ce003d(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    578 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::Achievement::is_complete_0a973e0682(
        receiver as *mut crate::native::client::game::ui::Achievement,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    579 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::Achievement::is_item_barter_warning_achievement_complete_a20a4af2fd(
        receiver as *mut crate::native::client::game::ui::Achievement,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    580 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::Achievement::merge_item_barter_warning_completed_achievements_cd747ccdf5(
        receiver as *mut crate::native::client::game::ui::Achievement,
        context,
        (check(args, 0, 11, 8)?) as *mut u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    581 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::Achievement::receive_achievement_progress_e459000d98(
        receiver as *mut crate::native::client::game::ui::Achievement,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    582 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::Achievement::request_achievement_progress_830fd5579e(
        receiver as *mut crate::native::client::game::ui::Achievement,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    583 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::Achievement::request_all_near_completion_achievements_b418ecee22(
        receiver as *mut crate::native::client::game::ui::Achievement,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    584 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::Achievement::request_completed_achievements_07fbea2329(
        receiver as *mut crate::native::client::game::ui::Achievement,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    585 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::Achievement::request_fate_progress_tab_c1e8482476(
        receiver as *mut crate::native::client::game::ui::Achievement,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    586 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::Achievement::reset_login_near_completion_achievements_d8e3947913(
        receiver as *mut crate::native::client::game::ui::Achievement,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    587 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::Achievement::set_achievement_completed_a337d1dcd9(
        receiver as *mut crate::native::client::game::ui::Achievement,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    588 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::AutoAttackState::get_3fc8e315bc(
        receiver as *mut crate::native::client::game::ui::AutoAttackState,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    589 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::AutoAttackState::on_actor_control_052c8614ce(
        receiver as *mut crate::native::client::game::ui::AutoAttackState,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    590 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::AutoAttackState::set_1f173884be(
        receiver as *mut crate::native::client::game::ui::AutoAttackState,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    591 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::AutoAttackState::set_impl_947eb50889(
        receiver as *mut crate::native::client::game::ui::AutoAttackState,
        context,
        (check_bool(args, 0)?) as u8,
        (check_bool(args, 1)?) as u8,
        (check_bool(args, 2)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    592 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::Cabinet::is_item_in_cabinet_65a7749a23(
        receiver as *mut crate::native::client::game::ui::Cabinet,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    593 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::Cabinet::store_cabinet_item_063d61453d(
        receiver as *mut crate::native::client::game::ui::Cabinet,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    594 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::Cabinet::withdraw_cabinet_item_fcb6f72b88(
        receiver as *mut crate::native::client::game::ui::Cabinet,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    595 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::CharaCard::handle_current_chara_card_data_packet_b975966231(
        receiver as *mut crate::native::client::game::ui::CharaCard,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::network::CharaCardPacket
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    596 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::game::ui::CharaCard::instance_84ac59b975(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    597 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::CharaCard::request_chara_card_for_content_id_db5fa79953(
        receiver as *mut crate::native::client::game::ui::CharaCard,
        context,
        (check(args, 0, 7, 64)?) as u64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    598 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::CharaCard::request_chara_card_for_game_object_a9d4540bea(
        receiver as *mut crate::native::client::game::ui::CharaCard,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::object::GameObject
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    599 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::CharaCard::request_chara_card_update_05620931f6(
        receiver as *mut crate::native::client::game::ui::CharaCard,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    600 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::CompanionInfo::is_buddy_equip_unlocked_c17b6685d6(
        receiver as *mut crate::native::client::game::ui::CompanionInfo,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    601 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::dtor_71c7265777(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    602 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_alliance_party_count_531c2bf0d9(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    603 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_alliance_registration_min_players_54b22a6747(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    604 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_class_job_category_a68ec89fe8(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    605 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_content_close_cycle_123491600a(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    606 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_content_type_icon_6479ccc824(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    607 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::game::ui::ContentInterface::get_content_type_8367282a27(
        receiver as *mut crate::native::client::game::ui::ContentInterface,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
