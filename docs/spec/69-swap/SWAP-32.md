---
type: rule
id: SWAP-32
title: "Womit die neuen Plätze eines Pools beginnen"
status: proposed
decisions:
  - "[[ADR-0138]]"
---
# SWAP-32 Womit die neuen Plätze eines Pools beginnen

> Macht ein Swap einen Pool mit `:init` größer, beginnt jeder neue Platz mit dem Wert, den `:init` in der neuen Fassung für ihn gibt.

Der Satz aus [[ADR-0138]]; er beantwortet [[NR-205]]. Die alten Plätze bleiben, wie sie sind ([[SWAP-28]]). Der Schwarm im Kleinen: Drei Zahlen zählen weiter, und die zwei neuen beginnen wie in einem frischen Pool:

```fuga clean value=<1|11|21>,<2|12|22>,<3|13|23>,<4|14|24|31|41>,<5|15|25|32|42>
(let [ps (for-each [p (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] (* 10 i))))] (+ p 1))] ps)
;; === swap 3
(let [ps (for-each [p (prev ps (pool Int :capacity 5 :domain :cpu :init (fn [i] (* 10 i))))] (+ p 1))] ps)
```

So auch, wenn der gelesene Schwarm und der neue eigene Namen haben, wie in `korpus/neu/26-schwarm.fuga`, und wenn der Pool vorher gar keinen Platz hatte:

```fuga clean value=<1|11>,<2|12>,<3|13>,<4|14|21>,<5|15|22>
(let [old   (prev boids (pool Int :capacity 2 :domain :cpu :init (fn [i] (* 10 i))))
      boids (for-each [b old] (+ b 1))]
  boids)
;; === swap 3
(let [old   (prev boids (pool Int :capacity 3 :domain :cpu :init (fn [i] (* 10 i))))
      boids (for-each [b old] (+ b 1))]
  boids)
```

```fuga clean value=<>,<>,<0|1|2>
(let [ps (prev ps (pool Int :capacity 0 :domain :cpu :init (fn [i] i)))] ps)
;; === swap 2
(let [ps (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] i)))] ps)
```

Jede Instanz eines Operators hat ihren eigenen Pool. Hier wächst nur der zweite, um einen Platz, der mit 5 beginnt:

```fuga clean value=[6|12],[7|14],[8|22],[9|25]
(defop gang [(n Int)] -> Int
  (let [ps (for-each [p (prev ps (pool Int :capacity n :domain :cpu :init (fn [i] 5)))] (+ p 1))]
    (fold 0 ps (fn [a p] (+ a p)))))
[(gang 1) (gang 2)]
;; === swap 2
(defop gang [(n Int)] -> Int
  (let [ps (for-each [p (prev ps (pool Int :capacity n :domain :cpu :init (fn [i] 5)))] (+ p 1))]
    (fold 0 ps (fn [a p] (+ a p)))))
[(gang 1) (gang 3)]
```

Ein alter Platz, den das Programm geleert hat, bleibt leer. Nur die neuen sind voll, auch wenn sie niemand angehängt hat:

```fuga clean value=<0|1|2>,<0|_|2>,<0|_|2>,<0|_|2|3|4>
(let [t (+ (prev t 0) 1)
      ps (filter (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] i))) (fn [p] (if (= t 2) (not (= p 1)) true)))]
  ps)
;; === swap 3
(let [t (+ (prev t 0) 1)
      ps (filter (prev ps (pool Int :capacity 5 :domain :cpu :init (fn [i] i))) (fn [p] (if (= t 2) (not (= p 1)) true)))]
  ps)
```

Der Zustand eines Elements an einem neuen Platz beginnt neu, und `(entered?)` ist dort wahr ([[ZS-27]]):

```fuga clean value=<11|11>,<2|2>,<3|3>,<4|4|11|11>,<5|5|2|2>
(let [ps (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] i)))]
  (for-each [p ps] (let [n (+ (prev n 0) 1)] (if (entered?) (+ n 10) n))))
;; === swap 3
(let [ps (prev ps (pool Int :capacity 4 :domain :cpu :init (fn [i] i)))]
  (for-each [p ps] (let [n (+ (prev n 0) 1)] (if (entered?) (+ n 10) n))))
```

