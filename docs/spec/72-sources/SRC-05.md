---
type: rule
id: SRC-05
title: "Pen liefert die Stücke eines Strichs"
status: decided
decisions:
  - "[[ADR-0090]]"
implementation: "keiner: Was `Pen` liefert, schreibt im Modell das Drehbuch eines Beispiels ([[ADR-0091]]), auch die `(StrokeId 1)` seiner Stücke ([[86-devices]])"
---
# SRC-05 `Pen` liefert die Stücke eines Strichs

> Während der Stift zeichnet, liefert `Pen` jedes fest gewordene Stück eines Strichs als `(Committed s)`, alle Stücke eines Strichs mit derselben `StrokeId`.

Aus F2, Antwort B ([[ADR-0090]], Karte K2), als Satz N5. Was ein Stück ist und wann es fest wird, rechnet der Host (der Device-Actor mit `fit-curve`); im Modell schreibt das Drehbuch die Stücke. Ein Programm, das die Stücke eines Strichs zusammenfügen will, sucht sie nach ihrer `StrokeId`; wie ein Strich als einer wächst, sagt das Paket Zeichnen (`draw-strokes`).

Der Strich von SZ-16 bei 0:10 in fünf Stücken, 12 Ticks von `show` auseinander. `welt` zählt sie: 0 bis Tick 1152, dann 1, 2, 3, 4 und ab Tick 1201 5.

```fuga clean
(use core input)
(Pen stift)
(defisland welt :tick 120
  :in [(pen (Events PenEvent) :from stift)]
  (let [z (+ (prev z 0) (count pen))] z))
;; @ 1152 stift pen (Committed (PenStroke :id (StrokeId 1) :curve (curve (list PenSample)) :width 0.008))
;; @ 1164 stift pen (Committed (PenStroke :id (StrokeId 1) :curve (curve (list PenSample)) :width 0.008))
;; @ 1176 stift pen (Committed (PenStroke :id (StrokeId 1) :curve (curve (list PenSample)) :width 0.008))
;; @ 1188 stift pen (Committed (PenStroke :id (StrokeId 1) :curve (curve (list PenSample)) :width 0.008))
;; @ 1200 stift pen (Committed (PenStroke :id (StrokeId 1) :curve (curve (list PenSample)) :width 0.008))
```

```pycon
>>> text = '''(Pen stift)
... (defisland welt :tick 120 :in [(pen (Events PenEvent) :from stift)]
...   (let [z (+ (prev z 0) (count pen))] z))''' + ''.join(f"""
... ;; @ {k} stift pen (Committed (PenStroke :id (StrokeId 1) :curve (curve (list PenSample)) :width 0.008))""" for k in range(1152, 1201, 12))
>>> zahlen = island_values(text, 'welt', 1203)
>>> [k for k in range(1, 1203) if zahlen[k] != zahlen[k - 1]], zahlen[-1]
([1153, 1165, 1177, 1189, 1201], 5)
```

An der Id erkennt ein Programm, welche Stücke zu einem Strich gehören. Hier kommen in Tick 1 zwei Stücke von einem Strich und das erste vom nächsten; gezählt werden die Stücke des ersten:

```fuga clean value=0,2,0
(Pen stift)
(let [ids (for-each [e (port stift pen)] (match e ((Committed s) s.id)))]
  (match (first ids)
    ((Some a) (count (filter ids (fn [i] (= i a)))))
    ((None) 0)))
;; @ 1 stift pen (Committed (PenStroke :id (StrokeId 1) :curve (curve (list PenSample)) :width 0.008))
;; @ 1 stift pen (Committed (PenStroke :id (StrokeId 1) :curve (curve (list PenSample)) :width 0.008))
;; @ 1 stift pen (Committed (PenStroke :id (StrokeId 2) :curve (curve (list PenSample)) :width 0.008))
```
