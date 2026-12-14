---
type: rule
id: PURE-08
title: "Über einen Aufruf derselbe Code"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "direkt im `fn` [[FN-02]], im Startwert [[PREV-06]], unter `:pure` [[PURE-19]], bei Rekursion [[PURE-27]]; über einen Aufruf im `fn` [[FN-13]] und [[FN-12]], im Startwert [[PREV-09]] und [[DEFOP-18]], unter `:pure` und bei Rekursion dieselben Regeln mit [[PURE-10]]"
---
# PURE-08 Über einen Aufruf derselbe Code

> Über einen Aufruf gilt derselbe Code wie direkt.

Der siebte Punkt der Liste zu P1 ([[ADR-0042]]). Der Code hängt an der Stelle, an der Reinheit verlangt ist, nicht daran, ob der Zustand, die Wirkung oder das Gelesene dort steht oder in einem Operator, den sie aufruft. Wo der Befund dann steht, sagt [[PURE-10]].

Direkt im `fn` meldet das Modell den Lauf-Zustand eines `every-when` mit E-REIN-01:

```fuga finding=E-REIN-01@1
(let [f (fn [c] (every-when c 1))]
  (f true))
```

Über den Aufruf von `halte` verlangt der Satz denselben Code, E-REIN-01, am Aufruf in Zeile 2:

```fuga finding=E-REIN-01@2
(defop halte [(c Bool)] -> Int (every-when c 1))
(let [f (fn [c] (halte c))]
  (f true))
```

Ebenso im Startwert: direkt E-REIN-05 ([[PREV-10]]), über den Aufruf auch E-REIN-05, hier in Zeile 2:

```fuga finding=E-REIN-05@2
(defop halte [(c Bool)] -> Int (every-when c 1))
(let [a (prev a (halte true))]
  a)
```

Und unter `:pure`: direkt E-REIN-06, über den Aufruf auch, hier am Aufruf `(halte true)` in Zeile 2 ([[PURE-19]]):

```fuga finding=E-REIN-06@2
(defop halte [(c Bool)] -> Int (every-when c 1))
(defop p [] -> Int :pure (halte true))
(p)
```