Die neuen Plätze sind nach den alten belegt, in ihrer Reihenfolge; danach ersetzt `:overflow :ring` ([[COLL-26]]):

```fuga clean value=<10|1>,<10|20>,<30|20>,<30|40|2|3>,<50|40|2|3>,<50|40|60|3>,<50|40|60|70>
(let [t (+ (prev t 0) 1)
      ps (append (prev ps (pool Int :capacity 2 :domain :cpu :overflow :ring :init (fn [i] i))) [(* 10 t)])]
  ps)
;; === swap 3
(let [t (+ (prev t 0) 1)
      ps (append (prev ps (pool Int :capacity 4 :domain :cpu :overflow :ring :init (fn [i] i))) [(* 10 t)])]
  ps)
```

Ein alter Platz, den das Programm geleert hat, füllt sich vor allen anderen. Danach weicht das älteste Element, und älter als das zuletzt angehängte 30 ist die 2 an dem neuen Platz:

```fuga clean value=<10|1>,<10|_>,<10|30|2>,<40|30|2>,<40|30|50>
(let [t (+ (prev t 0) 1)
      ps (filter (append (prev ps (pool Int :capacity 2 :domain :cpu :overflow :ring :init (fn [i] i))) [(* 10 t)])
                 (fn [p] (not (= p 20))))]
  ps)
;; === swap 2
(let [t (+ (prev t 0) 1)
      ps (filter (append (prev ps (pool Int :capacity 3 :domain :cpu :overflow :ring :init (fn [i] i))) [(* 10 t)])
                 (fn [p] (not (= p 20))))]
  ps)
```

Es gilt das `:init` der neuen Fassung, und nur für die neuen Plätze; an den alten wirkt ein geänderter Startwert nicht (kern 4.2 Nr. 5):

```fuga clean value=<0|10>,<0|10>,<0|10|200|300>
(let [ps (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] (* 10 i))))] ps)
;; === swap 2
(let [ps (prev ps (pool Int :capacity 4 :domain :cpu :init (fn [i] (* 100 i))))] ps)
```

Das gilt auch, wenn erst die neue Fassung ein `:init` hat. Lässt sie es weg, sind die neuen Plätze leer ([[COLL-14]]):

```fuga clean value=<1|_>,<1|2>,<1|2|20|30>
(let [t (+ (prev t 0) 1)
      ps (append (prev ps (pool Int :capacity 2 :domain :cpu)) [t])]
  ps)
;; === swap 2
(let [t (+ (prev t 0) 1)
      ps (append (prev ps (pool Int :capacity 4 :domain :cpu :init (fn [i] (* 10 i)))) [t])]
  ps)
```

```fuga clean value=<0|10>,<0|10>,<0|10|_|_>
(let [ps (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] (* 10 i))))] ps)
;; === swap 2
(let [ps (prev ps (pool Int :capacity 4 :domain :cpu))] ps)
```

Ein Platz, den ein bestätigter Swap weggenommen hat, ist neu, wenn ihn ein späterer wieder bringt. Hier sind es erst drei, dann zwei, dann vier:

```fuga clean value=<1|11|21>,<2|12|22>,<3|13>,<4|14|21|31>
(let [ps (for-each [p (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] (* 10 i))))] (+ p 1))] ps)
;; === swap 2 confirm
(let [ps (for-each [p (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] (* 10 i))))] (+ p 1))] ps)
;; === swap 3
(let [ps (for-each [p (prev ps (pool Int :capacity 4 :domain :cpu :init (fn [i] (* 10 i))))] (+ p 1))] ps)
```

Ob ein Rückgängig, das zu einem früheren Text zurückkehrt, den alten Wert aus den Ständen holt (N16 und N18 in `nd-abschluss.md`), sagt der Satz nicht; das gehört zum Kasten `probation` in [[69-swap]].

Wann `:init` für einen neuen Platz gerechnet wird, sagt der Satz nicht. Ausgelegt ist er wie jeder Startwert: `:init` ist der Startwert jedes Platzes (kern 4.2 Nr. 2), und ein Startwert wird gerechnet, wenn ein Leser keinen vorigen Wert findet ([[PREV-06]]), hier also in dem Tick, in dem ein `prev` den neuen Platz zum ersten Mal liest. Meist ist das der Tick nach dem Swap:

