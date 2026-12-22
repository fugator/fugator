---
type: rule
id: DEVICE-01
title: "Ein Gerät nennt seine Ausgänge selbst"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`DEVICES` und `device_stops` in [[86-devices]], `own_entries` in [[72-sources]]"
---
# DEVICE-01 Ein Gerät nennt seine Ausgänge selbst

> Die Arten `OscIn` und `Serial` nennen ihre Ausgänge selbst: Hinter `:out` steht ein Vektor von Einträgen `(name Typ angaben…)`.

Satz N1 zu F1 ([[ADR-0124]]).

So steht an einer Stelle, was ein Sensor liefert, und der Prüfer hilft beim Lesen. Die Schreibweise ist die vom Kopf einer Island ([[PORT-01]]).

```fuga clean value=3.0,3.0,0.800000011920929
(OscIn sensor :port 9000 :out [(abstand Float :init 3.0)])
(port sensor abstand)
;; @ 2 sensor abstand 0.8
```

```fuga clean value=0.5,0.5
(Serial arduino :device "/dev/ttyUSB0" :out [(wert Float :init 0.5) (taste Bool :init false)])
(if (port arduino taste) 1.0 (port arduino wert))
```

Ein Name, den das Gerät nicht nennt, ist kein Ausgang ([[SRC-02]]):

```fuga finding=E-PORT-03@2
(OscIn sensor :port 9000 :out [(abstand Float :init 3.0)])
(port sensor abstnad)
```

Steht unter `:out` etwas anderes als ein Vektor von Einträgen, ist es `E-FORM-03` ([[FORM-01]]), auch ein `:init` an Events:

```fuga finding=E-FORM-03@1
(OscIn sensor :port 9000 :out (abstand Float :init 3.0))
(port sensor abstand)
```
```fuga finding=E-FORM-03@1
(OscIn sensor :port 9000 :out [(abstand Float :von "/abstand" :init 3.0)])
(port sensor abstand)
```
```fuga finding=E-FORM-03@1
(OscIn pult :port 8000 :out [(go (Events Unit) :init 0)])
(count (port pult go))
```
