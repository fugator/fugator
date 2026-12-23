---
type: rule
id: RAND-07
title: "Was random, new-id und hash lesen"
status: decided
decisions:
  - "[[ADR-0092]]"
implementation: "`random`, `random2`, `random3` und `new-id` zählen zu dem, was liest ([[PORT-22]], [[INCR-09]]), auch in einer Methode ([[PURE-22]]); den Hinweis an einem Aufruf gibt `hint_for_sites` in [[75-identity]] ([[FN-20]]). Kein Satz des Kapitels [[66-gpu]] verbietet die sechs Namen in einem GPU-Körper ([[GPU-17]])."
---
# RAND-07 Was `random`, `new-id` und `hash` lesen

> `random` und `new-id` lesen Tick und Kontext; `hash`, `hash-float`, `id-of` und `event-id` sind umgebungsfrei; `random`, `random2`, `random3`, `hash` und `hash-float` gehen auch in einem GPU-Körper.

Satz N50 ([[ADR-0092]]), aus `kern.md` 3 Nr. 8 und 4.6. `random2` und `random3` sind `random` je Komponente ([[RAND-01]]) und lesen wie es. Ein `:init` muss umgebungsfrei sein ([[PORT-22]]); `random` darin liest und ist `E-FREI-01`, `hash` nicht:

```fuga finding=E-FREI-01@1
(defisland a :tick 120 :out [(n Float :init (random 1))] (send 1.0 -> n))
```

```fuga finding=E-FREI-01@1
(defisland a :tick 120 :out [(n Int :init (let [i (new-id)] 1))] (send 1 -> n))
```

```fuga clean value=2120684060,1,1
(defisland a :tick 120 :out [(n Int :init (hash 7))] (send 1 -> n))
(port a n)
```

Eine Methode ist umgebungsfrei ([[PURE-22]]); `random` darin ist `E-FREI-01`:

```fuga finding=E-FREI-01@2
(definterface Wuerfel [t] (wurf [(x t)] -> Float))
(instance Wuerfel Int (wurf [x] (random x)))
(wurf 1)
```

Lesen darf jeder Operator ([[PURE-49]]), auch einer mit `:pure` ([[PURE-18]]); `random` liest an der Stelle des Aufrufs ([[RAND-02]]):

```fuga clean value=-1463883204
(defop f [(x Int)] -> Int :pure (hash x))
(f 1)
```

```fuga clean value=0.13603991270065308
(defop f [] -> Float :pure (random))
(f)
```

Im Delegate von `generate`, einem GPU-Körper ([[GPU-05]]), rechnen `hash-float` und `random` Texel für Texel; `p.px.x` ist 0 und 1 ([[RASTER-10]]):

```fuga clean value=2x1[0.030199944972991943;0.6591631174087524] size=2x1
(generate (rel 1.0) (fn [p] (hash-float p.px.x)))
```

```fuga clean value=2x1[0.6064758896827698;0.6306046843528748] size=2x1
(generate (rel 1.0) (fn [p] (random p.px.x)))
```
