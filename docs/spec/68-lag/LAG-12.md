---
type: rule
id: LAG-12
title: "Ein Swap"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "`run_versions` und `begin` in [[65-stored]]"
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

Wird der Swap abgelehnt, geht die alte Fassung weiter, und ihr letzter fälliger Tick ist der bei 42. Hier ginge der Zähler `z` verloren, und niemand bestätigt es. `main` zeigt ihn mal 100 und dazu, was es liest:

```fuga clean value=100,200,300,442
(defisland uhr :tick 120 :max-catchup 0.0 :out [(n Int :init 0)]
  (send (round-int (* 1000.0 (seconds now))) -> n))
(let [z (+ (prev z 0) 1)] (+ (* 100 z) (port uhr n)))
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

Umgekehrt ist der letzte Tick der alten Fassung nicht mehr der letzte fällige, sobald in der neuen einer fällig ist. `uhr` rechnet hier erst alle 50 Millisekunden und nach dem Swap bei 67 alle 8. Sie steht von 42 bis 87, und danach sind der alte Tick bei 50 und neue von 67 bis 83 fällig. Sie rechnet nur den letzten von allen und dann den bei 92, zählt also von 1 auf 3:

```fuga clean value=0,1,1,1,1,1,3
(defisland uhr :tick 20 :max-catchup 0.0 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(port uhr n)
;; @ 5 uhr :stands 0.045
;; === swap 4
(defisland uhr :tick 120 :max-catchup 0.0 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(port uhr n)
```

Fallen mehrere Swaps in eine Lücke, gilt das über alle Fassungen. `uhr` steht hier von 8 bis 62 Millisekunden. Die mittlere Fassung, die bei 33 kommt und nur alle 100 rechnet, hat bis dahin keinen Tick, die dritte ab 50 die bei 50 und 58. Der letzte fällige ist der bei 58, und der bei 25 aus der ersten fällt aus: `uhr` zählt von 1 auf 2 und dann bei 67, 75, 83 und 92 weiter.

```fuga clean value=0,1,1,1,2,4,6
(defisland uhr :tick 120 :max-catchup 0.0 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(port uhr n)
;; @ 1 uhr :stands 0.0542
;; === swap 2
(defisland uhr :tick 10 :max-catchup 0.0 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(port uhr n)
;; === swap 3
(defisland uhr :tick 120 :max-catchup 0.0 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(port uhr n)
```

Es zählt der erste Tick danach, gleich aus welcher Fassung. Kommt hier die seltene als dritte, dann hat die zweite schon die Ticks bei 33 und 42 fällig, und der bei 25 fällt wieder aus. Der letzte fällige ist der bei 42, denn der nächste kommt erst bei 100:

```fuga clean value=0,1,1,1,2,2,2,3
(defisland uhr :tick 120 :max-catchup 0.0 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(port uhr n)
;; @ 1 uhr :stands 0.05
;; === swap 2
(defisland uhr :tick 120 :max-catchup 0.0 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(port uhr n)
;; === swap 3
(defisland uhr :tick 10 :max-catchup 0.0 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(port uhr n)
```

Beginnt statt des Swaps ein Neustart mit einem neuen Programm, ist es ebenso, und er fragt nicht nach einem Zustand, den er ohnehin fallen lässt ([[STORE-29]]). Der letzte Tick vor dem Neustart bei 67 ist der bei 58; `main` liest danach, was er gespeichert hat:

```fuga clean value=0,8,8,8,58,58
(Stored zuletzt :type Int :else 0)
(defisland uhr :tick 120 :max-catchup 0.0 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (Save zuletzt (round-int (* 1000.0 (seconds now)))) (send n -> n)))
(stored zuletzt)
;; @ 2 uhr :stands 0.05
;; === restart 4
(Stored zuletzt :type Int :else 0)
(defisland uhr :tick 20 :max-catchup 0.0 :out [(n Int :init 0)] (send 7 -> n))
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
