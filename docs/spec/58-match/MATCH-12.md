---
type: rule
id: MATCH-12
title: "Was am Kopf eines Musters kein Fall ist"
status: proposed
diagnostic: E-MUSTER-02
decisions:
  - "[[ADR-0150]]"
implementation: "`pattern_type` in [[58-match]]"
---
# MATCH-12 Was am Kopf eines Musters kein Fall ist

> Heißt der Kopf eines Musters wie ein Record, ein Enum oder ein Interface des Programms oder steht ein Punkt darin, ist er kein Fall, und das ist `E-MUSTER-02`.

Satz K21 ([[ADR-0150]]), zu Issue #456 (Punkt 10). Ein Record wird nicht zerlegt; seine Felder liest das Programm mit einem Feldpfad ([[REC-04]]):

```fuga finding=E-MUSTER-02@3
(defrecord P (a Int))
(match (P :a 1)
  ((P x) x)
  (_ 0))
```

```fuga clean value=1
(defrecord P (a Int))
(let [p (P :a 1)] p.a)
```

Auch tiefer in einem Muster; `x` gilt dann wie ein Loch:

```fuga finding=E-MUSTER-02@4
(defrecord P (a Int))
(defenum E (A (p P)) (B))
(match (A (P :a 1))
  ((A (P x)) x)
  (_ 0))
```

Der Name des Enums selbst ist kein Fall, der eines Interfaces auch nicht:

```fuga finding=E-MUSTER-02@3
(defenum E (A (n Int)) (B))
(match (A 1)
  ((E x) x)
  (_ 0))
```

```fuga finding=E-MUSTER-02@4
(defenum E (A (n Int)) (B))
(definterface F [t] (z [(x t)] -> Int))
(match (A 1)
  ((F x) x)
  (_ 0))
```

Ein Name mit einem Punkt ist ein Feldpfad ([[READ-09]]), auch wenn vor dem Punkt ein Fall steht:

```fuga finding=E-MUSTER-02@3
(defenum E (A (n Int)) (B))
(match (A 1)
  ((A.n x) x)
  (_ 0))
```

Bei einem anderen Namen, den das Programm nicht definiert, hält das Modell weiter an, denn ein Fall der Bibliothek könnte so heißen:

```fuga clean open=library
(defenum E (A (n Int)) (B))
(match (A 1)
  ((Q x) x)
  (_ 0))
```

Hat ein Name zwei Definitionen ([[TYPE-33]]) und ist er in keiner ein Fall, bleibt er auch nach der Reparatur keiner. Ist er in einer der beiden ein Fall, ist er hier kein Fehler; der andere Fall in Zeile 5 ist einer, denn `7` ist kein `M`:

```fuga finding=E-NAME-02@2,E-MUSTER-02@4
(defrecord P (a Int))
(defrecord P (a Float))
(match (P :a 1)
  ((P x) x)
  (_ 0))
```

```fuga finding=E-NAME-02@2,E-MUSTER-02@5
(defrecord R (x Int))
(defenum M (R) (W))
(match 7
  ((R) 0)
  ((W) 1))
```
