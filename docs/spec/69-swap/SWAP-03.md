---
type: rule
id: SWAP-03
title: "Islands über ihren Namen"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "N2 bis N5, Schritt 2"
implementation: "`swap` ([[69-swap]]) gibt jeder Island der neuen Fassung die Zellen der Island desselben Namens; eine Island mit Zustand, die es in der neuen Fassung nicht gibt, ist ein Verlust ([[SWAP-12]])"
---
# SWAP-03 Islands über ihren Namen

> Islands über ihren Namen.

Aus N2 bis N5, Schritt 2 ([[ADR-0074]], Satz N34). Z7, *Island über ihren Namen*: `zaehler` zählt nach dem Swap in Zweierschritten weiter. `main` liest den Port einen Tick später ([[PORT-03]]):

```fuga clean value=0,1,2,3,5,7
(defisland zaehler :tick 60
  :out [(n Int :init 0)]
  (let [k (+ (prev k 0) 1)]
    (send k -> n)))
(port zaehler n)
;; === swap 3
(defisland zaehler :tick 60
  :out [(n Int :init 0)]
  (let [k (+ (prev k 0) 2)]
    (send k -> n)))
(port zaehler n)
```

Die Zelle eines Eingangs gehört zu seiner Island und folgt seinem Namen ([[SWAP-08]]). `summe` zählt den vorigen Wert ihres Eingangs zusammen, nach dem Swap das Zehnfache, und verliert dabei nichts:

```fuga clean value=0,0,0,1,21,51
(defisland quelle :tick 60 :out [(n Int :init 0)]
  (let [t (+ (prev t 0) 1)] (send t -> n)))
(defisland summe :tick 60 :in [(n Int :from quelle)] :out [(m Int :init 0)]
  (let [s (+ (prev s 0) (prev n 0))]
    (send s -> m)))
(port summe m)
;; === swap 3
(defisland quelle :tick 60 :out [(n Int :init 0)]
  (let [t (+ (prev t 0) 1)] (send t -> n)))
(defisland summe :tick 60 :in [(n Int :from quelle)] :out [(m Int :init 0)]
  (let [s (+ (prev s 0) (* 10 (prev n 0)))]
    (send s -> m)))
(port summe m)
```

Heißt die Island in Fassung B `zaehlwerk`, findet der Swap ihre Zelle nicht; ohne `confirm` wird er abgelehnt, mit `confirm` beginnt `zaehlwerk` neu, und `main` liest zuerst wieder `:init`:

```fuga clean value=0,1,2,3,4,5
(defisland zaehler :tick 60
  :out [(n Int :init 0)]
  (let [k (+ (prev k 0) 1)]
    (send k -> n)))
(port zaehler n)
;; === swap 3
(defisland zaehlwerk :tick 60
  :out [(n Int :init 0)]
  (let [k (+ (prev k 0) 1)]
    (send k -> n)))
(port zaehlwerk n)
```

```fuga clean value=0,1,2,0,1,2
(defisland zaehler :tick 60
  :out [(n Int :init 0)]
  (let [k (+ (prev k 0) 1)]
    (send k -> n)))
(port zaehler n)
;; === swap 3 confirm
(defisland zaehlwerk :tick 60
  :out [(n Int :init 0)]
  (let [k (+ (prev k 0) 1)]
    (send k -> n)))
(port zaehlwerk n)
```

Auch eine Island, die eine Fassung lang fehlt und danach unter ihrem alten Namen wiederkommt, ist eine neue: In der Fassung dazwischen steht keine, die der Swap ihr zuordnen könnte. Sie beginnt wie bei einem frischen Start ([[ZS-27]]), und bis zu ihrer ersten Nachricht liest `main` wieder `:init` ([[PORT-06]]):

```fuga clean value=0,1,1,0,1,2
(defisland zaehler :tick 60 :out [(n Int :init 0)]
  (let [k (+ (prev k 0) 1)] (send k -> n)))
(port zaehler n)
;; === swap 2 confirm
1
;; === swap 3
(defisland zaehler :tick 60 :out [(n Int :init 0)]
  (let [k (+ (prev k 0) 1)] (send k -> n)))
(port zaehler n)
```

