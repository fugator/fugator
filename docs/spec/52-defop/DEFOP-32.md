---
type: rule
id: DEFOP-32
title: "Andere Formen stehen nicht in der Kette"
status: decided
source: "kern 1.2 (K2)"
decisions:
  - "[[ADR-0063]]"
implementation: "`piped` in [[DEFOP-31]]; den Befund gibt [[FORM-01]]"
---
# DEFOP-32 Andere Formen stehen nicht in der Kette

> Andere Formen stehen nicht in der Kette.

Z1.27 ([[ADR-0063]]), der dritte Satz von K2. „Andere“ heißt: andere als ein Aufruf und `for-each` ([[DEFOP-31]]). Ein `if` in der Kette ist anders geschrieben, als K2 es zeigt (`E-FORM-03`, [[FORM-01]]):

```fuga finding=E-FORM-03@1
(|> true (if 1 2))
```

Ebenso ein `let` und der Kopf einer Umschreibung wie `when`:

```fuga finding=E-FORM-03@1
(|> 1 (let [a 2]))
```

```fuga finding=E-FORM-03@1
(|> true (when (nothing)))
```

Auch keine Definition. Sie gilt dort nicht, und was in ihr steht, liest der Prüfer nicht ([[FIND-10]]):

```fuga finding=E-FORM-03@2
(let [x 1.0]
  (|> x (defop f [(y Float)] -> Float (not y))))
```

```fuga finding=E-FORM-03@2
(defop g [(x (Texture Float))] -> Float
  (|> 1.0 (defnative f [(y Float)] -> Float :crate "a" :symbol "f")))
1
```

Bindet ein `let` den Namen `when`, ist er dort keine Form mehr ([[LET-11]]), und das Glied ist ein Aufruf seines Werts; der Wert ist 2:

```fuga clean value=2
(let [when (fn [x] (+ x 1))]
  (|> 1 (when)))
```
