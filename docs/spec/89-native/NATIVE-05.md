---
type: rule
id: NATIVE-05
title: "Zustand als Wert bleibt heil"
status: decided
source: "kern 4.1 Nr. 9"
implementation: "keiner: Fremden Code rechnet das Modell nicht (Kasten `native-code` in [[89-native]])"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-05 Zustand als Wert bleibt heil

> Zustand als Wert (der Operator bekommt den alten und gibt den neuen zurück) bleibt heil.

Aus dem zweiten Nachtrag zu `kern.md` 4.1 Nr. 9, wörtlich ([[ADR-0131]], Satz N5). Das `prev` steht dann in Fuga, und der Operator selbst merkt sich nichts; bricht er ab, hält die Zelle den alten Wert. So geschrieben betrifft ihn keine Regel über Instanzen: Er ist rein ([[NATIVE-36]]), und ein `:snapshot` braucht er nirgends. Hier steht er in einer exakten Island, und der Prüfer meldet nichts:

```fuga clean open=native-code
(defnative schritt [(z Float) (x Float)] -> Float
  :crate "fugator-test" :symbol "schritt" :deterministic)
(defisland welt :tick 60 :replicate :exact
  :out [(wert Float :init 0.0)]
  (let [z (schritt (prev z 0.0) 1.0)]
    (send z -> wert)))
(port welt wert)
```
