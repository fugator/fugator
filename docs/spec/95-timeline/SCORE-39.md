---
type: rule
id: SCORE-39
title: "Was an einer Partitur klein ist"
status: decided
decisions:
  - "[[ADR-0195]]"
---
# SCORE-39 Was an einer Partitur klein ist

> `score-at`, `play` und `record` sind klein, `score`, `clips` und `edit` nicht.

Aus dem Dokument des Pakets ([[ADR-0195]]), wie `anim-at` ([[INCR-42]]): Eine Partitur ist dazu da, dass man sie in jedem Tick liest und an ihr schreibt; `check` gibt dafür keinen Hinweis ([[INCR-28]]). Wie die Engine das schnell macht, sagt die Regel nicht.

```fuga clean value=1.0,1.0
(let [start (prev start now)
      log   (record (prev log (score Int)) (- now start) 1)]
  (play log (- now start) (fn [x t] (float x)) :else 0.0))
```

```fuga clean value=1,1
(let [start (prev start now)
      log   (record (prev log (score Int)) (- now start) 1)]
  (match (score-at log (- now start)) ((Some c) c.what) (_ 0)))
```

Was die Funktion am `play` rechnet, zählt für sich ([[INCR-18]]); der Hinweis steht an ihr:

```fuga finding=W-KOSTEN-02@4,W-KOSTEN-02@5
(let [start (prev start now) s (score [(clip 1.0 (seconds 0))])]
  (play s (- now start)
    (fn [x t]
      (fold x
        [1.0 (seconds now)] (fn [a b] (+ a b)))) :else 0.0))
```

Wer eine Partitur in jedem Tick aufzählt, bearbeitet oder neu baut, bekommt ihn auch:

```fuga finding=W-KOSTEN-02@3,W-KOSTEN-02@3,W-KOSTEN-02@4,W-KOSTEN-02@4,W-KOSTEN-02@5
(let [start (prev start now)
      log (record (prev log (score Float)) (- now start) (seconds now))
      a (score [(clip (seconds now) (seconds 0))])
      b (count (clips log))
      c (edit log [(Remove 0)])]
  1)
```

## Modell

```python
LOOPS.extend(('score', 'clips', 'edit'))
```
