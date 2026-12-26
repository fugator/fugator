---
type: rule
id: IFACE-09
title: "Eine Instanz ist vollständig"
status: decided
diagnostic: E-TYP-16
decisions:
  - "[[ADR-0063]]"
---
# IFACE-09 Eine Instanz ist vollständig

> Eine Instanz definiert jede Methode ihres Interfaces genau einmal, mit so vielen Parametern, wie die Methode hat, und ohne Typen; sonst ist es `E-TYP-16`.

N12 zu P7 ([[ADR-0063]]). Die Typen der Parameter folgen aus dem Interface und dem Typ der Instanz. Vollständig; der Wert ist 1.5:

```fuga clean value=1.5
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(instance Mischen Float (mischen [a b] (/ (+ a b) 2.0)))
(mischen 1.0 2.0)
```

Mit einem Parameter zu wenig:

```fuga finding=E-TYP-16@2
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(instance Mischen Float (mischen [a] a))
(mischen 1.0 2.0)
```

Ohne Methode:

```fuga finding=E-TYP-16@2
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(instance Mischen Float)
```

Mit Typen an den Parametern:

```fuga finding=E-TYP-16@2
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(instance Mischen Float (mischen [(a Float) (b Float)] a))
```

Eine Methode zweimal und eine Methode, die das Interface nicht hat:

```fuga finding=E-TYP-16@2
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(instance Mischen Float (mischen [a b] a) (mischen [a b] b))
```

```fuga finding=E-TYP-16@2
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(instance Mischen Float (mischen [a b] a) (teilen [a b] b))
```

Im Körper der Methode haben die Parameter den Typ der Instanz; `(not a)` an einem `Float` ist deshalb ein Fehler ([[TYPE-04]]):

```fuga finding=E-TYP-09@2
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(instance Mischen Float (mischen [a b] (if (not a) a b)))
```

Der Körper hat den Typ, den das Interface für das Ergebnis sagt:

```fuga finding=E-TYP-09@2
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(instance Mischen Float (mischen [a b] true))
```

Typen an den Parametern sind auch dort falsch, wo offen ist, was das Interface sagt ([[TYPE-33]], [[FIND-12]]):

```fuga finding=E-NAME-02@1,E-TYP-16@2
(definterface Halb [t] (halb [(a t)] -> t) (halb [(a t)] -> t))
(instance Halb Float (halb [(a Float)] a))
(halb 1.0)
```

```fuga finding=E-FORM-03@1,E-TYP-16@2
(definterface Halb (halb [(a t)] -> t))
(instance Halb Float (halb [(a Float)] a))
1
```

## Modell

```python
@rule('IFACE-09')
def instance_complete(facts):
    return typed_findings(facts, 'E-TYP-16')
```
