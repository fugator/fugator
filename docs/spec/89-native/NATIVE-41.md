---
type: rule
id: NATIVE-41
title: "Wie eine Zelle"
status: decided
implementation: "keiner: Fremden Code rechnet das Modell nicht (Kasten `native-code` in [[89-native]])"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-41 Wie eine Zelle

> Eine Instanz entsteht, läuft, friert ein und verschwindet wie eine Zelle an ihrer Stelle.

Satz N41 zu Z6 ([[ADR-0131]]). Sie entsteht, wenn der Aufruf zum ersten Mal läuft, rechnet in jedem Tick ihres Kontexts, auch wenn sich kein Argument ändert ([[INCR-24]]), bleibt liegen, solange ihr Zweig nicht läuft ([[PREV-03]]), und geht mit dem Element, zu dem sie gehört ([[EACH-13]]).

Hier hat jedes Element seine Instanz; im dritten Tick kommt eine dazu, im sechsten geht eine:

```fuga clean open=native-code
(defnative fluss [(x Float)] -> Float
  :crate "fugator-test" :symbol "Fluss" :state :opaque)
(let [t (+ (prev t 0) 1)]
  (for-each [k (if (< t 3) [1] (if (< t 6) [1 2] [2])) :key k] (fluss 1.0)))
```
