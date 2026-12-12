---
type: rule
id: ISLAND-13
title: ":replicate :exact"
status: decided
decisions:
  - "[[ADR-0056]]"
---
# ISLAND-13 `:replicate :exact`

> `:replicate :exact` macht eine Island exakt.

Aus F1 ([[ADR-0056]]), Satz N6. kern 7 Nr. 5 sagt `:exact`, aber nicht, wie eine Island es wird; Korpus und Probe schreiben `:replicate :exact`, fünfmal im Korpus (`01-julia`, `11-zwei-rechner`, `38-ausfall`, `projekt/welt`, F07). Woran man es sieht: Außerhalb von `:exact` gilt die Obergrenze `:max-dt` ([[ISLAND-28]]).

Die Island `langsam` rechnet mit 5 Hz und sendet `tick-rate` ([[ISLAND-30]]). Exakt ist ihr `tick-dt` die ganze Periode von 200 ms, und `main` liest 5.0:

```fuga clean value=0.0,5.0,5.0
(defisland langsam :tick 5 :replicate :exact :out [(r Float :init 0.0)]
  (send tick-rate -> r))
(port langsam r)
```

Ohne `:replicate :exact` ist ihr `tick-dt` höchstens 100 ms, und `main` liest 10.0; der Prüfer gibt dazu den Hinweis aus [[ISLAND-31]]:

```fuga finding=W-HINWEIS-09@1 value=0.0,10.0,10.0
(defisland langsam :tick 5 :out [(r Float :init 0.0)]
  (send tick-rate -> r))
(port langsam r)
```

Jeder andere Wert hinter `:replicate`, etwa `:visual` aus `11-zwei-rechner` und `38-ausfall`, gehört zu mehreren Rechnern ([[ISLAND-12]]):

```fuga clean open=cluster
(defisland a :tick 60 :replicate :visual :out [(n Int :init 0)] (send 1 -> n))
```

## Modell

Jeder andere Wert von `:replicate` gehört zu mehreren Rechnern und hält am Kasten `cluster`.

```python
def is_exact(head):
    replicate = head.get(':replicate')
    return replicate is not None and is_keyword(replicate) and replicate.text == ':exact'


def replicate_elsewhere(head, facts):
    replicate = head.get(':replicate')
    if replicate is not None and not is_exact(head):
        leave_open(facts, 'cluster', f':replicate {text_of(replicate)} an der Island {head.name.text}')
```
