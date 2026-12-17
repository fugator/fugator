---
type: rule
id: PURE-50
title: "An der Signatur steht nichts vom Lesen"
status: decided
implementation: "kein eigener Code: Die Signatur eines `defop` hat Parameter und Ergebnistyp ([[DEFOP-01]]); was er liest, leitet der Prüfer ab ([[DEFOP-17]])"
decisions:
  - "[[ADR-0080]]"
---
# PURE-50 An der Signatur steht nichts vom Lesen

> Was ein Operator lesen darf und liest, steht nicht an seiner Signatur.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „An der Signatur steht davon nichts.“, mit der Quelle kern 3 Nr. 8 (NF Schritt 2, 03.12.2026). Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der Satz nach [[PURE-49]] in `kern.md` 3 Nr. 8; „davon“ ist, was ein Operator lesen darf. Was er liest, leitet der Compiler ab ([[PURE-51]]).

`frisch` liest `(entered?)`, `nie` liest nichts, und ihre Signaturen unterscheiden sich darin nicht:

```fuga clean value=true,false
(defop frisch [] -> Bool (entered?))
(defop nie [] -> Bool false)
(if (nie) false (frisch))
```

Eine Angabe dafür gibt es nicht: Ein Wort wie `:liest` an dieser Stelle ist keine der Angaben aus `kern.md` 2 Nr. 2, und welchen Befund es bekommt, sagt der Satz nicht (wie in [[PURE-41]]). Es ist E-FORM-03 ([[DEFOP-21]], [[ADR-0068]]):

```fuga finding=E-FORM-03@1
(defop frisch [] -> Bool :liest (entered?))
(frisch)
```