Ebenso ein Ausgang, der eine Fassung lang fehlt, wie der eines Geräts ([[DEVICE-55]]); die Island selbst zählt weiter:

```fuga clean value=-1,1,1,-1,4,5
(defisland zaehler :tick 60 :out [(n Int :init -1)]
  (let [k (+ (prev k 0) 1)] (send k -> n)))
(port zaehler n)
;; === swap 2
(defisland zaehler :tick 60 :out [(m Int :init -1)]
  (let [k (+ (prev k 0) 1)] (send k -> m)))
1
;; === swap 3
(defisland zaehler :tick 60 :out [(n Int :init -1)]
  (let [k (+ (prev k 0) 1)] (send k -> n)))
(port zaehler n)
```

Ebenso ein Control: Bis zur ersten Nachricht aus `show` liest `(control c)` den `:default`, der jetzt dasteht ([[PORT-29]]):

```fuga clean value=1.0,1.0,7.0,2.0,2.0
(Control c :default 1.0)
(control c)
;; === swap 2
7.0
;; === swap 3
(Control c :default 2.0)
(control c)
```

Und was `show` an einen Eingang ohne `:from` geschickt hat: Fehlt die Island eine Fassung lang oder liest ihr Eingang dazwischen von einer anderen Island, beginnt er mit seinem `:init`. Jede Fassung läuft zwei Ticks lang, die Zeile des Drehbuchs steht daneben:

```pycon
>>> def after_swaps(programs, line):
...     s = begin(read(programs[0]), {}, text=programs[0] + line)
...     for program in programs[1:]:
...         done = s.done['main'] + 2
...         while s.done['main'] < done:
...             next_instant(s.islands, s.cells, s.done)
...         s = SWAPS[0](s, read(program), False)
...     return [show_value(v) for _ in range(9) for n, v, e in next_instant(s.islands, s.cells, s.done) if n == 'main'][:4]
>>> a = '(defisland a :tick 60 :in [(x Int :init 0)] :out [(n Int :init -1)] (send x -> n))\n(port a n)'
>>> b = a.replace(':init 0', ':from b :init 0') + '\n(defisland b :tick 60 :out [(x Int :init 0)] (send 3 -> x))'
>>> after_swaps([a, a, a], '\n;; @ 1 a x 5'), after_swaps([a, '1', a], '\n;; @ 1 a x 5'), after_swaps([a, b, a], '\n;; @ 1 a x 5')
(['5', '5', '5', '5'], ['-1', '0', '0', '0'], ['3', '0', '0', '0'])
>>> c = '(Control c)\n(+ 0.0 (control c :init 3.0))'
>>> after_swaps([c, c, c], '\n;; @ 1 c 5.0'), after_swaps([c, '1', c], '\n;; @ 1 c 5.0')
(['5.0', '5.0', '5.0', '5.0'], ['3.0', '3.0', '3.0', '3.0'])
```

Ein Event hat keinen Startwert, und keines geht verloren ([[ZS-25]]): `b` liest im siebten Tick auch das aus dem vierten, obwohl Ausgang und Eingang dazwischen eine Fassung lang fehlen.

```fuga clean value=0,0,0,0,3,3,3,2
(defisland a :tick 60 :out [(e (Events Int))] (send 1 -> e))
(defisland b :tick 20 :in [(e (Events Int) :from a)] :out [(n Int :init 0)] (send (count e) -> n))
(port b n)
;; === swap 4
(defisland a :tick 60 1)
(defisland b :tick 20 :out [(n Int :init 0)] (send 9 -> n))
(port b n)
;; === swap 5
(defisland a :tick 60 :out [(e (Events Int))] (send 1 -> e))
(defisland b :tick 20 :in [(e (Events Int) :from a)] :out [(n Int :init 0)] (send (count e) -> n))
(port b n)
```
