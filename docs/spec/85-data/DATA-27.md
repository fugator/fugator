---
type: rule
id: DATA-27
title: "`at` mit einer Randregel"
status: decided
decisions:
  - "[[ADR-0112]]"
implementation: "`EDGE_PLACES` und `eval_at` in [[DATA-26]]"
---
# DATA-27 `at` mit einer Randregel

> Mit `:edge :clamp` nimmt `at` für einen Platz, den es nicht gibt, den nächsten, den es gibt, und mit `:edge :wrap` zählt es im Kreis.

Satz N42 zu W2 ([[ADR-0112]]): Der Typ hängt nicht an der Angabe, `at` gibt auch hier eine `Option`.

```fuga clean value=20
(or-else (at [10 20 30] 4 :edge :wrap) 0)
```

```fuga clean value=30
(or-else (at [10 20 30] -1 :edge :wrap) 0)
```

```fuga clean value=30
(or-else (at [10 20 30] 7 :edge :clamp) 0)
```

```fuga clean value=10
(or-else (at [10 20 30] -2 :edge :clamp) 0)
```

```fuga clean value=20
(or-else (at [10 20 30] 1 :edge :clamp) 0)
```

```fuga finding=E-TYP-09@1
(+ (at [10 20 30] 4 :edge :wrap) 1)
```
