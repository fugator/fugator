---
type: rule
id: PURE-44
title: "Methoden sind immer rein"
status: proposed
source: "kern 3 Nr. 3"
implementation: "`not_free_of_environment` in [[59-interfaces]] ([[PURE-22]]): Zustand in einer Methode ist E-FREI-01; eine Wirkung meldet das Modell noch nicht und hält an ihr an (Kasten `effect-purity` in [[62-effects]])"
---
# PURE-44 Methoden sind immer rein

> Methoden von Interfaces sind immer rein (W3).

Der erste Satz von `kern.md` 3 Nr. 3. Der Nachtrag dazu sagt mehr: Methoden sind umgebungsfrei ([[PURE-45]]), also rein und ohne Lesen ([[PURE-38]]). Ein Fehler in einer Methode steht in der Instanz ([[PURE-24]]) und hat den Code E-FREI-01 ([[PURE-21]]).

Eine Methode mit Zustand: Der Satz verlangt einen Fehler an der Zelle in Zeile 4, mit E-FREI-01:

```fuga finding=E-FREI-01@4
(definterface Glatt [t]
  (glatt [(x t)] -> t))
(instance Glatt Int
  (glatt [x] (let [y (+ (prev y 0) x)] y)))
(glatt 1)
```

Eine reine Methode ist gültig, und das ergibt 2:

```fuga clean value=2
(definterface Doppelt [t]
  (doppelt [(x t)] -> t))
(instance Doppelt Int
  (doppelt [x] (* x 2)))
(doppelt 1)
```
