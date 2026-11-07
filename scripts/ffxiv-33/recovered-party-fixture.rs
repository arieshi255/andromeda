#![cfg(all(target_arch = "x86_64", target_os = "windows"))]

use andromeda_ffxiv_generated_candidate::native::{
  binding_metadata::{ENTRY_0eae46f48b63, ENTRY_3d6a27f087ae, ENTRY_870ea5cb6d9e, ENTRY_a20c557eb40f},
  client::client::game::group::{PartyMember, PartyMemberView, PartyPrefix, PartyPrefixView},
  support::*
};
use std::{cell::Cell, ffi::c_void};

#[link(name = "party_fixture", kind = "static")]
unsafe extern "C" {
  fn party_fixture_reset();
  fn party_fixture_object() -> *mut c_void;
  fn party_fixture_calls(which: u32) -> u64;
  fn party_fixture_receiver() -> usize;
  fn party_fixture_argument() -> u64;
  fn party_fixture_shrink();
  fn party_fixture_empty();
  fn party_fixture_index(receiver: *mut c_void, index: i32) -> *mut c_void;
  fn party_fixture_entity(receiver: *mut c_void, entity: u32) -> *mut c_void;
  fn party_fixture_content(receiver: *mut c_void, content: u64) -> *mut c_void;
  fn party_fixture_alliance(receiver: *mut c_void, index: i32) -> *mut c_void;
}

const EXTENT: usize = 0x3320;
const STRIDE: usize = 0x220;
const MODULE: u64 = 0x4646_585f_4d41_494e;

struct Fixture {
  profile: BindingProfile,
  admission: Admission,
  generation: Cell<u64>,
  readable: Cell<u64>,
  object: u64,
  code: [u64; 4]
}

fn contains(base: u64, size: u64, address: u64, length: u64) -> bool {
  address
    .checked_sub(base)
    .is_some_and(|offset| offset <= size && length <= size - offset)
}

impl NativeProvider for Fixture {
  fn identity(&self) -> ModuleIdentity {
    let base = *self.code.iter().min().unwrap();
    ModuleIdentity {
      profile_id: 0x3333,
      module_id: MODULE,
      image_base: base,
      image_size: self.code.iter().max().unwrap() + 32 - base
    }
  }
  fn generation(&self) -> u64 {
    self.generation.get()
  }
  fn binding_profile(&self) -> Result<&BindingProfile, ProviderError> {
    Ok(&self.profile)
  }
  fn acquire_admission(&self) -> Result<AdmissionGuard, ProviderError> {
    self.admission.admit().map_err(|_| ProviderError::Unavailable)
  }
  fn is_readable(&self, address: u64, length: u64) -> bool {
    contains(self.object, self.readable.get(), address, length) ||
      self.code.iter().any(|&code| contains(code, 32, address, length))
  }
  fn read_exact(&self, address: u64, output: &mut [u8]) -> Result<(), ProviderError> {
    if !self.is_readable(address, output.len() as u64) {
      return Err(ProviderError::ReadFailed);
    }
    unsafe {
      std::ptr::copy_nonoverlapping(address as *const u8, output.as_mut_ptr(), output.len());
    }
    Ok(())
  }
  fn find_signature(&self, signature: &Signature<'_>) -> Result<Vec<u64>, ProviderError> {
    // Direct-call preparation resolves retained fixture code before admission.
    Ok(
      self
        .code
        .iter()
        .copied()
        .filter(|&code| signature.matches(unsafe { std::slice::from_raw_parts(code as *const u8, 32) }))
        .collect()
    )
  }
  fn is_executable(&self, address: u64, domain: TargetDomain) -> bool {
    self.code.contains(&address) && domain == TargetDomain::MainExecutable
  }
}

fn content(index: usize) -> u64 {
  if index == 2 { 0 } else { ((index as u64 + 1) << 32) | 0x89abcdef }
}

