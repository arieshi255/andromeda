use super::safety::{
  BoundedCountsPolicy, SafetyError, accept_probe, bounded_counts, bounded_span, decode_text, packed_integer, require_ok
};
use super::{Control, FROZEN_BINDING_COUNT, GameObject, PINNED_PROFILE_ID, SOURCE_BUILD, SOURCE_COMMIT};
use andromeda_abi::{AN_OK, AN_STATUS_BUFFER_TOO_SMALL, AN_STATUS_REVOKED};
use andromeda_ffxiv_api::native::client::game::control::Control as ApiControl;
use andromeda_ffxiv_api::native::client::game::object::GameObject as ApiGameObject;
use core::mem::size_of;

fn control_type_identity(value: &Control) -> &ApiControl {
  value
}

fn game_object_type_identity(value: &GameObject) -> &ApiGameObject {
  value
}

#[test]
fn sdk_exports_canonical_generated_types_and_pinned_metadata() {
  let _: fn(&Control) -> &ApiControl = control_type_identity;
  let _: fn(&GameObject) -> &ApiGameObject = game_object_type_identity;
  assert_eq!(SOURCE_COMMIT, "cbc865fb8a24b434db4437daa565e024e4285f7b");
  assert_eq!(SOURCE_BUILD, "2026.10.16.0000.0000");
  assert_eq!(FROZEN_BINDING_COUNT, 2_831);
  assert_ne!(PINNED_PROFILE_ID, 0);
  assert_eq!(size_of::<Control>(), 30_448);
  assert_eq!(size_of::<GameObject>(), 416);
}

#[test]
fn safety_helpers_decode_successfully_and_enforce_bounds() {
  assert_eq!(decode_text(b"A\x02\x55\x02\xaa\x03B").unwrap(), "AB");
  let mut cursor = 0;
  assert_eq!(packed_integer(&[0x55], &mut cursor).unwrap(), 0x54);
  assert_eq!(cursor, 1);
  cursor = 0;
  assert_eq!(packed_integer(&[0xf2, 0x12, 0x34], &mut cursor).unwrap(), 0x1234);
  assert_eq!(cursor, 3);
  cursor = 0;
  assert_eq!(
    packed_integer(&[0xf6, 0x12, 0x34, 0x56], &mut cursor).unwrap(),
    0x123456
  );
  assert_eq!(cursor, 4);
  assert_eq!(bounded_span(b"hello", 1, 3).unwrap(), b"ell");
  assert_eq!(
    bounded_counts(
      2,
      3,
      4,
      BoundedCountsPolicy {
        max_output_bytes: 16,
        reject_zero_records: true
      }
    )
    .unwrap(),
    (2, 3)
  );
  assert_eq!(decode_text(b"\x02").unwrap_err(), SafetyError::Malformed);
  assert_eq!(decode_text(b"\x02\x55\x01x").unwrap_err(), SafetyError::Malformed);
  assert_eq!(decode_text(b"\x02\x55\x01x\x03").unwrap_err(), SafetyError::Malformed);
  assert_eq!(decode_text(b"\x03").unwrap_err(), SafetyError::Malformed);
  assert_eq!(decode_text(&[0xff]).unwrap_err(), SafetyError::Malformed);
  assert_eq!(decode_text(&[0x01]).unwrap_err(), SafetyError::Malformed);
  assert_eq!(
    packed_integer(&[0xf2, 0x12], &mut 0).unwrap_err(),
    SafetyError::Malformed
  );
  assert_eq!(
    packed_integer(&[0xf6, 0x12, 0x34], &mut 0).unwrap_err(),
    SafetyError::Malformed
  );
  assert_eq!(packed_integer(&[0], &mut 0).unwrap_err(), SafetyError::Malformed);
  assert_eq!(bounded_span(b"hello", 4, 2).unwrap_err(), SafetyError::Malformed);
  assert_eq!(bounded_span(b"hello", u64::MAX, 1).unwrap_err(), SafetyError::Malformed);
  assert_eq!(
    bounded_counts(
      0,
      0,
      4,
      BoundedCountsPolicy {
        max_output_bytes: 16,
        reject_zero_records: true
      }
    )
    .unwrap_err(),
    SafetyError::LimitExceeded
  );
  assert_eq!(
    bounded_counts(
      2,
      9,
      4,
      BoundedCountsPolicy {
        max_output_bytes: 16,
        reject_zero_records: true
      }
    )
    .unwrap_err(),
    SafetyError::LimitExceeded
  );
  assert_eq!(
    bounded_counts(
      u32::MAX,
      0,
      usize::MAX,
      BoundedCountsPolicy {
        max_output_bytes: usize::MAX,
        reject_zero_records: true
      }
    )
    .unwrap_err(),
    SafetyError::LimitExceeded
  );
  assert_eq!(
    bounded_counts(
      1,
      u64::MAX,
      1,
      BoundedCountsPolicy {
        max_output_bytes: usize::MAX,
        reject_zero_records: true
      }
    )
    .unwrap_err(),
    SafetyError::LimitExceeded
  );
}

#[test]
fn safety_status_helpers_preserve_probe_and_final_call_contracts() {
  assert_eq!(accept_probe(AN_OK), Ok(()));
  assert_eq!(accept_probe(AN_STATUS_BUFFER_TOO_SMALL), Ok(()));
  assert_eq!(accept_probe(AN_STATUS_REVOKED), Err(AN_STATUS_REVOKED));
  assert_eq!(require_ok(AN_OK), Ok(()));
  assert_eq!(require_ok(AN_STATUS_BUFFER_TOO_SMALL), Err(AN_STATUS_BUFFER_TOO_SMALL));
  assert_eq!(require_ok(AN_STATUS_REVOKED), Err(AN_STATUS_REVOKED));
}
