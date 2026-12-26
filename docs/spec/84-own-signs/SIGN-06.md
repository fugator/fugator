---
type: rule
id: SIGN-06
title: "Eine Zahl neben einem eigenen Typ"
status: decided
decisions:
  - "[[ADR-0130]]"
---
# SIGN-06 Eine Zahl neben einem eigenen Typ

> Neben einem Wert von einem eigenen Typ wird an einem Rechenzeichen ein `Float` erwartet, wenn das Zeichen für ihn an dieser Stelle mit `Float` festgelegt ist und nicht mit `Int`.

Satz N5 zu P2 ([[ADR-0130]]), wie neben einem Vektor ([[LIB-34]]). Neben einem `Meter` ist die 2 ein `Float`:

```fuga clean value=6.0
(defrecord Meter (wert Float))
(defop * [(k Float) (m Meter)] -> Meter (Meter :wert (* k m.wert)))
(let [m (* 2 (Meter :wert 3.0))]
  m.wert)
```

Auch wo ein Name für die Zahl steht:

```fuga clean value=6.0
(defrecord Meter (wert Float))
(defop * [(k Float) (m Meter)] -> Meter (Meter :wert (* k m.wert)))
(let [k 2
      m (* k (Meter :wert 3.0))]
  m.wert)
```

Und wo eine Rechnung aus Zahlen daneben steht; `(* 2 3)` ist der erste Schritt:

```fuga clean value=18.0
(defrecord Meter (wert Float))
(defop * [(k Float) (m Meter)] -> Meter (Meter :wert (* k m.wert)))
(let [m (* 2 3 (Meter :wert 3.0))]
  m.wert)
```

Was eine Rechnung gibt, in der der bloße Name eines Operators steht ([[FN-05]]), weiß der Prüfer, bevor er das Zeichen wählt; das Größte aus 0, 0.25 und 0.5 ist ein `Float`:

```fuga clean value=1.5
(defrecord Meter (wert Float))
(defop + [(k Int) (m Meter)] -> Meter m)
(defop + [(k Float) (m Meter)] -> Meter (Meter :wert (+ k m.wert)))
(let [m (+ (fold 0 [0.25 0.5] max) (Meter :wert 1.0))]
  m.wert)
```

Andere Festlegungen des Zeichens stören nicht, wenn an dieser Stelle keine Zahl steht:

```fuga clean value=6.0
(defrecord Meter (wert Float))
(defop * [(k Float) (m Meter)] -> Meter (Meter :wert (* k m.wert)))
(defop * [(a Meter) (b Meter)] -> Meter (Meter :wert (* a.wert b.wert)))
(let [m (* 2 (Meter :wert 3.0))]
  m.wert)
```

Es zählt die Stelle: Hier fehlt `Meter` mal `Float`, und die 2 ist ein `Int` ([[NUM-08]]):

```fuga finding=E-TYP-09@3
(defrecord Meter (wert Float))
(defop * [(k Float) (m Meter)] -> Meter (Meter :wert (* k m.wert)))
(* (Meter :wert 3.0) 2)
```

Gibt es das Zeichen an der Stelle mit `Int` und mit `Float`, ist `2` ein `Int` und `2.0` ein `Float`. 2 mal 1/2 ist der Bruch 2/2, 2.0 mal 1/2 ist 1.0:

```fuga clean value=22
(defrecord Bruch (z Int) (n Int))
(defop * [(k Int) (b Bruch)] -> Bruch (Bruch :z (* k b.z) :n b.n))
(defop * [(k Float) (b Bruch)] -> Float (/ (* k (float b.z)) (float b.n)))
(let [b (* 2 (Bruch :z 1 :n 2))]
  (+ (* 10 b.z) b.n))
```

```fuga clean value=1.0
(defrecord Bruch (z Int) (n Int))
(defop * [(k Int) (b Bruch)] -> Bruch (Bruch :z (* k b.z) :n b.n))
(defop * [(k Float) (b Bruch)] -> Float (/ (* k (float b.z)) (float b.n)))
(* 2.0 (Bruch :z 1 :n 2))
```

Gibt es das Zeichen dort nur mit `Int`, gilt [[NUM-08]] ebenso:

```fuga clean value=3
(defrecord Bruch (z Int) (n Int))
(defop * [(k Int) (b Bruch)] -> Bruch (Bruch :z (* k b.z) :n b.n))
(let [b (* 3 (Bruch :z 1 :n 2))]
  b.z)
```

Was für einen anderen Typ festgelegt ist, zählt nicht:

```fuga finding=E-TYP-09@4
(defrecord Meter (wert Float))
(defrecord Lack (rot Float))
(defop * [(k Float) (l Lack)] -> Lack l)
(* 2 (Meter :wert 3.0))
```

Was ein Zeichen ergibt, zählt daneben wie jeder Wert. 3 mal 1/2 ist hier ein `Float`, also ist auch die 1 einer ([[NUM-05]]); und ist es ein `Bruch`, sagt das `+` für ihn, was die 1 ist:

```fuga clean value=2.5
(defrecord Bruch (z Int) (n Int))
(defop * [(k Int) (b Bruch)] -> Float (/ (float (* k b.z)) (float b.n)))
(+ 1 (* 3 (Bruch :z 1 :n 2)))
```

