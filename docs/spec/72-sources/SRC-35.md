---
type: rule
id: SRC-35
title: "Die Maus macht kein Tablett"
status: proposed
decisions:
  - "[[ADR-0168]]"
implementation: "`ok?` in [[DEVICE-44]] und `deliver` in [[72-sources]], das eine Zeile für ein `Pen` auch nimmt, während es weg ist; dann kommt sie von der Maus"
---
# SRC-35 Die Maus macht kein Tablett

> Solange kein Tablett offen ist, bleibt `(ok? g)` an einem `Pen` falsch, auch während die Maus zeichnet.

Punkt 9 der dritten Runde ([[ADR-0168]]). `ok?` sagt, ob der Host das Gerät offen hat ([[DEVICE-44]]), und die Maus ist kein Tablett. So zeigt ein Programm weiter an, dass das Kabel fehlt, auch wenn jemand derweil mit der Maus zeichnet.

```fuga clean value=true,true
(Pen stift)
(ok? stift)
```

```fuga clean value=false,false
(Pen stift)
(ok? stift)
;; @ 0 stift :gone
```

`ready?` und `age` fragen, ob das Gerät schon etwas geliefert hat ([[DEVICE-46]], [[DEVICE-47]]). Ein Strich der Maus ist geliefert ([[SRC-30]]) und zählt dort mit.

Ein `Pen`, das weg ist, liefert darum trotzdem, was die Maus zeichnet; jedes andere Gerät liefert dann nichts ([[DEVICE-52]]). Hier kommt ein Strich in Tick 1 an, und `ok?` bleibt falsch:

```fuga clean value=0,1,0
(Pen stift)
(count (port stift pen))
;; @ 0 stift :gone
;; @ 1 stift pen (Committed (PenStroke :id (StrokeId 1) :curve (curve (list PenSample)) :width 0.008))
```

```fuga clean value=false,false,false
(Pen stift)
(ok? stift)
;; @ 0 stift :gone
;; @ 1 stift pen (Committed (PenStroke :id (StrokeId 1) :curve (curve (list PenSample)) :width 0.008))
```

```fuga clean value=false,true,true
(Pen stift)
(ready? stift)
;; @ 0 stift :gone
;; @ 1 stift pen (Committed (PenStroke :id (StrokeId 1) :curve (curve (list PenSample)) :width 0.008))
```
