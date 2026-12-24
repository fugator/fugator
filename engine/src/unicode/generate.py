"""generate.py: writes table.rs from the files of the Unicode Character Database.

    python engine/src/unicode/generate.py UCD > engine/src/unicode/table.rs

UCD is a folder with the files of one version as Unicode gives them out, for 18.0.0 those of
https://www.unicode.org/Public/18.0.0/ucd/: DerivedAge.txt, extracted/DerivedGeneralCategory.txt,
extracted/DerivedNumericType.txt and auxiliary/GraphemeBreakProperty.txt. To take a newer version, run
this again and look at what changed.
"""
import hashlib
import pathlib
import re
import sys

FILES = ('DerivedAge.txt', 'extracted/DerivedGeneralCategory.txt', 'extracted/DerivedNumericType.txt',
         'auxiliary/GraphemeBreakProperty.txt')
MODEL = (14, 0)                 # the Unicode of Python 3.11, the oldest that runs the model (AGENTS.md, "Checks")
CODE_POINTS = range(0x110000)
WIDTH = 99                      # of a line, as cargo fmt breaks it

HEAD = '''\
//! Three tables of the Unicode Character Database, version {version}, made by `generate.py`; not edited.
//!
//! Each number says how many characters follow, from U+0000 on: first some that are not in the
//! table, then some that are, and so on in turn. What follows the last number is in the table where
//! their count is odd.
//!
//! Unicode data: Copyright © 1991-2026 Unicode, Inc., under the Unicode License v3 (`LICENSE`
//! beside this file). Made from these files, with the SHA-256 of each:
//!
{sources}
'''
DIGITS = '''
/// The characters whose Numeric_Type is Decimal or Digit, 0 to 9 among them.
'''
UNSURE = '''
/// The characters beyond ASCII that Unicode {model} does not know, or that are no more than a space,
/// a control, a format character or one for private use.
'''
EXTEND = '''
/// The characters whose Grapheme_Cluster_Break is Extend: they belong to what stands before them.
'''


def values(text):
    """What a file says of each code point that it names."""
    out = {}
    for line in text.splitlines():
        found = re.match(r'([0-9A-F]+)(?:\.\.([0-9A-F]+))?\s*;\s*([\w.]+)', line)
        if found:
            first, last, value = found.groups()
            out.update(dict.fromkeys(range(int(first, 16), int(last or first, 16) + 1), value))
    return out


def table(name, comment, members):
    """The constant with the lengths of the runs outside and inside the set, in turn."""
    runs, inside, began = [], False, 0
    for c in CODE_POINTS:
        if (c in members) != inside:
            runs.append(c - began)
            inside, began = not inside, c
    lines = ['   ']
    for run in runs:
        if len(lines[-1]) + len(f' {run},') > WIDTH:
            lines.append('   ')
        lines[-1] += f' {run},'
    return f'{comment}pub(super) const {name}: [u32; {len(runs)}] = [\n' + '\n'.join(lines) + '\n];\n'


def main(folder):
    data = [(pathlib.Path(folder) / name).read_bytes() for name in FILES]
    texts = [d.decode() for d in data]
    versions = {re.match(r'# \w+-([\d.]+)\.txt\n', text).group(1) for text in texts}
    if len(versions) != 1:
        sys.exit(f'files of several versions: {sorted(versions)}')
    age, category, numeric, cluster = map(values, texts)
    digits = {c for c, value in numeric.items() if value in ('Decimal', 'Digit')}
    known = {c for c, value in age.items() if tuple(map(int, value.split('.'))) <= MODEL}
    unsure = {c for c in CODE_POINTS if c > 0x7F and (c not in known or category.get(c, 'Cn')[0] in 'CZ')}
    extend = {c for c, value in cluster.items() if value == 'Extend'}
    sources = '\n'.join(f'//! - `{name}`\n//!   {hashlib.sha256(d).hexdigest()}' for name, d in zip(FILES, data))
    model = '.'.join(map(str, MODEL))
    return (HEAD.format(version=versions.pop(), sources=sources) + table('DIGITS', DIGITS, digits)
            + table('UNSURE', UNSURE.format(model=model), unsure) + table('EXTEND', EXTEND, extend))


if __name__ == '__main__':
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    sys.stdout.reconfigure(encoding='utf-8', newline='\n')
    sys.stdout.write(main(sys.argv[1]))
