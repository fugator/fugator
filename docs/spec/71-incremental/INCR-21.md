---
type: rule
id: INCR-21
title: "Wo nichts stehen bleibt"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 16"
implementation: "`Report.called` und `Report.operator` in [[71-incremental]]; in GPU-Körpern rechnet das Modell nichts, das nicht klein ist ([[66-gpu]]); fremden Code rechnet es nicht (Kasten `native-code` in [[89-native]])"
---
# INCR-21 Wo nichts stehen bleibt

> In den Durchläufen von `fold` und `iterate`, in rekursiven Aufrufen, in GPU-Körpern und wenn nativer Code eine Funktion aufruft, bleibt nichts stehen.

Der dritte Satz von kern 7 Nr. 16, wörtlich ([[ADR-0085]]). Dort läuft das Ganze oder nichts (`nf-abschluss.md` Punkt 5, Z2): Der innere `fold` läuft in jedem Durchlauf, wenn der äußere läuft, und sonst nicht, und steht deshalb nicht im Bericht. Der äußere läuft in Tick 3, weil seine Funktion `k` einfängt:

```fuga clean value=10,10,20,20
(let [n (+ (prev n 0) 1)
      k (if (< n 3) 1 2)]
  (fold 0 [[1 2] [3 4]] (fn [a x] (+ a (* k (fold 0 x (fn [b y] (+ b y))))))))
```

```pycon
>>> report('''(let [n (+ (prev n 0) 1)
...       k (if (< n 3) 1 2)]
...   (fold 0 [[1 2] [3 4]] (fn [a x] (+ a (* k (fold 0 x (fn [b y] (+ b y))))))))''')
L S L S  (fold 0 [[1 2] [3 4]] (fn [a x] (+ a (* k (fold 0 x (fn [b y] (+ b y)))))))
L S S S  [[1 2] [3 4]]
```

Ebenso in den Durchläufen, die eine Funktion über den bloßen Namen eines Operators macht, und in rekursiven Aufrufen ([[INCR-07]]): Nur der Aufruf von außen steht im Bericht.

```pycon
>>> report('''(defop schritt [(a Int) (x Int)] -> Int (+ a (count (range x))))
... (fold 0 [1 2] schritt)''')
L S S S  (fold 0 [1 2] schritt)
L S S S  [1 2]
```

Rufen zwei Operatoren einander auf, steht nur der Aufruf von außen im Bericht, nicht der des anderen Operators darin:

```fuga clean value=false,false,false,false
(defop gerade [(n Int)] -> Bool (if (< n 1) true (ungerade (- n 1))))
(defop ungerade [(n Int)] -> Bool (if (< n 1) false (gerade (- n 1))))
(gerade 3)
```

```pycon
>>> report('''(defop gerade [(n Int)] -> Bool (if (< n 1) true (ungerade (- n 1))))
... (defop ungerade [(n Int)] -> Bool (if (< n 1) false (gerade (- n 1))))
... (gerade 3)''')
L S S S  (gerade 3)
```
