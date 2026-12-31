---
type: rule
id: LINE-17
title: "Bilder übereinander"
status: decided
decisions:
  - "[[ADR-0145]]"
---
# LINE-17 Bilder übereinander

> `(texture t.s k)` legt die Bilder der `Clip`, die an `k` gelten, übereinander, den späteren im Text nach oben; gilt keiner, ist es durchsichtig.

T12 des Pakets ([[ADR-0145]], P14). Übereinander wie mit `over` ([[DRAW-05]]). Das Bild Nummer n eines Films ist im Modell ein Grau vom Wert n. Bei 1 s gilt nur `a` mit seinem Bild 10, bei 4,5 s liegt `b` mit seinem Bild 5 zur Hälfte über Bild 45 von `a`, bei 8 s gilt keiner:

```pycon
>>> pictures('''(Video a :file "a.mp4")
... (Video b :file "b.mp4")
... (Timeline stueck (Track v (Clip a 0:00) (Clip b 0:04 :until 0:08 :fade-in 1.0)))
... (let [n (+ (prev n -1) 1)] (texture stueck.v (seconds (if (= n 0) 1.0 (if (= n 1) 4.5 (if (= n 2) 5.0 8.0))))))
... ;; @ 0 a (Video :fps 10 :duration 60.0 :size 1 1)
... ;; @ 0 b (Video :fps 10 :duration 60.0 :size 1 1)''', 4)
[10.0, 25.0, 10.0, None]
```

Das Raster aus `Color` hält seine Kanäle in 16 Bit ([[RASTER-50]]). Zwischen zwei Lagen liegt nichts in einem Raster; gerundet wird darum einmal, das Ergebnis, wie bei einem `xfade` ([[FADE-52]]). Bild 20 von `a` zu zwei Dritteln, darüber Bild 20 von `b` zu zwei Siebteln, ist 15,238; wäre auch die untere Lage gerundet, stünde hier 15,2421875:

```pycon
>>> pictures('''(Video a :file "a.mp4")
... (Video b :file "b.mp4")
... (Timeline stueck (Track v (Clip a 0:00 :fade-in 3.0) (Clip b 0:00 :fade-in 7.0)))
... (texture stueck.v (seconds 2.0))
... ;; @ 0 a (Video :fps 10 :duration 60.0 :size 1 1)
... ;; @ 0 b (Video :fps 10 :duration 60.0 :size 1 1)''', 1)
[15.234375]
```

Ein Bild, das nicht die ganze Fläche füllt, lässt am Rand das darunter sehen ([[FILE-28]]), und eines, das fehlt, ist durchsichtig ([[FILE-24]]):

```pycon
>>> pictures('''(Image grund :file "grund.png" :fit :stretch)
... (Image titel :file "titel.png")
... (Image weg :file "weg.png")
... (Timeline stueck (Track v (Clip grund 0:00 :until 0:10) (Clip titel 0:00 :until 0:10) (Clip weg 0:00)))
... (* 0.5 (texture stueck.v (seconds 5.0)))
... ;; @ 0 grund (Image :size 1 1)
... ;; @ 0 titel (Image :size 1 1)''', 1, (3, 1))
[0.5]
```

```fuga finding=E-TYP-09@4 size=1x1
(Image titel :file "titel.png")
(Timeline stueck
  (Track v (Clip titel 0:00)))
(texture stueck.v 5.0)
```

Wie `(texture film)` ist es ein Raster aus `Color` mit zwei Dimensionen:

```fuga finding=E-GROESSE-01@3 size=1x1
(Image titel :file "titel.png")
(Timeline stueck (Track v (Clip titel 0:00)))
(+ (texture stueck.v (seconds 0.0)) (generate (vox 2 2 2) (fn [p] 1.0)))
```

Was für die Bilder gelesen wird, ist ein Eingang der Form, die sie braucht ([[INCR-09]]): die `Timeline`, was die Quelle geliefert hat, und auch, was in ihrer Deklaration steht, obwohl nur der `Clip` sie nennt:

```pycon
>>> text = '''(Video a :file "a.mov")
... (Timeline stueck (Track v (Clip a 0:00)))
... [(texture stueck.v (seconds 0.5))]
... '''
>>> report(text + ';; @ 2 a (Video :size 1 1 :duration 2.0 :fps 10)', size=(1, 1))
L S L S  [(texture stueck.v (seconds 0.5))]
>>> report(text + ';; === swap 2\n' + text.replace('"a.mov"', '"a.mov" :fit :stretch'), size=(1, 1))
L S L S  [(texture stueck.v (seconds 0.5))]
```

## Modell

```python
TYPERS['texture'] = track_typed(lambda node, t: PICTURE, TYPERS['texture'])
eval_source = FORMS['texture']


@form('texture')
def eval_texture_of(node, env, run):
    if ('Timeline', named_in(node)[0]) not in run.types:
        return eval_source(node, env, run)
    k, below = evaluate(node.items[2], env, run).units, transparent(size_of_island(node, run))
    for n, source, t, shares in clips_at(track_read(node, run), k):
        picture = from_a_clip(node, n, t, env, run) if source is None else picture_of(source, t, node, run, own_size=False)    # LINE-51
        size = common_size([below, picture], 'texture')
        below = Raster(size, tuple(laid_over(under, blended(texel, shares)) for under, texel in zip(below.texels, picture.texels)))
    return raster(below.size, below.texels)              # only what lies in the raster is rounded (RASTER-50)
```
