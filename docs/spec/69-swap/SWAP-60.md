---
type: rule
id: SWAP-60
title: "Ein Bild unter einem neuen Namen"
status: proposed
source: "nd-abschluss.md N2 bis N5, Schritt 5"
---
# SWAP-60 Ein Bild unter einem neuen Namen

> Übrige flüchtige Zellen: über den Inhalts-Hash, wenn er in der Island auf beiden Seiten eindeutig ist.

Schritt 5, Satz 1. „Übrige“ sind die, für die der Swap nach den Schritten 1 bis 4 keinen Platz hat. Was der Inhalts-Hash umfasst, sagt [[SWAP-61]]. Ein Nachbild behält seinen Stand, wenn es im Text anders heißt, ohne Zuordnungshinweis ([[SWAP-35]]) und ohne Bestätigung:

```fuga clean value=2x1[1.0;1.0],2x1[2.0;2.0],2x1[3.0;3.0],2x1[4.0;4.0] size=2x1
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)]
  s)
;; === swap 2
(let [spur (+ (prev spur (fill (rel 1.0) 0.0)) 1.0)]
  spur)
```

Eine Zahl auf der CPU ist nicht flüchtig. Dieselbe Umbenennung ist dort ein Verlust, und ohne `confirm` läuft Fassung A weiter ([[SWAP-12]]):

```fuga clean value=1.0,2.0,3.0,4.0
(let [s (+ (prev s 0.0) 1.0)]
  s)
;; === swap 2
(let [spur (+ (prev spur 0.0) 1.0)]
  (* 10.0 spur))
```

Ebenso ein Bild mit einem Weg in die Logik ([[SWAP-59]]); für nicht Flüchtiges ist ein eindeutiger Hash kein Beleg (Schritt 5, Satz 3):

```fuga clean value=0.0,1.0,3.0,4.0 size=2x1
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      n (+ (prev n 0.0) (readback (mean s :else 0.0) 0.0))]
  n)
;; === swap 2 confirm
(let [spur (+ (prev spur (fill (rel 1.0) 0.0)) 1.0)
      n (+ (prev n 0.0) (readback (mean spur :else 0.0) 0.0))]
  n)
```

Stehen in Fassung A zwei gleiche Bilder, sagt der Hash nicht, welches gemeint ist. `a` bleibt über seinen Namen, `c` beginnt neu:

```fuga clean value=[2x1[1.0;1.0]|2x1[1.0;1.0]],[2x1[2.0;2.0]|2x1[2.0;2.0]],[2x1[3.0;3.0]|2x1[1.0;1.0]] size=2x1
(let [a (+ (prev a (fill (rel 1.0) 0.0)) 1.0)
      b (+ (prev b (fill (rel 1.0) 0.0)) 1.0)]
  [a b])
;; === swap 2
(let [a (+ (prev a (fill (rel 1.0) 0.0)) 1.0)
      c (+ (prev c (fill (rel 1.0) 0.0)) 1.0)]
  [a c])
```

Ebenso, wenn erst Fassung B zwei gleiche hat:

```fuga clean value=[2x1[1.0;1.0]|2x1[1.0;1.0]],[2x1[2.0;2.0]|2x1[2.0;2.0]],[2x1[1.0;1.0]|2x1[1.0;1.0]] size=2x1
(let [a (+ (prev a (fill (rel 1.0) 0.0)) 1.0)]
  [a a])
;; === swap 2
(let [b (+ (prev b (fill (rel 1.0) 0.0)) 1.0)
      c (+ (prev c (fill (rel 1.0) 0.0)) 1.0)]
  [b c])
```

Gezählt werden nur Zellen. `b` hat denselben Ausdruck wie `s`, aber kein `prev` liest es, und so bleibt das vorige Bild von `s` eindeutig:

```fuga clean value=[2x1[1.0;1.0]|2x1[0.0;0.0]],[2x1[2.0;2.0]|2x1[1.0;1.0]],[2x1[3.0;3.0]|2x1[2.0;2.0]] size=2x1
(let [t (+ (prev t 0.0) 1.0)
      s (fill (rel 1.0) t)
      b (fill (rel 1.0) t)]
  [b (prev s (fill (rel 1.0) 0.0))])
;; === swap 2
(let [t (+ (prev t 0.0) 1.0)
      vorher (fill (rel 1.0) t)
      b (fill (rel 1.0) t)]
  [b (prev vorher (fill (rel 1.0) 0.0))])
```

Gezählt wird in der ganzen Island, auch in den Körpern der aufgerufenen Operatoren. Eine Zelle, die ein Aufruf hält, darf deshalb auch dann bleiben, wenn der Operator jetzt anders gebraucht wird; hier steht das Nachbild danach nicht mehr in einem Operator:

```fuga clean value=2x1[1.0;1.0],2x1[2.0;2.0],2x1[30.0;30.0] size=2x1
(defop spur [] -> (Texture Float)
  (let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)] s))
(spur)
;; === swap 2
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)]
  (* 10.0 s))
```