```fuga clean value=2.5
(defrecord Bruch (z Int) (n Int))
(defop * [(k Int) (b Bruch)] -> Bruch (Bruch :z (* k b.z) :n b.n))
(defop + [(x Float) (b Bruch)] -> Float (+ x (/ (float b.z) (float b.n))))
(+ 1 (* 3 (Bruch :z 1 :n 2)))
```

Eine Zahl mit einem Namen ist überall dieselbe. `k` steht neben `(* 3 b)`, einem `Float`, also ist `k` einer, und `(/ k b)` meint die Festlegung mit `Float`; in welcher Reihenfolge die Zeilen stehen, ändert nichts:

```fuga clean value=203.5
(defrecord Bruch (z Int) (n Int))
(defop * [(k Int) (b Bruch)] -> Float (/ (float (* k b.z)) (float b.n)))
(defop / [(k Int) (b Bruch)] -> Float 100.0)
(defop / [(k Float) (b Bruch)] -> Float 200.0)
(let [b (Bruch :z 1 :n 2)
      k 2
      q (/ k b)
      z (* 3 b)]
  (+ k z q))
```

```fuga clean value=202.0
(defrecord Bruch (z Int) (n Int))
(defop * [(k Int) (b Bruch)] -> Float (/ (float (* k b.z)) (float b.n)))
(defop / [(k Int) (b Bruch)] -> Float 100.0)
(defop / [(k Float) (b Bruch)] -> Float 200.0)
(let [b (Bruch :z 1 :n 2)
      k 2
      q (/ k b)
      z (* 3 b)]
  (+ (max k z) q))
```

```fuga clean value=202.0
(defrecord Bruch (z Int) (n Int))
(defop * [(k Int) (b Bruch)] -> Float (/ (float (* k b.z)) (float b.n)))
(defop / [(k Int) (b Bruch)] -> Float 100.0)
(defop / [(k Float) (b Bruch)] -> Float 200.0)
(let [b (Bruch :z 1 :n 2)
      k 2
      q (/ k b)
      z (if true k (* 3 b))]
  (+ z q))
```

```fuga clean value=194.5
(defrecord Bruch (z Int) (n Int))
(defop * [(k Int) (b Bruch)] -> Bruch (Bruch :z (* k b.z) :n b.n))
(defop - [(b Bruch)] -> Float (- (/ (float b.z) (float b.n))))
(defop / [(k Int) (b Bruch)] -> Float 100.0)
(defop / [(k Float) (b Bruch)] -> Float 200.0)
(let [b (Bruch :z 1 :n 2)
      k 2
      q (/ k b)
      z (- (* 5 (* 3 b)))]
  (+ k z q))
```

Ebenso, wo eine Zelle sagt, was die Zahl ist: `y` hält einen `Float`, also ist auch `k` einer, das hineingeschrieben wird, auch in einem Programm, das Events liest:

```fuga clean value=200.5
(defrecord Bruch (z Int) (n Int))
(defop / [(k Int) (b Bruch)] -> Float 100.0)
(defop / [(k Float) (b Bruch)] -> Float 200.0)
(defisland uhr :tick 60 :out [(schlag (Events Int))]
  (send 1 -> schlag))
(let [n (count (port uhr schlag))
      k 2
      y (prev k 0.5)
      q (/ k (Bruch :z 1 :n 2))]
  (+ y q))
```

Ebenso, wo ein Port es sagt: An einem Ausgang vom Typ `Float` ist auch `k` einer ([[PORT-43]]), und gerechnet wird mit dem Zeichen für `Float`. Gibt es nur das für `Int`, passt keines ([[SIGN-05]]):

```fuga clean value=0.0,200.0
(defrecord Bruch (z Int) (n Int))
(defop / [(k Int) (b Bruch)] -> Float 100.0)
(defop / [(k Float) (b Bruch)] -> Float 200.0)
(defisland a :tick 60 :out [(n Float :init 0.0) (q Float :init 0.0)]
  (let [k 2]
    (send k -> n)
    (send (/ k (Bruch :z 1 :n 2)) -> q)))
(port a q)
```

```fuga finding=E-TYP-09@6
(defrecord Bruch (z Int) (n Int))
(defop / [(k Int) (b Bruch)] -> Float 100.0)
(defisland a :tick 60 :out [(n Float :init 0.0) (q Float :init 0.0)]
  (let [k 2]
    (send k -> n)
    (send (/ k (Bruch :z 1 :n 2)) -> q)))
(port a q)
```

Macht das Zeichen `k` zu einem `Float`, passt es auch an den Port:

```fuga clean value=0.0,2.0
(defrecord Bruch (z Int) (n Int))
(defop / [(k Float) (b Bruch)] -> Float 200.0)
(defisland a :tick 60 :out [(n Float :init 0.0) (q Float :init 0.0)]
  (let [k 2]
    (send k -> n)
    (send (/ k (Bruch :z 1 :n 2)) -> q)))
(port a n)
```

## Modell

```python
def expect_float(head, args, node, t):
    """A number whose type is still open beside a value of a type of the program becomes a Float where the sign is
    written there with Float and not with Int; else it is what NUM-08 says."""
    for k, a in enumerate(args):
        beside = {show_type(sig.positional[k]) for sig in own_signatures(head, 2, t)
                  if len(args) == 2 and show_type(sig.positional[1 - k]) == show_type(seen(args[1 - k], t))}
        if isinstance(seen(a, t), Var) and 'Float' in beside and 'Int' not in beside:
            t.expect(FLOAT, a, argument(node, k), head)
```
