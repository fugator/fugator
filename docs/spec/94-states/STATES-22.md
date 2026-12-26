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

> `(state-time)`, das nicht hinter `:when` einer Zeile steht, und `(state-time x)`, dessen `x` kein Name ist, den ein `let` an ein `states` bindet, sind `E-AUTOMAT-01`.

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

`(state-time)` ohne Namen gibt es nur hinter `:when`, nicht hinter `:after`, im Ziel, im `start` und außerhalb. Das gilt für das innerste `states`, in dem es steht, auch wenn dieses selbst hinter einem `:when` steht:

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

```fuga finding=E-AUTOMAT-01@4,E-AUTOMAT-01@5
(defenum Z (A) (B))
(states (A)
  ((A) (to (B) :when (is (states
         (if (> (state-time) (seconds 1.0)) (A) (B))
         (_ (to (A) :after (seconds (state-time))))) B))))
```

Im `states` von `x` selbst ist `(state-time x)` ein Verweis auf einen Namen, den es noch nicht gibt ([[LET-06]]):

```fuga finding=E-KAUSAL-01@2
(defenum Z (A) (B))
(let [z (states (A) ((A) (to (B) :when (> (state-time z) (seconds 1.0)))))] z)
```

Auch ein Name, den die Sprache oder die Bibliothek gibt, ist keiner, den ein `let` bindet, und zwei Angaben sind nie ein Name:

```fuga finding=E-AUTOMAT-01@1,E-AUTOMAT-01@2,E-AUTOMAT-01@3
(let [a (state-time now)
      b (state-time pi)
      c (state-time 1 tick-dt)]
  a)
```

```fuga finding=E-AUTOMAT-01@1 open=library
(state-time 1 x)
```

Ein Name, den niemand bindet, ist wie überall einer, den das Modell nicht kennt ([[LET-08]]):

```fuga clean open=library
(state-time x)
```

Ist das `states` falsch geschrieben, gilt es wie ein Loch ([[FIND-12]]), und nur das ist der Fehler:

```fuga finding=E-FORM-03@2
(defenum Z (A) (B))
(let [z (states (A) ((A) (to (B) :affter 0.05)))]
  (seconds (state-time z)))
```

## Modell

```python
def behind_when(node, states):
    """Does it stand behind :when of a line of the innermost states around it?"""
    return states is not None and any(lies_in(node.path, line.behind[':when'].path) for group in states_parts(states)[2]
                                      for line in group.lines if ':when' in line.behind)


def still_states(node, facts):
    """May this still become the states whose time is meant: a hole (FIND-17) or a form that counts as one (FIND-12), here
    or where a let binds this name?"""
    b = next((u.binding for u in facts.uses if u.path == node.path), None)
    said = [node, let_value(b, facts) if b is not None else None]
    return any(x is not None and (is_blank(x) or unchecked(x, facts)) for x in said)


@rule('STATES-22')
def time_of_no_state(facts):
    around = sorted(facts.notes.get('states', []), key=lambda s: -len(s.path))
    for node in facts.notes.get('forms', []):
        if node.items[0].text != 'state-time':
            continue
        unknown = any(u.path == node.items[-1].path and u.binding is None and not given(u.name) for u in facts.uses)
        if (not behind_when(node, next((s for s in around if lies_in(node.path, s.path)), None)) if len(node.items) == 1
                else len(node.items) > 2 or not unknown and named_states(node, facts) is None and not still_states(node.items[1], facts)):
            yield Finding('E-AUTOMAT-01', node.line, f'{text_of(node)}: hier gibt es keinen Zustand, dessen Zeit gemeint sein kann')
```
