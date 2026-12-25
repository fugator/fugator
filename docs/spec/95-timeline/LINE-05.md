---
type: rule
id: LINE-05
title: "Woraus eine Spur besteht"
status: decided
decisions:
  - "[[ADR-0145]]"
diagnostic: E-TIMELINE-01
---
# LINE-05 Woraus eine Spur besteht

> Ein `Track` besteht aus mindestens einem `(Key zeit wert)` oder aus mindestens einem `(Clip quelle zeit)`; sonst ist es `E-TIMELINE-01`.

Aus T3 des Pakets ([[ADR-0145]], P11).

```fuga finding=E-TIMELINE-01@3,E-TIMELINE-01@4,E-TIMELINE-01@5
(Video film :file "wal.mp4")
(Timeline stueck
  (Track leer)
  (Track beides (Key 0:00 0.0) (Clip film 0:10))
  (Track anderes (Key 0:00 0.0) 0.5))
1
```

Mit einem einzigen gilt er immer ([[LINE-11]]):

```fuga clean value=0.5
(Timeline stueck (Track wind (Key 1:00 0.5)))
(track stueck.wind (seconds 3.0))
```

Eine Spur ohne Einträge ist auch keine, doch wer sie liest, macht damit keinen zweiten Fehler:

```fuga finding=E-TIMELINE-01@1
(Timeline stueck (Track leer))
(track stueck.leer (seconds 0.0))
```

```pycon
>>> [f.text for f in said_of(gather(read('(Timeline stueck (Track leer) (Track beides (Key 0:00 0.0) (Clip film 0:10)))')), 'LINE-05')]
['die Spur leer besteht nicht aus Keys oder aus Clips', 'die Spur beides besteht nicht aus Keys oder aus Clips']
```

## Modell

```python
@rule('LINE-05')
def made_of_neither(facts):
    return said_of(facts, 'LINE-05')
```
