---
type: rule
id: LET-15
title: "`_` im `for-each`"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "noch keine: Das Modell kennt `for-each` nicht und hält dort an (Kasten `library` in [[20-expressions]])"
---
# LET-15 `_` im `for-each`

> Dasselbe gilt, was NR-30 nicht fragt, für `for-each`: `35-speichern` schreibt `(for-each [_ jetzt] …)`.

Der dritte Satz von P6 aus [[ADR-0036]]. „Dasselbe“ ist der erste Satz von P6 ([[LET-09]]): `_` bindet nichts. `korpus/35-speichern` schreibt `(for-each [_ jetzt] …)` und `(for-each [_ (port foto fired)] …)`: Der Körper läuft für jedes Event, ohne das Event selbst zu lesen.

Das Modell kennt `for-each` noch nicht und hält an, mit `_` wie mit einem Namen:

```fuga clean open=library
(for-each [_ [1 2]]
  1)
```

```fuga clean open=library
(for-each [x [1 2]]
  x)
```

Bringt ein späteres Kapitel `for-each` ins Modell, bindet es an `_` nichts, und `_` ist in seinem Körper ein Loch.
