---
type: rule
id: MOD-54
title: "Op ist ein freier Name, Seq und Pool sind es nicht"
status: proposed
diagnostic: E-NAME-02
decisions:
  - "[[ADR-0150]]"
implementation: "`TYPE_HEADS` in [[54-types]], gelesen in [[MOD-31]] und [[REC-14]]"
---
# MOD-54 Op ist ein freier Name, Seq und Pool sind es nicht

> `Op` ist kein eingebauter Typ, und ein Record, ein Enum, ein Fall oder ein Interface darf so heißen; `Seq` und `Pool` sind eingebaute.

Satz K20 ([[ADR-0150]]), zu Issue #456 (Punkt 3). Welche Namen vergeben sind, sagt [[MOD-31]]; einen Typ `Op` gibt es nicht ([[FN-30]]):

```fuga clean value=1
(defrecord Op (a Int))
(defop f [(x Op)] -> Int x.a)
(f (Op :a 1))
```

```fuga clean value=1
(defenum Op (Plus) (Minus))
(match (Plus) ((Plus) 1) (_ 2))
```

Auch in einer Liste ist er der Record, kein Typ:

```fuga clean value=1
(defrecord Op (a Int))
(count (list (Op :a 1)))
```

`Seq` steht im Text für die Listen ([[COLL-06]]), und `Pool` ist die Sammlung mit festen Plätzen ([[COLL-13]]):

```fuga finding=E-NAME-02@1
(defrecord Seq (a Int))
```

```fuga finding=E-NAME-02@1
(defrecord Pool (a Int))
```

```fuga finding=E-NAME-02@1
(defenum Sammlung (Liste) (Pool))
```

Wo kein Record so heißt, ist `Op` an der Stelle eines Typs weiter keiner ([[TYPE-09]]):

```fuga finding=E-TYP-03@1
(defop f [(x Op)] -> Int 1)
(f 1)
```
