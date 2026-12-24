---
type: rule
id: FAIL-34
title: "Was scheitern kann"
status: decided
decisions:
  - "[[ADR-0125]]"
---
# FAIL-34 Was scheitern kann

> Ein Aufruf kann scheitern, wenn sein Operator ein `!` der Bibliothek oder `raise` ist, wenn im Körper seines `defop` ein Ausdruck steht, der scheitern kann, oder wenn eine Funktion, die er bekommt, es kann. Was in `catch` steht oder zwischen `try` und seinem `:else` oder `:hold`, zählt dabei nicht.

Satz S2a, Johannes' Antwort auf Karte 2 ([[ADR-0125]]). Ein Loch, eine Rekursion und zwei Raster, deren Größe erst zur Laufzeit feststeht, zählen hier nicht mit; die Raster nennt [[FAIL-37]]. `check` zeigt es am `defop`, mit dem, woran es liegt:

```pycon
>>> list(can_fail(gather(read('(defop erster [(xs (List Int))] -> Int\n  (first! xs))\n(erster [1])'))))
[(1, 'erster: first! in Zeile 2')]
>>> list(can_fail(gather(read('(defop erster [(xs (List Int))] -> Int\n  (try (first! xs) :else 0))\n(erster [1])'))))
[]
```

Durch Operatoren hindurch nennt es den Aufruf und das, was darin scheitern kann. Der Ersatz hinter `:else` steht nicht in dem, was `try` fängt:

```pycon
>>> list(can_fail(gather(read('(defop erster [(xs (List Int))] -> Int\n  (first! xs))\n(defop doppelt [(xs (List Int))] -> Int\n  (* 2\n     (erster xs)))\n(doppelt [1])'))))
[(1, 'erster: first! in Zeile 2'), (3, 'doppelt: erster, darin first! in Zeile 2')]
>>> list(can_fail(gather(read('(defop f [(xs (List Int))] -> Int\n  (try (+ 1 2) :else (first! xs)))\n(f [1])'))))
[(1, 'f: first! in Zeile 2')]
```

Bekommt ein Aufruf eine Funktion, die scheitern kann, kann er es auch. Der Operator, der sie nimmt, kann es für sich allein nicht: `zweimal` steht nicht in der Liste, `f` schon.

```pycon
>>> p = '(defop zweimal [(g (Fn [Int] Int)) (x Int)] -> Int (g (g x)))\n(defop f [(xs (List Int))] -> Int\n  (zweimal (fn [i] (at! xs i)) 0))\n(f [1])'
>>> list(can_fail(gather(read(p))))
[(2, 'f: zweimal, darin at! in Zeile 3')]
```

In welcher Folge die Operatoren im Text stehen, ist gleich; ebenso, ob die Funktion einen Namen hat:

```pycon
>>> list(can_fail(gather(read('(defop a [] -> Int (b))\n(defop b [] -> Int (c))\n(defop c [] -> Int (raise "x"))\n(a)'))))
[(1, 'a: b, darin c, darin raise in Zeile 3'), (2, 'b: c, darin raise in Zeile 3'), (3, 'c: raise in Zeile 3')]
>>> p = '(defop zweimal [(g (Fn [Int] Int)) (x Int)] -> Int (g (g x)))\n(defop f [(xs (List Int))] -> Int\n  (let [g (fn [i] (at! xs i))] (zweimal g 0)))\n(f [1])'
>>> list(can_fail(gather(read(p))))
[(2, 'f: at! in Zeile 3')]
```

Ein Vorgabewert zählt zum Körper, wo der Aufruf ihn braucht, und sonst nicht:

```fuga finding=W-HINWEIS-30@3 value=0,2,2
(defop f [:x (x Int :default (at! [1 2] 1)) :z (z Int :default 0)] -> Int (+ x z))
(let [a (f :x 3)
      b (f :z 0)]
  (prev b (prev a 0)))
```

Auch wo nur der Name der Funktion steht, kann der Aufruf scheitern, der sie bekommt. Hier hängt eine Zelle daran ([[FAIL-37]]):

```fuga finding=W-HINWEIS-30@2 value=0,2,2
(let [da (fn [i] (< 0 (at! [1 2] i)))
      n (count (filter [0 1] da))]
  (prev n 0))
```

Führen Namen nur im Kreis zu einander, steht hinter ihnen keine Funktion; der Befund ist der Kreis ([[CYCLE-01]]):

```fuga finding=E-KAUSAL-01@1
(let [x y y x] (+ (at! [1 2] 0) x))
```

## Modell

```python
def can_fail(facts):
    """(line, text) for each defop whose call can fail, and why."""
    found = failing(facts)
    for defop, b in facts.notes.get('defops', []):
        why = next((what for q, (n, what) in sorted(found.items(), key=lambda e: e[0]) if lies_in(q, defop.path) and not caught(q, defop.path, facts)), None)
        if why is not None:
            yield defop.line, f'{b.name}: {why}'
```
