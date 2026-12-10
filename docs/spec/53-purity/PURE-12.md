---
type: rule
id: PURE-12
title: ":init einer Sammlung bekommt beide Codes"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "noch keine: Das Modell kennt Sammlungen und `pool` nicht (Kasten `library` in [[20-expressions]]); für den Ort steht der Kasten `pure-places` in [[53-purity]]"
---
# PURE-12 `:init` einer Sammlung bekommt beide Codes

> `:init` einer Sammlung teilt die Zeile mit dem Startwert und ist als `fn` geschrieben (kern 4.2 Nr. 2); er bekommt beide Codes, wie ein `fn` im Startwert.

Der zweite Satz im sechsten Punkt der Liste zu P1 ([[ADR-0042]]). „Die Zeile“ ist die Zeile von `kern.md` 9.1, in der der Startwert steht. `kern.md` 4.2 Nr. 2: „Der Startwert pro Platz einer Sammlung (`:init (fn [i] …)`) gehört zum Konstruktor der Sammlung“. Die beiden Codes sind E-REIN-05 und E-REIN-01 ([[PURE-09]]).

Mit `zaehler` aus [[FN-13]] verlangt der Satz E-REIN-05 und E-REIN-01 am Aufruf `(zaehler)` in Zeile 3. Das Modell kennt `pool` nicht:

```fuga open=library
(defrecord Punkt (x Int))
(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
(let [ps (prev ps (pool Punkt :capacity 4 :init (fn [i] (Punkt :x (zaehler)))))]
  ps)
```

Auch ohne `prev` ist `:init` der Startwert jedes Platzes (kern 4.2 Nr. 2), und der Satz verlangt dieselben beiden Codes in Zeile 3:

```fuga open=library
(defrecord Punkt (x Int))
(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
(let [ps (pool Punkt :capacity 4 :init (fn [i] (Punkt :x (zaehler))))]
  ps)
```
