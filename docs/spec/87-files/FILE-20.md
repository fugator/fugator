---
type: rule
id: FILE-20
title: "Rechnen mit Audio"
status: decided
decisions:
  - "[[ADR-0133]]"
  - "[[ADR-0161]]"
---
# FILE-20 Rechnen mit Audio

> Ein Wert vom Typ `Audio` lässt sich mit einer Zahl malnehmen, zu einem anderen addieren und mit `pan` an eine Stelle legen; jede andere Rechnung mit ihm ist `E-TYP-09`.

Satz N20 zu P8 ([[ADR-0133]]), mit `pan` ([[STEREO-47]]) in seinem neuen Wortlaut aus Satz N55 zu W2 ([[ADR-0161]]). Der Film ist halb so laut, der Gong in voller Lautstärke dazu:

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

Der Faktor darf auch von einem Control kommen, denn es hat den Typ seines `:default` ([[SRC-25]]):

```fuga clean value=() effects=Ton[0.5*a@1.0]->boxen
(Control laut :default 0.5)
(Sound a :file "a.wav")
(AudioOut boxen)
(output boxen (* (control laut) (audio a (seconds 1.0))))
;; @ 0 a (Sound :duration 1.5)
```

Zwei Töne, einer links und einer rechts:

```fuga clean value=Ton[film@1.0(-1.0)|gong@1.0(1.0)]
(Video film :file "wal.mp4")
(Sound gong :file "gong.wav")
(let [t (seconds 1.0)]
  (+ (pan (audio film t) -1.0) (pan (audio gong t) 1.0)))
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

Ein Raster macht keinen Ton leiser, auch kein Wert auf der GPU: Über Raster geliftet wird nur, was Texel-Typen gibt ([[RASTER-31]]), und `Audio` ist keiner ([[RASTER-90]]):

```fuga finding=E-TYP-09@2 size=1x1
(Sound gong :file "gong.wav")
(* (generate (rel 1.0) (fn [p] 0.5)) (audio gong))
```

```fuga finding=E-TYP-09@3 size=1x1
(Sound gong :file "gong.wav")
(* 0.5
   (generate (rel 1.0) (fn [p] 0.5))
   (audio gong))
```

Drei und mehr Werte rechnet auch der Ton von links ([[LIB-04]]):

```fuga clean value=Ton[gong@0.0|gong@0.0|0.25*gong@0.0]
(Sound gong :file "gong.wav")
(let [leise (* 0.5 0.5 (audio gong))]
  (+ (audio gong) (audio gong) leise))
;; @ 0 gong (Sound :duration 1.5)
```

Auch in einem `fn`, dessen Parameter erst der Aufruf festlegt:

```fuga clean value=Ton[0.5*gong@0.0]
(Sound gong :file "gong.wav")
(let [leiser (fn [ton] (* ton 0.5))] (leiser (audio gong)))
;; @ 0 gong (Sound :duration 1.5)
```

## Modell

```python
def no_raster_beside(node, t):
    """No argument of the call is a raster: what it computes with is no texel (RASTER-31)."""
    call = up_to(node)
    whole = [t.types[x.path] for x in call.items[1:]]
    only_beside_texels(zip(whole, call.items[1:]), whole, call, t)


def audio_pair(head, a, b, node, t):
    """The two calculations with Audio: with a number a factor, with another Audio both at once."""
    A, B = seen(a, t), seen(b, t)
    if head == '+' and A == B == AUDIO or head == '*' and AUDIO in (A, B) and any(numeric(x) for x in (A, B)):
        no_raster_beside(node, t)
        return AUDIO
    return None


def audio_value(head, a, b):
    if isinstance(a, Audio) and isinstance(b, Audio):
        return Audio(a.voices + b.voices)
    if isinstance(b, Audio):
        a, b = b, a
    return Audio(tuple(replace(v, factor=single(v.factor * b)) for v in a.voices)) if isinstance(a, Audio) else None


ARITHMETIC.add('Audio')
TYPE_PAIRS.append(audio_pair)
PAIRS.append(audio_value)
```