fn check_member(bytes: &[u8], index: usize) {
  let view = PartyMemberView::new(bytes).unwrap();
  let i = index as u32;
  assert_eq!(view.flags(), Some(if i == 7 { 0 } else { 0xad }));
  assert_eq!(view.position_x(), Some(i as f32 + 0.25));
  assert_eq!(view.position_y(), Some(-(i as f32) - 0.5));
  assert_eq!(view.position_z(), Some(i as f32 + 0.75));
  assert_eq!(view.entity_id(), Some(if i == 3 { 0xe0000000 } else { 0x80000000 + i }));
  assert_eq!(view.parent_entity_id(), Some(0x91000000 + i));
  assert_eq!(view.content_id(), Some(content(index)));
  let name = view._name().unwrap();
  assert_eq!(name[..63], [b'A' + i as u8; 63]);
  assert_eq!(name[63], 0);
  assert_eq!(
    (view.sex(), view.class_job(), view.role(), view.level()),
    (Some(1), Some(19 + i as u8), Some((i % 3) as u8), Some(60 - i as u8))
  );
  assert_eq!(
    (view.current_hp(), view.max_hp()),
    (Some(0x12345678 + i), Some(0x87654321 + i))
  );
  assert_eq!(
    (view.current_mp(), view.max_mp()),
    (Some(0x8123 + i as u16), Some(0xfedc - i as u16))
  );
  assert_eq!(
    (view.tp(), view.territory_type_id()),
    (Some(1000 - i as u16), Some(418 + i as u16))
  );
  assert_eq!((view.object_kind(), view.buddy_command()), (Some(1), Some(i as u8)));
  assert_eq!(
    (view.character_index(), view.pet_entity_id()),
    (Some(99 - i), Some(0x92000000 + i))
  );
  assert!(PartyMemberView::new(&bytes[..STRIDE - 1]).is_none());
}

