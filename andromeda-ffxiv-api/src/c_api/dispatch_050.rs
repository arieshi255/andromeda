use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x54,
      0x6d,
      0xcf,
      0x60,
      0x84,
      0xae,
      0xf1,
      0x46,
      0x56,
      0xc5,
      0x7c,
      0x86,
      0x17,
      0x53,
      0x3b,
      0x3d
    ] => Some((
      1600,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe6, 0x61, 0x69, 0x1f, 0xcf, 0xe6, 0x06, 0x74, 0x8b, 0x41, 0x63, 0x47, 0x25, 0x3d, 0xde, 0x5c, 0xe3, 0xa6,
            0x53, 0xda, 0xa3, 0x23, 0x19, 0xcb, 0x09, 0x7e, 0xe2, 0x25, 0x1d, 0x73, 0x66, 0xc7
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
      0x61,
      0x09,
      0x2f,
      0xf5,
      0x9c,
      0xa7,
      0x9d,
      0xf4,
      0xa5,
      0xa6,
      0xbf,
      0x46,
      0xde,
      0x50,
      0xcd
    ] => Some((
      1601,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x14, 0xef, 0x15, 0xea, 0xb4, 0x84, 0x14, 0x9c, 0x24, 0x78, 0xa1, 0x0f, 0x5f, 0xe4, 0x32, 0xdd, 0x07, 0x78,
            0x10, 0xd2, 0x21, 0x50, 0x5a, 0x88, 0xa5, 0xd4, 0xf7, 0xb0, 0xce, 0x4a, 0x17, 0xf4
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
      0xae,
      0x31,
      0x7a,
      0xc8,
      0xc1,
      0x67,
      0xd7,
      0x02,
      0x99,
      0x58,
      0x49,
      0x1d,
      0x42,
      0xa8,
      0x7b,
      0xb4
    ] => Some((
      1602,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7d, 0xcd, 0xad, 0x42, 0xab, 0xd0, 0xa5, 0xeb, 0x09, 0x62, 0x95, 0x74, 0xe3, 0xef, 0x5f, 0x6e, 0x02, 0x95,
            0xd4, 0xe4, 0x2f, 0xa2, 0xde, 0x71, 0x18, 0x2b, 0x06, 0x86, 0x4b, 0x0b, 0x6d, 0x4e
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
      0x43,
      0xb8,
      0x72,
      0x4e,
      0xb0,
      0x6e,
      0xa9,
      0x8f,
      0x6c,
      0xf5,
      0xbc,
      0xe7,
      0xbf,
      0x06,
      0xf0,
      0x0b
    ] => Some((
      1603,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe0, 0x85, 0x4d, 0xed, 0xc0, 0x23, 0x5a, 0xb6, 0xe9, 0xcc, 0x6d, 0x7c, 0x8c, 0xdc, 0xda, 0x28, 0x1d, 0x85,
            0x9a, 0xcd, 0xe6, 0xcb, 0x72, 0x05, 0xc4, 0xa2, 0x8b, 0x0c, 0xf4, 0x24, 0xa6, 0xb3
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
      0x4a,
      0xa2,
      0x4f,
      0x5b,
      0x22,
      0x29,
      0x6f,
      0xb1,
      0xa3,
      0x23,
      0xf7,
      0x2a,
      0xda,
      0xff,
      0xf8,
      0x65
    ] => Some((
      1604,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x99, 0xf4, 0x75, 0x4c, 0x81, 0x4b, 0x1a, 0xb5, 0xd1, 0x9f, 0x20, 0x7d, 0x57, 0x10, 0xe0, 0x56, 0x2c, 0x2f,
            0x00, 0xc4, 0x7b, 0x5b, 0x64, 0xcc, 0xe7, 0xab, 0xf4, 0xad, 0xf5, 0x01, 0x82, 0x05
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
      0x4a,
      0xf6,
      0x83,
      0x88,
      0xc2,
      0x69,
      0x91,
      0x13,
      0xf5,
      0x4b,
      0x09,
      0x88,
      0xc6,
      0xfb,
      0xbc,
      0xfe
    ] => Some((
      1605,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x64, 0x2e, 0x96, 0x89, 0x5c, 0x7d, 0x99, 0x90, 0x7d, 0xba, 0x17, 0x9a, 0x45, 0x48, 0xdb, 0xc9, 0x4e, 0xb1,
            0x09, 0x00, 0xf9, 0x90, 0xe7, 0x5e, 0xf4, 0xbd, 0xed, 0x46, 0xf9, 0xbd, 0x80, 0xfd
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
      0x5a,
      0xf7,
      0x7d,
      0x0d,
      0x0b,
      0x81,
      0x11,
      0x85,
      0xbb,
      0x64,
      0x67,
      0xba,
      0x06,
      0x82,
      0xca,
      0xe0
    ] => Some((
      1606,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbe, 0x6f, 0x98, 0xa8, 0x6e, 0x50, 0x0f, 0xaf, 0x47, 0x58, 0xe3, 0x1a, 0xa0, 0xdf, 0xe1, 0xe7, 0x7b, 0x45,
            0x2f, 0x2f, 0x30, 0x6e, 0x5a, 0xdb, 0x6c, 0xaf, 0x3d, 0x6b, 0xcb, 0x7f, 0xd4, 0xc3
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
      0x6c,
      0xf1,
      0x16,
      0x44,
      0xb0,
      0x5f,
      0xb4,
      0xf7,
      0xf2,
      0x1f,
      0x1f,
      0xd8,
      0x53,
      0x72,
      0x50,
      0x26
    ] => Some((
      1607,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xef, 0x39, 0xf0, 0xa8, 0xe3, 0xb3, 0x87, 0x35, 0x4a, 0x4e, 0x21, 0xb4, 0xd0, 0x7c, 0xd0, 0x00, 0x9d, 0x8e,
            0x75, 0x41, 0x90, 0xe5, 0x13, 0xc8, 0x7e, 0x45, 0xc0, 0x42, 0x58, 0x1c, 0xc9, 0x0c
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
      0xfb,
      0x6c,
      0x8b,
      0x6b,
      0xa7,
      0xd4,
      0x14,
      0xc6,
      0xa2,
      0xcf,
      0x7a,
      0xdf,
      0xcb,
      0x76,
      0x6d,
      0xaa
    ] => Some((
      1608,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xef, 0x88, 0x6b, 0xa9, 0x5b, 0x5e, 0x4d, 0xc7, 0xb9, 0xc7, 0x49, 0xa2, 0x8a, 0x81, 0x4e, 0xb9, 0xb0, 0x9a,
            0x30, 0xbb, 0x21, 0x0d, 0x18, 0xec, 0x1b, 0x9f, 0xb1, 0x3f, 0xd4, 0xf7, 0x3b, 0x9f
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
      0x17,
      0x7f,
      0x77,
      0xbd,
      0x1d,
      0x56,
      0x42,
      0x1b,
      0x9f,
      0xb0,
      0x61,
      0x4b,
      0x18,
      0xff,
      0xc5,
      0x41
    ] => Some((
      1609,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6e, 0x2c, 0x40, 0x24, 0x2b, 0x05, 0x82, 0xbb, 0x81, 0x63, 0xbc, 0xc0, 0xc4, 0x74, 0x3a, 0x71, 0xde, 0x73,
            0x4f, 0x29, 0x81, 0x42, 0x47, 0x53, 0x8e, 0x66, 0xc6, 0xcc, 0xbb, 0x1a, 0xfc, 0xb6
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
      0xc5,
      0xa9,
      0xf2,
      0x9f,
      0xe6,
      0xca,
      0xa3,
      0x3c,
      0xff,
      0xbc,
      0xfa,
      0x1f,
      0x95,
      0x95,
      0xd1
    ] => Some((
      1610,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfb, 0x37, 0x9c, 0x09, 0xe5, 0x44, 0x75, 0x1d, 0x2a, 0xd2, 0x50, 0xd7, 0x94, 0x75, 0x2a, 0x73, 0xbd, 0xea,
            0x11, 0x18, 0x7c, 0x21, 0x27, 0x30, 0x75, 0x98, 0x5d, 0x89, 0xeb, 0x5f, 0x5f, 0x4a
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
      0x98,
      0x09,
      0xb2,
      0xd8,
      0xaf,
      0x30,
      0x8c,
      0x54,
      0x9e,
      0x7a,
      0x1b,
      0x17,
      0xc2,
      0xf3,
      0xb7,
      0xfc
    ] => Some((
      1611,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc5, 0x96, 0xc6, 0x1d, 0x73, 0x37, 0xbb, 0x38, 0xfa, 0x61, 0xb8, 0x94, 0x8a, 0x59, 0x69, 0x87, 0xa8, 0x3a,
            0xf2, 0x56, 0x01, 0xaf, 0x57, 0x55, 0x5a, 0xf8, 0x61, 0x30, 0xdc, 0x64, 0x98, 0x19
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
      0x60,
      0x7c,
      0xa4,
      0x3d,
      0x91,
      0x50,
      0x0c,
      0xde,
      0x7b,
      0xd2,
      0xda,
      0x39,
      0x30,
      0x47,
      0x56
    ] => Some((
      1612,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x50, 0x6c, 0xa4, 0xea, 0x7f, 0xf2, 0xb3, 0x6d, 0x57, 0x1b, 0x70, 0x39, 0xf1, 0x5f, 0xe5, 0x71, 0xf2, 0x18,
            0xdc, 0xeb, 0x0b, 0x36, 0x1c, 0x4b, 0x03, 0x01, 0x9b, 0xef, 0x98, 0x70, 0xfa, 0x4b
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
      0x90,
      0xa7,
      0xb7,
      0x3d,
      0x06,
      0xfd,
      0xb0,
      0x46,
      0xe4,
      0x97,
      0xae,
      0x68,
      0x0e,
      0x58,
      0x59,
      0x54
    ] => Some((
      1613,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6f, 0xbe, 0x77, 0x3d, 0xaa, 0x9e, 0xbb, 0x9f, 0x96, 0xa6, 0x44, 0xe9, 0xe7, 0xb7, 0xe9, 0x04, 0x81, 0x7d,
            0x03, 0x5a, 0x22, 0x9e, 0xda, 0x22, 0xd5, 0x9d, 0xd5, 0x6e, 0x7d, 0xb5, 0x5a, 0x7a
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
      0xcb,
      0x64,
      0xd6,
      0xae,
      0x59,
      0x48,
      0x5c,
      0x88,
      0xa2,
      0x47,
      0x5d,
      0x0d,
      0xa9,
      0x66,
      0x63,
      0x84
    ] => Some((
      1614,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbb, 0x90, 0x64, 0x38, 0x56, 0x99, 0xa7, 0x3b, 0x5e, 0x52, 0x61, 0x44, 0xc9, 0x01, 0x01, 0x83, 0xb1, 0x7f,
            0x3a, 0x63, 0x86, 0xff, 0x86, 0x37, 0x6c, 0x1f, 0xff, 0x75, 0x46, 0x25, 0xd7, 0x59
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
      0x9e,
      0x01,
      0x30,
      0xa1,
      0x4d,
      0xfe,
      0x15,
      0x76,
      0x6b,
      0xa0,
      0x2e,
      0x58,
      0x79,
      0xca,
      0x18,
      0x44
    ] => Some((
      1615,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xee, 0xce, 0xa3, 0xe5, 0x97, 0xe5, 0x0e, 0xdd, 0x37, 0x6f, 0x11, 0xe2, 0xe8, 0xfe, 0x55, 0xa6, 0x8e, 0xb4,
            0x1d, 0x3d, 0x47, 0xc8, 0xb4, 0xc1, 0x46, 0xcf, 0x59, 0x9c, 0x0e, 0x13, 0x2a, 0xf6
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
      0x6f,
      0x4c,
      0x9f,
      0x5f,
      0x20,
      0x7a,
      0x8e,
      0x8f,
      0x1d,
      0x2b,
      0x6d,
      0xc6,
      0xd5,
      0x3e,
      0xfe,
      0xe0
    ] => Some((
      1616,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x02, 0x52, 0xdb, 0xe5, 0xf5, 0x24, 0xa9, 0xa8, 0xc8, 0x72, 0x8e, 0xbe, 0x2b, 0x0e, 0x0c, 0x03, 0x6d, 0x86,
            0xb8, 0xe7, 0xfd, 0xbd, 0x02, 0x77, 0xa1, 0x57, 0x9c, 0xcc, 0x53, 0x3c, 0x9d, 0x34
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
      0x86,
      0x36,
      0x0a,
      0x64,
      0x0b,
      0xaa,
      0x1e,
      0x52,
      0x3e,
      0x3e,
      0x73,
      0x74,
      0x16,
      0xa8,
      0xce
    ] => Some((
      1617,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6c, 0x52, 0x47, 0xc5, 0x4f, 0xdd, 0xbe, 0xc6, 0x5e, 0x6d, 0x2b, 0x7a, 0xb4, 0xfa, 0x84, 0x28, 0xe6, 0x7e,
            0x80, 0xda, 0xbc, 0xcf, 0x9f, 0x2d, 0xe5, 0x74, 0xd3, 0x78, 0xbb, 0x14, 0xb3, 0x17
          ]
        },
        argument_count: 6,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x57,
      0x57,
      0xdb,
      0xb7,
      0x8e,
      0x17,
      0xc1,
      0xf4,
      0x1c,
      0xd9,
      0x3e,
      0x5b,
      0x75,
      0x72,
      0xcf,
      0x77
    ] => Some((
      1618,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x90, 0xd9, 0x57, 0xae, 0xbd, 0x3e, 0x7a, 0xfa, 0x54, 0xf0, 0x46, 0x8c, 0x7b, 0x8f, 0x3f, 0x2c, 0x62, 0x6d,
            0x5b, 0xdb, 0xe3, 0x34, 0x70, 0x22, 0xf0, 0xe3, 0x12, 0x9e, 0x31, 0x4b, 0x03, 0xd7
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
      0x16,
      0xf7,
      0x1b,
      0x35,
      0x8b,
      0x25,
      0x04,
      0xf1,
      0xf7,
      0x00,
      0x76,
      0xaf,
      0x45,
      0xe2,
      0x99
    ] => Some((
      1619,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x61, 0x96, 0x9c, 0x7f, 0xee, 0xb0, 0x3f, 0x02, 0xf6, 0xde, 0xcf, 0x0e, 0xc6, 0xda, 0xec, 0xe2, 0x8b, 0x1a,
            0xfa, 0x07, 0x69, 0xea, 0xbe, 0x9e, 0x05, 0xf1, 0x04, 0xbe, 0x91, 0x0c, 0x56, 0x53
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
      0xc1,
      0x71,
      0x3d,
      0xef,
      0xbc,
      0x32,
      0xb0,
      0x0b,
      0x8e,
      0xc4,
      0xd6,
      0x69,
      0x93,
      0x4b,
      0x2b,
      0x2c
    ] => Some((
      1620,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x66, 0xd3, 0xc3, 0xc0, 0x1f, 0xed, 0x67, 0x8f, 0xe6, 0x7a, 0x9c, 0xff, 0x47, 0xdf, 0x50, 0x65, 0x73, 0x1f,
            0x8b, 0x0c, 0xd5, 0xae, 0x4f, 0xd0, 0x3d, 0x23, 0x9b, 0xf6, 0xe4, 0xd9, 0xe9, 0x58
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
      0x0a,
      0x95,
      0xb8,
      0x27,
      0xb2,
      0x4d,
      0xab,
      0xf0,
      0x88,
      0xdc,
      0xb0,
      0x9c,
      0xc4,
      0x5c,
      0x47
    ] => Some((
      1621,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcd, 0x20, 0x20, 0x14, 0x0e, 0x11, 0xd9, 0xf7, 0x10, 0xb8, 0xaf, 0x82, 0xe2, 0x65, 0x31, 0xc0, 0x9a, 0x24,
            0x08, 0xb2, 0xc2, 0x93, 0x8c, 0x99, 0x48, 0xa2, 0x30, 0xfe, 0x83, 0xe3, 0x3e, 0xf2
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
      0x98,
      0xa2,
      0xee,
      0xae,
      0xb6,
      0xa1,
      0x8f,
      0x34,
      0x52,
      0x27,
      0xbb,
      0xcd,
      0xe4,
      0x55,
      0x54,
      0x23
    ] => Some((
      1622,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x98, 0xe9, 0x52, 0x2d, 0xe7, 0x75, 0x18, 0xbe, 0x7a, 0x4d, 0xd7, 0x9f, 0x11, 0x40, 0x06, 0x85, 0xaa, 0x70,
            0x24, 0x53, 0x51, 0x22, 0x8b, 0x03, 0xf3, 0x00, 0x46, 0xe3, 0x40, 0x4a, 0xef, 0x01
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
      0x08,
      0x4c,
      0x34,
      0x97,
      0xfc,
      0xfc,
      0x29,
      0x69,
      0x96,
      0x4b,
      0x3f,
      0x3c,
      0xbb,
      0xf7,
      0x1f,
      0xbb
    ] => Some((
      1623,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x92, 0x01, 0x9e, 0xac, 0x61, 0x7f, 0xaf, 0x19, 0x21, 0x36, 0xea, 0x68, 0x6c, 0x06, 0x2f, 0x6f, 0xc6, 0x7f,
            0xd1, 0x88, 0x8c, 0x11, 0xf3, 0x01, 0x46, 0xd8, 0xbf, 0x5c, 0x1b, 0x04, 0x1f, 0x41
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
      0x86,
      0x58,
      0xa3,
      0x6f,
      0xb6,
      0x7d,
      0x27,
      0x54,
      0xc8,
      0x22,
      0xca,
      0x98,
      0x5b,
      0x9f,
      0xdf,
      0xa0
    ] => Some((
      1624,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd0, 0xb4, 0x94, 0x02, 0x94, 0x0f, 0x40, 0x64, 0xc1, 0x61, 0x5a, 0x37, 0x21, 0xc4, 0x34, 0x6c, 0xd5, 0xe8,
            0xd9, 0x5b, 0x28, 0x25, 0xb4, 0xeb, 0xfd, 0xd2, 0xc6, 0xa0, 0xfd, 0xa6, 0xf2, 0x91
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
      0xf3,
      0x19,
      0x02,
      0x91,
      0x4e,
      0x0d,
      0x07,
      0x9b,
      0x0b,
      0xf2,
      0xc2,
      0x48,
      0xdb,
      0x6f,
      0x00
    ] => Some((
      1625,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9c, 0x5d, 0x24, 0x4c, 0x34, 0x6e, 0x0b, 0xe0, 0x1c, 0xc5, 0x95, 0xb8, 0xf4, 0x3b, 0xff, 0x4b, 0x4b, 0xa4,
            0x71, 0x14, 0xd8, 0x67, 0x1f, 0xa7, 0x48, 0x17, 0x7d, 0xfb, 0xaa, 0xe0, 0xbd, 0x9f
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
      0x9b,
      0xd3,
      0xe2,
      0x0b,
      0xbb,
      0x16,
      0xbc,
      0xd9,
      0x61,
      0x24,
      0x51,
      0x7c,
      0x4c,
      0x60,
      0x0e,
      0xb9
    ] => Some((
      1626,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd7, 0xec, 0xdc, 0x0b, 0x8e, 0x87, 0xf1, 0xe1, 0xf8, 0x18, 0x10, 0x54, 0xc7, 0x49, 0x42, 0x90, 0xeb, 0x8a,
            0x21, 0xd1, 0x6c, 0x1c, 0xde, 0x07, 0xb2, 0xd6, 0x6d, 0xd0, 0xce, 0x43, 0x1f, 0xd7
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
      0xac,
      0x6d,
      0x50,
      0x9c,
      0xe9,
      0x81,
      0x3b,
      0x03,
      0xe8,
      0x0e,
      0xf3,
      0x84,
      0x5c,
      0x3e,
      0x17,
      0x57
    ] => Some((
      1627,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x49, 0xe2, 0x8f, 0x04, 0xb5, 0xa9, 0x1b, 0xd6, 0xfd, 0x1d, 0x24, 0x65, 0xb2, 0x47, 0x24, 0xa3, 0x74, 0x36,
            0x2e, 0xfb, 0xc0, 0xeb, 0x5e, 0x7a, 0x99, 0x85, 0xea, 0x90, 0xd1, 0x57, 0x18, 0xc2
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
      0x98,
      0xf6,
      0x47,
      0x29,
      0x8e,
      0xe0,
      0x43,
      0x74,
      0xa2,
      0xa4,
      0x2f,
      0x05,
      0x29,
      0xb9,
      0x8e,
      0x46
    ] => Some((
      1628,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x87, 0x44, 0xd5, 0x5c, 0xf4, 0x33, 0x0b, 0xe0, 0xd0, 0xaf, 0xc4, 0xe1, 0x97, 0x6d, 0xf0, 0x8d, 0x02, 0x31,
            0x77, 0x64, 0xba, 0x0d, 0xb2, 0x1b, 0xaf, 0xb0, 0x4b, 0xb5, 0x9b, 0x65, 0x3d, 0x71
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
      0xa7,
      0x34,
      0x92,
      0x1c,
      0xb6,
      0x3e,
      0x26,
      0x9b,
      0x88,
      0x3b,
      0x7a,
      0x8b,
      0x7f,
      0x3f,
      0x9c
    ] => Some((
      1629,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x46, 0xa3, 0x99, 0xc9, 0xda, 0xb2, 0x50, 0x5e, 0x73, 0x49, 0x3d, 0x2e, 0x95, 0xa0, 0xb9, 0x20, 0x53, 0x6d,
            0x5f, 0x89, 0xe9, 0x0d, 0x73, 0xc6, 0x2d, 0x12, 0x21, 0x6f, 0x8a, 0x9e, 0x61, 0x2b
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
      0xb5,
      0x5c,
      0xae,
      0x8c,
      0xeb,
      0x79,
      0x42,
      0xab,
      0x58,
      0x19,
      0x0e,
      0xec,
      0xca,
      0xe7,
      0x11,
      0x3e
    ] => Some((
      1630,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6d, 0x55, 0x96, 0x93, 0x87, 0x28, 0x0e, 0x54, 0xd8, 0xcb, 0xf4, 0x66, 0xca, 0xd4, 0xc3, 0xcc, 0x1b, 0x81,
            0x98, 0xb7, 0x29, 0x75, 0x29, 0xe1, 0xa3, 0xb2, 0x05, 0x72, 0x3b, 0xb6, 0xa4, 0xcf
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
      0x4f,
      0xe6,
      0x44,
      0xdc,
      0xdb,
      0x31,
      0x77,
      0xf0,
      0x7d,
      0x01,
      0xbf,
      0x63,
      0x60,
      0xc9,
      0xc5,
      0x34
    ] => Some((
      1631,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3d, 0x51, 0x6c, 0x86, 0xa7, 0xb2, 0x24, 0x00, 0xf8, 0xf3, 0x12, 0x5f, 0xed, 0x18, 0xf6, 0x45, 0x18, 0x16,
            0x55, 0x69, 0x5a, 0xfc, 0x87, 0x77, 0x19, 0x2d, 0xe8, 0xba, 0x63, 0xe3, 0xec, 0xa4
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
    1600 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentRecipeNote::open_recipe_by_recipe_id_internal_546dcf6084(
        receiver as *mut crate::native::client::ui::agent::AgentRecipeNote,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1601 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentRecipeNote::search_recipe_c461092ff5(
        receiver as *mut crate::native::client::ui::agent::AgentRecipeNote,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check(args, 1, 1, 8)?) as u8,
        (check_bool(args, 2)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1602 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentRecipeNote::search_recipe_by_item_id_ae317ac8c1(
        receiver as *mut crate::native::client::ui::agent::AgentRecipeNote,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1603 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentRecipeProductList::search_for_recipes_using_item_43b8724eb0(
        receiver as *mut crate::native::client::ui::agent::AgentRecipeProductList,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1604 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentRepair::change_repair_inventory_4aa24f5b22(
        receiver as *mut crate::native::client::ui::agent::AgentRepair,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1605 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentRetainerTask::open_retainer_task_result_4af68388c2(
        receiver as *mut crate::native::client::ui::agent::AgentRetainerTask,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::ui::agent::agent_retainer_task_members::Data
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1606 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentReturn::return_5af77d0d0b(
        receiver as *mut crate::native::client::ui::agent::AgentReturn,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1607 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentSalvage::item_list_refresh_6cf11644b0(
        receiver as *mut crate::native::client::ui::agent::AgentSalvage,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1608 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentSalvage::salvage_item_fb6c8b6ba7(
        receiver as *mut crate::native::client::ui::agent::AgentSalvage,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::InventoryItem,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1609 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentTelepotTown::teleport_to_aetheryte_177f77bd1d(
        receiver as *mut crate::native::client::ui::agent::AgentTelepotTown,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1610 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentTofuList::context_menu_options_54c5a9f29f(
        receiver as *mut crate::native::client::ui::agent::AgentTofuList,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkValue,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1611 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentTradeMultiple::add_item_quantity_9809b2d8af(
        receiver as *mut crate::native::client::ui::agent::AgentTradeMultiple,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::InventoryItem,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1612 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentTradeMultiple::confirm_32607ca43d(
        receiver as *mut crate::native::client::ui::agent::AgentTradeMultiple,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1613 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentTradeMultiple::get_slots_remaining_90a7b73d06(
        receiver as *mut crate::native::client::ui::agent::AgentTradeMultiple,
        context
      )
      .map(|result| value(5, result as u64))
      .map_err(status)
    }
    1614 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentTradeMultiple::open_cb64d6ae59(
        receiver as *mut crate::native::client::ui::agent::AgentTradeMultiple,
        context,
        (check_bool(args, 0)?) as u8,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 11, 8)?) as *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1615 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentTradeMultiple::refresh_addon_9e0130a14d(
        receiver as *mut crate::native::client::ui::agent::AgentTradeMultiple,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1616 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentTradeMultiple::remove_slot_6f4c9f5f20(
        receiver as *mut crate::native::client::ui::agent::AgentTradeMultiple,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1617 => {
      if args.len() != 6 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentTryon::try_on_b486360a64(
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 1, 8)?) as u8,
        (check(args, 3, 1, 8)?) as u8,
        (check(args, 4, 5, 32)?) as u32,
        (check_bool(args, 5)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1618 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentWKSMission::get_basic_missions_5757dbb78e(
        receiver as *mut crate::native::client::ui::agent::AgentWKSMission,
        context,
        (check(args, 0, 11, 8)?)
          as *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentwksmission_missionentry
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1619 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentWKSMission::get_critical_missions_0516f71b35(
        receiver as *mut crate::native::client::ui::agent::AgentWKSMission,
        context,
        (check(args, 0, 11, 8)?)
          as *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentwksmission_missionentry
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1620 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentWKSMission::get_master_missions_c1713defbc(
        receiver as *mut crate::native::client::ui::agent::AgentWKSMission,
        context,
        (check(args, 0, 11, 8)?)
          as *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentwksmission_missionentry
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1621 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentWKSMission::get_mission_log_fd0a95b827(
        receiver as *mut crate::native::client::ui::agent::AgentWKSMission,
        context,
        (check(args, 0, 11, 8)?)
          as *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentwksmission_missionentry
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1622 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentWKSMission::get_provisional_missions_98a2eeaeb6(
        receiver as *mut crate::native::client::ui::agent::AgentWKSMission,
        context,
        (check(args, 0, 11, 8)?)
          as *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentwksmission_missionentry
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1623 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentWKSMission::job_index_to_class_job_id_084c3497fc(
        receiver as *mut crate::native::client::ui::agent::AgentWKSMission,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(1, result as u64))
      .map_err(status)
    }
    1624 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentWKSMission::start_mission_8658a36fb6(
        receiver as *mut crate::native::client::ui::agent::AgentWKSMission,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1625 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentWorldTravel::setup_world_travel_info_3af3190291(
        receiver as *mut crate::native::client::ui::agent::AgentWorldTravel,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1626 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentXBMMonsterNotebook::handle_pet_list_packet_9bd3e20bbb(
        receiver as *mut crate::native::client::ui::agent::AgentXBMMonsterNotebook,
        context,
        (check(args, 0, 11, 8)?) as isize
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1627 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentXBMMonsterNotebook::is_pet_mirage_unlocked_ac6d509ce9(
        receiver as *mut crate::native::client::ui::agent::AgentXBMMonsterNotebook,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1628 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentXBMMonsterNotebook::is_pet_unlocked_98f647298e(
        receiver as *mut crate::native::client::ui::agent::AgentXBMMonsterNotebook,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1629 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentXBMMonsterNotebook::open_addon_fca734921c(
        receiver as *mut crate::native::client::ui::agent::AgentXBMMonsterNotebook,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1630 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentXBMMonsterNotebook::rebuild_pet_list_b55cae8ceb(
        receiver as *mut crate::native::client::ui::agent::AgentXBMMonsterNotebook,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1631 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentXBMMonsterNotebook::toggle_active_pet_addon_4fe644dcdb(
        receiver as *mut crate::native::client::ui::agent::AgentXBMMonsterNotebook,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
