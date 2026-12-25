---
type: rule
id: MEDIA-05
title: "Ein Bild, das zu spät kam, ist ein Eingang"
status: proposed
decisions:
  - "[[ADR-0165]]"
---
# MEDIA-05 Ein Bild, das zu spät kam, ist ein Eingang

> Ist ein Bild eines Films oder eines Ordners noch nicht da, wenn ein Tick es liest, ist das ein Eingang dieses Ticks, und eine Aufnahme hält fest, welches Bild stattdessen gilt.

Satz 5 von [[ADR-0165]]. Wie schnell der Rechner am Abend entpackt hat, weiß beim Nachspielen niemand mehr; ohne den Eintrag gäbe dieselbe Aufnahme andere Werte ([[ZS-10]]). So stockt der Film beim Nachspielen an denselben Stellen. Im Drehbuch nennt eine Zeile das Bild, das fehlt, und hinter `:shows` das, das noch steht ([[FILE-06]]). Beide Nummern zählen in dem Film, den der Tick liest. `k` zählt die Ticks von `show`, zwei für einen von `main`; für welche Ticks die Zeile gilt, sagt [[MEDIA-06]]:

```pycon
>>> film = '''(Video film :file "wal.mp4")
... (let [t (+ (prev t (seconds 0.98)) (seconds 0.04))]
...   (texture film t))
... ;; @ 0 film (Video :fps 25 :duration 4.0 :size 1 1)'''
>>> pictures(film, 5)
[25.0, 26.0, 27.0, 28.0, 29.0]
>>> pictures(film + '\n;; @ 2 film :late 26 :shows 25\n;; @ 4 film :late 27 :shows 25', 5)
[25.0, 25.0, 25.0, 28.0, 29.0]
```

Ohne `:shows` steht keines, und es gilt [[FILE-24]]; ebenso für ein Bild eines Ordners, das der Host noch nicht geladen hat ([[FILE-37]]). Dort steht hinter `:late` sein Name:

```pycon
>>> film = '''(Video film :file "wal.mp4")
... (texture film (seconds 1.0))
... ;; @ 0 film (Video :fps 25 :duration 4.0 :size 1 1)
... ;; @ 0 film :late 25'''
>>> pictures(film, 2), pictures(film.replace('1.0))', '1.0) :else (texture film))'), 2)
([None, 25.0], [0.0, 25.0])
>>> bilder = '''(Images bilder :folder "fotos/")
... (texture bilder 1)
... ;; @ 0 bilder (Images :size 1 1 :names "a.jpg" "b.jpg")'''
>>> pictures(bilder + '\n;; @ 2 bilder :late "b.jpg"\n;; @ 4 bilder :late "a.jpg"', 3)
[1.0, None, 1.0]
```

Ein Swap, der die Quelle nicht ändert, ändert auch daran nichts:

```pycon
>>> film = '''(Video film :file "wal.mp4")
... (texture film (seconds 1.0))
... ;; @ 0 film (Video :fps 25 :duration 4.0 :size 1 1)
... ;; @ 6 film :late 25 :shows 24'''
>>> s = begin(read(film), {}, text=film)
>>> while s.done['main'] < 2:
...     seen = next_instant(s.islands, s.cells, s.done, (1, 1))
>>> s = SWAPS[0](s, read(film.replace('(seconds 1.0)', '(+ (seconds 0.5) (seconds 0.5))')), False)
>>> [max(v.texels[0].channels[:3]) for _ in range(6) for n, v, e in next_instant(s.islands, s.cells, s.done, (1, 1)) if n == 'main'][:3]
[25.0, 24.0, 25.0]
```

Eine Zeile, die anders geschrieben ist, lehnt das Werkzeug ab:

```pycon
>>> late_picture('Video', ':late 26 :shows 25'), late_picture('Video', ':late 26'), late_picture('Images', ':late "b.jpg"')
((26, 25), (26, None), ('b.jpg', None))
>>> [late_picture(kind, line) for kind, line in [('Video', ':late'), ('Video', ':late "b.jpg"'), ('Video', ':late 1.5'), ('Video', ':late 1 :shows'), ('Video', ':late 1 :for 2'),
...                                              ('Images', ':late 1'), ('Images', ':late "b.jpg" "a.jpg"'), ('Images', ':late "b.jpg" :shows "a.jpg"'), ('Image', ':late 0'), ('Video', ':late (')]]
[None, None, None, None, None, None, None, None, None, None]
>>> pictures('''(Image foto :file "foto.jpg")
... (texture foto)
... ;; @ 0 foto :late 1''', 1)
Traceback (most recent call last):
    ...
ValueError: Zeile 3: ;; @ 0 foto :late 1 ist keine Zeile ;; @ k des Drehbuchs
>>> pictures('''(Video film :file "wal.mp4")
... (texture film)
... ;; @ 0 film (Video :fps 25 :duration 4.0 :size 1 1)
... ;; @ 2 film :late 2 :shows 1
... ;; @ 2 film :late 2''', 1)
Traceback (most recent call last):
    ...
ValueError: Zeile 5: für dieses Bild steht in Tick 2 schon ein anderes
```

## Modell

```python
def picture_that_stands(turn, name, number, names):
    """The picture that stands where a tick reads this one of a film, or of a folder with these names; None where none does."""
    picture = names[number] if names else number
    return turn.islands.late.get((at_show(turn.clock.begins(turn.k)), name, picture), number)
```
