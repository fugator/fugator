---
type: rule
id: EVERY-06
title: "Nach einem Reset"
status: proposed
decisions:
  - "[[ADR-0029]]"
implementation: "eval_reset_when in RESET-02 nimmt im Tick mit c wahr die Zelle der Form aus dem Lauf, und eval_every_when in EVERY-02 lässt den Körper laufen, wenn sie fehlt"
---
# EVERY-06 Nach einem Reset

> In einem Tick, in dem ein `reset-when` um ein `every-when` auslöst, ist dessen Aktivierung die erste.

Bei der ersten Aktivierung läuft der Körper, auch wenn `c` falsch ist ([[EVERY-02]]). Im dritten Tick löst der Reset aus, und der Körper läuft im selben Tick; danach hält die Form wieder:

```fuga clean value=1,1,3,3,3
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3)
    (every-when false t)))
```

Ebenso, wenn das `every-when` tiefer im Körper steht:

```fuga clean value=1,1,3,3,3
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3)
    (let [a (every-when false t)]
      a)))
```

Löst der Reset in jedem Tick aus, ist jede Aktivierung die erste, und der Körper läuft in jedem Tick, obwohl `c` nie wahr ist:

```fuga clean value=1,2,3
(let [t (+ (prev t 0) 1)]
  (reset-when true
    (every-when false t)))
```

Der Satz gilt nur für ein `every-when` im Körper des Resets. Hier hält `a` außerhalb seinen ersten Wert, und nur `b` läuft im dritten Tick neu:

```fuga clean value=11,11,13,13,13
(let [t (+ (prev t 0) 1)
      a (every-when false t)
      b (reset-when (= t 3) (every-when false t))]
  (+ (* 10 a) b))
```

Auch ein `every-when` in der Bedingung liegt nicht im Körper, und sein Zustand läuft weiter ([[RESET-02]]). Hier hält es nach dem ersten Tick `true`; der Reset löst in jedem Tick aus, und der Zähler im Körper beginnt jedes Mal neu:

```fuga clean value=1,1,1
(let [t (+ (prev t 0) 1)]
  (reset-when (every-when false (= t 1))
    (let [n (+ (prev n 0) 1)]
      n)))
```

Gibt es im Tick des Resets keine Aktivierung, weil der Zweig gerade pausiert, beginnt der Lauf-Zustand trotzdem neu ([[RESET-02]]). Ohne gehaltenen Wert ist dann die nächste Aktivierung die erste, wie nach E5 bei jeder Zelle ohne vorigen Wert: "Fehlt er (erste Aktivierung, nach Reset), nimmt der Leser seinen Startwert". Im Beispiel löst der Reset im dritten Tick aus, und der Körper läuft im vierten, beim erneuten Eintritt in den Zweig. Die erste ist diese Aktivierung, weil der Reset den gehaltenen Wert geleert hat, nicht wegen des Eintritts: Ohne Reset hielte die Form dort 2 ([[EVERY-05]]):

```fuga clean value=0,2,0,4,0,4
(let [t (+ (prev t 0) 1)
      an (not (prev an true))]
  (reset-when (= t 3)
    (if an (every-when false t) 0)))
```
