---
type: rule
id: STATES-22
title: "Wo es keine Zeit gibt"
status: decided
decisions:
  - "[[ADR-0145]]"
diagnostic: E-AUTOMAT-01
---
# STATES-22 Wo es keine Zeit gibt

> An jeder anderen Stelle ist `state-time` `E-AUTOMAT-01`.

Aus S17 des Pakets ([[ADR-0145]], P7). Kein Name eines `states`: ein Ausdruck, ein Port, ein Name, den ein `let` an etwas anderes bindet, ein Parameter und zwei Namen:

```fuga finding=E-AUTOMAT-01@4,E-AUTOMAT-01@5,E-AUTOMAT-01@6,E-AUTOMAT-01@7,E-AUTOMAT-01@8
(defenum Z (A) (B))
(defisland ablauf :tick 60 :out [(z Z :init (A))] (send (A) -> z))
(let [z (states (A) ((A) (to (B) :when true)))
      a (state-time (+ 1 2))
      b (state-time (port ablauf z))
      y z c (state-time y)
      f (fn [z] (state-time z))
      d (state-time z z)]
  (f z))
```

`(state-time)` ohne Namen gibt es nur hinter `:when`, nicht hinter `:after`, im Ziel, im `start` und außerhalb:

```fuga finding=E-AUTOMAT-01@2,E-AUTOMAT-01@5,E-AUTOMAT-01@6
(defenum Z (A Duration) (B))
(states (A (state-time))
  (_
    (to (B)
      :after (seconds (state-time)))
    (to (A (state-time)) :when true)))
```

```fuga finding=E-AUTOMAT-01@1
(state-time)
```

Im `states` von `x` selbst ist `(state-time x)` ein Verweis auf einen Namen, den es noch nicht gibt ([[LET-06]]):

```fuga finding=E-KAUSAL-01@2
(defenum Z (A) (B))
(let [z (states (A) ((A) (to (B) :when (> (state-time z) (seconds 1.0)))))] z)
```

Ein Name, den niemand bindet, ist wie überall einer, den das Modell nicht kennt ([[LET-08]]):

```fuga clean open=library
(state-time x)
```

## Modell

```python
@rule('STATES-22')
def time_of_no_state(facts):
    lines = [line.behind[':when'].path for s in facts.notes.get('states', []) for group in states_parts(s)[2]
             for line in group.lines if ':when' in line.behind]
    for node in facts.notes.get('forms', []):
        if node.items[0].text != 'state-time':
            continue
        unknown = any(u.path == node.items[-1].path and u.binding is None for u in facts.uses)
        if (not any(lies_in(node.path, place) for place in lines) if len(node.items) == 1
                else not unknown and (len(node.items) > 2 or named_states(node, facts) is None)):
            yield Finding('E-AUTOMAT-01', node.line, f'{text_of(node)}: hier gibt es keinen Zustand, dessen Zeit gemeint sein kann')
```
