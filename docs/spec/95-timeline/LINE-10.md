---
type: rule
id: LINE-10
title: "Ohne Stelle"
status: decided
decisions:
  - "[[ADR-0145]]"
diagnostic: E-FORM-03
---
# LINE-10 Ohne Stelle

> Fehlt `k` an `(track t.s k)`, an `(texture t.s k)` oder an `(audio t.s k)`, ist es `E-FORM-03`.

Aus T5 des Pakets ([[ADR-0145]], P15). Ein Film ohne Zeit läuft mit der Show ([[FILE-02]]). Eine Spur ohne Stelle liefe ebenso an Notfall, Kreisen und Sprüngen vorbei, und das fiele erst auf der Bühne auf. Im einfachsten Fall schreibt man `(track stueck.wind (playhead stueck))`.

```fuga finding=E-FORM-03@4,E-FORM-03@5,E-FORM-03@6 size=1x1
(Video film :file "wal.mp4")
(Timeline stueck
  (Track wind (Key 0:00 0.0)) (Track bild (Clip film 0:00)))
(let [w (track stueck.wind)
      t (texture stueck.bild)
      a (audio stueck.bild)]
  w)
```

```fuga clean value=0.5
(Timeline stueck (Track wind (Key 0:00 0.5)))
(track stueck.wind (playhead stueck))
```

Die Meldung sagt, wie es heißen muss:

```pycon
>>> [f.text for f in without_a_place(gather(read('(Timeline stueck (Track a (Key 0:00 0.0)))\n(track stueck.a)')))]
['(track stueck.a) nennt keine Stelle; (track stueck.a k)']
```

## Modell

```python
@rule('LINE-10')
def without_a_place(facts):
    for node in facts.notes.get('timeline-reads', []):
        if node.items[0].text in READS_TRACK and len(node.items) == 2 and named_part(node, facts):
            yield Finding('E-FORM-03', node.line, f'{text_of(node)} nennt keine Stelle; ({node.items[0].text} {text_of(node.items[1])} k)')
```