Zwei Aufrufe desselben Operators sind zwei Instanzen, also zwei Zellen mit demselben Hash. Wird der Name im Körper geändert, beginnen beide neu:

```fuga clean value=[2x1[1.0;1.0]|2x1[1.0;1.0]],[2x1[2.0;2.0]|2x1[2.0;2.0]],[2x1[1.0;1.0]|2x1[1.0;1.0]] size=2x1
(defop spur [] -> (Texture Float)
  (let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)] s))
[(spur) (spur)]
;; === swap 2
(defop spur [] -> (Texture Float)
  (let [u (+ (prev u (fill (rel 1.0) 0.0)) 1.0)] u))
[(spur) (spur)]
```

Eine Zelle im Körper eines `for-each` zählt einmal, wie sie im Text steht, und nicht einmal je Element; ihre Werte gehen mit den Schlüsseln der Elemente ([[SWAP-07]]). Das liest das Modell so, denn der Satz sagt nur „in der Island auf beiden Seiten eindeutig“:

```fuga finding=W-KOSTEN-01@2,W-KOSTEN-01@5 value=[2x1[1.0;1.0]|2x1[2.0;2.0]],[2x1[2.0;2.0]|2x1[4.0;4.0]],[2x1[3.0;3.0]|2x1[6.0;6.0]] size=2x1
(for-each [x [1.0 2.0]]
  (let [s (+ (prev s (fill (rel 1.0) 0.0)) x)] s))
;; === swap 2
(for-each [x [1.0 2.0]]
  (let [u (+ (prev u (fill (rel 1.0) 0.0)) x)] u))
```

Darum darf ein Bild auch in eine andere Schleife kommen, solange es in gleich vielen steht. Dort bekommt es das Element mit demselben Schlüssel, ohne `:key` das am selben Platz:

```fuga finding=W-KOSTEN-01@2,W-KOSTEN-01@6 value=[2x1[1.0;1.0]],[2x1[2.0;2.0]],[2x1[7.0;7.0]|2x1[6.0;6.0]],[2x1[12.0;12.0]|2x1[12.0;12.0]] size=2x1
(for-each [x [1.0]]
  (let [s (+ (prev s (fill (rel 1.0) 0.0)) x)] s))
;; === swap 2
(let [xs [5.0 6.0]]
  (for-each [x xs]
    (let [u (+ (prev u (fill (rel 1.0) 0.0)) x)] u)))
```

Kommt das Bild erst in eine Schleife, sagt kein Text, welches Element es bekommt (Kasten `gpu-state`):

```fuga finding=W-KOSTEN-01@5 open=gpu-state size=2x1 ticks=4
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)]
  [s])
;; === swap 2
(for-each [x [1.0 2.0]]
  (let [u (+ (prev u (fill (rel 1.0) 0.0)) 1.0)] u))
```

Auch eine Zelle ohne eigenen Namen findet so ihren Platz. Das gehaltene Bild bleibt mit allem, was das `every-when` sich dazu merkt ([[SWAP-58]]):

```fuga clean value=2x1[1.0;1.0],2x1[1.0;1.0],2x1[1.0;1.0],2x1[4.0;4.0] size=2x1
(let [t (+ (prev t 0.0) 1.0)
      b (every-when (= t 4.0) (+ (fill (rel 1.0) 0.0) t))]
  b)
;; === swap 2
(let [t (+ (prev t 0.0) 1.0)
      standbild (every-when (= t 4.0) (+ (fill (rel 1.0) 0.0) t))]
  standbild)
```

Läuft es danach, zählt für `tick-dt` in ihm die Zeit seit dem letzten Lauf in Fassung A ([[EVERY-07]]), hier drei Ticks von je 1/60 s:

```fuga clean value=2x1[0.0;0.0],2x1[0.0;0.0],2x1[0.0;0.0],2x1[1.0;1.0] size=2x1
(let [t (+ (prev t 0.0) 1.0)
      b (every-when (= t 4.0) (fill (rel 1.0) (if (> (seconds tick-dt) 0.04) 1.0 0.0)))]
  b)
;; === swap 2
(let [t (+ (prev t 0.0) 1.0)
      standbild (every-when (= t 4.0) (fill (rel 1.0) (if (> (seconds tick-dt) 0.04) 1.0 0.0)))]
  standbild)
```

Bei einem `readback` geht mit, was noch unterwegs ist:

```fuga clean value=0.0,0.0,1.0,2.0,3.0 size=2x1
(let [t (+ (prev t 0.0) 1.0)
      hell (readback (mean (fill (rel 1.0) t) :else 0.0) 0.0 :delay 2)]
  hell)
;; === swap 3
(let [t (+ (prev t 0.0) 1.0)
      licht (readback (mean (fill (rel 1.0) t) :else 0.0) 0.0 :delay 2)]
  licht)
```

