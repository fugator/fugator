---
type: rule
id: FILE-15
title: "Wie lang er ist"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-15 Wie lang er ist

> `(duration q)` ist die Länge des Films oder Tons `q` als `Duration`.

Satz N15 zu F1 ([[ADR-0133]]).

```fuga clean value=4.0
(Video film :file "wal.mp4")
(Sound gong :file "gong.wav")
(AudioOut boxen)
(seconds (duration film))
;; @ 0 film (Video :fps 25 :duration 4.0 :size 2 1)
;; @ 0 gong (Sound :duration 1.5)
```

```fuga finding=E-TYP-09@4
(Video film :file "wal.mp4")
(Sound gong :file "gong.wav")
(AudioOut boxen)
(* 2.0 (duration film))
```

## Modell

```python
TYPERS['duration'] = typed_read(lambda node, t: DURATION)


@form('duration')
def eval_duration(node, env, run):
    content = content_of(run.island, node.items[1].text)
    return Duration(0 if content is None else content.duration)
```
