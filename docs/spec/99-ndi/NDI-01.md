---
type: rule
id: NDI-01
title: "Was NdiIn liefert"
status: decided
decisions:
  - "[[ADR-0204]]"
implementation: "`MORE_DEVICES` in [[86-devices]]"
---
# NDI-01 Was NdiIn liefert

> Ein Gerät der Art `NdiIn` hat einen Ausgang `image` vom Typ `(Texture Color)`.

Satz N1 zu F1 und W1 ([[ADR-0204]]), wie an einer Kamera ([[DEVICE-34]]). NDI schickt Bilder über das Netzwerk von einem Programm zum anderen; hier kommt das der Regie an und geht gleich weiter:

```fuga clean value=() size=2x1
(NdiIn regie :size [2 1])
(output main (port regie image))
```

Gelesen wird es wie jedes Gerät ([[SRC-02]]), und `ok?`, `ready?` und `age` gelten auch hier ([[DEVICE-44]] bis [[DEVICE-48]]):

```fuga clean value=[true|false],[true|true],[false|true]
(NdiIn regie :size [1 1])
[(ok? regie) (ready? regie)]
;; @ 1 regie image (generate (pixels 1 1) (fn [p] (rgb 1.0 0.0 0.0)))
;; @ 2 regie :gone
```

Fällt die Quelle aus, bleibt ihr letztes Bild stehen ([[DEVICE-40]]). Einen anderen Ausgang hat das Gerät nicht, auch keinen für Ton:

```fuga finding=E-PORT-03@2
(NdiIn regie)
(port regie audio)
```
