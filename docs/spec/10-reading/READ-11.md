---
type: rule
id: READ-11
title: "Ein Feld ist keine Bindung"
status: decided
decisions:
  - "[[ADR-0040]]"
implementation: "folgt aus dem Gerüst: Ein Record baut seine Felder aus Keywords (`build_record` in [[56-records]]), ein Feldpfad liest sie hinter dem Punkt (`fields_of` in [[54-types]]), und [[LET-10]] liest nur, was das Programm bindet; Maps kennt das Modell noch nicht (Kasten `values` in [[20-expressions]])"
---
# READ-11 Ein Feld ist keine Bindung

> Ein Feld eines Records ist keine Bindung im Programm: Beim Bauen heißt es mit einem Keyword, beim Lesen steht es hinter dem Punkt eines Feldpfads.

"Ein Blatt, das mit `:` beginnt, ist ein Keyword." ([[READ-03]]) Ein Feld darf deshalb heißen wie eine Kernform, und [[LET-10]] meldet nichts; so bleiben Felder wie `:when` und `:every` gültig, etwa in `korpus/03-foyer.fuga` und `korpus/11-zwei-rechner.fuga`. Ein Record mit solchen Feldern rechnet das Modell. In einer Map ist `:if` ebenso ein Keyword und kein Kopf einer Form; ein Keyword ist aber kein Schlüssel ([[DATA-08]]):

```fuga clean value=1
(defrecord Regel (if Int) (when Bool))
(let [r (Regel :if 1 :when true)]
  r.if)
```

```fuga finding=E-TYP-02@1
(let [p {:if 1}]
  p)
```

```fuga finding=E-TYP-11@2
(let [p 1]
  p.if)
```
