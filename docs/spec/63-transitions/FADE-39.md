---
type: rule
id: FADE-39
title: "Wirkungen in zwei laufenden Zweigen"
status: decided
decisions:
  - "[[ADR-0070]]"
implementation: "`eval_xfade` in [[63-transitions]]"
---
# FADE-39 Wirkungen in zwei laufenden Zweigen

> Eine Wirkung in einem Zweig, der neben einem anderen läuft, hält am Kasten `show-engine`.

Aus P12 ([[ADR-0070]]): W9 gibt „Wirkungen in beiden Zweigen nach P.11“ als Vorgabe an NK. Läuft nur ein Zweig, gilt, was für Wirkungen in einem Zweig gilt ([[ADR-0041]]). In den Ticks 1 und 2 läuft nur der Zweig von `(Hell)`, und er sendet; im dritten laufen beide, und das Modell hält an. Die Sitzung rechnet ohne den Prüfer, der schon am Ziel `system` anhält (Kasten `builtin-targets` in [[62-effects]]):

```pycon
>>> text = '(defenum Look (Hell) (Dunkel))\n(let [t (+ (prev t 0) 1)\n      l (if (< t 3) (Hell) (Dunkel))]\n  (xfade l :time 0.06666667 ((Hell) (do (send 1 -> system) 1.0)) ((Dunkel) 0.25)))'
>>> run_ticks(read(text), 2)
[(1.0, [('system', 1, 4)]), (1.0, [('system', 1, 4)])]
>>> run_ticks(read(text), 3)
Traceback (most recent call last):
NotModelled: show-engine: eine Wirkung in einem Zweig des xfade in Zeile 4, neben dem ein anderer läuft
```
