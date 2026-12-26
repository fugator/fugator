---
type: rule
id: STATES-23
title: "Ein Zustand ohne Weg"
status: decided
decisions:
  - "[[ADR-0145]]"
diagnostic: W-HINWEIS-29
---
# STATES-23 Ein Zustand ohne Weg

> Führt zu einem Fall des Enums weder `start` noch eine Zeile `(to …)`, gibt `check` den Hinweis `W-HINWEIS-29`; ein Ziel, das erst beim Rechnen feststeht, führt zu jedem Fall.

S18 des Pakets ([[ADR-0145]], P8). Der Hinweis steht am Fall:

```fuga finding=W-HINWEIS-29@4 value=1,2
(defenum Z
  (A)
  (B)
  (C))
(match (states (A) ((A) (to (B) :when true))) ((A) 1) ((B) 2) ((C) 3))
```

```fuga finding=W-HINWEIS-29@2 value=1,2
(defenum Z
  (C)
  (A)
  (B))
(match (states (A) ((A) (to (B) :when true))) ((A) 1) ((B) 2) ((C) 3))
```

Hier wählt erst das Event das Ziel, und dort erst die Bedingung:

```fuga clean value=1,1
(defenum Z (A) (B) (C))
(defenum T (Zeige Z))
(defisland pult :tick 60 :out [(op (Events T))] (send (Zeige (A)) -> op))
(match (states (A) :events (port pult op) (_ (to x :on (Zeige x)))) ((A) 1) ((B) 2) ((C) 3))
```

```fuga clean value=1,2
(defenum Z (A) (B) (C))
(match (states (A) (_ (to (if true (B) (C)) :when true))) ((A) 1) ((B) 2) ((C) 3))
```

`back-to` führt nur zu einem Zustand, der schon galt. Ein Payload zählt nicht, nur der Fall:

```fuga finding=W-HINWEIS-29@2 value=1,1
(defenum Akt (Intro) (Malen))
(defenum Z (Aus) (Show Akt) (Pause))
(match (states (Aus)
         ((Aus) (to (Show (Intro)) :after 1.0))
         ((Show _) (back-to (Pause) :when true)))
  ((Aus) 1) ((Show a) 2) ((Pause) 3))
```

Steht das Enum nicht im Programm, steht der Hinweis am `states`:

```fuga finding=W-HINWEIS-29@1 value=false,false
(defop nie [] -> (Option Int) (states (None) ((None) (to (None) :when false))))
(is (nie) Some)
```

## Modell

```python
@rule('STATES-23')
def states_without_a_way(facts):
    for node in facts.notes.get('states', []):
        t = typing(facts)
        start, events, groups = states_parts(node)
        cases = cases_of(seen(t.types[node.path], t), t) or {}
        aims = [start] + [line.aim for group in groups for line in group.lines if line.head == 'to']
        written_out = {aim.items[0].text for aim in aims if is_call(aim) and aim.items[0].text in cases}
        if all(is_call(aim) and aim.items[0].text in cases for aim in aims):
            for case in [case for case in cases if case not in written_out]:
                at = next((c for d in facts.top if head_of(d) == 'defenum' for c in d.items[2:] if is_call(c) and c.items[0].text == case), node)
                yield Finding('W-HINWEIS-29', at.line, f'zu ({case}) führt im states in Zeile {node.line} kein Weg')
```
