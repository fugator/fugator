---
type: rule
id: SWAP-71
title: "Wo aus zwei gleichen defop einer wird"
status: decided
decisions:
  - "[[ADR-0183]]"
implementation: "`kin_of` ([[SWAP-04]]) gibt beiden einen Namen"
---
# SWAP-71 Wo aus zwei gleichen defop einer wird

> Fällt ein `defop` weg, den genau ein anderes Modul schon gleich enthält, ordnet der Swap seine Aufrufe zu, als hieße er wie der dort.

Satz aus [[ADR-0183]], so wie er bis dahin als Auslegung hier stand. „Wandert ein `defop` unverändert in ein anderes Modul, behält jede Instanz ihre Zellen“ (Dokument des Pakets, P15; [[ADR-0074]]). Der sagt nicht, ob ein Modul, das ihn schon hatte, ein anderes ist, in das er wandert. Hier ist es eines, und für die Aufrufe beider gilt, was [[SWAP-43]] für einen umbenannten sagt:

```fuga clean value=[1|10],[2|20],[3|30],[4|40],[5|50]
(module haupt)
(use a :as x)
(use c :as y)
[(x/zaehler 1) (y/zaehler 10)]
;; ---
(module a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; ---
(module c)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; === swap 3
(module haupt)
(use c)
[(zaehler 1) (zaehler 10)]
;; ---
(module c)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
```

Unter ihnen gilt [[SWAP-05]], also zuletzt die Reihenfolge, auch wenn der Aufruf des anderen vorn steht. Der erste hält hier die 3 und der zweite die 30:

```fuga clean value=[1|10],[2|20],[3|30],[5|50],[7|70]
(module haupt)
(use a :as x)
(use c :as y)
[(y/zaehler 1) (x/zaehler 10)]
;; ---
(module a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; ---
(module c)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; === swap 3
(module haupt)
(use c)
[(zaehler 2) (zaehler 20)]
;; ---
(module c)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
```

Ändert sich dabei die Folge der Aufrufe, findet jeder seinen am Text:

```fuga clean value=[10|1],[20|3],[30|6],[10|40],[15|50]
(module haupt)
(use a :as x)
(use c :as y)
(let [t (+ (prev t 0) 1)]
  [(x/zaehler 10) (y/zaehler t)])
;; ---
(module a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; ---
(module c)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; === swap 3
(module haupt)
(use c)
(let [t (+ (prev t 0) 1)]
  [(zaehler t) (zaehler 10)])
;; ---
(module c)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
```

Fällt mit dem `defop` auch sein Aufruf weg, ist es wie bei zwei Aufrufen eines Operators: Der, der bleibt, hält die Zelle des ersten, und die andere ist verloren ([[SWAP-12]]):

```fuga clean value=[1|10],[2|20],[3|30],[13],[23]
(module haupt)
(use a :as x)
(use c :as y)
[(x/zaehler 1) (y/zaehler 10)]
;; ---
(module a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; ---
(module c)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; === swap 3 confirm
(module haupt)
(use c :as y)
[(y/zaehler 10)]
;; ---
(module c)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
```

Fallen zwei weg, die derselbe dort enthält, gilt es für beide, und der dort verliert dabei nichts, auch wenn nur er gerufen wird:

```fuga clean value=100,200,300,300,300
(module haupt)
(use a :as x)
(use b :as y)
(use c :as z)
(z/zaehler 100)
;; ---
(module a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; ---
(module b)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; ---
(module c)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; === swap 3
(module haupt)
(use c :as z)
(z/zaehler 0)
;; ---
(module c)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
```

Enthalten ihn zwei andere, sagt nichts, welcher er ist. Seine Zelle ist verloren, und ohne `confirm` lehnt der Swap ab:

```fuga clean value=1,2,3,4,5
(module haupt)
(use a)
(use b :as y)
(use c :as z)
(zaehler 1)
;; ---
(module a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; ---
(module b)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; ---
(module c)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; === swap 3
(module haupt)
(use b)
(use c :as z)
(* 10 (zaehler 1))
;; ---
(module b)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; ---
(module c)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
```
