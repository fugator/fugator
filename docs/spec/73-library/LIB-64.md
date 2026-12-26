---
type: rule
id: LIB-64
title: "Der bloße Name einer Form ist ein Fehler"
status: proposed
decisions:
  - "[[ADR-0176]]"
diagnostic: E-FORM-03
implementation: "`fits_nowhere` in [[73-library]]"
---
# LIB-64 Der bloße Name einer Form ist ein Fehler

> Steht der Name einer Form, eines Worts, das zu einer gehört, oder eines Worts, das einen Namen nimmt, wie er dasteht, allein als Wert, ist das `E-FORM-03` in seiner Zeile.

Antwort 1 auf [[NR-248]] ([[ADR-0176]]). Der bloße Name eines Operators steht für den `fn`, der ihn aufruft ([[FN-05]]). Zu einer Form gibt es keinen solchen `fn`: `if` rechnet nur einen Zweig, `state-time` heißt nur in `states` etwas, und `port` nimmt einen Namen aus dem Text. Es ist derselbe Fehler wie bei jeder anderen falschen Schreibweise ([[FORM-01]]):

```fuga finding=E-FORM-03@1
(let [f if] 1)
```

```fuga finding=E-FORM-03@2
(let [x 2
      f cond]
  x)
```

```fuga finding=E-FORM-03@1
(sort-by [3 1 2] port)
```

```fuga finding=E-FORM-03@1
(let [f state-time] 1)
```

Ein Feld hat er so wenig:

```fuga finding=E-FORM-03@1
(let [f cond.x] 1)
```

Der `fn`, der die Form schreibt, geht:

```fuga clean value=1
(let [f (fn [a b c] (if a b c))] (f true 1 2))
```

Bindet ein `let` das Wort, meint es dessen Wert; bei einer Kernform ist das `E-NAME-04` ([[LET-10]], [[LET-11]]):

```fuga clean value=2
(let [port 1 g (fn [x] (+ x port))] (g 1))
```
