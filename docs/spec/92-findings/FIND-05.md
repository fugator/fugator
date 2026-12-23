---
type: rule
id: FIND-05
title: "An jeder Stelle, die falsch ist"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "kein eigener Code: Die Regeln dieser Codes geben je Stelle einen Befund"
---
# FIND-05 An jeder Stelle, die falsch ist

> `E-FORM-…`, `E-NAME-…`, `E-REIN-…` und `E-MUSTER-01` stehen an jeder Stelle, die falsch ist, auch mehrmals in einer Zeile.

Satz S2e zu P2 ([[ADR-0109]]). Zwei Verweise nach vorn in einer Zeile sind zwei Befunde ([[LET-03]]):

```fuga finding=E-NAME-01@1,E-NAME-01@1
(let [a (+ b b)
      b 1]
  a)
```

Zwei falsch geschriebene Formen ebenso:

```fuga finding=E-FORM-02@1,E-FORM-02@1
(+ (if true) (if false))
```

Zwei Muster mit einem Literal im Payload ([[MATCH-01]]):

```fuga finding=E-MUSTER-01@2,E-MUSTER-01@2
(defenum Zahl (Eins Int) (Keine))
(match (Eins 1) ((Eins 1) 1) ((Eins 2) 2) (_ 3))
```

Für `E-REIN-…` sagt [[PURE-09]] es, wo eine Stelle in einer anderen liegt; hier gilt es auch nebeneinander:

```fuga finding=E-REIN-01@1,E-REIN-01@1
(let [f (fn [x] (prev x 0)) g (fn [x] (prev x 0))]
  (+ (f 1) (g 1)))
```

Die Codes der Typen zählen anders: je Code und Zeile einer ([[TYPE-21]]).
