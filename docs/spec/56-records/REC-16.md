---
type: rule
id: REC-16
title: "Der Name eines Records ohne Klammern"
status: decided
diagnostic: E-AUFRUF-02
decisions:
  - "[[ADR-0100]]"
implementation: "`bare_name` in [[56-records]]; den Befund gibt [[ENUM-05]]"
---
# REC-16 Der Name eines Records ohne Klammern

> Steht der Name eines Records ohne Klammern an der Stelle eines Werts, ist das `E-AUFRUF-02`.

Der Satz S2 aus [[ADR-0100]]; er beantwortet [[NR-90]] ohne Karte. Ein Record und ein Fall werden gleich gebaut, in Klammern ([[REC-01]], [[ENUM-02]]); wer die Klammern vergisst, bekommt an beiden denselben Code, auch an einem Record ohne Felder:

```fuga finding=E-AUFRUF-02@2
(defrecord Dot (id Int) (x Float))
(let [d Dot] 1)
```

```fuga finding=E-AUFRUF-02@2
(defrecord Leer)
(let [l Leer] 1)
```

Ein Record ohne Felder ist mit `(Leer)` zu haben:

```fuga clean value=1
(defrecord Leer)
(let [l (Leer)] 1)
```

An der Stelle eines Typs steht der Name ohne Klammern ([[COLL-60]]); dort ändert der Satz nichts:

```fuga clean value=0
(defrecord Dot (id Int) (x Float))
(count (list Dot))
```
