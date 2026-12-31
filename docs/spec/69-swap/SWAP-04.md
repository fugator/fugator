---
type: rule
id: SWAP-04
title: "Gleiche Bindung und gleicher Operator"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "Schritt 3a"
---
# SWAP-04 Gleiche Bindung und gleicher Operator

> Instanzen von Operatoren mit Zustand, von außen nach innen: (a) gleiche Bindung und gleicher Operator.

Aus Schritt 3a ([[ADR-0074]], Satz N35); N2 bis N5 im Dokument des Pakets zählen die Schritte. Eine Instanz ist ein Aufruf eines `defop`, dessen Körper Zustand hat ([[DEFOP-08]]), und jedes `for-each` ([[SWAP-07]]). Z7, *Operator mit Zustand an seiner Bindung*: Der Körper von `schritte` ändert sich, der Aufruf an `s` bleibt, und `n` zählt weiter:

```fuga clean value=1,2,3,5,7,9
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(let [s (schritte 1)] s)
;; === swap 3
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) (* 2 d))] n))
(let [s (schritte 1)] s)
```

Im Körper einer Instanz gelten dieselben Schritte, für eine Instanz in einer Instanz von außen nach innen:

```fuga clean value=1,2,3,5,7,9
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(defop aussen [(d Int)] -> Int
  (let [s (schritte d)] s))
(let [a (aussen 1)] a)
;; === swap 3
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(defop aussen [(d Int)] -> Int
  (let [s (schritte (* 2 d))] s))
(let [a (aussen 1)] a)
```

Ein Aufruf in einem `|>` ist eine Instanz wie der, für den er steht ([[DEFOP-31]]):

```fuga clean value=1,2,3,5,7,9
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(let [s (|> 1 (schritte))] s)
;; === swap 3
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(let [s (|> 2 (schritte))] s)
```

Steht der Name eines Operators als Funktion da ([[FN-16]]), ist er eine Instanz an dieser Stelle. In `zeig` merkt sich eine Zelle, welcher Zweig lief ([[ENTER-12]]); beide Male findet der Swap sie wieder. Ein Verlust wäre sie auch sonst nicht, denn nichts fragt nach ihr ([[SWAP-34]]):

```fuga clean value=1,2,6,9,11,13
(defop zeig [(d Int)] -> Int (if (< d 3) d (* 2 d)))
(let [t (+ (prev t 0) 1) g zeig] (g t))
;; === swap 3
(defop zeig [(d Int)] -> Int (if (< d 3) d (* 2 d)))
(let [t (+ (prev t 0) 1) g zeig] (+ 1 (g t)))
```

```fuga clean value=3,3,3,6,6,6
(defop plus [(a Int) (d Int)] -> Int (if (< a 3) (+ a d) (* 2 d)))
(fold 0 [1 2] plus)
;; === swap 3
(defop plus [(a Int) (d Int)] -> Int (if (< a 3) (+ a d) (* 2 d)))
(fold 0 [1 2 3] plus)
```

Ebenso ein Aufruf in einem Teil eines Ausdrucks:

```fuga clean value=1,1,1,101,101,101
(defop zeig [(d Int)] -> Int (if (< d 3) d (* 2 d)))
(+ 0 (zeig 1))
;; === swap 3
(defop zeig [(d Int)] -> Int (if (< d 3) d (* 2 d)))
(+ 100 (zeig 1))
```

Fällt die Bindung weg, an der ein Aufruf stand, ist es nicht mehr dieselbe Instanz: `(schritte 1)` stand an `s` und steht in Fassung B an keiner Bindung. Die Zelle ist verloren ([[SWAP-12]]), und ohne `confirm` lehnt der Swap ab:

```fuga clean value=1,2,3,4,5,6
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(let [s (schritte 1)] s)
;; === swap 3
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(* 10 (schritte 1))
```

Kommt um eine Instanz herum ein Operator dazu, bleibt sie dieselbe, und der neue beginnt von vorn:

```fuga clean value=1,2,3,7,12
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(zaehler 1)
;; === swap 2
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(defop summe [(x Int)] -> Int (let [m (+ (prev m 0) x)] m))
(summe (zaehler 1))
```

„Wandert ein `defop` unverändert in ein anderes Modul, behält jede Instanz ihre Zellen“ (Dokument des Pakets, P15; [[ADR-0074]]). Hier heißt sein Modul in Fassung B anders:

