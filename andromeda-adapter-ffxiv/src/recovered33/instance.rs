//! PublicInstance's network setter does not reset on UI initialization.
//! A change witnessed inside one continuously sampled loaded territory is the
//! minimum evidence of a fresh network update. Initial/persisted values stay
//! unknown, including a same-valued update that polling cannot distinguish.
use crate::events::native::PresenceSample;

#[derive(Default)]
pub(crate) struct InstanceFreshness {
  context: Option<(u64, u64, u32, u32)>,
  last: Option<u32>,
  fresh: bool
}

impl InstanceFreshness {
  pub(crate) fn reset(&mut self) {
    *self = Self::default();
  }

  pub(crate) fn apply(&mut self, epoch: u64, sample: &mut PresenceSample) {
    let raw = sample.public_instance_id.take();
    let Some((content, raw)) = sample.content_id.zip(raw) else {
      self.reset();
      return;
    };
    if !sample.online || sample.loading_state != 2 || sample.territory_id == 0 {
      self.reset();
      return;
    }
    let context = (epoch, content, sample.territory_id, sample.map_id);
    if self.context != Some(context) {
      self.reset();
      self.context = Some(context);
    } else if self.last.is_some_and(|previous| previous != raw) {
      self.fresh = true;
    }
    self.last = Some(raw);
    if self.fresh {
      sample.public_instance_id = Some(raw);
    }
  }
}
