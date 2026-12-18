---
type: rule
id: STORE-17
title: "Umbenennen braucht :was"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "E17 Regel 11"
implementation: "kein eigener Code: wie `:was` geschrieben wird und was es bewirkt, sagt [[STORE-18]], was der Prüfer meldet, [[STORE-19]]"
---
# STORE-17 Umbenennen braucht :was

> Umbenannter `Stored`-Name braucht `:was`; der Compiler meldet, wenn ein `Stored`-Name verschwindet und ein neuer mit gleichem Typ auftaucht.

Aus E17 Regel 11, Satz 3 ([[ADR-0074]], Satz N17). Wie `:was` geschrieben wird, sagt E17 nicht; das sagt [[STORE-18]] (P3). „Der Compiler meldet“ ist im Modell der Prüfer zwischen zwei Fassungen ([[STORE-19]]). Mit `:was` liest `besuche` im zweiten Lauf, was unter `besucher` gespeichert ist; ohne beginnt es mit `:else`, und der Prüfer warnt:

```fuga clean value=0,1,2,3
(Stored besucher :type Int :else 0)
(let [v (stored besucher)] (Save besucher (+ v 1)) v)
;; === restart 2
(Stored besuche :type Int :else 0 :was [besucher])
(let [v (stored besuche)] (Save besuche (+ v 1)) v)
```

```fuga finding=W-SPEICHER-01@4 value=0,1,0,1
(Stored besucher :type Int :else 0)
(let [v (stored besucher)] (Save besucher (+ v 1)) v)
;; === restart 2
(Stored besuche :type Int :else 0)
(let [v (stored besuche)] (Save besuche (+ v 1)) v)
```
