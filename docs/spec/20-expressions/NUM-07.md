---
type: rule
id: NUM-07
title: "Ein Float verlangt einen Float"
status: proposed
decisions:
  - "[[ADR-0017]]"
implementation: "die Operatoren in 20-expressions rechnen mit zwei Zahlen derselben Art und halten sonst an"
---
# NUM-07 Ein `Float` verlangt einen `Float`

> Ist bei einer Grundrechenart oder einem Vergleich mit zwei Zahlen eine der beiden ein `Float`, aber kein Zahlliteral ohne Punkt, wird auch für die andere ein `Float` erwartet.

Grundrechenarten sind Addieren, Subtrahieren, Multiplizieren und Dividieren; ein Vergleich prüft zwei Zahlen auf Gleichheit oder Ordnung, im Modell mit `=` und `<`. Mit zwei Zahlen desselben Typs rechnet das Modell:

```fuga clean value=0.75
(+ 0.5 0.25)
```

```fuga clean value=-0.25
(- 0.25 0.5)
```

Sind beide Literale ohne Punkt, löst keines diesen Satz aus; nichts erwartet einen `Float`, und beide sind nach [[NUM-08]] `Int`.

```fuga clean value=3
(+ 1 2)
```

Hier erwartet `0.5` für `n` einen `Float`. Nach [[TYPE-02]] legt dieser Gebrauch den Typ von `n` mit fest: `n` ist ein `Float`, und das Produkt ist 1.0. Das Modell sieht einer Zahl nicht an, ob sie aus einem Literal kommt, und hält an, wo ein `Int` und ein `Float` sich begegnen.

```fuga clean open=signatures
(let [n 2]
  (* n 0.5))
```
