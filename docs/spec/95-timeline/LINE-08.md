---
type: rule
id: LINE-08
title: "Umgebungsfrei"
status: decided
decisions:
  - "[[ADR-0145]]"
diagnostic: E-FREI-01
---
# LINE-08 Umgebungsfrei

> Alle Werte der `Key` eines `Track` sind umgebungsfrei.

Aus T4 des Pakets ([[ADR-0145]], P11). Eine Spur ist, was auf dem Zettel steht; was live ist, rechnet das Programm aus dem, was sie gibt ([[PURE-58]]).

```fuga finding=E-FREI-01@4,E-FREI-01@5
(Control hell :default 0.5)
(defop zaehler [] -> Float (let [n (+ (prev n 0.0) 1.0)] n))
(Timeline stueck (Track a (Key 0:00 0.0)
    (Key 0:10 (control hell))
    (Key 0:20 (zaehler))))
1
```

Ein eigener Operator, der nichts liest, darf es sein:

```fuga clean value=0.5
(defop halb [(x Float)] -> Float (* 0.5 x))
(Timeline stueck (Track a (Key 0:00 (halb 1.0))))
(track stueck.a (seconds 0.0))
```

## Modell

```python
@rule('LINE-08')
def key_not_free(facts):
    places = environment_places(facts) if facts.notes.get('timelines') else []
    for tree in facts.notes.get('timelines', []):
        for key in [key for part in parts_of(tree, 'Track') for key in pieces_in(part.items[2:], 'Key')]:
            if found_in(key.args[1], places, facts):
                yield Finding('E-FREI-01', key.node.line, f'der Wert {text_of(key.args[1])} ist nicht umgebungsfrei')
```
