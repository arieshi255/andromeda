use std::mem::{align_of, size_of};

use andromeda_ffxiv_generated_candidate::native::component::gui::AtkStageView;
use andromeda_ffxiv_generated_candidate::native::client::game::control::emote_controller_members::{EmoteDetails, EmoteDetailsBytes};
use andromeda_ffxiv_generated_candidate::native::common::math::Vector3 as NativeVector3;
use andromeda_ffxiv_generated_candidate::native::interop::framework::{Guid, Half, Vector3};

#[test]
fn odd_extent_stride_views_are_bounds_checked_and_distinct() {
    assert_eq!(size_of::<EmoteDetailsBytes>(), 33);
    assert_eq!(align_of::<EmoteDetailsBytes>(), 1);
    assert_eq!(EmoteDetailsBytes::SOURCE_EXTENT, 33);
    assert_eq!(EmoteDetailsBytes::SOURCE_STRIDE, 33);
    assert_eq!(size_of::<EmoteDetails>(), 0);

    let mut bytes = vec![0u8; 66];
    bytes[16..20].copy_from_slice(&0x1122_3344u32.to_le_bytes());
    bytes[20..22].copy_from_slice(&0x5566u16.to_le_bytes());
    bytes[49..53].copy_from_slice(&0xAABB_CCDDu32.to_le_bytes());
    let first = EmoteDetailsBytes::element_at(&bytes, 0).expect("first odd element");
    let second = EmoteDetailsBytes::element_at(&bytes, 1).expect("second odd element");
    assert_eq!(first.icon(), Some(0x1122_3344));
    assert_eq!(first.order(), Some(0x5566));
    assert_eq!(second.icon(), Some(0xAABB_CCDD));
    assert_ne!(first.icon(), second.icon());

    assert!(EmoteDetailsBytes::from_slice(&bytes[..32]).is_none());
    assert!(EmoteDetailsBytes::element_at(&bytes[..65], 1).is_none());
    assert!(EmoteDetailsBytes::element_at(&bytes, usize::MAX).is_none());
    assert!(EmoteDetailsBytes::element_at(&bytes, (-1i32) as usize).is_none());
    assert!(EmoteDetailsBytes::element_at(&bytes, 2).is_none());
}

#[test]
fn typed_fields_and_nested_owned_field_read_and_write_only_their_ranges() {
    let bytes = vec![0x5Au8; 33];
    let mut view = EmoteDetailsBytes::from_slice(&bytes).expect("owned odd view");
    assert_eq!(view.icon(), Some(0x5A5A_5A5A));
    assert_eq!(view.unlock_link(), Some(0x5A5A_5A5A));
    assert_eq!(view.diving(), Some(0x5A));

    let before = view.as_bytes().to_vec();
    assert!(view.set_icon(0x0102_0304));
    let after = view.as_bytes();
    for (index, (&old, &new)) in before.iter().zip(after).enumerate() {
        if (16..20).contains(&index) {
            assert_eq!(new, 0x0102_0304u32.to_le_bytes()[index - 16]);
        } else {
            assert_eq!(old, new, "setter changed unrelated byte {index}");
        }
    }
    assert_eq!(view.icon(), Some(0x0102_0304));

    let mut parent = vec![0u8; 2_328 + 8];
    let event = 0x1122_3344_5566_7788u64;
    parent[2_328..2_336].copy_from_slice(&event.to_le_bytes());
    let nested = AtkStageView::new(&parent)
        .viewport_event_manager()
        .expect("nested owned field");
    assert_eq!(nested.event as usize, event as usize);
}

#[test]
fn framework_value_types_preserve_independent_wire_contracts() {
    assert_eq!(Half::from_bits(0x7E01).to_bits(), 0x7E01);
    assert_eq!(Half::from_bits(0xFE00).to_bits(), 0xFE00);
    assert_eq!(Half::from_le_bytes([0x00, 0x80]).to_bits(), 0x8000);

    assert_eq!(size_of::<Guid>(), 16);
    let guid = Guid::from_le_components(0x1122_3344, 0x5566, 0x7788, [1, 2, 3, 4, 5, 6, 7, 8]);
    let data1 = guid.data1;
    let data2 = guid.data2;
    let data3 = guid.data3;
    let data4 = guid.data4;
    assert_eq!(guid.to_le_components(), (0x1122_3344, 0x5566, 0x7788, [1, 2, 3, 4, 5, 6, 7, 8]));
    let mut mixed_endian = [0u8; 16];
    mixed_endian[0..4].copy_from_slice(&data1.to_le_bytes());
    mixed_endian[4..6].copy_from_slice(&data2.to_le_bytes());
    mixed_endian[6..8].copy_from_slice(&data3.to_le_bytes());
    mixed_endian[8..].copy_from_slice(&data4);
    assert_eq!(&mixed_endian[..], &[0x44, 0x33, 0x22, 0x11, 0x66, 0x55, 0x88, 0x77, 1, 2, 3, 4, 5, 6, 7, 8]);

    assert_eq!(size_of::<Vector3>(), 12);
    assert_eq!(size_of::<NativeVector3>(), 16);
    assert_ne!(size_of::<Vector3>(), size_of::<NativeVector3>());
}
