---
type: rule
id: SIGN-02
title: "Ein eigenes Rechenzeichen ist kein Name"
status: decided
decisions:
  - "[[ADR-0130]]"
implementation: "`NAMELESS` in [[70-modules]], `is_sign` in [[52-defop]] und `signs_read` in [[84-own-signs]]: Der Leser gibt ihm einen Namen, den kein Text schreiben kann, und kein Modul führt ihn unter seinen Namen"
---
# SIGN-02 Ein eigenes Rechenzeichen ist kein Name

> Ein eigenes Rechenzeichen ist kein Name: Was eine Regel über den Namen eines `defop` sagt, gilt für es nicht.

Satz N3 zu Karte 2 ([[ADR-0130]]). Daraus folgt: `use` bringt ein eigenes Rechenzeichen nicht, `:private` nennt es nicht, und es verdeckt weder das eingebaute noch ein anderes. Es ist damit von diesen Regeln ausgenommen, deren Wortlaut bleibt: [[DEFOP-07]], [[DEFOP-08]], [[DEFOP-11]], [[DEFOP-12]], [[IFACE-13]], [[MOD-01]], [[MOD-02]], [[MOD-03]], [[MOD-07]], [[MOD-10]], [[MOD-11]], [[MOD-12]] und [[MOD-27]]. Wo es gilt, sagt statt [[DEFOP-07]] und [[MOD-02]] die Regel [[SIGN-04]].

Ein Wert vom Typ `Int` rechnet weiter wie ohne das `defop` ([[DEFOP-08]]):

```fuga clean value=3
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(+ 1 2)
```

Auch eines an falscher Stelle ([[DEFOP-06]]) nimmt seinem Modul das eingebaute nicht:

```fuga finding=E-FORM-04@4,E-TYP-09@5
(module haupt)
(use fx)
(defrecord Meter (wert Float))
(let [z 1] (defop + [(a Meter) (b Meter)] -> Meter a))
(+ 1 true)
;; ---
(module fx)
(defop glow [(x Float)] -> Float x)
```

Zwei `defop` heißen `+` und sind keine zweite Definition desselben Namens ([[DEFOP-11]]):

```fuga clean value=1.5
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(defrecord Lack (rot Float))
(defop + [(a Lack) (b Lack)] -> Lack (Lack :rot (+ a.rot b.rot)))
(let [m (+ (Meter :wert 0.5) (Meter :wert 0.5))
      l (+ (Lack :rot 0.25) (Lack :rot 0.25))]
  (+ m.wert l.rot))
```

`geo` legt `+` für `Meter` fest und `farbe` für `Lack`. Als Name wäre `+` mit zwei `use` der Befund `E-NAME-06` ([[MOD-12]]):

```fuga clean value=3
(module haupt)
(use geo farbe)
(+ 1 2)
;; ---
(module geo)
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
;; ---
(module farbe)
(defrecord Lack (rot Float))
(defop + [(a Lack) (b Lack)] -> Lack (Lack :rot (+ a.rot b.rot)))
```

`:private` kann ein Rechenzeichen nicht nennen ([[MOD-27]], Z6):

```fuga finding=E-MODUL-02@1
(module haupt :private [+])
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
```

Auch über den Vorsatz eines `use` mit `:as` ist es nicht zu erreichen; `g/+` gibt es nicht:

```fuga finding=E-NAME-07@3
(module haupt)
(use geo :as g)
(g/+ 1 2)
;; ---
(module geo)
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
```

Eine Bindung mit dem Namen `+` verdeckt in ihrem `let` jedes `+`, auch das eigene ([[LET-08]], P9):

```fuga clean value=12.0
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(let [+ (fn [a b] (* a.wert b.wert))]
  (+ (Meter :wert 3.0) (Meter :wert 4.0)))
```
