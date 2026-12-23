---
type: rule
id: STATE-13
title: "Ohne `:key`"
status: decided
diagnostic: E-AUFRUF-01
decisions:
  - "[[ADR-0113]]"
implementation: "`call_with` in [[54-types]] mit der Signatur aus [[STATE-11]]"
---
# STATE-13 Ohne `:key`

> Ohne `:key` sind `added` und `removed` `E-AUFRUF-01`.

Satz N13 zu W1 ([[ADR-0113]]), wie [[FADE-46]] für `retain`. E7 schrieb den Schlüssel als zweites Argument, `(removed xs schlüssel)`; das ist derselbe Fehler.

```fuga clean value=[]
(added [1 2] :key (fn [x] x))
```

```fuga finding=E-AUFRUF-01@1
(added [1 2])
```

```fuga finding=E-AUFRUF-01@1
(removed [1 2])
```

```fuga finding=E-AUFRUF-01@1
(removed [1 2] (fn [x] x))
```
