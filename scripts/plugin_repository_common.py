"""Shared validation helpers for the plugin package/repository CLIs.

This module intentionally uses only the Python standard library.  Its limits
mirror the limits enforced by the Rust package store.
"""

from __future__ import annotations

import json
import re
import stat
from pathlib import Path


MAX_ARCHIVE_BYTES = 64 * 1024 * 1024
MAX_EXPANDED_BYTES = 256 * 1024 * 1024
MAX_ENTRIES = 2048
MAX_RELEASES = 512
MAX_INDEX_BYTES = 4 * 1024 * 1024
MAX_METADATA_BYTES = 1 * 1024 * 1024
MAX_MEMBER_NAME_BYTES = 4096
HOST_MANAGED_NAMES = {".installed.json", "active.json"}

SEMVER = re.compile(
    r"^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)"
    r"(?:-((?:0|[1-9][0-9]*|[0-9A-Za-z-]+)(?:\.(?:0|[1-9][0-9]*|[0-9A-Za-z-]+))*))?"
    r"(?:\+([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?$"
)
ID = re.compile(r"^[a-z0-9](?:[a-z0-9._-]{0,126}[a-z0-9])?$")
RESERVED = {"con", "prn", "aux", "nul", *(f"com{i}" for i in range(1, 10)), *(f"lpt{i}" for i in range(1, 10))}


class ValidationError(ValueError):
    """An input violates the package/repository contract."""


def is_reserved_component(component: str) -> bool:
    return component.split(".", 1)[0].lower() in RESERVED


def validate_id(value: object, label: str = "plugin ID") -> str:
    if not isinstance(value, str) or len(value) < 1 or len(value) > 128 or not ID.fullmatch(value):
        raise ValidationError(f"{label} must be 1..=128 lowercase ASCII letters/digits with internal '.', '-' or '_'")
    if is_reserved_component(value) or any(is_reserved_component(part) for part in re.split(r"[._-]", value)):
        raise ValidationError(f"{label} {value!r} contains a reserved Windows component")
    return value


def validate_path(value: object, label: str) -> str:
    if not isinstance(value, str) or not value or "\x00" in value or "\\" in value or ":" in value:
        raise ValidationError(f"{label} must be a portable relative path")
    if value.startswith("/") or value.endswith("/"):
        raise ValidationError(f"{label} must be a portable relative path")
    parts = value.split("/")
    if any(
        not part or part in {".", ".."} or part.endswith((" ", ".")) or is_reserved_component(part)
        for part in parts
    ):
        raise ValidationError(f"{label} contains an unsafe path component")
    return "/".join(parts)


def validate_semver(value: object, label: str = "version") -> str:
    match = SEMVER.fullmatch(value) if isinstance(value, str) else None
    if match is None:
        raise ValidationError(f"{label} must be a semantic version (for example 1.2.3)")
    prerelease = match.group(4)
    if prerelease and any(identifier.isdigit() and len(identifier) > 1 and identifier.startswith("0") for identifier in prerelease.split(".")):
        raise ValidationError(f"{label} has a prerelease numeric identifier with a leading zero")
    return value


def validate_version_requirement(value: object, label: str) -> str:
    """Validate the common semver::VersionReq grammar used by manifests.

    Rust's semver crate has a larger grammar (wildcards and shorthand are
    included here); this deliberately rejects malformed comparators while
    accepting the forms documented by the repository contract.
    """
    if not isinstance(value, str) or not value.strip():
        raise ValidationError(f"{label} must be a semver version requirement")
    text = value.strip()
    if "||" in text:
        raise ValidationError(f"{label} contains unsupported '||' semver alternatives")
    for comparator in re.split(r"\s*,\s*|\s+", text):
        if not comparator:
            continue
        if comparator in {"*", "x", "X"}:
            continue
        match = re.fullmatch(r"(\^|~|>=|<=|>|<|=)?\s*(\d+|[xX*])(?:\.(\d+|[xX*]))?(?:\.(\d+|[xX*]))?(?:-([0-9A-Za-z.-]+))?(?:\+[0-9A-Za-z.-]+)?", comparator)
        if match is None:
            raise ValidationError(f"{label} contains invalid semver requirement {comparator!r}")
        major, minor, patch = match.group(2), match.group(3), match.group(4)
        if major in {"x", "X", "*"}:
            continue
        if minor in {"x", "X", "*", None} or patch in {"x", "X", "*", None}:
            continue
        validate_semver("%s.%s.%s%s" % (major, minor, patch, ("-" + match.group(5)) if match.group(5) else ""), label)
    return value


