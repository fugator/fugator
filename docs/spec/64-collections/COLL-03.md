---
type: rule
id: COLL-03
title: "Der Code für eine Sammlung statt eines Elements"
status: decided
diagnostic: E-TYP-06
decisions:
  - "[[ADR-0052]]"
---
# COLL-03 Der Code für eine Sammlung statt eines Elements

> Wer eine Sammlung übergibt, wo ein Element erwartet wird, bekommt `E-TYP-06` mit dem Vorschlag `for-each`: `(sin (list 0.0 1.0))`.

Der erste Satz von Z8 ([[ADR-0052]]); er gibt dem Fehler aus [[COLL-02]] seinen Code. Für das Beispiel im Satz gab das Dokument `E-TYP-06`. Das Modell kennt `sin` nicht (Kasten `library` in [[20-expressions]]) und hält an:

```fuga clean open=library
(sin (list 0.0 1.0))
```

An einem Operator, den es kennt, gibt es den Code:

```fuga finding=E-TYP-06@1
(< (list 0.0 1.0) 0.5)
```

Mit `for-each`, wie der Vorschlag sagt, ist der Vergleich bestimmt:

```fuga clean value=[true|false]
(for-each [x (list 0.0 1.0)] (< x 0.5))
```

Eine Liste, wo ein Element erwartet wird, ist ein Fehler, auch über einen Namen; mit `for-each` geht es (die drei Beispiele kamen mit [[ADR-0080]] von [[COLL-02]]):

```fuga finding=E-TYP-06@1
(+ [1 2] 1)
```

Von [[COLL-02]], das mit [[ADR-0080]] wegfiel:

```fuga finding=E-TYP-06@2
(let [xs [1 2]]
  (* xs 2))
```

Mit `for-each`, wie der Vorschlag sagt, ist die Rechnung bestimmt:

```fuga clean value=[2|3]
(for-each [x [1 2]] (+ x 1))
```

## Modell

Den Befund findet der Prüfer der Typen ([[54-types]]); die Regel gibt ihn.

```python
@rule('COLL-03')
def collection_for_element(facts):
    """A collection where an element is expected."""
    return typed_findings(facts, 'E-TYP-06')
```
