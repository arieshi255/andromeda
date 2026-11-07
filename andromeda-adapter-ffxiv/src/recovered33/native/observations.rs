//! Optional observations fail independently; outer sampling rechecks liveness.
use super::*;
use crate::events::native::PresenceConditions;
use andromeda_ffxiv_api::native::recovered33::client::client::game::{
  ConditionFlags, ConditionFlagsView, HousingModulePrefix, HousingModulePrefixView, HousingTerritoryPrefix,
  group::PartyPrefix,
  ui::{PlayerStatusPrefix, PlayerStatusPrefixView, PublicInstancePrefix}
};

pub(super) unsafe fn identity<P: NativeProvider>(context: &NativeExecutionContext<'_, P>, entity: u32) -> Option<u64> {
  if entity == 0 || entity == u32::MAX {
    return None;
  }
  let address = unsafe { PlayerStatusPrefix::instance_a757f79e8a(context) }
    .ok()??
    .address();
  let bytes = field::<_, { PlayerStatusPrefix::SOURCE_DECLARED_EXTENT }>(
    context,
    address,
    PlayerStatusPrefix::SOURCE_DECLARED_EXTENT,
    0
  )
  .ok()?;
  let view = PlayerStatusPrefixView::new(&bytes)?;
  if view.is_received()? != 1 || view.entity_id()? != entity {
    return None;
  }
  view.content_id().filter(|id| *id != 0)
}

pub(super) unsafe fn conditions<P: NativeProvider>(
  context: &NativeExecutionContext<'_, P>
) -> Option<PresenceConditions> {
  let address = unsafe { ConditionFlags::instance_e9f1e868d0(context) }.ok()??.address();
  let bytes =
    field::<_, { ConditionFlags::SOURCE_DECLARED_EXTENT }>(context, address, ConditionFlags::SOURCE_DECLARED_EXTENT, 0)
      .ok()?;
  let view = ConditionFlagsView::new(&bytes)?;
  let values = [
    view.bound_by_duty()?,
    view.occupied_in_cut_scene_event()?,
    view.watching_cutscene()?,
    view.watching_cutscene70()?
  ];
  if values.iter().any(|value| *value > 1) {
    return None;
  }
  Some(PresenceConditions::Presence(values.map(|value| value != 0)))
}

pub(super) unsafe fn party<P: NativeProvider>(context: &NativeExecutionContext<'_, P>) -> Option<u8> {
  let address = unsafe { PartyPrefix::instance_4098d7e8f1(context) }.ok()??.address();
  let count = field::<_, 1>(
    context,
    address,
    PartyPrefix::SOURCE_DECLARED_EXTENT,
    PartyPrefix::MEMBER_COUNT_SOURCE_OFFSET
  )
  .ok()?[0];
  (count <= 8).then_some(count)
}

pub(super) unsafe fn instance<P: NativeProvider>(context: &NativeExecutionContext<'_, P>) -> Option<u32> {
  let address = unsafe { PublicInstancePrefix::instance_98f55843ad(context) }
    .ok()??
    .address();
  Some(u32::from_le_bytes(
    field::<_, 4>(
      context,
      address,
      PublicInstancePrefix::SOURCE_DECLARED_EXTENT,
      PublicInstancePrefix::INDEX_SOURCE_OFFSET
    )
    .ok()?
  ))
}

pub(super) unsafe fn housing<P: NativeProvider>(context: &NativeExecutionContext<'_, P>) -> Option<(u16, u32)> {
  let address = unsafe { HousingModulePrefix::instance_b6f31e1a22(context) }
    .ok()??
    .address();
  let bytes = field::<_, { HousingModulePrefix::SOURCE_DECLARED_EXTENT }>(
    context,
    address,
    HousingModulePrefix::SOURCE_DECLARED_EXTENT,
    0
  )
  .ok()?;
  let view = HousingModulePrefixView::new(&bytes)?;
  // Native GetCurrentStreet checks outdoor first. Unreadable precedence and
  // either constructor's sentinel remain unknown rather than falling through.
  let outdoor = view.outdoor_territory()? as u64;
  let territory = if outdoor != 0 { outdoor } else { view.indoor_territory()? as u64 };
  let land = u64::from_le_bytes(
    field::<_, 8>(
      context,
      territory,
      HousingTerritoryPrefix::SOURCE_DECLARED_EXTENT,
      HousingTerritoryPrefix::LAND_ID_SOURCE_OFFSET
    )
    .ok()?
  );
  if land == u64::MAX ||
    bytes !=
      field::<_, { HousingModulePrefix::SOURCE_DECLARED_EXTENT }>(
        context,
        address,
        HousingModulePrefix::SOURCE_DECLARED_EXTENT,
        0
      )
      .ok()? ||
    unsafe { HousingModulePrefix::instance_b6f31e1a22(context) }
      .ok()??
      .address() !=
      address ||
    u64::from_le_bytes(
      field::<_, 8>(
        context,
        territory,
        HousingTerritoryPrefix::SOURCE_DECLARED_EXTENT,
        HousingTerritoryPrefix::LAND_ID_SOURCE_OFFSET
      )
      .ok()?
    ) != land
  {
    return None;
  }
  let original_territory = ((land >> 32) & 0xffff) as u32;
  (original_territory != 0).then_some((((land >> 16) & 0x3f) as u16, original_territory))
}
