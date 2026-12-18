---
type: rule
id: SWAP-17
title: ":const gibt es nicht"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "kern 7 Nr. 19"
implementation: "kein eigener Code: `:const` ist an einem `Stored` eine andere Angabe ([[STORE-11]]) und am Kopf einer Island ein Wort, das sie nicht kennt ([[ISLAND-14]]); den Export kennt das Modell nicht"
---
# SWAP-17 :const gibt es nicht

> `:const` gibt es nicht; gebacken wird beim Export.

Aus kern 7 Nr. 19, Satz 3 ([[ADR-0074]], Satz N48). Wie in [[STORE-11]]:

```fuga finding=E-FORM-03@1
(Stored n :type Int :else 0 :const true)
0
```

Ebenso am Kopf einer Island ([[ISLAND-14]]):

```fuga finding=E-FORM-03@1
(defisland a :tick 60 :const true :out [(n Int :init 0)] (send 1 -> n))
```
