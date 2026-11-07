#!/usr/bin/env python3
"""Package one already-built staged plugin into a repository ZIP."""

from __future__ import annotations

import argparse
import importlib.util
import os
from pathlib import Path
import tempfile
import zipfile

from plugin_repository_common import (
    MAX_ARCHIVE_BYTES,
    MAX_ENTRIES,
    MAX_EXPANDED_BYTES,
    HOST_MANAGED_NAMES,
    ValidationError,
    is_symlink,
    parse_manifest_bytes,
    validate_member_name,
)


def package(staged: Path, output_dir: Path) -> Path:
    if not staged.is_dir() or is_symlink(staged):
        raise ValidationError(f"staged plugin directory is not a real directory: {staged}")
    if output_dir.exists() and (is_symlink(output_dir) or not output_dir.is_dir()):
        raise ValidationError(f"output path is not a real directory: {output_dir}")
    output_dir.mkdir(parents=True, exist_ok=True)
    output_dir = output_dir.resolve()
    staged = staged.resolve()
    if output_dir == staged:
        raise ValidationError("output directory must differ from staged plugin directory")

    manifest_path = staged / "plugin.json"
    if is_symlink(manifest_path) or not manifest_path.is_file():
        raise ValidationError("staged plugin must contain a regular root plugin.json")
    manifest = parse_manifest_bytes(manifest_path.read_bytes())
    archive_name = f"{manifest['id']}-{manifest['version']}.zip"
    destination = output_dir / archive_name
    excluded_root = output_dir if output_dir != staged and output_dir.is_relative_to(staged) else None

    files: list[tuple[str, Path]] = []
    folded: set[str] = set()
    expanded = 0
    for root, dirs, names in os.walk(staged, topdown=True, followlinks=False):
        root_path = Path(root)
        if excluded_root is not None and (root_path == excluded_root or excluded_root in root_path.parents):
            dirs[:] = []
            continue
        kept_dirs: list[str] = []
        for directory in dirs:
            path = root_path / directory
            if excluded_root is not None and (path == excluded_root or excluded_root in path.parents):
                continue
            if is_symlink(path):
                raise ValidationError(f"symlink input is not allowed: {path}")
            kept_dirs.append(directory)
        dirs[:] = kept_dirs
        for name in names:
            path = root_path / name
            if path == destination or (excluded_root is not None and (path == excluded_root or excluded_root in path.parents)):
                continue
            if is_symlink(path):
                raise ValidationError(f"symlink input is not allowed: {path}")
            if not path.is_file():
                raise ValidationError(f"payload entry is not a regular file: {path}")
            relative = path.relative_to(staged).as_posix()
            normalized = validate_member_name(relative)
            if normalized.casefold() in HOST_MANAGED_NAMES:
                raise ValidationError(f"package may not contain host-managed file: {normalized}")
            folded_name = normalized.casefold()
            if folded_name in folded:
                raise ValidationError(f"case-insensitive duplicate payload path: {normalized}")
            folded.add(folded_name)
            size = path.stat().st_size
            if size > MAX_EXPANDED_BYTES:
                raise ValidationError(f"payload member exceeds {MAX_EXPANDED_BYTES} bytes: {normalized}")
            expanded += size
            if expanded > MAX_EXPANDED_BYTES:
                raise ValidationError(f"expanded payload exceeds {MAX_EXPANDED_BYTES} bytes")
            files.append((normalized, path))

    if len(files) > MAX_ENTRIES:
        raise ValidationError(f"plugin contains more than {MAX_ENTRIES} entries")
    binary = manifest["binary"]
    if binary not in {name for name, _ in files}:
        raise ValidationError(f"declared binary is missing: {binary}")
    if "plugin.json" not in {name for name, _ in files}:
        raise ValidationError("plugin.json is missing from package")

    temporary: Path | None = None
    try:
        with tempfile.NamedTemporaryFile(prefix=f".{archive_name}.", suffix=".tmp", dir=output_dir, delete=False) as handle:
            temporary = Path(handle.name)
        with zipfile.ZipFile(temporary, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9, allowZip64=False) as archive:
            for name, path in sorted(files):
                info = zipfile.ZipInfo(name, date_time=(1980, 1, 1, 0, 0, 0))
                info.create_system = 3
                info.external_attr = 0o100644 << 16
                info.compress_type = zipfile.ZIP_DEFLATED
                with path.open("rb") as source, archive.open(info, "w") as target:
                    while chunk := source.read(1024 * 1024):
                        target.write(chunk)
        if temporary.stat().st_size > MAX_ARCHIVE_BYTES:
            raise ValidationError(f"ZIP output exceeds {MAX_ARCHIVE_BYTES} bytes")
        os.replace(temporary, destination)
        temporary = None
    finally:
        if temporary is not None:
            temporary.unlink(missing_ok=True)
    return destination


def _load_repository_generator():
    generator_path = Path(__file__).with_name("generate-plugin-repo.py")
    spec = importlib.util.spec_from_file_location("andromeda_generate_plugin_repo", generator_path)
    if spec is None or spec.loader is None:
        raise ValidationError(f"could not load repository generator: {generator_path}")
    generator = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(generator)
    return generator


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("staged_plugin", type=Path, help="staged plugin directory containing root plugin.json")
    parser.add_argument("output_directory", type=Path, help="directory in which to write <id>-<version>.zip")
    parser.add_argument("--base-url", required=True, help="absolute HTTP(S) directory URL for the repository ZIPs")
    args = parser.parse_args()
    try:
        generator = _load_repository_generator()
        base_url = generator.base_directory_url(args.base_url)
        output = package(args.staged_plugin, args.output_directory)
        index = generator.generate(output.parent, base_url)
    except (OSError, ValidationError, zipfile.BadZipFile) as error:
        parser.error(str(error))
    print(output)
    print(index)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