```fuga clean value=1,2,3,40,50,60
(module haupt)
(use a)
(zaehler 1)
;; ---
(module a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; === swap 3
(module haupt)
(use b)
(* 10 (zaehler 1))
;; ---
(module b)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
```

Hier zieht er aus dem Programm in ein eigenes Modul um, mit dem Record, den seine Zelle hält, und dem Fall eines Enums:

```fuga clean value=1,2,3,40,50,60
(defenum Lage (Auf (n Int)) (Ab))
(defrecord Stand (lage Lage))
(defop zaehler [(s Int)] -> Int
  (let [z (Stand :lage (Auf (+ (let [v (prev z (Stand :lage (Ab)))]
                                 (match v.lage ((Auf k) k) ((Ab) 0))) s)))]
    (match z.lage ((Auf k) k) ((Ab) 0))))
(zaehler 1)
;; === swap 3
(module haupt)
(use zeug)
(* 10 (zaehler 1))
;; ---
(module zeug)
(defenum Lage (Auf (n Int)) (Ab))
(defrecord Stand (lage Lage))
(defop zaehler [(s Int)] -> Int
  (let [z (Stand :lage (Auf (+ (let [v (prev z (Stand :lage (Ab)))]
                                 (match v.lage ((Auf k) k) ((Ab) 0))) s)))]
    (match z.lage ((Auf k) k) ((Ab) 0))))
```

Wandern zwei desselben Namens, findet der Swap jeden zuerst über seinen Text, wie einen Aufruf ([[SWAP-05]]). `x/zaehler` zählt hier einzeln und `y/zaehler` in Zehnern, auch wenn ihre Module in Fassung B in anderer Folge stehen:

```fuga clean value=11,22,33,44,55
(module haupt)
(use a :as x)
(use c :as y)
(+ (x/zaehler 1) (y/zaehler 1))
;; ---
(module a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; ---
(module c)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (* 10 s))] n))
;; === swap 3
(module haupt)
(use b :as x)
(use d :as y)
(+ (x/zaehler 1) (y/zaehler 1))
;; ---
(module d)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (* 10 s))] n))
;; ---
(module b)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
```

Haben beide denselben Text, entscheidet, wie sie aufgerufen werden. `(x/zaehler t)` und `(y/zaehler 1)` stehen unverändert in Fassung B, also hält jeder seine Zelle, 6 und 3:

```fuga clean value=101,203,306,100410,100515
(module haupt)
(use a :as x)
(use c :as y)
(let [t (+ (prev t 0) 1)]
  (+ (x/zaehler t) (* 100 (y/zaehler 1))))
;; ---
(module a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; ---
(module c)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; === swap 3
(module haupt)
(use b :as x)
(use d :as y)
(let [t (+ (prev t 0) 1)]
  (+ (x/zaehler t) (* 100 (y/zaehler 1)) 100000))
;; ---
(module d)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; ---
(module b)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
```

Hat ein anderes Modul schon denselben Code, bleibt jeder, was er ist, auch wenn sich einer der beiden ändert. `x/zaehler` zählt hier in Fünfern weiter, und `y/zaehler`, den vorher niemand rief, beginnt neu:

```fuga clean value=1,2,3,[8|10],[13|20]
(module haupt)
(use a :as x)
(use c :as y)
(x/zaehler 1)
;; ---
(module a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; ---
(module c)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; === swap 3
(module haupt)
(use a :as x)
(use c :as y)
[(x/zaehler 1) (y/zaehler 10)]
;; ---
(module a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (* 5 s))] n))
;; ---
(module c)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
```

Und wandert einer, nimmt er nicht die Zelle dessen, der bleibt:

```fuga clean value=[10|1],[20|2],[30|3],[4|40],[5|50]
(module haupt)
(use a :as x)
(use c :as y)
[(y/zaehler 10) (x/zaehler 1)]
;; ---
(module a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; ---
(module c)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; === swap 3
(module haupt)
(use b :as x)
(use c :as y)
[(x/zaehler 1) (y/zaehler 10)]
;; ---
(module b)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; ---
(module c)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
```

Steht unter dem alten Namen in Fassung B ein anderer Operator, ist er nicht der gewanderte. `a` definiert hier `zaehler` und `Stand` neu, und beide aus `b` sind die alten. So bleibt es auch beim nächsten Swap:

