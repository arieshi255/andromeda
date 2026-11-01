#!/usr/bin/env python3
"""Build the local, reproducible HTML surface for plugin authors.

This deliberately uses only checked-in inputs and the local Cargo/Doxygen
install.  The generated directory is an artifact, not a release bundle.
"""

from __future__ import annotations

import argparse
import html
import json
import os
import re
from pathlib import Path
import shutil
import signal
import subprocess
import sys
import time
from html.parser import HTMLParser


ROOT = Path(__file__).resolve().parents[1]
DEFAULT_OUTPUT = ROOT / "target" / "plugin-docs"
DOXYFILE = ROOT / "docs" / "Doxyfile"
GENERIC_PACKAGES = ("andromeda-abi", "andromeda-sdk")
FFXIV_PACKAGES = ("andromeda-ffxiv-api", "andromeda-ffxiv-sdk")
GENERIC_CRATES = ("andromeda_abi", "andromeda_sdk")
FFXIV_CRATES = ("andromeda_ffxiv_api", "andromeda_ffxiv_sdk")


class LinkParser(HTMLParser):
  def __init__(self) -> None:
    super().__init__()
    self.hrefs: list[str] = []

  def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
    if tag == "a":
      for key, value in attrs:
        if key == "href" and value:
          self.hrefs.append(value)


def command_text(command: list[str]) -> str:
  return " ".join(subprocess.list2cmdline([item]) for item in command)


def tool_version(command: list[str]) -> str:
  try:
    result = subprocess.run(command, cwd=ROOT, check=True, capture_output=True, text=True)
  except (OSError, subprocess.CalledProcessError) as error:
    raise RuntimeError(f"required tool is unavailable: {' '.join(command)} ({error})") from error
  return (result.stdout or result.stderr).strip().splitlines()[0]


def run_command(command: list[str], timeout: int | None, label: str) -> dict[str, object]:
  print(f"[{label}] {command_text(command)}", flush=True)
  started = time.monotonic()
  process: subprocess.Popen[str] | None = None
  try:
    process = subprocess.Popen(
      command,
      cwd=ROOT,
      stdout=subprocess.PIPE,
      stderr=subprocess.STDOUT,
      text=True,
      start_new_session=True
    )
    output, _ = process.communicate(timeout=timeout)
  except subprocess.TimeoutExpired:
    assert process is not None
    try:
      os.killpg(process.pid, signal.SIGTERM)
    except ProcessLookupError:
      pass
    output, _ = process.communicate(timeout=10)
    print(output, end="")
    print(f"[{label}] timed out after {timeout}s; optional documentation omitted", file=sys.stderr)
    return {
      "command": command,
      "status": "timeout",
      "exit_code": None,
      "seconds": round(time.monotonic() - started, 3),
      "output": output[-4000:]
    }
  except OSError as error:
    raise RuntimeError(f"could not start {label}: {error}") from error

  print(output, end="")
  return {
    "command": command,
    "status": "passed" if process.returncode == 0 else "failed",
    "exit_code": process.returncode,
    "seconds": round(time.monotonic() - started, 3),
    "output": output[-4000:]
  }


def reset_generated_paths(output: Path) -> None:
  output.mkdir(parents=True, exist_ok=True)
  for name in ("rustdoc", "c-api", ".cargo-target", "index.html", "plugin-developer.html", "examples"):
    path = output / name
    if path.is_dir():
      shutil.rmtree(path)
    elif path.exists():
      path.unlink()
  (output / "generation.json").write_text(json.dumps({"generator": "scripts/generate-plugin-docs.py", "status": "incomplete"}) + "\n")


def validate_output_path(raw_output: Path) -> Path:
  """Allow only the documented artifact roots and never follow symlinks."""
  raw = raw_output.expanduser()
  if not raw.is_absolute():
    raw = ROOT / raw
  output = Path(os.path.abspath(raw))
  allowed_target = ROOT / "target"
  allowed_tmp = Path("/tmp/opencode")
  if not (allowed_tmp in output.parents or allowed_target in output.parents):
    raise RuntimeError("--output must be a child under repository target/ or /tmp/opencode")
  existing = output
  while existing != existing.parent:
    if existing.is_symlink():
      raise RuntimeError(f"--output path may not contain symlinks: {existing}")
    existing = existing.parent
  if output.exists() and not output.is_dir():
    raise RuntimeError(f"--output is not a directory: {output}")
  marker = output / "generation.json"
  generated_names = ("rustdoc", "c-api", ".cargo-target", "index.html", "plugin-developer.html", "examples", "generation.json")
  if output.exists() and any((output / name).exists() for name in generated_names):
    is_ours = False
    if marker.is_file():
      try:
        is_ours = json.loads(marker.read_text(encoding="utf-8")).get("generator") == "scripts/generate-plugin-docs.py"
      except (OSError, ValueError):
        is_ours = False
    if not is_ours:
      raise RuntimeError(
        f"refusing to reset existing unrelated output directory {output}; use a new child under target/ or /tmp/opencode"
      )
  return output


