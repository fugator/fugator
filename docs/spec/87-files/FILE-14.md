---
type: rule
id: FILE-14
title: "Ist er zu Ende?"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-14 Ist er zu Ende?

> `(ended? q t)` ist wahr, wenn `t` mindestens die Länge von `q` ist, und mit `:loop true` falsch.

Satz N14 zu F1, Karte 1 ([[ADR-0133]]). Der Film ist 4 s lang:

```fuga clean value=[false|true|false]
(Video film :file "wal.mp4")
(Sound gong :file "gong.wav")
(AudioOut boxen)
[(ended? film (seconds 3.9)) (ended? film (seconds 4.0)) (ended? film (seconds -1.0))]
;; @ 0 film (Video :fps 25 :duration 4.0 :size 2 1)
;; @ 0 gong (Sound :duration 1.5)
```

```fuga clean value=false
(Sound musik :file "musik.wav" :loop true)
(ended? musik (seconds 9.0))
;; @ 0 musik (Sound :duration 4.0)
```

In [[SZ-07]] endet mit der Musik der Akt: `(ended? musik l.t)`.

```fuga finding=E-TYP-09@2
(Video film :file "wal.mp4")
(+ 1 (ended? film))
```

## Modell

```python
TYPERS['ended?'] = typed_read(lambda node, t: BOOL)


@form('ended?')
def eval_ended(node, env, run):
    args, options = call_parts(node)
    t, content = time_read(node, args, options, env, run), content_of(run.island, args[0].text)
    return content is None or t >= content.duration and not says(run.island.islands.heads.devices[args[0].text], ':loop', 'true')
```
