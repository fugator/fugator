---
type: rule
id: SRC-06
title: "Wann ein Event eines Geräts ankommt"
status: decided
decisions:
  - "[[ADR-0090]]"
implementation: "keiner: Werte vom Typ `PenEvent` hält das Modell erst, wenn es die Typen von [[SRC-04]] kennt, und ein Port hält nur Werte der Typen, die es kennt ([[PORT-17]]); an einer Zeile des Drehbuchs für ein Gerät hält der Lauf an (`begin_script` in [[72-sources]])"
---
# SRC-06 Wann ein Event eines Geräts ankommt

> Ein Event oder Wert eines Geräts trägt die Zeit, zu der das Gerät es liefert, und wird zugestellt wie eine Nachricht.

Aus P1 ([[ADR-0090]]), als Satz N6, mit [[ISLAND-03]] und `kern.md` 7 Nr. 6, dessen Nachtrag „Werte und Events von Geräten“ mit der Zustellung ins Journal schreibt: an den ersten Tick des Empfängers nach dieser Zeit, der noch nicht gerechnet ist.

Das erste Beispiel von F1: Der Strich kommt zur Zeit 2/120 s; der erste Tick von `welt` danach ist Tick 3. Von Hand gibt `welt` in den Ticks 0 bis 4: 0, 0, 0, 1, 1. Das Modell hält an, bis es die Typen von [[SRC-04]] kennt:

```fuga clean open=library
(use core input)
(Pen stift)
(defisland welt :tick 120
  :in [(pen (Events PenEvent) :from stift)]
  (let [z (+ (prev z 0) (count pen))] z))
;; @ 2 stift pen (Committed (PenStroke :id (StrokeId 1) :curve (curve (list PenSample)) :width 0.008))
```

Zustellen kann das Modell ein Event eines Geräts erst, wenn es dessen Typ kennt. `PenStroke` kennt es noch nicht, mit `use` wie ohne; es hält an, wenn der Lauf beginnt und das Drehbuch den Wert rechnet:

```fuga clean open=library
(Pen stift)
(count (port stift pen))
;; @ 2 stift pen (Committed (PenStroke :id 1 :width 0.008))
```

Ein eigenes `PenEvent` ist ein anderer Typ als das des Moduls `input` ([[MOD-04]], Z4); der Port `pen` trägt das `PenEvent` der Bibliothek, das das Modell noch nicht kennt, und es hält an ([[PORT-17]]):

```fuga clean open=signatures
(defenum PenEvent (Committed (n Int)))
(Pen stift)
(count (port stift pen))
;; @ 2 stift pen (Committed 1)
```
