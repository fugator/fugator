---
type: rule
id: SCORE-32
title: "`(Replace n c)`"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`edited` in [[SCORE-29]]"
---
# SCORE-32 `(Replace n c)`

> `(Replace n c)` setzt `c` an die Stelle des Clips mit der Nummer `n`, und die Nummer bleibt.

Karte 4 des Pakets ([[ADR-0195]]). So verschiebt, verlängert und ändert ein Editor einen Clip; den nächsten Griff schickt er an dieselbe Nummer:

```fuga clean value=[[1|2]|[0|1]]
(let [s (score [(clip 1 (seconds 0)) (clip 2 (seconds 5))])
      e (for-each [c (clips s)] (Replace c.nr (with c :nr 9 :at (- (seconds 6) c.at))))]
  (for-each [c (clips (edit s e))] [c.nr c.what]))
```

Alles an dem Clip wird, wie `c` es sagt, auch was `c` nicht nennt:

```fuga clean value=[0.0|0.5]
(let [s (score [(clip 1 (seconds 0) :fade-in (seconds 0.5))])
      f (fn [c] (sum (for-each [d (clips (edit s [(Replace 0 c)]))] (seconds d.fade-in))))]
  [(f (clip 2 (seconds 0))) (f (clip 2 (seconds 0) :fade-in (seconds 0.5)))])
```
