---
type: rule
id: FILE-20
title: "Rechnen mit Audio"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-20 Rechnen mit Audio

> Ein Wert vom Typ `Audio` lässt sich mit einer Zahl malnehmen und zu einem anderen addieren; jede andere Rechnung mit ihm ist `E-TYP-09`.

Satz N20 zu P8 ([[ADR-0133]]). Der Film ist halb so laut, der Gong in voller Lautstärke dazu:

```fuga clean value=() effects=Ton[0.5*film@1.0|gong@1.0]->boxen
(Video film :file "wal.mp4")
(Sound gong :file "gong.wav")
(AudioOut boxen)
(let [t (seconds 1.0)]
  (output boxen (+ (* 0.5 (audio film t)) (audio gong t))))
;; @ 0 film (Video :fps 25 :duration 4.0 :size 2 1)
;; @ 0 gong (Sound :duration 1.5)
```

Der Faktor darf auf beiden Seiten stehen und ein `Int` sein; ein Faktor an einer Summe gilt für jede ihrer Stimmen:

```fuga clean value=Ton[film@1.0|0.5*gong@1.0]
(Video film :file "wal.mp4")
(Sound gong :file "gong.wav")
(AudioOut boxen)
(let [t (seconds 1.0)]
  (* 0.5 (+ (* (audio film t) 2) (audio gong t))))
;; @ 0 film (Video :fps 25 :duration 4.0 :size 2 1)
;; @ 0 gong (Sound :duration 1.5)
```

`if` und `match` wählen einen, wie jeden Wert. Anderes ist keine Rechnung mit `Audio`:

```fuga finding=E-TYP-09@4
(Video film :file "wal.mp4")
(Sound gong :file "gong.wav")
(AudioOut boxen)
(sqrt (audio film))
```

```fuga finding=E-TYP-09@4
(Video film :file "wal.mp4")
(Sound gong :file "gong.wav")
(AudioOut boxen)
(* (audio film) (audio gong))
```

```fuga finding=E-TYP-09@4
(Video film :file "wal.mp4")
(Sound gong :file "gong.wav")
(AudioOut boxen)
(+ (audio film) 0.5)
```

```fuga finding=E-TYP-09@4
(Video film :file "wal.mp4")
(Sound gong :file "gong.wav")
(AudioOut boxen)
(- (audio film) (audio gong))
```

```fuga finding=E-TYP-09@4
(Video film :file "wal.mp4")
(Sound gong :file "gong.wav")
(AudioOut boxen)
(/ (audio film) 2.0)
```

Vergleichen lassen sich zwei nicht, wie zwei Werte jedes Typs ohne `=` ([[IFACE-01]]):

```fuga finding=E-TYP-12@4
(Video film :file "wal.mp4")
(Sound gong :file "gong.wav")
(AudioOut boxen)
(= (audio film) (audio gong))
```

Neben einem Raster hält das Modell an, denn was in ihm steht, sieht der Prüfer der Typen nicht ([[67-rasters]]):

```fuga clean open=raster-signatures size=1x1
(Sound gong :file "gong.wav")
(* (generate (rel 1.0) (fn [p] 0.5)) (audio gong))
```

Auch in einem `fn`, dessen Parameter erst der Aufruf festlegt:

```fuga clean value=Ton[0.5*gong@0.0]
(Sound gong :file "gong.wav")
(let [leiser (fn [ton] (* ton 0.5))] (leiser (audio gong)))
;; @ 0 gong (Sound :duration 1.5)
```

## Modell

```python
def audio_pair(head, a, b, node, t):
    """The two calculations with Audio: with a number a factor, with another Audio both at once."""
    A, B = seen(a, t), seen(b, t)
    if head == '+' and A == B == AUDIO or head == '*' and AUDIO in (A, B) and any(numeric(x) for x in (A, B)):
        return AUDIO
    return None


def audio_value(head, a, b):
    if isinstance(a, Audio) and isinstance(b, Audio):
        return Audio(a.voices + b.voices)
    if isinstance(b, Audio):
        a, b = b, a
    return Audio(tuple(replace(v, factor=single(v.factor * b)) for v in a.voices)) if isinstance(a, Audio) else None


def beside_a_raster(original, head):
    """What a raster holds, the checker of types does not see (RASTER-31): beside a sound the model stops."""
    def apply(*args):
        if any(isinstance(a, Raster) for a in args) and any(isinstance(a, Audio) for a in args):
            not_modelled('raster-signatures', f'{head} mit einem Raster und einem Ton')
        return original(*args)
    return apply


ARITHMETIC.add('Audio')
TYPE_PAIRS.append(audio_pair)
PAIRS.append(audio_value)
for head in BASE:
    OPERATORS[head] = OPERATORS[head][0], beside_a_raster(OPERATORS[head][1], head)
```
