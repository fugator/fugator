---
type: rule
id: PREV-03
title: "Läuft mit seinem Kontext"
status: proposed
source: "kern 4.1 Nr. 6 (E1, E5)"
implementation: "kein eigener Code. Es folgt aus PREV-02 und IF-02: Ein Zweig, der nicht läuft, schreibt nichts, und die Zellen behalten, was sie halten"
---
# PREV-03 Läuft mit seinem Kontext

> Zustand existiert, solange sein Kontext existiert (ein Zweig immer, ein Element-Körper, solange der Schlüssel vorkommt). Er läuft nur, wenn der Kontext aktiv ist, sonst friert er ein.

Zwei Zweige, die sich abwechseln. Jeder zählt nur seine eigenen Ticks; dazwischen steht sein Zähler.

```fuga clean value=1,101,2,102,3
(let [an (not (prev an false))]
  (if an
      (let [a (+ (prev a 0) 1)] a)
      (let [b (+ (prev b 100) 1)] b)))
```

Ein Leser im Zweig liest eine Zelle von außen. Die Zelle läuft in jedem Tick, auch wenn der Leser pausiert.

```fuga clean value=0,1,0,3,0
(let [t (+ (prev t 0) 1)
      an (not (prev an true))]
  (if an (prev t 0) 0))
```
