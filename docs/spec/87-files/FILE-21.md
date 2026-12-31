---
type: rule
id: FILE-21
title: "Stille"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-21 Stille

> `(silence)` ist Stille von dem Typ, den `audio` in derselben Island hat.

Satz N21 zu P8 ([[ADR-0133]]). In `main` ist `(silence)` ein `Audio`:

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

In einer Island im Sample-Takt ist sie ein `Stereo` ([[STEREO-56]]), wie `audio` dort:

```fuga clean
(AudioOut boxen)
(defisland klang :tick 48000 :block 256
  (output boxen (silence)))
```

```fuga clean value=false,true
(defisland klang :tick 48000 :block 256 :out [(still Bool :init false)]
  (send (= (silence) (stereo 0.0 0.0)) -> still))
(port klang still)
```

Ein `:init` im Kopf gehört zu der Island, in deren Kopf es steht, nicht zu der, die den Port liest. `klang` läuft im Sample-Takt, also ist ihre Stille ein `Stereo`, auch wenn `main` sie liest oder ein Operator sie gibt:

```fuga clean value=[0.0|0.0],[0.25|0.5]
(defisland bild :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(defisland klang :tick 48000 :block 256 :out [(o Stereo :init (silence))]
  (send (stereo 0.25 0.5) -> o))
(let [o (port klang o)] [o.left o.right])
```

```fuga clean value=[0.0|0.0],[0.25|0.5]
(defop leer [] -> Stereo (silence))
(defisland klang :tick 48000 :block 256 :out [(o Stereo :init (leer))]
  (send (stereo 0.25 0.5) -> o))
(let [o (port klang o)] [o.left o.right])
```

In einer Island ohne Samples ist sie ein `Audio` und hat nicht den Typ des Ports ([[PORT-43]]):

```fuga finding=E-TYP-09@1
(defisland bild :tick 60 :out [(o Stereo :init (silence))]
  (send (stereo 0.25 0.5) -> o))
(let [o (port bild o)] [o.left o.right])
```

```fuga finding=E-TYP-09@1
(defisland bild :tick 60 :in [(i Stereo :init (silence))] :out [(n Float :init 0.0)]
  (send i.left -> n))
(port bild n)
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
    return SILENT if reads_samples(run.island) else Audio()
```
