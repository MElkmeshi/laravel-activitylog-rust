#!/usr/bin/env python3
"""Check local links and require Rust examples to run directly as doctests."""
from pathlib import Path
import re

root = Path(__file__).resolve().parent.parent
library = (root / "src/lib.rs").read_text()
pages = sorted((root / "docs").rglob("*.md"))
links = 0
examples = 0
for page in [root / "README.md", root / "PARITY.md", *pages]:
    text = page.read_text()
    fences = re.findall(r"^```(.*)$", text, re.MULTILINE)
    assert len(fences) % 2 == 0, f"Unbalanced fences: {page}"
    if page in pages:
        assert text.startswith("---\n") and "\ntitle: " in text, page
    if "```rust" in text:
        relative = page.relative_to(root).as_posix()
        assert f'include_str!("../{relative}")' in library, f"Unwired doctests: {page}"
        assert all(fence in ("", "rust", "toml", "json", "sh") for fence in fences), page
        examples += text.count("```rust")
    for target in re.findall(r"\[[^\]]*\]\(([^)]+)\)", text):
        if ":" in target:
            continue
        path, _, fragment = target.partition("#")
        destination = (page.parent / path).resolve() if path else page
        assert destination.exists(), f"Broken link in {page}: {target}"
        if fragment:
            assert f'<a id="{fragment}"></a>' in destination.read_text(), (
                f"Missing fragment in {page}: {target}"
            )
        links += 1
assert not (root / "framework").exists(), "Bundled framework must not return"
assert 'publish = false' in (root / "Cargo.toml").read_text()
print(f"Checked {len(pages)} guide pages, {examples} executable examples and {links} local links")
