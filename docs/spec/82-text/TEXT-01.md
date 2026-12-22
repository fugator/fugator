---
type: rule
id: TEXT-01
title: "Die Namen liegen in `core`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# TEXT-01 Die Namen liegen in `core`

> Die Namen für Text und Daten, die die Bibliothek gibt, liegen in `core`.

Satz N1 zu P1 ([[ADR-0112]]), wie die Namen von Teil 1 außer der Zeit und `StrokeId` ([[LIB-02]]). Ohne Vorsatz sieht jedes Modul jeden Namen der Bibliothek ([[MOD-05]]); das Modul `text` bleibt dem Satz (`layout`, `Font`).

```fuga clean value="ANNA!"
(use core)
(format "{}!" (upper "Anna"))
```

```fuga clean value=["a"|"b"]
(use core :as c)
(c/split "a;b" ";")
```

```fuga finding=E-NAME-07@2
(use text :as t)
(t/upper "Anna")
```

## Modell

```python
DATA_NAMES = {
    'str', 'format', 'upper', 'trim', 'join', 'split', 'parse-int', 'parse-float', 'graphemes', 'drop-last-grapheme',
    'chars', 'starts-with?', 'lower', 'put', 'remove', 'from-entries',
    'pair', 'entries', 'keys', 'values', 'get', 'group-by', 'is-none', 'sort-by', 'sort', 'reverse', 'drop', 'at', 'at!', 'set-at',
    'contains?', 'distinct', 'points', 'length-of', 'Pair', 'Map'}
LIBRARY_MODULES['core'].update(DATA_NAMES)
LIBRARY_NAMES.extend(sorted(DATA_NAMES - set(LIBRARY_NAMES)))
```
