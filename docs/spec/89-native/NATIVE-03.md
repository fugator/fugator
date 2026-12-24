---
type: rule
id: NATIVE-03
title: "Beiseitegelegt in `:develop`"
status: decided
source: "kern 4.1 Nr. 9"
implementation: "keiner: Fremden Code rechnet das Modell nicht (Kasten `native-code` in [[89-native]])"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-03 Beiseitegelegt in `:develop`

> In `:develop` wird eine Instanz ohne Snapshot, deren Node verschwindet, nicht sofort freigegeben, sondern beiseitegelegt; kehrt der Node zurück (Rückgängig, Verschieben), läuft sie weiter.

Aus dem Nachtrag vom 02.12.2026 zu `kern.md` 4.1 Nr. 9, wörtlich ([[ADR-0131]], Satz N3). Eine Instanz mit Snapshot lässt sich sichern, bevor sie geht, und wiederherstellen; eine ohne kann nur liegen bleiben. Wie lange und wie viele, gehört zu den Werkzeugen und steht noch nicht fest.

Hier verschwindet `(fluss 1.0)` mit einem Swap und kommt mit dem nächsten zurück:

```fuga clean open=native-code
(defnative fluss [(x Float)] -> Float
  :crate "fugator-test" :symbol "Fluss" :state :opaque)
(fluss 1.0)
;; === swap 3
(defnative fluss [(x Float)] -> Float
  :crate "fugator-test" :symbol "Fluss" :state :opaque)
0.0
;; === swap 5
(defnative fluss [(x Float)] -> Float
  :crate "fugator-test" :symbol "Fluss" :state :opaque)
(fluss 1.0)
```
