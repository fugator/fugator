---
type: rule
id: INCR-05
title: "Herausgezogen wird ein Name ein Argument"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 13"
implementation: "kein eigener Code: Es folgt aus [[INCR-01]] und [[INCR-03]]"
---
# INCR-05 Herausgezogen wird ein Name ein Argument

> Wer einen Teil in einen Operator herauszieht, macht aus einem Namen, den nur ein Zweig braucht, ein Argument, das immer gebraucht wird.

Der letzte Satz von kern 7 Nr. 13, wörtlich ([[ADR-0085]]). Im `let` braucht nur der Zweig, der nicht läuft, `x`:

```fuga clean value=0.0,0.0,0.0,0.0
(let [x (raise "x")]
  (if false x 0.0))
```

Herausgezogen in einen Operator wird `x` ein Argument und immer gerechnet; scheitert es, läuft er nicht ([[FAIL-03]]):

```fuga clean value=_
(defop wahl [(x Float) (c Bool)] -> Float
  (if c x 0.0))
(wahl (raise "x") false)
```