```fuga clean value=<10>,<10>,<10>,<10|41|42>,<10|41|42>
(let [t (+ (prev t 0) 1)
      ps (prev ps (pool Int :capacity 1 :domain :cpu :init (fn [i] (+ (* 10 t) i))))]
  ps)
;; === swap 3
(let [t (+ (prev t 0) 1)
      ps (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] (+ (* 10 t) i))))]
  ps)
```

Und hier einer später, weil der Zweig im dritten Tick nicht rechnet:

```fuga clean value=101,102,0,504,506
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0
    (let [ps (for-each [p (prev ps (pool Int :capacity 1 :domain :cpu :init (fn [i] (* 100 t))))] (+ p 1))]
      (fold 0 ps (fn [a p] (+ a p))))))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0
    (let [ps (for-each [p (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] (* 100 t))))] (+ p 1))]
      (fold 0 ps (fn [a p] (+ a p))))))
```

Der Startwert darf über Namen, Operatoren und Zweige zu seinem `pool` führen:

```fuga clean value=<1|2>,<2|3>,<3|4|3>,<4|5|4>
(defop gib [(p a)] -> a p)
(let [ps (for-each [p (prev ps (gib (pool Int :capacity 2 :domain :cpu :init (fn [i] i))))] (+ p 1))] ps)
;; === swap 2
(defop gib [(p a)] -> a p)
(let [ps (for-each [p (prev ps (gib (pool Int :capacity 3 :domain :cpu :init (fn [i] i))))] (+ p 1))] ps)
```

```fuga clean value=<0|1>,<0|1>,<0|1|2>
(let [voll (fn [i] i)
      a (pool Int :capacity 2 :domain :cpu :init voll)
      ps (prev ps (if true a (pool Int :capacity 2 :domain :cpu :init voll)))]
  ps)
;; === swap 2
(let [voll (fn [i] i)
      a (pool Int :capacity 3 :domain :cpu :init voll)
      ps (prev ps (if true a (pool Int :capacity 3 :domain :cpu :init voll)))]
  ps)
```

Oder über den Parameter, den ein `prev` in einem Operator liest:

```fuga clean value=<0|1>,<0|1>,<0|1|2>
(defop halte [(p a)] -> a (prev p p))
(halte (pool Int :capacity 2 :domain :cpu :init (fn [i] i)))
;; === swap 2
(defop halte [(p a)] -> a (prev p p))
(halte (pool Int :capacity 3 :domain :cpu :init (fn [i] i)))
```

Auch ein `prev` ohne Namen liest eine Zelle ([[PREV-05]]):

```fuga finding=W-ZUSTAND-03@2,W-ZUSTAND-03@5 value=<0|1>,<0|10>,<0|10|2>,<0|10|20>
(let [voll (fn [i] i)]
  (prev (for-each [p (pool Int :capacity 2 :domain :cpu :init voll)] (* 10 p)) (pool Int :capacity 2 :domain :cpu :init voll)))
;; === swap 2
(let [voll (fn [i] i)]
  (prev (for-each [p (pool Int :capacity 3 :domain :cpu :init voll)] (* 10 p)) (pool Int :capacity 3 :domain :cpu :init voll)))
```

Lesen zwei `prev` die Zelle und beginnen beide mit demselben Pool, finden sie dasselbe, auch wenn `:init` würfelt:

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@7 value=true,true,true,true
(let [start (pool Float :capacity 2 :domain :cpu :init (fn [i] (random i)))
      ps (prev ps start)
      qs (prev ps start)
      summe (fn [a p] (+ a p))]
  (= (fold 0.0 ps summe) (fold 0.0 qs summe)))
;; === swap 2
(let [start (pool Float :capacity 3 :domain :cpu :init (fn [i] (random i)))
      ps (prev ps start)
      qs (prev ps start)
      summe (fn [a p] (+ a p))]
  (= (fold 0.0 ps summe) (fold 0.0 qs summe)))
