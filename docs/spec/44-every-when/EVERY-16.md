---
type: rule
id: EVERY-16
title: "Ein geänderter reiner Körper läuft einmal"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "N6"
---
# EVERY-16 Ein geänderter reiner Körper läuft einmal

> Nach einem Swap läuft ein geänderter `every-when`-Körper einmal, wenn er rein ist.

Aus N6, Satz 1 ([[ADR-0074]], Satz N53). F5 mit dem Körper `(* 2 x)`: Fassung B ändert ihn nach Tick 2; er läuft in Tick 3, ohne dass seine Bedingung gilt, und wartet dann wieder auf sie:

```fuga clean value=10,10,60,60,100,100
(let [t (+ (prev t 0) 1)
      x (* 10 t)
      h (every-when (= t 5) x)]
  h)
;; === swap 2
(let [t (+ (prev t 0) 1)
      x (* 10 t)
      h (every-when (= t 5) (* 2 x))]
  h)
```

Jedes Element eines `for-each` und jeder Aufruf eines `defop` hat ein eigenes `every-when` mit eigenem gehaltenen Wert ([[EACH-13]], [[DEFOP-03]]), und der geänderte Körper läuft in jedem einmal:

```fuga clean value=[10|20],[10|20],[10|20],[100|200],[100|200]
(for-each [x [1 2]] (let [s (every-when (= x 9) (* 10 x))] s))
;; === swap 3
(for-each [x [1 2]] (let [s (every-when (= x 9) (* 100 x))] s))
```

```fuga clean value=[10|20],[10|20],[10|20],[100|200],[100|200]
(defop f [(x Int)] -> Int (let [s (every-when (= x 9) (* 10 x))] s))
[(f 1) (f 2)]
;; === swap 3
(defop f [(x Int)] -> Int (let [s (every-when (= x 9) (* 100 x))] s))
[(f 1) (f 2)]
```

## Modell

`swap` ([[69-swap]]) schreibt den Ort jedes `every-when` auf, in jedem Element und jeder Instanz, dessen Körper es ändert ([[EVERY-20]]) und der rein ist ([[EVERY-18]]). `forced` sagt `eval_every_when` ([[EVERY-02]]), dass der Körper läuft, auch wenn seine Bedingung nicht gilt; sobald er läuft, vergisst die Island seinen Ort (`ran_once`). So läuft er einmal, im ersten Tick nach dem Swap, in dem das `every-when` rechnet. Hier rechnet es nur in den ersten zwei von je vier Ticks; der geänderte Körper läuft in Tick 4, dem ersten davon nach dem Swap:

```fuga clean value=10,0,0,80,80,0
(let [t (+ (prev t 0) 1)]
  (if (< (mod t 4) 2)
    (every-when (= t 10) (* 10 t))
    0))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (if (< (mod t 4) 2)
    (every-when (= t 10) (* 20 t))
    0))
```

Rechnen die Elemente in verschiedenen Ticks, läuft er in jedem im ersten Tick, in dem es selbst rechnet, hier im zweiten Element in Tick 4 und im ersten in Tick 5:

```fuga clean value=[10|0],[0|20],[10|0],[0|200],[100|0],[0|200]
(let [t (+ (prev t 0) 1)]
  (for-each [x [1 2]]
    (if (= (mod t 2) (mod x 2)) (every-when (= t 99) (* 10 x)) 0)))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (for-each [x [1 2]]
    (if (= (mod t 2) (mod x 2)) (every-when (= t 99) (* 100 x)) 0)))
```

Kommt ein weiterer Swap, bevor der geänderte Körper lief, läuft er danach, auch wenn dieser Swap am Körper nichts ändert; für einen Swap, der gar nichts ändert, sagt das [[ZS-26]]. Der erste Swap macht hier aus der 10 eine 20, und eine Bindung davor verschiebt das `every-when`; der zweite gibt nur der 2 einen Namen, und das `every-when` rechnet erst in Tick 4 wieder:

```fuga clean value=10,0,0,80,80,0
(let [t (+ (prev t 0) 1)
      h (if (< (mod t 4) 2) (every-when (= t 10) (* 10 t)) 0)]
  h)
;; === swap 1
(let [n 4
      t (+ (prev t 0) 1)
      h (if (< (mod t n) 2) (every-when (= t 10) (* 20 t)) 0)]
  h)
;; === swap 2
(let [n 4
      m 2
      t (+ (prev t 0) 1)
      h (if (< (mod t n) m) (every-when (= t 10) (* 20 t)) 0)]
  h)
```

Ist der Körper nach dem weiteren Swap nicht mehr rein, läuft er nicht, sondern wartet auf seine Bedingung ([[EVERY-18]]). Hier bekommt `g`, das er aufruft, mit dem zweiten Swap einen Zustand, und das `every-when` hält in Tick 4 seinen alten Wert:

```fuga clean value=10,0,0,10,10,0
(defop g [(x Int)] -> Int x)
(let [t (+ (prev t 0) 1)]
  (if (< (mod t 4) 2) (every-when (= t 10) (* 10 (g t))) 0))
;; === swap 1
(defop g [(x Int)] -> Int (* 2 x))
(let [t (+ (prev t 0) 1)]
  (if (< (mod t 4) 2) (every-when (= t 10) (* 10 (g t))) 0))
;; === swap 2
(defop g [(x Int)] -> Int (+ x (prev x 0)))
(let [t (+ (prev t 0) 1)]
  (if (< (mod t 4) 2) (every-when (= t 10) (* 10 (g t))) 0))
```

Eine Island, die nach einem Neustart mit `:resume true` weiterrechnet, rechnet, als hätte sie nicht angehalten ([[STORE-23]]); auch dort läuft der Körper noch. `a` rechnet das `every-when` in ihrem fünften Tick, und `main` liest ihn einen Tick später:

```fuga clean value=0,10,0,0,0,100,100,0
(defisland a :tick 60 :resume true
  :out [(o Int :init 0)]
  (let [t (+ (prev t 0) 1)]
    (send (if (< (mod t 5) 2) (every-when (= t 99) (* 10 t)) 0) -> o)))
(port a o)
;; === swap 2
(defisland a :tick 60 :resume true
  :out [(o Int :init 0)]
  (let [t (+ (prev t 0) 1)]
    (send (if (< (mod t 5) 2) (every-when (= t 99) (* 20 t)) 0) -> o)))
(port a o)
;; === restart 3
```

```python
def forced(node, run):
    """Does the body run because a swap changed it and it has not run since?"""
    islands = run.island.islands
    return islands is not None and node.path in islands.forced.get(run.island.name, ())


def ran_once(node, run):
    """The body runs: after this, the swap no longer makes it run."""
    if run.island.islands is not None:
        run.island.islands.forced.get(run.island.name, set()).discard(node.path)


FORCED.append(forced)
RUNNING.append(ran_once)
```
