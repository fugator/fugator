---
type: rule
id: CYCLE-02
title: "Der Kreis geht vor"
status: interpretation
source: "nur der Fehlerkorpus (F01 erwartet allein E-KAUSAL-01, F02 allein E-NAME-01); in `kern.md` steht dazu nichts"
implementation: "in LET-03"
---
# CYCLE-02 Der Kreis geht vor

> Liegt ein Vorwärtsverweis auf einem Kreis, meldet der Prüfer den Kreis und nicht den Vorwärtsverweis.

```fuga finding=E-KAUSAL-01
(let [a (+ b 1)
      b (* a 2)]
  a)
```

Ein Vorwärtsverweis neben einem Kreis wird weiter gemeldet, auch wenn er auf den Kreis zeigt:

```fuga finding=E-KAUSAL-01@2,E-NAME-01@1
(let [w (* c 2)
      a (+ b 1)
      b (* a 2)
      c 5]
  (+ w a))
```

```fuga finding=E-KAUSAL-01@2,E-NAME-01@1
(let [x (+ a 1)
      a (+ b 1)
      b (* a 2)]
  x)
```
