---
type: rule
id: COLL-27
title: "Ein Element statt einer Sammlung an append ist ein Fehler"
status: decided
diagnostic: E-TYP-07
decisions:
  - "[[ADR-0052]]"
  - "[[ADR-0080]]"
---
# COLL-27 Ein Element statt einer Sammlung an `append` ist ein Fehler

> Steht in `(append xs ys)` an der Stelle von `ys` ein Element, ist es `E-TYP-07`, mit dem Vorschlag `(list …)`.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Steht an der Stelle von `ys` ein Element, ist es `E-TYP-07`, mit dem Vorschlag `(list …)`.“, aus [[ADR-0052]]. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

N6 ([[ADR-0052]], Karte zu F4); `ys` ist das zweite Argument von `(append xs ys)` ([[COLL-22]]). Für das Beispiel aus dem Dokument gab es `E-TYP-07` mit dem Vorschlag `(list 3)`:

```fuga finding=E-TYP-07@1
(append (list 1 2) 3)
```

So, wie der Vorschlag es schreibt:

```fuga clean value=[1|2|3]
(append (list 1 2) (list 3))
```

Im Korpus hängen vier Aufrufe ein einzelnes Element an: `01-julia` Zeile 44, `15-strich-leben` Zeile 63, `18-klang` Zeile 63 und `projekt/welt` Zeile 22. Der Korpus bleibt, wie er ist. Seit [[ADR-0063]] meldet das Modell `E-TYP-07`, an diesen vier Stellen aber noch nicht: Alle vier Dateien halten schon an `module` und `use` an (Kasten `library` in [[20-expressions]]), und was die Bibliothek bringt, wie `Stroke` und `Voice`, kennt der Prüfer nicht. Erwartete Befunde nach [[ADR-0037]] kommen darum erst mit dem Pull Request, nach dem er dorthin kommt.

## Modell

Den Befund findet der Prüfer der Typen ([[54-types]]); die Regel gibt ihn.

```python
@rule('COLL-27')
def element_for_collection(facts):
    """An element where a collection is expected."""
    return typed_findings(facts, 'E-TYP-07')
```
