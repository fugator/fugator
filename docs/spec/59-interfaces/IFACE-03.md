---
type: rule
id: IFACE-03
title: "`:where` ist Pflicht"
status: decided
diagnostic: E-TYP-13
decisions:
  - "[[ADR-0036]]"
---
# IFACE-03 `:where` ist Pflicht

> Braucht ein Operator ein Interface für einen Typparameter, selbst oder über einen Aufruf, nennt `:where` es; sonst ist es ein Fehler an der Definition, mit dem Vorschlag.

Aus F5, Antwort A ([[ADR-0036]]). Der Code ist `E-TYP-13`, in der Zeile des `defop` ([[ADR-0063]]). `smooth` aus `08-smooth` ruft `lerp` für seinen Typparameter `t` auf und braucht damit `(Lerp t)`. Ohne seine Zeile `:where` ist das ein Fehler an `smooth`, mit dem Vorschlag "`lerp` braucht `(Lerp t)`; schreibe `:where [(Lerp t)]`.". `Lerp` und `lerp` kennt das Modell ([[FADE-18]], [[FADE-19]]), ebenso `exp`, `seconds` und `tick-dt` ([[MATH-12]], [[74-time]]):

```pycon
>>> facts = gather(read('(defop smooth [(target t) (time Float)] -> t\n  (let [w   (- 1.0 (exp (/ (- (seconds tick-dt)) time)))\n        cur (lerp (prev cur target) target w)]\n    cur))\n(smooth 1.0 0.2)'))
>>> list(typing(facts).found), facts.undetermined
([('E-TYP-13', 1)], [])
```

So steht es in `08-smooth`, und es ist gültig; was `exp` ergibt, sagt [[NUM-20]]:

```fuga clean value=1.0
(defop smooth [(target t) (time Float)] -> t
  :where [(Lerp t)]
  (let [w   (- 1.0 (exp (/ (- (seconds tick-dt)) time)))
        cur (lerp (prev cur target) target w)]
    cur))
(smooth 1.0 0.2)
```

Über einen Aufruf: `glatt` ruft `smooth` für seinen Typparameter auf und braucht damit `(Lerp t)` ebenso. Ohne `:where` ist auch `glatt` ein Fehler an seiner Definition, in Zeile 6:

```pycon
>>> facts = gather(read('(defop smooth [(target t) (time Float)] -> t\n  :where [(Lerp t)]\n  (let [w   (- 1.0 (exp (/ (- (seconds tick-dt)) time)))\n        cur (lerp (prev cur target) target w)]\n    cur))\n(defop glatt [(x t)] -> t\n  (smooth x 0.2))\n(glatt 1.0)'))
>>> list(typing(facts).found), facts.undetermined
([('E-TYP-13', 6)], [])
```

Nimmt `smooth` das Gewicht `w` als Parameter, statt es mit `exp` zu rechnen, hält das Modell nicht an. Ohne die Zeile `:where` ist es ein Fehler an `smooth`:

```fuga finding=E-TYP-13@1
(defop smooth [(target t) (w Float)] -> t
  (let [cur (lerp (prev cur target) target w)]
    cur))
(smooth 1.0 0.5)
```

Und über einen Aufruf an `glatt`, in Zeile 5:

```fuga finding=E-TYP-13@5
(defop smooth [(target t) (w Float)] -> t
  :where [(Lerp t)]
  (let [cur (lerp (prev cur target) target w)]
    cur))
(defop glatt [(x t)] -> t
  (smooth x 0.5))
(glatt 1.0)
```

Mit einem Interface des Programms rechnet das Modell es. `mitte` ruft `mischen` für seinen Typparameter auf; ohne `:where` ist das ein Fehler in seiner Zeile:

```fuga finding=E-TYP-13@3
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(instance Mischen Float (mischen [a b] (/ (+ a b) 2.0)))
(defop mitte [(x t) (y t)] -> t (mischen x y))
(mitte 1.0 2.0)
```

Auch wo der Körper die Methode nur als Funktion weitergibt, hier an `fold`, braucht der Operator ihr Interface ([[IFACE-11]]):

```fuga finding=E-TYP-13@3
(definterface Summe [t] (summe [(x t) (y t)] -> t))
(instance Summe Int (summe [n m] (+ n m)))
(defop alles [(z s) (xs (List s))] -> s (fold z xs summe))
(alles 0 [1 2])
```

```fuga clean value=3
(definterface Summe [t] (summe [(x t) (y t)] -> t))
(instance Summe Int (summe [n m] (+ n m)))
(defop alles [(z s) (xs (List s))] -> s :where [(Summe s)] (fold z xs summe))
(alles 0 [1 2])
```

Mit `:where` ist der Wert 1.5:

```fuga clean value=1.5
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(instance Mischen Float (mischen [a b] (/ (+ a b) 2.0)))
(defop mitte [(x t) (y t)] -> t :where [(Mischen t)] (mischen x y))
(mitte 1.0 2.0)
```

Über einen Aufruf: `glatt` ruft `mitte` für seinen Typparameter auf und braucht damit `(Mischen t)` ebenso:

```fuga finding=E-TYP-13@4
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(instance Mischen Float (mischen [a b] (/ (+ a b) 2.0)))
(defop mitte [(x t) (y t)] -> t :where [(Mischen t)] (mischen x y))
(defop glatt [(x t)] -> t (mitte x x))
(glatt 1.0)
```

Nennt `:where` ein anderes Interface, fehlt das gebrauchte ebenso:

```fuga finding=E-TYP-13@5
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(definterface Teilen [t] (halb [(x t)] -> t))
(instance Mischen Float (mischen [a b] (/ (+ a b) 2.0)))
(instance Teilen Float (halb [x] (/ x 2.0)))
(defop mitte [(x t) (y t)] -> t :where [(Teilen t)] (mischen x y))
(mitte 1.0 2.0)
```

Braucht ein generischer Operator kein Interface, braucht er kein `:where`; `(gleich 2.0)` ergibt 2.0:

```fuga clean value=2.0
(defop gleich [(x t)] -> t
  x)
(gleich 2.0)
```

## Modell

Was `:where` verlangt, prüft `where_holds` in [[59-interfaces]] an jedem Gebrauch einer Methode und eines `defop` mit `:where`: Steht dort eine Typvariable, muss der `defop`, in dessen Körper der Gebrauch steht, das Interface für sie nennen.

```python
@rule('IFACE-03')
def where_missing(facts):
    return typed_findings(facts, 'E-TYP-13')
```
