//! Adapter-owned operation schemas for the generic `game.interception` table.

/// UIModuleInterface.ShowTextClassChange presentation, not a class/job-state event.
pub const CLASS_CHANGE_PRESENTATION: u64 = 0x4646_5849_5643_4c31;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFfxivClassChangePresentationV1 {
  pub class_job_id: u32
}
