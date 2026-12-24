---
type: rule
id: NATIVE-31
title: "Ohne `:domain :gpu`"
status: decided
implementation: "`native_options` in [[89-native]] liest die Angabe, [[NATIVE-47]] und [[GPU-65]] fragen danach; wo er rechnet, zeigt das Modell nicht (Kasten `native-code` in [[89-native]])"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-31 Ohne `:domain :gpu`

> Ohne `:domain :gpu` rechnet ein mit `defnative` erklärter Operator auf der CPU.

Satz N31 zu P7 ([[ADR-0131]]). `:domain :gpu` sagt, dass er auf der GPU rechnet und sein Zustand dort liegt. Danach richtet sich, was ein Swap ohne Rückfrage verlieren darf ([[NATIVE-45]]) und ob `check` vor einem Neustart warnt ([[NATIVE-47]]), und in einer exakten Island ist sein Zustand `E-EXAKT-01` ([[GPU-32]], [[GPU-65]]), auch mit `:snapshot` und `:deterministic`. Er steht auch mit der Angabe in keinem GPU-Körper ([[GPU-35]]).

```fuga clean open=native-code size=2x1
(defnative glaette [(t (Texture Float))] -> (Texture Float)
  :crate "fugator-test" :symbol "glaette" :domain :gpu)
(glaette (generate (rel 1.0) (fn [p] 1.0)))
```
