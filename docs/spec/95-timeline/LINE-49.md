---
type: rule
id: LINE-49
title: "Ein Typ je rechnender Spur"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`track_type` in [[LINE-07]], `track_typed` in [[95-timeline]]"
---
# LINE-49 Ein Typ je rechnender Spur

> Alle `fn` einer Spur, die `track` liest, und jeder Wert hinter `:else` an ihr haben einen Typ.

Aus dem Dokument des Pakets ([[ADR-0195]]), wie die `Key` einer Spur ([[LINE-07]]).

```fuga finding=E-TYP-09@3,E-TYP-09@5
(Timeline stueck
  (Track a (Clip (fn [t] 1.0) 0:00)
    (Clip (fn [t] true) 0:03))
  (Track b (Clip (fn [t] 1.0) 0:00)))
(track stueck.b (seconds 5.0) :else false)
```

Es darf jeder Typ sein, auch einer, der sich nicht mischen lässt, solange kein `Clip` der Spur blendet ([[LINE-50]]):

```fuga clean value=[2|1]
(defenum Look (Ruhe) (Blitz))
(Timeline stueck (Track look (Clip (fn [t] (Blitz)) 0:01)))
(for-each [s [0.0 1.0]] (match (track stueck.look (seconds s) :else (Ruhe)) ((Blitz) 1) ((Ruhe) 2)))
```

Ihn legen die `fn` allein fest, wie die `Key` den ihren; ein Loch darin, das erst der Leser füllt, gibt es nicht:

```fuga finding=E-TYP-01@1
(Timeline stueck (Track a (Clip (fn [t] (None)) 0:00)))
(track stueck.a (seconds 1.0) :else (Some 1))
```
