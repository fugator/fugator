---
type: rule
id: PREV-17
title: "Zwei Startwerte verschiedener Typen"
status: interpretation
source: "Auslegung von „Verschiedene Startwerte pro Leser sind erlaubt“ ([[PREV-04]]) mit [[PREV-07]], [[PREV-11]] und [[PREV-12]]"
implementation: "`type_prev` im Prüfer der Typen ([[54-types]]), der Befund in [[PREV-12]]"
---
# PREV-17 Zwei Startwerte verschiedener Typen

> Lesen mehrere `prev` dieselbe Zelle, erwartet jedes an dem Namen oder Feldpfad, den es liest, den Typ seines eigenen Startwerts.

Eine Auslegung. [[PREV-04]] erlaubt jedem Leser seinen eigenen Startwert, und sagt nicht, was gilt, wenn die Startwerte verschiedene Typen haben. [[PREV-11]] spricht vom Startwert „eines `prev`“, und nach [[PREV-07]] wirkt nichts, was mit der Zelle geschieht, in einen Startwert hinein. Entschiede das erste `prev` im Text für alle, wirkte sein Typ in die Startwerte der anderen. Also gilt jeder Startwert für sein eigenes `prev`.

Lesen zwei `prev` denselben Namen oder denselben Feldpfad, und haben ihre Startwerte verschiedene Typen, ist das Programm immer falsch, denn ein einziger Wert passt nicht zu beiden ([[PREV-12]]). Der Satz sagt dann, wo der Befund steht. Hier ist `x` ein `Int`, denn das erste `prev` beginnt mit `1`. Das zweite erwartet einen `Float`, und der Befund steht an dem `x`, das es liest, in Zeile 3. Dass die Startwerte verschieden geschrieben sind, sagt daneben der Hinweis am `prev` ([[PREV-14]]):

```fuga finding=E-TYP-05@3,W-HINWEIS-02@2
(let [x (prev x 1)]
  (prev
    x
    0.5))
```

Mit den Startwerten umgekehrt steht er wieder am zweiten:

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

Zwei Felder eines Records liegen in derselben Zelle, der von `s` ([[LET-07]]). Jedes `prev` erwartet den Typ an seinem Feld, und das Programm ist richtig. Der Hinweis kommt auch hier:

```fuga finding=W-HINWEIS-02@4 value=[1.0|0.5],[7.0|2.0],[7.0|2.0]
(defrecord D (id Int) (x Float))
(let [s (D :id 7 :x 2.0)
      a (prev s.id 1)
      b (prev s.x 0.5)]
  [(float a) b])
```

Beginnt `(prev s.id …)` mit `1.0`, steht der Befund an diesem Feld, was auch immer das andere `prev` erwartet:

```fuga finding=E-TYP-05@3,W-HINWEIS-02@4
(defrecord D (id Int) (x Float))
(let [s (D :id 7 :x 2.0)
      a (prev s.id 1.0)
      b (prev s.x 0.5)]
  [a b])
```
