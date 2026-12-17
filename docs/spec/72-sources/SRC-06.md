---
type: rule
id: SRC-06
title: "Wann ein Event eines Geräts ankommt"
status: decided
decisions:
  - "[[ADR-0090]]"
implementation: "keiner: Werte vom Typ `PenEvent` hält das Modell erst mit dem Modul `input` ([[SRC-04]]), und die Art eines solchen Ports kennt es nicht ([[PORT-17]]); an einer Zeile des Drehbuchs für ein Gerät hält der Lauf an (`begin_script` in [[72-sources]])"
---
# SRC-06 Wann ein Event eines Geräts ankommt

> Ein Event oder Wert eines Geräts trägt die Zeit, zu der das Gerät es liefert, und wird zugestellt wie eine Nachricht.

Aus P1 ([[ADR-0090]]), als Satz N6, mit [[ISLAND-03]] und `kern.md` 7 Nr. 6, dessen Nachtrag „Werte und Events von Geräten“ mit der Zustellung ins Journal schreibt: an den ersten Tick des Empfängers nach dieser Zeit, der noch nicht gerechnet ist.

Das erste Beispiel von F1: Der Strich kommt zur Zeit 2/120 s; der erste Tick von `welt` danach ist Tick 3. Von Hand gibt `welt` in den Ticks 0 bis 4: 0, 0, 0, 1, 1. Das Modell hält an, bis die Bibliothek und Zeichnen die Typen bringen ([[SRC-04]]):

```fuga clean open=library-modules
(use core input)
(Pen stift)
(defisland welt :tick 120
  :in [(pen (Events PenEvent) :from stift)]
  (let [z (+ (prev z 0) (count pen))] z))
;; @ 2 stift pen (Committed (PenStroke :id (StrokeId 1) :curve (curve) :width 2.0))
```

Zustellen kann das Modell ein Event eines Geräts erst, wenn es dessen Typ kennt. Ohne `use` kennt es `PenStroke` nicht; es hält an, wenn der Lauf beginnt und das Drehbuch den Wert rechnet:

```fuga clean open=library
(Pen stift)
(count (port stift pen))
;; @ 2 stift pen (Committed (PenStroke :id 1 :width 2.0))
```

Ein eigenes `PenEvent` ist ein anderer Typ als das des Moduls `input` ([[MOD-04]], Z4); die Art des Ports `pen` kennt das Modell nicht, und es hält an ([[PORT-17]]):

```fuga clean open=signatures
(defenum PenEvent (Committed (n Int)))
(Pen stift)
(count (port stift pen))
;; @ 2 stift pen (Committed 1)
```
