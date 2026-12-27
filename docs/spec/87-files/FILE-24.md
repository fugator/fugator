---
type: rule
id: FILE-24
title: "Ein Bild, das nicht da ist"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`eval_texture` in [[87-files]]"
---
# FILE-24 Ein Bild, das nicht da ist

> Ist ein Bild oder Film nicht da oder noch nicht geladen, liefert `texture` den Wert hinter `:else`, ohne `:else` ein durchsichtiges Bild.

Satz N24 zu NE1 Punkt 2 ([[ADR-0133]]). Ohne Zeile im Drehbuch fehlt der Film, und das Bild ist durchsichtig; mit `:else` gilt, was dort steht, hier ein Testbild:

```pycon
>>> pictures('''(Video film :file "wal.mp4")
... (Image testbild :file "testbild.png")
... (texture film :else (texture testbild))
... ;; @ 0 testbild (Image :size 1 1)''', 1)
[1.0]
>>> pictures('''(Video film :file "wal.mp4")
... (texture film)''', 1)
[None]
```

Der Film ist in Tick 1 geladen und verschwindet später; kommt er wieder, steht er da, wo die Zeit steht:

```pycon
>>> pictures('''(Video film :file "wal.mp4")
... (texture film (seconds 1.0))
... ;; @ 1 film (Video :fps 25 :duration 4.0 :size 1 1)
... ;; @ 4 film :gone
... ;; @ 8 film (Video :fps 25 :duration 4.0 :size 1 1)''', 8)
[None, 25.0, 25.0, None, None, 25.0, 25.0, 25.0]
```

Lässt sich eine neue Fassung nicht lesen, bleibt die alte: „ein fehlgeschlagenes Neuladen behält das Alte“ (E18 Regel 9).

```pycon
>>> pictures('''(Video film :file "wal.mp4")
... (texture film (seconds 1.0))
... ;; @ 0 film (Video :fps 25 :duration 4.0 :size 1 1)
... ;; @ 1 film :unreadable''', 3)
[25.0, 25.0, 25.0]
```

Was hinter `:else` steht, rechnet der Tick immer, wie jedes Argument ([[LIB-45]]); ein Wert, der kein Raster ist, ist `E-TYP-09`.

```fuga finding=E-TYP-09@2 size=1x1
(Video film :file "wal.mp4")
(texture film :else 0.5)
```

`texture` gibt ein Raster aus `Color` ([[FILE-38]]), und einen anderen Typ hat der Ausdruck auch mit `:else` nicht; ein Raster aus `Float` passt dort nicht:

```fuga finding=E-TYP-09@2 size=1x1
(Video film :file "wal.mp4")
(texture film :else (generate (rel 1.0) (fn [p] 0.5)))
```
