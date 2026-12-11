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

Eine Zelle hat den Typ ihres Startwerts ([[PREV-07]]). Hier ist er ein `Int`, und `x` ist `Unit`; das ist unter jeder Antwort von [[NR-45]] ein Fehler. Den findet der Prüfer erst, wenn er Typen kennt. Bis dahin hält das Modell an, wo eine Zelle oder der Wert des Programms einmal `Unit` ist und einmal nicht ([[NUM-05]], Kasten `signatures` in [[20-expressions]]), statt 1, 1, 1 zu ergeben:

```fuga clean open=signatures
(let [x (nothing)
      y (prev x 0)]
  1)
```

Ebenso, wo der Wert des Programms erst 0 ist und dann `()`:

```fuga finding=W-ZUSTAND-03@1 open=signatures
(prev (nothing) 0)
```

## Modell

`(nothing)` hat den Wert `UNIT` und legt keine Wirkung ab. Wie die Köpfe der Umschreibungen ist `nothing` ein Name, den eine Bindung verdeckt ([[LET-08]], [[LET-11]]). Mit einem Argument ist es ein Aufruf, den das Modell nicht bestimmt (Kasten `signatures` in [[20-expressions]]).

```python
@scanner('nothing')
def scan_nothing(node, scope, owner, facts):
    if len(node.items) > 1:
        leave_open(facts, 'signatures', f'nothing mit Argument in Zeile {node.line}')
    for item in node.items[1:]:
        scan(item, scope, owner, facts)


@form('nothing')
def eval_nothing(node, env, run):
    return UNIT
```

```fuga clean value=(),()
(nothing)
```

```fuga clean open=signatures
(nothing 1)
```

Was im Argument steht, liest der Prüfer trotzdem, hier ein `prev` ohne Namen ([[PREV-05]]):

```fuga finding=W-ZUSTAND-03@1 open=signatures
(nothing (prev (+ 1 1) 0))
```
