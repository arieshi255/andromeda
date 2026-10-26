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
  use super::cli::quote_windows_arg;

  #[test]
  fn windows_argument_quoting_is_shell_free() {
    assert_eq!(quote_windows_arg("plain"), "plain");
    assert_eq!(quote_windows_arg("two words"), "\"two words\"");
    assert_eq!(quote_windows_arg("a\\b\\"), "\"a\\b\\\\\"");
    assert_eq!(quote_windows_arg("a\"b"), "\"a\\\"b\"");
  }
}
