---
type: rule
id: FADE-34
title: "Ohne Zeit springt es"
status: decided
decisions:
  - "[[ADR-0070]]"
implementation: "`timed` in [[FADE-29]]"
---
# FADE-34 Ohne Zeit springt es

> Ist t höchstens 0, hat nur der Fall des Werts ein Gewicht, 1.

Aus P4 ([[ADR-0070]]); eine Lesart, sonst teilte der Operator durch null oder liefe rückwärts:

```fuga clean value=1.0,1.0,0.25,0.25
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (xfade l :time 0.0 ((Hell) 1.0) ((Dunkel) 0.25)))
```

```fuga clean value=1.0,1.0,0.25,0.25
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (xfade l :time -1.0 ((Hell) 1.0) ((Dunkel) 0.25)))
```
