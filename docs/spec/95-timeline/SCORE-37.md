---
type: rule
id: SCORE-37
title: "Clips vergleichen"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`equality_of_the_score` in [[SCORE-36]]"
---
# SCORE-37 Clips vergleichen

> `=` gibt es an zwei Clips einer Partitur und an zwei Griffen, wenn es eines an dem gibt, was sie tragen.

Aus dem Dokument des Pakets ([[ADR-0195]]). Verglichen wird jedes Feld, auch die Nummer:

```fuga clean value=[true|false|false|true|false]
(let [c (clip 1 (seconds 0))]
  [(= c (clip 1 (seconds 0))) (= c (clip 1 (seconds 1))) (= c (with c :nr 0))
   (= [(Insert c) (Remove 1)] [(Insert c) (Remove 1)]) (= (Insert c) (Remove 1))])
```

```fuga finding=E-TYP-12@3,E-TYP-12@4
(defrecord Look (hell Float))
(let [c (clip (Look :hell 1.0) (seconds 0))
      a (= c c)
      b (= (Insert c) (Insert c))]
  1)
```
