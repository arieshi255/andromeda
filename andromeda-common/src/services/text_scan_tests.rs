use super::*;
use andromeda_native::support::{
  AbiContract, Binding, BindingEntry, BindingId, BindingKind, BindingProfile, BindingRoute, BindingSpec,
  CallingConvention, ContextError, DirectRoute, HiddenReturn, LayoutContract, ModuleIdentity, NativeExecutionContext,
  NativeProvider, ProviderError, ReceiverPlacement, Signature, TargetDomain, ValueCarrier
};
use windows::Win32::System::Memory::{
  PAGE_EXECUTE, PAGE_EXECUTE_READWRITE, PAGE_PROTECTION_FLAGS, PAGE_READWRITE, VirtualProtect
};

#[repr(C, align(4096))]
struct Page([u8; 4096]);
static mut DATA: Page = Page([0; 4096]);
#[used]
#[unsafe(link_section = ".text$an_scan")]
static TEXT_PAGE: Page = Page([0xcc; 4096]);

#[unsafe(naked)]
unsafe extern "system" fn target() -> u64 {
  core::arch::naked_asm!("mov rax, 0xa9641238ac724503", "mov rdx, 0x799612b5678aff11", "ret");
}

struct Protection(u64, usize, PAGE_PROTECTION_FLAGS);
impl Protection {
  fn set(address: u64, length: usize, protection: PAGE_PROTECTION_FLAGS) -> Self {
    let mut old = PAGE_READWRITE;
    unsafe { VirtualProtect(address as *const _, length, protection, &mut old) }.unwrap();
    Self(address, length, old)
  }
}
impl Drop for Protection {
  fn drop(&mut self) {
    let mut ignored = PAGE_READWRITE;
    unsafe { VirtualProtect(self.0 as *const _, self.1, self.2, &mut ignored) }.unwrap();
  }
}

const ID: BindingId = BindingId::new("fixture", "TextScan", "target", "() -> u64");
const ABI: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(64)
);
const LAYOUT: LayoutContract = LayoutContract::new(0x5151, 8, 8, 8);
struct Hook;
impl Binding for Hook {
  const SPEC: BindingSpec = BindingSpec::new(ID, BindingKind::Direct, ABI, LAYOUT);
}

