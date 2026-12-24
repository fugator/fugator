---
type: rule
id: NATIVE-46
title: "Neustart ohne Snapshot"
status: decided
implementation: "keiner: Fremden Code rechnet das Modell nicht (Kasten `native-code` in [[89-native]])"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-46 Neustart ohne Snapshot

> Nach einem Neustart mit `:resume true` beginnt eine Instanz ohne `:snapshot` neu.

Satz N46 zu W3 ([[ADR-0131]]), eine Ausnahme von [[STORE-23]]: Alles andere in der Island rechnet weiter, als hätte sie nicht angehalten, nur diese Instanz kann es nicht. `check` sagt es vorher ([[NATIVE-47]]). In einer exakten Island gibt es den Fall nicht ([[NATIVE-34]]). Mit `:snapshot` stellt Fugator sie wieder her ([[NATIVE-43]]).

In diesem Programm zählt `n` nach dem Neustart weiter, und `fluss` beginnt neu; `check` sagt es vorher:

```fuga finding=W-NATIV-01@6 open=native-code
(defnative fluss [(x Float)] -> Float
  :crate "fugator-test" :symbol "Fluss" :state :opaque)
(defisland welt :tick 60 :resume true
  :out [(wert Float :init 0.0) (zahl Int :init 0)]
  (let [n (+ (prev n 0) 1)]
    (send (fluss 1.0) -> wert)
    (send n -> zahl)))
(port welt wert)
```
