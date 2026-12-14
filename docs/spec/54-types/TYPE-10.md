---
type: rule
id: TYPE-10
title: "Keine eigenen Typparameter"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "`record_parts` und `enum_parts` in [[56-records]]; den Befund gibt [[FORM-01]]"
---
# TYPE-10 Keine eigenen Typparameter

> `defrecord` und `defenum` haben keine Typparameter, das ist ein Fehler.

Aus P3 ([[ADR-0036]]). v0.2 erlaubte `(defrecord (Keyframe v) (t Float) (wert v))`; das ist ein Fehler, ebenso ein Enum mit Typparameter:

```fuga finding=E-FORM-03@1
(defrecord (Keyframe v) (t Float) (wert v))
```

```fuga finding=E-FORM-03@1
(defenum (Vielleicht v) (Nichts) (Etwas (wert v)))
```

Generisch bleiben die Typen der Bibliothek, und sie dürfen in einem Feld stehen; P3 sagt: "Generisch sind die Typen der Bibliothek (`List`, `Option`, `Result` …) und `defop`." Das ist gültig:

```fuga clean
(defrecord Strich (punkte (List Float)))
```
