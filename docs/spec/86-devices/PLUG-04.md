---
type: rule
id: PLUG-04
title: "Ein Gerät mit einer Nummer"
status: proposed
decisions:
  - "[[ADR-0176]]"
implementation: "keiner: Welche Geräte ein Rechner hat, weiß der Host"
---
# PLUG-04 Ein Gerät mit einer Nummer

> Eine Zahl hinter `:device` zählt die Geräte dieser Art in der Reihenfolge, in der das System sie nennt, ab 0.

Zu #912, Punkt 1 ([[ADR-0176]]). `(Camera cam :device 0)` ist die erste Kamera, die das System nennt, und `:device 1` die zweite; so schreiben es sechs Programme des Korpus. Kommt eine dazu oder geht eine weg, kann dieselbe Nummer eine andere sein. Wer eine bestimmte meint, nennt ihren Namen. Die Quellen von NDI zählen in der Folge ihrer Namen ([[NDI-06]]).

```fuga clean value=true
(Camera cam :device 0)
(ok? cam)
```

Gibt es keines mit dieser Nummer, auch bei `-1` oder `0.5`, ist das Gerät nicht da ([[DEVICE-52]]):

```fuga clean value=false
(Camera cam :device 7)
(ok? cam)
;; @ 0 cam :gone
```

Zwei Nummern sind zwei Geräte, dieselbe zweimal ist `E-GERAET-04` ([[DEVICE-59]]):

```fuga clean value=true
(Camera links :device 0)
(Camera rechts :device 1)
(and (ok? links) (ok? rechts))
```

```fuga finding=E-GERAET-04@1,E-GERAET-04@2
(Camera links :device 0)
(Camera rechts :device 0)
(and (ok? links) (ok? rechts))
```
