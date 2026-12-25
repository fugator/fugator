---
type: rule
id: INCR-12
title: "Wann sich eine Funktion geändert hat"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "nf-abschluss.md Abschnitt 5, Punkt 2 (NF Schritt 3, erster Teil, entschieden am 03.12.2026)"
implementation: "`value_of` in [[INCR-10]], `inputs` in [[INCR-09]]; eine Deklaration, die eine Form nennt, die liest (`READING` in [[INCR-09]]), mit ihrem Text (`code_of` in [[INCR-09]]) und mit dem, was die Form aus ihr liest (`Report.read` in [[71-incremental]])"
---
# INCR-12 Wann sich eine Funktion geändert hat

> Eine Funktion hat sich geändert, wenn sich etwas geändert hat, das sie einfängt oder liest; ebenso eine Deklaration, die ein Aufruf nennt, mit ihren Daten und Delegates.

Aus `nf-abschluss.md` Abschnitt 5, Punkt 2, wörtlich; `kern.md` 7 Nr. 14 lässt „mit ihren Daten und Delegates“ weg (Z2, [[ADR-0085]]). Was ein `fn` einfängt, ist ein Eingang dessen, der ihn bekommt. `f` fängt `g` ein, und `g` ändert sich in Tick 3:

```fuga clean value=6,6,12,12
(let [n (+ (prev n 0) 1)
      g (if (< n 3) 1 2)
      f (fn [a x] (+ a (* x g)))]
  (fold 0 [1 2 3] f))
```

```pycon
>>> report('''(let [n (+ (prev n 0) 1)
...       g (if (< n 3) 1 2)
...       f (fn [a x] (+ a (* x g)))]
...   (fold 0 [1 2 3] f))''')
L S L S  (fold 0 [1 2 3] f)
L S S S  [1 2 3]
```

Ohne den Satz stünde der `fold` in Tick 3, und ein Lauf, der stehen lässt, gäbe 6, 6, 6, 6 ([[ZS-30]]). Der bloße Name eines Operators ist eine Funktion, die nichts einfängt ([[FN-16]]); sie ändert sich, wenn ein Swap den Operator ändert:

```fuga clean value=3,3,6,6
(defop plus [(a Int) (x Int)] -> Int (+ a x))
(fold 0 [1 2] plus)
;; === swap 2
(defop plus [(a Int) (x Int)] -> Int (+ a (* x 2)))
(fold 0 [1 2] plus)
```

```pycon
>>> report('''(defop plus [(a Int) (x Int)] -> Int (+ a x))
... (fold 0 [1 2] plus)
... ;; === swap 2
... (defop plus [(a Int) (x Int)] -> Int (+ a (* x 2)))
... (fold 0 [1 2] plus)''')
L S L S  (fold 0 [1 2] plus)
L S S S  [1 2]
```

Dasselbe gilt, wo ein Name im `let` den Operator nennt, und bei einer Methode, wenn ein Swap die Instanz ändert, die ihr Typ dort nimmt ([[IFACE-11]]):

```fuga clean value=3,3,6,6
(defop plus [(a Int) (x Int)] -> Int (+ a x))
(let [f plus] (fold 0 [1 2] f))
;; === swap 2
(defop plus [(a Int) (x Int)] -> Int (+ a (* x 2)))
(let [f plus] (fold 0 [1 2] f))
```

```pycon
>>> report('''(defop plus [(a Int) (x Int)] -> Int (+ a x))
... (let [f plus] (fold 0 [1 2] f))
... ;; === swap 2
... (defop plus [(a Int) (x Int)] -> Int (+ a (* x 2)))
... (let [f plus] (fold 0 [1 2] f))''')
L S L S  (fold 0 [1 2] f)
L S S S  [1 2]
```

```fuga clean value=3,3,6,6
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(instance Mischen Int (mischen [a b] (+ a b)))
(let [f mischen] (fold 0 [1 2] f))
;; === swap 2
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(instance Mischen Int (mischen [a b] (+ a (* b 2))))
(let [f mischen] (fold 0 [1 2] f))
```

```pycon
>>> report('''(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
... (instance Mischen Int (mischen [a b] (+ a b)))
... (let [f mischen] (fold 0 [1 2] f))
... ;; === swap 2
... (definterface Mischen [t] (mischen [(a t) (b t)] -> t))
... (instance Mischen Int (mischen [a b] (+ a (* b 2))))
... (let [f mischen] (fold 0 [1 2] f))''')
L S L S  (fold 0 [1 2] f)
L S S S  [1 2]
```

