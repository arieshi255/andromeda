use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xb5,
      0x6a,
      0x48,
      0x2e,
      0x50,
      0xb9,
      0x1b,
      0x59,
      0x5c,
      0xe3,
      0x88,
      0x8a,
      0xca,
      0xc4,
      0xe0,
      0x2b
    ] => Some((
      1664,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x80, 0x06, 0x1d, 0x47, 0xfb, 0x11, 0x43, 0xce, 0x8a, 0x0f, 0xe1, 0xf4, 0xc0, 0x6c, 0x8e, 0xcc, 0x6c, 0x6e,
            0x75, 0x59, 0xf0, 0x5b, 0x4b, 0x75, 0xe2, 0x9e, 0xe3, 0xea, 0xd3, 0x7c, 0xce, 0x3a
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
      0xc4,
      0xd3,
      0x08,
      0xfd,
      0xf5,
      0x5d,
      0x66,
      0x6f,
      0x8f,
      0x1a,
      0xd0,
      0x4b,
      0x11,
      0x7a,
      0xda,
      0x75
    ] => Some((
      1665,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xaa, 0xf6, 0x39, 0x13, 0xb0, 0xfc, 0xf7, 0x44, 0x3d, 0x85, 0xc9, 0xef, 0x55, 0x0a, 0x9f, 0x02, 0x2c, 0xd3,
            0xb2, 0x72, 0xc6, 0xa3, 0x02, 0x52, 0x42, 0x14, 0x76, 0x13, 0xa7, 0x6a, 0x11, 0x31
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
      0x0b,
      0xc2,
      0x6d,
      0x98,
      0xbd,
      0x4a,
      0x81,
      0xb8,
      0x86,
      0x9a,
      0x01,
      0x94,
      0x21,
      0x05,
      0xe8,
      0x67
    ] => Some((
      1666,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2e, 0x9d, 0x82, 0x86, 0x14, 0x3f, 0x8d, 0xf5, 0xd7, 0x8b, 0x2e, 0xbf, 0xaf, 0x87, 0x21, 0x69, 0x14, 0x00,
            0x28, 0x63, 0xbb, 0x9e, 0x47, 0x56, 0x38, 0x16, 0xfa, 0xbe, 0x32, 0x98, 0x9e, 0x0a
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
      0x5e,
      0xfa,
      0xad,
      0x91,
      0x87,
      0x87,
      0x44,
      0xda,
      0x6f,
      0xbc,
      0x5e,
      0x09,
      0xac,
      0x9d,
      0xe9,
      0x5f
    ] => Some((
      1667,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xed, 0x25, 0xa1, 0xe5, 0x31, 0xb5, 0x5c, 0x9f, 0xba, 0x62, 0xd1, 0x56, 0xc0, 0xdf, 0x58, 0x75, 0x64, 0x78,
            0x70, 0x25, 0x01, 0xae, 0x05, 0x57, 0x88, 0x5a, 0xe0, 0x16, 0x94, 0x20, 0x95, 0xc8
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
      0x75,
      0x36,
      0xce,
      0xf6,
      0xcc,
      0x97,
      0x35,
      0x8e,
      0xba,
      0xf2,
      0x2a,
      0x96,
      0xd9,
      0x1d,
      0x8a,
      0x07
    ] => Some((
      1668,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x43, 0x5f, 0x42, 0x50, 0xbd, 0xe1, 0x59, 0x93, 0xe9, 0x13, 0xfb, 0x9c, 0xb9, 0x87, 0xbb, 0x70, 0x98, 0xf8,
            0x88, 0x66, 0xaa, 0x28, 0x4f, 0xe2, 0x68, 0x70, 0xfd, 0x7a, 0x2a, 0x95, 0x0f, 0xf9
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
      0x78,
      0x44,
      0xc6,
      0x0c,
      0xf3,
      0xfa,
      0xf4,
      0x29,
      0x7b,
      0xd5,
      0x95,
      0x8c,
      0x35,
      0xc0,
      0x3f
    ] => Some((
      1669,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x51, 0x39, 0x94, 0xd6, 0x80, 0x88, 0xc2, 0x8b, 0x8e, 0x59, 0x91, 0x1f, 0x12, 0x7a, 0x73, 0x74, 0x41, 0x7c,
            0x17, 0x5d, 0xf7, 0xb7, 0x08, 0x8c, 0x6c, 0xa1, 0x79, 0x06, 0xb2, 0xe9, 0xe6, 0x72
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
      0xfd,
      0x8b,
      0x8e,
      0x76,
      0x0b,
      0x2f,
      0x9a,
      0xcd,
      0x0e,
      0x55,
      0xe4,
      0x12,
      0xab,
      0x3d,
      0x1b,
      0x80
    ] => Some((
      1670,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x67, 0x68, 0x26, 0x19, 0xdf, 0xd7, 0xda, 0xc5, 0x04, 0xee, 0x9f, 0x15, 0xe8, 0xa9, 0xdf, 0xed, 0x2d, 0x7e,
            0x7b, 0xb1, 0xa2, 0xa8, 0x78, 0x01, 0x4b, 0x2a, 0xa9, 0x45, 0x18, 0x0f, 0x56, 0xaf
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
      0x2f,
      0x9a,
      0x64,
      0xcb,
      0x79,
      0x5c,
      0x0b,
      0x64,
      0xba,
      0x38,
      0x2a,
      0x88,
      0x01,
      0xae,
      0x8e,
      0xb4
    ] => Some((
      1671,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x47, 0xc0, 0x49, 0xe4, 0x37, 0xcd, 0x0c, 0x73, 0x3b, 0xdc, 0xea, 0x30, 0x45, 0x6b, 0x7b, 0xea, 0x3a, 0xa7,
            0xdf, 0x1b, 0x3d, 0x32, 0xb9, 0x19, 0x78, 0x9c, 0x6f, 0xa3, 0xd0, 0x9b, 0xb4, 0xd1
          ]
        },
        argument_count: 0,
        result_kind: 7,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x58,
      0x56,
      0xd2,
      0xac,
      0x94,
      0x0b,
      0xbc,
      0x15,
      0x9a,
      0xae,
      0xf1,
      0x82,
      0x72,
      0x21,
      0xe2,
      0xd3
    ] => Some((
      1672,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x88, 0xab, 0xc1, 0xfe, 0x96, 0xf1, 0x36, 0xd0, 0x74, 0x8e, 0xa2, 0x58, 0x80, 0x90, 0xe9, 0xca, 0xb2, 0x4a,
            0x70, 0xb9, 0x3f, 0xdb, 0x63, 0xfa, 0xa8, 0x25, 0x27, 0x6d, 0xad, 0x87, 0x31, 0x86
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
      0xb2,
      0xe7,
      0xd1,
      0x3f,
      0xc6,
      0x09,
      0xa5,
      0x8f,
      0xbf,
      0x8d,
      0x1a,
      0x25,
      0xef,
      0xf9,
      0x84,
      0x03
    ] => Some((
      1673,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd6, 0x0d, 0x30, 0xaa, 0xe9, 0xbe, 0xc8, 0x9f, 0xf3, 0x59, 0x67, 0x0c, 0xd4, 0x53, 0x6d, 0x5f, 0x0f, 0x5c,
            0x59, 0xf5, 0x94, 0x12, 0x9b, 0xf2, 0xbd, 0xc6, 0xb2, 0x6e, 0xc9, 0xfd, 0x12, 0x72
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
      0x37,
      0x8b,
      0xd8,
      0x17,
      0xad,
      0x39,
      0x69,
      0x40,
      0x32,
      0xfa,
      0xd9,
      0x76,
      0xa0,
      0x5d,
      0x25,
      0xd8
    ] => Some((
      1674,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x47, 0x65, 0xab, 0xa7, 0x6d, 0xea, 0x1f, 0xf5, 0xe6, 0x20, 0xee, 0x0c, 0xf4, 0xcd, 0xbf, 0x41, 0x2f, 0xce,
            0xe2, 0xdc, 0xe8, 0x4c, 0x0a, 0xca, 0xc9, 0x7c, 0xc6, 0xb0, 0xb3, 0x91, 0xfd, 0x2c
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
      0x35,
      0xf7,
      0xf8,
      0x4f,
      0x3b,
      0x03,
      0x81,
      0xcb,
      0xc6,
      0x77,
      0x69,
      0xf8,
      0x38,
      0x4a,
      0x1d,
      0x33
    ] => Some((
      1675,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x03, 0x3c, 0x18, 0x1e, 0xcd, 0x1d, 0x7a, 0xc1, 0x18, 0xda, 0xfd, 0x25, 0xd8, 0xf1, 0xd3, 0x3b, 0x3b, 0x96,
            0x74, 0x47, 0x5a, 0x40, 0xa1, 0x94, 0x48, 0x5b, 0x77, 0xda, 0x6d, 0x1e, 0x2e, 0x18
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
      0xcd,
      0x43,
      0x09,
      0x38,
      0x73,
      0xcb,
      0xb9,
      0xf5,
      0x4d,
      0x07,
      0xec,
      0xb8,
      0xb5,
      0x12,
      0x5c,
      0xc4
    ] => Some((
      1676,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf8, 0x92, 0xe8, 0x79, 0xd1, 0x3d, 0xd5, 0xc0, 0xe8, 0x99, 0x7c, 0x95, 0xc9, 0xfc, 0xdc, 0xfb, 0xf8, 0x91,
            0x8b, 0x27, 0xea, 0xe7, 0xd1, 0xc3, 0xc6, 0x92, 0x47, 0xb2, 0xc6, 0xbe, 0x05, 0xde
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
      0x11,
      0x12,
      0x47,
      0x73,
      0x9f,
      0x1a,
      0x64,
      0x59,
      0xb8,
      0x2f,
      0x49,
      0xad,
      0x65,
      0xca,
      0x85,
      0x52
    ] => Some((
      1677,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5f, 0x0b, 0x33, 0x39, 0x11, 0x2c, 0x11, 0x01, 0x98, 0x94, 0x98, 0x73, 0x68, 0x13, 0x95, 0x13, 0x11, 0xac,
            0xb1, 0xa3, 0x1d, 0xa2, 0xb8, 0xff, 0x5f, 0x72, 0x27, 0xca, 0x64, 0x60, 0x43, 0xc4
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
      0xaa,
      0x5a,
      0xfd,
      0x7d,
      0x83,
      0x7a,
      0x5e,
      0x96,
      0x6f,
      0x67,
      0x03,
      0xd1,
      0x71,
      0x99,
      0x96,
      0xe0
    ] => Some((
      1678,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x59, 0x90, 0xa3, 0x52, 0xce, 0x0a, 0xbd, 0xd2, 0xf1, 0xe5, 0xb1, 0x98, 0xd9, 0xde, 0x4a, 0x63, 0xef, 0x57,
            0xa5, 0x5e, 0xc1, 0x6d, 0x7a, 0xe5, 0xbd, 0x3b, 0xc0, 0xe4, 0xac, 0xa0, 0x22, 0x1c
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
      0x33,
      0x59,
      0x01,
      0xdd,
      0x15,
      0xba,
      0x67,
      0xc9,
      0xd0,
      0x72,
      0x17,
      0x36,
      0xbf,
      0x60,
      0xee,
      0xb7
    ] => Some((
      1679,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa8, 0x79, 0x50, 0xb5, 0xed, 0xb4, 0x3b, 0x80, 0xe3, 0xf7, 0xd3, 0xe6, 0x33, 0xe1, 0xd9, 0xa8, 0x4c, 0xb3,
            0xd3, 0x42, 0xa6, 0x1c, 0x50, 0x1f, 0x64, 0xbb, 0x1e, 0x53, 0xfc, 0xfa, 0x9d, 0x78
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
      0xae,
      0x95,
      0xfd,
      0xdf,
      0x2c,
      0x14,
      0x8f,
      0x94,
      0xae,
      0x4e,
      0x0a,
      0xeb,
      0xda,
      0x7b,
      0xe4,
      0x80
    ] => Some((
      1680,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe6, 0x99, 0x36, 0x17, 0x7c, 0x0e, 0x85, 0x41, 0xd1, 0x7a, 0xc4, 0xe2, 0x4a, 0x1c, 0x12, 0xf5, 0x08, 0x12,
            0x60, 0xc9, 0x30, 0x5b, 0x64, 0x33, 0x00, 0xaf, 0xad, 0xd9, 0xa3, 0xfb, 0xf6, 0xcf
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
      0x10,
      0x37,
      0x25,
      0x97,
      0x9f,
      0xd2,
      0xbb,
      0xd1,
      0x16,
      0xff,
      0xea,
      0x02,
      0x67,
      0x63,
      0x4a,
      0xdb
    ] => Some((
      1681,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9b, 0x9b, 0x10, 0x64, 0x2c, 0xb8, 0xf4, 0x40, 0x78, 0x77, 0x35, 0xec, 0x1c, 0x34, 0xfb, 0x48, 0x9a, 0x79,
            0x14, 0xda, 0x32, 0xbb, 0xf2, 0x3e, 0x4b, 0x53, 0xed, 0x2a, 0x18, 0x27, 0xa3, 0x92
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
      0x54,
      0x32,
      0x7f,
      0x0c,
      0x43,
      0xe1,
      0x0c,
      0x3c,
      0x1c,
      0xb9,
      0x67,
      0x03,
      0x3a,
      0x8c,
      0x59,
      0xd3
    ] => Some((
      1682,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xec, 0x97, 0xaa, 0x00, 0x7b, 0x38, 0x45, 0xa4, 0x1c, 0xb3, 0x40, 0xfe, 0x29, 0xb2, 0x55, 0x61, 0x7e, 0xc0,
            0x92, 0xe8, 0x6b, 0x9a, 0x84, 0x98, 0x94, 0x6b, 0x5d, 0xae, 0x42, 0x48, 0xef, 0x15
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
      0x76,
      0x9b,
      0xde,
      0xa8,
      0xfe,
      0x47,
      0xcd,
      0x60,
      0xa3,
      0x71,
      0x47,
      0x8c,
      0x22,
      0xec,
      0xfa,
      0x2a
    ] => Some((
      1683,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x15, 0x05, 0x26, 0x21, 0x57, 0x09, 0x90, 0x93, 0xd8, 0xb5, 0x02, 0x61, 0x08, 0xa0, 0x9c, 0x64, 0xbf, 0xa8,
            0x9f, 0x04, 0xbe, 0x92, 0x50, 0x93, 0x4a, 0x73, 0x79, 0x24, 0xfb, 0xc8, 0x25, 0xa6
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
      0xd9,
      0x98,
      0xf3,
      0xc9,
      0x91,
      0x79,
      0x4d,
      0x83,
      0x3d,
      0x10,
      0xd1,
      0x7a,
      0x14,
      0xe7,
      0x79,
      0x93
    ] => Some((
      1684,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb3, 0xcc, 0xf4, 0xcd, 0x3f, 0xb8, 0xad, 0x7e, 0x78, 0x80, 0xf1, 0x19, 0x53, 0xe5, 0xe2, 0x81, 0xbb, 0xb8,
            0x3f, 0xfc, 0x89, 0xe7, 0x31, 0x7b, 0xa2, 0x36, 0xbc, 0x55, 0xad, 0xb3, 0x7c, 0xf6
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
      0x11,
      0x6e,
      0x94,
      0x5e,
      0x6c,
      0x1d,
      0xce,
      0xb3,
      0x91,
      0x5b,
      0x66,
      0x7d,
      0xa5,
      0x00,
      0x2e,
      0xa5
    ] => Some((
      1685,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5d, 0x6b, 0x8c, 0xdc, 0x34, 0x19, 0x0b, 0x6b, 0x02, 0x01, 0x89, 0x6a, 0xd7, 0x7f, 0xaa, 0x72, 0xdb, 0xc8,
            0x3b, 0x39, 0x9f, 0x53, 0xb5, 0xb5, 0x16, 0xbd, 0xed, 0x92, 0xc1, 0xc7, 0xaf, 0xc0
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
      0x50,
      0xf9,
      0xc6,
      0x76,
      0xdf,
      0x7a,
      0x90,
      0xe6,
      0xf6,
      0xbd,
      0x5b,
      0xc0,
      0x8e,
      0x5c,
      0x9f,
      0x65
    ] => Some((
      1686,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd5, 0x70, 0x64, 0x0d, 0xb7, 0x9e, 0xdb, 0x30, 0xdf, 0xcc, 0xe7, 0xc6, 0x6d, 0xbb, 0x77, 0xe2, 0xa4, 0x77,
            0x97, 0xe0, 0x58, 0xad, 0x6a, 0x6a, 0x5a, 0xaf, 0x44, 0x19, 0x49, 0x00, 0x26, 0x3c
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
      0x9e,
      0x1d,
      0x00,
      0x8e,
      0x78,
      0x8d,
      0x54,
      0x94,
      0xd3,
      0xcb,
      0x55,
      0xf0,
      0x2c,
      0x9f,
      0x79,
      0xc6
    ] => Some((
      1687,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xde, 0x31, 0x9c, 0x89, 0x9e, 0xb8, 0x6a, 0x1b, 0xb0, 0xbe, 0xeb, 0x38, 0x70, 0x57, 0x6d, 0xdd, 0x5c, 0xa3,
            0xc4, 0x36, 0x06, 0x70, 0xde, 0xba, 0xb5, 0x76, 0x04, 0xdd, 0x11, 0xc4, 0x61, 0x18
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
      0x66,
      0xdb,
      0xdc,
      0x9d,
      0x88,
      0x9f,
      0x8f,
      0x65,
      0x91,
      0x81,
      0xe3,
      0xd5,
      0x7a,
      0x5e,
      0x3f,
      0x41
    ] => Some((
      1688,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd6, 0x2f, 0x9b, 0xb7, 0x06, 0xb3, 0xe7, 0x37, 0x80, 0xde, 0xc4, 0x41, 0xdc, 0xf7, 0x07, 0x28, 0x94, 0x5d,
            0x83, 0x00, 0xb9, 0x76, 0xb3, 0xdf, 0xc3, 0x93, 0x05, 0x86, 0x7e, 0x37, 0xb5, 0xbf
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
      0x79,
      0x78,
      0xc7,
      0x4c,
      0x54,
      0x72,
      0xff,
      0x26,
      0xff,
      0x02,
      0xaf,
      0x15,
      0xe0,
      0x4c,
      0xf1,
      0xc3
    ] => Some((
      1689,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe4, 0xc1, 0x4a, 0x64, 0xc0, 0xcf, 0xaf, 0xec, 0x82, 0x9e, 0x39, 0xf0, 0x42, 0x80, 0x20, 0x3e, 0xac, 0xd3,
            0x33, 0x4c, 0xac, 0x31, 0x41, 0x07, 0x5e, 0x41, 0xc8, 0x82, 0x9f, 0x6b, 0x50, 0xc2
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
      0x2c,
      0x33,
      0x26,
      0x82,
      0xdb,
      0x06,
      0xa5,
      0xb6,
      0x08,
      0x41,
      0xf1,
      0xbd,
      0xcf,
      0x1b,
      0x80,
      0xa7
    ] => Some((
      1690,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x27, 0x15, 0x24, 0x8a, 0x11, 0x79, 0x10, 0xd5, 0x40, 0x79, 0xd7, 0x21, 0x20, 0xc2, 0x11, 0xb6, 0x9b, 0x3c,
            0x55, 0x42, 0xb4, 0x66, 0xc3, 0x10, 0x36, 0x27, 0x59, 0x86, 0x28, 0x7b, 0x58, 0x2b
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
      0x1a,
      0xb2,
      0xdc,
      0x63,
      0x91,
      0xf8,
      0xd2,
      0x2c,
      0xb9,
      0x76,
      0x95,
      0xb9,
      0xc5,
      0x91,
      0x3b,
      0xc7
    ] => Some((
      1691,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x82, 0x50, 0x09, 0xe1, 0x2b, 0x2b, 0xff, 0x98, 0x45, 0x04, 0xf3, 0xab, 0x65, 0x33, 0x53, 0x11, 0xdc, 0xeb,
            0xb6, 0xdc, 0x2d, 0x8d, 0xcd, 0xa8, 0x5e, 0xb2, 0x67, 0x8b, 0x7a, 0x25, 0xb2, 0xf9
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
      0xe6,
      0x1d,
      0xb0,
      0x1e,
      0x25,
      0xae,
      0xab,
      0xa2,
      0xd9,
      0x33,
      0xf4,
      0xfb,
      0x2e,
      0x9c,
      0x3a,
      0x41
    ] => Some((
      1692,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x53, 0x1a, 0x9b, 0x2c, 0x75, 0x75, 0xf9, 0x6e, 0x5e, 0x0e, 0x74, 0x90, 0x42, 0x14, 0xba, 0x2a, 0xe2, 0xe1,
            0xaa, 0x4b, 0xd1, 0x5b, 0x82, 0xfe, 0x9f, 0x1d, 0xef, 0x31, 0x33, 0x37, 0x15, 0x10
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
      0x7a,
      0x2c,
      0xdd,
      0xd6,
      0xa3,
      0xde,
      0xe1,
      0x88,
      0x2c,
      0x54,
      0xcc,
      0x27,
      0x1f,
      0x2a,
      0x69,
      0x35
    ] => Some((
      1693,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe0, 0x71, 0x2b, 0xac, 0xeb, 0x0c, 0x2c, 0x82, 0xf2, 0x34, 0x5d, 0xf9, 0x45, 0x60, 0x4f, 0xf6, 0x5d, 0x84,
            0x7c, 0xff, 0x1b, 0x8b, 0xe3, 0x0a, 0x83, 0x0a, 0x54, 0x83, 0x06, 0x30, 0x31, 0xb9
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
      0x7c,
      0x5e,
      0xe3,
      0xce,
      0x14,
      0xc0,
      0xc6,
      0x27,
      0x79,
      0x34,
      0xf5,
      0x4a,
      0xac,
      0x33,
      0x76,
      0xaf
    ] => Some((
      1694,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xdb, 0xee, 0x10, 0x40, 0x2a, 0xb7, 0x65, 0x2b, 0x8b, 0x73, 0x3d, 0x59, 0x8a, 0x29, 0xe6, 0x50, 0x54, 0x6d,
            0xe0, 0x1b, 0x75, 0x15, 0xde, 0xac, 0x0f, 0xf4, 0xca, 0xea, 0x78, 0xfb, 0x18, 0xea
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
      0x39,
      0x3f,
      0x9c,
      0x53,
      0x95,
      0x23,
      0x14,
      0x38,
      0x4b,
      0x81,
      0x2e,
      0x97,
      0xef,
      0xe9,
      0xb6,
      0xc5
    ] => Some((
      1695,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x83, 0xa8, 0x01, 0x0b, 0x7d, 0xd0, 0x8b, 0xdd, 0x28, 0xe8, 0x8a, 0x57, 0xd5, 0x68, 0x61, 0x44, 0xb0, 0x90,
            0xe7, 0x42, 0xe1, 0x51, 0x55, 0xec, 0x6e, 0x37, 0xac, 0x9f, 0xb0, 0x88, 0xb7, 0x9e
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
    1664 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::Atk2DAreaMap::create_marker_array_b56a482e50(
        receiver as *mut crate::native::client::ui::Atk2DAreaMap,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1665 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::Atk2DAreaMap::get_marker_c4d308fdf5(
        receiver as *mut crate::native::client::ui::Atk2DAreaMap,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1666 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::Atk2DAreaMap::get_marker_node_container_0bc26d98bd(
        receiver as *mut crate::native::client::ui::Atk2DAreaMap,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1667 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::Atk2DAreaMap::handle_drag_position_5efaad9187(
        receiver as *mut crate::native::client::ui::Atk2DAreaMap,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32),
        f32::from_bits((check(args, 1, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1668 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::Atk2DAreaMap::set_component_map_7536cef6cc(
        receiver as *mut crate::native::client::ui::Atk2DAreaMap,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkComponentMap
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1669 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::Atk2DAreaMap::set_marker_radius_scale_717844c60c(
        receiver as *mut crate::native::client::ui::Atk2DAreaMap,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1670 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::Atk2DAreaMap::set_position_fd8b8e760b(
        receiver as *mut crate::native::client::ui::Atk2DAreaMap,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32),
        f32::from_bits((check(args, 1, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1671 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoModule::get_local_content_id_2f9a64cb79(
        receiver as *mut crate::native::client::ui::info::InfoModule,
        context
      )
      .map(|result| value(7, result as u64))
      .map_err(status)
    }
    1672 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoModule::is_in_cross_world_duty_5856d2ac94(
        receiver as *mut crate::native::client::ui::info::InfoModule,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1673 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoModule::is_online_status_set_b2e7d13fc6(
        receiver as *mut crate::native::client::ui::info::InfoModule,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1674 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoModule::set_online_status_flags_378bd817ad(
        receiver as *mut crate::native::client::ui::info::InfoModule,
        context,
        (check(args, 0, 7, 64)?) as u64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1675 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyBlacklist::get_block_result_35f7f84f3b(
        receiver as *mut crate::native::client::ui::info::InfoProxyBlacklist,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::info::info_proxy_blacklist_members::BlockResult,
        (check(args, 1, 7, 64)?) as u64,
        (check(args, 2, 7, 64)?) as u64
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1676 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyCommonList::apply_filters_cd43093873(
        receiver as *mut crate::native::client::ui::info::InfoProxyCommonList,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1677 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyCommonList::clear_data_111247739f(
        receiver as *mut crate::native::client::ui::info::InfoProxyCommonList,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1678 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyCommonList::get_content_id_for_entry_aa5afd7d83(
        receiver as *mut crate::native::client::ui::info::InfoProxyCommonList,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(7, result as u64))
      .map_err(status)
    }
    1679 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyCommonList::get_entry_335901dd15(
        receiver as *mut crate::native::client::ui::info::InfoProxyCommonList,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1680 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyCommonList::get_entry_by_content_id_ae95fddf2c(
        receiver as *mut crate::native::client::ui::info::InfoProxyCommonList,
        context,
        (check(args, 0, 7, 64)?) as u64,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1681 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyCrossRealm::get_group_index_103725979f(
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    1682 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyCrossRealm::get_group_member_54327f0c43(
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1683 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyCrossRealm::get_group_member_count_769bdea8fe(
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    1684 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyCrossRealm::get_member_by_content_id_d998f3c991(
        context,
        (check(args, 0, 7, 64)?) as u64
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1685 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyCrossRealm::get_member_by_entity_id_116e945e6c(
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1686 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyCrossRealm::get_party_member_count_50f9c676df(context)
        .map(|result| value(1, result as u64))
        .map_err(status)
    }
    1687 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyCrossRealm::is_alliance_raid_9e1d008e78(context)
        .map(|result| result as u64)
        .map_err(status)
        .and_then(bool_result)
    }
    1688 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyCrossRealm::is_content_id_in_party_66dbdc9d88(
        context,
        (check(args, 0, 7, 64)?) as u64
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1689 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyCrossRealm::is_cross_realm_party_7978c74c54(context)
        .map(|result| result as u64)
        .map_err(status)
        .and_then(bool_result)
    }
    1690 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyCrossRealm::is_local_player_in_party_2c332682db(context)
        .map(|result| result as u64)
        .map_err(status)
        .and_then(bool_result)
    }
    1691 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyCrossRealm::is_local_player_party_leader_1ab2dc6391(context)
        .map(|result| result as u64)
        .map_err(status)
        .and_then(bool_result)
    }
    1692 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyCrossRealm::receive_listing_e61db01e25(
        receiver as *mut crate::native::client::ui::info::InfoProxyCrossRealm,
        context,
        (check(args, 0, 11, 8)?) as *mut core::ffi::c_void
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1693 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyCrossWorldLinkshell::get_crossworld_linkshell_name_7a2cddd6a3(
        receiver as *mut crate::native::client::ui::info::InfoProxyCrossWorldLinkshell,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1694 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyDetail::refresh_online_status_7c5ee3ce14(
        receiver as *mut crate::native::client::ui::info::InfoProxyDetail,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1695 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::info::InfoProxyDetail::send_online_status_update_393f9c5395(
        receiver as *mut crate::native::client::ui::info::InfoProxyDetail,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
