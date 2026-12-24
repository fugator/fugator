---
type: rule
id: DEVICE-44
title: "ok?"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-44 ok?

> `(ok? g)` ist wahr, solange der Host das Gerät `g` offen hat.

Satz N44 zu P19 ([[ADR-0124]]). Bei einer Kamera merkt der Rechner, dass das Kabel ab ist. Bei OSC merkt er nur, ob der Port offen ist, nicht, ob jemand sendet; dafür gibt es `:timeout` ([[DEVICE-45]]). Auch ein Gerät, das nur nimmt, ist offen oder nicht.

```fuga clean value=true,true,true,true,false,false
(Gpio knopf :pin 17)
(ok? knopf)
;; @ 6 knopf :gone
```
```fuga clean value=true,false,true
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(ok? licht)
;; @ 1 licht :gone
;; @ 3 licht :back
```

Neben `ready?` ([[DEVICE-46]]):

```fuga clean value=[true|false],[true|false],[true|true],[true|true],[false|true],[false|true]
(Gpio knopf :pin 17)
[(ok? knopf) (ready? knopf)]
;; @ 2 knopf pressed
;; @ 6 knopf :gone
```

## Modell

```python
@form('ok?')
def eval_ok(node, env, run):
    turn, g = run.island, node.items[1].text
    last, timeout = last_arrived(turn, g, THERE), option(read_parts(turn.islands.heads.devices[g], 1)[1], ':timeout')
    there = turn.islands.present[g] if last is None else last.value
    heard = since_heard(turn, g)
    return there and (timeout is None or heard is not None and heard <= duration_of_float(float(number_of(timeout))).units)
```
