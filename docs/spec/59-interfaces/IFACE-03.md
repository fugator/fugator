---
type: rule
id: IFACE-03
title: "`:where` ist Pflicht"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "noch keine: Das Modell kennt keine Interfaces (Kasten `interfaces` in [[59-interfaces]]) und hält an jedem `defop` mit `:where` an (Kasten `options` in [[52-defop]])"
---
# IFACE-03 `:where` ist Pflicht

> Braucht ein Operator ein Interface für einen Typparameter, selbst oder über einen Aufruf, nennt `:where` es; sonst ist es ein Fehler an der Definition, mit dem Vorschlag.

Aus F5, Antwort A ([[ADR-0036]]). `smooth` aus `08-smooth` ruft `lerp` für seinen Typparameter `t` auf und braucht damit `(Lerp t)`. Ohne seine Zeile `:where` ist das ein Fehler an `smooth`, mit dem Vorschlag "`lerp` braucht `(Lerp t)`; schreibe `:where [(Lerp t)]`.":

```fuga clean open=library
(defop smooth [(target t) (time Float)] -> t
  (let [w   (- 1.0 (exp (/ (- (seconds tick-dt)) time)))
        cur (lerp (prev cur target) target w)]
    cur))
(smooth 1.0 0.2)
```

So steht es in `08-smooth`, und es ist gültig:

```fuga clean open=options
(defop smooth [(target t) (time Float)] -> t
  :where [(Lerp t)]
  (let [w   (- 1.0 (exp (/ (- (seconds tick-dt)) time)))
        cur (lerp (prev cur target) target w)]
    cur))
(smooth 1.0 0.2)
```

Über einen Aufruf: `glatt` ruft `smooth` für seinen Typparameter auf und braucht damit `(Lerp t)` ebenso. Ohne `:where` ist auch `glatt` ein Fehler an seiner Definition:

```fuga clean open=options
(defop smooth [(target t) (time Float)] -> t
  :where [(Lerp t)]
  (let [w   (- 1.0 (exp (/ (- (seconds tick-dt)) time)))
        cur (lerp (prev cur target) target w)]
    cur))
(defop glatt [(x t)] -> t
  (smooth x 0.2))
(glatt 1.0)
```

Braucht ein generischer Operator kein Interface, braucht er kein `:where`; `(gleich 2.0)` ergibt 2.0:

```fuga clean open=signatures
(defop gleich [(x t)] -> t
  x)
(gleich 2.0)
```
