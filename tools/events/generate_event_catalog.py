#!/usr/bin/env python3
"""Generate the contract event catalog from Rust source.

Scans every .rs file in the workspace for `.events().publish(topics, data)`
calls and writes docs/event-catalog.md and docs/event-catalog.json.

Usage:
  python3 tools/events/generate_event_catalog.py          # regenerate
  python3 tools/events/generate_event_catalog.py --check  # fail if stale

The scanner is a lexical heuristic, not a Rust parser. Each publish call is
split into its topic tuple and data expression at the top-level comma.
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MD_OUT = ROOT / "docs" / "event-catalog.md"
JSON_OUT = ROOT / "docs" / "event-catalog.json"

PUBLISH_RE = re.compile(r"\.events\(\)\s*\.publish\(")
FN_RE = re.compile(r"\bfn\s+([A-Za-z_][A-Za-z0-9_]*)")
SKIP_PARTS = {"target", "test_snapshots", "tests", "examples"}


def is_test_file(path: Path) -> bool:
    name = path.name
    return name == "test.rs" or name.startswith("test_") or "tests" in path.parts or name.endswith("_test.rs")


def split_top_level(text: str) -> list[str]:
    """Split a call's argument text on commas that are not nested."""
    parts, depth, cur, in_str = [], 0, [], False
    i = 0
    while i < len(text):
        ch = text[i]
        if in_str:
            cur.append(ch)
            if ch == "\\" and i + 1 < len(text):
                cur.append(text[i + 1])
                i += 2
                continue
            if ch == '"':
                in_str = False
        elif ch == '"':
            in_str = True
            cur.append(ch)
        elif ch in "([{":
            depth += 1
            cur.append(ch)
        elif ch in ")]}":
            depth -= 1
            cur.append(ch)
        elif ch == "," and depth == 0:
            parts.append("".join(cur).strip())
            cur = []
        else:
            cur.append(ch)
        i += 1
    tail = "".join(cur).strip()
    if tail:
        parts.append(tail)
    return parts


def extract_call_args(src: str, open_idx: int) -> str:
    """Return the text between the parens starting at open_idx."""
    depth, i, in_str = 0, open_idx, False
    start = open_idx + 1
    while i < len(src):
        ch = src[i]
        if in_str:
            if ch == "\\":
                i += 2
                continue
            if ch == '"':
                in_str = False
        elif ch == '"':
            in_str = True
        elif ch == "(":
            depth += 1
        elif ch == ")":
            depth -= 1
            if depth == 0:
                return src[start:i]
        i += 1
    return src[start:]


def topic_name(topics_expr: str) -> str:
    """First tuple element, normalised to the event name when it is a literal."""
    inner = topics_expr.strip()
    if inner.startswith("(") and inner.endswith(")"):
        inner = inner[1:-1]
    first = split_top_level(inner)[0] if inner.strip() else ""
    m = re.search(r'Symbol::new\(\s*&\w+\s*,\s*"([^"]+)"\s*\)', first)
    if m:
        return m.group(1)
    m = re.search(r'symbol_short!\(\s*"([^"]+)"\s*\)', first)
    if m:
        return m.group(1)
    return first or "<unknown>"


def scan_file(path: Path, rel: str) -> list[dict]:
    src = path.read_text(encoding="utf-8", errors="replace")
    entries = []
    for m in PUBLISH_RE.finditer(src):
        open_idx = src.index("(", m.start() + len(".events().publish"))
        args = extract_call_args(src, open_idx)
        parts = split_top_level(args)
        if len(parts) < 2:
            continue
        before = src[: m.start()]
        fns = FN_RE.findall(before)
        entrypoint = fns[-1] if fns else "<unknown>"
        line = before.count("\n") + 1
        entries.append(
            {
                "contract": rel.split("/")[0],
                "file": rel,
                "line": line,
                "entrypoint": entrypoint,
                "event": topic_name(parts[0]),
                "topics": re.sub(r"\s+", " ", parts[0]).strip(),
                "data": re.sub(r"\s+", " ", " ".join(parts[1:])).strip(),
            }
        )
    return entries


def collect() -> list[dict]:
    entries = []
    for path in sorted(ROOT.rglob("*.rs")):
        rel_parts = path.relative_to(ROOT).parts
        if any(p in SKIP_PARTS or p.startswith(".") for p in rel_parts):
            continue
        if is_test_file(path):
            continue
        rel = "/".join(rel_parts)
        entries.extend(scan_file(path, rel))
    entries.sort(key=lambda e: (e["contract"], e["file"], e["line"]))
    return entries


def collisions(entries: list[dict]) -> list[dict]:
    """Same event name emitted with different topic or payload shapes."""
    by_name: dict[str, list[dict]] = {}
    for e in entries:
        by_name.setdefault(e["event"], []).append(e)
    out = []
    for name, items in sorted(by_name.items()):
        shapes = {(i["topics"], i["data"]) for i in items}
        if len(shapes) > 1:
            out.append({"event": name, "emitters": [f'{i["file"]}:{i["line"]}' for i in items]})
    return out


def render_md(entries: list[dict], coll: list[dict]) -> str:
    lines = [
        "# Event Catalog",
        "",
        "Generated by `tools/events/generate_event_catalog.py`. Do not edit by hand.",
        "Regenerate with `python3 tools/events/generate_event_catalog.py`.",
        "",
        f"Total publish sites: {len(entries)}",
        "",
        "## Topic collisions",
        "",
    ]
    if coll:
        lines.append("Same event name with different topics or payloads. Review before indexing.")
        lines.append("")
        for c in coll:
            lines.append(f"- `{c['event']}`: " + ", ".join(f"`{x}`" for x in c["emitters"]))
    else:
        lines.append("None.")
    lines += ["", "## Events", "", "| Contract | Event | Entrypoint | Location | Topics | Data |", "| --- | --- | --- | --- | --- | --- |"]
    for e in entries:
        loc = f'`{e["file"]}:{e["line"]}`'
        topics = e["topics"].replace("|", "\\|").replace("\n", " ")
        data = e["data"].replace("|", "\\|").replace("\n", " ")
        lines.append(f'| {e["contract"]} | `{e["event"]}` | `{e["entrypoint"]}` | {loc} | `{topics}` | `{data}` |')
    return "\n".join(lines) + "\n"


def build() -> tuple[str, str]:
    entries = collect()
    coll = collisions(entries)
    md = render_md(entries, coll)
    js = json.dumps({"events": entries, "collisions": coll}, indent=2) + "\n"
    return md, js


def main() -> int:
    md, js = build()
    if "--check" in sys.argv:
        stale = []
        if not MD_OUT.exists() or MD_OUT.read_text(encoding="utf-8") != md:
            stale.append(str(MD_OUT.relative_to(ROOT)))
        if not JSON_OUT.exists() or JSON_OUT.read_text(encoding="utf-8") != js:
            stale.append(str(JSON_OUT.relative_to(ROOT)))
        if stale:
            print("Event catalog is stale. Run: python3 tools/events/generate_event_catalog.py")
            for s in stale:
                print(f"  stale: {s}")
            return 1
        print("Event catalog is up to date.")
        return 0
    MD_OUT.parent.mkdir(parents=True, exist_ok=True)
    MD_OUT.write_text(md, encoding="utf-8", newline="\n")
    JSON_OUT.write_text(js, encoding="utf-8", newline="\n")
    print(f"Wrote {MD_OUT.relative_to(ROOT)} and {JSON_OUT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
