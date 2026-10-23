use super::*;
use andromeda_abi::{
  ABI_MAJOR, ABI_MINOR, AN_OK, AN_STATUS_BUFFER_TOO_SMALL, AN_STATUS_NOT_FOUND, AN_STATUS_NOT_READY, AN_STATUS_REVOKED,
  AN_STATUS_VERSION, AnHeader, AnHostV1, AnStatus, AnStr
};
use andromeda_ffxiv_api::{FFXIV_PLAYER_FLAG_BEST_EFFORT, GAME_FFXIV_PLAYER};
use core::ffi::c_void;
use core::mem::{MaybeUninit, size_of};
use core::ptr;
use core::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::Mutex;

static STATUS: AtomicI32 = AtomicI32::new(AN_OK);
static AVAILABLE: AtomicBool = AtomicBool::new(true);
static REVOKED: AtomicBool = AtomicBool::new(false);
static TEST_LOCK: Mutex<()> = Mutex::new(());

#[repr(C)]
struct ExtendedTable {
  table: AnFfxivPlayerV1,
  trailing: u64
}

unsafe extern "C" fn snapshot_callback(
  context: *mut c_void,
  output: *mut AnFfxivPlayerSnapshotV1,
  capacity: u32
) -> AnStatus {
  if context as usize == 1 && REVOKED.load(Ordering::Acquire) {
    return AN_STATUS_REVOKED;
  }
  let status = STATUS.load(Ordering::Acquire);
  if status != AN_OK {
    return status;
  }
  if output.is_null() || capacity < size_of::<AnFfxivPlayerSnapshotV1>() as u32 {
    return AN_STATUS_BUFFER_TOO_SMALL;
  }
  let mut name = [0u8; 64];
  name[..7].copy_from_slice(b"Warrior");
  unsafe {
    ptr::write_unaligned(
      output,
      AnFfxivPlayerSnapshotV1 {
        header: AnHeader {
          struct_size: size_of::<AnFfxivPlayerSnapshotV1>() as u32,
          major: FFXIV_PLAYER_MAJOR,
          minor: ABI_MINOR
        },
        sampled_at_ns: 123_456,
        sequence: 9,
        module_generation: 17,
        entity_id: 0x1234,
        health: 80,
        max_health: 100,
        mana: 40,
        max_mana: 60,
        current_world: 42,
        home_world: 7,
        class_job: 19,
        level: 90,
        reserved: [0; 2],
        flags: FFXIV_PLAYER_FLAG_BEST_EFFORT,
        name_len: 7,
        name_utf8: name
      }
    );
  }
  AN_OK
}

static EXTENDED_TABLE: ExtendedTable = ExtendedTable {
  table: AnFfxivPlayerV1 {
    header: AnHeader {
      struct_size: size_of::<ExtendedTable>() as u32,
      major: FFXIV_PLAYER_MAJOR,
      minor: ABI_MINOR
    },
    snapshot: Some(snapshot_callback)
  },
  trailing: 0xC0DE
};

unsafe extern "C" fn query(
  context: *mut c_void,
  name: AnStr,
  requested_major: u32,
  min_minor: u32,
  min_size: u32,
  output: *mut *const c_void
) -> AnStatus {
  if output.is_null() || requested_major != FFXIV_PLAYER_MAJOR || min_minor > ABI_MINOR {
    return AN_STATUS_VERSION;
  }
  unsafe { *output = ptr::null() };
  if name.ptr.is_null() || name.len != GAME_FFXIV_PLAYER.len() as u64 {
    return AN_STATUS_NOT_FOUND;
  }
  let bytes = unsafe { core::slice::from_raw_parts(name.ptr, name.len as usize) };
  if bytes != GAME_FFXIV_PLAYER || !AVAILABLE.load(Ordering::Acquire) || min_size > size_of::<ExtendedTable>() as u32 {
    return AN_STATUS_NOT_FOUND;
  }
  unsafe { *output = (&EXTENDED_TABLE.table as *const AnFfxivPlayerV1).cast() };
  let _ = context;
  AN_OK
}

fn make_host(context: *mut c_void) -> AnHostV1 {
  AnHostV1 {
    header: AnHeader {
      struct_size: size_of::<AnHostV1>() as u32,
      major: ABI_MAJOR,
      minor: ABI_MINOR
    },
    session_context: context,
    log: None,
    query_interface: Some(query)
  }
}

