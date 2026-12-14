---
type: rule
id: PURE-38
title: "Umgebungsfrei ist rein und liest nichts"
status: proposed
source: "kern 3 Nr. 1 (Nachtrag vom 03.12.2026, NF Schritt 2)"
implementation: "kein eigener Code: Ob ein Operator Zustand hat und was er liest, leitet der Prüfer ab ([[DEFOP-19]], [[DEFOP-17]]); verlangt ist umgebungsfrei im Modell nur in Methoden ([[PURE-22]]), die übrigen Stellen kennt es nicht (Kasten `pure-places` in [[53-purity]])"
---
# PURE-38 Umgebungsfrei ist rein und liest nichts

> Umgebungsfrei ist ein Operator, der rein ist und nichts liest; sein Ergebnis hängt nur an den Argumenten und am Programm.

Aus dem Nachtrag vom 03.12.2026 zu `kern.md` 3 Nr. 1, nach „Dazu kommt ein zweites Wort:“. Rein ist ein Operator ohne Zustand und ohne Wirkung ([[PURE-36]], [[PURE-05]]); was er lesen kann, zählt [[PURE-49]] auf. Verlangt ist umgebungsfrei in Methoden ([[PURE-45]]) und an den Stellen, die [[PURE-21]] nennt; der Code dort ist E-FREI-01.

`doppelt` ist umgebungsfrei; eine Methode darf ihn aufrufen, und das ergibt true:

```fuga clean value=true
(defop doppelt [(x Int)] -> Int (* x 2))
(definterface Teste [t]
  (teste [(x t)] -> Bool))
(instance Teste Int
  (teste [x] (< 0 (doppelt x))))
(teste 1)
```

`frisch` ist rein, aber nicht umgebungsfrei, denn es liest `(entered?)`. In der Methode verlangt der Satz deshalb E-FREI-01 am Aufruf `(frisch)` in Zeile 5, in der Instanz ([[PURE-24]]):

```fuga finding=E-FREI-01@5
(defop frisch [] -> Bool (entered?))
(definterface Teste [t]
  (teste [(x t)] -> Bool))
(instance Teste Int
  (teste [x] (frisch)))
(teste 1)
```
