---
type: rule
id: DEVICE-26
title: "MidiIn ohne device"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "keiner: Welche Geräte ein Rechner hat, weiß der Host"
---
# DEVICE-26 MidiIn ohne device

> Eine Deklaration `MidiIn` ohne `:device` steht für alle MIDI-Geräte des Rechners und ist da, solange eines da ist.

Satz N26 zu P7 ([[ADR-0124]]). Verschwindet eines der Geräte, lässt die Deklaration dessen Noten los ([[DEVICE-42]]), bleibt aber da:

```fuga clean value=0,0,1,0
(MidiIn tasten)
(defisland klang :tick 60 :out [(offen Int :init 0)]
  (let [offen (fold (prev offen 0) (port tasten notes)
                (fn [n e] (match e ((NoteOn _ _) (+ n 1)) ((NoteOff _) (- n 1)))))]
    (send offen -> offen)))
(port klang offen)
;; @ 1 tasten notes (NoteOn 60 0.5)
;; @ 3 tasten notes (NoteOff 60)
```
