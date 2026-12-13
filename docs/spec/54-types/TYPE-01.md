---
type: rule
id: TYPE-01
title: "Gemeinsam in einem Ausdruck"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "noch keine: Das Modell prüft keine Typen (Kasten `signatures` in [[20-expressions]])"
---
# TYPE-01 Gemeinsam in einem Ausdruck

> Typen werden innerhalb eines Ausdrucks gemeinsam bestimmt: in einer Rechnung, in den Argumenten eines Aufrufs, auch eines generischen, und in den Zweigen von `if` und `match`.

Der Satz ist der erste von Antwort A zu F1; Antwort B, die gilt, schließt ihn mit „Wie A“ ein ([[ADR-0036]]). Über Bindungen hinweg sagt es [[TYPE-02]]. Was eine Zahl dabei wird, sagen [[NUM-07]] und [[NUM-08]]: Ein Zahlliteral ohne Punkt ist ein `Float`, wo ein `Float` erwartet wird.

`rgb` erwartet drei `Float`. Für die Summe in `(rgb (+ 1 2) 0 0)` wird damit ein `Float` erwartet und mit ihr für `1` und `2`; Rot ist 3.0. Das Modell kennt `rgb` nicht:

```fuga clean open=library
(rgb (+ 1 2) 0 0)
```

In `(+ (* 2 3) 0.5)` wird für das Produkt ein `Float` erwartet ([[NUM-07]]), also auch für `2` und `3`, und das Ergebnis ist 6.5. Ebenso bekommen die Zweige eines `if` den Typ, den die Rechnung erwartet: `(+ (if true 1 2) 0.5)` ergibt 1.5. Das Modell prüft keine Typen und hält an, wo sich ein `Int` und ein `Float` begegnen:

```fuga clean open=signatures
(+ (* 2 3) 0.5)
```

```fuga clean open=signatures
(+ (if true 1 2) 0.5)
```

Erwartet niemand einen `Float`, bleibt alles `Int`:

```fuga clean value=7
(+ (* 2 3) 1)
```

Auch die Argumente eines generischen Aufrufs werden gemeinsam bestimmt. In `18-klang` hat ein `Control` einen `Float` als Vorgabe; die `0` in `:range` wird damit 0.0, und der Aufruf ist gültig:

```fuga clean open=library
(Control reso :default 0.3 :range [0 0.95])
```
