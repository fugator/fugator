---
type: rule
id: LET-15
title: "`_` im `for-each`"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "kein eigener Code: `scan_for_each` ([[48-for-each]]) legt an `_` keine Bindung an und zählt `_` nicht als Namen ([[EACH-40]]), und `bound` ([[EACH-13]]) gibt `_` keinen Wert"
---
# LET-15 `_` im `for-each`

> Dasselbe gilt, was NR-30 nicht fragt, für `for-each`: `35-speichern` schreibt `(for-each [_ jetzt] …)`.

Der dritte Satz von P6 aus [[ADR-0036]]. „Dasselbe“ ist der erste Satz von P6 ([[LET-09]]): `_` bindet nichts. `korpus/35-speichern` schreibt `(for-each [_ jetzt] …)` und `(for-each [_ (port foto fired)] …)`: Der Körper läuft für jedes Event, ohne das Event selbst zu lesen.

Der Körper läuft für jedes Element, mit `_` wie mit einem Namen; nur liest er das Element nicht:

```fuga clean value=[1|1]
(for-each [_ [1 2]]
  1)
```

```fuga clean value=[1|2]
(for-each [x [1 2]]
  x)
```

Weil `_` nichts bindet, ist es im Körper ein Loch, wie im `let` ([[LET-09]]), und das Modell hält dort an (Kasten `holes` in [[20-expressions]]):

```fuga clean open=holes
(for-each [_ [1 2]]
  _)
```

Auch hinter `:index` steht `_` an der Stelle eines Namens und bindet nichts:

```fuga clean value=[5|6]
(for-each [x [5 6] :index _]
  x)
```
