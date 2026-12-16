---
type: rule
id: EFFECT-19
title: "send, output und emit haben den Typ Unit"
status: interpretation
source: "Auslegung aus ADR-0041, „Nicht genannt“ Punkt 9: „Den Typ von `send`, `output` und `emit` nennt kein Satz. Die Regeln nehmen `Unit` an, wie entschiedener Text es voraussetzt“"
implementation: "kein eigener Code: `eval_send` ([[62-effects]]) und `eval_emit` ([[EFFECT-02]]) geben `UNIT`, und `unit_kind_of_forms` ([[62-effects]]) zählt `send`, `emit` und `output` zu dem, was sicher den Typ `Unit` hat; `output` rechnet das Modell nicht (Kasten `outputs`)"
---
# EFFECT-19 `send`, `output` und `emit` haben den Typ `Unit`

> `send`, `output` und `emit` haben den Typ `Unit`.

Kein entschiedener Satz nennt den Typ, aber entschiedener Text setzt ihn voraus, wie [[ADR-0041]] unter „Nicht genannt“ festhält: Nach der Karte zu F2 geht `(when neu (for-each [x xs] (send x -> p)))`, und das geht nach K4, N2 und kern 5.2 Nr. 1 nur, wenn `(send x -> p)` den Typ `Unit` hat ([[EFFECT-05]], [[EFFECT-18]]). K4 nennt den Körper von 01-julia eine Folge nach [[LET-05]], und dort steht ein `output` vor dem letzten Ausdruck. Nach der Karte zu F4 ist `(defop warne [(text String)] -> Unit (emit (Warn text)))` gültig. Den Ausschlag gibt der Typ und nicht, ob etwas eine Wirkung ist ([[LET-12]]).

Die Gegenposition wäre, dass eine Wirkung den Wert liefert, den sie sendet, wie eine Zuweisung in C. Dann wäre `(send a -> p)` vor dem letzten Ausdruck nach [[LET-12]] ein Fehler, und keines der Programme oben ginge.

Vor dem letzten Ausdruck stehen alle drei ohne Fehler. `p` ist ein Ausgang von `main` ([[PORT-32]]); an den Zielen von `output` und `emit` hält das Modell an (Kästen `outputs` und `builtin-targets` in [[62-effects]]):

```fuga clean value=2,2 effects=2->p,2->p
(let [a 2]
  (send a -> p)
  a)
```

```fuga clean open=outputs
(let [a 2]
  (output main a)
  a)
```

```fuga clean open=builtin-targets
(let [a 2]
  (emit a)
  a)
```

Rechnet man den Tick ohne den Prüfer, ist der Wert eines `send` und eines `emit` `UNIT`:

```pycon
>>> [value for value, effects in run_ticks(read('(send 1 -> p)'), 1)]
[()]
>>> isinstance(run_ticks(read('(emit 1)'), 1)[0][0], Unit)
True
```