```fuga clean value=1,2,30,40,500,600
(module haupt)
(use a)
(zaehler 1)
;; ---
(module a)
(defrecord Stand (n Int))
(defop zaehler [(s Int)] -> Int
  (let [z (Stand :n (+ (let [v (prev z (Stand :n 0))] v.n) s))] z.n))
;; === swap 2
(module haupt)
(use b)
(use a :as x)
(* 10 (zaehler 1))
;; ---
(module b)
(defrecord Stand (n Int))
(defop zaehler [(s Int)] -> Int
  (let [z (Stand :n (+ (let [v (prev z (Stand :n 0))] v.n) s))] z.n))
;; ---
(module a)
(defrecord Stand (n Int) (m Int))
(defop zaehler [(s Int)] -> Stand (Stand :n s :m 0))
;; === swap 4
(module haupt)
(use b)
(use a :as x)
(* 100 (zaehler 1))
;; ---
(module b)
(defrecord Stand (n Int))
(defop zaehler [(s Int)] -> Int
  (let [z (Stand :n (+ (let [v (prev z (Stand :n 0))] v.n) s))] z.n))
;; ---
(module a)
(defrecord Stand (n Int) (m Int))
(defop zaehler [(s Int)] -> Stand (Stand :n s :m 0))
```

Das gilt auch, wenn der andere unter dem alten Namen neben ihm gerufen wird. `(zaehler 1)` hält die Zelle, und `(x/zaehler 1)` beginnt bei 5:

```fuga clean value=1,2,3,[4|5],[5|10],[6|15]
(module haupt)
(use a)
(zaehler 1)
;; ---
(module a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; === swap 3
(module haupt)
(use b)
(use a :as x)
[(zaehler 1) (x/zaehler 1)]
;; ---
(module b)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; ---
(module a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (* 5 s))] n))
```

Ruft in Fassung B niemand den gewanderten, bleibt der unter dem alten Namen derselbe, auch mit geändertem Körper, wie ohne die Kopie in `b`:

```fuga clean value=1,2,3,13,23
(module haupt)
(use a)
(zaehler 1)
;; ---
(module a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; === swap 3
(module haupt)
(use a)
(use b :as y)
(zaehler 1)
;; ---
(module a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (* 10 s))] n))
;; ---
(module b)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
```

Tauschen zwei Module ihren Code, wandern beide Operatoren, und jeder nimmt seine Zelle mit:

```fuga clean value=[1|100],[2|200],[3|300],[4|400],[5|500]
(module haupt)
(use a :as x)
(use b :as y)
[(x/zaehler 1) (y/zaehler 1)]
;; ---
(module a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; ---
(module b)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (* 100 s))] n))
;; === swap 3
(module haupt)
(use b :as x)
(use a :as y)
[(x/zaehler 1) (y/zaehler 1)]
;; ---
(module b)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; ---
(module a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (* 100 s))] n))
```

Passen zu einem gewanderten Operator zwei der neuen Fassung und zu einem anderen nur einer davon, bekommt jeder einen, und beide zählen weiter. `(x/zaehler 1)` kann hier der aus `e` oder der aus `f` sein, denn `mal` in `a` ist dasselbe mit anderem Körper; `(y/zaehler 10)` ist nur der aus `f`:

```fuga clean value=[1|10],[2|20],[3|30],[33|31],[63|32]
(module haupt)
(use b :as x)
(use d :as y)
[(x/zaehler 1) (y/zaehler 10)]
;; ---
(module a)
(defop mal [(x Int)] -> Int (* 1 x))
;; ---
(module b)
(use a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (mal s))] n))
;; ---
(module c)
(defop mal [(x Int)] -> Int (* 1 x))
;; ---
(module d)
(use c)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (mal s))] n))
;; === swap 3
(module haupt)
(use e :as x)
(use f :as y)
[(x/zaehler 10) (y/zaehler 1)]
;; ---
(module a)
(defop mal [(x Int)] -> Int (* 3 x))
;; ---
(module e)
(use a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (mal s))] n))
;; ---
(module f)
(use g)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (mal s))] n))
;; ---
(module g)
(defop mal [(x Int)] -> Int (* 1 x))
```

Ebenso, wenn die Module anders heißen, `b` und `d` vertauscht und `e` und `f` auch:

