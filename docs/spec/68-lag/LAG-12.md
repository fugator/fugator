---
type: rule
id: LAG-12
title: "Ein Swap"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "`session_after` und `begin` in [[65-stored]]"
---
# LAG-12 Ein Swap

> Ein Swap zur Show-Zeit T gilt in jeder Island ab dem ersten gerechneten Tick, dessen Zeit nicht vor T liegt.

Satz R12 ([[ADR-0181]]). E19 Regel 5: „Jede geänderte Island wechselt an ihrem ersten Tick ab T“. Fällt der Tick bei T aus, wechselt der nächste. `main` rechnet Tick 0 und nach dem Hänger Tick 7 mit der neuen Fassung:

```fuga clean value=1,11,21
(let [n (+ (prev n 0) 1)] n)
;; @ 2 :stands 0.1
;; === swap 3
(let [n (+ (prev n 0) 10)] n)
```

Ein nachgeholter Tick vor T rechnet noch die alte Fassung. `welt` hat hier 120 Hz und steht ab ihrem Tick 4 für eine Zwanzigstelsekunde. Der Swap kommt nach Tick 3 von `main`, also bei Tick 6 von `welt`; die Ticks 4 und 5 holt sie mit der alten nach, 6 bis 10 mit der neuen:

```fuga clean value=0,2,4,4,4,46,66
(defisland welt :tick 120 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(port welt n)
;; @ 4 welt :stands 0.0416
;; === swap 3
(defisland welt :tick 120 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 10)] (send n -> n)))
(port welt n)
```

Was vor T ausfiel, holt auch eine neue Fassung nicht nach, die weiter zurück aufholen darf. `welt` steht hier ab ihrem Tick 2 mit allem anderen für eine Zehntelsekunde, und der Swap fällt auf ihren Tick 6. Die alte Fassung holte höchstens zwei Ticks nach; die neue rechnet die Ticks ab 6, und 2 bis 5 fehlen:

```fuga clean value=0,10,12,14
(defisland welt :tick 120 :max-catchup 0.02 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(port welt n)
;; @ 2 :stands 0.1
;; === swap 3
(defisland welt :tick 120 :max-catchup 1.0 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(port welt n)
```

Ist in der neuen Fassung noch kein Tick fällig, weil sie seltener rechnet, dann ist der letzte fällige einer der alten, und ihn lässt die Island nicht aus ([[LAG-08]], [[LAG-02]]). `main` steht hier ab ihrem Tick 1 und rechnet nach 46 Millisekunden wieder. Der Swap kam bei 42; der letzte Tick davor liegt bei 33, und die neuen liegen bei 67 und 100:

```fuga clean value=0,33,67,100
(Venue Foyer (Output wand :display 1 :rate 120))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(round-int (* 1000.0 (seconds now)))
;; @ 1 :stands 0.0375
;; === swap 5
(Venue Foyer (Output wand :display 1 :rate 30))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(round-int (* 1000.0 (seconds now)))
```

Ebenso `uhr`, die nach dem Swap bei 33 Millisekunden nur noch alle 50 rechnet. Der letzte Tick davor liegt bei 25, und `main` liest ihn bei 50:

```fuga clean value=0,0,0,25,50,50,50,100
(defisland uhr :tick 120 :max-catchup 0.0 :out [(n Int :init 0)]
  (send (round-int (* 1000.0 (seconds now))) -> n))
(port uhr n)
;; @ 1 uhr :stands 0.0375
;; === swap 2
(defisland uhr :tick 20 :max-catchup 0.0 :out [(n Int :init 0)]
  (send (round-int (* 1000.0 (seconds now))) -> n))
(port uhr n)
```

Dieser letzte Tick liest, was bis zu ihm kam, auch wenn die Island es ohne den Swap erst später gelesen hätte. `ahn` sendet hier bei 0 die 1, und `uhr` liest sie in ihrem Tick bei 25:

```fuga clean value=0,0,0,1,1
(defisland ahn :tick 20 :out [(n Int :init 0)]
  (send (+ 1 (round-int (* 1000.0 (seconds now)))) -> n))
(defisland uhr :tick 120 :max-catchup 0.0 :out [(n Int :init 0)]
  (send (port ahn n) -> n))
(port uhr n)
;; @ 1 uhr :stands 0.0375
;; === swap 2
(defisland ahn :tick 20 :out [(n Int :init 0)]
  (send (+ 1 (round-int (* 1000.0 (seconds now)))) -> n))
(defisland uhr :tick 20 :max-catchup 0.0 :out [(n Int :init 0)]
  (send (port ahn n) -> n))
(port uhr n)
```

Nimmt der Swap die Island heraus, rechnet sie diesen Tick auch noch, und `main` liest bei 50, was er speichert:

```fuga clean value=0,0,0,25,25
(Stored zuletzt :type Int :else 0)
(defisland uhr :tick 120 :max-catchup 0.0 :out [(n Int :init 0)]
  (let [ms (round-int (* 1000.0 (seconds now)))] (Save zuletzt ms) (send ms -> n)))
(stored zuletzt)
;; @ 1 uhr :stands 0.0375
;; === swap 2
(Stored zuletzt :type Int :else 0)
(stored zuletzt)
```

Was die alte Fassung gelesen hat, liest die neue nicht noch einmal, auch wenn sie in einem anderen Takt rechnet. Das eine Go zählt einmal:

```fuga clean value=0,0,0,1,1,1
(Venue Foyer (Output wand :display 1 :rate 30))
(defisland pult :tick 120 :out [(go (Events Int))]
  (let [k (+ (prev k 0) 1)] (when (= k 10) (send 1 -> go))))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(let [n (+ (prev n 0) (count (port pult go)))] n)
;; === swap 4
(Venue Foyer (Output wand :display 1))
(defisland pult :tick 120 :out [(go (Events Int))]
  (let [k (+ (prev k 0) 1)] (when (= k 10) (send 1 -> go))))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(let [n (+ (prev n 0) (count (port pult go)))] n)
```

Was die neue Fassung sendet, liest auch erst sie. `klang` steht hier, während ihr Block von 0,04 bis 0,08 Sekunden fällig wird, und der Swap kommt bei 0,05. Den Block holt sie danach mit der alten Fassung nach, und er liest 1, 2 und 3; die 4, die `takt` bei 0,05 sendet, liest der nächste Block:

```fuga clean value=0,0,0,0,123,45
(defisland takt :tick 60 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(defisland klang :tick 100 :block 4 :out [(y Int :init 0)]
  (send (fold 0 (port takt n :read :all) (fn [a b] (+ (* 10 a) b))) -> y))
(fold 0 (port klang y :read :all) (fn [a b] (+ a b)))
;; @ 4 klang :stands 0.03
;; === swap 3
(defisland takt :tick 60 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(defisland klang :tick 100 :block 4 :out [(y Int :init 0)]
  (send (fold 0 (port takt n :read :all) (fn [a b] (+ (* 10 a) b))) -> y))
(fold 0 (port klang y :read :all) (fn [a b] (+ a b)))
```
