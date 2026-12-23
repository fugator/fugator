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
def lasting(node, facts):
    """The place of the sequence with which this expression ends, where it is one that lasts; None where it is none."""
    place, last = ending(node, facts)
    return place if noted(last, 'sequences', facts) else None


def ending(node, facts, seen=()):
    """The expression with which this one ends, and its place: that of the body of a let, a do and a reset-when, and
    behind a call that of the operator. In the body of an operator the place goes on after AT, as in the run."""
    head = head_of(node) if noted(node, 'forms', facts) else None
    if not like_hole(node, facts) and (head == 'let' or head in ('do', 'reset-when') and len(node.items) > 1):
        return ending(written_out(node.items[-1], facts), facts, seen)
    callee = next((defop for call, defop in operator_calls(facts) if call is node), None)
    body = callee and callee.path not in seen and split_options(defop_parts(callee)[3])
    if not body:
        return node.path, node
    below, last = ending(written_out(body[1][-1], facts), facts, seen + (callee.path,))
    return node.path + (AT,) + below, last


def like_hole(node, facts):
    """Is this a hole, a form the checker does not know, one that is not written as it must be, or a call of a name that
    such a definition gives (FIND-03, FIND-12)?"""
    return is_blank(node) or node.path in facts.notes.get('apart', {}) or is_call(node) and node.items[0].text in facts.notes.get('like-holes', ())
```
