---
type: rule
id: RASTER-32
title: "Direkt passende Typen gehen vor"
status: decided
source: "E9 Regel 7"
decisions:
  - "[[ADR-0058]]"
implementation: "`Method.at` in [[59-interfaces]]: welche Instanz ein Raster nimmt, sagen die Typen der Raster; dort hält das Modell an (Kasten `raster-signatures` in [[67-rasters]])."
---
# RASTER-32 Direkt passende Typen gehen vor

> Direkt passende Typen (Instanzen) gehen vor.

Der Satz aus E9 Regel 7, wörtlich ([[ADR-0058]], Z1.28). Hat ein Interface eine Instanz für `Float` und eine für `(Texture Float)`, nimmt der Aufruf mit einem Raster die zweite, ohne Lifting. Mit einem `Float` nimmt der Aufruf die Instanz für `Float` ([[IFACE-11]]); der Wert ist 1.0:

```fuga clean value=1.0
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell Float (hell [x] x))
(hell 1.0)
```

Vor [[ADR-0063]] stand hier dieses Beispiel und hielt an `library`. Typen an den Parametern der Methode einer Instanz sind `E-TYP-16` ([[IFACE-09]]); den großgeschriebenen Namen `T` definiert nichts, und dort hält das Modell dazu an ([[TYPE-09]]). Ein Beispiel der Sprache kann nicht beides zugleich erwarten, darum hier der Prüfer selbst:

```pycon
>>> facts = gather(read('(definterface Hell [T] (hell [(x T)] -> Float))\n(instance Hell Float (hell [(x Float)] -> Float x))\n(hell 1.0)'))
>>> sorted(typing(facts).found), facts.undetermined
([('E-TYP-16', 2)], ['library: Typ T in Zeile 1'])
```

Den Typ `(Texture Float)` kennt das Modell nicht; es hält an `library`:

```fuga clean open=library size=2x1
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell Float (hell [x] x))
(instance Hell (Texture Float) (hell [x] 2.0))
(hell (generate (rel 1.0) (fn [p] 1.0)))
```

Welche Instanz ein Raster nimmt, sagen die Typen der Raster, die der Prüfer nicht kennt; mit nur einer Instanz für `Float` hält das Modell an (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures size=2x1
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell Float (hell [x] x))
(hell (generate (rel 1.0) (fn [p] 1.0)))
```