```

Nennen die `prev`, die eine Zelle lesen, verschiedene `:init`, nimmt jedes seines ([[SWAP-55]]).

Kommt ein zweiter Swap, bevor ein `prev` den neuen Platz liest, ändert das nichts, solange `:init` dasselbe bleibt. Hier rechnet der Zweig im dritten Tick nicht; aus einem Platz werden erst zwei und dann drei:

```fuga clean value=1,1,0,144,144
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0
    (let [ps (prev ps (pool Int :capacity 1 :domain :cpu :init (fn [i] t)))] (fold 0 ps (fn [a p] (+ (* 10 a) p))))))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0
    (let [ps (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] t)))] (fold 0 ps (fn [a p] (+ (* 10 a) p))))))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0
    (let [ps (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] t)))] (fold 0 ps (fn [a p] (+ (* 10 a) p))))))
```

Ändert der zweite Swap `:init`, gilt nach dem Satz das der Fassung, die den Pool größer gemacht hat, denn der zweite bringt keinen neuen Platz. Das Modell hat jene Fassung dann nicht mehr und hält an, hier vor zwei Fünfern:

```fuga clean open=shapes ticks=4
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0 (let [ps (prev ps (pool Int :capacity 1 :domain :cpu :init (fn [i] 5)))] (fold 0 ps (fn [a p] (+ a p))))))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0 (let [ps (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] 5)))] (fold 0 ps (fn [a p] (+ a p))))))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0 (let [ps (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] 7)))] (fold 0 ps (fn [a p] (+ a p))))))
```

Ebenso bei zwei `prev` derselben Zelle mit verschiedenen `:init` ([[PREV-04]]), auch wenn der zweite Swap nur ihre Reihenfolge ändert:

```fuga finding=W-HINWEIS-02@4,W-HINWEIS-02@11,W-HINWEIS-02@18 open=shapes ticks=4
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0
    (let [ps (let [a (prev ps (pool Int :capacity 1 :domain :cpu :init (fn [i] 5)))
                   b (prev ps (pool Int :capacity 1 :domain :cpu :init (fn [i] 7)))]
               (if (< t 9) a b))]
      (fold 0 ps (fn [a p] (+ a p))))))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0
    (let [ps (let [a (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] 5)))
                   b (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] 7)))]
               (if (< t 9) a b))]
      (fold 0 ps (fn [a p] (+ a p))))))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0
    (let [ps (let [a (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] 7)))
                   b (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] 5)))]
               (if (< t 9) a b))]
      (fold 0 ps (fn [a p] (+ a p))))))
```

Belegt ist der neue Platz schon seit dem ersten Swap. In einer exakten Island braucht deshalb eine Bestätigung, wer ihn wieder wegnimmt ([[SWAP-30]]). Ohne sie wird der zweite Swap hier abgesagt, und es bleiben vier; `main` liest einen Tick später:

```fuga clean value=0,1,1,0,4
(defisland a :tick 60 :replicate :exact
  :out [(n Int :init 0)]
  (let [t (+ (prev t 0) 1)]
    (send (if (= t 3) 0 (let [ps (prev ps (pool Int :capacity 1 :domain :cpu :init (fn [i] 5)))] (count ps))) -> n)))
(port a n)
;; === swap 2
(defisland a :tick 60 :replicate :exact
  :out [(n Int :init 0)]
  (let [t (+ (prev t 0) 1)]
    (send (if (= t 3) 0 (let [ps (prev ps (pool Int :capacity 4 :domain :cpu :init (fn [i] 5)))] (count ps))) -> n)))
(port a n)
;; === swap 3
(defisland a :tick 60 :replicate :exact
  :out [(n Int :init 0)]
  (let [t (+ (prev t 0) 1)]
    (send (if (= t 3) 0 (let [ps (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] 5)))] (count ps))) -> n)))
(port a n)
```

Nimmt ein bestätigter Swap alle neuen Plätze wieder weg, bevor sie jemand liest, bleibt der alte, auch wenn `:init` inzwischen ein anderes ist:

```fuga clean value=5,5,0,5,5
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0
    (let [ps (prev ps (pool Int :capacity 1 :domain :cpu :init (fn [i] 5)))] (fold 0 ps (fn [a p] (+ (* 10 a) p))))))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0
    (let [ps (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] 5)))] (fold 0 ps (fn [a p] (+ (* 10 a) p))))))
