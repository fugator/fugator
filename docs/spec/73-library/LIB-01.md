---
type: rule
id: LIB-01
title: "Die Module der Bibliothek"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-01 Die Module der Bibliothek

> Die Bibliothek hat die Module `core`, `input`, `show`, `stage`, `audio`, `time`, `text`, `sel`, `scene`, `media`, `view`, `net`, `files`, `ui`, `cluster` und `test`.

Satz N1 zu W1 ([[ADR-0088]]): die 16 Module, die der Korpus in `use` nennt. Ein `use` eines dieser Module ist kein Fehler und bringt ohne `:as` keinen Namen dazu ([[MOD-06]]); ein anderes Modul, das nicht im Programm steht, ist `E-MODUL-01` ([[MOD-46]]).

```fuga clean value=3
(use core input)
(+ 1 2)
```

```fuga finding=E-MODUL-01@1
(use farben)
(+ 1 2)
```

## Modell

```python
for name in ('core', 'input', 'show', 'stage', 'audio', 'time', 'text', 'sel', 'scene', 'media', 'view', 'net',
             'files', 'ui', 'cluster', 'test'):
    LIBRARY_MODULES.setdefault(name, set())
```
