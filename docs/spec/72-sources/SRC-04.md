---
type: rule
id: SRC-04
title: "Die Typen des Stifts im Modul input"
status: decided
decisions:
  - "[[ADR-0090]]"
implementation: "keiner: Das Modul `input` bringt die Bibliothek (Paket Bibliothek Teil 1, Pull Request 261) und `Curve` das Paket Zeichnen; bis dahin hält das Modell an `(use core input)` am Kasten `library-modules` an ([[70-modules]]) und an `PenStroke` und `Committed` am Kasten `library`"
---
# SRC-04 Die Typen des Stifts im Modul `input`

> Das Modul `input` der Bibliothek hat die Records `PenSample` mit `pos`, `pressure` und `tilt`, `PenStroke` mit `id`, `curve` und `width` und das Enum `PenEvent` mit dem Fall `Committed`, wie F2 sie schreibt.

Aus F2 ([[ADR-0090]]), als Satz N4. F2 schreibt sie so; den Typ von `curve` legt das Paket Zeichnen fest, hier steht er, wie SZ-16 ihn schreibt:

```text
(defrecord PenSample (pos Vec2) (pressure Float) (tilt Vec2))
(defrecord PenStroke (id StrokeId) (curve (Curve PenSample)) (width Float))
(defenum PenEvent (Committed (stroke PenStroke)))
```

Wo und wie die Bibliothek ihre Module schreibt, sagt Bibliothek Teil 1; `Vec2` und `StrokeId` bringt sie, `Curve` das Paket Zeichnen. Bis beide da sind, hält das Modell an:

```fuga clean open=library-modules
(use core input)
(Pen stift)
(count (port stift pen))
```

Ein Programm, das ein eigenes `PenSample` definiert, hat einen anderen Typ als die Bibliothek ([[MOD-04]]); SZ-16 verliert darum seine Zeile 11 (Z3).
