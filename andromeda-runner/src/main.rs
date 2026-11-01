mod cli;

#[cfg(windows)]
mod app;
#[cfg(windows)]
mod dx12;
#[cfg(windows)]
mod framework;
#[cfg(windows)]
mod renderer;
#[cfg(windows)]
mod scene;

fn main() {
  let parsed = match cli::parse(std::env::args_os()) {
    Ok(value) => value,
    Err(error) => {
      eprintln!("argument error: {error}");
      std::process::exit(2);
    }
  };

  match parsed {
    cli::ParseResult::Help => println!("{}", cli::help()),
    cli::ParseResult::Run(options) => run(options)
  }
}

#[cfg(windows)]
fn run(options: cli::Options) {
  match app::run(options) {
    Ok(summary) => println!("{summary}"),
    Err(error) => {
      eprintln!("runner failure: {error}");
      std::process::exit(1);
    }
  }
}

#[cfg(not(windows))]
fn run(_options: cli::Options) {
  eprintln!("andromeda-runner is a Windows-only D3D11/D3D12 host");
  std::process::exit(1);
}
