---
type: rule
id: STEP-46
title: "Kein Name für Events"
status: decided
decisions:
  - "[[ADR-0134]]"
diagnostic: E-ZUSTAND-01
---
# STEP-46 Kein Name für Events

> Ein Name, den ein Ablauf hält, trägt keine Events; sonst ist es `E-ZUSTAND-01`.

Aus dem Bau des Pakets ([[ADR-0134]], Nachtrag 2), zu S22. Events leben einen Tick ([[PORT-05]]), wie an einem `prev` auf sie:

```fuga finding=E-ZUSTAND-01@5
(defisland a :tick 60 :out [(schlag (Events Int))]
  (let [k (+ (prev k 0) 1)]
    (when (= k 3) (send k -> schlag))))
(sequence
  (let [e (port a schlag)]
    (wait 0.05) (send (count e) -> p)))
```

Trägt erst der Inhalt einer `Option` sie, sieht es der Prüfer noch nicht, wie überall sonst ([[61-ports]]), und das Modell hält im Lauf an:

```fuga clean open=signatures ticks=3
(defisland a :tick 60 :out [(schlag (Events Int))]
  (let [k (+ (prev k 0) 1)]
    (when (= k 1) (send k -> schlag))))
(sequence
  (let [e (wait-for (Some (port a schlag)))]
    (wait 0.0) (send (count e) -> p)))
```

Was man aus ihnen rechnet, hält der Name:

```fuga clean effects=-,-,1->p,-
(defisland a :tick 60 :out [(schlag (Events Int))]
  (let [k (+ (prev k 0) 1)]
    (when (= k 1) (send k -> schlag))))
(sequence
  (wait 0.0)
  (let [e (count (port a schlag))]
    (wait 0.0) (send e -> p)))
```

## Modell

```python
def held_names(steps):
    """Each name a sequence with these steps holds, of a let or of a pattern: (the place of its binding, the name, its expression, or None in a pattern)."""
    held = []
    for what, node in steps:
        if what == 'let':
            held += [(node.path, n.text, e) for n, e in zip(*let_parts(node)[:2]) if not is_blank(n)]
        elif what == 'match':
            held += [(branch_place(node, k), n.text, None) for k, (pattern, e) in enumerate(match_parts(node)[1]) for n in pattern_names(pattern)]
    return held


@rule('STEP-46')
def events_held(facts):
    heads = island_heads(facts.top) if facts.notes.get('sequences') else {}
    for s, steps in sequences(facts):
        for place, name, e in held_names(steps):
            if e is not None and not noted(e, 'waiting-steps', facts) and has_events(e, facts, heads) is True:
                yield Finding('E-ZUSTAND-01', e.line, f'{name} trüge Events in einen späteren Tick; Events leben einen Tick')
```