def find_doc_root(target_dir: Path) -> Path:
  candidates = sorted(path for path in target_dir.glob("*/doc") if path.is_dir())
  if not candidates:
    candidates = sorted(path for path in target_dir.glob("doc") if path.is_dir())
  if not candidates:
    raise RuntimeError(f"Cargo completed but no rustdoc directory was found below {target_dir}")
  return candidates[0]


def copy_rustdoc(target_dir: Path, output: Path, crates: tuple[str, ...]) -> list[str]:
  source = find_doc_root(target_dir)
  missing = [crate for crate in crates if not (source / crate / "index.html").is_file()]
  if missing:
    raise RuntimeError(f"rustdoc did not produce: {', '.join(missing)}")
  destination = output / "rustdoc"
  shutil.copytree(source, destination)
  return [f"rustdoc/{crate}/index.html" for crate in crates]


def validate_links(root: Path, links: list[str]) -> None:
  for link in links:
    if link.startswith(("http:", "https:", "mailto:", "#")):
      raise RuntimeError(f"root index has an unexpected non-local link: {link}")
    relative = link.split("#", 1)[0].split("?", 1)[0]
    if not relative:
      continue
    target = (root / relative).resolve()
    try:
      target.relative_to(root.resolve())
    except ValueError as error:
      raise RuntimeError(f"root index link escapes output directory: {link}") from error
    if not target.is_file():
      raise RuntimeError(f"root index link is broken: {link} -> {target}")


def inline_markdown(text: str, link_map: dict[str, str]) -> str:
  escaped = html.escape(text, quote=False)
  escaped = re.sub(r"`([^`]+)`", r"<code>\1</code>", escaped)

  def replace_link(match: re.Match[str]) -> str:
    label = match.group(1)
    target = match.group(2)
    href = link_map.get(target)
    return f'<a href="{html.escape(href, quote=True)}">{label}</a>' if href else label

  return re.sub(r"\[([^]]+)\]\(([^)]+)\)", replace_link, escaped)


