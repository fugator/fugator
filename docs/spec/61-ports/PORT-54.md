---
type: rule
id: PORT-54
title: "Ein Teil ohne alten Wert an einem Port"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "`sent_on` in [[98-finite]]"
---
# PORT-54 Ein Teil ohne alten Wert an einem Port

> Fehlt dort einem Teil ein alter Wert, kommt er aus dem `:init` am Ausgang der Island und sonst vom neutralen Wert seines Typs.

Satz N9 zu W3 ([[ADR-0162]]); „dort“ ist an einem Wert-Port ([[PORT-53]]). Jeder Leser bekommt dieselbe Nachricht, auch einer mit eigenem `:init` ([[PORT-09]]):

```fuga clean value=[0.0|7.0],[1.0|9.0],[1.0|9.0]
(defisland a :tick 60 :out [(xs (List Float) :init [0.0 9.0])] (send [1.0 (/ 0.0 0.0)] -> xs))
(port a xs :init [0.0 7.0])
```

Hat das `:init` keine solche Stelle, ist es der neutrale Wert ([[FINITE-14]]):

```fuga clean value=[3.0],[1.0|0.0],[1.0|0.0]
(defisland a :tick 60 :out [(xs (List Float) :init [3.0])] (send [1.0 (/ 0.0 0.0)] -> xs))
(port a xs)
```

Scheitert das `:init`, gibt es keinen Teil her ([[FAIL-38]]), und auch dann ist es der neutrale Wert:

```fuga finding=W-HINWEIS-30@1 value=[],[1.0|0.0],[1.0|0.0]
(defisland a :tick 60 :out [(xs (List Float) :init [(at! [9.0] 3)])] (send [1.0 (/ 0.0 0.0)] -> xs))
(try (port a xs) :else [])
```

Ein Ausgang von `main` hat kein `:init` ([[PORT-32]]):

```fuga clean value=() effects=[1.0|0.0]->p
(send [1.0 (/ 0.0 0.0)] -> p)
```

Das gilt auch, wenn kein Teil endlich ist: Eine Zelle nähme die Liste an ([[FINITE-13]]), und dass sie ein Element hat, ist neu. Im nächsten Tick ist es das nicht mehr, und es geht nichts hinaus ([[PORT-53]]):

```fuga clean value=(),(),() effects=[0.0]->p,-,-
(send [(/ 0.0 0.0)] -> p)
```

Eine einzelne Zahl nähme die Zelle nicht an, und es geht nie etwas hinaus:

```fuga clean value=(),() effects=-,-
(send (/ 0.0 0.0) -> p)
```
