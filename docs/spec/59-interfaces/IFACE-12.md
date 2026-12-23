---
type: rule
id: IFACE-12
title: "`Unit` hat kein `=`"
status: decided
diagnostic: E-TYP-12
decisions:
  - "[[ADR-0063]]"
implementation: "`has_equality` in [[54-types]]; den Befund gibt [[IFACE-01]]"
---
# IFACE-12 `Unit` hat kein `=`

> `Unit` hat kein `=`.

N19 zu P13 ([[ADR-0063]]). [[IFACE-01]] zählt auf, was von selbst vergleicht, und `Unit` steht nicht darin. Der Code ist `E-TYP-12`, wie an jedem Typ ohne `=`:

```fuga finding=E-TYP-12@1
(= (nothing) (nothing))
```

```fuga finding=E-TYP-12@2
(let [a (nothing)]
  (= a a))
```

Wann zwei Listen gleich sind, sagen [[DATA-37]] und [[DATA-38]]:

```fuga clean value=true
(= [1] [1])
```

Ob ein Pool `=` hat, sagt die Bibliothek (NM); dort hält das Modell an:

```fuga clean open=library
(let [p (append (pool Int :capacity 2 :domain :cpu) [1])]
  (= p p))
```
