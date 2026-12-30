---
type: rule
id: LAG-22
title: "Eine feste Bildrate"
status: decided
decisions:
  - "[[ADR-0181]]"
diagnostic: E-GERAET-02
---
# LAG-22 Eine feste Bildrate

> Eine positive Zahl hinter `:rate` an diesem `Output` legt den Bildtakt fest: so viele Bilder in der Sekunde, auf jedem Bildschirm und auch ohne einen.

Satz B2 ([[ADR-0181]]). „Dieser“ ist der, dessen Bilder `main` sonst zählt ([[LAG-21]]). Auf einem Schirm mit 144 Bildern rechnet `main` hier 60-mal, und ohne Schirm, wie in `run`, 30-mal:

```fuga clean value=0,1,2
(Venue Foyer (Output wand :display 1 :rate 60))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(round-int (* 60.0 (seconds now)))
;; @ 0 wand :shows 144
```

```fuga clean value=0,1,2
(Venue Foyer (Output wand :display 1 :rate 30))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(round-int (* 30.0 (seconds now)))
```

Auch ein Bild alle zwei Sekunden geht:

```fuga clean value=0.0,2.0,4.0
(Venue Foyer (Output wand :display 1 :rate 0.5))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(seconds now)
```

Das geht weiter als [[ISLAND-23]] („ohne Bildschirm mit festem Takt 60“): Sonst rechnete `run` eine Show mit `:rate 30` anders als die Wand.

Steht dort etwas anderes als eine positive Zahl, oder steht `:rate` an einem anderen `Output` als dem, an den `main` zuerst schreibt, wo es nichts bewirkt, ist es `E-GERAET-02`, wie jeder falsche Wert an einem Ausgang ([[DEVICE-22]]):

```fuga finding=E-GERAET-02@1
(Venue Foyer (Output wand :display 1 :rate 0))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
```

```fuga finding=E-GERAET-02@2,E-GERAET-02@3
(Venue Foyer
  (Output wand :display 1 :rate :display)
  (Output boden :display 2 :rate 30))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(output boden (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
```

Mit `:fit` am ersten `output` ([[RASTER-27]]) ist es ebenso; `:rate` gehört dann weiter an `wand` und nicht an `boden`:

```fuga finding=E-GERAET-02@3
(Venue Foyer
  (Output wand :display 1)
  (Output boden :display 2 :rate 30))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))) :fit :cover)
(output boden (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
```

```fuga clean value=0,1,2
(Venue Foyer
  (Output wand :display 1 :rate 30)
  (Output boden :display 2))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))) :fit :cover)
(output boden (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(round-int (* 30.0 (seconds now)))
```

Schreibt `main` noch an gar keinen, ist nichts falsch: Wer mit der `Venue` beginnt, hat das `output` noch vor sich. Bis dahin rechnet `main` mit 60 ([[LAG-21]]):

```fuga clean value=0,1,2
(Venue Foyer (Output wand :display 1 :rate 30))
(round-int (* 60.0 (seconds now)))
```

In ein Loch vor dem ersten kann noch ein `output` kommen, das ihm zuvorkommt, und in eines danach der Aufruf eines Operators, der weiter oben schreibt; dann ist noch offen, welcher der erste wird ([[FIND-17]]):

```fuga clean unfinished=4
(Venue Foyer
  (Output wand :display 1)
  (Output boden :display 2 :rate 30))
_
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
```

```fuga clean open=signatures
(Venue Foyer
  (Output wand :display 1)
  (Output boden :display 2 :rate 30))
(output _ (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
```

```fuga clean unfinished=6
(Venue Foyer
  (Output wand :display 1)
  (Output boden :display 2 :rate 30))
(defop unten [] -> Unit (output boden (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0)))))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
_
```

```fuga clean unfinished=5
(Venue Foyer
  (Output wand :display 1)
  (Output boden :display 2 :rate 30))
(defop oben [] -> Unit (output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0)))))
_
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
```

Am Kopf eines Aufrufs und als Schritt einer Kette fehlt ein Operator, den das Programm erst noch definieren kann, und der kann es auch:

```fuga clean unfinished=4
(Venue Foyer
  (Output wand :display 1)
  (Output boden :display 2 :rate 30))
(_ 1)
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
```

```fuga clean unfinished=4
(Venue Foyer
  (Output wand :display 1)
  (Output boden :display 2 :rate 30))
(|> 1 _)
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
```

In einem Startwert steht nie eine Wirkung, auch nicht über einen Operator ([[PREV-10]]):

```fuga finding=E-GERAET-02@3 unfinished=4
(Venue Foyer
  (Output wand :display 1)
  (Output boden :display 2 :rate 30))
(let [n (prev n (_ 1))] (output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0)))))
```

Ebenso, wenn ein Name noch fehlt; dort hält der Prüfer ohnehin an:

```fuga clean open=library unfinished=3
(Venue Foyer
  (Output wand :display 1)
  (Output _ :display 2 :rate 30))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
```

Eine falsch geschriebene Form gilt wie ein Loch, und jeder Gebrauch des Namens, den sie nennt, auch ([[FIND-12]]). Auch hier ist noch offen, welcher Ausgang der erste wird, und keines der beiden `:rate` ist schon falsch: neben einem `output`, das nicht fertig dasteht, neben einem `let` ohne Wert und neben einem `defop`, dem der Typ des Ergebnisses fehlt, ob `main` ihn aufruft oder nur seinen Namen nennt:

