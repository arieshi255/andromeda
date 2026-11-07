//! Immutable, profile-selected binding contracts.
//!
//! A profile supplies only resolution metadata and reviewed compatibility
//! contracts. It can never change the ABI represented by a generated binding.

use super::signature::Signature;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BindingId {
  pub namespace: &'static str,
  pub type_name: &'static str,
  pub member: &'static str,
  pub overload: &'static str
}

impl BindingId {
  pub const fn new(
    namespace: &'static str,
    type_name: &'static str,
    member: &'static str,
    overload: &'static str
  ) -> Self {
    Self {
      namespace,
      type_name,
      member,
      overload
    }
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BindingKind {
  Direct,
  Virtual,
  Static
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CallingConvention {
  Win64
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReceiverPlacement {
  None,
  FirstArgument
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HiddenReturn {
  None,
  MemberThisFirst,
  SretSecond
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ValueCarrier {
  Void,
  Integer(u16),
  Float(u16),
  Pointer,
  Aggregate { size: u32, align: u32 }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AbiContract {
  pub convention: CallingConvention,
  pub receiver: ReceiverPlacement,
  pub hidden_return: HiddenReturn,
  pub arguments: &'static [ValueCarrier],
  pub result: ValueCarrier,
  pub callbacks: &'static [CallbackContract],
  pub compiled_contract_hash: [u8; 32]
}

impl AbiContract {
  pub const fn new(
    convention: CallingConvention,
    receiver: ReceiverPlacement,
    hidden_return: HiddenReturn,
    arguments: &'static [ValueCarrier],
    result: ValueCarrier
  ) -> Self {
    Self {
      convention,
      receiver,
      hidden_return,
      arguments,
      result,
      callbacks: &[],
      compiled_contract_hash: [0; 32]
    }
  }

  pub const fn with_callbacks(mut self, callbacks: &'static [CallbackContract]) -> Self {
    self.callbacks = callbacks;
    self
  }

  pub const fn with_compiled_contract_hash(mut self, hash: [u8; 32]) -> Self {
    self.compiled_contract_hash = hash;
    self
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CallbackContract {
  pub position: u16,
  pub arguments: &'static [ValueCarrier],
  pub result: ValueCarrier
}

impl CallbackContract {
  pub const fn new(position: u16, arguments: &'static [ValueCarrier], result: ValueCarrier) -> Self {
    Self {
      position,
      arguments,
      result
    }
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FieldKind {
  Integer,
  Float,
  Pointer,
  Bytes,
  Aggregate
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FieldContract {
  pub offset: u32,
  pub width: u32,
  pub alignment: u32,
  pub stride: u32,
  pub kind: FieldKind
}

impl FieldContract {
  pub const fn new(offset: u32, width: u32, alignment: u32, stride: u32, kind: FieldKind) -> Self {
    Self {
      offset,
      width,
      alignment,
      stride,
      kind
    }
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LayoutContract {
  pub schema_id: u64,
  pub pointee_size: u32,
  pub pointee_align: u32,
  pub stride: u32,
  pub fields: &'static [FieldContract]
}

impl LayoutContract {
  pub const fn new(schema_id: u64, pointee_size: u32, pointee_align: u32, stride: u32) -> Self {
    Self {
      schema_id,
      pointee_size,
      pointee_align,
      stride,
      fields: &[]
    }
  }

  pub const fn with_fields(mut self, fields: &'static [FieldContract]) -> Self {
    self.fields = fields;
    self
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BindingSpec {
  pub id: BindingId,
  pub kind: BindingKind,
  pub abi: AbiContract,
  pub layout: LayoutContract
}

impl BindingSpec {
  pub const fn new(id: BindingId, kind: BindingKind, abi: AbiContract, layout: LayoutContract) -> Self {
    Self { id, kind, abi, layout }
  }
}

/// A direct executable route. The module/profile identity is checked by the
/// execution context before this route is used.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DirectRoute {
  pub module_id: u64,
  pub signature: Signature<'static>,
  pub domain: super::context::TargetDomain
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VirtualRoute {
  pub module_id: u64,
  pub slot: u32,
  pub receiver_adjustment: i64,
  pub domain: super::context::TargetDomain
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StaticIndirection {
  Address,
  Pointer
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StaticRoute {
  pub module_id: u64,
  pub signature: Signature<'static>,
  pub indirection: StaticIndirection,
  pub length: u64
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BindingRoute {
  Direct(DirectRoute),
  Virtual(VirtualRoute),
  Static(StaticRoute)
}

impl BindingRoute {
  pub const fn kind(self) -> BindingKind {
    match self {
      Self::Direct(_) => BindingKind::Direct,
      Self::Virtual(_) => BindingKind::Virtual,
      Self::Static(_) => BindingKind::Static
    }
  }

  pub const fn module_id(self) -> u64 {
    match self {
      Self::Direct(route) => route.module_id,
      Self::Virtual(route) => route.module_id,
      Self::Static(route) => route.module_id
    }
  }
}

/// Profile-owned route and compatibility metadata. It contains no caller
/// supplied target, slot, adjustment, ABI override, or fallback signature.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BindingEntry {
  pub id: BindingId,
  pub abi: AbiContract,
  pub layout: LayoutContract,
  pub route: BindingRoute
}

impl BindingEntry {
  pub const fn new(id: BindingId, abi: AbiContract, layout: LayoutContract, route: BindingRoute) -> Self {
    Self { id, abi, layout, route }
  }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum BindingError {
  ProfileNotReady,
  MissingProfileEntry,
  /// Compatibility spelling retained for early fixture users.
  MissingEntry,
  DuplicateEntry,
  WrongRoute,
  ContractMismatch,
  ProfileMismatch,
  InvalidRoute
}

#[derive(Debug)]
pub struct BindingProfile {
  pub profile_id: u64,
  pub entries: &'static [BindingEntry]
}

impl BindingProfile {
  pub const fn new(profile_id: u64, entries: &'static [BindingEntry]) -> Self {
    Self { profile_id, entries }
  }

  pub fn entry(&self, id: BindingId) -> Result<&'static BindingEntry, BindingError> {
    let mut found = None;
    for entry in self.entries {
      if entry.id == id {
        if found.is_some() {
          return Err(BindingError::DuplicateEntry);
        }
        found = Some(entry);
      }
    }
    found.ok_or(BindingError::MissingProfileEntry)
  }

  pub fn validate(&self) -> Result<(), BindingError> {
    if self.entries.is_empty() {
      return Err(BindingError::MissingProfileEntry);
    }
    for (index, entry) in self.entries.iter().enumerate() {
      if entry.route.module_id() == 0 {
        return Err(BindingError::InvalidRoute);
      }
      match entry.route {
        BindingRoute::Direct(route)
          if route.signature.bytes().is_empty() || route.signature.bytes().len() != route.signature.mask().len() =>
        {
          return Err(BindingError::InvalidRoute);
        }
        BindingRoute::Static(route)
          if route.signature.bytes().is_empty() ||
            route.signature.bytes().len() != route.signature.mask().len() ||
            route.length == 0 =>
        {
          return Err(BindingError::InvalidRoute);
        }
        _ => {}
      }
      if entry
        .abi
        .callbacks
        .iter()
        .enumerate()
        .any(|(callback_index, callback)| {
          entry.abi.callbacks[..callback_index]
            .iter()
            .any(|previous| previous.position == callback.position)
        })
      {
        return Err(BindingError::InvalidRoute);
      }
      if entry
        .layout
        .fields
        .iter()
        .any(|field| field.width == 0 || field.alignment == 0 || field.stride == 0)
      {
        return Err(BindingError::ContractMismatch);
      }
      if self.entries[..index].iter().any(|other| other.id == entry.id) {
        return Err(BindingError::DuplicateEntry);
      }
    }
    Ok(())
  }
}

impl BindingEntry {
  pub fn compatible_with(self, spec: &BindingSpec) -> bool {
    self.id == spec.id && self.route.kind() == spec.kind && self.abi == spec.abi && self.layout == spec.layout
  }
}

/// Generated bindings implement this trait and retain their compiled ABI and
/// layout in the associated immutable specification.
pub trait Binding {
  const SPEC: BindingSpec;
}

/// Associates a generated binding with the exact native function-pointer type
/// used by its reviewed wrapper and hook detour.
///
/// # Safety
///
/// Implementors must guarantee that `Function` is the exact native ABI for
/// `SPEC`, including calling convention, receiver placement, parameter and
/// result carriers, hidden returns, and callback pointer shapes. The trait
/// does not validate that correspondence at runtime and must not use a
/// wrapper-level `Result` or other Rust error return in the raw function type.
pub unsafe trait HookBinding: Binding {
  type Function: Copy + Send + Sync + 'static;
}
