//! Generic execution context contract for native bindings.
//!
//! The adapter can implement [`NativeProvider`] without making this crate
//! depend on adapter/common services.  A context captures identity and module
//! generation; every target and every call rechecks both values.

use super::error::{ContextError, ProviderError, RelativeError};
use super::signature::{Signature, follow_relative};
use super::{
  admission::AdmissionGuard,
  binding::{Binding, BindingError, BindingProfile, BindingSpec, StaticIndirection}
};

pub type Address = u64;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ModuleIdentity {
  /// Stable source/build profile selected by the production verifier.
  pub profile_id: u64,
  pub module_id: u64,
  pub image_base: Address,
  pub image_size: u64
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TargetDomain {
  MainExecutable,
  RetainedModule,
  Callback
}

/// The provider is the only layer allowed to know how memory and module
/// identity are obtained. Production implementations must reject unknown
/// identity before implementing scans or reads.
pub trait NativeProvider {
  fn identity(&self) -> ModuleIdentity;
  fn generation(&self) -> u64;
  fn read_exact(&self, address: Address, output: &mut [u8]) -> Result<(), ProviderError>;
  /// Find instruction-signature anchors in the module's code search domain
  /// (the PE .text section for Windows providers). Static bindings also start
  /// from instructions here; following them may resolve data outside .text.
  /// Explicit raw/whole-module scanning is a separate provider/service API.
  fn find_signature(&self, signature: &Signature<'_>) -> Result<Vec<Address>, ProviderError>;
  fn is_readable(&self, address: Address, length: u64) -> bool;
  fn is_executable(&self, address: Address, domain: TargetDomain) -> bool;

  /// Resolve provider-owned routing tables to original entries. Implementations
  /// must restrict this to the same verified provider/module generation. Unknown
  /// tables are unchanged; ordinary target/domain/runtime checks still apply.
  fn original_virtual_table(&self, observed: Address) -> Result<Address, ProviderError> {
    Ok(observed)
  }

  /// Resolve the exact-build profile. The default is deliberately not-ready:
  /// profile-based generated calls must never silently use old metadata.
  fn binding_profile(&self) -> Result<&BindingProfile, ProviderError> {
    Err(ProviderError::NotReady)
  }

  /// Acquire the session admission token. Providers should close this gate
  /// before revocation and retain any module owners in the returned guard's
  /// session owner.
  fn admit(&self) -> Result<AdmissionGuard, ProviderError> {
    Err(ProviderError::NotReady)
  }

  fn acquire_admission(&self) -> Result<AdmissionGuard, ProviderError> {
    self.admit()
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ValidatedTarget {
  address: Address,
  generation: u64,
  identity: ModuleIdentity,
  provider_key: usize,
  domain: TargetDomain
}

impl ValidatedTarget {
  pub fn address(self) -> Address {
    self.address
  }

  pub fn domain(self) -> TargetDomain {
    self.domain
  }
}

/// An address validated as readable native data, never as executable code.
/// This is used for static instances and pointer slots; it cannot be passed
/// to a callable wrapper without a separate [`NativeExecutionContext::validate_target`]
/// check.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ValidatedDataAddress {
  address: Address,
  length: u64,
  generation: u64,
  identity: ModuleIdentity,
  provider_key: usize
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ContextStamp {
  identity: ModuleIdentity,
  generation: u64,
  provider_key: usize
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct ProfileCapability {
  profile_id: u64,
  schema_id: u64,
  generation: u64,
  provider_key: usize
}

impl ValidatedDataAddress {
  pub fn address(self) -> Address {
    self.address
  }
}

pub struct NativeExecutionContext<'a, P: NativeProvider> {
  provider: &'a P,
  identity: ModuleIdentity,
  generation: u64,
  provider_key: usize
}

/// A profile-stamped executable target. The admission guard is intentionally
/// private: callers cannot construct a prepared target without an admission
/// token. Generated wrappers must retain this value while invoking.
pub struct PreparedCall {
  pub(crate) target: ValidatedTarget,
  pub(crate) adjusted_receiver: Option<Address>,
  pub(crate) stamp: ContextStamp,
  capability: ProfileCapability,
  pub(crate) _admission: AdmissionGuard
}

/// A profile-stamped executable target for hook installation.
///
/// This is intentionally distinct from [`PreparedCall`]: preparing a hook
/// resolves code to install against, but does not describe a member
/// invocation or carry a receiver into native code. The admission guard is
/// retained until this value is dropped, so a backend must keep it alive for
/// the complete installation operation.
pub struct PreparedHook {
  target: ValidatedTarget,
  stamp: ContextStamp,
  capability: ProfileCapability,
  originating_binding: BindingSpec,
  _admission: AdmissionGuard
}

/// Opaque identity for a hook installation authorized by a live prepared hook.
///
/// The token is comparable so a backend can group or deduplicate registrations,
/// but it is not an authorization capability by itself. It must be produced by
/// [`PreparedHook::validate_for`] while the corresponding prepared hook and
/// execution context remain live.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HookInstallIdentity {
  binding: BindingSpec,
  stamp: ContextStamp,
  target: ValidatedTarget
}

impl HookInstallIdentity {
  /// Return the exact module identity selected when this hook was validated.
  pub fn module_identity(self) -> ModuleIdentity {
    self.stamp.identity
  }

  /// Return the module generation selected when this hook was validated.
  pub fn generation(self) -> u64 {
    self.stamp.generation
  }

  /// Return the executable address validated for installation.
  pub fn address(self) -> Address {
    self.target.address()
  }

  /// Whether two identities belong to the same provider/module context.
  /// Binding and target identity are intentionally ignored for this grouping
  /// operation; full equality still includes all private identity fields.
  pub fn same_context(&self, other: &Self) -> bool {
    self.stamp == other.stamp
  }
}

impl PreparedHook {
  /// Revalidate the hook target immediately before backend installation.
  /// The admission guard remains held by `self` during installation when the
  /// caller keeps this value alive.
  pub fn revalidate<P: NativeProvider>(
    &self,
    context: &NativeExecutionContext<'_, P>
  ) -> Result<Address, ContextError> {
    context.ensure_stamp(self.stamp)?;
    self.ensure_capability(context)?;
    context.revalidate(self.target)
  }

  /// Validate this prepared target for the exact generated binding that will
  /// be installed. The returned token is opaque and comparable, but cannot be
  /// used as authorization without retaining this prepared hook and context.
  pub fn validate_for<B: Binding>(
    &self,
    context: &NativeExecutionContext<'_, impl NativeProvider>
  ) -> Result<HookInstallIdentity, ContextError> {
    if self.originating_binding != B::SPEC {
      return Err(BindingError::ContractMismatch.into());
    }
    context.ensure_stamp(self.stamp)?;
    let entry = context.profile_entry::<B>()?;
    if entry.abi != self.originating_binding.abi || entry.layout != self.originating_binding.layout {
      return Err(BindingError::ContractMismatch.into());
    }
    self.ensure_capability(context)?;
    let target = context.revalidate(self.target)?;
    Ok(HookInstallIdentity {
      binding: B::SPEC,
      stamp: self.stamp,
      target: ValidatedTarget {
        address: target,
        ..self.target
      }
    })
  }

  fn ensure_capability<P: NativeProvider>(&self, context: &NativeExecutionContext<'_, P>) -> Result<(), ContextError> {
    if self.capability.profile_id != context.identity.profile_id ||
      self.capability.generation != context.generation ||
      self.capability.provider_key != context.provider_key ||
      self.capability.schema_id == 0
    {
      return Err(BindingError::ProfileMismatch.into());
    }
    Ok(())
  }
}

impl PreparedCall {
  pub fn target(&self) -> ValidatedTarget {
    self.target
  }

  pub fn adjusted_receiver(&self) -> Option<Address> {
    self.adjusted_receiver
  }

  /// Revalidate the prepared target immediately before a generated wrapper
  /// invokes it. The admission guard remains held by `self` during the call.
  pub fn revalidate<P: NativeProvider>(
    &self,
    context: &NativeExecutionContext<'_, P>
  ) -> Result<Address, ContextError> {
    context.ensure_stamp(self.stamp)?;
    self.ensure_capability(context)?;
    context.revalidate(self.target)
  }

  fn ensure_capability<P: NativeProvider>(&self, context: &NativeExecutionContext<'_, P>) -> Result<(), ContextError> {
    if self.capability.profile_id != context.identity.profile_id ||
      self.capability.generation != context.generation ||
      self.capability.provider_key != context.provider_key ||
      self.capability.schema_id == 0
    {
      return Err(BindingError::ProfileMismatch.into());
    }
    Ok(())
  }
}

/// A profile-stamped readable data target. It cannot be passed to executable
/// call wrappers and has its own admission lifetime.
pub struct PreparedData {
  data: Option<ValidatedDataAddress>,
  slot: Address,
  indirection: StaticIndirection,
  length: u64,
  pub(crate) stamp: ContextStamp,
  capability: ProfileCapability,
  pub(crate) _admission: AdmissionGuard
}

impl PreparedData {
  /// Return the non-null value observed while preparing this access.
  ///
  /// Existing typed callers use this accessor for non-null static routes. A
  /// nullable route must use [`Self::optional_data`] or, preferably,
  /// [`Self::revalidate`] because the native slot can change between accesses.
  pub fn data(&self) -> ValidatedDataAddress {
    self.data.expect("nullable static target is absent")
  }

  /// Return the value observed while preparing this access, if any.
  pub fn optional_data(&self) -> Option<ValidatedDataAddress> {
    self.data
  }

  pub fn revalidate<P: NativeProvider>(
    &self,
    context: &NativeExecutionContext<'_, P>
  ) -> Result<Option<ValidatedDataAddress>, ContextError> {
    context.ensure_stamp(self.stamp)?;
    if self.capability.profile_id != context.identity.profile_id ||
      self.capability.generation != context.generation ||
      self.capability.provider_key != context.provider_key ||
      self.capability.schema_id == 0
    {
      return Err(BindingError::ProfileMismatch.into());
    }
    context.static_data(self.slot, self.indirection == StaticIndirection::Pointer, self.length)
  }
}

impl<'a, P: NativeProvider> NativeExecutionContext<'a, P> {
  /// Construct a context around a retained provider.
  ///
  /// # Safety
  ///
  /// The provider must retain its module identity and all memory it exposes
  /// for the context lifetime. Its `read_exact`, `is_readable`, and
  /// `is_executable` implementations must perform real bounds/protection and
  /// target-domain checks, and must reject unknown source identities. The
  /// provider must not turn this constructor into a bypass of production
  /// exact-build verification.
  pub unsafe fn new(provider: &'a P) -> Self {
    Self {
      provider,
      identity: provider.identity(),
      generation: provider.generation(),
      provider_key: provider as *const P as *const () as usize
    }
  }

  pub fn provider(&self) -> &'a P {
    self.provider
  }

  pub fn generation(&self) -> u64 {
    self.generation
  }

  pub(crate) fn stamp(&self) -> ContextStamp {
    ContextStamp {
      identity: self.identity,
      generation: self.generation,
      provider_key: self.provider_key
    }
  }

  pub(crate) fn ensure_stamp(&self, stamp: ContextStamp) -> Result<(), ContextError> {
    self.ensure_live()?;
    if stamp.identity != self.identity || stamp.generation != self.generation || stamp.provider_key != self.provider_key
    {
      return Err(ContextError::StaleGeneration);
    }
    Ok(())
  }

  pub fn ensure_live(&self) -> Result<(), ContextError> {
    if self.provider.generation() != self.generation {
      return Err(ContextError::StaleGeneration);
    }
    if self.provider.identity() != self.identity {
      return Err(ContextError::IdentityChanged);
    }
    Ok(())
  }

  pub fn validate_target(&self, address: Address, domain: TargetDomain) -> Result<ValidatedTarget, ContextError> {
    self.ensure_live()?;
    if address == 0 {
      return Err(ContextError::NullAddress);
    }
    if !self.provider.is_executable(address, domain) {
      return Err(ContextError::TargetOutsideDomain);
    }
    Ok(ValidatedTarget {
      address,
      generation: self.generation,
      identity: self.identity,
      provider_key: self.provider_key,
      domain
    })
  }

  pub fn revalidate(&self, target: ValidatedTarget) -> Result<Address, ContextError> {
    self.ensure_live()?;
    if target.generation != self.generation ||
      target.identity != self.identity ||
      target.provider_key != self.provider_key
    {
      return Err(ContextError::StaleGeneration);
    }
    if !self.provider.is_executable(target.address, target.domain) {
      return Err(ContextError::TargetOutsideDomain);
    }
    Ok(target.address)
  }

  pub fn revalidate_data(&self, data: ValidatedDataAddress) -> Result<Address, ContextError> {
    self.ensure_live()?;
    if data.generation != self.generation || data.identity != self.identity || data.provider_key != self.provider_key {
      return Err(ContextError::StaleGeneration);
    }
    if !self.provider.is_readable(data.address, data.length) {
      return Err(ContextError::NotReadable);
    }
    Ok(data.address)
  }

  pub fn resolve_signature(
    &self,
    signature: &Signature<'_>,
    domain: TargetDomain
  ) -> Result<ValidatedTarget, ContextError> {
    self.ensure_live()?;
    let matches = self.provider.find_signature(signature)?;
    let start = match matches.as_slice() {
      [] => return Err(ContextError::SignatureNotFound),
      [address] => *address,
      _ => return Err(ContextError::AmbiguousSignature)
    };
    let target = follow_relative(start, signature.follow(), |address, output| {
      self
        .provider
        .read_exact(address, output)
        .map_err(|_| RelativeError::ReadFailed)
    })
    .map_err(ContextError::Relative)?;
    self.validate_target(target, domain)
  }

  /// Resolve a signature whose result is readable data, such as a static
  /// address slot. This route deliberately never asks the provider whether
  /// the result is executable.
  pub fn resolve_signature_data(
    &self,
    signature: &Signature<'_>,
    length: u64
  ) -> Result<ValidatedDataAddress, ContextError> {
    self.ensure_live()?;
    if length == 0 {
      return Err(ContextError::NotReadable);
    }
    let matches = self.provider.find_signature(signature)?;
    let start = match matches.as_slice() {
      [] => return Err(ContextError::SignatureNotFound),
      [address] => *address,
      _ => return Err(ContextError::AmbiguousSignature)
    };
    let address = follow_relative(start, signature.follow(), |address, output| {
      self
        .provider
        .read_exact(address, output)
        .map_err(|_| RelativeError::ReadFailed)
    })
    .map_err(ContextError::Relative)?;
    self.ensure_live()?;
    if address == 0 || !self.provider.is_readable(address, length) {
      return Err(ContextError::NotReadable);
    }
    Ok(ValidatedDataAddress {
      address,
      length,
      generation: self.generation,
      identity: self.identity,
      provider_key: self.provider_key
    })
  }

  /// Read a static data slot on every access. A null pointer is a successful
  /// empty result, not a failed resolution, so a later access can observe a
  /// new native value. Neither the slot nor the pointed-to address needs to
  /// be executable.
  pub fn static_target(&self, slot: Address, is_pointer: bool) -> Result<Option<ValidatedDataAddress>, ContextError> {
    self.static_data(slot, is_pointer, 1)
  }

  /// Resolve a static data address and validate the requested readable span.
  /// The slot itself is reread for every call when `is_pointer` is true.
  pub fn static_data(
    &self,
    slot: Address,
    is_pointer: bool,
    length: u64
  ) -> Result<Option<ValidatedDataAddress>, ContextError> {
    self.ensure_live()?;
    if length == 0 {
      return Err(ContextError::NotReadable);
    }
    let slot_length = if is_pointer { 8 } else { 1 };
    if slot == 0 || !self.provider.is_readable(slot, slot_length) {
      return Err(ContextError::NotReadable);
    }
    let address = if is_pointer {
      let mut bytes = [0u8; 8];
      self.provider.read_exact(slot, &mut bytes)?;
      u64::from_le_bytes(bytes)
    } else {
      slot
    };
    if address == 0 {
      return Ok(None);
    }
    if !self.provider.is_readable(address, length) {
      return Err(ContextError::NotReadable);
    }
    Ok(Some(ValidatedDataAddress {
      address,
      length,
      generation: self.generation,
      identity: self.identity,
      provider_key: self.provider_key
    }))
  }

  /// Resolve a static function-pointer slot. This is deliberately separate
  /// from [`static_target`], because a static address commonly names data.
  pub fn static_function_target(
    &self,
    slot: Address,
    is_pointer: bool,
    domain: TargetDomain
  ) -> Result<Option<ValidatedTarget>, ContextError> {
    self.ensure_live()?;
    let address = if is_pointer {
      if slot == 0 || !self.provider.is_readable(slot, 8) {
        return Err(ContextError::NotReadable);
      }
      let mut bytes = [0u8; 8];
      self.provider.read_exact(slot, &mut bytes)?;
      u64::from_le_bytes(bytes)
    } else {
      slot
    };
    if address == 0 {
      return Ok(None);
    }
    self.validate_target(address, domain).map(Some)
  }

  fn profile_entry<B: Binding>(&self) -> Result<&'static super::binding::BindingEntry, ContextError> {
    let profile = self.provider.binding_profile()?;
    if profile.profile_id != self.identity.profile_id {
      return Err(BindingError::ProfileMismatch.into());
    }
    let entry = profile.entry(B::SPEC.id)?;
    if !entry.compatible_with(&B::SPEC) {
      return Err(BindingError::ContractMismatch.into());
    }
    if entry.route.kind() != B::SPEC.kind {
      return Err(BindingError::WrongRoute.into());
    }
    if entry.route.module_id() != self.identity.module_id {
      return Err(BindingError::ProfileMismatch.into());
    }
    Ok(entry)
  }

  /// Resolve a generated direct or virtual operation and atomically retain
  /// admission through its invocation. Route details are exclusively read
  /// from the selected profile; the receiver is the only call-site input.
  pub fn prepare<B: Binding>(&self, receiver: Address) -> Result<PreparedCall, ContextError> {
    self.ensure_live()?;
    let entry = self.profile_entry::<B>()?;
    let (target, adjusted_receiver) = match entry.route {
      super::binding::BindingRoute::Direct(route) => {
        let target = self.resolve_signature(&route.signature, route.domain)?;
        let receiver = match B::SPEC.abi.receiver {
          super::binding::ReceiverPlacement::None => None,
          super::binding::ReceiverPlacement::FirstArgument if receiver != 0 => Some(receiver),
          super::binding::ReceiverPlacement::FirstArgument => return Err(ContextError::InvalidVirtualObject)
        };
        (target, receiver)
      }
      super::binding::BindingRoute::Virtual(route) => {
        if receiver == 0 {
          return Err(ContextError::InvalidVirtualObject);
        }
        let (target, adjusted) = self.virtual_target(receiver, route.receiver_adjustment, route.slot, route.domain)?;
        (target, Some(adjusted))
      }
      super::binding::BindingRoute::Static(_) => return Err(BindingError::WrongRoute.into())
    };
    let admission = self.provider.acquire_admission()?;
    self.ensure_live()?;
    Ok(PreparedCall {
      target,
      adjusted_receiver,
      stamp: self.stamp(),
      capability: ProfileCapability {
        profile_id: self.identity.profile_id,
        schema_id: entry.layout.schema_id,
        generation: self.generation,
        provider_key: self.provider_key
      },
      _admission: admission
    })
  }

  /// Resolve a profile-selected executable target for hook installation.
  ///
  /// Direct routes resolve their code signature without requiring a receiver:
  /// a hook target is not a member invocation. Virtual routes require a real
  /// receiver because the vtable and profile-supplied subobject adjustment
  /// must be read before installation. Static routes are data routes and are
  /// rejected without attempting to resolve them as code.
  pub fn prepare_hook<B: Binding>(&self, receiver: Option<Address>) -> Result<PreparedHook, ContextError> {
    self.ensure_live()?;
    let entry = self.profile_entry::<B>()?;
    if matches!(entry.route, super::binding::BindingRoute::Static(_)) {
      return Err(BindingError::WrongRoute.into());
    }

    // Acquire admission before any signature, vtable, or target memory read.
    // The provider's guard retains the module owner through backend
    // installation, even if the provider/session is subsequently revoked.
    let admission = self.provider.acquire_admission()?;
    self.ensure_live()?;
    let target = match entry.route {
      super::binding::BindingRoute::Direct(route) => self.resolve_signature(&route.signature, route.domain)?,
      super::binding::BindingRoute::Virtual(route) => {
        let receiver = receiver.ok_or(ContextError::InvalidVirtualObject)?;
        self
          .virtual_target(receiver, route.receiver_adjustment, route.slot, route.domain)?
          .0
      }
      super::binding::BindingRoute::Static(_) => return Err(BindingError::WrongRoute.into())
    };
    self.ensure_live()?;
    Ok(PreparedHook {
      target,
      stamp: self.stamp(),
      capability: ProfileCapability {
        profile_id: self.identity.profile_id,
        schema_id: entry.layout.schema_id,
        generation: self.generation,
        provider_key: self.provider_key
      },
      originating_binding: B::SPEC,
      _admission: admission
    })
  }

  /// Resolve a profile-selected virtual method from a profile-selected static
  /// table, without inventing a live receiver. Table and callable contracts are
  /// independently checked; no caller-supplied slot, target, or ABI is accepted.
  pub fn prepare_table_hook<B: Binding, D: Binding>(&self) -> Result<PreparedHook, ContextError> {
    self.ensure_live()?;
    let entry = self.profile_entry::<B>()?;
    let super::binding::BindingRoute::Virtual(route) = entry.route else {
      return Err(BindingError::WrongRoute.into());
    };
    if route.receiver_adjustment != 0 {
      return Err(ContextError::InvalidVirtualObject);
    }
    let prepared = self.prepare_data::<D>()?;
    let data = prepared.revalidate(self)?.ok_or(ContextError::InvalidVirtualObject)?;
    let offset = u64::from(route.slot)
      .checked_mul(8)
      .ok_or(ContextError::VtableSlotOverflow)?;
    if offset.checked_add(8).is_none_or(|end| end > data.length) {
      return Err(ContextError::VtableSlotOverflow);
    }
    let address = data
      .address
      .checked_add(offset)
      .ok_or(ContextError::VtableSlotOverflow)?;
    let mut bytes = [0; 8];
    self.provider.read_exact(address, &mut bytes)?;
    let target = self.validate_target(u64::from_le_bytes(bytes), route.domain)?;
    let admission = self.provider.acquire_admission()?;
    self.ensure_live()?;
    Ok(PreparedHook {
      target,
      stamp: self.stamp(),
      capability: ProfileCapability {
        profile_id: self.identity.profile_id,
        schema_id: entry.layout.schema_id,
        generation: self.generation,
        provider_key: self.provider_key
      },
      originating_binding: B::SPEC,
      _admission: admission
    })
  }

  /// Resolve profile static data separately from executable preparation.
  pub fn prepare_data<B: Binding>(&self) -> Result<PreparedData, ContextError> {
    self.ensure_live()?;
    let entry = self.profile_entry::<B>()?;
    let route = match entry.route {
      super::binding::BindingRoute::Static(route) => route,
      _ => return Err(BindingError::WrongRoute.into())
    };
    if route.length == 0 {
      return Err(BindingError::InvalidRoute.into());
    }
    // Acquire admission before resolving the signature or reading the slot.
    // A null pointer is a valid absence and must retain the same owner and
    // lifetime guarantees as a present data target.
    let admission = self.provider.acquire_admission()?;
    self.ensure_live()?;
    let slot = self.resolve_signature_data(&route.signature, 8)?;
    let data = match route.indirection {
      StaticIndirection::Pointer => self.static_data(slot.address(), true, route.length)?,
      StaticIndirection::Address => self.static_data(slot.address(), false, route.length)?
    };
    self.ensure_live()?;
    Ok(PreparedData {
      data,
      slot: slot.address(),
      indirection: route.indirection,
      length: route.length,
      stamp: self.stamp(),
      capability: ProfileCapability {
        profile_id: self.identity.profile_id,
        schema_id: entry.layout.schema_id,
        generation: self.generation,
        provider_key: self.provider_key
      },
      _admission: admission
    })
  }

  pub fn virtual_target(
    &self,
    object: Address,
    base_offset: i64,
    slot: u32,
    domain: TargetDomain
  ) -> Result<(ValidatedTarget, Address), ContextError> {
    self.ensure_live()?;
    let adjusted = checked_add_signed(object, base_offset).ok_or(ContextError::InvalidVirtualObject)?;
    if adjusted == 0 || !self.provider.is_readable(adjusted, 8) {
      return Err(ContextError::InvalidVirtualObject);
    }
    let mut vtable_bytes = [0u8; 8];
    self.provider.read_exact(adjusted, &mut vtable_bytes)?;
    let vtable = self.provider.original_virtual_table(u64::from_le_bytes(vtable_bytes))?;
    let slot_offset = u64::from(slot).checked_mul(8).ok_or(ContextError::VtableSlotOverflow)?;
    let function_slot = vtable
      .checked_add(slot_offset)
      .ok_or(ContextError::VtableSlotOverflow)?;
    if !self.provider.is_readable(function_slot, 8) {
      return Err(ContextError::InvalidVirtualObject);
    }
    let mut target_bytes = [0u8; 8];
    self.provider.read_exact(function_slot, &mut target_bytes)?;
    let target = self.validate_target(u64::from_le_bytes(target_bytes), domain)?;
    Ok((target, adjusted))
  }
}

fn checked_add_signed(address: u64, offset: i64) -> Option<u64> {
  let result = i128::from(address) + i128::from(offset);
  if result < 0 || result > i128::from(u64::MAX) {
    None
  } else {
    Some(result as u64)
  }
}