Ein `every-when` merkt sich auch weiter, welchen Eintritt es schon gesehen hat ([[ENTER-08]]). Im vierten Tick läuft es wieder, und `(entered?)` ist falsch, auf der obersten Ebene wie in einem Zweig, den der Swap wiederfindet:

```fuga clean value=2x1[true;true],2x1[true;true],2x1[true;true],2x1[false;false] size=2x1
(let [t (+ (prev t 0.0) 1.0)
      b (every-when (= t 4.0) (fill (rel 1.0) (entered?)))]
  b)
;; === swap 2
(let [t (+ (prev t 0.0) 1.0)
      standbild (every-when (= t 4.0) (fill (rel 1.0) (entered?)))]
  standbild)
```

```fuga clean value=2x1[true;true],2x1[true;true],2x1[true;true],2x1[false;false] size=2x1
(let [t (+ (prev t 0.0) 1.0)]
  (if (< t 9.0)
    (let [b (every-when (= t 4.0) (fill (rel 1.0) (entered?)))] b)
    (fill (rel 1.0) true)))
;; === swap 2
(let [t (+ (prev t 0.0) 1.0)]
  (let [ende 9.0]
    (if (< t ende)
      (let [c (every-when (= t 4.0) (fill (rel 1.0) (entered?)))] c)
      (fill (rel 1.0) true))))
```

Was ein `every-when` sich so merkt, bleibt flüchtig, auch wenn das Bild inzwischen nicht mehr da ist ([[SWAP-58]]). Der erste Swap trägt hier das Bild in den zweiten Schritt des Ablaufs, und nach dem dritten Tick hat der den Schritt verlassen; der zweite Swap braucht kein `confirm`:

```fuga clean value=[2x1[2.0;2.0]|2x1[3.0;3.0]],[2x1[5.0;5.0]|2x1[2.0;2.0]],[2x1[5.0;5.0]|2x1[4.0;4.0]],[2x1[6.0;6.0]|2x1[4.0;4.0]] size=2x1
(let [t (+ (prev t 0) 1)]
  [(every-when (= t 1) (fill (rel 1.0) 2.0))
   (sequence (stay (fill (rel 1.0) 3.0) :for 0.01) (stay (fill (rel 1.0) 3.0) :for 0.01) (stay (fill (rel 1.0) 4.0)))])
;; === swap 1
(let [t (+ (prev t 0) 1)]
  [(fill (rel 1.0) 5.0)
   (sequence (stay (fill (rel 1.0) 3.0) :for 0.01) (stay (every-when (= t 1) (fill (rel 1.0) 2.0)) :for 0.01) (stay (fill (rel 1.0) 4.0)))])
;; === swap 3
(let [t (+ (prev t 0) 1)]
  [(fill (rel 1.0) 6.0)
   (sequence (stay (fill (rel 1.0) 3.0) :for 0.01) (stay (fill (rel 1.0) 3.0) :for 0.01) (stay (fill (rel 1.0) 4.0)))])
```

Ebenso, wo es in eine Schleife kommt, in der es sein Element nicht gibt:

```fuga finding=W-KOSTEN-01@2,W-KOSTEN-01@3,W-KOSTEN-01@7,W-KOSTEN-01@8,W-KOSTEN-01@12,W-HINWEIS-01@13,W-KOSTEN-01@13 value=[[2x1[2.0;2.0]]|[2x1[3.0;3.0]]],[[2x1[4.0;4.0]]|[2x1[2.0;2.0]]],[[2x1[4.0;4.0]]|[2x1[2.0;2.0]]],[[2x1[5.0;5.0]]|[2x1[3.0;3.0]]] size=2x1
(let [t (+ (prev t 0) 1)
      a (for-each [x [1]] (every-when (= t 1) (fill (rel 1.0) 2.0)))
      b (for-each [x [3]] (fill (rel 1.0) 3.0))]
  [a b])
;; === swap 1
(let [t (+ (prev t 0) 1)
      a (for-each [x [1]] (fill (rel 1.0) 4.0))
      b (for-each [x [3] :key x] (every-when (= t 1) (fill (rel 1.0) 2.0)))]
  [a b])
;; === swap 3
(let [t (+ (prev t 0) 1)
      a (for-each [x [1]] (fill (rel 1.0) 5.0))
      b (for-each [x [3] :key x] (fill (rel 1.0) 3.0))]
  [a b])
```

Was ein `every-when` sich von den Eintritten merkt, geht mit an den Kontext, in dem es jetzt steht. In der zweiten Schleife gibt es das Element 4 schon, es tritt also nicht ein:

