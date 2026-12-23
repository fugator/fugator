---
type: rule
id: SWAP-20
title: "Zustand in einer zugeordneten Form"
status: decided
decisions:
  - "[[ADR-0108]]"
---
# SWAP-20 Zustand in einer zugeordneten Form

> Der Zustand in einer Form, die SWAP-19 zuordnet, folgt ihr, auch das Bit jedes ihrer Zweige.

Aus K1, Antwort A ([[ADR-0108]]). Zustand in einer Form ist jede Zelle darin, die die Stelle nicht schon findet ([[SWAP-08]], [[SWAP-10]]), das Bit ihrer Zweige ([[ENTER-13]]) und jede Instanz darin, die nur eine Nummer unterscheidet ([[SWAP-05]]).

Zwei `if` nebeneinander, und der Swap ändert die Schwelle in einer Bindung davor (FP-01 aus SZ-05). Beide `if` finden ihres, und das Bit ihrer Zweige folgt ihnen: Die 1000, der Eintritt, kommt nicht noch einmal; der zweite Besucher zählt in Tick 7, mit der neuen Schwelle:

```fuga finding=W-HINWEIS-21@4,W-HINWEIS-21@11 value=1000,0,10,0,0,0,20,0,0,0
(let [t       (+ (prev t 0) 1)
      abstand (- 4 (mod t 5))
      nah     (< abstand 2)
      neu     (and nah (not (prev nah false)))
      heute   (+ (prev heute 0) (if neu 1 0))]
  (+ (if (entered?) 1000 0) (if neu (* 10 heute) 0)))
;; === swap 3
(let [t       (+ (prev t 0) 1)
      abstand (- 4 (mod t 5))
      nah     (< abstand 3)
      neu     (and nah (not (prev nah false)))
      heute   (+ (prev heute 0) (if neu 1 0))]
  (+ (if (entered?) 1000 0) (if neu (* 10 heute) 0)))
```

Das Bit folgt der Form, nicht dem Text des Zweigs. Hier schreibt der Swap beide Bedingungen um, die Reihenfolge ordnet die `if`, und ihre Zweige tauschen den Platz: Im ersten lief dieser Zweig schon, also tritt der neue nicht ein; im zweiten tritt er in Tick 6 ein:

```fuga clean value=100,1,1,4,5,106,8
(let [t (+ (prev t 0) 1)]
  (+ (if (< 0 t) (if (entered?) 100 1) 0)
     (if (< 5 t) (if (entered?) 1000 t) 0)))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (+ (if (> t 0) (if (entered?) 1000 t) 0)
     (if (> t 5) (if (entered?) 100 1) 0)))
```

Ändert der Swap das zweite `if` selbst, findet das erste seines über den Text und das zweite über die Reihenfolge (FP-02):

```fuga finding=W-HINWEIS-21@4,W-HINWEIS-21@11 value=1000,0,10,0,0,0,0,30,0,0
(let [t       (+ (prev t 0) 1)
      abstand (- 4 (mod t 5))
      nah     (< abstand 2)
      neu     (and nah (not (prev nah false)))
      heute   (+ (prev heute 0) (if neu 1 0))]
  (+ (if (entered?) 1000 0) (if neu (* 10 heute) 0)))
;; === swap 3
(let [t       (+ (prev t 0) 1)
      abstand (- 4 (mod t 5))
      nah     (< abstand 2)
      neu     (and nah (not (prev nah false)))
      heute   (+ (prev heute 0) (if neu 1 0))]
  (+ (if (entered?) 1000 0) (if neu (* 10 (+ heute 1)) 0)))
```

Das `retain` in einem `for-each` ist ein Teil des Ausdrucks. Es behält, was es hält, und das fehlende Element blendet weiter aus:

```fuga clean value=[1.0|1.0],[1.0|1.0],[1.0|0.75],[2.0|1.0],[2.0|0.5]
(let [t (+ (prev t 0) 1)
      xs (if (< t 3) [1 2] [2])]
  (for-each [r (retain xs :key (fn [x] x) :for 0.06666667)]
    r.weight))
;; === swap 3
(let [t (+ (prev t 0) 1)
      xs (if (< t 3) [1 2] [2])]
  (for-each [r (retain xs :key (fn [x] x) :for 0.06666667)]
    (* 2.0 r.weight)))
```

