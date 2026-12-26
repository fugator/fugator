---
type: rule
id: NUM-17
title: "Gleich mit zwei Float"
status: decided
decisions:
  - "[[ADR-0022]]"
implementation: "`ALWAYS` und die Tabelle der Rechenzeichen in [[20-expressions]] vergleichen zwei Float mit dem Vergleich von Python, der IEEE 754 folgt"
---
# NUM-17 Gleich mit zwei `Float`

> `=` mit zwei `Float` ist wahr, wenn beide nach IEEE 754 gleich sind, und sonst falsch.

Nach IEEE 754 sind −0.0 und 0.0 gleich, obwohl ihre Bits verschieden sind, und ein NaN ist keinem Wert gleich, auch nicht sich selbst.

```fuga clean value=true
(= -0.0 0.0)
```

```fuga clean value=false
(= 0.5 0.25)
```

```fuga clean value=false
(let [x (/ 0.0 0.0)] (= x x))
```

Auch wo es in einem anderen Wert steht, ist es sich nicht gleich; Listen, Vektoren, Farben, Maps und Records vergleichen Teil für Teil ([[DATA-37]], [[LIB-35]], [[DATA-19]], [[IFACE-14]]):

```fuga clean value=[false|false|false|false|false]
(let [n (/ 0.0 0.0)
      xs [1.0 n]
      v (vec2 1.0 n)
      c (rgb 1.0 n 0.0)
      s (Some n)
      m {"a" n}]
  [(= xs xs) (= v v) (= c c) (= s s) (= m m)])
```

```fuga clean value=false
(defrecord P (a Float))
(derive Eq P)
(let [p (P :a (/ 0.0 0.0))] (= p p))
```

```fuga clean value=2x1[0.0;0.0] size=2x1
(let [g (generate (rel 1.0) (fn [p] (rgb 1.0 0.0 (/ 0.0 0.0))))] (generate (rel 1.0) (fn [p] (let [c (texel g p.px)] (if (= c c) 1.0 0.0)))))
```

```fuga clean value=true
(let [x (/ 1.0 0.0)] (= x (+ x 1.0)))
```

In binary32 ist die Summe von 0.1 und 0.2 genau der Wert des Literals 0.3 ([[NUM-02]]), der Unterschied von 0.3 und 0.1 aber nicht der von 0.2, weil jede Rechnung für sich rundet ([[NUM-11]]):

```fuga clean value=true
(= (+ 0.1 0.2) 0.3)
```

```fuga clean value=false
(= (- 0.3 0.1) 0.2)
```

Ob sich ein Wert geändert hat, sagt nicht `=`, sondern seine Bits (`kern.md` 7 Nr. 14).
