#!/usr/bin/env python3
"""Keep every Rust guide example executable and local documentation links valid."""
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
        assert not any(marker in text for marker in ["```rust,ignore", "```rust,no_run"]), page
        examples += text.count("```rust")
    for target in re.findall(r"\[[^\]]*\]\(([^)]+)\)", text):
        if ":" in target or target.startswith("#"):
            continue
        path = target.split("#", 1)[0]
        assert (page.parent / path).exists(), f"Broken link in {page}: {target}"
        links += 1
    assert "laravel rust" not in text.lower(), page
print(f"Checked {len(pages)} guide pages, {examples} executable examples and {links} local links")
