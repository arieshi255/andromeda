use std::{env, fs, path::PathBuf};

fn main() {
  println!("cargo:rerun-if-env-changed=CARGO_FEATURE_PROXY_DINPUT8");
  if env::var_os("CARGO_FEATURE_PROXY_DINPUT8").is_none() {
    return;
  }
  let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is required"));
  let def = out.join("andromeda_dinput8.def");
  fs::write(
    &def,
    "EXPORTS\nDirectInput8Create @1\nDllCanUnloadNow @2\nDllGetClassObject @3\nDllRegisterServer @4\nDllUnregisterServer @5\nGetdfDIJoystick @6\nAndromedaInitialize @100\nAndromedaQueryStatus @101\n"
  )
  .expect("write dinput8 export definition");

  let target = env::var("TARGET").expect("TARGET is required");
  if target.contains("msvc") {
    println!("cargo:rustc-link-arg-cdylib=/DEF:{}", def.display());
  } else {
    println!("cargo:rustc-link-arg-cdylib=-Wl,{}", def.display());
    println!("cargo:rustc-link-arg-cdylib=-Wl,--exclude-all-symbols");
  }
}