def write_guide_and_examples(output: Path) -> list[str]:
  """Bundle a sanitized guide and the exact checked-in example sources."""
  guide_source = ROOT / "docs" / "plugin-developer.md"
  c_source = ROOT / "scripts" / "ffxiv-api-fixtures" / "commands_client.c"
  rust_source = ROOT / "examples" / "plugins" / "rust" / "src" / "lib.rs"
  for source in (guide_source, c_source, rust_source):
    if not source.is_file():
      raise RuntimeError(f"missing documentation input: {source}")
  examples = output / "examples"
  examples.mkdir(parents=True, exist_ok=True)
  shutil.copy2(c_source, examples / "commands_client.c")
  shutil.copy2(rust_source, examples / "rust-plugin.rs")

  link_map = {
    "../andromeda-abi/include/andromeda.h": "c-api/andromeda_8h_source.html",
    "../andromeda-abi/include/andromeda_commands.h": "c-api/andromeda__commands_8h_source.html",
    "../andromeda-abi/include/andromeda_lifecycle.h": "c-api/andromeda__lifecycle_8h_source.html",
    "../andromeda-sdk/src/lib.rs": "rustdoc/andromeda_sdk/index.html",
    "../andromeda-abi/src/lib.rs": "rustdoc/andromeda_abi/index.html",
    "../scripts/ffxiv-api-fixtures/commands_client.c": "examples/commands_client.c",
    "../examples/plugins/rust/src/lib.rs": "examples/rust-plugin.rs",
    "../target/plugin-docs/index.html": "index.html"
  }
  lines = guide_source.read_text(encoding="utf-8").splitlines()
  rendered: list[str] = [
    "<!doctype html>",
    '<html lang="en"><head><meta charset="utf-8"><title>Andromeda plugin developer guide</title></head><body>'
  ]
  in_code = False
  code_language = ""
  paragraph: list[str] = []
  list_open = False

  def flush_paragraph() -> None:
    nonlocal paragraph
    if paragraph:
      rendered.append(f"<p>{inline_markdown(' '.join(paragraph), link_map)}</p>")
      paragraph = []

  def close_list() -> None:
    nonlocal list_open
    if list_open:
      rendered.append("</ul>")
      list_open = False

  for line in lines:
    if line.startswith("```"):
      flush_paragraph()
      close_list()
      if not in_code:
        code_language = html.escape(line[3:].strip(), quote=True)
        rendered.append(f'<pre><code class="language-{code_language}">')
      else:
        rendered.append("</code></pre>")
      in_code = not in_code
      continue
    if in_code:
      rendered.append(html.escape(line, quote=False))
      continue
    if not line.strip():
      flush_paragraph()
      close_list()
      continue
    heading = re.match(r"^(#{1,6})\s+(.*)$", line)
    if heading:
      flush_paragraph()
      close_list()
      level = len(heading.group(1))
      rendered.append(f"<h{level}>{inline_markdown(heading.group(2), link_map)}</h{level}>")
      continue
    bullet = re.match(r"^\*\s+(.*)$", line)
    if bullet:
      flush_paragraph()
      if not list_open:
        rendered.append("<ul>")
        list_open = True
      rendered.append(f"<li>{inline_markdown(bullet.group(1), link_map)}</li>")
      continue
    close_list()
    paragraph.append(line.strip())
  flush_paragraph()
  close_list()
  if in_code:
    raise RuntimeError("unclosed code fence in plugin developer guide")
  rendered.append("</body></html>")
  (output / "plugin-developer.html").write_text("\n".join(rendered) + "\n", encoding="utf-8")
  return ["plugin-developer.html", "examples/commands_client.c", "examples/rust-plugin.rs"]


def write_index(output: Path, rustdoc_links: list[str], ffxiv_enabled: bool, bundle_links: list[str]) -> list[str]:
  items = [
    ("Rust SDK", rustdoc_links[1], "Ergonomic Rust wrappers over the stable C ABI."),
    ("Rust ABI", rustdoc_links[0], "Canonical dependency-free ABI declarations."),
    ("C ABI reference", "c-api/index.html", "Doxygen reference for generic and public FFXIV headers."),
    ("Developer guide", bundle_links[0], "Sanitized HTML copy of the checked-in quickstart."),
    ("C command example", bundle_links[1], "Exact checked-in native consumer source."),
    ("Rust plugin example", bundle_links[2], "Exact checked-in Rust plugin source.")
  ]
  if ffxiv_enabled:
    items.extend([
      ("FFXIV Rust API", rustdoc_links[2], "Generated public namespace; profile and execution policy remain separate."),
      ("FFXIV Rust SDK facade", rustdoc_links[3], "Compatibility facade over the generated API.")
    ])
  rows = "\n".join(
    f'        <li><a href="{html.escape(link)}">{html.escape(name)}</a> — {html.escape(description)}</li>'
    for name, link, description in items
  )
  boundary = (
    "FFXIV Rust documentation was generated locally; it is API reference only and does not grant profile trust or live-game access."
    if ffxiv_enabled else
    "FFXIV Rust documentation was omitted because the optional bounded rustdoc step did not complete; no FFXIV API claim is made."
  )
  content = f"""<!doctype html>
<html lang="en"><head><meta charset="utf-8"><title>Andromeda plugin documentation</title></head>
<body>
  <h1>Andromeda plugin documentation</h1>
  <p>Generated locally from the checked-in workspace. This is not a deployment or publishing artifact.</p>
  <ul>
{rows}
  </ul>
  <p><strong>Boundary:</strong> {html.escape(boundary)}</p>
  <p>Start with the bundled developer guide above for examples and lifecycle rules.</p>
</body></html>
"""
  (output / "index.html").write_text(content, encoding="utf-8")
  return [link for _, link, _ in items]