```fuga finding=W-KOSTEN-01@2,W-HINWEIS-01@3,W-KOSTEN-01@3,W-HINWEIS-01@7,W-KOSTEN-01@7,W-KOSTEN-01@8 value=[[2x1[true;true]]|[2x1[false;false]]],[[2x1[true;true]]|[2x1[false;false]]],[[2x1[false;false]]|[2x1[true;true]]],[[2x1[false;false]]|[2x1[false;false]]] size=2x1
(let [t (+ (prev t 0) 1)
      a (for-each [x [4] :key x] (every-when (= t 4) (fill (rel 1.0) (entered?))))
      b (for-each [x [4] :key x] (fill (rel 1.0) false))]
  [a b])
;; === swap 2
(let [t (+ (prev t 0) 1)
      a (for-each [x [4] :key x] (fill (rel 1.0) false))
      b (for-each [x [4] :key x] (every-when (= t 4) (fill (rel 1.0) (entered?))))]
  [a b])
```

Auch wo sein Körper bisher nur fehlte und es noch kein Bild hat, kennt es den ersten Tick schon:

```fuga finding=W-HINWEIS-30@3,W-HINWEIS-30@8 value=2x1[false;false],2x1[false;false],2x1[false;false],2x1[false;false] size=2x1
(let [t (+ (prev t 0) 1)
      g (fill (if (< t 4) (pixels 1 1) (rel 1.0)) true)
      b (every-when (= t 9) (= g (fill (rel 1.0) (entered?))))]
  (try b :else (fill (rel 1.0) false)))
;; === swap 3
(let [t (+ (prev t 0) 1)
      g (fill (if (< t 4) (pixels 1 1) (rel 1.0)) true)
      c (every-when (= t 9) (= g (fill (rel 1.0) (entered?))))]
  (try c :else (fill (rel 1.0) false)))
```

Kommt es aus einem Zweig heraus, zählt der Zweig nicht mehr. Der trat hier in Tick 3 noch einmal ein, die oberste Ebene nur im ersten Tick, und den hat der Körper gesehen:

```fuga clean value=[2x1[true;true]],[2x1[false;false]],[2x1[true;true]],[2x1[false;false]] size=2x1
(let [t (+ (prev t 0) 1)]
  [(if (= t 2)
     (fill (rel 1.0) false)
     (let [b (every-when (= t 4) (fill (rel 1.0) (entered?)))] b))])
;; === swap 3
(let [t (+ (prev t 0) 1)
      c (every-when (= t 4) (fill (rel 1.0) (entered?)))]
  [(if (= t 2) (fill (rel 1.0) false) c)])
```

Ist der Kontext neu, tritt er ein ([[ENTER-14]]), auch wo er an der Stelle steht, an der in Fassung A der Zweig stand:

```fuga clean value=[2x1[true;true]],[2x1[true;true]],[2x1[true;true]],[2x1[true;true]] size=2x1
(let [t (+ (prev t 0) 1)]
  [(if (< t 9)
     (let [b (every-when (= t 4) (fill (rel 1.0) (entered?)))] b)
     (fill (rel 1.0) false))])
;; === swap 2 confirm
(let [t (+ (prev t 0) 1)]
  [(match (Some t)
     ((Some n) (let [c (every-when (= t 4) (fill (rel 1.0) (entered?)))] c))
     (_ (fill (rel 1.0) false)))])
```

Ebenso, wo es das Element nicht mehr gibt. Der erste Swap trägt das `every-when` in die zweite Schleife, und dort gibt es das Element 4 nicht. Der zweite trägt es zurück, und dort beginnt es neu, mit `(entered?)` wahr:

```fuga finding=W-KOSTEN-01@2,W-HINWEIS-01@3,W-KOSTEN-01@3,W-HINWEIS-01@6,W-KOSTEN-01@6,W-KOSTEN-01@7,W-KOSTEN-01@10,W-HINWEIS-01@11,W-KOSTEN-01@11 value=[[2x1[100.0;100.0]]|[2x1[3.0;3.0]]],[[2x1[100.0;100.0]]|[2x1[3.0;3.0]]],[[2x1[3.0;3.0]]|[2x1[100.0;100.0]]],[[2x1[100.0;100.0]]|[2x1[3.0;3.0]]] size=2x1
(let [t (+ (prev t 0) 1)]
  [(for-each [x [4] :key x] (every-when (= t 1) (fill (rel 1.0) (if (entered?) 100.0 2.0))))
   (for-each [x [2] :key x] (fill (rel 1.0) 3.0))])
;; === swap 2 confirm
(let [t (+ (prev t 0) 1)]
  [(for-each [x [4] :key x] (fill (rel 1.0) 3.0))
   (for-each [x [2] :key x] (every-when (= t 1) (fill (rel 1.0) (if (entered?) 100.0 2.0))))])
;; === swap 3 confirm
(let [t (+ (prev t 0) 1)]
  [(for-each [x [4] :key x] (every-when (= t 1) (fill (rel 1.0) (if (entered?) 100.0 2.0))))
   (for-each [x [2] :key x] (fill (rel 1.0) 3.0))])
```

Und wo die zweite Schleife das Element erst nach dem Swap bekommt:

