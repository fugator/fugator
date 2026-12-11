---
type: rule
id: COLL-27
title: "Ein Element statt einer Sammlung an append ist ein Fehler"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "noch keine: Ob ein Argument ein Element oder eine Sammlung ist, sagen die Typen (Kasten `signatures` in [[20-expressions]])"
---
# COLL-27 Ein Element statt einer Sammlung an `append` ist ein Fehler

> Steht an der Stelle von `ys` ein Element, ist es `E-TYP-07`, mit dem Vorschlag `(list …)`.

N6 ([[ADR-0052]], Karte zu F4); `ys` ist das zweite Argument von `(append xs ys)` ([[COLL-22]]). Für das Beispiel aus dem Dokument gab es `E-TYP-07` mit dem Vorschlag `(list 3)`. Das Modell kennt die Typen nicht und hält an:

```fuga clean open=signatures
(append (list 1 2) 3)
```

So, wie der Vorschlag es schreibt:

```fuga clean value=[1|2|3]
(append (list 1 2) (list 3))
```

Im Korpus hängen vier Aufrufe ein einzelnes Element an: `01-julia` Zeile 44, `15-strich-leben` Zeile 63, `18-klang` Zeile 63 und `projekt/welt` Zeile 22. Der Korpus bleibt, wie er ist; als erwartete Befunde nach [[ADR-0037]] kommen sie mit dem Pull Request, nach dem das Modell `E-TYP-07` meldet ([[ADR-0052]], „Folgen“).