def main() -> int:
  parser = argparse.ArgumentParser(description=__doc__)
  parser.add_argument("--output", type=Path, default=DEFAULT_OUTPUT, help="generated directory (default: target/plugin-docs)")
  parser.add_argument(
    "--ffxiv-timeout",
    type=int,
    default=180,
    help="maximum seconds for optional FFXIV rustdoc (default: 180)"
  )
  parser.add_argument("--no-ffxiv", action="store_true", help="skip the optional FFXIV Rust documentation step")
  parser.add_argument("--require-ffxiv", action="store_true", help="fail instead of omitting optional FFXIV rustdoc")
  args = parser.parse_args()

  output = validate_output_path(args.output)
  if args.no_ffxiv and args.require_ffxiv:
    raise RuntimeError("--no-ffxiv conflicts with --require-ffxiv")
  if args.ffxiv_timeout <= 0:
    raise RuntimeError("--ffxiv-timeout must be positive")

  cargo_version = tool_version(["cargo", "--version"])
  rustdoc_version = tool_version(["rustdoc", "--version"])
  doxygen_version = tool_version(["doxygen", "--version"])
  if not doxygen_version.startswith("1.18."):
    raise RuntimeError(f"Doxygen 1.18.x is required, found {doxygen_version}")
  if not DOXYFILE.is_file():
    raise RuntimeError(f"missing Doxygen configuration: {DOXYFILE}")

  reset_generated_paths(output)
  staging = output / ".cargo-target"
  records: list[dict[str, object]] = []
  generic_command = [
    "cargo", "doc", "--locked", "--offline", "--no-deps",
    *sum((["-p", package] for package in GENERIC_PACKAGES), []),
    "--target-dir", str(staging)
  ]
  generic_result = run_command(generic_command, None, "generic rustdoc")
  records.append(generic_result)
  if generic_result["status"] != "passed":
    raise RuntimeError("generic Rust documentation failed")

  ffxiv_result: dict[str, object] | None = None
  ffxiv_enabled = False
  if not args.no_ffxiv:
    ffxiv_command = [
      "cargo", "doc", "--locked", "--offline", "--no-deps",
      *sum((["-p", package] for package in FFXIV_PACKAGES), []),
      "--target-dir", str(staging)
    ]
    ffxiv_result = run_command(ffxiv_command, args.ffxiv_timeout, "optional FFXIV rustdoc")
    records.append(ffxiv_result)
    ffxiv_enabled = ffxiv_result["status"] == "passed"
    if args.require_ffxiv and not ffxiv_enabled:
      raise RuntimeError("required FFXIV Rust documentation failed or timed out")

  rustdoc_links = copy_rustdoc(staging, output, GENERIC_CRATES + (FFXIV_CRATES if ffxiv_enabled else ()))
  doxygen_command = [
    "doxygen", str(DOXYFILE), f"-DOUTPUT_DIRECTORY={output}"
  ]
  doxygen_result = run_command(doxygen_command, None, "C header documentation")
  records.append(doxygen_result)
  if doxygen_result["status"] != "passed":
    raise RuntimeError("Doxygen documentation failed")
  if not (output / "c-api" / "index.html").is_file():
    raise RuntimeError("Doxygen completed without c-api/index.html")

  bundle_links = write_guide_and_examples(output)
  root_links = write_index(output, rustdoc_links, ffxiv_enabled, bundle_links)
  parser_instance = LinkParser()
  parser_instance.feed((output / "index.html").read_text(encoding="utf-8"))
  validate_links(output, parser_instance.hrefs)
  if sorted(root_links) != sorted(parser_instance.hrefs):
    raise RuntimeError("root index link manifest does not match generated links")
  guide_parser = LinkParser()
  guide_parser.feed((output / "plugin-developer.html").read_text(encoding="utf-8"))
  validate_links(output, guide_parser.hrefs)

  manifest = {
    "generator": "scripts/generate-plugin-docs.py",
    "working_directory": str(ROOT),
    "invocation": [str(item) for item in ([sys.executable, *sys.argv])],
    "tools": {"cargo": cargo_version, "rustdoc": rustdoc_version, "doxygen": doxygen_version},
    "commands": records,
    "outputs": sorted(["index.html", *rustdoc_links, "c-api/index.html", *bundle_links]),
    "ffxiv_rustdoc": "generated" if ffxiv_enabled else "omitted (optional bounded step)"
  }
  (output / "generation.json").write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n", encoding="utf-8")
  shutil.rmtree(staging)
  print(f"Generated and validated local plugin docs in {output}")
  return 0


if __name__ == "__main__":
  try:
    raise SystemExit(main())
  except (RuntimeError, OSError) as error:
    print(f"generate-plugin-docs: error: {error}", file=sys.stderr)
    raise SystemExit(1)
