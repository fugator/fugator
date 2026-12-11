---
type: rule
id: EACH-04
title: "Die Angaben eines for-each"
status: decided
source: "kern 5.2 Nr. 2 (E2, W4)"
decisions:
  - "[[ADR-0052]]"
implementation: "folgt aus dem Gerüst in [[48-for-each]] (`each_parts`) und aus [[FORM-01]]"
---
# EACH-04 Die Angaben eines `for-each`

> Angaben: `:index i`, `:key ausdruck`, `:wrap true`.

Der erste Satz von kern 5.2 Nr. 2, wörtlich ([[ADR-0052]], Z15). `:index` bindet den Index ([[EACH-09]]), `:key` gibt den Schlüssel ([[EACH-20]]), `:wrap true` liest die weiteren Sammlungen im Kreis ([[EACH-07]]):

```fuga clean value=[0|6|14]
(for-each [x [5 6 7] :index i] (* i x))
```

```fuga clean value=[12|14]
(for-each [x [5 6] y [7 8] :wrap true] (+ x y))
```

Eine andere Angabe oder eine Angabe zweimal ist anders geschrieben als die Schreibweise in [[48-for-each]], und der Prüfer meldet `E-FORM-03` ([[FORM-01]]):

```fuga finding=E-FORM-03@1
(for-each [x [5 6] :size 2] x)
```

```fuga finding=E-FORM-03@1
(for-each [x [5 6] :index i :index j] x)
```

Ebenso ohne Körper, mit einem Namen ohne Sammlung, ganz ohne Sammlung, mit etwas anderem als einem Namen hinter `:index` und mit runden Klammern um die Paare:

```fuga finding=E-FORM-03@1
(for-each [x [5 6]])
```

```fuga finding=E-FORM-03@1
(for-each [x] x)
```

```fuga finding=E-FORM-03@1
(for-each [:index i] i)
```

```fuga finding=E-FORM-03@1
(for-each [x [5 6] :index 1] x)
```

```fuga finding=E-FORM-03@1
(for-each (x [1 2]) x)
```

Hinter `:wrap` nennt der Satz nur `true`. Was ein anderer Wert dort ist, sagen die Signaturen, und das Modell hält an (Kasten `signatures` in [[20-expressions]]):

```fuga clean open=signatures
(for-each [x [1 2] y [3 4] :wrap false] (+ x y))
```
