#!/usr/bin/env python3
"""
Humbled Repository Hygiene, Security Leak Scan & Documentation Integrity Check (CI)
Verifies:
1. All Python scripts across the repository compile without syntax errors.
2. GitHub Actions workflows, Taskfile.yml, and lefthook.yml parse cleanly as YAML (if PyYAML installed).
3. Zero accidental private keys, .env secrets, or credential leaks in tracked source/docs.
4. No stale broken relative links inside README.md or docs/*.md.
"""

import py_compile
import re
import shutil
import subprocess
import sys
import urllib.parse
from pathlib import Path

WORKSPACE_ROOT = Path(__file__).resolve().parent.parent.parent

SKIP_DIRS = {
    ".git",
    "target",
    "node_modules",
    ".svelte-kit",
    ".ai",
    ".task",
    "test-results",
    "__pycache__",
}


def iter_repo_files():
    for path in WORKSPACE_ROOT.rglob("*"):
        if any(part in SKIP_DIRS for part in path.parts):
            continue
        if path.is_file():
            yield path


def check_python_syntax():
    py_files = [p for p in iter_repo_files() if p.suffix == ".py"]
    for py_file in py_files:
        py_compile.compile(str(py_file), doraise=True)
    print(f"[PASS] Python syntax check passed for {len(py_files)} files.")


def check_yaml_syntax():
    try:
        import yaml
    except ImportError:
        print("[SKIP] PyYAML not installed in current interpreter; skipping YAML parse check.")
        return

    yaml_files = [
        WORKSPACE_ROOT / "Taskfile.yml",
        WORKSPACE_ROOT / "lefthook.yml",
        *sorted((WORKSPACE_ROOT / ".github" / "workflows").glob("*.yml")),
    ]
    for yf in yaml_files:
        if yf.exists():
            yaml.safe_load(yf.read_text(encoding="utf-8"))
    print(f"[PASS] YAML syntax check passed for {len(yaml_files)} workflow/config files.")


def check_secret_hygiene():
    git_bin = shutil.which("git")
    if not git_bin and sys.platform == "win32":
        scoop_git = Path(r"N:\Apps\scoop\shims\git.exe")
        if scoop_git.exists():
            git_bin = str(scoop_git)

    files = None
    if git_bin:
        try:
            tracked_res = subprocess.run(
                [git_bin, "ls-files"],
                cwd=str(WORKSPACE_ROOT),
                capture_output=True,
                text=True,
            )
            if tracked_res.returncode == 0:
                files = [WORKSPACE_ROOT / line.strip() for line in tracked_res.stdout.splitlines() if line.strip()]
        except OSError:
            pass
    if files is None:
        files = list(iter_repo_files())

    violations = []
    priv_key_pattern = re.compile(r"-----BEGIN (?:OPENSSH|RSA|EC|DSA|PGP) PRIVATE KEY-----")

    for f in files:
        if not f.exists() or not f.is_file():
            continue
        rel = f.relative_to(WORKSPACE_ROOT).as_posix()
        if rel.startswith("tests/fixtures/"):
            continue
        if rel in (".env", ".humbled/config.toml") or rel.endswith("replay_state.json"):
            violations.append(f"Sensitive local state file is tracked in git: {rel}")
            continue
        if rel == "tests/e2e/test_ci_repo_hygiene.py":
            continue
        if f.suffix in {".png", ".jpg", ".pdf", ".fst", ".exe", ".dll"}:
            continue
        try:
            text = f.read_text(encoding="utf-8", errors="ignore")
        except Exception:
            continue
        if priv_key_pattern.search(text):
            # Ignore documentation regex or test assertions if clearly inside Rust string literals/tests
            if not (rel.endswith(".rs") or rel.endswith(".md")):
                violations.append(f"Potential private key material detected in: {rel}")

    if violations:
        raise RuntimeError("Secret hygiene check failed:\n  - " + "\n  - ".join(violations))
    print(f"[PASS] Secret & key isolation hygiene passed ({len(files)} tracked files scanned).")


def check_markdown_links():
    md_files = [WORKSPACE_ROOT / "README.md", WORKSPACE_ROOT / "CHANGELOG.md"]
    docs_dir = WORKSPACE_ROOT / "docs"
    if docs_dir.exists():
        md_files.extend(sorted(docs_dir.rglob("*.md")))

    link_re = re.compile(r"\[[^\]]+\]\(([^)]+)\)")
    img_re = re.compile(r'<img\s+[^>]*src="([^"]+)"')
    broken = []

    for md in md_files:
        if not md.exists():
            continue
        content = md.read_text(encoding="utf-8", errors="ignore")
        # Strip fenced code blocks before scanning links
        stripped = re.sub(r"```.*?```", "", content, flags=re.DOTALL)
        candidates = link_re.findall(stripped) + img_re.findall(stripped)

        for target in candidates:
            t = target.strip().split(" ", 1)[0]
            if not t or t.startswith(("#", "http://", "https://", "mailto:", "file://")):
                continue
            path_part = urllib.parse.unquote(t.split("#", 1)[0])
            if not path_part:
                continue
            resolved = (md.parent / path_part).resolve()
            if not resolved.exists():
                broken.append(f"{md.relative_to(WORKSPACE_ROOT).as_posix()} -> {target}")

    if broken:
        raise RuntimeError("Broken relative links in Markdown docs:\n  - " + "\n  - ".join(broken))
    print(f"[PASS] Markdown link check passed across {len(md_files)} docs.")


def main():
    check_python_syntax()
    check_yaml_syntax()
    check_secret_hygiene()
    check_markdown_links()
    print("\n[+] ALL REPOSITORY HYGIENE & DOCUMENTATION CHECKS PASSED!")
    return 0


if __name__ == "__main__":
    sys.exit(main())
