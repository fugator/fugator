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

> Steht der Name einer Form allein als Wert, ist das `E-FORM-03` in seiner Zeile; dasselbe gilt für Wörter, die nur in einer Form etwas heißen, wie `state-time`, und für solche, die einen Namen nehmen, wie er dasteht, wie `port`.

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

```fuga finding=E-FORM-03@1,E-FORM-03@2
(let [f back-to
      g to]
  1)
```

```fuga finding=E-FORM-03@1
(let [f frame] 1)
```

Ein Feld hat er so wenig:

```fuga finding=E-FORM-03@1
(let [f cond.x] 1)
```

Eine Deklaration wie `DmxOut` ist keine Form; was ihr bloßer Name ist, sagt kein Satz, und das Modell hält an:

```fuga clean open=library
(let [f DmxOut] 1)
```

Der `fn`, der die Form schreibt, geht:

```fuga clean value=1
(let [f (fn [a b c] (if a b c))] (f true 1 2))
```

Bindet ein `let` das Wort, meint es dessen Wert; bei einer Kernform ist das `E-NAME-04` ([[LET-10]], [[LET-11]]):

```fuga clean value=2
(let [port 1 g (fn [x] (+ x port))] (g 1))
```
