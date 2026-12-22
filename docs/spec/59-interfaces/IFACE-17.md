---
type: rule
id: IFACE-17
title: "Eine Typvariable, die nur :where nennt"
status: decided
diagnostic: E-FORM-03
decisions:
  - "[[ADR-0100]]"
---
# IFACE-17 Eine Typvariable, die nur `:where` nennt

> Nennt `:where` eine Typvariable, die in keinem Typ eines Parameters und nicht im Ergebnis steht, ist das `E-FORM-03` in der Zeile des `defop`.

Der Satz S7 aus [[ADR-0100]]; er beantwortet [[NR-96]] ohne Karte. Steht die Typvariable nur im `:where`, legt kein Aufruf fest, wofür sie steht ([[TYPE-16]]). Der Fehler steht an der Definition, wo er geschrieben ist, und schon ohne Aufruf; `E-FORM-03` ist der Code für ein `:where`, das nicht so geschrieben ist, wie [[IFACE-06]] es zeigt:

```fuga finding=E-FORM-03@2
(definterface Mischen [t] (mische [(a t)] -> t))
(defop f [(x Int)] -> Int :where [(Mischen q)] x)
(f 1)
```

Der Befund steht in der Zeile des `defop`, nicht in der des `:where`:

```fuga finding=E-FORM-03@2
(definterface Mischen [t] (mische [(a t)] -> t))
(defop f [(x Int)] -> Int
  :where [(Mischen q)]
  x)
1
```

Steht die Typvariable im Typ eines Parameters oder im Ergebnis, gilt der Satz nicht. Hier fehlt die Instanz `(Mischen Int)`, und das ist `E-TYP-12` am Aufruf ([[IFACE-03]]); in einer Liste rechnet das Modell:

```fuga finding=E-TYP-12@3
(definterface Mischen [t] (mische [(a t)] -> t))
(defop f [(x q)] -> q :where [(Mischen q)] x)
(f 1)
```

```fuga clean value=2
(definterface Mischen [t] (mische [(a t)] -> t))
(instance Mischen Int (mische [a] a))
(defop f [(xs (List q))] -> Int :where [(Mischen q)] (count xs))
(f (list 1 2))
```

Auch im Typ eines benannten Parameters:

```fuga clean value=1
(definterface Mischen [t] (mische [(a t)] -> t))
(instance Mischen Int (mische [a] a))
(defop f [(x Int) :y (y q)] -> Int :where [(Mischen q)] x)
(f 1 :y 2)
```

Auch in einem Typ der Bibliothek, wie in `advect` aus `17-rauch`. Was `Volume` ist, weiß das Modell nicht, und dort hält es an; die Typvariable `t` darin findet es trotzdem:

```fuga clean open=library
(defop f [(q (Volume t))] -> Int :where [(Lerp t)] 1)
1
```

Auch tiefer darin:

```fuga clean open=library
(defop f [(q (Volume (List t)))] -> Int :where [(Lerp t)] 1)
1
```

Steht sie nur in einem Typ, der falsch geschrieben ist, kommt dessen `E-TYP-03` und kein zweiter Befund, auch nicht am Aufruf (nach dem Paket [[ADR-0109]]):

```fuga finding=E-TYP-03@2
(definterface Mischen [t] (mische [(a t)] -> t))
(defop f [(xs (1 q))] -> Int :where [(Mischen q)] (count xs))
(f [1])
```

Kleingeschrieben ist auch ein Name mit einem Großbuchstaben darin, wie `eL` in [[TYPE-16]] ([[TYPE-08]]):

```fuga clean open=library
(defop f [(q (Volume eL))] -> Int :where [(Lerp eL)] 1)
1
```

## Modell

Die Typvariablen einer Signatur sammelt `type_from` in [[54-types]], auch aus einem Typ der Bibliothek, den es sonst nicht weiter liest.

```python
@rule('IFACE-17')
def where_names_unbound(facts):
    """A type variable that :where names stands in the type of a parameter or in the result."""
    for node, var in facts.notes.get('where-unbound', []):
        yield Finding('E-FORM-03', node.line, f':where von {node.items[1].text} nennt {var.text}, das in keinem Typ eines Parameters und nicht im Ergebnis steht')
```
