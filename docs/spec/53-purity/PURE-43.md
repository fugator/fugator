---
type: rule
id: PURE-43
title: ":pure an defnative"
status: decided
implementation: "noch keine: `defnative` gehört zur offenen Gruppe NJ und ist keine Form des Modells (Kasten `library` in [[20-expressions]])"
decisions:
  - "[[ADR-0080]]"
---
# PURE-43 `:pure` an `defnative`

> An `defnative` ist `:pure` wie am `defop` eine freiwillige, geprüfte Zusage; ohne eigene Angabe liest nativer Code nichts außerhalb seiner Argumente (Schreibweise und Prüfung: NJ).

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „An `defnative` heißt `:pure` dasselbe; ohne eigene Angabe liest nativer Code nichts außerhalb seiner Argumente (Schreibweise und Prüfung: NJ).“, mit der Quelle kern 3 Nr. 2 (Nachtrag vom 03.12.2026, NF Schritt 2). Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der letzte Satz des Nachtrags vom 03.12.2026 zu `kern.md` 3 Nr. 2. „Dasselbe“: eine freiwillige, geprüfte Zusage ([[PURE-40]]). Wie `defnative` geschrieben und geprüft wird, gehört zur offenen Gruppe NJ (kern 10.3); das Modell kennt die Form nicht ([[52-defop]]) und hält an wie an jedem Kopf, den es nicht kennt.

So steht ein nativer Operator mit `:pure` in F32 der Probe, dort als `:pure true`; ohne eine Angabe, was er liest, liest `rausche` nichts außerhalb von `x`:

```fuga open=library
(defnative rausche [(x Float)] -> Float
  :crate "fugator-test" :symbol "rausche"
  :pure true)
(rausche 1.0)
```
