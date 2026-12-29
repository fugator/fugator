---
type: rule
id: SCORE-21
title: "Ein neuer Clip"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`eval_record` in [[SCORE-17]]"
---
# SCORE-21 Ein neuer Clip

> Sonst beginnt in `(record s k x)` an `k` ein neuer offener Clip mit `x` unter der nächsten freien Nummer.

Aus dem Dokument des Pakets ([[ADR-0195]]). Eine Show schreibt sich mit: `Ruhe` von 0 s an, `(Welle 0.5)` von 1 s an, `Blitz` von 3 s an und offen. Gezeigt sind Nummer, Anfang und Ende, -1 für keines:

```fuga clean value=[[0|0|-1]],[[0|0|1]|[1|1|-1]],[[0|0|1]|[1|1|-1]],[[0|0|1]|[1|1|3]|[2|3|-1]],[[0|0|1]|[1|1|3]|[2|3|-1]]
(defenum Look (Ruhe) (Welle (tempo Float)) (Blitz))
(let [n    (+ (prev n -1) 1)
      look (if (< n 1) (Ruhe) (if (< n 3) (Welle 0.5) (Blitz)))
      log  (record (prev log (score Look)) (seconds n) look)]
  (for-each [c (clips log)]
    [c.nr (round-int (seconds c.at)) (match c.until ((Some u) (round-int (seconds u))) (_ -1))]))
```

Ist der späteste Clip schon zu Ende, beginnt auch mit demselben `x` ein neuer:

```fuga clean value=[[1|0]|[1|3]]
(let [s (score [(clip 1 (seconds 0) :until (Some (seconds 2)))])]
  (for-each [c (clips (record s (seconds 3) 1))] [c.what (round-int (seconds c.at))]))
```

Ohne `:from` beginnt seine Zeit bei 0, und Blenden hat er keine ([[SCORE-23]]):

```fuga clean value=[true|true|true]
(let [c (or-else (first (clips (record (score Int) (seconds 3) 1))) (clip 9 (seconds 0)))]
  [(= c.from (seconds 0)) (= c.fade-in (seconds 0)) (= c.fade-out (seconds 0))])
```

Gespielt gibt die Mitschrift, was live lief: links die Show, rechts die Partitur an derselben Stelle.

```fuga clean value=[0.25|0.25],[1.0|1.0],[0.5|0.5],[1.0|1.0],[0.0|0.0]
(defenum Look (Ruhe) (Welle (tempo Float)) (Blitz))
(defop spiel [(l Look) (t Duration)] -> Float
  (match l ((Ruhe) 0.25) ((Welle tempo) (/ 1.0 (+ 1.0 (* tempo (seconds t))))) ((Blitz) (max 0.0 (- 1.0 (seconds t))))))
(let [n    (+ (prev n -1) 1)
      k    (seconds n)
      look (if (< n 1) (Ruhe) (if (< n 3) (Welle 1.0) (Blitz)))
      t    (seconds (if (< n 1) n (if (< n 3) (- n 1) (- n 3))))
      log  (record (prev log (score Look)) k look :from t)]
  [(spiel look t) (play log k spiel :else 0.0)])
```
