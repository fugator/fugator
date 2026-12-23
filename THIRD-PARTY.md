# Third-party material

What this repository holds that others wrote. The skills are recorded in `.claude/skills/vendored.json`
with a sum per file, and `python model/spec.py check` fails when a copy differs from its record.

## Obsidian skills

- What: the skills `obsidian-markdown` and `obsidian-bases`, unchanged, under `.claude/skills/`
- Source: https://github.com/obsidianmd/obsidian-skills, folder `plugins/obsidian/skills`
- State: commit 9c9560a870fd490b0e1a847f2c8401a50e2d931d of 2026-11-26, plugin version 1.2.3; taken on 2026-12-04
- Licence: MIT

To take a newer state, copy the folders from the source again, run `python model/spec.py vendor`, and
change the commit here and in `vendored.json`.

```
MIT License

Copyright (c) 2026 Steph Ango (@kepano)

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## Data of Unicode

- What: which characters are digits, and which ones Unicode 14.0 does not know or cannot be seen, as
  the two tables of `engine/src/unicode/table.rs`; no file of Unicode itself lies here
- Source: the Unicode Character Database, https://www.unicode.org/Public/18.0.0/ucd/, its files
  `DerivedAge.txt`, `extracted/DerivedGeneralCategory.txt` and `extracted/DerivedNumericType.txt`,
  taken from the source of Perl 5.45.6, which carries them unchanged; `table.rs` names the sum of each
- State: version 18.0.0, taken on 2026-12-22, on Johannes' word of that day ("Ja, mit Lizenztext
  daneben")
- Licence: Unicode-3.0, on the list of `docs/decisions/ADR-0083.md`; its text is
  `engine/src/unicode/LICENSE`. A program built from `engine/` holds the data, so whoever passes it
  on passes on this text with it

To take a newer state, run `engine/src/unicode/generate.py` as it says at its top, and change the
state here.
