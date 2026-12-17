---
type: rule
id: STORE-31
title: "Ein geänderter Startwert"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "kern 4.2 Nr. 5"
implementation: "kein eigener Code: ein Swap behält, was er zuordnet ([[SWAP-02]]), auch eine Zelle, deren Startwert sich ändert; erst ein Start ohne Wiederaufnahme ([[STORE-21]]) rechnet den neuen Startwert"
---
# STORE-31 Ein geänderter Startwert

> Ein geänderter Startwert wirkt im Betrieb nicht von selbst.

Aus kern 4.2 Nr. 5 und E6, je der erste Satz ([[ADR-0074]], Satz N31). Den Rest von kern 4.2 Nr. 5, den Plan und die Bestätigung, kennt das Modell nicht (Kasten `hints` in [[69-swap]]). Z5: Nach dem Swap zählt `n` von 3 weiter, nicht von 100:

```fuga clean value=1,2,3,4,5,6
(let [n (+ (prev n 0) 1)]
  n)
;; === swap 3
(let [n (+ (prev n 100) 1)]
  n)
```

Nach einem Neustart beginnt `main` neu, und der neue Startwert wirkt:

```fuga clean value=1,2,3,101,102,103
(let [n (+ (prev n 0) 1)]
  n)
;; === restart 3
(let [n (+ (prev n 100) 1)]
  n)
```
