---
type: rule
id: NATIVE-43
title: "Aus einem Snapshot"
status: decided
implementation: "keiner: Fremden Code rechnet das Modell nicht (Kasten `native-code` in [[89-native]])"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-43 Aus einem Snapshot

> Eine Instanz eines Operators mit `:deterministic`, die aus einem Snapshot wiederhergestellt ist, gibt auf dieselben Eingaben dieselben Werte wie die, von der er stammt.

Satz N43 zu P7 ([[ADR-0131]]). So prüft [[AN-01]] die Angabe `:snapshot`: sichern, wiederherstellen, beide weiterrechnen lassen und vergleichen. Ein Snapshot nennt Operator und Version (E18 Regel 6).

```fuga clean open=native-code
(defnative fluss [(x Float)] -> Float
  :crate "fugator-test" :symbol "Fluss" :state :opaque :snapshot :deterministic)
(defisland welt :tick 60 :resume true
  :out [(wert Float :init 0.0)]
  (send (fluss 1.0) -> wert))
(port welt wert)
```