;; === swap 3 confirm
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0
    (let [ps (prev ps (pool Int :capacity 1 :domain :cpu :init (fn [i] 7)))] (fold 0 ps (fn [a p] (+ (* 10 a) p))))))
```

Das Modell rechnet die neuen Plätze nur aus, wo ein einziges `:init` in Frage kommt und jedes `prev`, das sie liest, mit einem frischen Pool mit ebenso vielen Plätzen beginnt; sonst hält es an (Kasten `shapes` in [[69-swap]]). So beim gehaltenen Wert eines `every-when` und bei einem Namen, den ein Ablauf hält ([[STEP-22]]):

```fuga clean open=shapes ticks=3
(let [ps (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] i)))] (every-when (= 1 2) ps))
;; === swap 2
(let [ps (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] i)))] (every-when (= 1 2) ps))
```

```fuga clean open=shapes ticks=3
(let [n 1]
  (sequence (let [ps (pool Int :capacity n :domain :cpu :init (fn [i] i))] (stay [ps (prev ps ps)]))))
;; === swap 2
(let [n 2]
  (sequence (let [ps (pool Int :capacity n :domain :cpu :init (fn [i] i))] (stay [ps (prev ps ps)]))))
```

Und bei einem Startwert, den das Programm schon geändert hat:

```fuga clean open=shapes ticks=3
(let [ps (prev ps (filter (pool Int :capacity 2 :domain :cpu :init (fn [i] i)) (fn [p] (< p 1))))] ps)
;; === swap 2
(let [ps (prev ps (filter (pool Int :capacity 3 :domain :cpu :init (fn [i] i)) (fn [p] (< p 1))))] ps)
```

```fuga clean open=shapes ticks=3
(let [ps (prev ps (append (pool Int :capacity 2 :domain :cpu :overflow :ring :init (fn [i] i)) [7]))] ps)
;; === swap 2
(let [ps (prev ps (append (pool Int :capacity 3 :domain :cpu :overflow :ring :init (fn [i] i)) [7]))] ps)
```

```fuga clean open=shapes ticks=3
(let [ps (prev ps (for-each [p (pool Int :capacity 2 :domain :cpu :init (fn [i] i))] (* 2 p)))] ps)
;; === swap 2
(let [ps (prev ps (for-each [p (pool Int :capacity 3 :domain :cpu :init (fn [i] i))] (* 2 p)))] ps)
```

```fuga clean open=shapes ticks=3
(defop halte [(p a)] -> a (prev p p))
(let [ps (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] i)))] (halte ps))
;; === swap 2
(defop halte [(p a)] -> a (prev p p))
(let [ps (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] i)))] (halte ps))
```

```fuga clean open=shapes ticks=3
(defop halte [(p a)] -> a (prev p p))
(halte (every-when (= 1 1) (pool Int :capacity 2 :domain :cpu :init (fn [i] i))))
;; === swap 2
(defop halte [(p a)] -> a (prev p p))
(halte (every-when (= 1 1) (pool Int :capacity 3 :domain :cpu :init (fn [i] i))))
```

Ebenso, wenn das Modell einem Startwert nicht bis zu seinem `pool` folgt, hier durch den Aufruf eines `fn`, das ein `:init` hat, während der Pool in der Zelle keines hat:

```fuga clean open=shapes ticks=3
(let [a (pool Int :capacity 2 :domain :cpu)
      f (fn [n] (pool Int :capacity n :domain :cpu :init (fn [i] (* 10 i))))]
  (prev a (f 2)))
;; === swap 2
(let [a (pool Int :capacity 3 :domain :cpu)
      f (fn [n] (pool Int :capacity n :domain :cpu :init (fn [i] (* 10 i))))]
  (prev a (f 3)))
```

Zwei `:init`, die gleich geschrieben sind, können Verschiedenes geben, denn `random` hängt am Ort seines Aufrufs. Im Tick nach dem Swap sehen die beiden `prev` den neuen Platz deshalb verschieden, wie im ersten Tick auch:

```fuga clean value=false,true,false,true
(let [ps (prev ps (pool Float :capacity 1 :domain :cpu :init (fn [i] (random i))))
      qs (prev ps (pool Float :capacity 1 :domain :cpu :init (fn [i] (random i))))
      summe (fn [a p] (+ a p))]
  (= (fold 0.0 ps summe) (fold 0.0 qs summe)))
