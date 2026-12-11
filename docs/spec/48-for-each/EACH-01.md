---
type: rule
id: EACH-01
title: "for-each ist die einzige Form pro Element"
status: decided
source: "kern 5.2 Nr. 1 (E2)"
decisions:
  - "[[ADR-0052]]"
implementation: "folgt aus dem Gerüst: Kein Operator des Modells läuft von selbst über die Elemente einer Sammlung; was er stattdessen tut, sagt [[COLL-02]]"
---
# EACH-01 `for-each` ist die einzige Form pro Element

> `for-each` ist die einzige Form pro Element.

Der erste Satz von kern 5.2 Nr. 1, wörtlich ([[ADR-0052]], Z15). Was für jedes Element einer Sammlung gerechnet werden soll, schreibt man als `for-each`:

```fuga clean value=[2|4|6]
(for-each [x [1 2 3]] (* x 2))
```

Ein Operator läuft nicht von selbst über die Elemente (W4 Regel 1). Wer eine Liste übergibt, wo eine Zahl erwartet wird, bekommt einen Fehler mit dem Vorschlag `for-each` ([[COLL-02]]); das Modell prüft keine Typen und hält an (Kasten `signatures` in [[20-expressions]]):

```fuga clean open=signatures
(* [1 2 3] 2)
```

Auch die eingebauten Operatoren mit Delegate laufen über die Elemente, aber nur in ihrer festen Art: `filter`, `fold` und die `iterate`-Formen ([[64-collections]]). Pro Element mit eigenem Zustand und eigenem Ergebnis rechnet nur der `for-each`.
