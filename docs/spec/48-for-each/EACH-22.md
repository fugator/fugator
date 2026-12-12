---
type: rule
id: EACH-22
title: "Jeder andere Typ hinter :key ist ein Fehler"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "noch keine: Typen prüft das Modell nicht (Kasten `signatures` in [[20-expressions]]); `a_key` in [[EACH-20]] hält an jedem Schlüssel an, der kein `Int` ist"
---
# EACH-22 Jeder andere Typ hinter `:key` ist ein Fehler

> Jeder andere Typ hinter `:key` ist `E-TYP-02`, auch `Bool`, `Keyword`, `Float` (F15) und Records.

Der zweite Satz von Z3 ([[ADR-0052]]). `E-TYP-02` gibt der Prüfer der Typen, und den hat das Modell nicht; es hält an, wo der Schlüssel kein `Int` ist:

```fuga clean open=signatures
(for-each [x [true false] :key x]
  (prev x false))
```

```fuga clean open=signatures
(for-each [x [1.5 2.5] :key x]
  (prev x 0.0))
```

Keywords und Records als Werte kennt das Modell nicht (Kasten `values` in [[20-expressions]], Kasten `records` in [[56-records]]).
