---
type: rule
id: NATIVE-44
title: "Ein anderer Operator nach dem Swap"
status: decided
implementation: "keiner: Fremden Code rechnet das Modell nicht (Kasten `native-code` in [[89-native]])"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-44 Ein anderer Operator nach dem Swap

> Hat der Aufruf nach einem Swap einen anderen Operator oder anderen Code, beginnt seine Instanz neu.

Satz N44 zu P9 ([[ADR-0131]]). [[SWAP-06]] ordnet eine Instanz auch dann zu, „wenn der Operator anders heißt“; bei einem `defop` finden dann die Zellen darin ihren Platz. Den Speicher eines anderen nativen Operators kann ein Code nicht lesen. Heißt der Operator aber nur anders und nennt seine Definition denselben Code, ist es derselbe Operator; dann gilt [[SWAP-06]] wie sonst, und die Instanz läuft weiter. War die Instanz nicht flüchtig ([[NATIVE-45]]), braucht der Swap dafür eine Bestätigung ([[SWAP-12]]).

„Anderer Code“ ist ein anderer Text hinter `:crate`, `:symbol`, `:wasm` oder `:export` und eine andere Version desselben. Rust tauscht Fugator nur mit einem Neustart, WASM auch im Lauf (E19 Regel 14).

Hier beginnt die Instanz mit dem Swap neu, obwohl der Aufruf derselbe ist, denn ihr Code ist ein anderer:

```fuga clean open=native-code
(defnative fluss [(x Float)] -> Float
  :crate "fugator-test" :symbol "Fluss" :state :opaque)
(fluss 1.0)
;; === swap 3
(defnative fluss [(x Float)] -> Float
  :crate "fugator-test" :symbol "Fluss2" :state :opaque)
(fluss 1.0)
```

Hier heißt der Operator nach dem Swap `strom`, und sein Code ist derselbe; die Instanz läuft weiter:

```fuga clean open=native-code
(defnative fluss [(x Float)] -> Float
  :crate "fugator-test" :symbol "Fluss" :state :opaque)
(fluss 1.0)
;; === swap 3
(defnative strom [(x Float)] -> Float
  :crate "fugator-test" :symbol "Fluss" :state :opaque)
(strom 1.0)
```
