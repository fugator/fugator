---
type: rule
id: LET-14
title: "do"
status: proposed
decisions:
  - "[[ADR-0041]]"
---
# LET-14 `do`

> `(do a …)` steht für `(let [] a …)`.

Aus P2 ([[ADR-0041]]), als Satz N6: eine Umschreibung wie die in kern 1.2, auf ein `let` ohne Bindung ([[LET-13]]). Ein Körper nimmt mehrere Ausdrücke, ein Zweig eines `if` nur einen; mit `do` stehen auch dort Wirkungen vor einem Wert. Was ein Schritt eines Ablaufs ist, etwa `(do (Go Licht :cue 2))` in 21-ablauf, entscheidet weiter NI.

`(do 1)` steht für `(let [] 1)`, und der Wert ist 1:

```fuga clean value=1,1
(do 1)
```

Im Zweig eines `if` sendet das Programm nach dem Satz in jedem Tick 1 an `p`, und sein Wert ist 1. Ob `main` einen Port `p` hat, den niemand deklariert, ist offen; dort hält das Modell an (Kasten `main-ports` in [[62-effects]]):

```fuga clean open=main-ports
(if true
  (do (send 1 -> p) 1)
  0)
```

Rechnet man den Tick ohne den Prüfer, sieht man die Wirkung des ersten Ausdrucks und den Wert des zweiten:

```pycon
>>> run_ticks(read('(if true\n  (do (send 1 -> p) 1)\n  0)'), 1)
[(1, [('p', 1, 2)])]
```

Mit `(nothing)` statt des `send` ist es bestimmt:

```fuga clean value=1,1
(if true
  (do (nothing) 1)
  0)
```

Für den Körper eines `do` gilt, was für jeden Körper gilt: `(do 1 2)` steht für `(let [] 1 2)`, und beide sind nach [[LET-12]] ein Fehler am ersten Ausdruck:

```fuga finding=E-TYP-08@1
(do 1 2)
```

```fuga finding=E-TYP-08@1
(let [] 1 2)
```

## Modell

`do` ist keine der siebzehn Kernformen ([[LET-10]]), und wie bei den Köpfen der Umschreibungen aus kern 1.2 ([[LET-11]]) verdeckt eine Bindung ihn ([[LET-08]]): Bindet ihn ein `let` oder ein Parameter, ist der Aufruf der Aufruf seines Werts. Sonst liest der Prüfer `(do a …)` als den Körper des `let`, für das es steht, und rechnet ihn wie dieses; ein `let` ohne Bindung bindet nichts und rechnet nur seinen Körper ([[LET-05]], [[LET-13]]). Einem `do` ohne Ausdruck fehlt ein Argument; wie überall, wo ein Argument fehlt, ist das Programm nicht bestimmt (Kasten `signatures` in [[20-expressions]]).

```python
@scanner('do')
def scan_do(node, scope, owner, facts):
    if len(node.items) < 2:
        leave_open(facts, 'signatures', f'do ohne Ausdruck in Zeile {node.line}')
    facts.note('bodies', list(node.items[1:]))
    for e in node.items[1:]:
        scan(e, scope, owner, facts)


@form('do')
def eval_do(node, env, run):
    return evaluate_body(node.items[1:], env, run)
```

```fuga clean open=signatures
(do)
```

```fuga clean value=1,1
(let [do (fn [x] x)]
  (do 1))
```
