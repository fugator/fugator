---
type: rule
id: PURE-53
title: "Was gelesen wird, steht im Tick fest"
status: proposed
source: "kern 3 Nr. 8 (NF Schritt 2, 03.12.2026)"
implementation: "kein eigener Code: Das Bit eines Kontexts schreibt der Zweig, bevor er läuft, und im Tick ändert es sich nicht mehr ([[ENTER-04]]); anderes, was gelesen werden kann, kennt das Modell nicht"
---
# PURE-53 Was gelesen wird, steht im Tick fest

> Was Fuga-Code liest, steht im Tick fest und hat immer einen Wert.

Aus `kern.md` 3 Nr. 8. Für `(entered?)` heißt das: Wie oft und wie es im selben Kontext gelesen wird, direkt oder über einen Operator, ändert nichts an seinem Wert in diesem Tick.

Direkt und über `frisch` gelesen ist es im ersten Tick beide Male true, danach beide Male false:

```fuga clean value=2,0,0
(defop frisch [] -> Bool (entered?))
(let [a (if (entered?) 1 0)
      b (if (frisch) 1 0)]
  (+ a b))
```
