---
type: rule
id: NATIVE-08
title: "Welche Aktivierungen zählen"
status: decided
implementation: "kein eigener Code: Was `delay` hält, liegt in der Zelle am Ort des Aufrufs (`state_operator` in [[83-state-operators]])"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-08 Welche Aktivierungen zählen

> Für `delay` zählen die Aktivierungen des Kontexts, in dem der Aufruf steht, seit der ersten oder dem letzten Reset, die jetzige eingeschlossen.

Satz N8 zu Z3 ([[ADR-0131]]). Ein Zweig, der pausiert, hält sein `delay` mit an, und die Pause zählt nicht mit ([[EVERY-13]]). Hier läuft der Zweig in den Ticks 1 bis 5 und ab Tick 9:

```fuga clean value=1,1,1,1,2,0,0,0,3,4,5,9,10
(let [t (+ (prev t 0) 1)]
  (if (and (< 5 t) (< t 9)) 0 (delay t 0.05)))
```

Gezählt wird der Kontext, in dem `delay` steht, auch wenn `x` weiter außen gebunden ist; das zeigt das Beispiel, denn `t` läuft in der Pause weiter.

Nach einem Reset beginnt es von vorn ([[RESET-02]]):

```fuga clean value=1,1,1,1,2,3,4,8,8,8,8,9,10
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 8) (delay t 0.05)))
```

Fehlt `x` in einem Tick, rechnet der Aufruf dort nicht ([[FAIL-03]]), und der Tick zählt nicht: Im vierten liegt der zweite einen Tick zurück.

```fuga finding=W-HINWEIS-30@2 value=1,1,_,2,4,5
(let [t (+ (prev t 0) 1)]
  (delay (if (= t 3) (raise "x") t) 0.02))
```

In einem `for-each` hat jedes Element sein eigenes. Hier kommt im dritten Tick die 10 dazu und fängt für sich an:

```fuga clean value=[1],[1],[2|13],[3|13],[4|14]
(let [t (+ (prev t 0) 1)]
  (for-each [x (if (< t 3) [0] [0 10]) :key x] (delay (+ x t) 0.02)))
```
