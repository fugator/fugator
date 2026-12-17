---
type: rule
id: FADE-48
title: "Schlüssel von `retain`"
status: decided
decisions:
  - "[[ADR-0070]]"
diagnostic: E-TYP-02
implementation: "`key` in [[54-types]], gerufen von `type_retain` in [[FADE-42]]"
---
# FADE-48 Schlüssel von `retain`

> Schlüssel von `retain` sind `Int`, `String`, `Id` und Enums; jeder andere Typ ist `E-TYP-02`.

Aus P13 ([[ADR-0070]]), wie bei `for-each` ([[EACH-21]], [[EACH-22]]):

```fuga finding=E-TYP-02@1
(retain [0.5] :key (fn [x] x) :for 1.0)
```

```fuga clean value=["a"|"b"]
(for-each [r (retain ["a" "b"] :key (fn [x] x) :for 1.0)]
  r.value)
```
