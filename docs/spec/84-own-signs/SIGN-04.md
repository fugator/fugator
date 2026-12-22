---
type: rule
id: SIGN-04
title: "Ein eigenes Rechenzeichen gilt in jedem Modul"
status: decided
decisions:
  - "[[ADR-0130]]"
implementation: "`signs_read` in [[84-own-signs]] fragt an jedem Aufruf jedes Moduls nach allen Festlegungen des Programms"
---
# SIGN-04 Ein eigenes Rechenzeichen gilt in jedem Modul

> Ein eigenes Rechenzeichen gilt in jedem Modul des Programms, auch in einem, das sein Modul nicht benutzt.

Satz N6 zu Karte 2 ([[ADR-0130]]), wie [[MOD-49]] es für Instanzen sagt. `geo` definiert `Meter`, `strecken` legt `+` dafür fest, und nur `rechnen` benutzt `strecken`. Zum Programm gehört `strecken` damit ([[MOD-33]]), und `haupt` rechnet 1 Meter plus 2 Meter, ohne es zu nennen:

```fuga clean value=7.0
(module haupt)
(use geo rechnen)
(let [m (+ (Meter :wert 1.0) (Meter :wert 2.0))]
  (+ m.wert (weg)))
;; ---
(module geo)
(defrecord Meter (wert Float))
;; ---
(module strecken)
(use geo)
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
;; ---
(module rechnen)
(use geo strecken)
(defop weg [] -> Float
  (let [m (+ (Meter :wert 2.0) (Meter :wert 2.0))]
    m.wert))
```

Es gilt auch in dem Modul, das den Typ definiert und `strecken` nicht kennt:

```fuga clean value=4.0
(module haupt)
(use geo strecken)
(let [m (doppelt (Meter :wert 2.0))]
  m.wert)
;; ---
(module geo)
(defrecord Meter (wert Float))
(defop doppelt [(m Meter)] -> Meter (+ m m))
;; ---
(module strecken)
(use geo)
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
```

Ein Modul, das niemand benutzt, gehört nicht zum Programm ([[MOD-33]]), und was es festlegt, gilt nicht:

```fuga finding=E-TYP-09@3
(module haupt)
(use geo)
(+ (Meter :wert 1.0) (Meter :wert 2.0))
;; ---
(module geo)
(defrecord Meter (wert Float))
;; ---
(module strecken)
(use geo)
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
```
