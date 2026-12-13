---
type: rule
id: PURE-18
title: ":pure erlaubt Lesen und Scheitern"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "noch keine: Das Modell hält an jedem `defop` mit einer Angabe an (Kasten `options` in [[52-defop]])"
---
# PURE-18 `:pure` erlaubt Lesen und Scheitern

> `:pure` erlaubt Lesen und Scheitern: `(defop frisch [] -> Bool :pure (entered?))` ist gültig, `(defop f [(x Int)] -> Int :pure x)` mit `(f 1)` ergibt 1.

Der dritte Satz von Z10 ([[ADR-0042]]). Rein heißt ohne Zustand und ohne Wirkung ([[PURE-05]]); Lesen macht nicht unrein (kern 3 Nr. 1, Nachtrag vom 03.12.2026), und „kann scheitern“ ist in `kern.md` 9.4 eine eigene Eigenschaft ohne Zusage am `defop`.

Beide Programme des Satzes sind gültig; das erste ergibt true, false, false, false ([[DEFOP-17]]), das zweite 1. Das Modell hält an jedem `defop` mit einer Angabe an:

```fuga clean open=options
(defop frisch [] -> Bool :pure (entered?))
(frisch)
```

```fuga clean open=options
(defop f [(x Int)] -> Int :pure x)
(f 1)
```

`at!` scheitert, wenn es den Platz nicht gibt; auch das erlaubt `:pure`:

```fuga clean open=options
(defop erstes [(xs (List Int))] -> Int :pure (at! xs 0))
(erstes (list 1 2))
```
