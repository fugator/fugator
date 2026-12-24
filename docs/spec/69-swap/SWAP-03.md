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

Auch eine Island, die eine Fassung lang fehlt und danach unter ihrem alten Namen wiederkommt, ist eine neue: In der Fassung dazwischen steht keine, die der Swap ihr zuordnen könnte. Sie beginnt neu, und bis zu ihrer ersten Nachricht liest `main` wieder `:init` ([[PORT-06]]):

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

Ebenso ein Ausgang, der eine Fassung lang fehlt; die Island selbst zählt weiter:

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
