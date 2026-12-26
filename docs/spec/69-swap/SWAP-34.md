---
type: rule
id: SWAP-34
title: "Eine Form ohne Zustand ist kein Verlust"
status: proposed
decisions:
  - "[[ADR-0143]]"
implementation: "`is_loss`: `swap` ([[69-swap]]) fragt es an jeder Zelle, die in der neuen Fassung keinen Platz findet"
---
# SWAP-34 Eine Form ohne Zustand ist kein Verlust

> Mit einer Form, in der weder Zustand noch `(entered?)` steht, auch nicht in einem Operator, den sie aufruft, verliert ein Swap nichts.

Der Satz aus [[ADR-0143]]. Welcher Zweig eines `if` lief, merkt sich der Lauf in jedem Tick, damit ein `(entered?)` danach fragen kann ([[ENTER-04]]). Löscht ein Swap das `if`, hat dieses Bit in Fassung B keinen Platz mehr. Steht in dem `if` nichts, das danach fragt, geht damit nichts verloren, und der Swap gilt ohne `confirm`:

```fuga clean value=1,1,2,40,50
(let [t (+ (prev t 0) 1)]
  (if (< t 3) 1 2))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (* 10 t))
```

Ebenso ein `match`:

```fuga clean value=1,2,3,40,50
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1)]
  (match (if (< t 100) (Intro) (Drop))
    ((Intro) t)
    ((Drop) 0)))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (* 10 t))
```

Die Zweige eines `xfade` ohne `:time` und eines `when` halten dasselbe Bit:

```fuga clean value=1.0,1.0,0.25,0.5,0.5
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)]
  (xfade (if (< t 3) (Hell) (Dunkel)) ((Hell) 1.0) ((Dunkel) 0.25)))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  0.5)
```

```fuga clean value=(),(),(),(),() effects=1->p,2->p,3->p,40->p,50->p
(let [t (+ (prev t 0) 1)]
  (when (< t 100) (send t -> p)))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (send (* 10 t) -> p))
```

Es zählt die Form, zu der der Zweig gehört, nicht, was neben oder um sie steht. Hier zählt `n` daneben weiter, und das `if` darf weg:

```fuga clean value=3,5,8,80,100
(let [t (+ (prev t 0) 1)]
  (+ (let [n (+ (prev n 0) 2)] n)
     (if (< t 3) 1 2)))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (* 10 (let [n (+ (prev n 0) 2)] n)))
```

Steht ein Zähler in der Form, braucht der Swap weiter `confirm` ([[SWAP-12]], [[SWAP-14]]). Hier geht `n` verloren:

```fuga clean value=2,4,6,8,10
(let [t (+ (prev t 0) 1)]
  (if (< t 100)
      (let [n (+ (prev n 0) 2)] n)
      0))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (* 10 t))
```

Der Satz fragt nur, ob einer darin steht. Er gilt deshalb auch dann nicht, wenn der Zweig mit dem Zähler nie lief, und auch nicht, wenn nur das `if` um den Zähler wegfällt und `n` seine Zelle über den Namen findet ([[SWAP-10]]):

```fuga clean value=1,2,3,4,5
(let [t (+ (prev t 0) 1)]
  (if (< t 100)
      t
      (let [n (+ (prev n 0) 2)] n)))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (* 10 t))
```

```fuga clean value=2,4,6,8,10
(let [t (+ (prev t 0) 1)]
  (if (< t 100)
      (let [n (+ (prev n 0) 2)] n)
      0))
;; === swap 3
(let [t (+ (prev t 0) 1)
      n (+ (prev n 0) 2)]
  (* 10 n))
```

Dasselbe gilt für `(entered?)`, gleich an welcher Stelle der Form es steht, hier in der Bedingung:

```fuga clean value=100,2,3,4,5
(let [t (+ (prev t 0) 1)]
  (if (entered?) 100 t))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (* 10 t))
```

Und für beides in einem Operator, den die Form aufruft. `zaehler` zählt, und `neu` fragt, ob der Zweig gerade eintritt ([[DEFOP-17]]):

```fuga clean value=1,2,3,4,5
(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
(let [t (+ (prev t 0) 1)]
  (if (< t 100) (zaehler) 0))
;; === swap 3
(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
(let [t (+ (prev t 0) 1)]
  (* 10 (zaehler)))
```

