---
type: rule
id: DEVICE-23
title: "Was MidiIn liefert"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`DEVICES` in [[86-devices]]"
---
# DEVICE-23 Was MidiIn liefert

> Ein Gerät der Art `MidiIn` hat die Ausgänge `notes` vom Typ `(Events NoteEvent)` und `controls` vom Typ `(Events ControlChange)`.

Satz N23 zu P7 ([[ADR-0124]]). Beides in einem Port, damit die Folge von An und Aus bleibt.

```fuga clean value=0,0,1,0,0
(MidiIn tasten)
(defisland klang :tick 60 :out [(offen Int :init 0)]
  (let [offen (fold (prev offen 0) (port tasten notes)
                (fn [n e] (match e ((NoteOn _ _) (+ n 1)) ((NoteOff _) (- n 1)))))]
    (send offen -> offen)))
(port klang offen)
;; @ 1 tasten notes (NoteOn 60 0.5)
;; @ 3 tasten notes (NoteOff 60)
```
```fuga clean value=0.0,0.75,0.0
(MidiIn tasten)
(fold 0.0 (port tasten controls) (fn [alt c] c.value))
;; @ 1 tasten controls (ControlChange :number 7 :value 0.75)
```