```fuga finding=W-HINWEIS-01@2,W-KOSTEN-01@2,W-KOSTEN-01@3,W-KOSTEN-01@6,W-HINWEIS-01@7,W-KOSTEN-01@7 value=[[2x1[3.0;3.0]]|[2x1[100.0;100.0]]],[[2x1[3.0;3.0]]|[2x1[100.0;100.0]]],[[2x1[100.0;100.0]]|[2x1[3.0;3.0]]],[[2x1[100.0;100.0]]|[2x1[3.0;3.0]]],[[2x1[100.0;100.0]]|[2x1[3.0;3.0]]] size=2x1
(let [t (+ (prev t 0) 1)]
  [(for-each [x (if (< t 3) [2] [4]) :key x] (fill (rel 1.0) 3.0))
   (for-each [x [4] :key x] (every-when (= t 5) (fill (rel 1.0) (if (entered?) 100.0 2.0))))])
;; === swap 2 confirm
(let [t (+ (prev t 0) 1)]
  [(for-each [x (if (< t 3) [2] [4]) :key x] (every-when (= t 5) (fill (rel 1.0) (if (entered?) 100.0 2.0))))
   (for-each [x [4] :key x] (fill (rel 1.0) 3.0))])
```

Kommt es in einen Zweig, der schon einmal eintrat, kommt es darauf an, ob das nach dem letzten Lauf seines Körpers war ([[ENTER-08]]), und das hält das Modell nicht fest. Fragt der Körper danach, hält das Modell an, auch wo erst ein Operator fragt; fragt er nicht, geht das Bild mit:

```fuga clean open=gpu-state size=2x1 ticks=4
(let [t (+ (prev t 0) 1)
      b (every-when (= t 4) (fill (rel 1.0) (entered?)))]
  [(if (< t 9) b (fill (rel 1.0) false))])
;; === swap 2
(let [t (+ (prev t 0) 1)]
  [(if (< t 9)
     (let [c (every-when (= t 4) (fill (rel 1.0) (entered?)))] c)
     (fill (rel 1.0) false))])
```

```fuga clean open=gpu-state size=2x1 ticks=4
(defop neu [] -> Bool (entered?))
(let [t (+ (prev t 0) 1)
      b (every-when (= t 4) (fill (rel 1.0) (neu)))]
  [(if (< t 9) b (fill (rel 1.0) false))])
;; === swap 2
(defop neu [] -> Bool (entered?))
(let [t (+ (prev t 0) 1)]
  [(if (< t 9)
     (let [c (every-when (= t 4) (fill (rel 1.0) (neu)))] c)
     (fill (rel 1.0) false))])
```

```fuga clean value=[2x1[1;1]],[2x1[1;1]],[2x1[1;1]],[2x1[4;4]] size=2x1
(let [t (+ (prev t 0) 1)
      b (every-when (= t 4) (fill (rel 1.0) t))]
  [(if (< t 9) b (fill (rel 1.0) 0))])
;; === swap 2
(let [t (+ (prev t 0) 1)]
  [(if (< t 9)
     (let [c (every-when (= t 4) (fill (rel 1.0) t))] c)
     (fill (rel 1.0) 0))])
```

Danach fragt nur, was im Körper den Kontext um ihn herum liest: auch die Bedingung eines weiteren `every-when` und ein `(entered?)` unter einem `reset-when` ([[ENTER-07]]), aber nicht eines in einem Zweig im Körper ([[ENTER-10]]), nicht eines im Körper eines weiteren `every` ([[ENTER-08]]) und nicht die Bedingung des `every-when` selbst:

```fuga clean open=gpu-state size=2x1 ticks=4
(let [t (+ (prev t 0) 1)
      b (every-when (= t 4) (fill (rel 1.0) (every-when (entered?) true)))]
  [(if (< t 9) b (fill (rel 1.0) false))])
;; === swap 2 confirm
(let [t (+ (prev t 0) 1)]
  [(if (< t 9)
     (let [c (every-when (= t 4) (fill (rel 1.0) (every-when (entered?) true)))] c)
     (fill (rel 1.0) false))])
```

```fuga clean open=gpu-state size=2x1 ticks=4
(let [t (+ (prev t 0) 1)
      b (every-when (= t 4) (fill (rel 1.0) (reset-when false (entered?))))]
  [(if (< t 9) b (fill (rel 1.0) false))])
;; === swap 2
(let [t (+ (prev t 0) 1)]
  [(if (< t 9)
     (let [c (every-when (= t 4) (fill (rel 1.0) (reset-when false (entered?))))] c)
     (fill (rel 1.0) false))])
```

```fuga clean value=[2x1[true;true]],[2x1[true;true]],[2x1[true;true]],[2x1[false;false]] size=2x1
(let [t (+ (prev t 0) 1)
      b (every-when (= t 4) (fill (rel 1.0) (if (< t 9) (entered?) true)))]
  [(if (< t 9) b (fill (rel 1.0) false))])
;; === swap 2
(let [t (+ (prev t 0) 1)]
  [(if (< t 9)
     (let [c (every-when (= t 4) (fill (rel 1.0) (if (< t 9) (entered?) true)))] c)
     (fill (rel 1.0) false))])
```

