---
type: rule
id: LET-13
title: "let ohne Bindung"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "`let_parts` in [[LET-01]] und `eval_let` in [[LET-05]]: Eine leere Liste hat eine gerade Zahl von Einträgen und ergibt keine Bindung"
---
# LET-13 `let` ohne Bindung

> Ein `let` darf ohne Bindung stehen.

Aus P2 ([[ADR-0041]]), als Satz N7: `do` ist ein `let` ohne Bindung ([[LET-14]]). Die Schreibweise in [[LET-01]], `(let [name ausdruck …] körper)`, schweigt zur leeren Liste; dieser Satz lässt sie zu. Das Modell nahm sie schon an.

Ohne Bindung ist der Wert der des Körpers:

```fuga clean value=1,1,1
(let []
  1)
```

`let_parts` liest die leere Liste als keine Bindung:

```pycon
>>> names, exprs, body = let_parts(read('(let [] 1)')[0])
>>> len(names), len(exprs), [text_of(e) for e in body]
(0, 0, ['1'])
```

So stehen eine Wirkung und ein Wert an einer Stelle. Nach dem Satz sendet das Programm in jedem Tick 1 an `p`, und sein Wert ist 2. Ob `main` einen Port `p` hat, den niemand deklariert, ist offen; dort hält das Modell an (Kasten `main-ports` in [[62-effects]]):

```fuga clean open=main-ports
(let []
  (send 1 -> p)
  2)
```

Mit `(nothing)` statt des `send` ist das Programm bestimmt, und sein Wert ist 2:

```fuga clean value=2,2
(let []
  (nothing)
  2)
```
