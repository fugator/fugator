---
type: rule
id: FAIL-13
title: "`every-when`, dessen erster Lauf scheitert"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`eval_every_when` in [[EVERY-02]]"
---
# FAIL-13 `every-when`, dessen erster Lauf scheitert

> Solange ein `every-when` keinen Wert zu halten hat, läuft sein Körper in jedem Tick, in dem die Bedingung einen Wert hat.

Satz W6 ([[ADR-0125]]), eine Ausnahme von [[EVERY-02]] für diesen einen Fall. Der erste Lauf ist dafür da, dass es etwas zu halten gibt; scheitert er, dauert die erste Aktivierung an. `(every-when false …)` rechnet einmal, hier in Tick 3:

```fuga finding=W-HINWEIS-30@2 value=_,_,3,3,3
(let [t (+ (prev t 0) 1)]
  (every-when false (if (< t 3) (raise "x") t)))
```

```fuga finding=W-HINWEIS-30@2 value=_,_,3,3,5
(let [t (+ (prev t 0) 1)]
  (every-when (= t 5) (if (< t 3) (raise "x") t)))
```

Fehlt nur die Bedingung, läuft der Körper im nächsten Tick, in dem es sie gibt:

```fuga finding=W-HINWEIS-30@2 value=_,2,2,2,2
(let [t (+ (prev t 0) 1)]
  (every-when (if (= t 1) (raise "x") false) t))
```

Der Preis: Was der Körper sendet, geht in diesen Ticks noch einmal hinaus, obwohl `c` falsch ist.

```fuga finding=W-HINWEIS-30@4 value=_,_,3,3,3 effects=1->p,2->p,3->p,-,-
(let [t (+ (prev t 0) 1)]
  (every-when false
    (send t -> p)
    (if (< t 3) (raise "x") t)))
```