```fuga clean value=[2x1[true;true]],[2x1[true;true]],[2x1[true;true]],[2x1[true;true]] size=2x1
(let [t (+ (prev t 0) 1)
      b (every-when (= t 4) (fill (rel 1.0) (every 1 (entered?))))]
  [(if (< t 9) b (fill (rel 1.0) false))])
;; === swap 2 confirm
(let [t (+ (prev t 0) 1)]
  [(if (< t 9)
     (let [c (every-when (= t 4) (fill (rel 1.0) (every 1 (entered?))))] c)
     (fill (rel 1.0) false))])
```

```fuga clean value=[2x1[1;1]],[2x1[1;1]],[2x1[1;1]],[2x1[4;4]] size=2x1
(let [t (+ (prev t 0) 1)
      b (every-when (if (entered?) true (= t 4)) (fill (rel 1.0) t))]
  [(if (< t 9) b (fill (rel 1.0) 0))])
;; === swap 2
(let [t (+ (prev t 0) 1)]
  [(if (< t 9)
     (let [c (every-when (if (entered?) true (= t 4)) (fill (rel 1.0) t))] c)
     (fill (rel 1.0) 0))])
```

Steht der Zweig in einem Element, einem Operator oder einem späteren Fall eines `cond`, gilt dasselbe für den Kontext, der dort der nächste ist ([[ENTER-02]], [[COND-03]]). Die Bedingung des zweiten Falls liest hier die oberste Ebene, und die tritt in Tick 4 nicht ein. Das `readback` liest jetzt etwas anderes als `b` ([[SWAP-61]]) und beginnt neu, in Tick 3 mit dem Startwert:

```fuga clean value=0.0,1.0,2.0,1.0,2.0 size=2x1
(let [t (+ (prev t 0) 1)
      b (every-when (= t 4) (fill (rel 1.0) (if (entered?) 1.0 0.0)))]
  (readback (mean b :else 0.0) 0.0))
;; === swap 2 confirm
(let [t (+ (prev t 0) 1)]
  (cond ((= t 9) 9.0)
        ((> (readback (mean (every-when (= t 4) (fill (rel 1.0) (if (entered?) 1.0 0.0))) :else 0.0) 0.0) 0.5) 1.0)
        :else 2.0))
```

```fuga finding=W-KOSTEN-01@2,W-KOSTEN-01@5 value=[2x1[true;true]],[2x1[true;true]],[2x1[true;true]],[2x1[false;false]] size=2x1
(defop o [(t Int)] -> (Texture Bool) (let [b (every-when (= t 4) (fill (rel 1.0) (entered?)))] b))
(let [t (+ (prev t 0) 1)] (for-each [x [4] :key x] (o t)))
;; === swap 2
(defop o [(t Int)] -> (Texture Bool) (let [c (every-when (= t 4) (fill (rel 1.0) (entered?)))] c))
(let [t (+ (prev t 0) 1)] (for-each [x [4] :key x] (o t)))
```

Ein Kontext ist auch ein Zweig von `match` ([[ENTER-16]]), von `xfade` ([[FADE-27]]) und von `when` ([[EFFECT-18]]) und ein Schritt eines Ablaufs ([[STEP-37]]). Der Körper eines `every` und was unter einem `reset-when` steht, ist keiner. Bleibt das `every-when` in seinem Kontext und heißt nur anders, hat es dessen Eintritt gesehen:

```fuga clean value=2x1[true;true],2x1[true;true],2x1[true;true],2x1[false;false] size=2x1
(let [t (+ (prev t 0) 1)]
  (match (Some t)
    ((Some n) (let [b (every-when (= t 4) (fill (rel 1.0) (entered?)))] b))
    (_        (fill (rel 1.0) false))))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (match (Some t)
    ((Some n) (let [c (every-when (= t 4) (fill (rel 1.0) (entered?)))] c))
    (_        (fill (rel 1.0) false))))
```

```fuga clean value=2x1[1.0;1.0],2x1[1.0;1.0],2x1[1.0;1.0],2x1[0.0;0.0] size=2x1
(let [t (+ (prev t 0) 1)]
  (xfade (Some t) :time 0.1
    ((Some n) (let [b (every-when (= t 4) (fill (rel 1.0) (if (entered?) 1.0 0.0)))] b))
    (_        (fill (rel 1.0) 5.0))))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (xfade (Some t) :time 0.1
    ((Some n) (let [c (every-when (= t 4) (fill (rel 1.0) (if (entered?) 1.0 0.0)))] c))
    (_        (fill (rel 1.0) 5.0))))
```

