---
type: rule
id: SCORE-24
title: "Derselbe Look noch einmal"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`eval_record` in [[SCORE-17]]"
---
# SCORE-24 Derselbe Look noch einmal

> Mit `:from t` beginnt auch dann ein neuer Clip, wenn der offene `x` hält und seine Zeit an `k` um mindestens eine Millisekunde von `t` abweicht.

Aus dem Dokument des Pakets ([[ADR-0195]]). So steht derselbe Blitz zweimal in der Mitschrift, wenn er zweimal kam; hier beginnt er bei 0 s und bei 2 s:

```fuga clean value=[0],[0],[0|2],[0|2]
(let [n   (+ (prev n -1) 1)
      t   (if (< n 2) n (- n 2))
      log (record (prev log (score Int)) (seconds n) 9 :from (seconds t))]
  (for-each [c (clips log)] (round-int (seconds c.at))))
```

Ohne `:from` ist es ein langer:

```fuga clean value=[0],[0],[0],[0]
(let [n   (+ (prev n -1) 1)
      log (record (prev log (score Int)) (seconds n) 9)]
  (for-each [c (clips log)] (round-int (seconds c.at))))
```

Die Millisekunde ist da, weil eine Zeit aus einem `Float` nicht auf die letzte Stelle stimmt. Die Zeit eines Zustands beginnt mit dem Rest der vorigen ([[STATES-15]]) und weicht hier vom zweiten Tick an um weniger als eine Milliardstel Sekunde ab; es bleibt ein Clip je Zustand:

```fuga clean value=1,1,1,1,1,1,2,2,2,2
(defenum Look (Ruhe) (Blitz))
(Timeline stueck (Marker m 0:01))
(let [k    (playhead stueck)
      look (states (Ruhe) ((Ruhe) (to (Blitz) :after 0.1)))
      log  (record (prev log (score Look)) k look :from (state-time look))]
  (count (clips log)))
```

```fuga clean value=[1|1|2]
(let [s (record (score Int) (seconds 0) 9)
      f (fn [t] (count (clips (record s (seconds 1) 9 :from t))))]
  [(f (seconds 1.0009)) (f (seconds 1.0009995)) (f (seconds 1.001))])
```

Läuft `t` nicht im Schritt mit `k`, beginnt in jedem Tick ein Clip, denn nur so gibt die Mitschrift später dasselbe. Wer das nicht will, lässt `:from` weg:

```fuga clean value=1,2,3,4
(let [n   (+ (prev n -1) 1)
      log (record (prev log (score Int)) (seconds (* 0.5 (float n))) 9 :from (seconds n))]
  (count (clips log)))
```
