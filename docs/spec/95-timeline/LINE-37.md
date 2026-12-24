---
type: rule
id: LINE-37
title: "Ein Wert liest keine Timeline"
status: decided
decisions:
  - "[[ADR-0145]]"
diagnostic: E-FREI-01
---
# LINE-37 Ein Wert liest keine Timeline

> Der Wert eines `Key` liest keine `Timeline`; sonst ist es `E-FREI-01`.

Aus dem Bau des Pakets ([[ADR-0145]], Nachtrag 2). `track` hängt nur an dem, was dasteht ([[LINE-09]]), und wäre an einem `Key` umgebungsfrei. Eine Spur, die sich selbst liest, hätte aber keinen Wert:

```fuga finding=E-FREI-01@1,E-FREI-01@4
(Timeline a (Track x (Key 0:00 (track a.x (seconds 0.0)))))
(defop y [] -> Float (track a.x (seconds 1.0)))
(Timeline b
  (Track x (Key 0:00 (y))))
1
```

Ein Wert, der keine liest, darf einen Operator rufen:

```fuga clean value=0.5
(defop halb [] -> Float 0.5)
(Timeline a (Track x (Key 0:00 (halb))))
(track a.x (seconds 0.0))
```

## Modell

```python
@rule('LINE-37')
def key_that_reads_a_track(facts):
    places = [n.path for n in facts.notes.get('timeline-reads', []) if n.items[0].text == 'track']
    for tree in facts.notes.get('timelines', []) if places else []:
        for key in [key for part in parts_of(tree, 'Track') for key in pieces_in(part.items[2:], 'Key')]:
            if found_in(key.args[1], places, facts):
                yield Finding('E-FREI-01', key.node.line, f'der Wert {text_of(key.args[1])} liest eine Timeline')
```