```fuga clean effects=2x1[true;true]->p,2x1[true;true]->p,2x1[true;true]->p,2x1[false;false]->p size=2x1
(let [t (+ (prev t 0) 1)]
  (when (> t 0)
    (send (let [b (every-when (= t 4) (fill (rel 1.0) (entered?)))] b) -> p)))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (when (> t 0)
    (send (let [c (every-when (= t 4) (fill (rel 1.0) (entered?)))] c) -> p)))
```

```fuga clean value=2x1[true;true],2x1[true;true],2x1[true;true],2x1[false;false] size=2x1
(let [t (+ (prev t 0) 1)]
  (sequence (repeat (stay (let [b (every-when (= t 4) (fill (rel 1.0) (entered?)))] b)))))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (sequence (repeat (stay (let [c (every-when (= t 4) (fill (rel 1.0) (entered?)))] c)))))
```

```fuga clean value=2x1[true;true],2x1[true;true],2x1[true;true],2x1[true;true],2x1[false;false] size=2x1
(let [t (+ (prev t 0) 1)]
  (every 2 (let [b (every-when (= t 5) (fill (rel 1.0) (entered?)))] b)))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (every 2 (let [c (every-when (= t 5) (fill (rel 1.0) (entered?)))] c)))
```

```fuga finding=W-KOSTEN-01@2,W-KOSTEN-01@3,W-KOSTEN-01@7,W-KOSTEN-01@8 value=[2x1[true;true]],[2x1[true;true]],[2x1[true;true]],[2x1[false;false]] size=2x1
(for-each [x [4] :key x]
  (let [t (+ (prev t 0) 1)
        b (every-when (= t 4) (fill (rel 1.0) (entered?)))]
    b))
;; === swap 2
(for-each [x [4] :key x]
  (let [t (+ (prev t 0) 1)
        c (every-when (= t 4) (fill (rel 1.0) (entered?)))]
    c))
```

```fuga clean value=[2x1[false;false]|2x1[true;true]],[2x1[false;false]|2x1[true;true]],[2x1[true;true]],[2x1[false;false]] size=2x1
(let [t (+ (prev t 0) 1)
      b (every-when (= t 4) (fill (rel 1.0) (entered?)))]
  [(reset-when (= t 9) (fill (rel 1.0) false)) b])
;; === swap 2
(let [t (+ (prev t 0) 1)]
  [(reset-when (= t 9) (let [c (every-when (= t 4) (fill (rel 1.0) (entered?)))] c))])
```

Hat die Zelle in Fassung B schon einen Wert, weil sie zu einer anderen von A gehört, bleibt es dabei. Hier heißt `a` weiter `a` und rechnet jetzt, was vorher `b` war; `b` findet keinen Platz:

```fuga clean value=[2x1[1.0;1.0]|2x1[10.0;10.0]],[2x1[2.0;2.0]|2x1[20.0;20.0]],[2x1[12.0;12.0]] size=2x1
(let [a (+ (prev a (fill (rel 1.0) 0.0)) 1.0)
      b (+ (prev b (fill (rel 1.0) 0.0)) (* 2.0 5.0))]
  [a b])
;; === swap 2
(let [a (+ (prev a (fill (rel 1.0) 0.0)) (* 2.0 5.0))]
  [a])
```

## Modell

`bodies_run` gibt jeden Körper einer Island mit den Aufrufen, die zu ihm führen. `written_cells` gibt daraus die Zellen, die im Text einer Fassung stehen: die Aufrufe um sie, ihren Ort, ihren Namen und ihren Ausdruck. `by_content` sucht zu jeder übrigen flüchtigen Zelle von A die eine von B mit demselben Hash. Wo die Zelle von B in mehr oder weniger Schleifen steht als die von A, sagt kein Text, welches Element welches wäre; dort hält das Modell an. `noted_there` sagt, wohin geht, was ein `every-when` sich von den Eintritten gemerkt hat, `context_around`, in welchem Kontext eine Stelle liegt, und `asks_for_entry`, ob der Körper nach ihm fragt. Ein Kapitel, dessen Form ihre Kontexte nicht an den eigenen Teilen hat, trägt sie in `ENTERED` ein.

