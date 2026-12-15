---
type: rule
id: EFFECT-03
title: "nothing"
status: proposed
decisions:
  - "[[ADR-0041]]"
---
# EFFECT-03 `(nothing)`

> `(nothing)` ist ein Ausdruck vom Typ `Unit`, der nichts tut.

Bestätigt als Z2 ([[ADR-0041]]), aus K4 ([[ADR-0003]]): "`if` hat zwei Zweige gleichen Typs. `(when c k)` ist `(if c k (nothing))`, hat den Typ `Unit` und steht nur, wo Wirkungen stehen dürfen." Damit das `if` den Typ `Unit` hat, muss `(nothing)` ihn haben.

Mit `an` falsch läuft der Zweig mit `(nothing)`, und das Programm sendet nichts. Ob `main` einen Port `p` hat, den niemand deklariert, ist offen, und dort hält das Modell an (Kasten `main-ports` in [[62-effects]]):

```fuga clean open=main-ports
(let [an false]
  (if an (send 1 -> p) (nothing)))
```

Rechnet man den Tick ohne den Prüfer, sieht man: Der Wert ist `()`, und eine Wirkung entsteht nicht.

```pycon
>>> run_ticks(read('(let [an false]\n  (if an (send 1 -> p) (nothing)))'), 2)
[((), []), ((), [])]
```

Weil `(nothing)` den Typ `Unit` hat, darf es vor dem letzten Ausdruck eines Körpers stehen ([[LET-12]]). Der Wert ist 1, und weil `(nothing)` nichts tut, hat kein Tick eine Wirkung:

```fuga clean value=1,1 effects=-,-
(let []
  (nothing)
  1)
```

Eine Zelle hat den Typ ihres Startwerts ([[PREV-07]]). Hier ist er ein `Int`, und `x` ist `Unit`: Was in die Zelle kommt, hat nicht ihren Typ, und das ist `E-TYP-05` ([[PREV-12]]):

```fuga finding=E-TYP-05@2
(let [x (nothing)
      y (prev x 0)]
  1)
```

Ebenso, wo der Wert des Programms erst 0 wäre und dann `()`:

```fuga finding=E-TYP-05@1,W-ZUSTAND-03@1
(prev (nothing) 0)
```

## Modell

`(nothing)` hat den Wert `UNIT` und legt keine Wirkung ab. Wie die Köpfe der Umschreibungen ist `nothing` ein Name, den eine Bindung verdeckt ([[LET-08]], [[LET-11]]). Mit einem Argument ist es `E-AUFRUF-01` ([[DEFOP-34]]).

```python
@scanner('nothing')
def scan_nothing(node, scope, owner, facts):
    for item in node.items[1:]:
        scan(item, scope, owner, facts)


@form('nothing')
def eval_nothing(node, env, run):
    return UNIT
```

```fuga clean value=(),()
(nothing)
```

```fuga finding=E-AUFRUF-01@1
(nothing 1)
```

Was im Argument steht, liest der Prüfer trotzdem, hier ein `prev` ohne Namen ([[PREV-05]]):

```fuga finding=E-AUFRUF-01@1,W-ZUSTAND-03@1
(nothing (prev (+ 1 1) 0))
```
