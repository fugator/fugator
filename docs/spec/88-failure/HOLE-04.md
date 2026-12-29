---
type: rule
id: HOLE-04
title: "Ein `prev` über einem Loch"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`eval_prev` in [[PREV-02]]; [[PREV-05]] und [[PREV-06]] nehmen ein `prev` über einem Loch aus"
---
# HOLE-04 Ein `prev` über einem Loch

> Ein `prev` über einem Loch hat in jedem Tick den Wert seines Startwerts; es legt keine Zelle an, und `check` hat an ihm keinen Befund.

Satz S4d zu P4 ([[ADR-0125]]); der erste Teil folgt aus [[FAIL-12]]. Ein Eingang, der im Graph noch offen ist, soll an anderer Stelle nichts auslösen (F3 in `ne-abschluss.md` 6.1a: „keine Folgefehler“):

```fuga clean value=7,7,7 unfinished=1
(prev _ 7)
```

Ohne Namen darunter gäbe es den Hinweis `W-ZUSTAND-03` ([[PREV-05]]). Das Loch kann aber auch ein Name werden, und dann ist es keiner. Setzt man einen Ausdruck ohne Namen ein, kommt der Hinweis:

```fuga finding=W-ZUSTAND-03@1 value=7,2,2
(prev (+ 1 1) 7)
```

Wo ein Wert fehlt, bleibt darum an ihm auch nichts stehen ([[FAIL-37]]):

```fuga clean value=_ unfinished=1
(if (raise "c") (prev _ 0) 1)
```

Weil keine Zelle entsteht, ist es auch in einem Startwert und in einem `fn` erlaubt, wo ein anderes `prev` ein Fehler ist ([[PREV-06]], [[FN-02]]):

```fuga clean value=0,1,1 unfinished=1
(let [a 1] (prev a (prev _ 0)))
```

```fuga clean value=0,0,0 unfinished=1
(let [f (fn [x] (prev _ 0))] (f 1))
```

```fuga finding=E-REIN-01@1
(let [f (fn [x] (prev x 0))] (f 1))
```

Ebenso dort, wo der Host außerhalb eines Ticks rechnet, wie die Grenzen eines Control ([[PORT-38]]):

```fuga clean value=0.5 unfinished=1
(defop grenze [] -> Float (prev _ 0.25))
(Control hell :default 0.5 :range [(grenze) 1.0])
(control hell)
```

```fuga finding=E-QUELLE-01@2 unfinished=1
(defop grenze [] -> Float (prev _ 0.25))
(Control hell :default 0.0 :range [(grenze) 1.0])
(control hell)
```

Ein Körper, in dem nur ein solches `prev` steht, hat auch keinen Zustand: Ändert ihn ein Swap, läuft er noch einmal ([[EVERY-16]], [[EVERY-18]]), und ein `defop` mit diesem Körper nimmt auch ein Raster ([[RASTER-31]]):

```fuga clean value=3,3,3,4,4 unfinished=1,3
(let [t (+ (prev t 0) 1)] (every-when (= t 1) (prev _ 3)))
;; === swap 3
(let [t (+ (prev t 0) 1)] (every-when (= t 1) (+ 1 (prev _ 3))))
```

```fuga clean value=_ unfinished=1
(defop f [(x Float)] -> Float (+ x (prev _ 3.0)))
(f (generate (pixels 2 1) (fn [p] 1.0)))
```
