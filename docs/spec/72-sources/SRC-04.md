---
type: rule
id: SRC-04
title: "Die Typen des Stifts im Modul input"
status: decided
decisions:
  - "[[ADR-0090]]"
implementation: "keiner: Das Modul `input` kennt das Modell ([[LIB-01]]), die drei Typen aber nicht, denn `curve` braucht `Curve` aus dem Paket Zeichnen; an `PenStroke` und `Committed` hält es am Kasten `library` an ([[73-library]])"
---
# SRC-04 Die Typen des Stifts im Modul `input`

> Das Modul `input` der Bibliothek hat die Records `PenSample` mit `pos`, `pressure` und `tilt`, `PenStroke` mit `id`, `curve` und `width` und das Enum `PenEvent` mit dem Fall `Committed`, wie F2 sie schreibt.

Aus F2 ([[ADR-0090]]), als Satz N4. F2 schreibt sie so; den Typ von `curve` legt das Paket Zeichnen fest, hier steht er, wie SZ-16 ihn schreibt:

```text
(defrecord PenSample (pos Vec2) (pressure Float) (tilt Vec2))
(defrecord PenStroke (id StrokeId) (curve (Curve PenSample)) (width Float))
(defenum PenEvent (Committed (stroke PenStroke)))
```

Die Module der Bibliothek nennt [[LIB-01]]; `Vec2` und `StrokeId` bringt sie ([[73-library]]), `Curve` das Paket Zeichnen. Bis dahin kennt das Modell die drei Typen nicht und hält an einem Wert wie `(Committed s)` an ([[SRC-06]]). Ein Programm mit `(use core input)` liest den Stift trotzdem; ohne Drehbuch kommt nichts an:

```fuga clean value=0,0,0
(use core input)
(Pen stift)
(count (port stift pen))
```

Ein Programm, das ein eigenes `PenSample` definiert, hat einen anderen Typ als die Bibliothek ([[MOD-04]]); SZ-16 verliert darum seine Zeile 11 (Z3).