#[test]
fn recovered_party_layout_and_typed_lookups_cross_win64_abi() {
  println!("RECOVERED_PARTY_BODY_ENTERED");
  unsafe {
    party_fixture_reset();
  }
  let code = [
    party_fixture_index as *const () as u64,
    party_fixture_entity as *const () as u64,
    party_fixture_content as *const () as u64,
    party_fixture_alliance as *const () as u64
  ];
  let mut entries = [
    ENTRY_3d6a27f087ae,
    ENTRY_870ea5cb6d9e,
    ENTRY_0eae46f48b63,
    ENTRY_a20c557eb40f
  ];
  for (entry, address) in entries.iter_mut().zip(code) {
    let bytes = unsafe { std::slice::from_raw_parts(address as *const u8, 32) };
    let signature = Signature::new(Box::leak(bytes.to_vec().into_boxed_slice()), &[0xff; 32]);
    // Substitute only fixture routing; generated ABI/layout contracts are intact.
    entry.route = BindingRoute::Direct(DirectRoute {
      module_id: MODULE,
      signature,
      domain: TargetDomain::MainExecutable
    });
  }
  let mut fixture = Fixture {
    profile: BindingProfile::new(0x3333, Box::leak(entries.to_vec().into_boxed_slice())),
    admission: Admission::new(),
    generation: Cell::new(1),
    readable: Cell::new(EXTENT as u64),
    object: unsafe { party_fixture_object() as u64 },
    code
  };
  let receiver = fixture.object as *mut PartyPrefix;
  let copy = unsafe { std::slice::from_raw_parts(fixture.object as *const u8, EXTENT) }.to_vec();
  let view = PartyPrefixView::new(&copy).unwrap();
  assert_eq!(
    (view.party_id(), view.chat_channel_id()),
    (Some(0xfedcba9876543210), Some(0x123456789abcdef0))
  );
  assert_eq!(
    (view.leader_index(), view.member_count(), view.is_alliance()),
    (Some(7), Some(8), Some(0))
  );
  assert!(PartyPrefixView::new(&copy[..EXTENT - 1]).is_none());
  for (i, member) in view._members().unwrap().iter().enumerate() {
    check_member(member.as_bytes(), i);
  }
  for (i, member) in view._alliance_members().unwrap().iter().enumerate() {
    check_member(member.as_bytes(), i + 8);
  }

  let mut expected_calls = [0u64; 4];
  macro_rules! invoke {
    ($which:expr, $method:ident, $argument:expr, $expected:expr) => {{
      let context = unsafe { NativeExecutionContext::new(&fixture) };
      let result = unsafe { PartyPrefix::$method(receiver, &context, $argument) }.unwrap();
      let expected: Option<usize> = $expected;
      assert_eq!(
        result as usize,
        expected.map_or(0, |i| fixture.object as usize + i * STRIDE)
      );
      expected_calls[$which] += 1;
      assert_eq!(unsafe { party_fixture_calls($which as u32) }, expected_calls[$which]);
      assert_eq!(unsafe { party_fixture_receiver() } as u64, fixture.object);
      assert_eq!(fixture.admission.active(), 0);
    }};
  }
  for (index, expected) in [
    (i32::MIN, None),
    (-1, None),
    (0, Some(0)),
    (7, Some(7)),
    (8, None),
    (i32::MAX, None)
  ] {
    invoke!(0, get_member_from_index_3d6a27f087, index, expected);
    assert_eq!(unsafe { party_fixture_argument() }, index as u32 as u64);
  }
  for (entity, expected) in [
    (0x80000000, Some(0)),
    (0x80000007, Some(7)),
    (0xe0000000, None),
    (u32::MAX, None)
  ] {
    invoke!(1, get_member_from_entity_id_870ea5cb6d, entity, expected);
    assert_eq!(unsafe { party_fixture_argument() }, entity as u64);
  }
  for (id, expected) in [
    (content(0), Some(0)),
    (content(1), Some(1)),
    (0, Some(2)),
    (content(7), Some(7)),
    (u64::MAX, None)
  ] {
    invoke!(2, get_member_from_chara_id_0eae46f48b, id, expected);
    assert_eq!(unsafe { party_fixture_argument() }, id);
  }
  for (index, expected) in [
    (i32::MIN, None),
    (-1, None),
    (0, Some(8)),
    (15, Some(23)),
    (16, None),
    (i32::MAX, None)
  ] {
    invoke!(3, get_alliance_member_from_index_a20c557eb4, index, expected);
    assert_eq!(unsafe { party_fixture_argument() }, index as u32 as u64);
  }
  unsafe {
    party_fixture_shrink();
  }
  invoke!(0, get_member_from_index_3d6a27f087, 4, None);
  invoke!(1, get_member_from_entity_id_870ea5cb6d, 0x80000007, None);
  invoke!(2, get_member_from_chara_id_0eae46f48b, content(7), None);
  assert_eq!(view.member_count(), Some(8), "previous copy remains stable");
  unsafe {
    party_fixture_empty();
  }
  invoke!(0, get_member_from_index_3d6a27f087, 0, None);
  invoke!(1, get_member_from_entity_id_870ea5cb6d, 0x80000000, None);
  invoke!(2, get_member_from_chara_id_0eae46f48b, 0, None);
  invoke!(3, get_alliance_member_from_index_a20c557eb4, 0, Some(8));

  fn rejected(f: &Fixture, r: *mut PartyPrefix, context: &NativeExecutionContext<'_, Fixture>) {
    let results: [Result<*mut PartyMember, CallError>; 4] = unsafe {
      [
        PartyPrefix::get_member_from_index_3d6a27f087(r, context, 0),
        PartyPrefix::get_member_from_entity_id_870ea5cb6d(r, context, 0),
        PartyPrefix::get_member_from_chara_id_0eae46f48b(r, context, 0),
        PartyPrefix::get_alliance_member_from_index_a20c557eb4(r, context, 0)
      ]
    };
    assert!(results.iter().all(Result::is_err));
    assert!(f.admission.is_quiescent());
  }
  let context = unsafe { NativeExecutionContext::new(&fixture) };
  rejected(&fixture, std::ptr::null_mut(), &context);
  fixture.generation.set(2);
  rejected(&fixture, receiver, &context);
  drop(context);
  fixture.profile.profile_id = 0x3334;
  let context = unsafe { NativeExecutionContext::new(&fixture) };
  rejected(&fixture, receiver, &context);
  drop(context);
  fixture.profile.profile_id = 0x3333;
  let saved_entries = fixture.profile.entries;
  fixture.profile.entries = &[];
  let context = unsafe { NativeExecutionContext::new(&fixture) };
  rejected(&fixture, receiver, &context);
  drop(context);
  fixture.profile.entries = saved_entries;
  fixture.admission.close();
  let context = unsafe { NativeExecutionContext::new(&fixture) };
  rejected(&fixture, receiver, &context);
  for (i, calls) in expected_calls.iter().enumerate() {
    assert_eq!(unsafe { party_fixture_calls(i as u32) }, *calls);
  }
  println!(
    "RECOVERED_PARTY_BODY_DONE members=24 fields_per_member=22 calls={expected_calls:?} rejected=20 rejected_native_calls=0"
  );
}