```fuga clean value=[1|10],[2|20],[3|30],[33|31],[63|32]
(module haupt)
(use d :as x)
(use b :as y)
[(x/zaehler 1) (y/zaehler 10)]
;; ---
(module a)
(defop mal [(x Int)] -> Int (* 1 x))
;; ---
(module d)
(use a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (mal s))] n))
;; ---
(module c)
(defop mal [(x Int)] -> Int (* 1 x))
;; ---
(module b)
(use c)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (mal s))] n))
;; === swap 3
(module haupt)
(use f :as x)
(use e :as y)
[(x/zaehler 10) (y/zaehler 1)]
;; ---
(module a)
(defop mal [(x Int)] -> Int (* 3 x))
;; ---
(module f)
(use a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (mal s))] n))
;; ---
(module e)
(use g)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (mal s))] n))
;; ---
(module g)
(defop mal [(x Int)] -> Int (* 1 x))
```

Jeder nimmt nur einen, damit auch für die anderen einer bleibt. `(z/zaehler 100)` kann hier der aus `g` oder der aus `h` sein, denn sein `mal` gibt es nur noch in `i`; die beiden anderen können jeder der drei sein, und alle drei zählen weiter:

```fuga clean value=[1|10|100],[2|20|200],[3|30|300],[6|31|301],[9|32|302]
(module haupt)
(use b :as x)
(use c :as y)
(use d :as z)
[(x/zaehler 1) (y/zaehler 10) (z/zaehler 100)]
;; ---
(module a)
(defop mal [(x Int)] -> Int (* 1 x))
;; ---
(module b)
(use a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (mal s))] n))
;; ---
(module c)
(use a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (mal s))] n))
;; ---
(module d)
(use e)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (mal s))] n))
;; ---
(module e)
(defop mal [(x Int)] -> Int (* 1 x))
;; === swap 3
(module haupt)
(use f :as x)
(use h :as y)
(use g :as z)
[(x/zaehler 1) (y/zaehler 1) (z/zaehler 1)]
;; ---
(module a)
(defop mal [(x Int)] -> Int (* 3 x))
;; ---
(module f)
(use a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (mal s))] n))
;; ---
(module g)
(use i)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (mal s))] n))
;; ---
(module h)
(use i)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (mal s))] n))
;; ---
(module i)
(defop mal [(x Int)] -> Int (* 1 x))
```

Es kommt nicht darauf an, wer zuerst wählt. Der aus `o` kann der aus `r` oder der aus `s` sein, der aus `p` der aus `s` oder der aus `t` und der aus `q` wieder der aus `r` oder der aus `s`. Dem aus `p` bleibt also nur der aus `t`:

```fuga clean value=[1|10|100],[2|20|200],[3|30|300],[3|300|30]
(module haupt)
(use o :as x)
(use p :as y)
(use q :as z)
[(x/zaehler 1) (y/zaehler 10) (z/zaehler 100)]
;; ---
(module a)
(defop mal [(x Int)] -> Int (* 1 x))
;; ---
(module b)
(defop mal [(x Int)] -> Int (* 1 x))
;; ---
(module o)
(use a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (mal s))] n))
;; ---
(module p)
(use b)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (mal s))] n))
;; ---
(module q)
(use a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (mal s))] n))
;; === swap 3
(module haupt)
(use r :as x)
(use s :as y)
(use t :as z)
[(x/zaehler 0) (y/zaehler 0) (z/zaehler 0)]
;; ---
(module a)
(defop mal [(x Int)] -> Int (* 3 x))
;; ---
(module b)
(defop mal [(x Int)] -> Int (* 5 x))
;; ---
(module d)
(defop mal [(x Int)] -> Int (* 1 x))
;; ---
(module r)
(use a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (mal s))] n))
;; ---
(module s)
(use d)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (mal s))] n))
;; ---
(module t)
(use b)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (mal s))] n))
```

Bleibt einem so kein Platz, gilt für ihn wieder der Name. Der aus `o` und der aus `r` können nur der aus `n` sein, und einer von ihnen ist es; `r` hat auch in Fassung B einen `zaehler`, und dort zählt der andere weiter:

