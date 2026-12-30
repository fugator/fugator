---
type: rule
id: SRC-06
title: "Wann ein Event eines Geräts ankommt"
status: decided
decisions:
  - "[[ADR-0090]]"
implementation: "`deliver` in [[72-sources]]"
---
# SRC-06 Wann ein Event eines Geräts ankommt

> Ein Event oder Wert eines Geräts trägt die Zeit, zu der das Gerät es liefert, und wird zugestellt wie eine Nachricht.

Aus P1 ([[ADR-0090]]), als Satz N6, mit [[ISLAND-03]] und `kern.md` 7 Nr. 6, dessen Nachtrag „Werte und Events von Geräten“ mit der Zustellung ins Journal schreibt: an den ersten Tick des Empfängers nach dieser Zeit, der noch nicht gerechnet ist.

Das erste Beispiel von F1: Der Strich kommt zur Zeit 2/120 s; der erste Tick von `welt` danach ist Tick 3. `welt` gibt in den Ticks 0 bis 4: 0, 0, 0, 1, 1.

```fuga clean
(use core input)
(Pen stift)
(defisland welt :tick 120
  :in [(pen (Events PenEvent) :from stift)]
  (let [z (+ (prev z 0) (count pen))] z))
;; @ 2 stift pen (Committed (PenStroke :id (StrokeId 1) :curve (curve (list PenSample)) :width 0.008))
```

```pycon
>>> island_values('''(Pen stift)
... (defisland welt :tick 120 :in [(pen (Events PenEvent) :from stift)]
...   (let [z (+ (prev z 0) (count pen))] z))
... ;; @ 2 stift pen (Committed (PenStroke :id (StrokeId 1) :curve (curve (list PenSample)) :width 0.008))''', 'welt', 5)
[0, 0, 0, 1, 1]
```

Dasselbe mit den Tasten eines Keyboards ([[DEVICE-23]]); `main` liest `welt` mit seinen 60 Hz:

```fuga clean value=0,0,1,1,1
(MidiIn tasten)
(defisland welt :tick 120
  :in [(notes (Events NoteEvent) :from tasten)] :out [(anzahl Int :init 0)]
  (let [z (+ (prev z 0) (count notes))] (send z -> anzahl)))
(port welt anzahl)
;; @ 2 tasten notes (NoteOn 60 0.5)
```

Ein Wert, dessen Typ nicht passt, ist kein Wert des Drehbuchs; eine Zahl ist keine `StrokeId`:

```pycon
>>> island_values("""(Pen stift)
... (count (port stift pen))
... ;; @ 2 stift pen (Committed (PenStroke :id 1 :curve (curve (list PenSample)) :width 0.008))""", 'main', 1)
Traceback (most recent call last):
    ...
ValueError: Zeile 3: (Committed (PenStroke :id 1 :curve (curve (list PenSample)) :width 0.008)) hat den Befund E-TYP-09 und ist kein Wert des Drehbuchs
```

Ein eigenes `PenEvent` ist ein anderer Typ als das des Moduls `input` ([[MOD-04]], Z4); der Port `pen` trägt das `PenEvent` der Bibliothek, und das Modell hält an ([[PORT-17]]):

```fuga clean open=signatures
(defenum PenEvent (Committed (n Int)))
(Pen stift)
(count (port stift pen))
;; @ 2 stift pen (Committed 1)
```
