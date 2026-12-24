---
type: rule
id: FAIL-36
title: "Das `!` in der Bibliothek"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "die Namen der Bibliothek in `LIBRARY_NAMES` ([[73-library]])"
---
# FAIL-36 Das `!` in der Bibliothek

> In der Bibliothek endet ein Name genau dann auf `!`, wenn sein Operator an seinen Argumenten scheitern kann; `raise` hat keines, und Größen, die erst zur Laufzeit feststehen, und Grenzen zählen dabei nicht.

Satz S2c zu P2 ([[ADR-0125]]). `at` gibt an einem Platz, den es nicht gibt, `(None)` und trägt keines; `at!` scheitert und trägt es:

```fuga clean value=[0|1]
[(or-else (at [1 2] 5) 0) (at! [1 2] 0)]
```

`+` kann an zwei Rastern verschiedener Größe scheitern ([[RASTER-24]]) und behält seinen Namen. Von den Namen der Bibliothek, die das Modell kennt, tragen diese vier ein `!`:

```pycon
>>> sorted({name for name in LIBRARY_NAMES if name.endswith('!')})
['at!', 'first!', 'get!', 'last!']
```
