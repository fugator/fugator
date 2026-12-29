---
type: rule
id: FALLBACK-21
title: "Eine Note hinter einem Schritt, der auf etwas Kaputtes wartet"
status: decided
decisions:
  - "[[ADR-0192]]"
implementation: "keiner: Wann eine Note endet, sagt der Host dem Instrument; das Modell gibt nur, dass der Ablauf an dem Schritt steht"
---
# FALLBACK-21 Eine Note hinter einem Schritt, der auf etwas Kaputtes wartet

> Wartet ein Ablauf an einem Schritt, den in einem Tick nur etwas beenden könnte, das keinen Wert hat, fehlt jedem `send` hinter diesem Schritt der Wert, und [[FALLBACK-13]] gilt.

Zu #1134, Karte „Soll ein Ton enden, dessen Ablauf an einer kaputten Stelle wartet?“, Johannes am 29.12.2026: „A: Ja, nach einer Sekunde“ ([[ADR-0192]]). Ein Schritt ohne Wert endet nicht ([[STEP-57]]), also kommt das `NoteOff` dahinter nicht, und der Ton hinge. Wie hinter einem `when`, das sich nicht rechnen lässt ([[FALLBACK-18]]), endet er nach einer Sekunde:

```fuga finding=W-HINWEIS-30@4 value=(),(),()
(MidiOut orgel :device "K3")
(sequence
  (send (NoteOn 60 0.5) -> orgel)
  (wait-for (> (raise "kaputt") 2.0))
  (send (NoteOff 60) -> orgel))
```

Von Hand: Der Ton beginnt in Tick 0, und von da an lässt sich nicht sagen, ob der Schritt endet. Eine Sekunde nach Tick 0 endet der Ton. Der Ablauf wartet weiter: Lässt sich die Bedingung wieder rechnen und gilt, geht er weiter.

Hat der Schritt eine Frist, deren Zeit einen Wert hat, dann kann sie ihn beenden. Nichts fehlt, und der Ton klingt, bis das `NoteOff` kommt, auch wenn das länger als eine Sekunde dauert:

```fuga finding=W-HINWEIS-30@4 value=(),(),(),()
(MidiOut orgel :device "K3")
(sequence
  (send (NoteOn 60 0.5) -> orgel)
  (let [weg (wait-for (> (raise "kaputt") 2.0) :timeout 0.05)]
    (send (NoteOff 60) -> orgel)))
```

Was die beiden senden, je Tick:

```pycon
>>> def gesendet(schritt):
...     text = f'''(MidiOut orgel :device "K3")
...       (sequence (send (NoteOn 60 0.5) -> orgel) (let [weg {schritt}] (send (NoteOff 60) -> orgel)))'''
...     return [[show_value(value) for _, value, _ in effects] for _, effects in run_ticks(read(text), 4)]
>>> gesendet('(wait-for (if (> (raise "kaputt") 2.0) (Some 1) (None)))')
[['(NoteOn 60 0.5)'], [], [], []]
>>> gesendet('(wait-for (> (raise "kaputt") 2.0) :timeout 0.05)')
[['(NoteOn 60 0.5)'], [], [], ['(NoteOff 60)']]
```

Ist nichts kaputt, fehlt auch nichts. Ein `(stay 1)` endet nie, und dieser Ton klingt weiter, wie ihn jemand geschrieben hat; dass das `NoteOff` nie kommt, sagt schon der Hinweis:

```fuga finding=W-HINWEIS-27@5 value=1,1,1
(MidiOut orgel :device "K3")
(sequence
  (send (NoteOn 60 0.5) -> orgel)
  (stay 1)
  (send (NoteOff 60) -> orgel))
```

Ebenso umgekehrt: Fehlt nur die Zeit, und die Bedingung lässt sich rechnen, wartet der Ablauf auf sie wie sonst, und der Ton klingt. Ein `wait`, dessen Zeit fehlt, hat nichts anderes, was ihn beendet; dort endet der Ton nach einer Sekunde.