Es zählt, welchen Code jeder Aufruf nimmt. Hier tauschen zwei Instanzen ihre Körper, und der `fold` läuft:

```fuga clean value=12,12,21,21
(definterface Stufe [t] (stufe [(x t)] -> Int))
(instance Stufe Int (stufe [x] 1))
(instance Stufe Bool (stufe [x] 2))
(fold 0 [1] (fn [a x] (+ (* 10 (stufe x)) (stufe true))))
;; === swap 2
(definterface Stufe [t] (stufe [(x t)] -> Int))
(instance Stufe Int (stufe [x] 2))
(instance Stufe Bool (stufe [x] 1))
(fold 0 [1] (fn [a x] (+ (* 10 (stufe x)) (stufe true))))
```

```pycon
>>> report('''(definterface Stufe [t] (stufe [(x t)] -> Int))
... (instance Stufe Int (stufe [x] 1))
... (instance Stufe Bool (stufe [x] 2))
... (fold 0 [1] (fn [a x] (+ (* 10 (stufe x)) (stufe true))))
... ;; === swap 2
... (definterface Stufe [t] (stufe [(x t)] -> Int))
... (instance Stufe Int (stufe [x] 2))
... (instance Stufe Bool (stufe [x] 1))
... (fold 0 [1] (fn [a x] (+ (* 10 (stufe x)) (stufe true))))''')
L S L S  (fold 0 [1] (fn [a x] (+ (* 10 (stufe x)) (stufe true))))
L S S S  [1]
```

Eine Deklaration, die ein Aufruf nennt, gehört zum Code dessen, der den Aufruf rechnet: `(stored a)` nennt die Deklaration `a` und liest ihr `:else`, solange nichts gespeichert ist ([[STORE-03]]). Der Swap ändert sie für Tick 3, und der `for-each` läuft. Was `:else` rechnet, gehört nicht zu `main` ([[TICK-05]]) und steht nicht im Bericht:

```fuga clean value=[2|4],[2|4],[3|6],[3|6]
(Stored a :type Int :else 2)
(for-each [i [1 2]] (* i (stored a)))
;; === swap 2
(Stored a :type Int :else (count [1 2 3]))
(for-each [i [1 2]] (* i (stored a)))
```

```pycon
>>> report('''(Stored a :type Int :else 2)
... (for-each [i [1 2]] (* i (stored a)))
... ;; === swap 2
... (Stored a :type Int :else (count [1 2 3]))
... (for-each [i [1 2]] (* i (stored a)))''')
L S L S  (for-each [i [1 2]] (* i (stored a)))
L S S S  [1 2]
```

Er läuft auch, wo der Swap die Deklaration ändert und das, was `(stored a)` gibt, gleich bleibt:

```fuga clean value=[2|4],[2|4],[2|4],[2|4]
(Stored a :type Int :else 2)
(for-each [i [1 2]] (* i (stored a)))
;; === swap 2
(Stored a :type Int :else (+ 1 1))
(for-each [i [1 2]] (* i (stored a)))
```

```pycon
>>> report('''(Stored a :type Int :else 2)
... (for-each [i [1 2]] (* i (stored a)))
... ;; === swap 2
... (Stored a :type Int :else (+ 1 1))
... (for-each [i [1 2]] (* i (stored a)))''')
L S L S  (for-each [i [1 2]] (* i (stored a)))
L S S S  [1 2]
```

Ebenso die Deklaration einer Datei:

```pycon
>>> report('''(Sound a :file "a.wav")
... [(seconds (duration a))]
... ;; === swap 2
... (Sound a :file "b.wav")
... [(seconds (duration a))]''')
L S L S  [(seconds (duration a))]
```

Heißt eine Liste wie die Deklaration, zählt `count` die Liste ([[COLL-18]]), und was der Swap an der Deklaration ändert, geht den Ausdruck nichts an:

```pycon
>>> report('''(Images a :folder "a/")
... (let [a [1 2]] (count a))
... ;; === swap 2
... (Images a :folder "b/")
... (let [a [1 2]] (count a))''')
L S S S  [1 2]
L S S S  (count a)
```
