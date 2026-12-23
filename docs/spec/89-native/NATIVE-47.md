---
type: rule
id: NATIVE-47
title: "Hinweis: Diese Instanz überlebt den Neustart nicht"
status: decided
diagnostic: W-NATIV-01
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-47 Hinweis: Diese Instanz überlebt den Neustart nicht

> Erreicht ein Aufruf in einer Island mit `:resume true` einen Operator mit `:state :opaque`, ohne `:snapshot` und ohne `:domain :gpu`, gibt `check` den Hinweis `W-NATIV-01`.

Satz N47 zu W3 ([[ADR-0131]]). [[STORE-22]] sagt für eine solche Island „CPU-Zustand zugesichert“, und diese Instanz beginnt trotzdem neu ([[NATIVE-46]]). Rechnet der Operator auf der GPU, kommt kein Hinweis, denn dort ist nur zugesagt, was man eigens wünscht.

```fuga finding=W-NATIV-01@5 open=native-code
(defnative fluss [(x Float)] -> Float
  :crate "fugator-test" :symbol "Fluss" :state :opaque)
(defisland welt :tick 60 :resume true
  :out [(wert Float :init 0.0)]
  (send (fluss 1.0) -> wert))
(port welt wert)
```

Kein Hinweis mit `:snapshot`, mit `:domain :gpu`, ohne Zustand und in einer Island, die nicht wieder aufnimmt:

```fuga clean open=native-code
(defnative a [(x Float)] -> Float
  :crate "fugator-test" :symbol "A" :state :opaque :snapshot)
(defnative b [(x Float)] -> Float
  :crate "fugator-test" :symbol "B" :state :opaque :domain :gpu)
(defnative c [(x Float)] -> Float
  :crate "fugator-test" :symbol "C")
(defisland welt :tick 60 :resume true
  :out [(wert Float :init 0.0)]
  (send (+ (a 1.0) (+ (b 1.0) (c 1.0))) -> wert))
(port welt wert)
```

```fuga clean open=native-code
(defnative fluss [(x Float)] -> Float
  :crate "fugator-test" :symbol "Fluss" :state :opaque)
(defisland welt :tick 60 :resume false
  :out [(wert Float :init 0.0)]
  (send (fluss 1.0) -> wert))
(port welt wert)
```

Durch einen Operator hindurch steht der Hinweis am Aufruf in der Island ([[FIND-08]]), an jedem einer ([[FIND-06]]):

```fuga finding=W-NATIV-01@6,W-NATIV-01@7 open=native-code
(defnative fluss [(x Float)] -> Float
  :crate "fugator-test" :symbol "Fluss" :state :opaque)
(defop weiter [(x Float)] -> Float (fluss x))
(defisland welt :tick 60 :resume true
  :out [(wert Float :init 0.0)]
  (let [a (weiter 1.0)
        b (weiter 2.0)]
    (send (+ a b) -> wert)))
(port welt wert)
```

## Modell

```python
def takes_up(head):
    """Does its head say :resume true? An exact island takes up its run without it (STORE-24)."""
    return text_of(head.get(':resume')) == 'true' if head.get(':resume') is not None else False


@rule('NATIVE-47')
def begins_anew(facts):
    for line, way, island in calls_reaching(lambda options: ':state' in options and not options & {':snapshot', ':domain'}, takes_up, facts):
        yield Finding('W-NATIV-01', line, f'{way} hat Zustand ohne :snapshot; nach einem Neustart beginnt er in der Island {island} neu')
```
