---
type: rule
id: EACH-33
title: "merge führt Events jeder Herkunft zusammen"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "`eval_merge` in [[73-library]], über die Position jedes Werts in der Tick-Ordnung, die `read_port` ([[PORT-04]]) und `result_of` ([[EACH-03]]) mitgeben; von einem Gerät hält das Modell an der Quelle an (Kasten `sources` in [[61-ports]])"
---
# EACH-33 `merge` führt Events jeder Herkunft zusammen

> `merge` führt Events jeder Herkunft in der Tick-Ordnung zusammen; stehen zwei an derselben Position, kommt zuerst das aus dem früheren Argument.

Satz N2 zu F1, Antwort A ([[ADR-0052]]): „Events jeder Herkunft“. Weil ein `for-each` über Events wieder Events liefert ([[EACH-03]]), kann `merge` sie mit anderen zusammenführen. Code bekommt der Satz mit [[ADR-0088]] (Z6): `merge` ist eingebaut und in keinem Modul ([[LIB-02]]).

`takt` sendet in jedem seiner Ticks 1 und 2, im Takt 120 also zwei Ticks auf einen von `main`. Tick 0 von `main` liest noch keine ([[ISLAND-03]]), jeder spätere die zweier Ticks von `takt`. Das Ergebnis des `for-each` steht an den Positionen der Events, aus denen es kommt, und `merge` stellt jedes Paar an derselben Position so, dass das aus dem früheren Argument vorn steht:

```fuga clean value=[],[10|1|20|2|10|1|20|2],[10|1|20|2|10|1|20|2]
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e) (send 2 -> e))
(let [es (port takt e)]
  (merge (for-each [x es] (* x 10)) es))
```

Kommen die Events von zwei Islands, ordnet die Tick-Ordnung nach dem Namen der Island ([[ISLAND-25]]), auch wenn das spätere Argument von der früheren Island kommt:

```fuga clean value=[],[1|2],[1|2]
(defisland b :tick 60 :out [(e (Events Int))] (send 2 -> e))
(defisland a :tick 60 :out [(e (Events Int))] (send 1 -> e))
(merge (port b e) (port a e))
```

Ein Argument ohne Events kann `merge` geben, wie es will, oder ein Fehler sein; das sagt seine Signatur, und die kennt das Modell nicht (Kasten `signatures` in [[20-expressions]]). Ebenso, wo die Werte der Events verschiedene Typen haben:

```fuga clean open=signatures
(merge [1 2] [3])
```

```fuga clean open=signatures ticks=2
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(let [es (port takt e)]
  (merge es (for-each [x es] 0.5)))
```

```fuga clean open=signatures
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(let [es (port takt e)]
  (merge (for-each [x es] 0.5) (for-each [x es] true)))
```

Von welchem Typ die Events sind, die ein Leser von `main` liest, sagt dem Prüfer nichts ([[PORT-17]]); wo wie hier etwas daran hängt, was `main` sendet, hält das Modell an ([[61-ports]]):

```fuga clean open=signatures ticks=3
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(defisland a :tick 60 :out [(n Int :init 0)]
  (send (count (merge (port main p :read :all) (port takt e))) -> n))
(send 0.5 -> p)
(port a n)
```

```fuga clean open=signatures
(merge)
```

Von einem Gerät hält das Modell an der Quelle an, denn `stift` ist keine Island des Programms (Kasten `sources` in [[61-ports]]):

```fuga clean open=sources
(let [pen (port stift pen)]
  (merge (for-each [e pen] 1) (for-each [e pen] 2)))
```

Den Code trägt [[73-library]], denn der Prüfer der Typen steht erst in [[54-types]].

Mit einem Argument ist es dieses, und auch hier hält das Modell an, wo sein Typ etwas ändert ([[73-library]]):

```fuga clean value=[]
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(merge (port takt e))
```

```fuga clean open=signatures
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(for-each [x (merge (port takt e) (port takt e))] (sqrt x))
```
