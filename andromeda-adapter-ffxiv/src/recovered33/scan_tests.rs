//! Inspect the exact installed image in a separate process without executing it.
use crate::{native_runtime::FfxivNativeRuntime, profiles};
use andromeda_common::services::CommonServices;
use andromeda_ffxiv_api::native::recovered33::binding_metadata::*;
use andromeda_native::support::{BindingRoute, NativeProvider};
use windows::{Win32::System::LibraryLoader::LoadLibraryW, core::PCWSTR};

#[test]
#[ignore = "requires the exact 3.3 executable; maps its image without running game code"]
fn installed_recovered_image_resolves_all_ten_signatures() {
  let path = std::env::var("ANDROMEDA_FFXIV_33_EXE").expect("read-only executable path");
  let wide = path.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
  // Windows loads EXEs without resolving static imports or calling their entrypoint.
  let _loaded = unsafe { LoadLibraryW(PCWSTR(wide.as_ptr())) }.expect("map executable for inspection");
  let services = CommonServices::new();
  let (metadata, module) = services.open_module_retained(0x3301, "ffxiv_dx11.exe").unwrap();
  let fingerprint = profiles::ffxiv_identity(metadata.sha256);
  let authorization = FfxivNativeRuntime::select_reviewed(&fingerprint).expect("exact production identity");
  let runtime = FfxivNativeRuntime::new(services.clone(), 0x3301, module, &fingerprint, authorization).unwrap();
  let mut address = metadata.base;
  while address < metadata.base + metadata.size {
    let region = services.query(address).unwrap();
    println!(
      "RECOVERED_33_SCAN_REGION rva={:#x} length={:#x} protection={:#x} state={:#x}",
      address - metadata.base,
      region.size,
      region.protection,
      region.state
    );
    address = region.base + region.size;
  }
  let expected = [
    0x9f0db0, 0x25410, 0x13b50, 0x2adcc, 0x5dad30, 0xcc6080, 0x98aa8, 0x15092, 0x1ccc0, 0xc5cbf0
  ];
  let mut index = 0;
  for entry in super::BINDINGS.entries {
    let signature = match entry.route {
      BindingRoute::Direct(route) => route.signature,
      BindingRoute::Static(route) => route.signature,
      BindingRoute::Virtual(_) => continue
    };
    let mask: Vec<_> = signature.mask().iter().map(|value| u8::from(*value != 0)).collect();
    let full_image = services.scan(
      0x3301,
      metadata.handle,
      metadata.generation,
      0,
      metadata.size,
      signature.bytes(),
      &mask,
      1
    );
    let text = runtime.provider().find_signature(&signature);
    println!(
      "RECOVERED_33_SCAN_COMPARE binding={:?} strict_full_image={full_image:?} text={text:?}",
      entry.id
    );
    assert_eq!(full_image.unwrap_err().status, andromeda_abi::AN_STATUS_PARTIAL);
    assert_eq!(
      text.expect("production typed-provider PE .text scan"),
      [metadata.base + expected[index]]
    );
    assert_eq!(
      runtime.provider().find_module_signature(&signature),
      Err(andromeda_native::support::ProviderError::ScanFailed),
      "a warm text cache must not satisfy a strict module scan"
    );
    index += 1;
  }
  assert_eq!(index, 10);
  let context = runtime.context().unwrap();
  let chat = context
    .prepare_hook::<Binding_fba0b11602ba>(None)
    .expect("production chat preparation");
  assert_eq!(chat.revalidate(&context).unwrap(), metadata.base + 0xc5cbf0);
  assert_eq!(
    context.prepare_data::<Binding_bcbe98c13595>().unwrap().data().address(),
    metadata.base + 0x15f61f0
  );
  assert_eq!(
    context.prepare_data::<Binding_e9f1e868d068>().unwrap().data().address(),
    metadata.base + 0x17a2790
  );
  context.prepare_data::<Binding_3cab855d1479>().unwrap();
  context.prepare_data::<Binding_e1ee960843c3>().unwrap();
  for (actual, expected) in [
    (
      context.prepare_data::<Binding_a757f79e8a4e>().unwrap().data().address(),
      0x17a3b20
    ),
    (
      context.prepare_data::<Binding_4098d7e8f12f>().unwrap().data().address(),
      0x15ba4c0
    ),
    (
      context.prepare_data::<Binding_98f55843adb9>().unwrap().data().address(),
      0x17a4608
    )
  ] {
    assert_eq!(actual, metadata.base + expected);
  }
  context.prepare_data::<Binding_b6f31e1a2248>().unwrap();
  println!(
    "RECOVERED_33_TEXT_SCAN_BODY_DONE signatures=10 chat_prepare=ok static_routes=8 whole_module=unfiltered native_game_calls=0"
  );
}
