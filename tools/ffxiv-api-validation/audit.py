#!/usr/bin/env python3
"""Summarize a finished emitter report without turning gaps into success."""

from __future__ import annotations

import argparse
import hashlib
import json
import re
from collections import Counter
from pathlib import Path
from typing import Any


def rows(value: Any) -> list[dict[str, Any]]:
    return [item for item in value if isinstance(item, dict)] if isinstance(value, list) else []


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def counts(items: list[dict[str, Any]], field: str) -> dict[str, int]:
    return dict(sorted(Counter(str(item.get(field, "")) for item in items).items()))


def build_audit(coverage: dict[str, Any], emission: dict[str, Any], log_paths: list[Path]) -> dict[str, Any]:
    types, members = rows(coverage.get("types")), rows(coverage.get("members"))
    original_types = [item for item in types if not str(item.get("sourcePath", "")).endswith(".g.cs")]
    original_members = [item for item in members if not str(item.get("sourcePath", "")).endswith(".g.cs")]
    compiler_original_types = [item for item in original_types if item.get("classification") == "compiler-infrastructure"]
    compiler_original_members = [item for item in original_members if item.get("classification") == "compiler-infrastructure"]
    alias_types = [item for item in compiler_original_types if "AddonCastBarEnemy" in item.get("id", "")]
    alias_members = [item for item in compiler_original_members if "AddonCastBarEnemy" in item.get("id", "")]
    this_assembly = [item for item in compiler_original_types + compiler_original_members if "ThisAssembly" in item.get("id", "")]
    helper_mappings = rows(coverage.get("generatedHelperMappings"))
    helper_without_evidence = [item for item in helper_mappings if not any(item.get(key) for key in ("evidence", "evidenceRefs", "tests"))]
    native_generated = [item for item in types + members if item.get("classification") == "native-generated"]
    native_rows = [item for item in types + members if item.get("classification") in {"native-source", "native-generated", "runtime-support"}]
    native_missing_artifact = [item for item in native_rows if not any(item.get(key) for key in ("artifactSha256", "rustArtifactSha256", "artifactHash"))]
    native_rejected = [item for item in original_types + original_members if item.get("status") == "rejected"]
    body_map_missing = [item for item in members if item.get("reason") == "helper-body-map-missing"]
    result: dict[str, Any] = {
        "schemaVersion": 1,
        "conclusion": "Partial Gate 3 candidate is auditable but not complete: native gaps and unverified scope/artifacts remain.",
        "coverage": {
            "schemaVersion": coverage.get("schemaVersion"),
            "types": len(types),
            "members": len(members),
            "sourceRequired": coverage.get("sourceRequired", {}),
            "generatedScaffolding": coverage.get("generatedScaffolding", {}),
            "emissionSummary": emission,
        },
        "classification": {
            "types": counts(types, "classification"),
            "members": counts(members, "classification"),
            "typeStatuses": counts(types, "status"),
            "memberStatuses": counts(members, "status"),
            "sourceRequiredClassification": {
                "types": counts(original_types, "classification"),
                "members": counts(original_members, "classification"),
            },
            "originalCompilerInfrastructure": {
                "types": len(compiler_original_types),
                "members": len(compiler_original_members),
                "deprecatedAliasCandidates": {"types": len(alias_types), "members": len(alias_members)},
                "buildArtifactCandidates": len(this_assembly),
                "decision": "requires canonical alias/equivalence review; source origin alone is not an exclusion",
            },
        },
        "compatibilityGaps": {
            "coverageMissingPinnedCommit": not bool(coverage.get("cloneCommit")),
            "coverageMissingExactIrSha256": not any(coverage.get(key) for key in ("irSha256", "irHash", "semanticIrSha256")),
            "coverageRowsMissingArtifactEvidence": sum(not any(item.get(key) for key in ("artifactSha256", "rustArtifactSha256", "artifactHash")) for item in types + members),
            "nativeRowsMissingArtifactEvidence": len(native_missing_artifact),
            "coverageRowsMissingExplicitScope": sum(not any(item.get(key) for key in ("scope", "deliveryScope")) for item in types + members),
            "sourceRequiredRejectedTypes": coverage.get("sourceRequired", {}).get("rejectedTypes"),
            "sourceRequiredRejectedMembers": coverage.get("sourceRequired", {}).get("rejectedMembers"),
            "nativeGeneratedRejectedRows": sum(item.get("status") == "rejected" for item in native_generated),
            "helperBodyMapMissing": len(body_map_missing),
            "sharedNativeRuntimeHelperRowsWithoutEvidence": len(helper_without_evidence),
            "compilerInfrastructureOriginalRowsRequiringReview": len(compiler_original_types) + len(compiler_original_members),
        },
        "buildEvidence": {},
    }
    for path in log_paths:
        text = path.read_text(encoding="utf-8", errors="replace")
        warning_count = len(re.findall(r"^warning:", text, re.MULTILINE))
        unused_allow = len(re.findall(r"warning: unused attribute `allow`", text))
        finished = re.findall(r"Finished `[^\n]+", text)
        result["buildEvidence"][path.name] = {
            "sha256": digest(path),
            "terminalStatus": "passed-with-warnings" if finished and "error:" not in text else "failed-or-unproven",
            "finishedLine": finished[-1] if finished else None,
            "warningLines": warning_count,
            "ignoredModuleAllowWarnings": unused_allow,
            "diagnosis": "#[allow] before include! is ignored; move lint policy into included module contents or a real module boundary",
        }
    return result


def main() -> int:
    parser = argparse.ArgumentParser(description="Audit a recovered Gate 3 emitter candidate")
    parser.add_argument("--coverage", required=True, type=Path)
    parser.add_argument("--emission-summary", required=True, type=Path)
    parser.add_argument("--log", action="append", dest="logs", type=Path, required=True)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    coverage = json.loads(args.coverage.read_text(encoding="utf-8"))
    emission = json.loads(args.emission_summary.read_text(encoding="utf-8"))
    result = build_audit(coverage, emission, args.logs)
    result["inputs"] = {
        "coverage": {"path": str(args.coverage), "sha256": digest(args.coverage)},
        "emissionSummary": {"path": str(args.emission_summary), "sha256": digest(args.emission_summary)},
    }
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