#[test]
fn snapshot_normalizes_extended_table_and_preserves_failures() {
  let _lock = TEST_LOCK.lock().unwrap();
  STATUS.store(AN_OK, Ordering::Release);
  AVAILABLE.store(true, Ordering::Release);
  REVOKED.store(false, Ordering::Release);
  let raw = make_host(ptr::null_mut());
  let host = unsafe { Host::from_raw(&raw) }.expect("valid host");
  let player = host.ffxiv_player().expect("player interface");
  let snapshot = player.snapshot().expect("snapshot");
  assert_eq!(snapshot.sampled_at_ns, 123_456);
  assert_eq!(snapshot.sequence, 9);
  assert_eq!(snapshot.module_generation, 17);
  assert_eq!(snapshot.entity_id, 0x1234);
  assert_eq!(snapshot.health, 80);
  assert_eq!(snapshot.max_health, 100);
  assert_eq!(snapshot.mana, 40);
  assert_eq!(snapshot.max_mana, 60);
  assert_eq!(snapshot.current_world, 42);
  assert_eq!(snapshot.home_world, 7);
  assert_eq!(snapshot.class_job, 19);
  assert_eq!(snapshot.level, 90);
  assert_eq!(snapshot.flags, FFXIV_PLAYER_FLAG_BEST_EFFORT);
  assert_eq!(snapshot.name, "Warrior");

  STATUS.store(AN_STATUS_NOT_READY, Ordering::Release);
  assert_eq!(player.snapshot().unwrap_err(), Status(AN_STATUS_NOT_READY));
  STATUS.store(AN_OK, Ordering::Release);

  let mut short = [0xA5u8; size_of::<AnFfxivPlayerSnapshotV1>() + 8];
  let before = short;
  assert_eq!(
    unsafe {
      snapshot_callback(
        ptr::null_mut(),
        short.as_mut_ptr().cast(),
        (size_of::<AnFfxivPlayerSnapshotV1>() - 1) as u32
      )
    },
    AN_STATUS_BUFFER_TOO_SMALL
  );
  assert_eq!(short, before);

  let revoked_raw = make_host(1usize as *mut c_void);
  let revoked_host = unsafe { Host::from_raw(&revoked_raw) }.expect("valid revoked host");
  let revoked_player = revoked_host.ffxiv_player().expect("cached table");
  REVOKED.store(true, Ordering::Release);
  assert_eq!(revoked_player.snapshot().unwrap_err(), Status(AN_STATUS_REVOKED));
  REVOKED.store(false, Ordering::Release);
}

#[test]
fn snapshot_rejects_short_initialized_prefix_before_reading_header_versions() {
  let _lock = TEST_LOCK.lock().unwrap();
  let mut output = MaybeUninit::<AnFfxivPlayerSnapshotV1>::uninit();
  unsafe {
    ptr::write_unaligned(output.as_mut_ptr().cast::<u32>(), size_of::<u32>() as u32);
  }

  assert_eq!(
    parse_snapshot(output.as_ptr(), size_of::<AnFfxivPlayerSnapshotV1>() as u32).unwrap_err(),
    Status(AN_STATUS_VERSION)
  );
}

#[test]
fn snapshot_checks_header_only_before_reading_snapshot_fields() {
  let _lock = TEST_LOCK.lock().unwrap();
  let mut output = MaybeUninit::<AnFfxivPlayerSnapshotV1>::uninit();
  unsafe {
    ptr::write_unaligned(
      output.as_mut_ptr().cast::<AnHeader>(),
      AnHeader {
        struct_size: size_of::<AnHeader>() as u32,
        major: FFXIV_PLAYER_MAJOR,
        minor: ABI_MINOR
      }
    );
  }

  assert_eq!(
    parse_snapshot(output.as_ptr(), size_of::<AnFfxivPlayerSnapshotV1>() as u32).unwrap_err(),
    Status(andromeda_abi::AN_STATUS_UNSUPPORTED)
  );
}

#[test]
fn snapshot_preserves_game_major_and_minor_version_policy() {
  let _lock = TEST_LOCK.lock().unwrap();
  let mut wrong_major = MaybeUninit::<AnFfxivPlayerSnapshotV1>::uninit();
  unsafe {
    ptr::write_unaligned(
      wrong_major.as_mut_ptr().cast::<AnHeader>(),
      AnHeader {
        struct_size: size_of::<AnHeader>() as u32,
        major: FFXIV_PLAYER_MAJOR + 1,
        minor: ABI_MINOR
      }
    );
  }
  assert_eq!(
    parse_snapshot(wrong_major.as_ptr(), size_of::<AnFfxivPlayerSnapshotV1>() as u32).unwrap_err(),
    Status(AN_STATUS_VERSION)
  );

  let mut lower_minor = MaybeUninit::<AnFfxivPlayerSnapshotV1>::uninit();
  unsafe {
    ptr::write_unaligned(
      lower_minor.as_mut_ptr().cast::<AnHeader>(),
      AnHeader {
        struct_size: size_of::<AnHeader>() as u32,
        major: FFXIV_PLAYER_MAJOR,
        minor: 0
      }
    );
  }
  assert_eq!(
    parse_snapshot(lower_minor.as_ptr(), size_of::<AnFfxivPlayerSnapshotV1>() as u32).unwrap_err(),
    Status(andromeda_abi::AN_STATUS_UNSUPPORTED)
  );
}

#[test]
fn unavailable_and_independent_major_negotiation_are_preserved() {
  let _lock = TEST_LOCK.lock().unwrap();
  AVAILABLE.store(false, Ordering::Release);
  let raw = make_host(ptr::null_mut());
  let host = unsafe { Host::from_raw(&raw) }.expect("valid host");
  assert!(matches!(host.ffxiv_player(), Err(Status(AN_STATUS_NOT_FOUND))));
  AVAILABLE.store(true, Ordering::Release);
  assert!(matches!(
    host.query_interface(
      GAME_FFXIV_PLAYER_NAME,
      FFXIV_PLAYER_MAJOR + 1,
      0,
      size_of::<AnHeader>() as u32
    ),
    Err(Status(AN_STATUS_VERSION))
  ));
}

const GAME_FFXIV_PLAYER_NAME: &str = "game.ffxiv.player";
