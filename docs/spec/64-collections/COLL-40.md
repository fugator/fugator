---
type: rule
id: COLL-40
title: "iterate-until prüft zuerst"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# COLL-40 `iterate-until` prüft zuerst

> `iterate-until` prüft zuerst: Erfüllt schon der Startwert die Bedingung, ist er das Ergebnis.

Der zweite Satz von Z11 ([[ADR-0052]]), nach kern 5.3 Nr. 1: „`iterate-until` (erst prüfen, `:max` ist Pflicht)“. Das Argument nach dem Startwert ist der Schritt-Delegate, das danach die Bedingung:

```fuga clean value=7
(iterate-until 7 (fn [x i] (+ x 1)) (fn [x] (< 5 x)) :max 3)
```

Sonst rechnet es, bis die Bedingung erfüllt ist, und prüft vor jedem Schritt:

```fuga clean value=2
(iterate-until 0 (fn [x i] (+ x 1)) (fn [x] (< 1 x)) :max 5)
```

Was ein `:max`, das keine ganze Zahl ist, bedeutet, sagen die Typen, und das Modell hält an:

```fuga clean open=signatures
(iterate-until 0 (fn [x i] (+ x 1)) (fn [x] (< 3 x)) :max 2.5)
```

## Modell

Ohne `:max` hat das Programm einen Fehler ([[COLL-42]]) und läuft nicht.

```python
@form('iterate-until')
def eval_iterate_until(node, env, run):
    value, f, done = [evaluate(a, env, run) for a in call_parts(node)[0]]
    limit = evaluate(call_parts(node)[1][':max'], env, run)
    if not is_int(limit):
        not_modelled('signatures', f'iterate-until in Zeile {node.line} mit :max {show_value(limit)}')
    if limit < 0:
        open_question('NR-61', f':max {limit} in Zeile {node.line}')
    for i in range(limit):
        if truth(call(done, [value], run, node), f'die Bedingung von iterate-until in Zeile {node.line}'):
            return value
        value = call(f, [value, i], run, node)
    return value
```