```python
def bodies_run(side, island):
    """Each body of an island, as the place of what it is written as, with the calls that lead to it, from outside in."""
    return bodies_from([(n.path, ()) for n in body_of(side.trees, island)], side)


def bodies_from(found, side):
    """These places, each with the calls that lead to it, and the bodies of what is called in them."""
    for root, calls in found:
        found += [(defop.path, calls + (at,)) for at, defop in defops_at(side.facts).items() if lies_in(at, root) and at not in calls]
    return found


def written_cells(side, island):
    """The cells that the text of an island holds: (the calls around it, its place, its name or None, its expression)."""
    facts = side.facts
    named = [(b.place, b.name, bound_value(side.nodes[b.place], b.name)) for b in facts.bindings if b.place in side.nodes]
    cells = [(place, name, value) for place, name, value in named if value and keeps_value((place, name), side)]
    cells += [(place, None, side.nodes[place]) for place in state_places(facts) if place in side.nodes]
    return [(calls, *cell) for root, calls in bodies_run(side, island) for cell in cells if lies_in(cell[0], root)]


def loops_around(place, side):
    """The for-each whose elements this written place lies in, from outside in."""
    return [place[:i] for i in range(1, len(place)) if place[i] > 1 and head_of(side.nodes.get(place[:i])) == 'for-each']


def place_in_run(calls, place, keys, side):
    """Where a cell of the text lies in the run, in the elements with these keys, from outside in; None where it stands in
    more or fewer loops."""
    ways = [(at, loops_around(at, side)) for at in (*calls, place)]
    if sum(len(loops) for at, loops in ways) != len(keys):
        return None
    keys, out = iter(keys), ()
    for k, (at, loops) in enumerate(ways):
        for loop in loops:
            out += loop + (next(keys), AT)
        out += at + (AT,) * (k < len(calls))
    return out


def by_content(left, taken, state, top, island):
    """For each of these cells of A, which found no place, the cell of B with the same content, if each version has just one and
    no other cell of A has it."""
    a, b, out = written_cells(top.a, island), written_cells(top.b, island), {}
    for cell in left:
        own = of_cell(cell, top.a)
        here = [x for x in a if (x[0], x[1], x[2]) == (calls_around(own), site(own), own[1])]
        one, there = ([y for x in here for y in cells if same_content(x, y, side, top)] for cells, side in ((a, top.a), (b, top.b)))
        if len(one) != 1 or len(there) != 1:
            continue
        calls, place, name, node = there[0]
        found = place_in_run(calls, place, [k for k in own[0] if isinstance(k, tuple)], top.b)
        if found is None:
            raise Unspecified('gpu-state', f'zu welchem Element der Wert in Zeile {node.line} gehört')
        if (found, name) not in taken and fits_there(own, (found, name), state, top):
            out[cell] = goes_along(cell, own, (found, name), taken, state, top)
    return out


def goes_along(cell, own, there, taken, state, top):
    """Where what belongs to a cell goes when that one goes there."""
    if cell == own:
        return there
    if isinstance(cell[1], tuple) and cell[1][0] == ENTRY:           # what an every-when notes at its context
        return noted_there(cell, there[0], taken, state, top)
    return there[0], cell[1]


def noted_there(cell, place, taken, state, top):
    """The cell at the context around an every-when of B for what one of A noted of the entries of its own; None where that
    context is new and will be entered (ENTER-14). In another context it missed no entry if there was none to note."""
    context = context_around(place, top.b)
    if context != TOP and (context, ENTRY) not in taken:
        return None
    if follows((cell[0], ENTRY), top) != (context, ENTRY):
        if (context, ENTRIES) in taken and asks_for_entry(place, top.b):
            raise Unspecified('gpu-state', f'welche Eintritte das every-when in Zeile {top.b.nodes[site((place, None))].line} dort gesehen hat')
        state[cell] = ()
    return context, (ENTRY, place)


ENTERED = []    # functions(node, side) -> True where this node is a context of its own whatever form it lies in (chapter 91)


def is_context(form, k, side):
    """Is part k of this node a context for (entered?): a branch, an element or a step? In the body of an every-when and
    under a reset-when it reads the context around them (ENTER-07, ENTER-08)."""
    branch = context_at(form, k, side.facts) and head_of(form) not in ('every', 'every-when', 'reset-when') and not goes_on(form.items[k])
    return branch or any(entered(form.items[k], side) for entered in ENTERED)


def context_around(place, side):
    """The innermost context around a place of the run, or the top level (ENTER-02)."""
    here = written(place)
    outside = place[:len(place) - len(here)]
    for i in reversed(range(1, len(here))):
        form = node_at(side.facts, here[:i])              # as the scanner noted it; the nodes of the side are copies
        if is_context(form, here[i], side):
            return outside[:-1] if head_of(form) == 'for-each' else outside + here[:i + 1]
    return context_around(outside[:-1], side) if outside else TOP


def asks_for_entry(place, side):
    """Does the body of the every-when at this place ask the context around it whether it was entered?"""
    return any(asks_around(n, side, defops_at(side.facts)) for n in node_at(side.facts, site((place, None))).items[2:])


def asks_around(node, side, called):
    """Does an (entered?) in this expression, or in the body of what is called in it, read the context around the
    expression? One in a branch asks that branch, one in the body of an every-when what that body last saw (ENTER-08)."""
    if head_of(node) == 'entered?':
        return True
    parts = [n for k, n in enumerate(node.items if isinstance(node, Seq) else ())
             if not is_context(node, k, side) and not (k > 1 and head_of(node) in ('every', 'every-when'))]
    return any(asks_around(n, side, called) for n in parts + [d for d in [called.get(node.path)] if d])
```
