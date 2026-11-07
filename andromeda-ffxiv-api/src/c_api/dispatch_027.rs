use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xab,
      0x88,
      0x48,
      0x4a,
      0xaf,
      0xd8,
      0xe4,
      0xd5,
      0x69,
      0xfd,
      0x9b,
      0x1b,
      0x75,
      0xb8,
      0x4c,
      0x91
    ] => Some((
      864,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x68, 0x83, 0x8c, 0xac, 0x6b, 0x8a, 0xc2, 0x4c, 0x9d, 0x3a, 0x20, 0x98, 0x84, 0x55, 0xd4, 0x65, 0x44, 0x1e,
            0x3e, 0xd8, 0xb5, 0x02, 0x02, 0x14, 0xcd, 0x5b, 0xca, 0x90, 0xe7, 0x24, 0x94, 0xc7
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
      0xe1,
      0x6b,
      0xe1,
      0x09,
      0xbd,
      0x56,
      0x56,
      0x71,
      0x8c,
      0xae,
      0x38,
      0x92,
      0x14,
      0x0a,
      0x87,
      0x60
    ] => Some((
      865,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5b, 0xb4, 0xda, 0x0b, 0x53, 0xad, 0x37, 0xaa, 0x20, 0xaf, 0xe3, 0x1b, 0xc7, 0xfe, 0x9d, 0x68, 0x1b, 0xf5,
            0x90, 0xde, 0xcf, 0x8f, 0x96, 0x1c, 0xb0, 0xf9, 0x2b, 0xf2, 0x5b, 0x72, 0x86, 0x8f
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
      0x47,
      0x5f,
      0x89,
      0x6d,
      0x6b,
      0xf2,
      0x4c,
      0xeb,
      0x49,
      0x0f,
      0x4b,
      0x1a,
      0x02,
      0xad,
      0x8b,
      0x4f
    ] => Some((
      866,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x99, 0x49, 0xe2, 0xb8, 0x62, 0xc2, 0x79, 0x1d, 0x75, 0x67, 0x6f, 0xe0, 0x49, 0xf2, 0x12, 0xc7, 0x9f, 0xdb,
            0x35, 0xfa, 0x77, 0xea, 0xf5, 0x60, 0x71, 0xb8, 0x2f, 0xd3, 0x46, 0xc1, 0xc8, 0xc2
          ]
        },
        argument_count: 1,
        result_kind: 7,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x13,
      0x6b,
      0xbd,
      0x34,
      0x21,
      0x5f,
      0xaf,
      0xd7,
      0xb1,
      0xce,
      0xa1,
      0x2f,
      0xf7,
      0xef,
      0x1a,
      0xf8
    ] => Some((
      867,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xce, 0xde, 0x4f, 0x9e, 0x37, 0xe6, 0x56, 0xb3, 0x7e, 0x37, 0xc0, 0xd9, 0x86, 0x30, 0x08, 0x6d, 0x8e, 0xb1,
            0x29, 0xf9, 0x1a, 0xdb, 0x65, 0xc4, 0x68, 0x4f, 0x1d, 0xb4, 0x6b, 0x2a, 0xba, 0xa2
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
      0x60,
      0x16,
      0xf0,
      0x22,
      0xe8,
      0x19,
      0x3d,
      0xe8,
      0x27,
      0xdd,
      0x9d,
      0x19,
      0x1a,
      0x55,
      0x86,
      0x49
    ] => Some((
      868,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3b, 0xeb, 0xed, 0x1e, 0x9a, 0x0e, 0x01, 0x77, 0xf7, 0xba, 0x70, 0x6b, 0x0d, 0x8a, 0x9d, 0x6e, 0xa6, 0x59,
            0xaa, 0xd0, 0xed, 0xc3, 0x62, 0x14, 0xf3, 0x8b, 0x16, 0x5c, 0xd3, 0x38, 0x5c, 0x1d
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
      0xb4,
      0x7c,
      0x0d,
      0xa6,
      0xec,
      0x17,
      0xea,
      0xa7,
      0x14,
      0x96,
      0x0e,
      0x22,
      0x6a,
      0x81,
      0x09,
      0x59
    ] => Some((
      869,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4e, 0x6d, 0x14, 0x57, 0x12, 0x7d, 0x70, 0x2b, 0x83, 0x35, 0x54, 0x44, 0x6f, 0x70, 0xd7, 0x6a, 0xa1, 0xce,
            0x09, 0x9f, 0x04, 0x44, 0x46, 0x65, 0xb2, 0xb0, 0x43, 0xd0, 0x92, 0x88, 0x78, 0x2b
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
      0xee,
      0xbf,
      0xc3,
      0x1b,
      0xf1,
      0x0d,
      0x91,
      0xfd,
      0xde,
      0x5a,
      0xbf,
      0x19,
      0x34,
      0x12,
      0xba,
      0x79
    ] => Some((
      870,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x19, 0x73, 0x7f, 0x0c, 0x25, 0xff, 0x42, 0xac, 0x3c, 0x7a, 0x4d, 0xaa, 0x95, 0x15, 0xe6, 0xe7, 0xe7, 0xb8,
            0x66, 0x5d, 0x09, 0x8f, 0x06, 0x36, 0x97, 0xea, 0xd7, 0xfe, 0x7d, 0x2e, 0x10, 0xc9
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
      0xe8,
      0x85,
      0x8f,
      0x72,
      0xb1,
      0x67,
      0x79,
      0xbd,
      0xb4,
      0x3c,
      0x4d,
      0x29,
      0x12,
      0x46,
      0x44,
      0x25
    ] => Some((
      871,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xeb, 0xfc, 0x14, 0x65, 0x95, 0x5c, 0x4e, 0x43, 0x82, 0x28, 0x1a, 0x3b, 0x63, 0xe7, 0xaf, 0x0d, 0x88, 0x91,
            0x60, 0x36, 0x60, 0x04, 0xb4, 0x0d, 0x29, 0xde, 0x7e, 0xe8, 0xa2, 0xe7, 0x8d, 0x66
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
      0x5f,
      0x4c,
      0xe0,
      0x90,
      0xe6,
      0xcb,
      0x3d,
      0xdf,
      0x7e,
      0xb2,
      0xe2,
      0xb8,
      0x00,
      0xbb,
      0x0c,
      0x80
    ] => Some((
      872,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5a, 0xd9, 0x96, 0x94, 0xe3, 0x89, 0x06, 0x4f, 0xad, 0x0b, 0x8c, 0x36, 0x67, 0x54, 0x22, 0x78, 0x2c, 0xdf,
            0x12, 0xd4, 0xcb, 0xd0, 0xf8, 0x94, 0x6d, 0xc1, 0x16, 0x0d, 0xa0, 0xca, 0x97, 0x95
          ]
        },
        argument_count: 7,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x50,
      0x2f,
      0x10,
      0xc1,
      0x1c,
      0xe8,
      0x8d,
      0x0e,
      0xf3,
      0x1e,
      0xe5,
      0xff,
      0xa8,
      0x68,
      0xce,
      0xc7
    ] => Some((
      873,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x39, 0xb9, 0x86, 0x93, 0xec, 0xae, 0xbe, 0x79, 0x7a, 0xfc, 0xc0, 0x12, 0x93, 0x72, 0xdc, 0xb9, 0xa7, 0x9a,
            0x0b, 0xf2, 0x35, 0xc5, 0x8a, 0x19, 0xae, 0x56, 0xde, 0xe6, 0x1d, 0x3e, 0xa5, 0x39
          ]
        },
        argument_count: 2,
        result_kind: 6,
        flags: 1,
        reason: 1,
        marshal_status: AN_STATUS_UNSUPPORTED,
        reserved: 0
      }
    )),
    [
      0x47,
      0x5e,
      0xb5,
      0xa0,
      0xaf,
      0x92,
      0x17,
      0x94,
      0x0c,
      0xc7,
      0xbe,
      0x8f,
      0x2f,
      0x98,
      0x9f,
      0xff
    ] => Some((
      874,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa6, 0xca, 0x57, 0x75, 0xbb, 0xcf, 0x9c, 0xa3, 0x5b, 0x8a, 0xe9, 0xc4, 0x61, 0x1d, 0x12, 0x20, 0x8d, 0xf6,
            0xcd, 0xce, 0x0a, 0x90, 0x4c, 0x7c, 0x78, 0x08, 0x04, 0xae, 0x97, 0xcd, 0xc4, 0x55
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
      0x9a,
      0xf0,
      0xb4,
      0x15,
      0xd1,
      0xbb,
      0x79,
      0x97,
      0xc1,
      0x77,
      0x02,
      0xa0,
      0x5e,
      0x14,
      0xc2
    ] => Some((
      875,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x64, 0xe8, 0xd6, 0x64, 0xaf, 0xff, 0x59, 0x83, 0xf8, 0x89, 0xc8, 0x1e, 0x90, 0x86, 0x2f, 0xee, 0x47, 0x4f,
            0x7c, 0xe7, 0xd1, 0x62, 0xb9, 0x95, 0x8a, 0x13, 0x4b, 0x45, 0x1e, 0xca, 0xa6, 0xa1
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
      0xc0,
      0xd2,
      0x8c,
      0xe4,
      0xcc,
      0x05,
      0x72,
      0xcf,
      0x74,
      0xb9,
      0x38,
      0x19,
      0x0b,
      0xf8,
      0x84,
      0xf5
    ] => Some((
      876,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf9, 0xa3, 0xa2, 0x31, 0x01, 0x7c, 0x54, 0x38, 0x9f, 0xca, 0xbe, 0x4a, 0x59, 0x01, 0xa5, 0xc4, 0x54, 0x3e,
            0xe9, 0xbd, 0xa4, 0xc5, 0x89, 0x11, 0x78, 0x16, 0x2d, 0x79, 0x48, 0x84, 0x46, 0x09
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
      0x1c,
      0x4b,
      0xf8,
      0xfd,
      0x34,
      0xb6,
      0x52,
      0x48,
      0x89,
      0xb0,
      0xad,
      0x14,
      0xac,
      0x55,
      0xe4
    ] => Some((
      877,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4b, 0x1f, 0x3f, 0x1d, 0x2f, 0xc4, 0xd0, 0xa2, 0x06, 0x46, 0x50, 0xdb, 0xa5, 0x4d, 0x71, 0xc6, 0x4f, 0x82,
            0xb6, 0xad, 0x51, 0x85, 0x72, 0x20, 0x47, 0x54, 0xc9, 0x6b, 0x3e, 0x34, 0x20, 0x64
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
      0xeb,
      0x54,
      0x36,
      0x50,
      0x98,
      0xb0,
      0xe6,
      0x7d,
      0x6f,
      0x91,
      0x0f,
      0x73,
      0x0f,
      0x75,
      0x3f,
      0xcd
    ] => Some((
      878,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0d, 0x62, 0x68, 0x85, 0xb5, 0x6f, 0x30, 0x64, 0x06, 0x82, 0x76, 0xed, 0x4a, 0xd5, 0x2a, 0xec, 0xa6, 0x12,
            0x8d, 0xb5, 0x92, 0xdd, 0x76, 0xff, 0x7c, 0x07, 0x6e, 0x75, 0x62, 0xd7, 0xd4, 0x2c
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
      0xda,
      0x8e,
      0xad,
      0x6e,
      0xb5,
      0x06,
      0xcf,
      0xd8,
      0xd6,
      0xbe,
      0x01,
      0xe2,
      0x9d,
      0xd7,
      0xfb,
      0x1e
    ] => Some((
      879,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8b, 0xf6, 0x0e, 0x73, 0x52, 0x30, 0x1a, 0x88, 0x3a, 0x3f, 0x43, 0x51, 0xe2, 0x4d, 0x24, 0x40, 0x3a, 0xf2,
            0xbf, 0x21, 0x75, 0xad, 0x74, 0x8e, 0x1a, 0x42, 0xa8, 0xb3, 0xe3, 0x30, 0x8a, 0x6b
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
      0xa0,
      0x18,
      0x0a,
      0x64,
      0xb7,
      0x82,
      0xa7,
      0x4a,
      0x5b,
      0x45,
      0x7a,
      0xe4,
      0xe2,
      0xe2,
      0x9d,
      0x0c
    ] => Some((
      880,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbd, 0x47, 0xc6, 0x77, 0xa5, 0xf2, 0xf9, 0x69, 0xa3, 0x0f, 0xef, 0xf8, 0x07, 0x3c, 0x71, 0x31, 0x7a, 0xa9,
            0x39, 0xa2, 0xfc, 0xd8, 0x1c, 0x24, 0x80, 0xeb, 0xe5, 0x59, 0x81, 0xc5, 0x91, 0x06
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
      0xf6,
      0xfe,
      0x02,
      0x82,
      0x2b,
      0x83,
      0x95,
      0x92,
      0x8e,
      0x1f,
      0xa7,
      0x1f,
      0x74,
      0x02,
      0x90
    ] => Some((
      881,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6f, 0xe7, 0x52, 0x09, 0x9f, 0x48, 0x7f, 0x13, 0xc3, 0x60, 0x9d, 0x08, 0x47, 0xa4, 0xda, 0x4e, 0x50, 0x47,
            0xc9, 0xdb, 0xa0, 0x74, 0xcf, 0x08, 0xa2, 0x77, 0x09, 0xde, 0xba, 0x3e, 0x27, 0x52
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
      0x6e,
      0x53,
      0xc4,
      0x5d,
      0xbe,
      0x0f,
      0x15,
      0x09,
      0x14,
      0xdb,
      0xb6,
      0x0a,
      0xb2,
      0x8a,
      0x43,
      0xbb
    ] => Some((
      882,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x45, 0x6e, 0xda, 0x53, 0xeb, 0xd9, 0xb6, 0x5a, 0x45, 0x5a, 0xb3, 0xc0, 0xd4, 0x6f, 0xd2, 0xcd, 0x30, 0xf4,
            0x63, 0x97, 0x29, 0xf7, 0xb4, 0xdf, 0x8b, 0x25, 0xc0, 0xcf, 0xa4, 0x9b, 0x6c, 0x4b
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
      0xae,
      0xc1,
      0xc5,
      0x1f,
      0x34,
      0xc9,
      0x69,
      0x4f,
      0xac,
      0x90,
      0x67,
      0x1b,
      0x39,
      0x46,
      0xac,
      0xb5
    ] => Some((
      883,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x48, 0x6a, 0x8c, 0xc6, 0x76, 0xa6, 0x6b, 0x64, 0xee, 0x0e, 0x34, 0xbf, 0x74, 0x31, 0x48, 0x58, 0xfa, 0x96,
            0xcf, 0x6c, 0xb7, 0x32, 0x58, 0x6d, 0x0c, 0xf5, 0xd9, 0x01, 0x85, 0x42, 0x18, 0xec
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
      0x48,
      0x1d,
      0x77,
      0xa0,
      0xb4,
      0x28,
      0x81,
      0x90,
      0x1c,
      0x2c,
      0x7e,
      0x05,
      0x64,
      0x72,
      0x91,
      0x20
    ] => Some((
      884,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1e, 0xac, 0x93, 0x6d, 0x43, 0xdf, 0xde, 0x85, 0xf5, 0x15, 0x3d, 0x90, 0x1e, 0xae, 0x70, 0x1b, 0x40, 0x39,
            0x3b, 0x94, 0xc0, 0x61, 0x96, 0x47, 0x10, 0x2f, 0xc2, 0x72, 0xeb, 0xb6, 0x96, 0x9f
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
      0xee,
      0x4e,
      0xbc,
      0x54,
      0xb6,
      0x72,
      0x27,
      0xbb,
      0xfa,
      0x04,
      0x02,
      0x68,
      0x98,
      0x56,
      0xe4,
      0x23
    ] => Some((
      885,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x77, 0x74, 0x83, 0x37, 0xf9, 0x9a, 0xbf, 0xfd, 0x5c, 0x43, 0xa5, 0x43, 0xb8, 0x8d, 0x5b, 0xa6, 0x8f, 0xe7,
            0xd6, 0x37, 0x1e, 0xce, 0x29, 0x9e, 0x64, 0x0f, 0x58, 0x04, 0xe3, 0x20, 0x79, 0x3b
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
      0x0c,
      0x84,
      0xf0,
      0xf2,
      0xad,
      0x2f,
      0x13,
      0xec,
      0x7f,
      0x8a,
      0x38,
      0xbe,
      0x00,
      0x19,
      0x2a,
      0x9e
    ] => Some((
      886,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1d, 0xfe, 0x1a, 0x40, 0x75, 0x8b, 0x07, 0x93, 0x27, 0x72, 0x59, 0x23, 0xcb, 0xcf, 0x5d, 0x3d, 0xf3, 0xf4,
            0x80, 0x83, 0x96, 0xb7, 0x47, 0x37, 0xa9, 0x5b, 0x18, 0xcc, 0xb1, 0x02, 0x31, 0x14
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
      0xac,
      0xb4,
      0x2f,
      0x38,
      0x3c,
      0x14,
      0x1a,
      0x49,
      0xa4,
      0xbe,
      0x2a,
      0x2a,
      0xbc,
      0xbc,
      0x70,
      0xe7
    ] => Some((
      887,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7d, 0x9a, 0x38, 0x0b, 0xfc, 0xb0, 0x84, 0x04, 0x1a, 0x4c, 0xad, 0x91, 0x9a, 0x46, 0x80, 0x71, 0xa0, 0x02,
            0x6b, 0xd7, 0x05, 0x7b, 0xaa, 0x9d, 0x53, 0x3c, 0x88, 0x32, 0x37, 0x8c, 0xa9, 0x62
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
      0xdd,
      0x04,
      0xdd,
      0x1a,
      0x9a,
      0x33,
      0x73,
      0xdb,
      0x5a,
      0xc3,
      0xe8,
      0xa0,
      0xc1,
      0xc4,
      0xab,
      0x61
    ] => Some((
      888,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc6, 0x86, 0x43, 0xaa, 0x56, 0x89, 0x0c, 0xff, 0x51, 0xe3, 0xa0, 0x21, 0xfd, 0x20, 0xc9, 0xe7, 0x78, 0x01,
            0x4e, 0x88, 0xbe, 0xb9, 0x9c, 0xfb, 0xa8, 0x19, 0x1a, 0x25, 0x49, 0x4e, 0xe0, 0xad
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
      0x84,
      0x31,
      0xad,
      0x4e,
      0x0d,
      0x09,
      0x7e,
      0xdf,
      0x38,
      0xc6,
      0x1b,
      0x93,
      0x36,
      0x7e,
      0x07,
      0x8b
    ] => Some((
      889,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x94, 0x7b, 0x20, 0x34, 0xec, 0x1a, 0x88, 0xcc, 0x22, 0x49, 0xb0, 0x57, 0x78, 0x96, 0x8c, 0xbc, 0x1b, 0x8a,
            0xfd, 0x67, 0x54, 0xc8, 0xdc, 0xe2, 0x5f, 0xb3, 0x7e, 0x49, 0xee, 0xea, 0x04, 0xa0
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
      0xa2,
      0x0e,
      0x2e,
      0xed,
      0x41,
      0x58,
      0x08,
      0x4f,
      0xc7,
      0xb7,
      0x73,
      0x81,
      0xe0,
      0xcd,
      0x0c,
      0x61
    ] => Some((
      890,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x24, 0x1b, 0x0a, 0x9a, 0x69, 0xb2, 0xc3, 0x09, 0xeb, 0x5b, 0x0d, 0x5b, 0xc5, 0xe5, 0x6a, 0x55, 0x51, 0x04,
            0x9a, 0xe1, 0x66, 0x0f, 0x34, 0xb4, 0x0a, 0xae, 0x60, 0x00, 0x50, 0xf9, 0xc0, 0x6b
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
      0xda,
      0xfd,
      0xad,
      0x8c,
      0x05,
      0x31,
      0x1e,
      0xba,
      0xc1,
      0x62,
      0x28,
      0x9d,
      0x9b,
      0x71,
      0x55,
      0xbb
    ] => Some((
      891,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x65, 0x2c, 0x93, 0x87, 0x6a, 0xfb, 0x83, 0x5b, 0xf7, 0x7e, 0x46, 0x60, 0x2e, 0xfe, 0xa6, 0xe1, 0xa0, 0x30,
            0x65, 0x88, 0xc1, 0xe9, 0x49, 0x37, 0x67, 0x95, 0x16, 0x77, 0xf2, 0x99, 0xc7, 0x4d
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
      0x23,
      0xdd,
      0x9e,
      0xa3,
      0x62,
      0x00,
      0x25,
      0xa1,
      0x38,
      0x1a,
      0x20,
      0x11,
      0x75,
      0x57,
      0xd7,
      0xec
    ] => Some((
      892,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf1, 0x03, 0x1f, 0x7d, 0xac, 0xb2, 0x54, 0x3c, 0x68, 0xd0, 0xf1, 0xe1, 0xd2, 0xf8, 0x3a, 0x76, 0x02, 0x31,
            0x35, 0xa6, 0xa2, 0xea, 0x66, 0x6f, 0xf6, 0x3b, 0x34, 0x11, 0x66, 0x88, 0x9e, 0x2e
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
      0x3a,
      0xa8,
      0xc6,
      0xe4,
      0xb6,
      0x27,
      0x30,
      0x8b,
      0xd2,
      0x24,
      0x96,
      0xc8,
      0x12,
      0x8c,
      0x80,
      0xe0
    ] => Some((
      893,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xaa, 0xaa, 0xb3, 0xa3, 0x1c, 0x41, 0x67, 0x1e, 0x64, 0x4d, 0x59, 0x81, 0xe1, 0x42, 0x26, 0x52, 0x2b, 0x68,
            0xbe, 0xef, 0x6b, 0x7f, 0xaf, 0x50, 0xea, 0x77, 0xd1, 0x23, 0x80, 0x23, 0x5b, 0x7a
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
      0xd3,
      0xf5,
      0x4e,
      0xf9,
      0x51,
      0x06,
      0x46,
      0x58,
      0x48,
      0x97,
      0x08,
      0xc2,
      0xe3,
      0x01,
      0x7d,
      0x0b
    ] => Some((
      894,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x65, 0x90, 0x83, 0xdd, 0x39, 0x52, 0x39, 0x0f, 0xc7, 0x90, 0x7c, 0x95, 0x49, 0x5e, 0x2e, 0xa9, 0xd7, 0x92,
            0x10, 0xd5, 0x68, 0x3d, 0x09, 0x2f, 0xcf, 0xe1, 0x15, 0x68, 0x51, 0x60, 0x0b, 0x17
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
      0x44,
      0x20,
      0xb1,
      0x46,
      0x19,
      0x0b,
      0x2b,
      0x60,
      0x6c,
      0xce,
      0xe5,
      0x0b,
      0xfa,
      0x07,
      0xfe,
      0x2d
    ] => Some((
      895,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd6, 0x44, 0x55, 0x0d, 0xb6, 0x0d, 0xca, 0x7f, 0x59, 0x8a, 0x43, 0x95, 0x68, 0x23, 0xff, 0x2d, 0x9c, 0xe1,
            0xe5, 0xc8, 0x70, 0x04, 0xe1, 0xf5, 0x62, 0x33, 0xf5, 0x88, 0x17, 0x95, 0xde, 0x97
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
    864 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::IAllocator::dtor_ab88484aaf(
        receiver as *mut crate::native::client::graphics::IAllocator,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    865 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::IAllocator::free_e16be109bd(
        receiver as *mut crate::native::client::graphics::IAllocator,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    866 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::IAllocator::get_size_475f896d6b(
        receiver as *mut crate::native::client::graphics::IAllocator,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|result| value(7, result as u64))
      .map_err(status)
    }
    867 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::IAllocator::reallocate_136bbd3421(
        receiver as *mut crate::native::client::graphics::IAllocator,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void,
        (check(args, 1, 11, 8)?) as isize,
        (check(args, 2, 11, 8)?) as isize
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    868 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::ConstantBuffer::load_source_pointer_6016f022e8(
        receiver as *mut crate::native::client::graphics::kernel::ConstantBuffer,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    869 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::Context::allocate_command_b47c0da6ec(
        receiver as *mut crate::native::client::graphics::kernel::Context,
        context,
        (check(args, 0, 7, 64)?) as u64
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    870 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::Context::gather_commands_eebfc31bf1(
        receiver as *mut crate::native::client::graphics::kernel::Context,
        context,
        (check(args, 0, 11, 8)?) as *mut u32,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    871 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::Context::push_back_command_e8858f72b1(
        receiver as *mut crate::native::client::graphics::kernel::Context,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    872 => {
      if args.len() != 7 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::Context::set_render_targets_5f4ce090e6(
        receiver as *mut crate::native::client::graphics::kernel::Context,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut *mut crate::native::client::graphics::kernel::Texture,
        (check(args, 2, 11, 8)?) as *mut crate::native::client::graphics::kernel::Texture,
        (check(args, 3, 4, 16)?) as i16,
        (check(args, 4, 4, 16)?) as i16,
        (check(args, 5, 4, 16)?) as i16,
        (check(args, 6, 4, 16)?) as i16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    873 => Err(AN_STATUS_UNSUPPORTED),
    874 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::device_members::CallbackManager::execute_callbacks_475eb5a0af(
        receiver as *mut crate::native::client::graphics::kernel::device_members::CallbackManager,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    875 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::device_members::CallbackManager::remove_callback_bc9af0b415(
        receiver as *mut crate::native::client::graphics::kernel::device_members::CallbackManager,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    876 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::ImmediateContext::do_clear_command_c0d28ce4cc(
        receiver as *mut crate::native::client::graphics::kernel::ImmediateContext,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::kernel::RenderCommandClear
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    877 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::ImmediateContext::do_clear_command_via_draw_691c4bf8fd(
        receiver as *mut crate::native::client::graphics::kernel::ImmediateContext,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::kernel::RenderCommandClear
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    878 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::ImmediateContext::do_set_target_command_eb54365098(
        receiver as *mut crate::native::client::graphics::kernel::ImmediateContext,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::kernel::RenderCommandSetTarget
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    879 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::ImmediateContext::execute_commands_da8ead6eb5(
        receiver as *mut crate::native::client::graphics::kernel::ImmediateContext,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut u32,
        (check(args, 2, 11, 8)?) as *mut crate::native::client::graphics::kernel::RenderCommandBufferGroup
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    880 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::ImmediateContext::preprocess_commands_a0180a64b7(
        receiver as *mut crate::native::client::graphics::kernel::ImmediateContext,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::kernel::RenderCommandBufferGroup,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    881 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::ImmediateContext::process_commands_c8f6fe0282(
        receiver as *mut crate::native::client::graphics::kernel::ImmediateContext,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::kernel::RenderCommandBufferGroup,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    882 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::ImmediateContext::set_default_state_6e53c45dbe(
        receiver as *mut crate::native::client::graphics::kernel::ImmediateContext,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    883 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::ImmediateContext::set_multi_viewports_aec1c51f34(
        receiver as *mut crate::native::client::graphics::kernel::ImmediateContext,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 11, 8)?) as *mut crate::native::common::math::IntRectangle,
        (check(args, 2, 11, 8)?) as *mut f32,
        (check(args, 3, 11, 8)?) as *mut f32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    884 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::ImmediateContext::set_pixel_shader_481d77a0b4(
        receiver as *mut crate::native::client::graphics::kernel::ImmediateContext,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::kernel::PixelShader,
        (check(args, 1, 11, 8)?) as *mut *mut core::ffi::c_void
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    885 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::ImmediateContext::set_vertex_shader_ee4ebc54b6(
        receiver as *mut crate::native::client::graphics::kernel::ImmediateContext,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::graphics::kernel::VertexShader,
        (check(args, 1, 11, 8)?) as *mut *mut core::ffi::c_void
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    886 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::ImmediateContext::set_viewport_0c84f0f2ad(
        receiver as *mut crate::native::client::graphics::kernel::ImmediateContext,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::common::math::IntRectangle,
        f32::from_bits((check(args, 1, 9, 32)?) as u32),
        f32::from_bits((check(args, 2, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    887 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::Notifier::begin_frame_acb42f383c(
        receiver as *mut crate::native::client::graphics::kernel::Notifier,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    888 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::Notifier::end_frame_dd04dd1a9a(
        receiver as *mut crate::native::client::graphics::kernel::Notifier,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    889 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::Notifier::link_8431ad4e0d(
        receiver as *mut crate::native::client::graphics::kernel::Notifier,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    890 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      Ok(
        crate::native::client::graphics::kernel::Notifier::list_head_a20e2eed41(context)
          .map_err(context_status)?
          .map_or(value(VALUE_ADDRESS, 0), |address| {
            value(VALUE_ADDRESS, address.address())
          })
      )
    }
    891 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::Notifier::unlink_dafdad8c05(
        receiver as *mut crate::native::client::graphics::kernel::Notifier,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    892 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::NotifierBase::dtor_23dd9ea362(
        receiver as *mut crate::native::client::graphics::kernel::NotifierBase,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    893 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::SwapChain::present_3aa8c6e4b6(
        receiver as *mut crate::native::client::graphics::kernel::SwapChain,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    894 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::Texture::dec_ref_d3f54ef951(
        receiver as *mut crate::native::client::graphics::kernel::Texture,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    895 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::graphics::kernel::Texture::get_depth_pitch_4420b14619(
        receiver as *mut crate::native::client::graphics::kernel::Texture,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
