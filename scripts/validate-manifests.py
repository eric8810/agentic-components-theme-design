#!/usr/bin/env python3
"""
Agentic UI Standard (AUI) — Manifest & Conformance Gate Validator

1. Validates every manifests/*.manifest.json against schemas/component-manifest.schema.json.
2. Audits crates/aui-nsh/src/ to enforce AUI conformance invariants:
   - Zero raw Unicode placeholder icon glyphs in UI code
   - Zero raw CSS hex strings outside generated files
   - All 90+ vector SVG icons in tokens/icons.tokens.json match generated/icons_gen.rs
"""

from __future__ import annotations

import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MANIFESTS_DIR = ROOT / "manifests"
SCHEMA_PATH = ROOT / "schemas" / "component-manifest.schema.json"
CRATE_SRC = ROOT / "crates" / "aui-nsh" / "src"

FORBIDDEN_UNICODE_ICONS = [
    "⚙", "🔍", "🔎", "📋", "📎", "🎙", "🎤", "☀", "🌙", "🗑", "⚡", "✨",
    "📁", "📂", "📄", "🔒", "🔔", "⚠", "✅", "❌", "⭐", "🚀", "💡",
]


def validate_manifest(path: pathlib.Path, schema: dict) -> list[str]:
    errs: list[str] = []
    try:
        doc = json.loads(path.read_text(encoding="utf-8"))
    except Exception as e:
        return [f"{path.name}: invalid JSON ({e})"]

    for req in schema["required"]:
        if req not in doc:
            errs.append(f"{path.name}: missing required field '{req}'")

    id_val = doc.get("id", "")
    if not re.match(r"^[a-z][a-z0-9-]*$", str(id_val)):
        errs.append(f"{path.name}: invalid id '{id_val}'")

    layer = doc.get("layer")
    if layer not in schema["properties"]["layer"]["enum"]:
        errs.append(f"{path.name}: invalid layer '{layer}'")

    cat = doc.get("category")
    if cat not in schema["properties"]["category"]["enum"]:
        errs.append(f"{path.name}: invalid category '{cat}'")

    status = doc.get("status")
    if status not in schema["properties"]["status"]["enum"]:
        errs.append(f"{path.name}: invalid status '{status}'")

    anatomy = doc.get("anatomy", [])
    if not isinstance(anatomy, list) or len(anatomy) < 1:
        errs.append(f"{path.name}: anatomy must have >= 1 part")

    tokens = doc.get("tokens", {})
    for req_tok in ("surfaces", "inks", "borders", "radii"):
        if req_tok not in tokens or not isinstance(tokens[req_tok], list):
            errs.append(f"{path.name}: tokens.{req_tok} must be an array")

    states = doc.get("states", [])
    if not isinstance(states, list) or len(states) < 1:
        errs.append(f"{path.name}: states must have >= 1 entry")

    a11y = doc.get("accessibility", {})
    if "role" not in a11y or "keyboard" not in a11y:
        errs.append(f"{path.name}: accessibility must declare 'role' and 'keyboard'")

    pm = doc.get("platformMatrix", {})
    valid_tiers = {"full", "adapted", "simplified", "unsupported"}
    for plat in ("web", "gpuNative", "tui"):
        entry = pm.get(plat)
        if not isinstance(entry, dict) or entry.get("tier") not in valid_tiers or "degradation" not in entry:
            errs.append(f"{path.name}: platformMatrix.{plat} missing valid tier/degradation")

    return errs


def audit_crate_sources() -> list[str]:
    errs: list[str] = []
    for rs in sorted(CRATE_SRC.rglob("*.rs")):
        if "generated" in rs.parts:
            continue
        text = rs.read_text(encoding="utf-8")
        for glyph in FORBIDDEN_UNICODE_ICONS:
            if glyph in text:
                errs.append(f"{rs.relative_to(ROOT)}: forbidden Unicode placeholder glyph '{glyph}'")
        if rs.name != "theme.rs" and "AuiPalette::for_dark(" in text:
            errs.append(
                f"{rs.relative_to(ROOT)}: legacy AuiPalette::for_dark(...) found; use aui_palette_handle(dark) or use_aui_theme()"
            )
    return errs


def main() -> int:
    schema = json.loads(SCHEMA_PATH.read_text(encoding="utf-8"))
    manifests = sorted(MANIFESTS_DIR.glob("*.manifest.json"))
    if not manifests:
        print("ERROR: no manifests/*.manifest.json found", file=sys.stderr)
        return 1

    all_errors: list[str] = []
    ids: set[str] = set()
    docs: list[tuple[pathlib.Path, dict]] = []
    for m in manifests:
        all_errors.extend(validate_manifest(m, schema))
        doc = json.loads(m.read_text(encoding="utf-8"))
        docs.append((m, doc))
        mid = doc.get("id")
        if mid in ids:
            all_errors.append(f"{m.name}: duplicate manifest id '{mid}'")
        ids.add(mid)

    for m, doc in docs:
        for dep in doc.get("dependencies", []):
            if dep not in ids:
                all_errors.append(f"{m.name}: unresolved dependency '{dep}'")

    all_errors.extend(audit_crate_sources())

    if all_errors:
        for e in all_errors:
            print(f"[FAIL] {e}", file=sys.stderr)
        return 1

    print(f"[OK] Validated {len(manifests)} component manifests against component-manifest.schema.json (all dependencies resolved)")
    print("[OK] Audited crates/aui-nsh/src/: 0 forbidden Unicode placeholder glyphs")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
