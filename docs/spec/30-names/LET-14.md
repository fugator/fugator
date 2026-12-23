---
type: rule
id: LET-14
title: "do"
status: decided
decisions:
  - "[[ADR-0041]]"
---
# LET-14 `do`

> `(do a …)` steht für `(let [] a …)`.

Aus P2 ([[ADR-0041]]), als Satz N6: eine Umschreibung wie die in kern 1.2, auf ein `let` ohne Bindung ([[LET-13]]). Ein Körper nimmt mehrere Ausdrücke, ein Zweig eines `if` nur einen; mit `do` stehen auch dort Wirkungen vor einem Wert. Wo ein `do` in einem Ablauf steht, sagt [[STEP-05]], was der Ablauf mit ihm tut.

`(do 1)` steht für `(let [] 1)`, und der Wert ist 1:

```fuga clean value=1,1
(do 1)
```

Im Zweig eines `if` sendet das Programm nach dem Satz in jedem Tick 1 an `p`, und sein Wert ist 1; `p` ist ein Ausgang von `main` ([[PORT-32]]):

```fuga clean value=1,1 effects=1->p,1->p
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

Ein `let` darf eine Funktion liefern ([[FN-29]]), ein `do` nicht; das sagt [[ADR-0063]] unter seinen Folgen. Mit `(let [] (fn [x] (* x 2)))` ergäbe das 6:

```fuga finding=E-FUNKTION-01@1
(let [g (do (fn [x] (* x 2)))]
  (g 3))
```

Für den Körper eines `do` gilt, was für jeden Körper gilt: `(do 1 2)` steht für `(let [] 1 2)`, und beide sind nach [[LET-12]] ein Fehler am ersten Ausdruck:

```fuga finding=E-TYP-08@1
(do 1 2)
```

```fuga finding=E-TYP-08@1
(let [] 1 2)
```

## Modell

`do` ist keine der siebzehn Kernformen ([[LET-10]]), und wie bei den Köpfen der Umschreibungen aus kern 1.2 ([[LET-11]]) verdeckt eine Bindung ihn ([[LET-08]]): Bindet ihn ein `let` oder ein Parameter, ist der Aufruf der Aufruf seines Werts. Sonst liest der Prüfer `(do a …)` als den Körper des `let`, für das es steht, und rechnet ihn wie dieses; ein `let` ohne Bindung bindet nichts und rechnet nur seinen Körper ([[LET-05]], [[LET-13]]). Einem `do` ohne Ausdruck fehlt ein Argument; wie überall, wo ein Argument fehlt, ist das `E-AUFRUF-01` ([[DEFOP-34]]).

```python
@scanner('do')
def scan_do(node, scope, owner, facts):
    for e in node.items[1:]:
        scan(e, scope, owner, facts)


@form('do')
def eval_do(node, env, run):
    return evaluate_body(node.items[1:], env, run)


OWN_NEEDS.append('do')
```

```fuga finding=E-AUFRUF-01@1
(do)
```

```fuga clean value=1,1
(let [do (fn [x] x)]
  (do 1))
```
