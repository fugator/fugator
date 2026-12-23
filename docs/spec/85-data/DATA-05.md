---
type: rule
id: DATA-05
title: "Ein anderer Vektor statt eines Namens"
status: decided
decisions:
  - "[[ADR-0112]]"
diagnostic: E-FORM-03
implementation: "`let_parts` in [[LET-01]], `fn_parts` in [[FN-01]] und `each_parts` in [[48-for-each]] nehmen als Binder nur einen Namen oder `_`; ein Vektor nach [[DATA-04]] ist dort schon einer"
---
# DATA-05 Ein anderer Vektor statt eines Namens

> Ein anderer Vektor an einer dieser Stellen ist `E-FORM-03`.

Satz N27 zu Karte 2 ([[ADR-0112]], Wortlaut aus Nachtrag 2): genau zwei Teile, jeder ein Name oder `_`.

```fuga finding=E-FORM-03@1
(let [[a b c] (pair 1 2)] a)
```

```fuga finding=E-FORM-03@1
(let [[a [b c]] (pair 1 (pair 2 3))] a)
```

```fuga finding=E-FORM-03@1
(let [f (fn [[a]] a)] 1)
```

```fuga finding=E-FORM-03@1
(for-each [[a 1] [(pair 1 2)]] a)
```

Hinter `:index` steht ein einzelner Name ([[EACH-09]]); der Satz nennt die Stelle nicht, und ein Vektor dort bleibt `E-FORM-03`:

```fuga finding=E-FORM-03@1
(for-each [x [1 2] :index [a b]] x)
```

```fuga clean value=1
(let [[a b] (pair 1 2)] a)
```
