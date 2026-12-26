---
type: rule
id: TYPE-06
title: "Ein Loch passt an jede Stelle"
status: decided
decisions:
  - "[[ADR-0036]]"
implementation: "`typed` im Prüfer der Typen ([[54-types]]): Ein Loch hat den Typ, den seine Stelle erwartet, und ein Name, der an ein Loch gebunden ist, ebenso"
---
# TYPE-06 Ein Loch passt an jede Stelle

> Ein Loch passt an jede Stelle, auch über einen Namen, der an ein Loch gebunden ist: `(rgb _ 0 0)` und `(let [x _] (+ x 0.5))` sind gültig und haben keinen Wert.

Bestätigt als Z9 ([[ADR-0036]]). kern 2 Nr. 13 sagt vom Loch: "es ist keine Kernform und kein Fehler"; `ne-abschluss.md` 6.1a F3: "Nach außen hat die Baustelle den Typ, den ihre Umgebung erwartet". Beide Programme sind gültig und haben keinen Wert ([[HOLE-01]]):

```fuga clean value=_ unfinished=1
(rgb _ 0 0)
```

```fuga clean value=_ unfinished=1
(let [x _]
  (+ x 0.5))
```

Auch als Bedingung eines `if` passt ein Loch, obwohl dort ein `Bool` stehen muss ([[IF-04]]); das Programm ist gültig und hat keinen Wert:

```fuga clean value=_ unfinished=1
(if _ 1 2)
```

Ein Gebrauch an einem Loch nimmt den anderen nichts: Sie sagen weiter, welchen Typ ein Name hat ([[TYPE-02]]). Hier ist `q` ein `Vec2`, also ist die `2` neben `q.x` ein `Float`. Ob ein Wert auf der GPU im Loch stehen wird oder einer der CPU, bleibt offen, und beides ändert daran nichts ([[GPU-79]]):

```fuga clean value=gpu<2.0> unfinished=2
(let [z (fn [q] (max q.x 2))
      w (z _)]
  (for-each [e (append (pool Vec2 :capacity 1 :domain :gpu) [(vec2 1.0 2.0)])] (z e)))
```

```fuga clean value=gpu<2.0> unfinished=2
(let [z (fn [q] (max q.x 2))
      w (fn [q] (z _))]
  (for-each [e (append (pool Vec2 :capacity 1 :domain :gpu) [(vec2 1.0 2.0)])] (z e)))
```

Sonst wäre `(/ 1 2)` hier eine Rechnung mit `Int` und gäbe 0:

```fuga clean value=2x1[0.125;0.375] unfinished=2 size=2x1
(let [z (fn [q] (* q.x (/ 1 2)))
      w (z _)]
  (generate (rel 1.0) (fn [p] (z p.uv))))
```

Ist der Typ des Texels `Int`, bleibt die `2` einer:

```fuga clean value=2x1[2;2] unfinished=2 size=2x1
(let [z (fn [q] (max q.x 2))
      w (z _)]
  (generate (rel 1.0) (fn [p] (z p.px))))
```

Was `z` am Loch gibt, bleibt offen und kann auf der GPU liegen:

```fuga clean value=0.0 unfinished=2 size=2x1
(let [z (fn [q] (max q.x 2))
      w (z _)
      g (generate (rel 1.0) (fn [p] (z p.uv)))]
  (readback w 0.0))
```
