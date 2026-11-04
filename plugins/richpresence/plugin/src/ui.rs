//! UI contract owned by the plugin and intentionally free of presentation code.
//!
//! The designer can implement `draw` without changing the worker, native
//! snapshot mapping, or transport boundary.  `UiFrame` is only borrowed on the
//! host frame callback and must never be retained or moved to the worker.

use andromeda_abi::AN_STATUS_UNSUPPORTED;
use andromeda_richpresence_core::{AVAILABLE_TAGS, Config, validate_template};
use andromeda_sdk::{Id, Result, UiFrame, WindowOptions};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SettingsDraft {
  pub app_id: String,
  pub large_image: String,
  pub small_image: String,
  pub language: String,
  pub policy: Config
}

impl Default for SettingsDraft {
  fn default() -> Self {
    Self {
      app_id: String::new(),
      large_image: String::new(),
      small_image: String::new(),
      language: "English".to_owned(),
      policy: Config::default()
    }
  }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ViewStatus {
  pub running: bool,
  pub publishing: bool,
  pub last_sequence: u64,
  pub status: String
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UiAction {
  None,
  Save,
  TogglePublishing
}

/// Draw the settings surface.  Text editing is intentionally best-effort so a
/// pre-input-text host still gets the useful status and checkbox controls.
pub fn draw(
  ui: &mut UiFrame<'_>,
  draft: &mut SettingsDraft,
  view: &ViewStatus,
  is_open: &mut bool
) -> Result<UiAction> {
  let mut action = UiAction::None;
  let mut input_supported = true;
  let id = Id::new(0x5250_0001).expect("constant widget ID is non-zero");
  let result = ui.panel_with_options(id, "Rich Presence", WindowOptions::default(), is_open, |scope| {
    draw_body(scope, draft, view, &mut action, &mut input_supported)
  });
  if let Err(status) = result {
    if status.raw() != AN_STATUS_UNSUPPORTED {
      return Err(status);
    }
    // Legacy hosts do not expose the caller-owned close state. Save and
    // command toggling remain correct, but title-bar close/reopen is host
    // controlled and cannot be synchronized through this API.
    ui.panel(id, "Rich Presence", |scope| {
      draw_body(scope, draft, view, &mut action, &mut input_supported)
    })?;
  }
  Ok(action)
}

fn draw_body(
  scope: &mut andromeda_sdk::UiScope<'_>,
  draft: &mut SettingsDraft,
  view: &ViewStatus,
  action: &mut UiAction,
  input_supported: &mut bool
) -> Result<()> {
  scope.label("Publish a small, public activity card for your current game session.")?;
  scope.label(if view.running { "Runtime: ready" } else { "Runtime: not ready" })?;
  scope.label(if view.publishing {
    "Publishing: enabled"
  } else {
    "Publishing: disabled"
  })?;
  scope.label(&format!(
    "Latest worker update: {} (sequence {})",
    view.status, view.last_sequence
  ))?;

  scope.label("Publishing & consent")?;
  scope.label("When enabled, character name, world, job and location may be shared publicly.")?;
  scope.checkbox(
    Id::new(0x5250_0002).unwrap(),
    "I consent to public Rich Presence",
    &mut draft.policy.consent_granted
  )?;
  if scope.button(
    Id::new(0x5250_0003).unwrap(),
    if view.publishing {
      "Disable publishing"
    } else {
      "Enable publishing"
    }
  )? {
    *action = UiAction::TogglePublishing;
  }

  scope.label("Application & language")?;
  edit(
    scope,
    &mut draft.app_id,
    0x5250_0010,
    "Discord application ID",
    128,
    input_supported
  )?;
  edit(scope, &mut draft.language, 0x5250_0012, "Language", 64, input_supported)?;

  scope.label("Asset overrides")?;
  edit(
    scope,
    &mut draft.large_image,
    0x5250_0020,
    "Large image key",
    128,
    input_supported
  )?;
  edit(
    scope,
    &mut draft.small_image,
    0x5250_0021,
    "Small image key",
    128,
    input_supported
  )?;

  scope.label("Message templates")?;
  edit(
    scope,
    &mut draft.policy.detail_template,
    0x5250_0030,
    "Details",
    512,
    input_supported
  )?;
  edit(
    scope,
    &mut draft.policy.state_template,
    0x5250_0031,
    "State",
    512,
    input_supported
  )?;
  edit(
    scope,
    &mut draft.policy.small_image_text_template,
    0x5250_0032,
    "Small image text",
    512,
    input_supported
  )?;
  edit(
    scope,
    &mut draft.policy.large_image_text_template,
    0x5250_0033,
    "Large image text",
    512,
    input_supported
  )?;
  scope.label(&format!(
    "Supported tags: {}",
    AVAILABLE_TAGS
      .iter()
      .map(|tag| format!("{{{tag}}}"))
      .collect::<Vec<_>>()
      .join(" ")
  ))?;
  scope.label("EXAMPLE preview only — rendered from safe placeholders, never live game data:")?;
  scope.label(&preview_line("Details", &draft.policy.detail_template))?;
  scope.label(&preview_line("State", &draft.policy.state_template))?;
  scope.label(&preview_line("Small image", &draft.policy.small_image_text_template))?;
  scope.label(&preview_line("Large image", &draft.policy.large_image_text_template))?;

  scope.label("Presence conditions")?;
  scope.checkbox(
    Id::new(0x5250_0040).unwrap(),
    "Show timestamp",
    &mut draft.policy.display_timestamp
  )?;
  scope.checkbox(
    Id::new(0x5250_0041).unwrap(),
    "Reset timestamp when changing zones",
    &mut draft.policy.reset_time_when_changing_zones
  )?;
  scope.checkbox(
    Id::new(0x5250_0042).unwrap(),
    "Show party data",
    &mut draft.policy.show_party_data
  )?;
  scope.checkbox(
    Id::new(0x5250_0043).unwrap(),
    "Show AFK state",
    &mut draft.policy.show_afk
  )?;
  scope.checkbox(
    Id::new(0x5250_0044).unwrap(),
    "Hide entirely while AFK",
    &mut draft.policy.hide_entirely_when_afk
  )?;
  scope.checkbox(
    Id::new(0x5250_0045).unwrap(),
    "Hide in cutscenes",
    &mut draft.policy.hide_in_cutscene
  )?;
  scope.checkbox(
    Id::new(0x5250_0046).unwrap(),
    "Show login queue position",
    &mut draft.policy.show_login_queue_position
  )?;
  scope.checkbox(
    Id::new(0x5250_0047).unwrap(),
    "Abbreviate job names",
    &mut draft.policy.abbreviate_job
  )?;
  scope.checkbox(
    Id::new(0x5250_0048).unwrap(),
    "Show job icon",
    &mut draft.policy.show_job_icon
  )?;

  if !*input_supported {
    scope.label("Text editing needs a newer host UI. Settings can still be reviewed here; use the worker JSON editor to change text on this host.")?;
  }
  if scope.button(Id::new(0x5250_0050).unwrap(), "Save settings")? {
    *action = UiAction::Save;
  }
  if scope.button(Id::new(0x5250_0051).unwrap(), "Reset to defaults")? {
    *draft = SettingsDraft::default();
  }
  Ok(())
}

fn preview_line(label: &str, template: &str) -> String {
  match validate_template(template) {
    Ok(()) => format!("{label}: {}", render_example(template)),
    Err(error) => format!("{label}: invalid template — {error}")
  }
}

fn render_example(template: &str) -> String {
  // Deliberately local and deterministic: this is documentation-quality sample
  // data, not a snapshot and never a source of outbound presence.
  let values = [
    ("playername", "Alice"),
    ("fc", "Starlight Company"),
    ("world", "Moonlit"),
    ("homeworld", "Moonlit"),
    ("dc", "Aether"),
    ("ward", "12"),
    ("instance", "Example Instance"),
    ("job", "Paladin"),
    ("level", "100"),
    ("location", "Example City"),
    ("status", "Online")
  ];
  let mut output = String::with_capacity(template.len());
  let mut rest = template;
  while let Some(open) = rest.find('{') {
    output.push_str(&rest[..open]);
    let after_open = &rest[open + 1..];
    let close = after_open.find('}').expect("validated template has a closing brace");
    let tag = &after_open[..close].to_ascii_lowercase();
    if let Some((_, value)) = values.iter().find(|(known, _)| known == tag) {
      output.push_str(value);
    }
    rest = &after_open[close + 1..];
  }
  output.push_str(rest);
  output
}

fn edit(
  scope: &mut andromeda_sdk::UiScope<'_>,
  value: &mut String,
  id: u64,
  label: &str,
  max_bytes: usize,
  supported: &mut bool
) -> Result<()> {
  if !*supported {
    return Ok(());
  }
  match scope.input_text(
    Id::new(id).expect("constant widget ID is non-zero"),
    label,
    value,
    max_bytes
  ) {
    Ok(_) => Ok(()),
    Err(status) if status.raw() == AN_STATUS_UNSUPPORTED => {
      *supported = false;
      Ok(())
    }
    Err(status) => Err(status)
  }
}
