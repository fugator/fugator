---
type: rule
id: MODEL-16
title: "Woran ein Gelenk hängt"
status: decided
decisions:
  - "[[ADR-0200]]"
implementation: "`joints_of` in [[MODEL-13]]"
---
# MODEL-16 Woran ein Gelenk hängt

> `parent` ist der Platz des Gelenks in `joints`, an dem dieses hängt, oder −1.

Satz N16 ([[ADR-0200]]).

```pycon
>>> [parent for name, parent in joints_of([Knot('figur', (Knot('arm', (Knot('hand'),)), Knot('bein', (Knot('fuß'),)))), Knot('licht')])]
[-1, 0, 1, 0, 3, -1]
```

Im Programm gibt `at` an −1 `(None)`, und so findet eine Kette ihren Anfang ohne Sonderfall:

```fuga clean value=true
(let [e (at [1 2] -1)] (match e ((Some x) false) ((None) true)))
```
