//! Suspended-process early-launch loader. This is intentionally separate from
//! the injected DLL and never attaches to an existing process.

mod cli;
mod pe;
mod process;
mod thunk;

pub fn main<I>(args: I) -> i32
where
  I: IntoIterator<Item = std::ffi::OsString>
{
  match cli::parse(args).and_then(process::launch) {
    Ok(code) => code,
    Err(error) => {
      eprintln!("andromeda-loader: {error}");
      1
    }
  }
}

#[cfg(test)]
mod tests {
  use super::cli::{parse, quote_windows_arg_wide};
  use std::os::windows::ffi::{OsStrExt, OsStringExt};

  #[test]
  fn windows_argument_quoting_is_shell_free() {
    assert_eq!(
      quote_windows_arg_wide(&"plain".encode_utf16().collect::<Vec<_>>()),
      "plain".encode_utf16().collect::<Vec<_>>()
    );
    assert_eq!(
      quote_windows_arg_wide(&"two words".encode_utf16().collect::<Vec<_>>()),
      "\"two words\"".encode_utf16().collect::<Vec<_>>()
    );
    assert_eq!(
      quote_windows_arg_wide(&"a\\b\\".encode_utf16().collect::<Vec<_>>()),
      "\"a\\b\\\\\"".encode_utf16().collect::<Vec<_>>()
    );
    assert_eq!(
      quote_windows_arg_wide(&"a\"b".encode_utf16().collect::<Vec<_>>()),
      "\"a\\\"b\"".encode_utf16().collect::<Vec<_>>()
    );
  }

  #[test]
  fn windows_argument_quoting_preserves_unpaired_surrogates() {
    let units = [0xd800, b' ' as u16, b'x' as u16];
    let quoted = quote_windows_arg_wide(&units);
    assert_eq!(&quoted[1..2], &[0xd800]);
    let original = std::ffi::OsString::from_wide(&units);
    assert_eq!(original.as_os_str().encode_wide().collect::<Vec<_>>(), units);
  }

  #[test]
  fn unix_paths_mode_defers_role_path_validation_and_preserves_target_args() {
    let launch = parse(
      [
        "loader",
        "launch",
        "--unix-paths",
        "--bootstrap",
        "/prefix/bootstrap.dll",
        "--cwd",
        "/prefix",
        "--",
        "/prefix/target.exe",
        "/target/argument"
      ]
      .into_iter()
      .map(std::ffi::OsString::from)
    )
    .unwrap();
    assert!(launch.unix_paths);
    assert_eq!(launch.bootstrap, std::path::PathBuf::from("/prefix/bootstrap.dll"));
    assert_eq!(launch.args, [std::ffi::OsString::from("/target/argument")]);
  }
}
