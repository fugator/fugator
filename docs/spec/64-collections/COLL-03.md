---
type: rule
id: COLL-03
title: "Der Code für eine Sammlung statt eines Elements"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "noch keine: Das Modell kennt die Signaturen nicht (Kasten `signatures` in [[20-expressions]])"
---
# COLL-03 Der Code für eine Sammlung statt eines Elements

> Wer eine Sammlung übergibt, wo ein Element erwartet wird, bekommt `E-TYP-06` mit dem Vorschlag `for-each`: `(sin (list 0.0 1.0))`.

Der erste Satz von Z8 ([[ADR-0052]]); er gibt dem Fehler aus [[COLL-02]] seinen Code. Für das Beispiel im Satz gab das Dokument `E-TYP-06`. Das Modell kennt `sin` nicht (Kasten `library` in [[20-expressions]]) und hält an:

```fuga clean open=library
(sin (list 0.0 1.0))
```

Ebenso an einem Operator, den es kennt, weil es die Signaturen nicht kennt:

```fuga clean open=signatures
(< (list 0.0 1.0) 0.5)
```

Mit `for-each`, wie der Vorschlag sagt, ist der Vergleich bestimmt:

```fuga clean value=[true|false]
(for-each [x (list 0.0 1.0)] (< x 0.5))
```
