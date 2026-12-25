---
type: rule
id: EACH-41
title: "Ein prev auf einen Namen von außerhalb über Events"
status: proposed
decisions:
  - "[[ADR-0150]]"
implementation: "`state_in` in [[48-for-each]] zählt ihn nicht"
---
# EACH-41 Ein prev auf einen Namen von außerhalb über Events

> Im Körper eines `for-each` über Events darf ein `prev` einen Namen von außerhalb des Körpers lesen; es legt dort keinen Zustand an.

Satz N12 ([[ADR-0150]]), Karte zu [[NR-201]]. Verboten ist Zustand, der je Event entstünde, denn ein Event lebt einen Tick ([[EACH-31]]). Der Zähler `n` steht draußen und lebt weiter. So sagt er jeder Note, wie viele es vor ihr gab:

```fuga clean value=[],[0],[1],[2]
(defisland takt :tick 60 :out [(e (Events Int))] (send 7 -> e))
(let [n (+ (prev n 0) (count (port takt e)))]
  (for-each [x (port takt e)] (prev n 0)))
```

Es ist dasselbe, wie den alten Stand vorher an einen Namen zu binden:

```fuga clean value=[],[7],[8],[9]
(defisland takt :tick 60 :out [(e (Events Int))] (send 7 -> e))
(let [vorher (prev n 0)
      n      (+ vorher (count (port takt e)))]
  (for-each [x (port takt e)] (+ x vorher)))
```

```fuga clean value=[],[7],[8],[9]
(defisland takt :tick 60 :out [(e (Events Int))] (send 7 -> e))
(let [n (+ (prev n 0) (count (port takt e)))]
  (for-each [x (port takt e)] (+ x (prev n 0))))
```

Mehrere Events in einem Tick lesen denselben Stand, den vom Ende des vorigen Ticks:

```fuga clean value=[],[0|0],[2|2]
(defisland takt :tick 60 :out [(e (Events Int))] (send 7 -> e) (send 8 -> e))
(let [n (+ (prev n 0) (count (port takt e)))]
  (for-each [x (port takt e)] (prev n 0)))
```

Mit `:key` ebenso, der hier nichts zu halten hat ([[EACH-29]]), und in einem weiteren `for-each` im Körper:

```fuga finding=W-HINWEIS-01@3 value=[],[0],[1]
(defisland takt :tick 60 :out [(e (Events Int))] (send 7 -> e))
(let [n (+ (prev n 0) (count (port takt e)))]
  (for-each [x (port takt e) :key x] (prev n 0)))
```

```fuga clean value=[],[0],[2]
(defisland takt :tick 60 :out [(e (Events Int))] (send 7 -> e))
(let [n (+ (prev n 0) (count (port takt e)))]
  (for-each [x (port takt e)] (sum (for-each [y [1 2]] (prev n 0)))))
```

Bindet der Körper den Namen selbst, ist es sein Zustand, auch neben einem von außen:

```fuga finding=E-ZUSTAND-01@4
(defisland takt :tick 60 :out [(e (Events Int))] (send 7 -> e))
(let [n (+ (prev n 0) (count (port takt e)))]
  (for-each [x (port takt e) :key x]
    (let [m (+ (prev m 0) (prev n 0))] m)))
```
