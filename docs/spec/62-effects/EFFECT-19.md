---
type: rule
id: EFFECT-19
title: "send, output und emit haben den Typ Unit"
status: decided
decisions:
  - "[[ADR-0098]]"
implementation: "kein eigener Code: `eval_send` ([[62-effects]]) und `eval_emit` ([[EFFECT-02]]) geben `UNIT`, und `unit_kind_of_forms` ([[62-effects]]) zählt `send`, `emit` und `output` zu dem, was sicher den Typ `Unit` hat; `eval_output` ([[62-effects]]) gibt `UNIT`"
---
# EFFECT-19 `send`, `output` und `emit` haben den Typ `Unit`

> `send`, `output` und `emit` haben den Typ `Unit`.

Der Satz aus [[ADR-0098]]. Bis dahin nannte kein entschiedener Satz den Typ, aber entschiedener Text setzte ihn voraus, wie [[ADR-0041]] unter „Nicht genannt“ festhält, und der Satz stand hier als Auslegung: Nach der Karte zu F2 geht `(when neu (for-each [x xs] (send x -> p)))`, und das geht nach K4, N2 und kern 5.2 Nr. 1 nur, wenn `(send x -> p)` den Typ `Unit` hat ([[EFFECT-05]], [[EFFECT-18]]). K4 nennt den Körper von 01-julia eine Folge nach [[LET-05]], und dort steht ein `output` vor dem letzten Ausdruck. Nach der Karte zu F4 ist `(defop warne [(text String)] -> Unit (emit (Warn text)))` gültig. Den Ausschlag gibt der Typ und nicht, ob etwas eine Wirkung ist ([[LET-12]]).

Die andere Lesart war, dass eine Wirkung den Wert liefert, den sie sendet, wie eine Zuweisung in C. Dann wäre `(send a -> p)` vor dem letzten Ausdruck nach [[LET-12]] ein Fehler, und keines der Programme oben ginge.

Vor dem letzten Ausdruck stehen alle drei ohne Fehler. `p` ist ein Ausgang von `main` ([[PORT-32]]); am Ziel von `emit` hält das Modell an (Kasten `builtin-targets` in [[62-effects]]):

```fuga clean value=2,2 effects=2->p,2->p
(let [a 2]
  (send a -> p)
  a)
```

```fuga clean value=2 effects=2x1[1.0;1.0]->main size=2x1
(let [a 2]
  (output main (generate (rel 1.0) (fn [p] 1.0)))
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
