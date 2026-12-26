---
type: rule
id: FALLBACK-18
title: "Eine Note, deren Bedingung sich nicht rechnen lässt"
status: proposed
decisions:
  - "[[ADR-0176]]"
implementation: "keiner: Wann eine Note endet, sagt der Host dem Instrument; das Modell gibt nur, dass der Ausdruck in dem Tick keinen Wert hat"
---
# FALLBACK-18 Eine Note, deren Bedingung sich nicht rechnen lässt

> Lässt sich nicht rechnen, ob ein `send` an der Reihe ist, fehlt ihm der Wert, und [[FALLBACK-13]] gilt.

Zu #912, Punkt 5 ([[ADR-0176]]). Eine Note, die ein `NoteOn` begann, klingt, bis ein `NoteOff` kommt. [[FALLBACK-13]] beendet sie, wenn dem `send` eine Sekunde lang der Wert fehlt. Fällt statt der Nachricht die Bedingung davor aus, etwa weil ein Regler nichts liefert, kommt das `NoteOff` ebenso wenig, und der Ton hinge.

```fuga finding=W-HINWEIS-30@2 value=(),_,_
(MidiOut synth :device "K3")
(let [n (+ (prev n 0) 1) pegel (if (= n 1) 1.0 (raise "kaputt"))]
  (when (> pegel 0.5) (send (NoteOn 60 0.5) -> synth)))
```

Von Hand: Der Ton beginnt in Tick 0. Danach lässt sich in keinem Tick sagen, ob `(> pegel 0.5)` gilt, und eine Sekunde nach Tick 0 endet der Ton. Ist die Bedingung falsch, fehlt nichts, und eine lange Note klingt weiter:

```fuga clean value=(),(),()
(MidiOut synth :device "K3")
(let [n (+ (prev n 0) 1)]
  (when (= n 1) (send (NoteOn 60 0.5) -> synth)))
```
