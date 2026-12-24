---
type: rule
id: ISLAND-31
title: "Hinweis: ein Takt langsamer als :max-dt"
status: decided
decisions:
  - "[[ADR-0056]]"
diagnostic: W-HINWEIS-09
---
# ISLAND-31 Hinweis: ein Takt langsamer als `:max-dt`

> Ist die Periode einer Island außerhalb von `:exact` länger als ihr `:max-dt`, gibt `check` den Hinweis `W-HINWEIS-09`.

Aus P8 ([[ADR-0056]]), Satz N34. Der Satz aus E13, "Außerhalb von `:exact` gilt die Obergrenze `:max-dt` (Standard 100 ms)." ([[ISLAND-28]]), gilt auch hier; der Hinweis sagt, dass er jeden Tick trifft: Das `tick-dt` der Island ist dann in jedem Tick kürzer als die Zeit zwischen ihren Ticks. Der Code ist neu.

```fuga finding=W-HINWEIS-09@1 value=0.0,10.0,10.0
(defisland langsam :tick 5 :out [(r Float :init 0.0)]
  (send tick-rate -> r))
(port langsam r)
```

Die langsamste Island im Korpus, `archiv :tick 10` in `35-speichern`, liegt mit 100 ms genau an der Grenze und bekommt keinen Hinweis:

```fuga clean value=0.0,10.0,10.0
(defisland archiv :tick 10 :out [(r Float :init 0.0)]
  (send tick-rate -> r))
(port archiv r)
```

Exakt bekommt `langsam` keinen ([[ISLAND-13]]).

## Modell

Die Periode einer Island ist die Zeit eines Ticks auf ihrem Takt; `limit_of` gibt ihr `:max-dt` ([[ISLAND-40]]).

```python
@rule('ISLAND-31')
def period_beyond_max_dt(facts):
    for node in facts.notes.get('islands', []):
        head = island_head(node)
        clock = clock_of(head)
        if not is_exact(head) and SECOND * clock.step > limit_of(head) * clock.rate:
            most = f':max-dt {text_of(head.get(":max-dt"))} (Sekunden)' if head.get(':max-dt') else '100 ms'
            yield Finding('W-HINWEIS-09', node.line, f'die Island {head.name.text} hat eine Periode über {most}; '
                                                       f'außerhalb von :exact ist tick-dt dort höchstens so lang')
```
