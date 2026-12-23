---
type: rule
id: DEVICE-101
title: "Stille"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# DEVICE-101 Stille

> `(silence)` ist Stille von dem Typ, den `audio` in derselben Island hat.

Satz N21 zu P8 ([[ADR-0133]]). Zu P8. In `main` ist `(silence)` ein `Audio`:

```fuga clean value=() effects=Ton[]->boxen
(AudioOut boxen)
(output boxen (silence))
```

```fuga clean value=() effects=Ton[film@0.0]->boxen
(Video film :file "wal.mp4")
(Sound gong :file "gong.wav")
(AudioOut boxen)
(output boxen (if (< now now) (silence) (audio film)))
;; @ 0 film (Video :fps 25 :duration 4.0 :size 2 1)
;; @ 0 gong (Sound :duration 1.5)
```

In einer Island im Sample-Takt ist sie ein `Stereo`, wie `audio` dort; den kennt das Modell nicht (Kasten `sound-types` in [[86-devices]]):

```fuga clean open=sound-types
(AudioOut boxen)
(defisland klang :tick 48000 :block 256
  (output boxen (silence)))
```

```fuga finding=E-AUFRUF-01@1
(silence 1.0)
```

## Modell

```python
library_calls('silence')


@typer('silence')
def type_silence(node, t):
    return library_typed('silence', node, t, 0, 0, lambda args: sound_where(node, t))


@form('silence')
def eval_silence(node, env, run):
    return Audio()
```
