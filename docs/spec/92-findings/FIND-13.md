---
type: rule
id: FIND-13
title: "Eine Stelle, die nichts erwartet"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`each_alone`, `miscalled` und `settle` in [[54-types]]"
---
# FIND-13 Eine Stelle, die nichts erwartet

> Steht ein Ausdruck unmittelbar in einer falsch geschriebenen Form oder ist er ein Argument eines Aufrufs, der `E-AUFRUF-01`, `E-AUFRUF-02` oder `E-SAMMLUNG-07` bekommt, ist es kein Fehler, dass nichts seinen Typ festlegt.

Satz S5f in der zweiten Fassung aus dem Nachtrag des Pakets ([[ADR-0109]]). Das leere `(list)` bekommt seinen Typ von der Stelle, an der es steht, und welche das ist, zeigt erst die Reparatur. `E-TYP-01` ([[TYPE-13]]) kommt darum nicht dazu:

```fuga finding=E-FORM-02@1
(if (list) 2)
```

```fuga finding=E-AUFRUF-01@1
(count [1 2] (list))
```

Ein Fehler, den ein Ausdruck schon hat, bleibt einer:

```fuga finding=E-AUFRUF-01@1,E-TYP-09@1
(count [1 2] (+ 1 true))
```

Ist der Aufruf richtig, ist das leere `(list)` ein Fehler:

```fuga finding=E-TYP-01@1
(count (list))
```

„Unmittelbar“ heißt: Die falsche Form oder der falsche Aufruf ist die Stelle, die einen Typ geben müsste. In `(if (count (list)) 1)` ist das für die leere Liste nicht das `if`, sondern das richtige `count`, und mit jeder Reparatur des `if` bleibt ihr Typ offen:

```fuga finding=E-FORM-02@1,E-TYP-01@1
(if (count (list)) 1)
```

Steht dort ein Name, gilt dasselbe:

```fuga finding=E-FORM-02@2
(let [xs (list)]
  (if xs 1))
```

```fuga finding=E-TYP-01@1,E-FORM-02@2
(let [xs (list)]
  (if (count xs) 1))
```

Auch ein Literal, das nur als `Float` erlaubt wäre ([[NUM-12]]), wartet dort auf die Reparatur:

```fuga finding=E-FORM-02@1
(if 2147483648 1)
```

```fuga finding=E-AUFRUF-01@1
(+ 1 (sum [1] 2147483648))
```

Dass ein Aufruf eines Falls falsch ist, sagt `E-AUFRUF-02` ([[ENUM-02]]), dass ein Aggregat einen Delegate bekommt, `E-SAMMLUNG-07` ([[COLL-46]]):

```fuga finding=E-AUFRUF-02@2
(defenum E (A Int))
(let [a (A (list) 1)] 2)
```

```fuga finding=E-SAMMLUNG-07@1
(sum [1] (fn [x] x))
```
