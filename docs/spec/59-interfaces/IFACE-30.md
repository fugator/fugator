---
type: rule
id: IFACE-30
title: "Kein `Lerp` für ein Enum"
status: decided
decisions:
  - "[[ADR-0112]]"
diagnostic: E-TYP-12
implementation: "`declare_derives` in [[59-interfaces]]"
---
# IFACE-30 Kein `Lerp` für ein Enum

> `(derive Lerp E)` für ein Enum `E` ist `E-TYP-12`.

Satz N61 zu W4 ([[ADR-0112]]): Zwischen zwei Fällen liegt keiner.

```fuga finding=E-TYP-12@2
(defenum F (A) (B))
(derive Lerp F)
```

```fuga finding=E-TYP-12@2
(defenum F (A Float) (B Float))
(derive Lerp F)
```

Von Hand geht es, denn dann sagt das Programm, wann es springt:

```fuga clean value=true
(defenum F (A) (B))
(instance Lerp F (lerp [a b w] (if (< w 0.5) a b)))
(= (lerp (A) (B) 0.5) (B))
```
