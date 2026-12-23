---
type: rule
id: SWAP-12
title: "Ein Verlust braucht eine Bestätigung"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "Schritt 6"
---
# SWAP-12 Ein Verlust braucht eine Bestätigung

> Nicht Flüchtiges ist ein Verlust und braucht eine Bestätigung.

Aus Schritt 6, Satz 1, ohne den Teil zum Plan ([[ADR-0074]], Satz N43); den Plan kennt das Modell nicht (Kasten `hints`). Flüchtig ist nach B1 Regel 1 Zustand auf der GPU, den das Modell nicht übernimmt (Kasten `gpu-state` in [[69-swap]]); jede Zelle auf der CPU ist nicht flüchtig (P13 im Dokument des Pakets). Z7, *Umbenannte Bindung*: Die Zelle von `n` geht verloren; mit `confirm` gilt der Swap ([[SWAP-14]]):

```fuga clean value=1,2,3,10,20,30
(let [n (+ (prev n 0) 1)]
  n)
;; === swap 3 confirm
(let [zahl (+ (prev zahl 0) 1)]
  (* 10 zahl))
```

Eine Bindung, deren Wert kein `prev` liest und auch kein `readback`, das ebenso zurückblickt ([[GPU-49]]), ist keine Zelle: Getauscht werden nur Zellen und Host-Zustand (E16 Regel 1), und jeder Tick rechnet sie neu. Ihr Name darf sich ohne Bestätigung ändern:

```fuga clean value=2,4,6,12,15,18
(let [t (+ (prev t 0) 1)
      x (* 2 t)]
  x)
;; === swap 3
(let [t (+ (prev t 0) 1)
      y (* 3 t)]
  y)
```

Umgekehrt geht eine Zelle auch dort verloren, wo ihre Bindung bleibt, aber kein `prev` mehr sie liest: `takt` ist in Fassung B keine Zelle, die den Stand übernehmen könnte. Ohne `confirm` läuft Fassung A weiter:

```fuga clean value=1,2,3,4,5,6
(let [takt (+ (prev takt 0) 1)]
  takt)
;; === swap 4
(let [takt 7]
  (* 100 takt))
```

```fuga clean value=1,2,3,4,700,700
(let [takt (+ (prev takt 0) 1)]
  takt)
;; === swap 4 confirm
(let [takt 7]
  (* 100 takt))
```

Ebenso im Körper eines Elements:

```fuga clean value=[1|2],[2|4],[3|6],[4|8],[5|10],[6|12]
(for-each [x [1 2]] (let [k (+ (prev k 0) x)] k))
;; === swap 3
(for-each [x [1 2]] (let [k (* 5 x)] k))
```

Auch der Name, den ein `for-each` an jedes Element bindet, ist eine Zelle, wo ein `prev` ihn liest ([[EACH-13]]). Heißt er in Fassung B anders, ist sie verloren wie die jeder anderen umbenannten Bindung:

```fuga clean value=[10|20],[11|22],[11|22],[11|22],[11|22],[11|22]
(for-each [x [1 2]] (+ (* 10 x) (prev x 0)))
;; === swap 3
(for-each [y [1 2]] (+ (* 10 y) (prev y 0)))
```

```fuga clean value=[10|20],[11|22],[11|22],[10|20],[11|22],[11|22]
(for-each [x [1 2]] (+ (* 10 x) (prev x 0)))
;; === swap 3 confirm
(for-each [y [1 2]] (+ (* 10 y) (prev y 0)))
```

Liest ihn kein `prev`, darf er anders heißen:

```fuga clean value=[1|2],[1|2],[1|2],[10|20],[10|20],[10|20]
(for-each [x [1 2]] x)
;; === swap 3
(for-each [y [1 2]] (* 10 y))
```

Ebenso ein Name, den ein Muster bindet. Das `match` mit `(+ x (prev x 0))` in Fassung B findet das erste in A, denn sein Text ist unverändert ([[SWAP-19]]); für das zweite bleibt das, in dem kein `prev` mehr `x` liest:

```fuga clean value=11,22,22,22,22
(defenum Taste (Druck (staerke Int)))
(+ (match (Druck 1) ((Druck x) (+ x (prev x 0))))
   (match (Druck 10) ((Druck x) (+ x (prev x 0)))))
;; === swap 3
(defenum Taste (Druck (staerke Int)))
(+ (match (Druck 1) ((Druck x) (* 100 x)))
   (match (Druck 10) ((Druck x) (+ x (prev x 0)))))
```

