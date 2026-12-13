---
type: rule
id: PURE-08
title: "Über einen Aufruf derselbe Code"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "noch keine: Direkt meldet das Modell im `fn` und im Startwert schon ([[FN-02]], [[PREV-06]]); über einen Aufruf leitet es nicht ab, ob ein Operator Zustand hat (Kasten `derived` in [[52-defop]])"
---
# PURE-08 Über einen Aufruf derselbe Code

> Über einen Aufruf gilt derselbe Code wie direkt.

Der siebte Punkt der Liste zu P1 ([[ADR-0042]]). Der Code hängt an der Stelle, an der Reinheit verlangt ist, nicht daran, ob der Zustand, die Wirkung oder das Gelesene dort steht oder in einem Operator, den sie aufruft. Wo der Befund dann steht, sagt [[PURE-10]].

Direkt im `fn` meldet das Modell den Lauf-Zustand eines `every-when` mit E-REIN-01:

```fuga finding=E-REIN-01@1
(let [f (fn [c] (every-when c 1))]
  (f true))
```

Über den Aufruf von `halte` verlangt der Satz denselben Code, E-REIN-01, am Aufruf in Zeile 2. Das Modell hält an:

```fuga open=derived
(defop halte [(c Bool)] -> Int (every-when c 1))
(let [f (fn [c] (halte c))]
  (f true))
```

Ebenso im Startwert: direkt E-REIN-05 ([[PREV-10]]), über den Aufruf auch E-REIN-05, hier in Zeile 2:

```fuga open=derived
(defop halte [(c Bool)] -> Int (every-when c 1))
(let [a (prev a (halte true))]
  a)
```
