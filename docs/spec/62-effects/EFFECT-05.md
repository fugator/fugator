---
type: rule
id: EFFECT-05
title: "for-each über Wirkungen"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "noch keine: Das Modell kennt weder `for-each` noch den Typ `Unit` (Kasten `library` in [[20-expressions]])"
---
# EFFECT-05 `for-each` über Wirkungen

> Hat der Körper eines `for-each` den Typ `Unit`, hat der `for-each` den Typ `Unit`.

Aus F2, Antwort A ([[ADR-0041]]), als Satz N2. kern 5.2 sagt: "Das Ergebnis ist der Wert des Körpers pro Element (E2)." (Nr. 1), über einen Pool "Ergebnis mit gleicher Belegung" (Nr. 4) und "Über eine `Seq` entsteht wieder eine `Seq`" (Nr. 5). Für einen Körper vom Typ `Unit` gilt stattdessen dieser Satz: Ein `for-each` über Wirkungen ist selbst eine Wirkung. So darf er vor dem letzten Ausdruck eines Körpers stehen ([[LET-12]]) und im Körper eines `when`, das nach K4 nur `Unit` nimmt.

Nach dem Satz sendet das Programm in jedem Tick 1, 2 und 3 an `p` ([[EFFECT-16]]). Das Modell hält heute an `for-each` an:

```fuga clean open=library
(for-each [x [1 2 3]]
  (send x -> p))
```

Im Körper eines `when` ist der `for-each` gültig, wie die Karte zu F2 sagt. Das Modell hält heute an der Liste in der Bindung und an `when` an:

```fuga clean open=library
(let [neu true
      xs [1 2]]
  (when neu
    (for-each [x xs] (send x -> p))))
```

Aus 35-speichern, gekürzt: ein `for-each` über Wirkungen vor dem letzten Ausdruck. Nach dem Satz bleibt das Programm, wie es ist. Das Modell hält heute an `port`, `for-each` und `output` an:

```fuga clean open=library
(let [pic (port painting canvas)]
  (for-each [_ (port foto fired)]
    (send (WriteImage "out/bild.png" pic) -> files))
  (output main pic))
```
