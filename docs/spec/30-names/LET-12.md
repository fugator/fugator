---
type: rule
id: LET-12
title: "Vor dem letzten Ausdruck nur Unit"
status: proposed
decisions:
  - "[[ADR-0041]]"
diagnostic: E-TYP-08
---
# LET-12 Vor dem letzten Ausdruck nur `Unit`

> Hat ein Ausdruck vor dem letzten eines Körpers nicht den Typ `Unit`, ist das ein Fehler.

Aus F1, Antwort A ([[ADR-0041]]), als Satz N1. [[LET-05]] sagt von den Ausdrücken vor dem letzten, sie "sind Wirkungen und haben den Typ `Unit`"; dieser Satz macht den Typ zu einer Regel, die der Prüfer durchsetzt. Es kommt auf den Typ an und nicht darauf, ob ein Ausdruck eine Wirkung ist: Ein Aufruf, der eine Wirkung ist und kein `Unit` liefert, ist dort ein Fehler (das letzte Beispiel unten), und `(nothing)` hat den Typ `Unit` und darf dort stehen ([[EFFECT-03]]). Wer etwas rechnet und wegwirft, bekommt einen Fehler. Das gilt für jeden Körper, auch für die Ausdrücke von `main` ([[TICK-06]]). Der Prüfer meldet den Fehler mit `E-TYP-08`; den Code gab der Bau, wie [[ADR-0041]] unter „Offen“ sagt.

Das erste `a` ist ein `Int` vor dem letzten Ausdruck, ein Fehler in Zeile 2:

```fuga finding=E-TYP-08@2
(let [a 2]
  a
  a)
```

Ohne das erste `a` hat der Körper einen Ausdruck, und der Wert ist 2:

```fuga clean value=2,2,2
(let [a 2]
  a)
```

`(nothing)` hat den Typ `Unit` ([[EFFECT-03]]) und darf vor dem letzten Ausdruck stehen; der Wert ist 2:

```fuga clean value=2,2
(let [a 2]
  (nothing)
  a)
```

`(send a -> p)` hat den Typ `Unit` ([[EFFECT-19]]) und darf deshalb vor dem letzten Ausdruck stehen. Den Typ von `send` nennt kein Satz, aber entschiedener Text setzt ihn voraus: Nach der Karte zu F2 geht `(when neu (for-each [x xs] (send x -> p)))`, und das geht nur, wenn `(send x -> p)` den Typ `Unit` hat ([[EFFECT-05]]). Nach dem Satz sendet das Programm in jedem Tick 2 an `p`, und sein Wert ist 2. Ob `main` einen Port `p` hat, den niemand deklariert, ist offen, und dort hält das Modell an (Kasten `main-ports` in [[62-effects]]):

```fuga clean open=main-ports
(let [a 2]
  (send a -> p)
  a)
```

Ein Aufruf von `melde` ist eine Wirkung, weil `melde` ein `emit` enthält ([[EFFECT-01]]), liefert aber ein `Int`. Nach dem Satz ist er vor dem letzten Ausdruck ein Fehler in Zeile 5, obwohl er eine Wirkung ist. Den Fehler meldet der Prüfer; zugleich hält er an `Warn` an, das er nicht kennt, am `emit` und an `system` (Kästen `emit-hint` und `builtin-targets` in [[62-effects]]). Das Beispiel steht deshalb als Python-Sitzung mit der Regel unten:

```pycon
>>> facts = gather(read('(defop melde [(x Int)] -> Int\n  (emit (Warn "melde"))\n  x)\n(let [a 2]\n  (melde 1)\n  a)'))
>>> [(f.code, f.line) for f in unit_before_last(facts)]
[('E-TYP-08', 5)]
>>> [q.split(':')[0] for q in facts.undetermined]
['library', 'emit-hint', 'builtin-targets']
```

## Modell

Den Typ jedes Ausdrucks bestimmt der Prüfer in [[54-types]]; ein Körper erwartet dort vor seinem letzten Ausdruck den Typ `Unit` (`body_type`). Die Körper sind die Ausdrücke von `main` ([[TICK-06]]) und die der Formen mit einem Körper. Die Regel gibt die Befunde, die er dabei findet.

```python
def node_at(facts, path):
    """The node at this place of the program."""
    node = facts.top[path[0]]
    for k in path[1:]:
        node = node.items[k]
    return node


@rule('LET-12')
def unit_before_last(facts):
    return typed_findings(facts, 'E-TYP-08')
```

Ein `let` hat den Typ seines letzten Ausdrucks. Vor dem letzten Ausdruck eines Körpers ist dieses `let` deshalb ein Fehler in Zeile 2:

```fuga finding=E-TYP-08@2
(let [a 1]
  (let [b 2] b)
  a)
```

Auch in einem inneren `let` hat ein Name den Typ seines Ausdrucks: `b` ist ein `Int` vor dem letzten Ausdruck, ein Fehler in Zeile 3. Dass `a` an `(nothing)` gebunden ist, ändert daran nichts:

```fuga finding=E-TYP-08@3
(let [a (nothing)]
  (let [b 2]
    b
    a))
```

Der Aufruf eines Operators aus [[20-expressions]] hat einen anderen Typ als `Unit`, auch wenn ein Argument ein Name ist, den ein `let` bindet; ein Fehler in Zeile 2:

```fuga finding=E-TYP-08@2
(let [a 1]
  (+ a 1)
  a)
```

Endet es mit `(nothing)`, hat es den Typ `Unit` und darf dort stehen; der Wert ist 1:

```fuga clean value=1,1
(let [a 1]
  (let [] (nothing))
  a)
```

Steht ein Name in einem Kreis ohne `prev`, gibt der Prüfer ihm keinen Typ, und die Regel meldet dort nichts; den Kreis selbst meldet [[CYCLE-01]]:

```pycon
>>> list(unit_before_last(gather(read('(let [a b\n      b a]\n  a\n  1)'))))
[]
```

Ruft ein `fn` seinen Parameter vor dem letzten Ausdruck auf, legt das fest, dass der Parameter `Unit` gibt. Eine Funktion, die `2` gibt, passt dann nicht ([[TYPE-04]]):

```fuga finding=E-TYP-09@2
(let [f (fn [g] (g) 1)]
  (f (fn [] 2)))
```
