---
type: rule
id: STEP-27
title: "Was dauert"
status: decided
decisions:
  - "[[ADR-0134]]"
---
# STEP-27 Was dauert

> Ein Ausdruck dauert, wenn er ein Ablauf vom Typ `Unit` ist, ein `let`, `do` oder `reset-when`, dessen Körper dauert, oder der Aufruf eines Operators, dessen Körper dauert.

S27 des Pakets ([[ADR-0134]], Karte 7). Was dauert, ist als Schritt keine Handlung: Der Ablauf wartet, bis es fertig ist ([[STEP-28]]).

```fuga clean effects=-,-,-,1->p,-
(sequence (sequence (wait 0.05)) (send 1 -> p))
```

```fuga clean effects=-,-,-,1->p,-
(defop pause [(t Float)] -> Unit
  (sequence (wait t)))
(sequence (pause 0.05) (send 1 -> p))
```

Ein Körper dauert, wenn sein letzter Ausdruck dauert; hier rechnet der Operator erst und wartet dann, und er steht in einem zweiten:

```fuga clean effects=-,-,-,-,1->p,-
(defop doppelt [(t Float)] -> Unit
  (let [d (* t 2.0)] (sequence (wait d))))
(defop huelle [(t Float)] -> Unit
  (do (nothing) (doppelt t)))
(sequence (huelle 0.0333) (send 1 -> p))
```

Ein `do` mit einem einzigen Ausdruck ist dieser Ausdruck:

```fuga clean effects=-,-,-,1->p,-
(defop kurz [] -> Unit
  (do (sequence (wait 0.05))))
(sequence (kurz) (send 1 -> p))
```

Steht der Ablauf nicht am Ende des Körpers, dauert der Aufruf nicht, und der Ablauf liefe nicht weiter ([[STEP-29]]):

```fuga finding=E-ABLAUF-01@3
(defop kurz [] -> Unit
  (do (sequence (wait 0.05)) (nothing)))
(sequence (kurz) (send 1 -> p))
```

Ein `let` und ein `do`, die selbst Schritte sind, geht der Ablauf nach [[STEP-05]] durch, wenn in ihnen einer warten kann; das `let` hier hält `x`:

```fuga clean effects=-,-,-,0->p,-
(defop pause [(t Float)] -> Unit
  (sequence (wait t)))
(let [n (+ (prev n -1) 1)]
  (sequence (let [x n] (pause 0.05) (send x -> p))))
```

Eine Kette aus `|>`, die in einem solchen Aufruf endet, dauert wie er:

```fuga clean effects=-,-,-,1->p,-
(defop pause [(t Float)] -> Unit
  (sequence (wait t)))
(sequence (|> 0.05 (pause)) (send 1 -> p))
```

## Modell

```python
def lasting(node, facts, seen=()):
    """The place of the sequence with which this expression ends, where it is one that lasts; None where it is none. In
    the body of an operator the place goes on after AT, as in the run."""
    if noted(node, 'sequences', facts):
        return node.path
    head = head_of(node) if noted(node, 'forms', facts) else None
    if head == 'let' and let_parts(node) or head in ('do', 'reset-when') and len(node.items) > 1:
        return lasting(written_out(node.items[-1], facts), facts, seen)
    callee = next((defop for call, defop in operator_calls(facts) if call is node), None)
    if callee is None or callee.path in seen:
        return None
    body = split_options(defop_parts(callee)[3])
    below = body and lasting(written_out(body[1][-1], facts), facts, seen + (callee.path,))
    return below and node.path + (AT,) + below
```
