---
type: rule
id: SRC-04
title: "Die Typen des Stifts im Modul input"
status: decided
decisions:
  - "[[ADR-0090]]"
implementation: "`of_the_library` in [[86-devices]], denn `curve` braucht `Curve` ([[DRAW-01]]), das erst [[77-draw]] bringt"
---
# SRC-04 Die Typen des Stifts im Modul `input`

> Das Modul `input` der Bibliothek hat die Records `PenSample` mit `pos`, `pressure` und `tilt`, `PenStroke` mit `id`, `curve` und `width` und das Enum `PenEvent` mit dem Fall `Committed`, wie F2 sie schreibt.

Aus F2 ([[ADR-0090]]), als Satz N4. F2 schreibt sie so; den Typ von `curve` legt das Paket Zeichnen fest, hier steht er, wie SZ-16 ihn schreibt:

```text
(defrecord PenSample (pos Vec2) (pressure Float) (tilt Vec2))
(defrecord PenStroke (id StrokeId) (curve (Curve PenSample)) (width Float))
(defenum PenEvent (Committed (stroke PenStroke)))
```

Die Module der Bibliothek nennt [[LIB-01]]; `Vec2` und `StrokeId` bringt sie ([[73-library]]), `Curve` das Paket Zeichnen ([[DRAW-01]]). Gebaut und gelesen werden die drei wie die Typen eines Programms:

```fuga clean value=0.5
(use core input)
(let [s (PenSample :pos (vec2 0.25 -0.5) :pressure 0.5 :tilt (vec2 0.0 0.0))]
  (- s.pos.x (+ s.pos.y s.tilt.x 0.25)))
```

Ein Strich trägt seine Id, seine Kurve und seine Breite; hier liest `main` alle drei aus dem, was der Stift liefert:

```fuga clean value=0.0,2.5,0.0
(use core input)
(Pen stift)
(fold 0.0 (port stift pen)
  (fn [alt e] (match e ((Committed s) (+ s.width (float (count (points s.curve))) (if (= s.id s.id) 1.0 0.0))))))
;; @ 1 stift pen (Committed (PenStroke :id (StrokeId 1) :curve (curve [(PenSample :pos (vec2 0.0 0.0) :pressure 0.5 :tilt (vec2 0.0 0.0))]) :width 0.5))
```

Jedes Feld genau einmal, wie bei jedem Record ([[REC-02]]):

```fuga finding=E-TYP-04@1
(let [s (PenSample :pos (vec2 0.0 0.0) :pressure 0.5)] 1)
```

Ohne Drehbuch kommt vom Stift nichts an:

```fuga clean value=0,0,0
(use core input)
(Pen stift)
(count (port stift pen))
```

Ein Programm, das ein eigenes `PenSample` definiert, hat einen anderen Typ als die Bibliothek ([[MOD-04]]); SZ-16 verliert darum seine Zeile 11 (Z3).