```fuga clean value=100,2,3,4,5
(defop neu [] -> Bool (entered?))
(let [t (+ (prev t 0) 1)]
  (if (< t 100) (+ t (if (neu) 99 0)) 0))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (* 10 t))
```

Ein Operator, der weder Zustand hat noch fragt, ändert daran nichts, auch wenn in ihm ein `if` steht:

```fuga clean value=1,2,6,40,50
(defop zeig [(d Int)] -> Int (if (< d 3) d (* 2 d)))
(let [t (+ (prev t 0) 1)]
  (if (< t 100) (zeig t) 0))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (* 10 t))
```

Ein `prev` auf einen Namen von außen ist kein Zustand der Form: Es liest die Zelle dort, wo der Name definiert ist ([[PURE-01]], [[DEFOP-20]]). Die Zelle von `t` bleibt, und das `if` darf weg, ebenso ein `for-each`:

```fuga clean value=0,1,2,40,50
(let [t (+ (prev t 0) 1)]
  (if (< t 100) (prev t 0) 9))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (* 10 t))
```

```fuga clean value=0,3,6,40,50
(let [t (+ (prev t 0) 1)]
  (sum (for-each [y [1 2]] (* y (prev t 0)))))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (* 10 t))
```

Eine Funktion ist kein Operator: Sie fragt dort, wo sie steht, und nicht in der Form, die sie aufruft ([[FN-04]]), ebenso der Name eines Operators, der nur liest ([[FN-16]]). `f` steht auf der obersten Ebene, und deren Bit bleibt:

```fuga clean value=1,2,2,40,50
(let [t (+ (prev t 0) 1)
      f (fn [] (entered?))]
  (if (f) 1 2))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (* 10 t))
```

Ein `for-each` merkt sich ebenso, welche Elemente schon da waren ([[EACH-14]]). Ohne Zustand und ohne `(entered?)` darf es weg, auch wo um es herum etwas zählt:

```fuga clean value=3,3,3,7,7
(sum (for-each [y [1 2]] y))
;; === swap 3
7
```

```fuga clean value=[1|2],[2|4],[3|6],[4|40],[5|50]
(let [n (+ (prev n 0) 1)]
  (for-each [y [1 2]] (* n y)))
;; === swap 3
(let [n (+ (prev n 0) 1)]
  [n (* 10 n)])
```

Mit einem Zähler oder einem `(entered?)` darin braucht der Swap `confirm`:

```fuga clean value=3,6,9,12,15
(sum (for-each [y [1 2]] (let [n (+ (prev n 0) y)] n)))
;; === swap 3
7
```

```fuga clean value=20,3,3,3,3
(sum (for-each [y [1 2]] (if (entered?) 10 y)))
;; === swap 3
7
```

Auch eine Methode eines Interfaces hat weder Zustand noch `(entered?)`, sonst wäre sie ein Fehler ([[PURE-22]]). Ein `if` in ihr steht keinem Swap im Weg, ob er den Aufruf ändert oder löscht:

```fuga clean value=3,3,3,30,30
(definterface Stufe [t] (stufe [(x t)] -> t))
(instance Stufe Int (stufe [n] (if (< n 1) 0 n)))
(stufe 3)
;; === swap 3
(definterface Stufe [t] (stufe [(x t)] -> t))
(instance Stufe Int (stufe [n] (if (< n 1) 0 n)))
(* 10 (stufe 3))
```

```fuga clean value=9,9,9,7,7
(definterface Summe [t] (summe [(x t)] -> t))
(defop zweimal [(n Int)] -> Int (sum (for-each [y [1 2]] (if (< y 2) n (* n y)))))
(instance Summe Int (summe [n] (zweimal n)))
(summe 3)
;; === swap 3
7
```

Was der Methode übergeben wird, steht nicht in ihr. Mit dem Aufruf von `zaehler` geht dessen Zelle verloren:

```fuga clean value=1,2,3,4,5
(definterface Stufe [t] (stufe [(x t)] -> t))
(instance Stufe Int (stufe [n] (if (< n 1) 0 n)))
(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
(stufe (zaehler))
;; === swap 3
(definterface Stufe [t] (stufe [(x t)] -> t))
(instance Stufe Int (stufe [n] (if (< n 1) 0 n)))
(stufe 7)
```

