---
type: rule
id: STATE-58
title: "Kein Hinweis, wo mit der Zeit gerechnet wird"
status: decided
decisions:
  - "[[ADR-0181]]"
---
# STATE-58 Kein Hinweis, wo mit der Zeit gerechnet wird

> Durch ein `*` oder `/`, in dem ein anderer Faktor oder der Teiler mit `tick-dt` oder `tick-rate` rechnet, verfolgt der Prüfer den Wert eines `prev` für diesen Hinweis nicht.

Satz H4 ([[ADR-0181]]). Eine Schwingung und ein Wachstum, die mit der Zeit rechnen, sind auf jedem Schirm gleich schnell, auch mit einer festen Zahl daneben:

```fuga clean
(let [dt (seconds tick-dt)
      x  (+ (prev x 1.0) (* -0.5 dt (prev y 0.0)))
      y  (+ (prev y 0.0) (* 0.5 dt x))]
  [x y])
```

```fuga clean
(let [x (+ (prev x 0.1) (* 0.8 (seconds tick-dt) (prev x 0.1) (- 1.0 (prev x 0.1))))] x)
```

```fuga clean
(let [x (+ (prev x 0.1) (* 0.8 (/ (prev x 0.1) 2.0) (/ 1.0 tick-rate)))] x)
```

Durch `tick-rate` zu teilen ist dasselbe, wie mit `tick-dt` malzunehmen:

```fuga clean
(let [x (+ (prev x 0.1) (/ (* 0.8 (prev x 0.1)) tick-rate))
      y (+ (prev y 0.1) (* 0.8 (/ (prev y 0.1) tick-rate)))]
  (+ x y))
```

Rechnet der andere Faktor oder der Teiler nicht mit der Zeit, bleibt der Hinweis:

```fuga finding=W-HINWEIS-39@2,W-HINWEIS-39@3,W-HINWEIS-39@4
(let [bremse 0.02
      x (max 0.1 (* 0.98 (- 1.0 bremse) (prev x 1.0)))
      y (max 0.1 (* 0.9 (if (< x 0.5) 1.0 0.5) (prev y 1.0)))
      z (max 0.1 (/ (* 0.9 (prev z 1.0)) (+ bremse 1.0)))]
  (+ x y z))
```

Es gilt für den ganzen Weg, auch wenn die Zahl in einem `*` davor steht:

```fuga clean
(let [x (+ (prev x 0.1) (* (seconds tick-dt) (* 0.8 (prev x 0.1))))] x)
```

Ebenso, wenn das Programm die Namen `tick-dt` und `tick-rate` selbst bindet ([[LET-08]]). Was dann zählt, ist, was der Name bekommt:

```fuga finding=W-HINWEIS-39@1,W-HINWEIS-39@3
(defop schritt [(tick-dt Float) (x Float)] -> Float (max 0.1 (* 0.9 tick-dt x)))
(let [tick-rate 1.0
      x (max 0.1 (* 0.8 (/ (prev x 1.0) tick-rate)))
      y (schritt 1.0 (prev y 1.0))]
  (+ x y))
```

```fuga clean
(defop schritt [(tick-dt Float) (x Float)] -> Float (+ x (* 0.9 tick-dt x)))
(let [y (schritt (seconds tick-dt) (prev y 0.1))] y)
```

Auch ein eigener `defop` dieses Namens ist nicht die Zeit ([[DEFOP-08]]), und ein Name, den nur jemand bindet und niemand liest, rechnet nicht mit ihr:

```fuga finding=W-HINWEIS-39@3,W-HINWEIS-39@4,W-HINWEIS-39@5
(defop tick-dt [(a Float)] -> Float (+ a 1.0))
(defop grenze [(tick-rate Float)] -> Float (clamp tick-rate 0.0 1.0))
(let [x (max 0.1 (* 0.9 (tick-dt 0.0) (prev x 1.0)))
      y (max 0.1 (* 0.9 (grenze 1.0) (prev y 1.0)))
      z (max 0.1 (* 0.9 (let [tick-rate 2.0] 1.0) (prev z 1.0)))]
  (+ x y z))
```

In ein Loch daneben kann sie noch kommen ([[FIND-17]]):

```fuga clean unfinished=1
(let [x (max 0.1 (* 0.9 _ (prev x 1.0)))] x)
```

Steht die Zeit an einer anderen Stelle, verklingt es weiter je Bild:

```fuga finding=W-HINWEIS-39@1
(let [v (* 0.97 (+ (prev v 0.0) (* 9.81 (seconds tick-dt))))] v)
```

Auch durch einen Aufruf gilt, was dieser Aufruf hineingibt:

```fuga finding=W-HINWEIS-39@3
(defop schritt [(x Float) (k Float)] -> Float (* k x))
(let [a (+ (prev a 1.0) (schritt (prev a 1.0) (* 0.5 (seconds tick-dt))))
      b (max 0.1 (schritt (prev b 1.0) 0.9))]
  (+ a b))
```

## Modell

```python
def by_the_time(node, calls, facts):
    """Does this expression, in the body these calls run, compute with the time a tick takes, in each run of it, or may it
    still do so once its holes are filled (FIND-17)?"""
    read = {u.path for u in tick_names(facts)}
    return met_in(node, calls, facts, lambda n: n.path in read or is_blank(n) or unchecked(n, facts), all)
```