Auch wo es die letzte Stufe eines `|>` ist:

```fuga clean value=[1.0|1.0],[1.0|1.0],[1.0|0.75],[2.0|1.0],[2.0|0.5]
(let [t (+ (prev t 0) 1)
      xs (if (< t 3) [1 2] [2])]
  (for-each [r (|> xs (retain :key (fn [x] x) :for 0.06666667))]
    r.weight))
;; === swap 3
(let [t (+ (prev t 0) 1)
      xs (if (< t 3) [1 2] [2])]
  (for-each [r (|> xs (retain :key (fn [x] x) :for 0.06666667))]
    (* 2.0 r.weight)))
```

Ebenso ein `xfade` mit `:time` in einer Summe: Die Blende läuft weiter, mit dem neuen Wert von `Dunkel`:

```fuga clean value=2.0,2.0,1.8125,1.75,1.625,1.5
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (+ 1.0 (xfade l :time 0.06666667 ((Hell) 1.0) ((Dunkel) 0.25))))
;; === swap 3
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (+ 1.0 (xfade l :time 0.06666667 ((Hell) 1.0) ((Dunkel) 0.5))))
```

Auch der Name eines Musters hat eine Zelle, wo ein `prev` ihn liest; sie gehört zu ihrem Zweig. Zwei `match` binden `id` im selben Fall, und der Swap stellt sie um. Jedes `prev` liest nach dem Swap die Nummer, die sein `match` im Tick davor hatte, 300 und 3:

```fuga clean value=0,-99,-198,297,396,495
(defenum Befehl (Leeren) (Weg (id Int)))
(let [t (+ (prev t 0) 1)
      a (if (< t 9) (Weg t) (Leeren))
      b (Weg (* 100 t))]
  (- (match a ((Weg id) (+ 0 (prev id 0))) (_ 0))
     (match b ((Weg id) (* 1 (prev id 0))) (_ 0))))
;; === swap 3
(defenum Befehl (Leeren) (Weg (id Int)))
(let [t (+ (prev t 0) 1)
      a (if (< t 9) (Weg t) (Leeren))
      b (Weg (* 100 t))]
  (- (match b ((Weg id) (* 1 (prev id 0))) (_ 0))
     (match a ((Weg id) (+ 0 (prev id 0))) (_ 0))))
```

Bindet der Zweig in Fassung B diesen Namen nicht mehr, ist seine Zelle verloren ([[SWAP-12]]). Hier heißt `id` im zweiten `match` nach dem Swap `x`, und ohne `confirm` lehnt der Swap ab:

```fuga clean value=0,11,22,33,44,55
(defenum Befehl (Leeren) (Weg (id Int)))
(let [t (+ (prev t 0) 1)]
  (+ (match (Weg t) ((Weg id) (prev id 0)) (_ 0))
     (match (Weg (* 10 t)) ((Weg id) (prev id 0)) (_ 0))))
;; === swap 3
(defenum Befehl (Leeren) (Weg (id Int)))
(let [t (+ (prev t 0) 1)]
  (+ (match (Weg t) ((Weg id) (prev id 0)) (_ 0))
     (match (Weg (* 10 t)) ((Weg x) (prev x 0)) (_ 0))))
```

Eine Instanz in einer Form folgt der Form. Zwei `let` binden `k`, und in jedem zählt ein Aufruf von `schritte` ohne Bindung. Der Swap vertauscht die beiden `let`; der Text unterscheidet sie, und die Aufrufe, die gleich aussehen, gehen mit ihnen, nicht nach ihrer Reihenfolge:

```fuga clean value=-1,-2,-3,4,5,6
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(- (let [k 1] (* 1 (schritte k)))
   (let [k 2] (+ 0 (schritte k))))
;; === swap 3
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(- (let [k 2] (+ 0 (schritte k)))
   (let [k 1] (* 1 (schritte k))))
```

Stehen in jeder der beiden Formen zwei gleiche Aufrufe, gilt in der Form die Reihenfolge ([[SWAP-05]]); hier ändert der Swap dazu die 10 in 100:

```fuga clean value=-11,-22,-33,764,955,1146
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(- (let [k 1] (+ (schritte k) (* 10 (schritte k))))
   (let [k 2] (* 1 (+ (schritte k) (* 10 (schritte k))))))
;; === swap 3
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(- (let [k 2] (* 1 (+ (schritte k) (* 100 (schritte k)))))
   (let [k 1] (+ (schritte k) (* 10 (schritte k)))))
```