Der Name eines Eingangs steht für das, was er liest ([[PORT-20]]), und ist hier ein Name wie jeder andere. Liest ihn ein `prev`, hält er eine Zelle, und ohne `prev` in Fassung B ist sie verloren; `b` rechnet weiter wie vorher:

```fuga clean value=0,0,1,3,5,7
(defisland a :tick 60 :out [(n Int :init 0)] (let [t (+ (prev t 0) 1)] (send t -> n)))
(defisland b :tick 60 :in [(n Int :from a)] :out [(m Int :init 0)] (send (+ n (prev n 0)) -> m))
(port b m)
;; === swap 3
(defisland a :tick 60 :out [(n Int :init 0)] (let [t (+ (prev t 0) 1)] (send t -> n)))
(defisland b :tick 60 :in [(n Int :from a)] :out [(m Int :init 0)] (send (* 100 n) -> m))
(port b m)
```

Liest ihn keines, darf der Eingang wegfallen:

```fuga clean value=0,0,1,2,7,7
(defisland a :tick 60 :out [(n Int :init 0)] (let [t (+ (prev t 0) 1)] (send t -> n)))
(defisland b :tick 60 :in [(n Int :from a)] :out [(m Int :init 0)] (send n -> m))
(port b m)
;; === swap 3
(defisland a :tick 60 :out [(n Int :init 0)] (let [t (+ (prev t 0) 1)] (send t -> n)))
(defisland b :tick 60 :out [(m Int :init 0)] (send 7 -> m))
(port b m)
```

Auch in einer Methode eines Interfaces liegt kein Zustand: Sie ist umgebungsfrei, und hätte sie einen, wäre das ein Fehler ([[PURE-22]]). Welcher Zweig in ihr lief, merkt sich der Lauf trotzdem; verloren geht damit nichts, und der Swap braucht kein `confirm`:

```fuga clean value=3,3,3,30,30
(definterface Stufe [t] (stufe [(x t)] -> t))
(instance Stufe Int (stufe [n] (if (< n 1) 0 n)))
(stufe 3)
;; === swap 3
(definterface Stufe [t] (stufe [(x t)] -> t))
(instance Stufe Int (stufe [n] (if (< n 1) 0 n)))
(* 10 (stufe 3))
```

Ebenso, was ein Operator tut, den die Methode aufruft, und die Elemente eines `for-each` in ihr. Hier fällt der Aufruf der Methode ganz weg:

```fuga clean value=9,9,9,7,7
(definterface Summe [t] (summe [(x t)] -> t))
(defop zweimal [(n Int)] -> Int (sum (for-each [y [1 2]] (if (< y 2) n (* n y)))))
(instance Summe Int (summe [n] (zweimal n)))
(summe 3)
;; === swap 3
7
```

Was der Methode übergeben wird, liegt nicht in ihr. Mit dem Aufruf von `zaehler` geht dessen Zelle verloren, und ohne `confirm` lehnt der Swap ab:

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

Ein Name, den ein Ablauf hält ([[STEP-22]]), ist dagegen Zustand, auch wenn kein `prev` ihn liest; solche Namen nennt `KEPT`.

## Modell

```python
KEPT = []                 # functions(facts) -> {(the place of the form that binds it, name)} for each name that keeps its value without a prev (chapter 91)


def names_cell(cell, bindings, side):
    """Is it the cell of a name that one of these bindings binds?"""
    return (site(cell), cell[1]) in {(cell_place(b, side.facts), b.name) for b in bindings}


def keeps_value(cell, side):
    """Is it the cell of a name that a prev reads (cell_of in PREV-02), or a readback, which looks back like one (GPU-49),
    or one that keeps its value without (KEPT)?"""
    return (names_cell(cell, [u.binding for u in side.facts.uses if u.in_prev and u.binding], side)
            or any((site(cell), cell[1]) in kept(side.facts) for kept in KEPT))


def in_method(cell, side):
    """Does it lie in a method of an interface or in an operator that one calls, where no state lies (PURE-22)?"""
    around = [written(cell[0][:i]) for i in range(len(cell[0]))]
    return any(lies_in(p, node.path) for p in around for node in side.facts.notes.get('instance-forms', []))


def computed_anew(cell, side):
    """Is it no cell that a swap takes over, but a name that a form binds and nothing keeps, computed anew in each tick, or
    what the run notes in a method?"""
    return names_cell(cell, side.facts.bindings, side) and not keeps_value(cell, side) or in_method(cell, side)
```
