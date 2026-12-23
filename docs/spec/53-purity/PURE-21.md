---
type: rule
id: PURE-21
title: "Wo umgebungsfrei verlangt ist: E-FREI-01"
status: decided
decisions:
  - "[[ADR-0042]]"
  - "[[ADR-0080]]"
implementation: "für Methoden `not_free_of_environment` in [[59-interfaces]] ([[PURE-22]]), für `:else` an `Stored` `else_free` in [[65-stored]]; `Migrate`, `:else` an Feldern und `Test` kennt das Modell nicht (Kasten `pure-places` in [[53-purity]]), und eine Wirkung in einer Methode meldet es noch nicht, es hält an ihr an (Kasten `effect-purity` in [[62-effects]])"
---
# PURE-21 Wo umgebungsfrei verlangt ist: E-FREI-01

> Wo umgebungsfrei verlangt ist, in Methoden, `Migrate`, `:else` an Feldern und an `Stored` und in Delegates von `Test … :expect`, sind Gelesenes, Zustand und Wirkung `E-FREI-01` (F28, F29, F33, F34).

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Wo umgebungsfrei verlangt ist, in Methoden, `Migrate`, `:else` an Feldern und an `Stored` und in Delegates von `Test … :expect`: E-FREI-01, für Gelesenes, Zustand und Wirkung (F28, F29, F33, F34).“, aus [[ADR-0042]]. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der vierte Punkt der Liste zu P1 ([[ADR-0042]]). Umgebungsfrei ist, was rein ist und nichts liest (kern 3 Nr. 1, Nachtrag vom 03.12.2026); die Orte stehen in `kern.md` 9.1. Ein Code gilt hier für alles, was die Stelle verbietet, auch für Zustand und Wirkung. Für Methoden sagen [[PURE-22]] und [[PURE-23]] mehr.

F29 aus der Probe ohne seine Kopfzeilen: `Migrate` liest `now`, und der Satz verlangt E-FREI-01 in Zeile 3. Das Modell kennt `Migrate` nicht:

```fuga open=library size=2x1
(defrecord Stroke (id Int) (born Float))

(Migrate Stroke :from 1 (fn [alt] (Stroke :id alt.id :born now)))

(let [s (prev s (list Stroke))]
  (output main (fill (rel 1.0) 0.0)))
```

Mit Zustand statt Gelesenem ist es derselbe Code für die Stelle, hier in Zeile 3. Weil der Delegate ein `fn` ist, bekommt er dazu E-REIN-01 am Aufruf von `smooth` ([[FN-13]]), wie jede Stelle in einer anderen ihren Befund bekommt ([[PURE-09]]); ebenso ein Delegate von `Test … :expect`, der Zustand hat. Das Modell kennt `Migrate` nicht:

```fuga open=library size=2x1
(defrecord Stroke (id Int) (born Float))

(Migrate Stroke :from 1 (fn [alt] (Stroke :id alt.id :born (smooth 1.0 0.1))))

(let [s (prev s (list Stroke))]
  (output main (fill (rel 1.0) 0.0)))
```

F34 aus der Probe ohne seine Kopfzeilen: Der Delegate in `:expect` liest ein Control, und der Satz verlangt E-FREI-01 in Zeile 7:

```fuga open=library
(defop doppelt [(x Float)] -> Float
  (* x 2.0))

(Test doppelt-verdoppelt
  :ticks 1
  :run    (doppelt 2.0)
  :expect (fn [trace] (> (last trace) (control schwelle))))
```
