---
type: rule
id: FADE-31
title: "Der erste Tick"
status: decided
decisions:
  - "[[ADR-0070]]"
implementation: "`timed` in [[FADE-29]]"
---
# FADE-31 Der erste Tick

> Der Operator hinter `:time t` gibt im ersten Tick, in dem er läuft, dem Fall des Werts das Gewicht 1.

Aus P4 ([[ADR-0070]]); dass er mit dem Gewicht 1 beginnt, ist Lesart: sonst hätte der erste Tick keinen Wert. Ein Wert, der von Anfang an `(Dunkel)` ist, blendet nicht ein:

```fuga clean value=0.25,0.25,0.25
(defenum Look (Hell) (Dunkel))
(xfade (Dunkel) :time 0.06666667 ((Hell) 1.0) ((Dunkel) 0.25))
```

Nach einem `reset-when` läuft er wieder zum ersten Mal ([[RESET-02]]); im vierten Tick hat `(Dunkel)` das Gewicht 1:

```fuga clean value=1.0,1.0,0.8125,0.25,0.25,0.25,0.25
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (reset-when (= t 4) (xfade l :time 0.06666667 ((Hell) 1.0) ((Dunkel) 0.25))))
```