;; === swap 2
(let [ps (prev ps (pool Float :capacity 2 :domain :cpu :init (fn [i] (random i))))
      qs (prev ps (pool Float :capacity 2 :domain :cpu :init (fn [i] (random i))))
      summe (fn [a p] (+ a p))]
  (= (fold 0.0 ps summe) (fold 0.0 qs summe)))
```

Das Modell hält an, wenn ein zweites `prev` mit einem Pool anderer Größe beginnt:

```fuga finding=W-HINWEIS-02@8 open=shapes ticks=3
(let [voll (fn [i] i)
      ps (prev ps (pool Int :capacity 2 :domain :cpu :init voll))
      qs (prev ps (pool Int :capacity 2 :domain :cpu :init voll))]
  qs)
;; === swap 2
(let [voll (fn [i] i)
      ps (prev ps (pool Int :capacity 3 :domain :cpu :init voll))
      qs (prev ps (pool Int :capacity 2 :domain :cpu :init voll))]
  qs)
```

## Modell

Der Swap legt in jeden neuen Platz `AWAITED`, wenn die neue Fassung ein `:init` hat (`new_place`). Liest ein `prev` die Zelle, holt es sich dort, was sein Startwert hat, denn der Startwert ist ein frischer Pool der neuen Fassung mit demselben `:init` (`begun`). Es rechnet dabei den ganzen Startwert; scheitert `:init` nur an einem alten Platz, hält das Modell an, obwohl der Satz dort einen Wert gibt. Für den Bericht ([[INCR-40]]) steht der Wert erst mit diesem Lesen in der Zelle; was sie liest, läuft deshalb im Tick danach noch einmal.

```python
AWAITED = Empty()                     # what a new place holds until a prev reads it


def texts(pools, side, read):
    """What these pools have as :init, each with its names replaced (traced), None for a pool without one."""
    return {x.init and traced(*x.init, side, read) for x in pools}


def new_place(cell, side, sources, n, awaited, read):
    """What a new place holds of the pool of n places that a swap leaves in a cell, whose pool comes from one of these
    sources if no prev reads it: nothing without an :init, and else what the next prev that reads the cell puts there
    (begun). If an earlier swap left places that no prev has read yet, awaited is what texts gives for their pools."""
    ways, starts = [], []
    for p in side.facts.notes.get('prevs', []):
        if p.place == site(cell) or p.target and p.target.binding and names_cell(cell, [p.target.binding], side):
            starts += [written_pool(*x, side) for x in pool_sources(side.nodes[p.place].items[2], calls_around(cell), side, ways)]
    inits, sizes = texts(starts or sources, side, read), {places_in(x.size) for x in starts}
    line = side.nodes[site(cell)].line
    unseen = Unspecified('shapes', f'was in den neuen Plätzen des Pools in Zeile {line} steht')
    if None in sizes or awaited and (awaited != inits or len(inits) > 1):
        raise unseen
    if inits == {None}:
        return EMPTY
    changing = ('append', 'filter', 'for-each', 'prev', 'every-when')
    if (sizes != {n}
            or any((site(cell), cell[1]) in kept(side.facts) for kept in KEPT)
            or any(built_in(side.nodes[place], side.facts) in changing for place, calls in ways)):
        raise unseen
    return AWAITED


def begun(original):
    """A prev that finds new places in a pool takes over what its own start value has there (SWAP-55), filled after the
    others."""
    def eval_prev(node, env, run):
        pool = original(node, env, run)
        if not isinstance(pool, Pool) or all(v is not AWAITED for v in pool.places):
            return pool
        start = evaluate(node.items[2], env, run).places
        new = tuple(i for i, (v, s) in enumerate(zip(pool.places, start)) if v is AWAITED and s is not EMPTY)
        return Pool(tuple(s if v is AWAITED else v for v, s in zip(pool.places, start)), pool.fills + new, pool.filled + new, pool.ring, pool.gpu)
    return eval_prev


FORMS['prev'] = begun(FORMS['prev'])
```
