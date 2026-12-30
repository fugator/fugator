---
type: rule
id: REC-11
title: "with braucht einen Record"
status: decided
decisions:
  - "[[ADR-0063]]"
implementation: "`type_with` in [[56-records]]; den Befund gibt [[TYPE-04]]"
---
# REC-11 with braucht einen Record

> Ist das erste Argument von `with` kein Record, ist es `E-TYP-09`.

N21 zu P4 ([[ADR-0063]]). Eine Zahl hat keine Felder:

```fuga finding=E-TYP-09@1
(with 1 :x 2.0)
```

Ohne erstes Argument fehlt der Record, und das ist `E-AUFRUF-01` ([[DEFOP-34]]):

```fuga finding=E-AUFRUF-01@1
(with)
```

`(Some 1)` ist eine `Option` ([[LIB-44]]), kein Record:

```fuga finding=E-TYP-09@1
(with (Some 1) :x 2.0)
```

Ebenso `(Ok 1)`, ein `Result` ([[FAIL-29]]):

```fuga finding=E-TYP-09@1
(with (Ok 1) :x 2.0)
```

Kommt das erste Argument aus einem Teil der Bibliothek, den das Modell nicht kennt, hält es an (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(with (no-such-op 1) :x 2.0)
```

Ohne Record hat auch das Ganze keinen Typ ([[TYPE-30]]), und als Anweisung vor dem letzten Ausdruck kommt kein zweiter Befund dazu:

```fuga finding=E-TYP-09@1
(do (with 1 :x 2.0)
    1)
```

Das Texel eines Rasters, das eine Schleife weiterreicht, ist ein Record, auch wenn der Prüfer das erst nach der Schleife weiß:

```fuga clean value=gpu[8.0]
(defrecord A (x Float))
(let [s (generate (pixels 2 2) (fn [p] (A :x 1.0)))
      t (iterate s 2 (fn [t k] (generate (pixels 2 2) (fn [p] (with (texel t p.px) :x 2.0)))))]
  (sum t.x))
```

Sind die Texel Zahlen, bleibt es der Fehler:

```fuga finding=E-TYP-09@2
(let [s (generate (pixels 2 2) (fn [p] 1.0))
      t (iterate s 2 (fn [t k] (generate (pixels 2 2) (fn [p] (with (texel t p.px) :x 2.0)))))]
  (sum t))
```
