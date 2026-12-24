---
type: rule
id: PURE-43
title: ":pure an defnative"
status: decided
implementation: "die Prüfung [[NATIVE-35]]; dass ein `defnative` nichts liest, [[NATIVE-39]]"
decisions:
  - "[[ADR-0080]]"
---
# PURE-43 `:pure` an `defnative`

> An `defnative` ist `:pure` wie am `defop` eine freiwillige, geprüfte Zusage; ohne eigene Angabe liest nativer Code nichts außerhalb seiner Argumente (Schreibweise und Prüfung: NJ).

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „An `defnative` heißt `:pure` dasselbe; ohne eigene Angabe liest nativer Code nichts außerhalb seiner Argumente (Schreibweise und Prüfung: NJ).“, mit der Quelle kern 3 Nr. 2 (Nachtrag vom 03.12.2026, NF Schritt 2). Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der letzte Satz des Nachtrags vom 03.12.2026 zu `kern.md` 3 Nr. 2. „Dasselbe“: eine freiwillige, geprüfte Zusage ([[PURE-40]]). Wie `defnative` geschrieben und geprüft wird, ließ der Satz der Gruppe NJ (kern 10.3); das sagt jetzt [[89-native]]: `:pure` steht ohne Wert ([[NATIVE-25]]), und geprüft wird es gegen die anderen Angaben ([[NATIVE-35]]).

So steht ein nativer Operator mit `:pure` in F32 der Probe; `rausche` liest nichts außerhalb von `x`:

```fuga clean open=native-code
(defnative rausche [(x Float)] -> Float
  :crate "fugator-test" :symbol "rausche"
  :pure)
(rausche 1.0)
```
