#!/usr/bin/env python3
"""Generate a deterministic Andromeda plugin repository index."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import tempfile
from urllib.parse import quote, urlsplit, urlunsplit
import zipfile

from plugin_repository_common import (
    MAX_ARCHIVE_BYTES,
    MAX_ENTRIES,
    MAX_EXPANDED_BYTES,
    MAX_INDEX_BYTES,
    MAX_RELEASES,
    HOST_MANAGED_NAMES,
    ValidationError,
    is_symlink,
    parse_manifest_bytes,
    validate_member_name,
)


def base_directory_url(value: str) -> str:
    try:
        parsed = urlsplit(value)
    except ValueError as error:
        raise ValidationError(f"--base-url is not a valid URL: {error}") from error
    if parsed.scheme not in {"http", "https"} or not parsed.netloc:
        raise ValidationError("--base-url must be an absolute HTTP(S) URL")
    if parsed.username is not None or parsed.password is not None or parsed.fragment or parsed.query:
        raise ValidationError("--base-url may not contain credentials, query parameters, or a fragment")
    path = parsed.path or "/"
    if not path.endswith("/"):
        path += "/"
    return urlunsplit((parsed.scheme, parsed.netloc, path, "", ""))


def inspect_archive(path: Path) -> dict[str, object]:
    size = path.stat().st_size
    if size > MAX_ARCHIVE_BYTES:
        raise ValidationError(f"ZIP exceeds {MAX_ARCHIVE_BYTES} bytes: {path.name}")
    with zipfile.ZipFile(path) as archive:
        if len(archive.infolist()) > MAX_ENTRIES:
            raise ValidationError(f"ZIP contains more than {MAX_ENTRIES} entries: {path.name}")
        names: set[str] = set()
        expanded = 0
        compressed = 0
        manifest_raw: bytes | None = None
        binary_names: set[str] = set()
        for info in archive.infolist():
            normalized = validate_member_name(info.filename)
            if normalized.casefold() in HOST_MANAGED_NAMES:
                raise ValidationError(f"ZIP may not contain host-managed file: {normalized}")
            folded = normalized.casefold()
            if folded in names:
                raise ValidationError(f"ZIP contains case-insensitive duplicate {normalized}: {path.name}")
            names.add(folded)
            if (info.external_attr >> 16) & 0o170000 == 0o120000:
                raise ValidationError(f"ZIP symlink entry is not allowed: {normalized}")
            compressed += info.compress_size
            if compressed > MAX_ARCHIVE_BYTES:
                raise ValidationError(f"ZIP compressed content exceeds {MAX_ARCHIVE_BYTES} bytes: {path.name}")
            if info.is_dir():
                continue
            if info.file_size > MAX_EXPANDED_BYTES or info.compress_size > MAX_ARCHIVE_BYTES:
                raise ValidationError(f"ZIP member size exceeds limits: {normalized}")
            expanded += info.file_size
            if expanded > MAX_EXPANDED_BYTES:
                raise ValidationError(f"ZIP expanded content exceeds {MAX_EXPANDED_BYTES} bytes: {path.name}")
            if normalized == "plugin.json":
                if info.file_size > 1 * 1024 * 1024:
                    raise ValidationError(f"plugin.json exceeds metadata size limit: {path.name}")
                manifest_raw = archive.read(info)
            binary_names.add(normalized)
        if manifest_raw is None:
            raise ValidationError(f"ZIP must contain root plugin.json: {path.name}")
        manifest = parse_manifest_bytes(manifest_raw)
        if "download_url" in manifest or "sha256" in manifest:
            raise ValidationError(f"plugin.json may not contain generated index fields: {path.name}")
        if manifest["binary"] not in binary_names:
            raise ValidationError(f"ZIP is missing declared binary {manifest['binary']}: {path.name}")
        return manifest


def generate(zip_directory: Path, base_url: str, output: Path | None = None) -> Path:
    if not zip_directory.is_dir() or is_symlink(zip_directory):
        raise ValidationError(f"ZIP directory is not a real directory: {zip_directory}")
    if output is None:
        output = zip_directory / "repo.json"
    base_url = base_directory_url(base_url)
    archives: list[Path] = []
    for candidate in zip_directory.iterdir():
        if candidate.suffix.lower() != ".zip":
            continue
        if is_symlink(candidate):
            raise ValidationError(f"symlink input is not allowed: {candidate}")
        if not candidate.is_file():
            raise ValidationError(f"ZIP entry is not a regular file: {candidate}")
        archives.append(candidate)
    archives.sort(key=lambda item: item.name)
    if len(archives) > MAX_RELEASES:
        raise ValidationError(f"repository contains more than {MAX_RELEASES} releases")
    releases: list[dict[str, object]] = []
    seen: set[tuple[str, str]] = set()
    for archive in archives:
        manifest = inspect_archive(archive)
        key = (str(manifest["id"]), str(manifest["version"]))
        if key in seen:
            raise ValidationError(f"repository repeats release {key[0]}@{key[1]}")
        seen.add(key)
        release = dict(manifest)
        release["download_url"] = base_url + quote(archive.name, safe="")
        release["sha256"] = hashlib.sha256(archive.read_bytes()).hexdigest()
        releases.append(release)
    encoded = (json.dumps({"schema_version": 1, "plugins": releases}, ensure_ascii=False, indent=2, sort_keys=True) + "\n").encode("utf-8")
    if len(encoded) > MAX_INDEX_BYTES:
        raise ValidationError(f"repository index exceeds {MAX_INDEX_BYTES} bytes")
    output.parent.mkdir(parents=True, exist_ok=True)
    temporary: Path | None = None
    try:
        with tempfile.NamedTemporaryFile(prefix=f".{output.name}.", suffix=".tmp", dir=output.parent, delete=False) as handle:
            temporary = Path(handle.name)
            handle.write(encoded)
            handle.flush()
            os.fsync(handle.fileno())
        os.replace(temporary, output)
        temporary = None
    finally:
        if temporary is not None:
            temporary.unlink(missing_ok=True)
    return output


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("zip_directory", type=Path, help="directory containing plugin ZIPs")
    parser.add_argument("--base-url", required=True, help="absolute HTTP(S) directory URL for the ZIPs")
    parser.add_argument("--output", type=Path, help="index path (default: ZIP directory/repo.json)")
    args = parser.parse_args()
    try:
        output = generate(args.zip_directory, args.base_url, args.output)
    except (OSError, ValidationError, zipfile.BadZipFile) as error:
        parser.error(str(error))
    print(output)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
