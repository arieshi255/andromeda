use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xe4,
      0xb4,
      0x8a,
      0x9f,
      0xc6,
      0x76,
      0x7d,
      0x0b,
      0xa3,
      0x20,
      0x09,
      0xed,
      0xe6,
      0x24,
      0x7f,
      0x66
    ] => Some((
      1568,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x95, 0x88, 0x6b, 0xa9, 0x56, 0x5b, 0x1f, 0xe0, 0xfc, 0x30, 0x24, 0x4d, 0x52, 0x6d, 0x8b, 0x2c, 0x68, 0xea,
            0xfb, 0x70, 0x92, 0xd4, 0x10, 0x62, 0x25, 0xaa, 0xad, 0xe9, 0xe4, 0x86, 0xbe, 0x37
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
      0x0b,
      0x18,
      0x7b,
      0x8d,
      0xc7,
      0x69,
      0xa4,
      0x2b,
      0xb7,
      0xc8,
      0x04,
      0x51,
      0xa1,
      0x3e,
      0x8e,
      0xb8
    ] => Some((
      1569,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x28, 0xa5, 0x6f, 0xa2, 0xcd, 0x24, 0xcb, 0x71, 0x63, 0xa4, 0xbb, 0x5a, 0x53, 0xbd, 0xcd, 0x7d, 0x87, 0x01,
            0xa9, 0x33, 0xb7, 0x21, 0x99, 0x57, 0xf2, 0x62, 0x84, 0xef, 0x01, 0xc0, 0x02, 0x22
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
      0x0a,
      0xc8,
      0x0f,
      0x0c,
      0xba,
      0x14,
      0xdd,
      0x0c,
      0xeb,
      0x8a,
      0xbb,
      0xed,
      0xc6,
      0xda,
      0x88
    ] => Some((
      1570,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3d, 0x27, 0xda, 0x82, 0xf5, 0x01, 0x8f, 0x32, 0x36, 0x74, 0xab, 0x7b, 0x0f, 0x77, 0x96, 0xef, 0x04, 0x87,
            0x41, 0x78, 0xbc, 0x6d, 0x4d, 0x5d, 0xaa, 0x18, 0x4c, 0xb7, 0xc8, 0xb8, 0x06, 0xd0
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
      0x7a,
      0xe8,
      0xfd,
      0x0e,
      0xf7,
      0x2f,
      0x3f,
      0xc9,
      0xe8,
      0x27,
      0xdf,
      0x16,
      0x14,
      0x25,
      0x9f,
      0x26
    ] => Some((
      1571,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x74, 0x67, 0x07, 0x2d, 0x1c, 0x01, 0x58, 0xb9, 0x87, 0x99, 0x25, 0xdb, 0xe5, 0xf5, 0xf6, 0x3f, 0x56, 0x74,
            0x27, 0x4b, 0xa1, 0x87, 0x73, 0x73, 0x69, 0xde, 0xb2, 0x6c, 0x80, 0x04, 0x78, 0xc6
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
      0x64,
      0xb6,
      0xed,
      0x55,
      0x41,
      0x10,
      0x99,
      0x67,
      0x8c,
      0xae,
      0x5b,
      0x40,
      0x04,
      0x80,
      0x9b,
      0x03
    ] => Some((
      1572,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbe, 0x05, 0x3a, 0xd0, 0x9a, 0xef, 0x59, 0xc2, 0xb5, 0x97, 0xe2, 0xee, 0xa2, 0x4a, 0x1b, 0xbb, 0xf0, 0xf3,
            0xe4, 0x96, 0x87, 0xf8, 0x8b, 0xc1, 0xfd, 0x38, 0x46, 0xdc, 0x4f, 0x06, 0xe7, 0x2c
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
      0xa8,
      0x02,
      0xff,
      0xc9,
      0xab,
      0xb3,
      0x28,
      0x70,
      0xde,
      0x5d,
      0xc8,
      0x77,
      0x65,
      0x78,
      0x3c,
      0x1f
    ] => Some((
      1573,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbc, 0xc7, 0xb4, 0xf9, 0x50, 0xe3, 0x99, 0x3a, 0x22, 0xfe, 0x35, 0x35, 0xa4, 0x3a, 0xfd, 0x4e, 0x5e, 0x4a,
            0x33, 0xc7, 0x66, 0xcc, 0x27, 0x3f, 0x3f, 0xc1, 0xb6, 0x01, 0xff, 0x79, 0xfd, 0x5b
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
      0x0a,
      0xe3,
      0x6f,
      0x54,
      0xf4,
      0x31,
      0xab,
      0x01,
      0xda,
      0x3a,
      0x47,
      0x29,
      0xf8,
      0x5a,
      0x0b,
      0x4f
    ] => Some((
      1574,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbc, 0xbe, 0x5a, 0x5a, 0xa2, 0xc9, 0x59, 0x9d, 0xd6, 0xdd, 0xed, 0x07, 0x2d, 0x9f, 0x8a, 0x35, 0x3d, 0xf9,
            0x5f, 0xd3, 0x85, 0x7f, 0x89, 0x6c, 0x9b, 0x1a, 0x48, 0xce, 0x37, 0xb9, 0xb4, 0x0e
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
      0xf2,
      0xc0,
      0xa8,
      0x46,
      0x2c,
      0xb1,
      0xcc,
      0x8a,
      0x03,
      0xaf,
      0x93,
      0xf7,
      0x4e,
      0x1b,
      0xbb
    ] => Some((
      1575,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x54, 0x65, 0xcf, 0x4d, 0x9e, 0xe2, 0x21, 0x62, 0x88, 0xa4, 0xa4, 0x37, 0x11, 0x23, 0xf2, 0x41, 0x21, 0x31,
            0xc4, 0x3b, 0x94, 0x9d, 0x27, 0x72, 0x25, 0x38, 0x51, 0xd5, 0xe5, 0x9c, 0xbc, 0x8f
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
      0xd4,
      0x54,
      0x76,
      0xdc,
      0x0c,
      0x24,
      0xdf,
      0x6b,
      0x76,
      0xd4,
      0xc4,
      0x22,
      0xfc,
      0x8e,
      0x6b,
      0x91
    ] => Some((
      1576,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x40, 0x2e, 0x43, 0x80, 0x3b, 0x86, 0x00, 0x81, 0x6c, 0x11, 0xe0, 0xcf, 0x09, 0x5f, 0x83, 0x58, 0xe1, 0x50,
            0xb0, 0x00, 0xaf, 0xfe, 0xf3, 0x5f, 0x83, 0xaf, 0x4a, 0x0f, 0x33, 0xb1, 0x2d, 0x44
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
      0x5c,
      0xe9,
      0x41,
      0xfe,
      0xfa,
      0xba,
      0x93,
      0x9d,
      0x10,
      0x0d,
      0x7c,
      0x9e,
      0x4f,
      0xc2,
      0x3a,
      0x5f
    ] => Some((
      1577,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x89, 0x5f, 0x12, 0xb3, 0x79, 0x23, 0x6a, 0x8a, 0xf5, 0x3f, 0xf7, 0x3b, 0x60, 0x86, 0x68, 0x8e, 0x2b, 0xf0,
            0xe0, 0xad, 0x7e, 0x25, 0xbf, 0x06, 0xf5, 0x83, 0x64, 0xef, 0x86, 0x7b, 0x6d, 0x20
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
      0x42,
      0xab,
      0xfc,
      0xa9,
      0x49,
      0x2c,
      0xfe,
      0xf3,
      0xfe,
      0x44,
      0x8d,
      0x5f,
      0xc9,
      0x5a,
      0xa7,
      0x31
    ] => Some((
      1578,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x7b, 0x43, 0x5f, 0xc5, 0x3a, 0x39, 0x6a, 0xfd, 0xc1, 0x69, 0xb2, 0xcf, 0x0c, 0x95, 0x5f, 0x6c, 0x83, 0xf5,
            0x62, 0x16, 0x36, 0xb0, 0x7f, 0x1e, 0x66, 0xc1, 0x1c, 0xfa, 0x0a, 0xab, 0x04, 0x6b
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
      0x5a,
      0xd8,
      0xc8,
      0xf3,
      0x51,
      0xd4,
      0xac,
      0xa6,
      0xb0,
      0x47,
      0xfe,
      0x53,
      0xf6,
      0xae,
      0x43,
      0xd3
    ] => Some((
      1579,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xef, 0x19, 0x9c, 0x4d, 0xd5, 0xbd, 0x90, 0xee, 0x1c, 0x0e, 0x90, 0x3a, 0xf9, 0x94, 0xfb, 0x72, 0xdb, 0xe8,
            0x7b, 0x29, 0xd7, 0x2d, 0xd4, 0xd0, 0xb9, 0xe1, 0x99, 0x68, 0x10, 0x33, 0xb2, 0xdf
          ]
        },
        argument_count: 6,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x3f,
      0x36,
      0x3c,
      0x34,
      0x83,
      0xba,
      0x7f,
      0x5b,
      0x68,
      0xc1,
      0xac,
      0x83,
      0x09,
      0x3a,
      0xac,
      0xd4
    ] => Some((
      1580,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf8, 0x2a, 0x89, 0x32, 0x3b, 0xe9, 0xff, 0xf3, 0xe6, 0xb1, 0x94, 0x65, 0x14, 0xa2, 0x08, 0xc8, 0x93, 0xeb,
            0xf5, 0x2a, 0x2a, 0xb7, 0x68, 0x64, 0x3b, 0xba, 0x10, 0x86, 0xa0, 0x21, 0xf1, 0xe7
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
      0xd4,
      0x1d,
      0x46,
      0xff,
      0xaf,
      0x52,
      0xa0,
      0xd0,
      0x45,
      0x7a,
      0x0f,
      0x00,
      0x28,
      0xdc,
      0x82,
      0x0d
    ] => Some((
      1581,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4e, 0xb6, 0xbd, 0xc0, 0x70, 0x85, 0x16, 0xce, 0xf1, 0x12, 0xba, 0x1e, 0xeb, 0x3c, 0xe3, 0x25, 0xd7, 0xab,
            0xc7, 0x84, 0x2d, 0x65, 0x16, 0x2f, 0x60, 0xfe, 0xc0, 0xab, 0xb0, 0xcf, 0xc1, 0x55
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
      0x62,
      0x52,
      0x8e,
      0xc8,
      0x92,
      0x24,
      0x58,
      0x5a,
      0x4b,
      0x5f,
      0x86,
      0x99,
      0x0b,
      0xd1,
      0xca,
      0x05
    ] => Some((
      1582,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x45, 0x8e, 0x31, 0xfd, 0xc0, 0xa5, 0xf3, 0xf7, 0x62, 0x5d, 0x4b, 0xd7, 0x8a, 0xb6, 0x76, 0x04, 0xbe, 0x0b,
            0x9f, 0x69, 0x7f, 0x1e, 0x4a, 0x22, 0x8c, 0x7a, 0x0a, 0xa1, 0x9d, 0x05, 0xb1, 0x49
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
      0x88,
      0xbd,
      0x0c,
      0x8b,
      0x2d,
      0xd7,
      0xc9,
      0xa3,
      0xab,
      0x53,
      0x7e,
      0xc8,
      0x76,
      0x84,
      0x51,
      0xf9
    ] => Some((
      1583,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x51, 0xda, 0xbe, 0xfe, 0xf3, 0x2d, 0xbe, 0x98, 0xe2, 0x8d, 0x61, 0x0b, 0xb2, 0x27, 0x97, 0xcf, 0xfb, 0x99,
            0xb9, 0xd0, 0x9d, 0x52, 0x0f, 0x6e, 0x97, 0x19, 0x78, 0x1c, 0xe5, 0x3e, 0x52, 0xdc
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
      0x59,
      0xdb,
      0x0b,
      0xf2,
      0xd5,
      0x2f,
      0x7b,
      0x47,
      0x54,
      0x43,
      0xfc,
      0xb1,
      0xa7,
      0x4b,
      0x01,
      0x9b
    ] => Some((
      1584,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xed, 0x52, 0x93, 0x9d, 0xe5, 0x08, 0x96, 0x83, 0x39, 0xb1, 0x01, 0xa0, 0x87, 0xa8, 0x14, 0xd6, 0xc0, 0x79,
            0x7a, 0xa9, 0xf6, 0x5d, 0x08, 0xb4, 0x75, 0xb3, 0xee, 0xf2, 0x9f, 0xcf, 0x24, 0x15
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
      0x58,
      0x99,
      0xce,
      0x95,
      0xed,
      0x75,
      0x17,
      0xe8,
      0xea,
      0xc9,
      0x82,
      0x86,
      0xff,
      0x7b,
      0x1a,
      0xf1
    ] => Some((
      1585,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xca, 0xbd, 0x56, 0x2f, 0xc4, 0x6f, 0x7a, 0xaa, 0x61, 0x56, 0x52, 0x47, 0x2f, 0xdd, 0x45, 0x1a, 0xdc, 0x0b,
            0x10, 0x60, 0x5e, 0xf7, 0xba, 0xc6, 0x78, 0xa9, 0xa6, 0xdb, 0x73, 0x95, 0x11, 0xee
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
      0xc0,
      0x8f,
      0x3b,
      0x32,
      0x70,
      0xc2,
      0x74,
      0x6f,
      0x6d,
      0xd4,
      0x8d,
      0x2f,
      0x88,
      0xa5,
      0x4c,
      0x64
    ] => Some((
      1586,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb5, 0x77, 0xe5, 0xb0, 0x46, 0xca, 0xe2, 0xf6, 0x2d, 0xb0, 0x11, 0xe4, 0x87, 0x2a, 0x19, 0x3f, 0x9d, 0x0d,
            0x58, 0xa3, 0x74, 0x3e, 0xdc, 0x34, 0xcf, 0x5e, 0x61, 0x7e, 0xc2, 0x5d, 0xe4, 0x63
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
      0xac,
      0x91,
      0x38,
      0x48,
      0xf7,
      0x98,
      0xac,
      0xf0,
      0x13,
      0xcc,
      0x26,
      0x5d,
      0x50,
      0x5a,
      0xf9,
      0x80
    ] => Some((
      1587,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa9, 0xcd, 0xf7, 0xbf, 0xc8, 0x9c, 0x43, 0x64, 0x42, 0x9b, 0x2c, 0xe8, 0xd9, 0xfd, 0x45, 0xdf, 0x17, 0x7c,
            0x9a, 0x68, 0xa9, 0x7a, 0x8f, 0x42, 0x54, 0xde, 0x9c, 0x95, 0xae, 0x04, 0x6f, 0x99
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
      0xdb,
      0x39,
      0x83,
      0x02,
      0x47,
      0x29,
      0x46,
      0x7c,
      0xd7,
      0xcd,
      0x36,
      0x71,
      0x9d,
      0xfb,
      0xc4,
      0xed
    ] => Some((
      1588,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x32, 0xa7, 0xdf, 0xa6, 0xb3, 0x83, 0x58, 0x69, 0x1e, 0x3e, 0x5b, 0x4f, 0xaa, 0xeb, 0x67, 0x42, 0xf7, 0x1e,
            0x62, 0x56, 0x73, 0x59, 0x81, 0x61, 0xae, 0x3c, 0xe5, 0x86, 0xdd, 0x0f, 0x66, 0x53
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
      0x99,
      0xa0,
      0x67,
      0xeb,
      0xe4,
      0xdc,
      0x04,
      0x84,
      0x06,
      0xaa,
      0x51,
      0xcd,
      0xc8,
      0x8a,
      0x57,
      0x06
    ] => Some((
      1589,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2a, 0x11, 0xb9, 0x9c, 0x8c, 0xf8, 0x4a, 0xa3, 0xa0, 0x83, 0x0f, 0xc0, 0x85, 0xf5, 0x27, 0x67, 0x23, 0x1c,
            0x1c, 0x44, 0x2a, 0x88, 0x03, 0x02, 0x87, 0xc7, 0x4d, 0x9c, 0xb7, 0x92, 0xcc, 0x31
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
      0xb3,
      0xf5,
      0xf5,
      0x69,
      0xf9,
      0x6a,
      0xa3,
      0x24,
      0x9a,
      0xf4,
      0x7a,
      0xdf,
      0x07,
      0x13,
      0x6e,
      0x53
    ] => Some((
      1590,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x36, 0xbd, 0x4a, 0x1a, 0xaa, 0x7f, 0xac, 0xd9, 0x58, 0x6b, 0x8f, 0xa9, 0xe7, 0x7e, 0x35, 0x4b, 0xec, 0x09,
            0x9f, 0x00, 0xe3, 0x45, 0xa8, 0x3d, 0xaf, 0x36, 0x2b, 0xcc, 0x3c, 0xeb, 0x4f, 0xd9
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
      0x74,
      0xc4,
      0xa8,
      0x2d,
      0xb0,
      0x28,
      0x87,
      0x29,
      0xd6,
      0x1f,
      0xd6,
      0x8b,
      0x82,
      0x3a,
      0x0d,
      0x25
    ] => Some((
      1591,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x60, 0x94, 0xa7, 0xf7, 0xb7, 0xd1, 0x0e, 0xe7, 0x36, 0xe7, 0x07, 0xd6, 0x75, 0xe1, 0x72, 0xbe, 0x33, 0x2d,
            0xa4, 0xba, 0x47, 0x07, 0x05, 0xb0, 0x12, 0x95, 0x7f, 0x3b, 0xf4, 0x5d, 0xca, 0x32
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
      0x88,
      0x1b,
      0xb4,
      0xe4,
      0x12,
      0xf6,
      0xb2,
      0xae,
      0x82,
      0x1e,
      0xac,
      0x46,
      0x9f,
      0x29,
      0x0f,
      0xbf
    ] => Some((
      1592,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xde, 0x72, 0x70, 0x29, 0xec, 0x32, 0x37, 0x07, 0xcd, 0x1f, 0x10, 0x05, 0x1f, 0x91, 0x7e, 0xee, 0x3e, 0x05,
            0xf5, 0x4a, 0x48, 0x22, 0xbc, 0xc8, 0x36, 0x74, 0xbc, 0x91, 0xde, 0x82, 0x7f, 0x82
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
      0xcd,
      0xfd,
      0xdd,
      0xb2,
      0xa7,
      0x26,
      0xb5,
      0x84,
      0xec,
      0xc3,
      0xef,
      0x34,
      0x43,
      0x88,
      0xc0,
      0xea
    ] => Some((
      1593,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa2, 0x31, 0xd3, 0x43, 0xdc, 0x90, 0x11, 0x78, 0xf1, 0x7d, 0x2d, 0xa7, 0x6c, 0xba, 0xe0, 0x78, 0x2c, 0x2d,
            0x0b, 0x85, 0xf4, 0x37, 0x96, 0x16, 0xc9, 0xf9, 0x78, 0x62, 0x20, 0x69, 0xa5, 0xb7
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
      0x4d,
      0x73,
      0xf3,
      0x0a,
      0xd5,
      0x1c,
      0xee,
      0xd5,
      0x7f,
      0x4d,
      0xe8,
      0xd9,
      0x04,
      0x25,
      0x02,
      0x6c
    ] => Some((
      1594,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb7, 0x27, 0x4e, 0xc9, 0x6d, 0xf8, 0xf6, 0xd8, 0xf3, 0xff, 0x6a, 0xa9, 0x2c, 0xf7, 0xcd, 0x26, 0x9b, 0x0a,
            0xd3, 0x4b, 0x86, 0x15, 0x44, 0x73, 0x47, 0x68, 0x93, 0xd4, 0xa7, 0x33, 0xda, 0xd6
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
      0xb8,
      0xc5,
      0x5c,
      0xf5,
      0x89,
      0x3e,
      0xcd,
      0xad,
      0x5c,
      0x8d,
      0xd0,
      0x8b,
      0x92,
      0xbe,
      0x16,
      0xa6
    ] => Some((
      1595,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd2, 0x25, 0x5a, 0x17, 0x50, 0x77, 0x8f, 0x68, 0xe0, 0x71, 0xcb, 0xf6, 0xa5, 0x28, 0xfe, 0x48, 0xd8, 0xfa,
            0xec, 0x0f, 0xa8, 0xee, 0x40, 0x99, 0xcb, 0x4f, 0xbe, 0xa5, 0x57, 0x20, 0xde, 0x5e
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
      0x41,
      0x21,
      0x46,
      0x04,
      0xc8,
      0x73,
      0x8f,
      0xfe,
      0x0e,
      0xf8,
      0x1f,
      0xee,
      0x61,
      0x8f,
      0x71,
      0xe5
    ] => Some((
      1596,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb7, 0xee, 0x33, 0xd5, 0x35, 0x65, 0xf6, 0x95, 0x09, 0xba, 0xcd, 0xf5, 0xcb, 0x76, 0x34, 0x0c, 0xc7, 0x06,
            0x79, 0xba, 0xce, 0x31, 0xc7, 0x4b, 0xeb, 0xc1, 0x27, 0xe1, 0xe4, 0x0d, 0x82, 0x62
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
      0xda,
      0x00,
      0x91,
      0xa5,
      0xea,
      0xf1,
      0xca,
      0x01,
      0x2c,
      0x1e,
      0x98,
      0x2a,
      0x94,
      0xa6,
      0x74
    ] => Some((
      1597,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc4, 0x2b, 0x0a, 0x12, 0xfa, 0xae, 0x4e, 0xdf, 0x76, 0x54, 0x7f, 0x57, 0x1b, 0xaf, 0xf4, 0xa3, 0x90, 0x6e,
            0x42, 0xc8, 0x47, 0xd6, 0x5e, 0xa5, 0x51, 0x43, 0x68, 0xc5, 0x0f, 0xec, 0xd9, 0x92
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
      0xce,
      0x15,
      0x37,
      0x1f,
      0x76,
      0x4f,
      0x4a,
      0x7b,
      0xce,
      0x34,
      0x1a,
      0x04,
      0xca,
      0xec,
      0x90,
      0x7c
    ] => Some((
      1598,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x66, 0x41, 0x12, 0xb3, 0x1a, 0x8e, 0xcc, 0x46, 0x1c, 0x15, 0x5f, 0x51, 0xbf, 0xf6, 0xb3, 0x34, 0x38, 0xdc,
            0x14, 0xb7, 0xb2, 0x59, 0x3b, 0x79, 0xf9, 0x3f, 0xea, 0xda, 0x3c, 0x67, 0x64, 0xd5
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
      0xae,
      0xc9,
      0x65,
      0xb6,
      0x03,
      0xac,
      0x9c,
      0x32,
      0x54,
      0x78,
      0x47,
      0x81,
      0xe6,
      0x9d,
      0x0b
    ] => Some((
      1599,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbb, 0x58, 0xc8, 0x4d, 0xdc, 0x18, 0x7f, 0xe3, 0x6e, 0x39, 0x4b, 0xb1, 0x00, 0x9a, 0x41, 0x9a, 0x89, 0x22,
            0xfe, 0x74, 0x0d, 0x27, 0x9f, 0xad, 0xcc, 0x0d, 0xc6, 0x6c, 0x02, 0xc5, 0xaf, 0xd0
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
    1568 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMKDInfo::open_map_for_dynamic_event_e4b48a9fc6(
        receiver as *mut crate::native::client::ui::agent::AgentMKDInfo,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1569 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMKDInfo::sync_knowledge_level_0b187b8dc7(
        receiver as *mut crate::native::client::ui::agent::AgentMKDInfo,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1570 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMKDSupportJob::get_job_settings_b20ac80f0c(
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 11, 8)?) as *mut u8,
        (check(args, 2, 11, 8)?) as *mut u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1571 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMKDSupportJob::update_job_settings_7ae8fd0ef7(
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 1, 8)?) as u8,
        (check(args, 2, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1572 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMKDSupportJobList::change_support_job_64b6ed5541(
        receiver as *mut crate::native::client::ui::agent::AgentMKDSupportJobList,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1573 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMacro::open_macro_a802ffc9ab(
        receiver as *mut crate::native::client::ui::agent::AgentMacro,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1574 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMcGuffin::can_open_mc_guffin_0ae36f54f4(
        receiver as *mut crate::native::client::ui::agent::AgentMcGuffin,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1575 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMcGuffin::open_mc_guffin_05f2c0a846(
        receiver as *mut crate::native::client::ui::agent::AgentMcGuffin,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1576 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMiragePrismMiragePlate::clear_item_data_d45476dc0c(
        receiver as *mut crate::native::client::ui::agent::AgentMiragePrismMiragePlate,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1577 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMiragePrismMiragePlate::open_for_gearset_5ce941fefa(
        receiver as *mut crate::native::client::ui::agent::AgentMiragePrismMiragePlate,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1578 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMiragePrismMiragePlate::set_item_stain_42abfca949(
        receiver as *mut crate::native::client::ui::agent::AgentMiragePrismMiragePlate,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 1, 8)?) as u8,
        (check(args, 2, 11, 8)?) as *mut crate::native::client::game::InventoryItem,
        (check(args, 3, 5, 32)?) as u32,
        (check(args, 4, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1579 => {
      if args.len() != 6 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMiragePrismMiragePlate::set_selected_item_stains_5ad8c8f351(
        receiver as *mut crate::native::client::ui::agent::AgentMiragePrismMiragePlate,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::InventoryItem,
        (check(args, 1, 1, 8)?) as u8,
        (check(args, 2, 5, 32)?) as u32,
        (check(args, 3, 11, 8)?) as *mut crate::native::client::game::InventoryItem,
        (check(args, 4, 1, 8)?) as u8,
        (check(args, 5, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1580 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMiragePrismPrismBox::populate_crystallize_and_fire_refresh_3f363c3483(
        receiver as *mut crate::native::client::ui::agent::AgentMiragePrismPrismBox,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1581 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMiragePrismPrismBox::update_items_d41d46ffaf(
        receiver as *mut crate::native::client::ui::agent::AgentMiragePrismPrismBox,
        context,
        (check_bool(args, 0)?) as u8,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1582 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMiragePrismPrismSetConvert::validate_items_62528ec892(
        receiver as *mut crate::native::client::ui::agent::AgentMiragePrismPrismSetConvert,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1583 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentModule::ctor_88bd0c8b2d(
        receiver as *mut crate::native::client::ui::agent::AgentModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::UIModule
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1584 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMonsterNote::open_with_data_59db0bf2d5(
        receiver as *mut crate::native::client::ui::agent::AgentMonsterNote,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 1, 8)?) as u8,
        (check(args, 2, 1, 8)?) as u8,
        (check(args, 3, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1585 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMutelist::is_muted_5899ce95ed(
        receiver as *mut crate::native::client::ui::agent::AgentMutelist,
        context,
        (check(args, 0, 7, 64)?) as u64
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1586 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentMutelist::remove_c08f3b3270(
        receiver as *mut crate::native::client::ui::agent::AgentMutelist,
        context,
        (check(args, 0, 7, 64)?) as u64,
        (check_bool(args, 1)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1587 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentNpcTrade::select_turn_in_slot_ac913848f7(
        receiver as *mut crate::native::client::ui::agent::AgentNpcTrade,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1588 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentPointMenu::create_context_db39830247(
        receiver as *mut crate::native::client::ui::agent::AgentPointMenu,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1589 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentPointMenu::send_entry_to_addon_99a067ebe4(
        receiver as *mut crate::native::client::ui::agent::AgentPointMenu,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1590 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentPurify::reduce_item_b3f5f569f9(
        receiver as *mut crate::native::client::ui::agent::AgentPurify,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::InventoryItem
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1591 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentPvPSpectator::update_addon_visibility_74c4a82db0(
        receiver as *mut crate::native::client::ui::agent::AgentPvPSpectator,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1592 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentQuestJournal::open_for_quest_881bb4e412(
        receiver as *mut crate::native::client::ui::agent::AgentQuestJournal,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 3, 16)?) as u16,
        (check_bool(args, 3)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1593 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentQuestJournal::show_on_map_cdfdddb2a7(
        receiver as *mut crate::native::client::ui::agent::AgentQuestJournal,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1594 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentQuickPanel::open_panel_4d73f30ad5(
        receiver as *mut crate::native::client::ui::agent::AgentQuickPanel,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check_bool(args, 1)?) as u8,
        (check_bool(args, 2)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1595 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentReadyCheck::end_ready_check_b8c55cf589(
        receiver as *mut crate::native::client::ui::agent::AgentReadyCheck,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1596 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentReadyCheck::initiate_ready_check_41214604c8(
        receiver as *mut crate::native::client::ui::agent::AgentReadyCheck,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1597 => {
      if args.len() != 5 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentRecipeItemContext::add_item_context_menu_entries_44da0091a5(
        receiver as *mut crate::native::client::ui::agent::AgentRecipeItemContext,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 1, 8)?) as u8,
        (check(args, 2, 11, 8)?) as *mut u8,
        (check(args, 3, 1, 8)?) as u8,
        (check(args, 4, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1598 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentRecipeMaterialList::open_by_recipe_id_ce15371f76(
        receiver as *mut crate::native::client::ui::agent::AgentRecipeMaterialList,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1599 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::agent::AgentRecipeNote::is_note_book_division_unlocked_31aec965b6(
        receiver as *mut crate::native::client::ui::agent::AgentRecipeNote,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
