"""Compiles the Rust examples of the documentation.

Every ```rust block of docs/ (but the generated natives reference) goes into
a crate of target/doc-examples, one crate per page and one module per block,
and the crates are checked for wasm32-wasip1 as scripts are built. The tests
of the testing page also run, next to the handlers they test.

A block that is not meant to compile on its own is fenced as ```rust ignore.
A block made of statements, such as `let x = ...;`, is wrapped in an async
function that returns fivers::Result<()>, so `?` and `.await` work in it.

    python tools/check-doc-examples.py
"""

import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
DOCS = ROOT / 'docs'
OUT = ROOT / 'target' / 'doc-examples'

ITEM_STARTS = (
    '#[', '#!', 'fn ', 'async fn ', 'pub ', 'struct ', 'enum ', 'impl ', 'mod ', 'const ',
    'static ', 'thread_local!', 'use ', '//', 'type ', 'trait ',
)
BLOCK = re.compile(r'^```rust([^\n]*)\n(.*?)^```', re.S | re.M)

# The handlers that the testing page tests.
TESTING_PRELUDE = '''
#[fivers::event("my_script:hello")]
fn hello(_who: String) {}

#[fivers::export]
fn add(a: i64, b: i64) -> i64 {
    a + b
}
'''


def is_items(code):
    for line in code.splitlines():
        if not line.strip() or line[0] in ' \t}])':
            continue
        if not line.startswith(ITEM_STARTS):
            return False
    return True


def module(index, code):
    lines = code.splitlines()
    uses = []
    while lines and (lines[0].startswith('use ') or not lines[0].strip()):
        uses.append(lines.pop(0))
    body = '\n'.join(lines)
    if not is_items(body):
        body = (
            'async fn example() -> fivers::Result<()> {\n'
            + body
            + '\n    #[allow(unreachable_code)]\n    Ok(())\n}\n'
        )
    return (
        f'mod example_{index} {{\n'
        '#![allow(unused, dead_code, unused_must_use, unused_imports, clippy::all)]\n'
        'use fivers::prelude::*;\n'
        + '\n'.join(uses) + '\n'
        + body + '\n}\n'
    )


def main():
    pages = sorted(p for p in DOCS.rglob('*.md') if 'natives' not in p.parts)
    crates = []
    for page in pages:
        blocks = [
            code for info, code in BLOCK.findall(page.read_text(encoding='utf-8'))
            if 'ignore' not in info.split()
        ]
        if not blocks:
            continue
        name = 'doc-' + '-'.join(page.relative_to(DOCS).with_suffix('').parts)
        crate = OUT / name
        (crate / 'src').mkdir(parents=True, exist_ok=True)
        source = ''.join(module(i, code) for i, code in enumerate(blocks))
        if page.name == 'testing.md':
            source = TESTING_PRELUDE + source
        (crate / 'src' / 'lib.rs').write_text(source, encoding='utf-8')
        (crate / 'Cargo.toml').write_text(
            f'[package]\nname = "{name}"\nversion = "0.0.0"\nedition = "2021"\npublish = false\n\n'
            '[lib]\ncrate-type = ["cdylib", "rlib"]\n\n'
            '[dependencies]\n'
            f'fivers = {{ path = "{(ROOT / "sdk" / "fivers").as_posix()}", features = ["client"] }}\n'
            'serde = { version = "1", features = ["derive"] }\n'
            'serde_json = "1"\n',
            encoding='utf-8',
        )
        crates.append((name, page, len(blocks)))

    members = ', '.join(f'"{name}"' for name, _, _ in crates)
    (OUT / 'Cargo.toml').write_text(
        f'[workspace]\nresolver = "2"\nmembers = [{members}]\n', encoding='utf-8'
    )
    lock = ROOT / 'Cargo.lock'
    if lock.exists():
        (OUT / 'Cargo.lock').write_text(lock.read_text(encoding='utf-8'), encoding='utf-8')

    for name, page, count in crates:
        print(f'{page.relative_to(ROOT).as_posix()}: {count} examples')
    manifest = str(OUT / 'Cargo.toml')
    check = subprocess.run(
        ['cargo', 'check', '-q', '--manifest-path', manifest, '--workspace', '--target', 'wasm32-wasip1']
    )
    if check.returncode != 0:
        return check.returncode
    test = subprocess.run(['cargo', 'test', '-q', '--manifest-path', manifest, '-p', 'doc-scripting-testing'])
    if test.returncode != 0:
        return test.returncode
    print('all documentation examples compile')
    return 0


if __name__ == '__main__':
    sys.exit(main())
