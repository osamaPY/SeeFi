#!/usr/bin/env python3
"""Zero-dependency repository integrity check for SeeFi / RoomWave.

Enforces:
1. $0-cost CI policy: no GitHub-hosted runners in .github/workflows/*.yml.
2. Zero broken local Markdown links across README.md and docs/**/*.md.
3. Balanced display-math ($$) delimiters and fenced code blocks in docs/**/*.md.
4. Privacy guard: no raw I/Q or packet capture files tracked in git.
"""

from __future__ import annotations

import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent

FORBIDDEN_HOSTED_RUNNERS = re.compile(
    r"^\s*runs-on\s*:\s*['\"]?(ubuntu|windows|macos)-(latest|\d[\w.-]*)['\"]?\s*$",
    re.IGNORECASE | re.MULTILINE,
)

FORBIDDEN_CAPTURE_EXTS = {
    ".iq",
    ".cfile",
    ".cf32",
    ".cs8",
    ".cu8",
    ".cs16",
    ".sc16",
    ".pcap",
    ".pcapng",
    ".cap",
    ".sigmf-data",
}

MD_LINK_RE = re.compile(r"\]\(([^)#\s]+)\)")
FENCE_RE = re.compile(r"^```", re.MULTILINE)


def check_private_runners(errors: list[str]) -> None:
    wf_dir = ROOT / ".github" / "workflows"
    if not wf_dir.is_dir():
        errors.append("Missing .github/workflows directory")
        return
    workflows = sorted(wf_dir.glob("*.yml")) + sorted(wf_dir.glob("*.yaml"))
    if not workflows:
        errors.append("No workflow YAML files found in .github/workflows")
        return
    for wf in workflows:
        text = wf.read_text(encoding="utf-8")
        if FORBIDDEN_HOSTED_RUNNERS.search(text):
            errors.append(
                f"{wf.relative_to(ROOT)}: uses a GitHub-hosted runner; private repo must use self-hosted pueo runners ($0 cost)."
            )
        if "self-hosted" not in text:
            errors.append(
                f"{wf.relative_to(ROOT)}: does not reference a self-hosted runner."
            )


def check_markdown_docs(errors: list[str]) -> None:
    md_files = [ROOT / "README.md"] + sorted((ROOT / "docs").rglob("*.md"))
    for md in md_files:
        if not md.is_file():
            errors.append(f"Expected Markdown file missing: {md.relative_to(ROOT)}")
            continue
        text = md.read_text(encoding="utf-8")
        rel = md.relative_to(ROOT)

        # Strip fenced code blocks before checking links and $$ balance
        fence_count = len(FENCE_RE.findall(text))
        if fence_count % 2 != 0:
            errors.append(f"{rel}: unbalanced fenced code blocks ({fence_count})")

        stripped = re.sub(r"(?ms)^```.*?^```", "", text)

        dd_count = stripped.count("$$")
        if dd_count % 2 != 0:
            errors.append(f"{rel}: unbalanced $$ math delimiters ({dd_count})")

        # Strip display math, inline math, and inline code spans before scanning links
        prose = re.sub(r"(?s)\$\$.*?\$\$", "", stripped)
        prose = re.sub(r"`[^`]*`", "", prose)
        prose = re.sub(r"(?<!\\)\$[^$\n]+\$", "", prose)

        for match in MD_LINK_RE.finditer(prose):
            target = match.group(1)
            if target.startswith(("http://", "https://", "mailto:", "#")):
                continue
            resolved = (md.parent / target).resolve()
            if not resolved.exists():
                errors.append(f"{rel}: broken local link -> {target}")


def check_no_raw_captures(errors: list[str]) -> None:
    proc = subprocess.run(
        ["git", "ls-files"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    )
    for line in proc.stdout.splitlines():
        path = pathlib.Path(line)
        if path.suffix.lower() in FORBIDDEN_CAPTURE_EXTS:
            errors.append(
                f"{line}: forbidden raw RF/packet capture file tracked in git."
            )


def main() -> int:
    errors: list[str] = []
    check_private_runners(errors)
    check_markdown_docs(errors)
    check_no_raw_captures(errors)

    if errors:
        print("Repository integrity checks FAILED:", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    print("Repository integrity checks PASSED (private runners, links, math/fences, privacy guard).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
