---
type: rule
id: PLUG-06
title: "Dieselbe Note auf zwei Instrumenten"
status: proposed
decisions:
  - "[[ADR-0176]]"
implementation: "keiner: Von welchem Instrument eine Nachricht kommt, weiß der Host"
---
# PLUG-06 Dieselbe Note auf zwei Instrumenten

> Steht eine Deklaration `MidiIn` für mehrere Instrumente, ist dieselbe Note auf zweien davon zweimal gehalten, und jede endet für sich.

Zu #912, Punkt 6 ([[ADR-0176]]). Ein `MidiIn` ohne `:device` steht für alle Instrumente des Rechners ([[DEVICE-26]]). Drücken zwei Leute dieselbe Taste, kommen zwei `NoteOn` und später zwei `NoteOff` mit derselben Nummer. Wer mitzählt, was klingt, zählt also richtig, wenn er je `NoteOn` eins dazu und je `NoteOff` eins weg nimmt:

```fuga clean value=0,0,2,1,0
(MidiIn tasten)
(defisland zaehler :tick 60
  :in  [(notes (Events NoteEvent) :from tasten)]
  :out [(klingen Int :init 0)]
  (let [n (fold (prev n 0) notes
            (fn [n e] (match e ((NoteOn _ _) (+ n 1)) ((NoteOff _) (- n 1)))))]
    (send n -> klingen)))
(port zaehler klingen)
;; @ 0 tasten notes (NoteOn 60 0.5)
;; @ 1 tasten notes (NoteOn 60 0.8)
;; @ 2 tasten notes (NoteOff 60)
;; @ 4 tasten notes (NoteOff 60)
```

Zieht jemand eines der beiden ab, liefert `tasten` für die Note darauf ein `NoteOff` ([[DEVICE-42]]), und die auf dem anderen klingt weiter.

Eine Zeile des Drehbuchs nennt kein Instrument. Für `;; @ 2 tasten :gone` gelten darum alle Noten als die eines einzigen, und dort ist eine Note gehalten oder nicht ([[DEVICE-42]]): Aus zwei `NoteOn 60` wird ein `NoteOff`. Am Rechner kommen von zwei Instrumenten zwei.