#[test]
#[ignore = "changes module code-page protections; run alone in a fresh process"]
fn text_and_module_scans_keep_distinct_domains_caches_and_strict_reads() {
  let services = CommonServices::new();
  let (metadata, module) = services.open_module_retained(0x5151, "").unwrap();
  let text = module.lease.text.expect("real PE .text");
  let target = target as *const () as u64;
  let data = core::ptr::addr_of_mut!(DATA) as u64;
  let text_page = core::ptr::addr_of!(TEXT_PAGE) as u64;
  let text_start = metadata.base + text.offset;
  let text_end = text_start + text.length;
  assert!((text_start..text_end).contains(&target));
  assert!(text_page >= text_start && text_page + 4096 <= text_end);
  assert!(!(text_start..text_end).contains(&data));
  let mut pattern = vec![0; 21];
  assert_eq!(
    unsafe { services.read(target, pattern.as_mut_ptr(), 21) },
    (andromeda_abi::AN_OK, 21)
  );
  let pattern = Box::leak(pattern.into_boxed_slice());
  let signature = Signature::new(pattern, &[1; 21]);
  let entries = Box::leak(Box::new([BindingEntry::new(
    ID,
    ABI,
    LAYOUT,
    BindingRoute::Direct(DirectRoute {
      module_id: 51,
      signature,
      domain: TargetDomain::MainExecutable
    })
  )]));
  let profile = BindingProfile::new(0x5151, entries);
  let identity = unsafe {
    VerifiedNativeIdentity::from_verified_build(ModuleIdentity {
      profile_id: profile.profile_id,
      module_id: 51,
      image_base: metadata.base,
      image_size: metadata.size
    })
  };
  let provider = services
    .native_provider(0x5151, module.clone(), identity, &profile)
    .unwrap();

  unsafe { std::ptr::copy_nonoverlapping(pattern.as_ptr(), data as *mut u8, pattern.len()) };
  let mut all = provider.find_module_signature(&signature).unwrap();
  all.sort_unstable();
  let mut expected = vec![target, data];
  expected.sort_unstable();
  assert_eq!(all, expected);
  assert_eq!(provider.find_text_signature(&signature).unwrap(), [target]);
  assert_eq!(
    services
      .scan_text(0x5151, metadata.handle, metadata.generation, pattern, &[1; 21], 1)
      .unwrap(),
    [target]
  );
  let context = unsafe { NativeExecutionContext::new(&provider) };
  assert_eq!(
    context
      .prepare_hook::<Hook>(None)
      .unwrap()
      .revalidate(&context)
      .unwrap(),
    target
  );
  let cold = provider.test_scan_count();
  assert_eq!(provider.find_signature(&signature).unwrap(), [target]);
  assert_eq!(provider.test_scan_count(), cold);

  // A warm .text hit cannot satisfy the module request across an unreadable page.
  let data_protection = Protection::set(data, 4096, PAGE_EXECUTE);
  assert_eq!(
    provider.find_module_signature(&signature),
    Err(ProviderError::ScanFailed)
  );
  assert_eq!(provider.find_signature(&signature).unwrap(), [target]);
  assert_eq!(services.query(data).unwrap().protection, PAGE_EXECUTE.0);
  drop(data_protection);

  // Duplicates within .text remain ambiguous for a fresh provider and hook.
  let writable = Protection::set(text_page, 4096, PAGE_EXECUTE_READWRITE);
  unsafe { std::ptr::copy_nonoverlapping(pattern.as_ptr(), text_page as *mut u8, pattern.len()) };
  drop(writable);
  let fresh = services
    .native_provider(0x5151, module.clone(), identity, &profile)
    .unwrap();
  let fresh_context = unsafe { NativeExecutionContext::new(&fresh) };
  assert!(matches!(
    fresh_context.prepare_hook::<Hook>(None),
    Err(ContextError::AmbiguousSignature)
  ));
  let writable = Protection::set(text_page, 4096, PAGE_EXECUTE_READWRITE);
  unsafe { std::ptr::write_bytes(text_page as *mut u8, 0xcc, 4096) };
  drop(writable);

  let unreadable = Protection::set(text_page, 4096, PAGE_EXECUTE);
  assert_eq!(fresh.find_signature(&signature), Err(ProviderError::ScanFailed));
  assert_eq!(services.query(text_page).unwrap().protection, PAGE_EXECUTE.0);
  drop(unreadable);
  assert_eq!(fresh.find_signature(&signature).unwrap(), [target]);
  let unreadable_target = Protection::set(target, pattern.len(), PAGE_EXECUTE);
  assert_eq!(provider.find_signature(&signature), Err(ProviderError::ReadFailed));
  drop(unreadable_target);

  // A module-only cached match must not leak into an empty .text result.
  let mut data_pattern = pattern.to_vec();
  data_pattern[1] ^= 0x55;
  let data_pattern = Box::leak(data_pattern.into_boxed_slice());
  unsafe { std::ptr::copy_nonoverlapping(data_pattern.as_ptr(), data as *mut u8, data_pattern.len()) };
  let data_signature = Signature::new(data_pattern, &[1; 21]);
  let data_entries = Box::leak(Box::new([BindingEntry::new(
    ID,
    ABI,
    LAYOUT,
    BindingRoute::Direct(DirectRoute {
      module_id: 51,
      signature: data_signature,
      domain: TargetDomain::MainExecutable
    })
  )]));
  let data_profile = BindingProfile::new(0x5151, data_entries);
  let data_provider = services
    .native_provider(0x5151, module, identity, &data_profile)
    .unwrap();
  assert_eq!(data_provider.find_module_signature(&data_signature).unwrap(), [data]);
  assert_eq!(data_provider.find_module_signature(&data_signature).unwrap(), [data]);
  assert_eq!(data_provider.test_scan_count(), 1);
  assert!(data_provider.find_text_signature(&data_signature).unwrap().is_empty());
  services.revoke_session(0x5151);
  assert_eq!(
    provider.find_text_signature(&signature),
    Err(ProviderError::Unavailable)
  );
  assert_eq!(
    data_provider.find_module_signature(&data_signature),
    Err(ProviderError::Unavailable)
  );
  println!(
    "TEXT_SCAN_DOMAINS_BODY_DONE text=PE_virtual_size module=whole_image data_duplicate=excluded text_duplicate=ambiguous cache_scopes=isolated permissions=unchanged unreadable_text=rejected revoke=rejected"
  );
}