```fuga clean value=[1|10|100],[2|20|200],[3|30|300],[30|3|300]
(module haupt)
(use m :as x)
(use o :as y)
(use r :as z)
[(x/zaehler 1) (y/zaehler 10) (z/zaehler 100)]
;; ---
(module c)
(defop mal [(x Int)] -> Int (* 1 x))
;; ---
(module d)
(defop mal [(x Int)] -> Int (* 1 x))
;; ---
(module m)
(use c)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (mal s))] n))
;; ---
(module o)
(use d)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (mal s))] n))
;; ---
(module r)
(use d)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (mal s))] n))
;; === swap 3
(module haupt)
(use n :as x)
(use p :as y)
(use r :as z)
[(x/zaehler 0) (y/zaehler 0) (z/zaehler 0)]
;; ---
(module a)
(defop mal [(x Int)] -> Int (* 1 x))
;; ---
(module c)
(defop mal [(x Int)] -> Int (* 4 x))
;; ---
(module n)
(use a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (mal s))] n))
;; ---
(module p)
(use c)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (mal s))] n))
;; ---
(module r)
(use c)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (mal s))] n))
```

Steht der gewanderte in Fassung B in zwei Modulen, ist es der, den das Programm aufruft:

```fuga clean value=1,2,3,13,23
(module haupt)
(use a)
(zaehler 1)
;; ---
(module a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; === swap 3
(module haupt)
(use c)
(use b :as andere)
(zaehler 10)
;; ---
(module b)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; ---
(module c)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
```

„Sein Code ist unverändert, solange seine Namen dasselbe meinen“ (ebenda). In `b` steht `zaehler` mit demselben Text wie in `a`, aber `mal` meint dort ein anderes. Es ist ein anderer Operator, die Zelle ist verloren ([[SWAP-12]]), und ohne `confirm` lehnt der Swap ab:

```fuga clean value=1,2,3,4,5
(module haupt)
(use a)
(zaehler 1)
;; ---
(module a)
(use eins)
(defop zaehler [(s Int)] -> Int (mal (let [n (+ (prev n 0) s)] n)))
;; ---
(module eins)
(defop mal [(x Int)] -> Int x)
;; === swap 3
(module haupt)
(use b)
(zaehler 1)
;; ---
(module b)
(use zehn)
(defop zaehler [(s Int)] -> Int (mal (let [n (+ (prev n 0) s)] n)))
;; ---
(module zehn)
(defop mal [(x Int)] -> Int (* 10 x))
```

Ebenso, wenn sich beim Umzug sein eigener Text ändert:

```fuga clean value=1,2,3,4,5
(module haupt)
(use a)
(zaehler 1)
;; ---
(module a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; === swap 3
(module haupt)
(use b)
(zaehler 1)
;; ---
(module b)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (* 10 s))] n))
```

Und wenn es nur ein String ist:

```fuga clean value="1.0","2.0","3.0","4.0"
(module haupt)
(use a)
(anzeige 1.0)
;; ---
(module a)
(defop anzeige [(s Float)] -> String (let [n (+ (prev n 0.0) s)] (format "{:.1}" n)))
;; === swap 2
(module haupt)
(use b)
(anzeige 1.0)
;; ---
(module b)
(defop anzeige [(s Float)] -> String (let [n (+ (prev n 0.0) s)] (format "{:.3}" n)))
```

Hat Fassung B den Operator noch, wie er war, in seinem Modul und dazu einen gleichnamigen in einem anderen, ist der andere eine Kopie und nicht derselbe. Auch hier ist die Zelle verloren:

```fuga clean value=1,2,3,4,5,6
(module haupt)
(use a :as x)
(use b :as y)
(x/zaehler 1)
;; ---
(module a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; ---
(module b)
;; === swap 3
(module haupt)
(use a :as x)
(use b :as y)
(* 10 (y/zaehler 1))
;; ---
(module a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; ---
(module b)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
```

## Modell

`instances` ordnet die Instanzen eines Körpers zu: je Bindung, die der Swap wiederfindet ([[SWAP-08]]), und je Operator in den Schritten von [[SWAP-05]], zuerst unter den Aufrufen in Formen, die [[SWAP-19]] einander zuordnet ([[SWAP-20]]). Bleibt an einer Bindung auf beiden Seiten genau eine übrig, ist es dieselbe ([[SWAP-06]]). `kin_of` findet, was in ein anderes Modul gewandert ist, und gibt allem mit gleichem Code einen Namen, der nicht der eines anderen ist; `instances` ordnet zuerst nach diesem Namen zu, damit ein anderer Operator unter dem alten Namen dem gewanderten nichts nimmt, und dann, was übrig ist, nach seinem eigenen. Eine Instanz ohne Bindung gehört zur Bindung `None`, eine, deren Bindung Fassung B nicht hat, zu keiner in B (`LOST` in [[69-swap]]).

