---
type: rule
id: SCORE-07
title: "Die leere Partitur"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`scan_score`, `type_score` und `eval_score` in [[SCORE-06]]"
---
# SCORE-07 Die leere Partitur

> `(score A)` mit einem Typ `A` ist die leere Partitur vom Typ `(Score A)`.

Aus dem Bau des Pakets ([[ADR-0195]]), wie `(list A)` ([[COLL-05]]). Eine Mitschrift beginnt damit; aus `(score [])` weiß niemand, was sie einmal trägt:

```fuga clean value=0
(defenum Look (Ruhe) (Blitz))
(count (clips (score Look)))
```

```fuga finding=E-TYP-01@1
(let [log (prev log (score []))] (count (clips log)))
```

```fuga clean value=1,2,3
(let [log (edit (prev log (score Int)) [(Insert (clip 1 (seconds 0)))])] (count (clips log)))
```

Sie trägt, was der Typ sagt, und nichts anderes:

```fuga finding=E-TYP-09@1
(edit (score Int) [(Insert (clip true (seconds 0)))])
```
