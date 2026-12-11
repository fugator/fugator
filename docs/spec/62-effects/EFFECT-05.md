---
type: rule
id: EFFECT-05
title: "for-each über Wirkungen"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "noch keine: Das Modell kennt keinen Typ `Unit` und hält an einem Körper mit mehr als einem Ausdruck an (Kasten `effects` in [[30-names]]); Wirkungen wie `send` kennt es nicht (Kasten `library` in [[20-expressions]])"
---
# EFFECT-05 `for-each` über Wirkungen

> Hat der Körper eines `for-each` den Typ `Unit`, hat der `for-each` den Typ `Unit`.

Aus F2, Antwort A ([[ADR-0041]]), als Satz N2. kern 5.2 sagt: "Das Ergebnis ist der Wert des Körpers pro Element (E2)." (Nr. 1), über einen Pool "Ergebnis mit gleicher Belegung" (Nr. 4) und "Über eine `Seq` entsteht wieder eine `Seq`" (Nr. 5). Für einen Körper vom Typ `Unit` gilt stattdessen dieser Satz: Der `for-each` hat dann selbst den Typ `Unit`. So darf er vor dem letzten Ausdruck eines Körpers stehen ([[LET-12]]) und im Körper eines `when`, das nach K4 nur `Unit` nimmt. Für jeden anderen Körper bleibt es bei kern 5.2.

Nach dem Satz sendet das Programm in jedem Tick 1, 2 und 3 an `p` ([[EFFECT-16]]). Das Modell hält heute an `send` an:

```fuga clean open=library
(for-each [x [1 2 3]]
  (send x -> p))
```

Im Körper eines `when` ist der `for-each` gültig, wie die Karte zu F2 sagt. Das Modell hält heute an `when` an:

```fuga clean open=library
(let [neu true
      xs [1 2]]
  (when neu
    (for-each [x xs] (send x -> p))))
```

Aus 35-speichern, gekürzt: ein `for-each` über Wirkungen vor dem letzten Ausdruck. Sein Körper, ein `send`, hat den Typ `Unit` ([[LET-12]]); nach dem Satz hat der `for-each` ihn auch, und das Programm bleibt, wie es ist. Das Modell hält heute an `port`, `send` und `output` an:

```fuga clean open=library
(let [pic (port painting canvas)]
  (for-each [_ (port foto fired)]
    (send (WriteImage "out/bild.png" pic) -> files))
  (output main pic))
```

Hat der Körper nicht den Typ `Unit`, gilt kern 5.2 Nr. 1: Das Ergebnis ist der Wert des Körpers pro Element, hier 2, 4 und 6, und der `for-each` hat nicht den Typ `Unit`. Vor dem letzten Ausdruck ist er deshalb ein Fehler in Zeile 2 ([[LET-12]]). Das Modell kennt keinen Typ `Unit` und hält am Körper mit zwei Ausdrücken an (Kasten `effects` in [[30-names]]):

```fuga clean open=effects
(let [xs [1 2 3]]
  (for-each [x xs] (* x 2))
  xs)
```
