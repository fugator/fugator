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

Satz N2 zu W1 ([[ADR-0088]]). Mit dem Vorsatz eines Moduls der Bibliothek meint ein Name den Namen dieses Moduls ([[MOD-19]]); hält ein anderes Modul ihn, ist es `E-NAME-07` ([[MOD-23]]). Eingebaut und in keinem Modul sind `now`, `tick-dt` und `merge` (kern 1.3), `Some`, `None` und `Option` (kern 2 Nr. 4) und `is` als Kopf einer Umschreibung (W1); auch sie sind mit einem Vorsatz `E-NAME-07`. Die acht Operatoren aus [[20-expressions]] gibt Teil 1 mit ihrer Zahl von Argumenten ([[LIB-03]], [[LIB-07]], W3); sie liegen in `core`. Von jedem anderen Namen sagt erst die Bibliothek, wo er liegt, und dort hält das Modell an (Kasten `library` in [[20-expressions]], W4). Ohne Vorsatz sieht jedes Modul jeden Namen der Bibliothek ([[MOD-05]], [[MOD-06]]).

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

```fuga clean value=6
(use core :as c)
(c/+ 1 2 3)
```

```fuga clean open=library
(use core :as c)
(c/no-such-op 1.0)
```

Eingebaut und in keinem Modul: Mit einem Vorsatz ist `Some` `E-NAME-07`:

```fuga finding=E-NAME-07@2
(use core :as c)
(c/Some 1)
```

`StrokeId` liegt in `input`:

```fuga clean value=1
(use input :as i)
(defrecord S (id i/StrokeId))
1
```

## Modell

```python
LIBRARY_MODULES['time'].update({'seconds', 'cycle', 'ShowTime', 'Duration'})
LIBRARY_MODULES['input'].add('StrokeId')
LIBRARY_MODULES['core'].update({
    '+', '-', '*', '/', 'mod', '<', '=', 'not', 'and', 'or', '>', '<=', '>=', 'min', 'max', 'clamp', 'abs', 'sqrt', 'floor', 'ceil', 'round', 'fract',
    'floor-int', 'ceil-int', 'round-int', 'int', 'float', 'mix', 'Vec2', 'Vec3', 'IVec2', 'IVec3', 'vec2', 'vec3',
    'ivec2', 'ivec3', 'dot', 'length', 'distance', 'normalize', 'rgb', 'Color', 'or-else', 'first', 'last',
    'remove-where', 'update-where', 'flatten', 'take', 'take-last', 'drop-last', 'find', 'find-last'})
IN_NO_MODULE.extend(['now', 'tick-dt', 'merge', 'Some', 'None', 'Option', 'is'])
LIBRARY_NAMES.extend(sorted(set().union(*LIBRARY_MODULES.values()) - set(LIBRARY_NAMES)))    # what the library holds is given (MOD-05)


def library_prefixed(facts):
    """A name whose meaning only the library knows: one with the prefix of a module of the library that no sentence
    places (W4)."""
    for code, place, word, m in (facts.modules.forced if facts.modules else ()):
        if code == LIBRARY and looked_at(place, facts):
            leave_open(facts, 'library', f'{word} in Zeile {node_at(facts, place).line}')


AFTER.append(library_prefixed)
```
