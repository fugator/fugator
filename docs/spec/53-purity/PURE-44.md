---
type: rule
id: PURE-44
title: "Methoden sind immer rein"
status: proposed
source: "kern 3 Nr. 3"
implementation: "noch keine: Das Modell kennt weder Interfaces noch Instanzen (Kasten `methods` in [[53-purity]])"
---
# PURE-44 Methoden sind immer rein

> Methoden von Interfaces sind immer rein (W3).

Der erste Satz von `kern.md` 3 Nr. 3. Der Nachtrag dazu sagt mehr: Methoden sind umgebungsfrei ([[PURE-45]]), also rein und ohne Lesen ([[PURE-38]]). Ein Fehler in einer Methode steht in der Instanz ([[PURE-24]]) und hat den Code E-FREI-01 ([[PURE-21]]).

Eine Methode mit Zustand: Der Satz verlangt einen Fehler an der Zelle in Zeile 4, mit E-FREI-01. Das Modell kennt Interfaces nicht:

```fuga open=library
(definterface Glatt [t]
  (glatt [(x t)] -> t))
(instance Glatt Int
  (glatt [x] (let [y (+ (prev y 0) x)] y)))
(glatt 1)
```

Eine reine Methode ist gültig, und das ergibt 2:

```fuga clean open=library
(definterface Doppelt [t]
  (doppelt [(x t)] -> t))
(instance Doppelt Int
  (doppelt [x] (* x 2)))
(doppelt 1)
```