Fallen die Formen weg, ordnet SWAP-05 die Aufrufe im ganzen Körper, hier nach der Reihenfolge:

```fuga clean value=-9,-18,-27,73,173,273
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(- (let [k 1] (schritte 1)) (let [k 2] (schritte 10)))
;; === swap 3
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(- (schritte 100) (schritte 0))
```

Auch dann geht vor, was gleich aussieht. Das neue `(schritte m)` steht vor den beiden und nimmt keinem seinen Zustand:

```fuga clean value=-19,-38,-57,-44,-55,-66
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(- (let [k 1] (* k (schritte 1))) (let [k 2] (* k (schritte 10))))
;; === swap 3
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(let [m 0]
  (- (schritte m) (+ (schritte 1) (schritte 10))))
```

Nur eine Form, die SWAP-19 zuordnet, nimmt ihren Zustand so mit. Binden die beiden `let` verschiedene Namen, sind sie nicht von derselben Art, und die beiden Aufrufe, die ohne ihre Zahlen gleich aussehen, ordnet SWAP-05 nach der Reihenfolge im Körper:

```fuga clean value=-9,-18,-27,-18,-9,0
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(- (let [k 1] (schritte 1)) (let [j 1] (schritte 10)))
;; === swap 3
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(- (let [j 1] (schritte 10)) (let [k 1] (schritte 1)))
```

Stehen solche Formen ineinander, gilt der Satz von außen nach innen. In jedem Zweig zweier `match` steht ein `let` mit `n`; der Swap vertauscht die `match`, die der Text unterscheidet, und ändert den Schritt des einen, und jedes `n` zählt in seinem `match` weiter:

```fuga clean value=-9,-18,-27,136,245,354
(defenum Licht (Hell) (Dunkel))
(let [a (Hell) b (Hell)]
  (- (match a ((Hell) (+ 0 (let [n (+ (prev n 0) 1)] n))) ((Dunkel) 0))
     (match b ((Hell) (+ 0 (let [n (+ (prev n 0) 10)] n))) ((Dunkel) 0))))
;; === swap 3
(defenum Licht (Hell) (Dunkel))
(let [a (Hell) b (Hell)]
  (- (match b ((Hell) (+ 0 (let [n (+ (prev n 0) 110)] n))) ((Dunkel) 0))
     (match a ((Hell) (+ 0 (let [n (+ (prev n 0) 1)] n))) ((Dunkel) 0))))
```

Auch in einer Form geht der Text vor der Reihenfolge. Der Swap ändert beide `let`, die `x` binden, und stellt in jedem die inneren um; die äußeren ordnet ihre Reihenfolge, und in jedem findet jedes `n` seines über den Text:

```fuga clean value=-18,-36,-54,108,135,162
(- (let [x 1] (- (let [n (+ (prev n 0) x)] n) (let [n (- (prev n 0) x)] n)))
   (let [x 10] (- (let [n (+ (prev n 0) x)] n) (let [n (- (prev n 0) x)] n))))
;; === swap 3
(- (let [x 1] (- (* 2 (let [n (- (prev n 0) x)] n)) (let [n (+ (prev n 0) x)] n)))
   (let [x 10] (- (* 2 (let [n (- (prev n 0) x)] n)) (let [n (+ (prev n 0) x)] n))))
```

Fallen die äußeren Formen weg, bleibt den inneren die Reihenfolge:

```fuga clean value=-9,-18,-27,73,173,273
(- (let [k 1] (let [n (+ (prev n 0) k)] n))
   (let [k 10] (let [n (+ (prev n 0) k)] n)))
;; === swap 3
(- (let [n (+ (prev n 0) 100)] n)
   (let [n (+ (prev n 0) 0)] n))
```

## Modell

```python
HOLDING = ['let', 'if', 'when', 'match', 'xfade', 'prev', 'every-when', 'pulse-every', 'retain']    # the forms whose state a Stelle may fail to tell; chapter 83 adds its own


def home(around, forms, pairs):
    """The innermost of these forms around a spot, as B has it, as far as pairs know it; None where none stands around."""
    x = next((forms[t] for t in reversed(around) if t in forms), None)
    return pairs.get(x, x)
```
