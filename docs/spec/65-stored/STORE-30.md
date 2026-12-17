---
type: rule
id: STORE-30
title: "Ohne Bestätigung die letzte bewährte Fassung"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "N12 Punkt 3"
implementation: "kein eigener Code: der Swap beim Start ([[STORE-29]]) lehnt einen Verlust ohne Bestätigung ab ([[SWAP-14]]), und es läuft die Fassung des Laufs davor"
---
# STORE-30 Ohne Bestätigung die letzte bewährte Fassung

> Fehlt dabei eine Bestätigung, läuft die letzte bewährte Fassung.

Aus N12 Punkt 3, Satz 2 ([[ADR-0074]], Satz N30). Heißt `k` in derselben Island im zweiten Lauf `zahl`, findet der Swap für `k` keine Stelle; das ist ein Verlust ([[SWAP-12]]). Ohne `confirm` läuft die Fassung aus dem ersten Lauf weiter und sendet 4, 5:

```fuga clean value=0,1,2,0,4,5
(defisland zaehler :tick 60 :resume true
  :out [(n Int :init 0)]
  (let [k (+ (prev k 0) 1)]
    (send k -> n)))
(port zaehler n)
;; === restart 3
(defisland zaehler :tick 60 :resume true
  :out [(n Int :init 0)]
  (let [zahl (+ (prev zahl 0) 1)]
    (send zahl -> n)))
(port zaehler n)
```

Mit `confirm` läuft die neue Fassung, und `zahl` beginnt neu:

```fuga clean value=0,1,2,0,1,2
(defisland zaehler :tick 60 :resume true
  :out [(n Int :init 0)]
  (let [k (+ (prev k 0) 1)]
    (send k -> n)))
(port zaehler n)
;; === restart 3 confirm
(defisland zaehler :tick 60 :resume true
  :out [(n Int :init 0)]
  (let [zahl (+ (prev zahl 0) 1)]
    (send zahl -> n)))
(port zaehler n)
```
