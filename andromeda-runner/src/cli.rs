use std::ffi::OsString;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Backend {
  Dx11,
  Dx12
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FrameworkMode {
  DefaultNeighbor,
  Standalone,
  Explicit(PathBuf)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Options {
  pub backend: Backend,
  pub framework: FrameworkMode,
  pub frames: Option<u32>,
  pub fixed_dt: Option<f64>,
  pub width: u32,
  pub height: u32
}

#[derive(Clone, Debug, PartialEq)]
pub enum ParseResult {
  Help,
  Run(Options)
}

const DEFAULT_WIDTH: u32 = 1280;
const DEFAULT_HEIGHT: u32 = 720;
const MAX_DIMENSION: u32 = 8192;

pub fn parse<I>(args: I) -> Result<ParseResult, String>
where
  I: IntoIterator<Item = OsString>
{
  let mut framework = FrameworkMode::DefaultNeighbor;
  let mut backend = Backend::Dx11;
  let mut frames = None;
  let mut fixed_dt = None;
  let mut width = DEFAULT_WIDTH;
  let mut height = DEFAULT_HEIGHT;
  let mut iter = args.into_iter();
  let _program = iter.next();

  while let Some(arg) = iter.next() {
    if arg == "--help" || arg == "-h" {
      return Ok(ParseResult::Help);
    }
    if arg == "--standalone" {
      if !matches!(framework, FrameworkMode::DefaultNeighbor) {
        return Err(String::from("--standalone conflicts with --framework"));
      }
      framework = FrameworkMode::Standalone;
      continue;
    }

    if arg == "--backend" {
      let value = required_value("--backend", &mut iter)?;
      backend = match value.to_str() {
        Some("dx11") => Backend::Dx11,
        Some("dx12") => Backend::Dx12,
        _ => return Err(String::from("--backend must be dx11 or dx12"))
      };
      continue;
    }

    if arg == "--framework" {
      let path = PathBuf::from(required_value("--framework", &mut iter)?);
      if !matches!(framework, FrameworkMode::DefaultNeighbor) {
        return Err(String::from("--framework conflicts with --standalone"));
      }
      framework = FrameworkMode::Explicit(path);
      continue;
    }
    if arg == "--frames" {
      frames = Some(parse_positive_u32("--frames", &required_value("--frames", &mut iter)?)?);
      continue;
    }
    if arg == "--fixed-dt" {
      fixed_dt = Some(parse_positive_finite_f64(
        "--fixed-dt",
        &required_value("--fixed-dt", &mut iter)?
      )?);
      continue;
    }
    if arg == "--width" {
      width = parse_dimension("--width", &required_value("--width", &mut iter)?)?;
      continue;
    }
    if arg == "--height" {
      height = parse_dimension("--height", &required_value("--height", &mut iter)?)?;
      continue;
    }

    return Err(format!("unknown argument: {}", arg.to_string_lossy()));
  }

  Ok(ParseResult::Run(Options {
    backend,
    framework,
    frames,
    fixed_dt,
    width,
    height
  }))
}

fn required_value<I>(name: &str, iter: &mut I) -> Result<OsString, String>
where
  I: Iterator<Item = OsString>
{
  iter.next().ok_or_else(|| format!("{name} requires a value"))
}

fn parse_positive_u32(name: &str, value: &OsString) -> Result<u32, String> {
  let text = value.to_str().ok_or_else(|| format!("{name} must be ASCII digits"))?;
  let number = text
    .parse::<u32>()
    .map_err(|_| format!("{name} must be a positive integer"))?;
  if number == 0 {
    return Err(format!("{name} must be greater than zero"));
  }
  Ok(number)
}

fn parse_positive_finite_f64(name: &str, value: &OsString) -> Result<f64, String> {
  let text = value
    .to_str()
    .ok_or_else(|| format!("{name} must be an ASCII number"))?;
  let number = text
    .parse::<f64>()
    .map_err(|_| format!("{name} must be a finite number"))?;
  if !number.is_finite() || number <= 0.0 {
    return Err(format!("{name} must be finite and greater than zero"));
  }
  Ok(number)
}

fn parse_dimension(name: &str, value: &OsString) -> Result<u32, String> {
  let number = parse_positive_u32(name, value)?;
  if number > MAX_DIMENSION {
    return Err(format!("{name} must not exceed {MAX_DIMENSION}"));
  }
  Ok(number)
}

pub fn help() -> &'static str {
  "Usage: andromeda-runner [--backend dx11|dx12] [--standalone | --framework PATH] [--frames N] [--fixed-dt SECONDS] [--width N] [--height N]\n\n  --backend dx11|dx12 select the native rendering backend (default: dx11)\n  --standalone       render without loading the neighboring payload\n  --framework PATH   load a specific full-path payload\n  --frames N         render exactly N submitted frames\n  --fixed-dt SECONDS use a positive finite animation step\n  --width N          positive window width, at most 8192\n  --height N         positive window height, at most 8192\n  --help             print this help"
}

#[cfg(test)]
mod tests {
  use super::{Backend, FrameworkMode, Options, ParseResult, parse};
  use std::ffi::OsString;
  use std::path::PathBuf;

  fn args(values: &[&str]) -> Vec<OsString> {
    values.iter().map(OsString::from).collect()
  }

  #[test]
  fn defaults_to_neighbor_payload() {
    assert_eq!(
      parse(args(&["runner"])).unwrap(),
      ParseResult::Run(Options {
        backend: Backend::Dx11,
        framework: FrameworkMode::DefaultNeighbor,
        frames: None,
        fixed_dt: None,
        width: 1280,
        height: 720
      })
    );
  }

  #[test]
  fn standalone_and_explicit_framework_conflict() {
    assert!(parse(args(&["runner", "--standalone", "--framework", "payload.dll"])).is_err());
    assert!(parse(args(&["runner", "--framework", "payload.dll", "--standalone"])).is_err());
  }

  #[test]
  fn explicit_backend_is_selected_without_changing_other_options() {
    assert_eq!(
      parse(args(&[
        "runner",
        "--backend",
        "dx12",
        "--standalone",
        "--frames",
        "3",
        "--fixed-dt",
        "0.25"
      ]))
      .unwrap(),
      ParseResult::Run(Options {
        backend: Backend::Dx12,
        framework: FrameworkMode::Standalone,
        frames: Some(3),
        fixed_dt: Some(0.25),
        width: 1280,
        height: 720
      })
    );
  }

  #[test]
  fn unknown_backend_is_rejected() {
    assert!(parse(args(&["runner", "--backend", "vulkan"])).is_err());
  }

  #[test]
  fn missing_backend_value_is_rejected() {
    assert!(parse(args(&["runner", "--backend"])).is_err());
  }

  #[test]
  fn unicode_framework_path_is_preserved() {
    let result = parse(vec![
      OsString::from("runner"),
      OsString::from("--framework"),
      OsString::from("测试/andromeda.dll"),
    ])
    .unwrap();
    assert_eq!(
      result,
      ParseResult::Run(Options {
        backend: Backend::Dx11,
        framework: FrameworkMode::Explicit(PathBuf::from("测试/andromeda.dll")),
        frames: None,
        fixed_dt: None,
        width: 1280,
        height: 720
      })
    );
  }

  #[test]
  fn bounded_values_require_positive_finite_inputs() {
    assert!(parse(args(&["runner", "--frames", "0"])).is_err());
    assert!(parse(args(&["runner", "--fixed-dt", "NaN"])).is_err());
    assert!(parse(args(&["runner", "--fixed-dt", "0"])).is_err());
    assert!(parse(args(&["runner", "--width", "8193"])).is_err());
    assert!(parse(args(&["runner", "--height", "0"])).is_err());
  }

  #[test]
  fn help_is_a_distinct_result() {
    assert_eq!(parse(args(&["runner", "--help"])), Ok(ParseResult::Help));
  }
}
