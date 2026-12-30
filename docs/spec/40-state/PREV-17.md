---
type: rule
id: PREV-17
title: "Zwei Startwerte verschiedener Typen"
status: interpretation
source: "Auslegung von „Verschiedene Startwerte pro Leser sind erlaubt“ ([[PREV-04]]) mit [[PREV-07]] und [[PREV-12]]"
implementation: "`type_prev` im Prüfer der Typen ([[54-types]]), der Befund in [[PREV-12]]"
---
# PREV-17 Zwei Startwerte verschiedener Typen

> Lesen mehrere `prev` dieselbe Zelle, erwartet jedes in ihr den Typ seines eigenen Startwerts.

Eine Auslegung. [[PREV-04]] erlaubt jedem Leser seinen eigenen Startwert, und nach [[PREV-07]] und [[PREV-11]] bestimmt der Startwert den Typ der Zelle. Haben zwei Leser Startwerte verschiedener Typen, sagt kein Satz, welcher gilt. Hier gilt jeder für sein `prev`. In die Zelle kommt ein einziger Wert, und der passt nicht zu beiden ([[PREV-12]]); das Programm ist also immer falsch, und die Frage ist nur, wo der Befund steht.

Hier ist `x` ein `Int`, denn das erste `prev` beginnt mit `1`. Das zweite erwartet einen `Float`, und der Befund steht dort. Dass die beiden Startwerte verschieden sind, sagt daneben der Hinweis ([[PREV-14]]):

```fuga finding=E-TYP-05@2,W-HINWEIS-02@2
(let [x (prev x 1)]
  (prev x 0.5))
```

Umgekehrt steht er wieder am zweiten:

```fuga finding=E-TYP-05@2,W-HINWEIS-02@2
(let [x (prev x 0.5)]
  (prev x 1))
```

Der Startwert des anderen `prev` hilft nicht. `x` ist ein `Float`, und das zweite `prev` passt; das erste erwartet trotzdem einen `Int`:

```fuga finding=E-TYP-05@2,W-HINWEIS-02@3
(let [x 0.5
      a (prev x 1)
      b (prev x 0.5)]
  b)
```

Legt sonst nichts den Typ des Namens fest, brauchen ihn die beiden `prev` mit zwei Typen, und das ist `E-TYP-10` ([[TYPE-03]]). Zusammenzählen lassen sich ein `Int` und ein `Float` auch nicht ([[NUM-05]]):

```fuga finding=E-TYP-09@3,E-TYP-10@3,W-HINWEIS-02@3
(let [x 1]
  (+ (prev x 1)
     (prev x 0.5)))
```

Zwei verschiedene Startwerte desselben Typs sind erlaubt und geben nur den Hinweis. Im ersten Tick ist es 1 + 2, danach 5 + 5:

```fuga finding=W-HINWEIS-02@3 value=3,10,10
(let [x 5]
  (+ (prev x 1)
     (prev x 2)))
```