```fuga clean open=signatures
(Venue Foyer
  (Output wand :display 1 :rate 30)
  (Output boden :display 2 :rate 30))
(output wand)
(output boden (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
```

```fuga finding=E-FORM-03@4
(Venue Foyer
  (Output wand :display 1 :rate 30)
  (Output boden :display 2 :rate 30))
(let [a] (output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0)))))
(output boden (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
```

```fuga finding=E-FORM-03@4
(Venue Foyer
  (Output wand :display 1 :rate 30)
  (Output boden :display 2 :rate 30))
(defop zeige [] (output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0)))))
(zeige)
(output boden (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
```

```fuga finding=E-FORM-03@4
(Venue Foyer
  (Output wand :display 1 :rate 30)
  (Output boden :display 2 :rate 30))
(defop zeige [] (output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0)))))
zeige
(output boden (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
```

Ein Aufruf mit falschen Argumenten ist keine falsch geschriebene Form. Aus ihm wird kein `output`, und der Befund steht:

```fuga finding=E-GERAET-02@2,E-AUFRUF-01@4
(Venue Foyer
  (Output wand :display 1 :rate 30)
  (Output boden :display 2 :rate 30))
(sum)
(output boden (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
```

Ein Operator, den niemand aufruft, zählt ohne ein Loch nicht:

```fuga finding=E-GERAET-02@3
(Venue Foyer
  (Output wand :display 1)
  (Output boden :display 2 :rate 30))
(defop unten [] -> Unit (output boden (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0)))))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
```

Sonst steht der Fehler auch neben einem Loch da ([[FIND-18]]):

```fuga finding=E-GERAET-02@3 unfinished=5
(Venue Foyer
  (Output wand :display 1)
  (Output boden :display 2 :rate 30))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
_
```

```fuga finding=E-GERAET-02@3 open=holes unfinished=4
(Venue Foyer
  (Output wand :display 1)
  (Output boden :display 2 :rate 30))
(Control hell :default _ :range [0 1])
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
```

```fuga finding=E-GERAET-02@3 unfinished=4
(Venue Foyer
  (Output wand :display 1)
  (Output boden :display 2 :rate 30))
(let [a (generate (pixels 1 1) (fn [p] (_ 1.0)))] (output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0)))))
```

```fuga finding=E-GERAET-02@3,E-FORM-03@5
(Venue Foyer
  (Output wand :display 1)
  (Output boden :display 2 :rate 30))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(let [a] (output boden (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0)))))
```

Eine eigene Funktion namens `output` schreibt an keinen Ausgang ([[LET-08]]), auch wenn ihrem Aufruf noch etwas fehlt:

```fuga finding=E-GERAET-02@3 unfinished=5
(Venue Foyer
  (Output wand :display 1)
  (Output boden :display 2 :rate 30))
(output wand (generate (pixels 1 1) (fn [p]
  (let [output (fn [a b] (+ a b))] (output _ 0.5)))))
```

## Modell

```python
def rate_written(target, trees):
    """What stands behind :rate at this output; None where nothing does."""
    sink = island_heads(trees).sinks.get(target)
    return option(read_parts(sink.node, 1)[1], ':rate') if sink is not None and sink.node is not None else None


def is_rate(written):
    return is_number(written) and number_of(written) > 0


def not_settled(facts):
    """The places where the text does not say yet what main computes: the holes, and what is like one (FIND-12), a form that
    is not written as it must be, an output that is not, and each call and each reading of the name of a definition that is not."""
    apart, calls = facts.notes.get('apart', {}), {id(head): call for call, head in facts.notes.get('calls', [])}
    used = [calls.get(id(u)) or node_at(facts, u.path) for u in facts.uses if u.binding is not None and u.binding.at is None and u.binding.place in apart]
    return facts.notes.get('holes', []) + facts.notes.get('unread-outputs', []) + [node_at(facts, path) for path in apart] + used


def may_write_first(facts):
    """May main still write to another output before the one it writes to first (FIND-17): with one that comes into a place
    that is not settled there, or with a call that comes into any such place of an operator that writes before it?"""
    first, outputs = first_output(facts), facts.notes.get('outputs', [])
    written = computed_by_main(outputs, facts)
    begins = min((n.path for n in written if text_of(n.items[1]) == first), default=(math.inf,))
    places = [n.path for n in computed_by_main(not_settled(facts), facts) if may_show(n, facts)]
    return min(places + [n.path for n in outputs if places and n not in written], default=begins) < begins


@rule('LAG-22')
def rate_of_the_first(facts):
    first = first_output(facts)
    for node in facts.notes.get('venues', []):
        name = text_of(node.items[1])
        written = rate_written(name, facts.top) if node.items[0].text == 'Output' else None
        if written is None or is_blank(written):
            continue
        if not is_rate(written):
            yield Finding('E-GERAET-02', node.line, f'hinter :rate steht eine Zahl über 0, nicht {text_of(written)}')
        elif first is not None and name != first and not may_write_first(facts):
            yield Finding('E-GERAET-02', node.line, f':rate gibt den Bildtakt nur am ersten Output, an den main schreibt, nicht an {name}')
```