```python
def words(form):
    """The words of a form, each up to its first point."""
    return [n.text.partition('.')[0] for n in inside(form) if isinstance(n, Atom)]


def names_given(form):
    """The names a definition gives: its own, those of the cases of an enum and of the methods of an interface."""
    return [form.items[1].text] + [c.items[0].text for c in form.items[2:] if is_call(c) and form.items[0].text in ('defenum', 'definterface')]


def unmarked(atom):
    """The word of a program as code (as_code) without the mark of its module; a string stays as it is."""
    return as_code(atom) if atom.text[:1] == '"' else written_name(as_code(atom))


def same_code(old, new):
    """The pairs of definitions of two versions that have the same code: the same text without the marks of the modules, in
    which each name means the same, by itself or by such a pair (ADR-0074, P15). old, new: the name in the program -> the
    definition."""
    text = [{name: text_of(form, unmarked) for name, form in forms.items()} for forms in (old, new)]
    pairs, before = [(x, y) for x in old for y in new if text[0][x] == text[1][y]], None
    while pairs != before:
        before, same = pairs, {names for x, y in pairs for names in zip(names_given(old[x]), names_given(new[y]))}
        pairs = [(x, y) for x, y in pairs if all(v == w or (v, w) in same for v, w in zip(words(old[x]), words(new[y])))]
    return pairs


def type_forms(trees):
    """The records, enums and interfaces of a program: the name -> the definition."""
    return {t.items[1].text: t for t in trees if is_call(t) and t.items[0].text in ('defrecord', 'defenum', 'definterface')}


def takes_one(x, fits, took, asked):
    """Gives x one of those it fits, which nobody else has: took says who has which. x also gets a taken one where its
    owner finds another, so that as many as can get one. Did x get one?"""
    for y in [y for y in fits[x] if y not in asked]:
        asked.add(y)
        if y not in took or takes_one(took[y], fits, took, asked):
            took[y] = x
            return True
    return False


def kin_of(a, b):
    """What the swap calls the definitions of A and of B that are the same with another name, by their names, in two turns: each
    whose code B has at a new place and not where it was, all of the same code alike, and each that is gone and that one other
    module already had, with that one (SWAP-71). In the second turn, for the calls that are left, those whose name the other
    version has too go by it."""
    old, new = ({d.items[1].text: side.nodes[d.path] for d, own in side.facts.notes.get('defops', [])} | type_forms(side.trees) for side in (a, b))
    same = [pair for x, y in same_code(old, new) for pair in zip(names_given(old[x]), names_given(new[y]))]
    here = {n for form in new.values() for n in names_given(form)}
    went = [(x, y) for x, y in same if (x, x) not in same and (y, y) not in same]
    into = [(x, y) for x, y in same if x not in here and (y, y) in same and [v for v, _ in same].count(x) == 1]
    fits, took = {}, {}
    for x, y in sorted({*went, *into, *((y, y) for _, y in into)}):
        fits.setdefault(x, []).append(y)
    called = {x: f'({min(v for v in fits if fits[v] == fits[x])})' for x in fits}
    for x in fits:
        takes_one(x, fits, took, set())
    there = {y: called[took.get(y, x)] for x in fits for y in fits[x]}
    were = {n for form in old.values() for n in names_given(form)}
    return (called, there), tuple({x: name for x, name in names.items() if x not in others or (x, x) in same} for names, others in ((called, here), (there, were)))


def instances(p):
    """Each instance of A that the swap finds in B, by its place in A."""
    many, mates = p.once(twins, lambda: twins(p))
    ia, ib, found = operators(p.old), operators(p.new), {}
    if p.given and all(any(s is body.spots[0] for s, _ in some) for body, some in ((p.old, ia), (p.new, ib))):
        found = {p.old.spots[0].node.path: p.new.spots[0].node}      # the hint names both (SWAP-37)
    for hints, more in (p.hints, []), (p.once('left', lambda: replace(p.hints, turn=1)), [
            (lambda x, _: x[0][0] and (x[0][0], x[0][1][0]), True)]):      # at a binding, whatever its operator (SWAP-06)
        xs, ys = ([((p.bound(s, body), (holds, hints.called(op, new) or op)), s) for s, (holds, op) in some if s.node.path not in done]
                  for body, new, some, done in ((p.old, False, ia, found), (p.new, True, ib, [n.path for n in found.values()])))
        found |= {x[1].node.path: y[1].node for x, y in mated(p, xs, ys, lambda x, _: home(x[1].around, many, mates), more, hints).items()}
    return found
```