Auch eine Island ist eine solche Form. Nach einem Swap hat jede Island, die er behält, ein Bit ([[ENTER-13]]); `a` hält sonst nichts, und der zweite Swap darf sie löschen, wie es der erste gedurft hätte:

```fuga clean value=1,2,3,40,50
(defisland a :tick 60 :out [(n Int :init 0)] (send 3 -> n))
(let [t (+ (prev t 0) 1)] t)
;; === swap 2
(defisland a :tick 60 :out [(n Int :init 0)] (send 4 -> n))
(let [t (+ (prev t 0) 1)] t)
;; === swap 3
(let [t (+ (prev t 0) 1)] (* 10 t))
```

Fragt sie nach `(entered?)`, braucht der Swap `confirm`:

```fuga clean value=1,2,3,4,5
(defisland a :tick 60 :out [(n Int :init 0)] (send (if (entered?) 3 4) -> n))
(let [t (+ (prev t 0) 1)] t)
;; === swap 3
(let [t (+ (prev t 0) 1)] (* 10 t))
```

Findet der Swap den Zweig in Fassung B, nimmt er das Bit mit, auch wenn in Fassung A niemand danach fragt. Ein `(entered?)`, das er dort hineinschreibt, ist deshalb nicht wahr ([[ENTER-15]]):

```fuga clean value=1,2,3,40,50
(let [t (+ (prev t 0) 1)]
  (if (< t 100) t 0))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (if (< t 100) (if (entered?) 100 (* 10 t)) 0))
```

Der Satz fragt nicht, warum die Form in Fassung B keinen Platz hat. Heißt ihre Bindung dort anders ([[SWAP-04]]), ist sie für den Swap gelöscht und neu geschrieben: Der Swap gilt, und der Zweig tritt ein ([[ENTER-14]]). Ein `(entered?)`, das B hineinschreibt, ist deshalb einmal wahr:

```fuga clean value=1,2,3,1000,5
(let [t (+ (prev t 0) 1)
      x (if (< t 100) t 0)]
  x)
;; === swap 3
(let [t (+ (prev t 0) 1)
      y (if (< t 100) (if (entered?) 1000 t) 0)]
  y)
```

Zustand auf der GPU, den ein Swap ohne Bestätigung verlieren darf, macht auch die Form darum nicht zu einem Verlust; die Beispiele stehen in [[SWAP-58]].

Von zwei Aufrufen zählt jeder für sich. Der Zweig in `halt` lief in keinem, aber in dem mit `t` hielte er eine Zahl ([[SWAP-58]]), und Fassung A läuft weiter:

```fuga clean value=2x1[1.0;1.0],2x1[4.0;4.0],2x1[9.0;9.0],2x1[16.0;16.0] size=2x1
(defop halt [(x a) (c Bool)] -> a (if c (let [y x] (prev y y)) x))
(let [t (+ (prev t 0.0) 1.0)
      b (halt (fill (rel 1.0) t) (> t 9.0))
      z (halt t (> t 9.0))]
  (* z b))
;; === swap 2
(defop halt [(x a) (c Bool)] -> a (if c (let [y x] (prev y y)) x))
(let [t (+ (prev t 0.0) 1.0)
      b (halt (fill (rel 1.0) t) (> t 9.0))]
  (+ 1000.0 b))
```

## Modell

```python
def holds_state(form, calls, side, light):
    """Has this form, in the operator to which these calls lead, state or an (entered?), itself or in an operator it calls, but
    for the state in light (fleeting)? A prev on a name bound outside it reads the cell there and is no state of the form
    (PURE-01)."""
    outside = [p.place for p in foreign_prevs(form, side.facts)]
    return any(lies_in(place, root) and place not in outside and (place, around) not in light
               for root, around in bodies_from([(form.path, calls)], side) for place in state_places(side.facts))


def is_loss(cell, side, island):
    """Is it a loss that B has no place for this cell of A? The bit of a branch, an element or an island is one only where
    the form it belongs to has an (entered?) or state that a swap may not lose just so (SWAP-58)."""
    facts, (place, name) = side.facts, cell
    if name not in (ENTRY, ENTRIES):
        return True
    at = site(cell) if place and isinstance(place[-1], tuple) else site(cell)[:-1]
    forms = [node_at(facts, at)] if place else body_of(facts.top, island)
    light = fleeting(side, island)
    return any(holds_state(form, calls_around(cell), side, light) for form in forms)
```
