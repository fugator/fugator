---
type: rule
id: LIB-02
title: "Welches Modul welchen Namen hält"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-02 Welches Modul welchen Namen hält

> Von den Namen, die Teil 1 der Bibliothek gibt, liegen `seconds`, `cycle`, `ShowTime` und `Duration` in `time`, `StrokeId` in `input` und alle anderen in `core`.

Satz N2 zu W1 ([[ADR-0088]]). Mit dem Vorsatz eines Moduls der Bibliothek meint ein Name den Namen dieses Moduls ([[MOD-19]]); hält ein anderes Modul ihn, ist es `E-NAME-07` ([[MOD-23]]). Eingebaut und in keinem Modul sind `now`, `tick-dt` und `merge` (kern 1.3), `Some`, `None` und `Option` (kern 2 Nr. 4) und `is` als Kopf einer Umschreibung (W1); auch sie sind mit einem Vorsatz `E-NAME-07`. Von jedem anderen Namen sagt erst die Bibliothek, wo er liegt, und dort hält das Modell an (Kasten `library` in [[20-expressions]], W4); das gilt auch für die acht Operatoren aus [[20-expressions]], die Teil 1 nicht bringt, sondern erweitert. Ohne Vorsatz sieht jedes Modul jeden Namen der Bibliothek ([[MOD-05]], [[MOD-06]]).

```fuga clean value=2
(use core :as c)
(c/max 1 2)
```

```fuga finding=E-NAME-07@2
(use time :as t)
(t/max 1 2)
```

```fuga clean value=1.0
(use time :as t)
(t/seconds (t/seconds 1))
```

```fuga clean open=library
(use core :as c)
(c/smooth 1.0)
```

## Modell

```python
LIBRARY_MODULES['time'].update({'seconds', 'cycle', 'ShowTime', 'Duration'})
LIBRARY_MODULES['input'].add('StrokeId')
LIBRARY_MODULES['core'].update({
    'and', 'or', '>', '<=', '>=', 'min', 'max', 'clamp', 'abs', 'sqrt', 'floor', 'ceil', 'round', 'fract',
    'floor-int', 'ceil-int', 'round-int', 'int', 'float', 'mix', 'Vec2', 'Vec3', 'IVec2', 'IVec3', 'vec2', 'vec3',
    'ivec2', 'ivec3', 'dot', 'length', 'distance', 'normalize', 'rgb', 'Color', 'or-else', 'first', 'last',
    'remove-where', 'update-where', 'flatten', 'take', 'take-last', 'drop-last', 'find', 'find-last'})
IN_NO_MODULE.extend(['now', 'tick-dt', 'merge', 'Some', 'None', 'Option', 'is'])


def library_prefixed(facts):
    """A name whose meaning only the library knows: one with the prefix of a module of the library that no sentence
    places (W4), or one another module carries where a module of the library may bring it too (unseen in 70-modules)."""
    for code, place, word, m in (facts.modules.forced if facts.modules else ()):
        if code == LIBRARY:
            leave_open(facts, 'library', f'{word} in Zeile {node_at(facts, place).line}')


AFTER.append(library_prefixed)
```
