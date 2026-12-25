"""generate_normal.py: writes normal/table.rs from the files of the Unicode Character Database.

    python engine/src/unicode/generate_normal.py UCD > engine/src/unicode/normal/table.rs

UCD is a folder with UnicodeData.txt and DerivedNormalizationProps.txt of one version as Unicode gives them out, for
18.0.0 those of https://www.unicode.org/Public/18.0.0/ucd/. To take a newer version, run this again and look at what
changed: what a character that both versions know is made of stays as it is (the Normalization Stability Policy).
"""
import hashlib
import pathlib
import re
import sys

FILES = ('UnicodeData.txt', 'DerivedNormalizationProps.txt')
WIDTH = 99                      # of a line, as cargo fmt breaks it

HEAD = '''\
//! What the normal forms of Unicode {version} need to know of the characters, made by `generate_normal.py`; not
//! edited. The syllables of Hangul are not in it: they are computed.
//!
//! Unicode data: Copyright © 1991-2026 Unicode, Inc., under the Unicode License v3 (`LICENSE` in the
//! folder above). Made from these files, with the SHA-256 of each:
//!
{sources}
'''
MARKS = '''
/// The characters whose Canonical_Combining_Class is not 0, as runs in their order: the first, how many
/// there are, and the class of them all.
'''
PAIRS = '''
/// The characters that are the same as two others and that the two are composed to, in their order, each
/// with the two.
'''
ONE_WAY = '''
/// Those that are the same as one other or two, and that nothing is composed to; where it is one, the
/// second is 0.
'''


def table(name, comment, rows):
    """The constant with these rows of numbers, the first of each a code point."""
    cells = [' (' + ', '.join(shown) + '),' for shown in rows]
    lines = ['   ']
    for cell in cells:
        if len(lines[-1]) + len(cell) > WIDTH:
            lines.append('   ')
        lines[-1] += cell
    of = 'u8' if name == 'MARKS' else 'u32'
    return (f'{comment}#[rustfmt::skip]\npub(super) const {name}: [(u32, u32, {of}); {len(cells)}] = [\n'
            + '\n'.join(lines) + '\n];\n')


def main(folder):
    data = [(pathlib.Path(folder) / name).read_bytes() for name in FILES]
    characters, properties = (d.decode() for d in data)
    version = re.match(r'# \w+-([\d.]+)\.txt\n', properties).group(1)
    excluded = set()
    for first, last in re.findall(r'^([0-9A-F]+)(?:\.\.([0-9A-F]+))?\s*; Full_Composition_Exclusion', properties, re.M):
        excluded.update(range(int(first, 16), int(last or first, 16) + 1))
    marks, pairs, one_way = [], [], []
    for line in characters.splitlines():
        code, _, _, mark, _, parts, *_ = line.split(';')
        code, mark = int(code, 16), int(mark)
        if mark:
            if marks and marks[-1][2] == mark and sum(marks[-1][:2]) == code:
                marks[-1][1] += 1
            else:
                marks.append([code, 1, mark])
        if parts and not parts.startswith('<'):
            first, second = ([int(part, 16) for part in parts.split()] + [0])[:2]
            (one_way if code in excluded else pairs).append((code, first, second))
    sources = '\n'.join(f'//! - `{name}`\n//!   {hashlib.sha256(d).hexdigest()}' for name, d in zip(FILES, data))
    return (HEAD.format(version=version, sources=sources)
            + table('MARKS', MARKS, [(f'0x{c:X}', str(n), str(mark)) for c, n, mark in marks])
            + table('PAIRS', PAIRS, [[f'0x{c:X}' for c in row] for row in pairs])
            + table('ONE_WAY', ONE_WAY, [[f'0x{c:X}' if c else '0' for c in row] for row in one_way]))


if __name__ == '__main__':
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    sys.stdout.reconfigure(encoding='utf-8', newline='\n')
    sys.stdout.write(main(sys.argv[1]))
