---
type: rule
id: PORT-36
title: "Ein Ausgang geht der Deklaration vor"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`island_target` in [[61-ports]] nimmt einen eigenen Ausgang als Ziel, bevor es nach einer Deklaration fragt"
---
# PORT-36 Ein Ausgang geht der Deklaration vor

> Heißen ein Ausgang einer Island und eine Deklaration gleich, meint ein `send` im Körper der Island den Ausgang.

N34 zu F10, Karte 10 ([[ADR-0073]]).

Das Beispiel von [[NR-58]]; an `(Http wetter)` hält das Modell an, bis es Deklarationen kennt (NK). Dann ergibt es 0, 1, 1, 1:

```fuga clean open=library
(Http wetter)
(defisland welt :tick 60 :out [(wetter Int :init 0)] (send 1 -> wetter))
(port welt wetter)
```

Ohne die Deklaration:

```fuga clean value=0,1,1,1
(defisland welt :tick 60 :out [(wetter Int :init 0)] (send 1 -> wetter))
(port welt wetter)
```
