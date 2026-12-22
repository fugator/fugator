---
type: rule
id: DEFOP-24
title: "Erst die positionellen Argumente, dann die benannten"
status: decided
source: "K1 Regel 2, Satz 1"
decisions:
  - "[[ADR-0063]]"
implementation: "`call_with` in [[54-types]], die Befunde in [[DEFOP-34]] und [[TYPE-04]]"
---
# DEFOP-24 Erst die positionellen Argumente, dann die benannten

> Beim Aufruf stehen zuerst die positionellen Argumente, vollständig, danach die benannten als Paare in beliebiger Reihenfolge.

Z1.16 ([[ADR-0063]]). Hier fehlt ein positionelles Argument vor dem Paar, wie im Fehlerkorpus F42: Das ist `E-AUFRUF-01` ([[DEFOP-34]]). Bis [[ADR-0109]] kam `E-TYP-09` dazu, weil an der Stelle von `b` das Keyword `:gewicht` steht und kein `Float`; seitdem prüft der Prüfer in so einem Aufruf jedes Argument für sich ([[FIND-16]]):

```fuga finding=E-AUFRUF-01@3
(defop mische [(a Float) (b Float) :gewicht (gewicht Float :default 0.5)] -> Float
  (+ (* a (- 1.0 gewicht)) (* b gewicht)))
(mische 0.2 :gewicht 0.3)
```

Vollständig ist der Wert 0.625:

```fuga clean value=0.625
(defop mische [(a Float) (b Float) :gewicht (gewicht Float :default 0.5)] -> Float
  (+ (* a (- 1.0 gewicht)) (* b gewicht)))
(mische 0.5 1.0 :gewicht 0.25)
```

Ein Paar vor den positionellen Argumenten ist es ebenso:

```fuga finding=E-AUFRUF-01@3
(defop mische [(a Float) (b Float) :gewicht (gewicht Float :default 0.5)] -> Float
  (+ (* a (- 1.0 gewicht)) (* b gewicht)))
(mische :gewicht 0.25 0.5 1.0)
```