def validate_manifest(manifest: object) -> dict[str, object]:
    if not isinstance(manifest, dict):
        raise ValidationError("plugin.json must contain a JSON object")
    validate_id(manifest.get("id"))
    validate_semver(manifest.get("version"))
    if manifest.get("abi_major") != 1 or isinstance(manifest.get("abi_major"), bool):
        raise ValidationError("managed plugins must declare ABI major 1")
    binary = validate_path(manifest.get("binary"), "binary")
    if "logo" in manifest and manifest["logo"] is not None:
        validate_path(manifest["logo"], "logo")
    if "hot_update" in manifest and not isinstance(manifest["hot_update"], bool):
        raise ValidationError("hot_update must be a boolean")
    if "dependencies" in manifest:
        dependencies = manifest["dependencies"]
        if not isinstance(dependencies, dict):
            raise ValidationError("dependencies must be an object")
        for dependency, requirement in dependencies.items():
            validate_id(dependency, "dependency ID")
            validate_version_requirement(requirement, f"dependency {dependency}")
    if "required_interfaces" in manifest:
        interfaces = manifest["required_interfaces"]
        if not isinstance(interfaces, list):
            raise ValidationError("required_interfaces must be an array")
        for item in interfaces:
            if not isinstance(item, dict) or not isinstance(item.get("name"), str):
                raise ValidationError("each required interface needs a name")
            for field in ("major", "min_minor", "min_size"):
                if not isinstance(item.get(field), int) or isinstance(item.get(field), bool) or item[field] < 0:
                    raise ValidationError(f"required interface {field} must be a non-negative integer")
    for field in ("name", "description", "fingerprint"):
        if field in manifest and manifest[field] is not None and not isinstance(manifest[field], str):
            raise ValidationError(f"{field} must be a string")
    if "games" in manifest and manifest["games"] is not None and not isinstance(manifest["games"], list):
        raise ValidationError("games must be an array")
    # Return the original object so unknown fields and their exact values are retained.
    manifest["binary"] = binary
    return manifest


def validate_member_name(name: str) -> str:
    if not isinstance(name, str) or not name or "\x00" in name or "\\" in name or name.startswith("/") or ":" in name:
        raise ValidationError(f"unsafe ZIP path {name!r}")
    if len(name.encode("utf-8", "surrogatepass")) > MAX_MEMBER_NAME_BYTES:
        raise ValidationError(f"ZIP member name is too long: {name!r}")
    trimmed = name.rstrip("/")
    if not trimmed:
        raise ValidationError(f"unsafe ZIP path {name!r}")
    parts = trimmed.split("/")
    if any(not part or part in {".", ".."} or part.endswith((" ", ".")) or is_reserved_component(part) for part in parts):
        raise ValidationError(f"unsafe ZIP path {name!r}")
    return "/".join(parts)


def parse_manifest_bytes(raw: bytes) -> dict[str, object]:
    if len(raw) > MAX_METADATA_BYTES:
        raise ValidationError(f"plugin.json exceeds {MAX_METADATA_BYTES} bytes")
    try:
        manifest = json.loads(raw.decode("utf-8"))
    except (UnicodeDecodeError, json.JSONDecodeError) as error:
        raise ValidationError(f"invalid plugin.json: {error}") from error
    return validate_manifest(manifest)


def is_symlink(path: Path) -> bool:
    return path.is_symlink() or stat.S_ISLNK(path.lstat().st_mode)
