---
type: rule
id: STORE-24
title: "Eine exakte Island nimmt wieder auf"
status: decided
decisions:
  - "[[ADR-0074]]"
implementation: "`resumes` ([[STORE-22]]) zählt eine exakte Island ([[ISLAND-13]]) zu denen, die wieder aufnehmen"
---
# STORE-24 Eine exakte Island nimmt wieder auf

> Eine exakte Island nimmt nach einem Neustart auch ohne `:resume` aus Snapshot und Journal wieder auf.

Aus F3, Antwort A ([[ADR-0074]], Satz N24). Die Island aus F3, Zeile A:

```fuga clean value=0,1,2,0,4,5
(defisland zaehler :tick 60 :replicate :exact
  :out [(n Int :init 0)]
  (let [k (+ (prev k 0) 1)]
    (send k -> n)))
(port zaehler n)
;; === restart 3
```

Ohne `:replicate :exact` beginnt sie neu ([[STORE-21]]):

```fuga clean value=0,1,2,0,1,2
(defisland zaehler :tick 60
  :out [(n Int :init 0)]
  (let [k (+ (prev k 0) 1)]
    (send k -> n)))
(port zaehler n)
;; === restart 3
```
