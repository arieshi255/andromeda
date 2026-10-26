use std::ffi::OsString;
use std::path::PathBuf;

#[derive(Debug)]
pub(crate) struct Launch {
  pub(crate) bootstrap: PathBuf,
  pub(crate) cwd: Option<PathBuf>,
  pub(crate) timeout_ms: u32,
  pub(crate) executable: PathBuf,
  pub(crate) args: Vec<OsString>
}

pub(crate) fn parse<I>(args: I) -> Result<Launch, String>
where
  I: IntoIterator<Item = OsString>
{
  let mut args = args.into_iter();
  let _program = args.next().ok_or_else(|| "missing program name".to_string())?;
  if args.next().as_deref() != Some(std::ffi::OsStr::new("launch")) {
    return Err(
      "usage: andromeda-loader launch --bootstrap ABS_DLL [--cwd ABS_DIR] [--timeout-ms N] -- ABS_EXE [ARG...]".into()
    );
  }
  let mut bootstrap = None;
  let mut cwd = None;
  let mut timeout_ms = 30_000;
  let mut target = None;
  let mut target_args = Vec::new();
  let mut after_separator = false;
  let mut rest = args.peekable();
  while let Some(value) = rest.next() {
    if after_separator {
      if target.is_none() {
        target = Some(PathBuf::from(value));
      } else {
        target_args.push(value);
      }
      continue;
    }
    if value == "--" {
      after_separator = true;
    } else if value == "--bootstrap" {
      bootstrap = Some(PathBuf::from(rest.next().ok_or("--bootstrap needs a path")?));
    } else if value == "--cwd" {
      cwd = Some(PathBuf::from(rest.next().ok_or("--cwd needs a path")?));
    } else if value == "--timeout-ms" {
      let raw = rest.next().ok_or("--timeout-ms needs a number")?;
      timeout_ms = raw
        .to_str()
        .ok_or("timeout is not UTF-8")?
        .parse()
        .map_err(|_| "invalid timeout")?;
      if timeout_ms == 0 {
        return Err("timeout must be non-zero".into());
      }
    } else {
      return Err(format!("unexpected option: {}", value.to_string_lossy()));
    }
  }
  let bootstrap = require_absolute(bootstrap.ok_or("--bootstrap is required")?, "bootstrap")?;
  let executable = require_absolute(target.ok_or("target executable is required after --")?, "target")?;
  if let Some(ref directory) = cwd {
    require_absolute(directory.clone(), "cwd")?;
  }
  Ok(Launch {
    bootstrap,
    cwd,
    timeout_ms,
    executable,
    args: target_args
  })
}

fn require_absolute(path: PathBuf, label: &str) -> Result<PathBuf, String> {
  if !path.is_absolute() {
    return Err(format!("{label} path must be absolute"));
  }
  Ok(path)
}

pub(crate) fn quote_windows_arg(value: &str) -> String {
  if !value.is_empty() && !value.chars().any(|c| c.is_ascii_whitespace() || c == '"' || c == '\\') {
    return value.to_string();
  }
  let mut result = String::from("\"");
  let mut slashes = 0;
  for character in value.chars() {
    if character == '\\' {
      slashes += 1;
    } else if character == '"' {
      result.push_str(&"\\".repeat(slashes * 2 + 1));
      result.push('"');
      slashes = 0;
    } else {
      result.push_str(&"\\".repeat(slashes));
      result.push(character);
      slashes = 0;
    }
  }
  result.push_str(&"\\".repeat(slashes * 2));
  result.push('"');
  result
}
