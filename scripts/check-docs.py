#!/usr/bin/env python3
"""Keep every Rust guide example executable and local documentation links valid."""
from pathlib import Path
import re

root = Path(__file__).resolve().parent.parent
library = (root / "src/lib.rs").read_text()
pages = sorted((root / "docs").rglob("*.md"))
assert 'include_str!("../tests/doc-examples.md")' in library, "Unwired doctests"
fixtures = {}
for source, code in re.findall(
    r"^## ([^\n]+)\n\n```rust\n(.*?)^```$",
    (root / "tests/doc-examples.md").read_text(),
    re.MULTILINE | re.DOTALL,
):
    assert source not in fixtures, f"Duplicate doctest: {source}"
    fixtures[source] = "".join(
        line for line in code.splitlines(keepends=True)
        if line.rstrip() != "#" and not line.startswith("# ")
    )
links = 0
fragments = 0
examples = 0
for page in [root / "README.md", root / "PARITY.md", *pages]:
    text = page.read_text()
    fences = re.findall(r"^```(.*)$", text, re.MULTILINE)
    assert len(fences) % 2 == 0, f"Unbalanced fences: {page}"
    if page in pages:
        assert text.startswith("---\n") and "\ntitle: " in text, page
    if "```rust" in text:
        relative = page.relative_to(root).as_posix()
        blocks = re.findall(r"^```rust\n(.*?)^```$", text, re.MULTILINE | re.DOTALL)
        assert len(blocks) == text.count("```rust"), f"Unsupported Rust fence: {page}"
        for index, code in enumerate(blocks, 1):
            source = f"{relative}:{index}"
            assert all(line.rstrip() != "#" and not line.startswith("# ")
                       for line in code.splitlines()), f"Visible test setup: {source}"
            assert source in fixtures, f"Missing doctest: {source}"
            assert code == fixtures.pop(source), f"Doctest differs from page: {source}"
            examples += 1
    for target in re.findall(r"\[[^\]]*\]\(([^)]+)\)", text):
        if ":" in target:
            continue
        path, _, fragment = target.partition("#")
        destination = (page.parent / path).resolve() if path else page
        assert destination.exists(), f"Broken link in {page}: {target}"
        if page in pages:
            assert destination.is_relative_to(root / "docs"), (
                f"Use a GitHub blob/main URL outside docs/: {page}: {target}"
            )
        if fragment and destination.is_relative_to(root / "docs"):
            # The website prefixes generated heading IDs; plain fragments need aliases.
            assert f'<a id="{fragment}"></a>' in destination.read_text(), (
                f"Missing website fragment in {page}: {target}"
            )
            fragments += 1
        links += 1
    assert "laravel rust" not in text.lower(), page
assert not fixtures, f"Doctests without source examples: {list(fixtures)}"
assert re.search(r"^title: v1$", (root / "docs/_index.md").read_text(), re.MULTILINE)
print(f"Checked {len(pages)} guide pages, {examples} executable examples, {links} local links and {fragments} website fragments")
