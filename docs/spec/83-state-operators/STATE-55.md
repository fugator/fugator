---
type: rule
id: STATE-55
title: "Hinweis: Etwas verklingt je Bild"
status: decided
decisions:
  - "[[ADR-0181]]"
diagnostic: W-HINWEIS-39
---
# STATE-55 Hinweis: Etwas verklingt je Bild

> Geht in einer Island im Bildtakt ein `prev` in ein `*` neben einer Zahl des Textes über 0 und unter 1, und geht das Ergebnis in die Bindung ein, die dieses `prev` liest, gibt `check` dort den Hinweis `W-HINWEIS-39`, außer der Bildtakt steht mit `:rate` fest.

Satz H1, die Antwort A auf Karte 4: „A: Ja, mit einem Hinweis“ ([[ADR-0181]]). `main` rechnet so oft, wie der Bildschirm Bilder zeigt ([[LAG-21]]). Was in jedem Tick zu neun Zehnteln bleibt, ist auf einem Schirm mit 144 Bildern 2,4-mal so schnell weg wie auf einem mit 60:

```fuga finding=W-HINWEIS-39@2
(let [a (if (entered?) 1.0 0.0)
      x (max a (* 0.9 (prev x 0.0)))]
  x)
```

Mit der Zeit gerechnet ist es überall gleich lang, und bei 60 Bildern kommt dasselbe heraus:

```fuga clean value=1.0,0.8999999761581421,0.809999942779541
(let [a (if (entered?) 1.0 0.0)
      x (max a (* (pow 0.9 (* 60.0 (seconds tick-dt))) (prev x 0.0)))]
  x)
```

Wer mit zwei Zahlen mittelt, die zusammen 1 geben, rechnet beide aus derselben:

```fuga finding=W-HINWEIS-39@2
(let [x 1.0
      y (+ (* 0.9 (prev y 0.0)) (* 0.1 x))]
  y)
```

```fuga clean value=0.10000002384185791,0.1900000423192978
(let [x 1.0
      r (pow 0.9 (* 60.0 (seconds tick-dt)))
      y (+ (* r (prev y 0.0)) (* (- 1.0 r) x))]
  y)
```

Kommt die Zahl erst mit einem Aufruf hinein, steht der Hinweis an ihm; steht sie im Operator, an ihrem `*`:

```fuga finding=W-HINWEIS-39@5
(defop nachleuchten [(x Float) (k Float)] -> Float
  (let [y (max x (* k (prev y 0.0)))] y))
(let [a (if (entered?) 1.0 0.0)]
  [(nachleuchten a (pow 0.9 (* 60.0 (seconds tick-dt))))
   (nachleuchten a 0.9)])
```

```fuga finding=W-HINWEIS-39@2
(defop halo [(x Float)] -> Float
  (let [g (max x (* 0.95 (prev g 0.0)))] g))
(halo 1.0)
```

```fuga finding=W-HINWEIS-39@4
(defop halo [(x Float) :von (von Float :default 1.0) :k (k Float :default 0.95)] -> Float
  (let [g (max x
               ;; k steht im Kopf
               (* k (prev g von)))] g))
(halo 1.0)
```

```fuga clean
(defop steigt [(x Float) :von (von Float :default 0.5) :k (k Float :default 1.5)] -> Float
  (let [g (min x (* k (prev g von)))] g))
(steigt 9.0)
```

Ebenso bei Bildern, in einer Kette und wo die Zahl einen Namen hat:

```fuga finding=W-HINWEIS-39@2 size=1x1
(let [spur (|> (prev spur (fill (rel 1.0) (rgb 1.0 1.0 1.0)))
               (* 0.97)
               (+ (fill (rel 1.0) (rgb 0.0 0.0 0.0))))]
  spur)
```

```fuga finding=W-HINWEIS-39@2
(let [bleibt 0.96
      x (max 0.1 (* (prev x 1.0) bleibt))]
  x)
```

Ein Echo, das nicht in sich zurückgeht, verklingt nicht, und eine Zahl ab 1 oder ein Regler auch nicht von selbst:

```fuga clean value=1.0,2.5,4.0
(let [x (+ (prev x 0.0) 1.0)]
  (+ x (* 0.5 (prev x 0.0))))
```

```fuga clean
(Control bleibt :default 0.9 :range [0 1])
(let [x (max 0.1 (* (control bleibt) (prev x 1.0)))
      y (min 9.0 (* 1.5 (prev y 1.0)))]
  (+ x y))
```

In einer Island auf dem Raster ist jeder Tick gleich lang, und mit `:rate` auch in `main` ([[LAG-22]]). In einer Island mit `:tick :display` ist es wie in `main`:

```fuga finding=W-HINWEIS-39@2
(defisland a :tick 60 :out [(n Float :init 0.0)] (let [x (max 0.1 (* 0.9 (prev x 1.0)))] (send x -> n)))
(defisland b :tick :display :out [(n Float :init 0.0)] (let [x (max 0.1 (* 0.9 (prev x 1.0)))] (send x -> n)))
```

```fuga clean
(Venue Foyer (Output wand :display 1 :rate 60))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(let [x (max 0.1 (* 0.9 (prev x 1.0)))] x)
```

Ein Operator zählt dort, wo ihn jemand aufruft; ruft ihn nur eine Island auf dem Raster auf, gibt es keinen Hinweis, und wo ihn niemand aufruft, auch nicht:

```fuga clean
(defop halo [(x Float)] -> Float
  (let [g (max x (* 0.95 (prev g 0.0)))] g))
(defisland a :tick 60 :out [(n Float :init 0.0)] (send (halo 1.0) -> n))
```

```fuga clean
(defop halo [(x Float)] -> Float
  (let [g (max x (* 0.95 (prev g 0.0)))] g))
(defop zwei [(x Float)] -> Float (halo x))
1
```

Kommt in ein Loch vielleicht noch das `:rate` des Bildtakts oder der `output`, der ihn festlegt, steht der Hinweis nicht da ([[FIND-17]]), sonst schon ([[FIND-18]]):

```fuga clean open=library unfinished=1
(Venue Foyer _)
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(let [x (max 0.1 (* 0.9 (prev x 1.0)))] x)
```

```fuga clean open=library unfinished=1
(Venue Foyer (Output _ :display 1 :rate 60))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(let [x (max 0.1 (* 0.9 (prev x 1.0)))] x)
```

```fuga clean unfinished=2
(Venue Foyer (Output wand :display 1) (Output boden :display 2 :rate 60))
_
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(let [x (max 0.1 (* 0.9 (prev x 1.0)))] x)
```

```fuga finding=W-HINWEIS-39@4 unfinished=2
(Venue Foyer (Output wand :display 1))
_
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(let [x (max 0.1 (* 0.9 (prev x 1.0)))] x)
```

Steht der erste `output` schon fest und sein `Output` ohne `:rate` da, ändert ein Loch an einer anderen Stelle daran nichts:

```fuga finding=W-HINWEIS-39@3 open=library unfinished=1
(Venue Foyer (Output wand :display 1) _)
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(let [x (max 0.1 (* 0.9 (prev x 1.0)))] x)
```

```fuga finding=W-HINWEIS-39@3 open=holes unfinished=1
(Venue Foyer (Output wand :display _))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(let [x (max 0.1 (* 0.9 (prev x 1.0)))] x)
```

```fuga finding=W-HINWEIS-39@3 open=library unfinished=1
(Venue Foyer (Output wand :display 1) (Output _ :display 2 :rate 60))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(let [x (max 0.1 (* 0.9 (prev x 1.0)))] x)
```

```fuga finding=W-HINWEIS-39@4 unfinished=1
(defop f [(x Float)] -> Float _)
(Venue Foyer (Output wand :display 1))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(let [x (max 0.1 (* 0.9 (prev x 1.0)))] x)
```

## Modell

```python
def once_a_picture(path, facts, seen=()):
    """Does what stands at this place compute in the ticks of an island on the display clock, main included, itself or
    through calls, and not in the body of an every-when (STATE-56)?"""
    unit = facts.top[path[0]]
    if unit.path in seen or any(lies_in(path, body.path) for n in facts.notes.get('every-whens', []) for body in n.items[2:]):
        return False
    head = unit.items[0].text if is_call(unit) else None
    if head == 'defop':                                   # a method has no state (PURE-22)
        return any(once_a_picture(call.path, facts, seen + (unit.path,)) for call in calls_into(unit, facts))
    if head == 'defisland':
        return clock_written(island_head(unit).get(':tick')) == ('display',)
    return any(unit is tree for tree in expressions(facts.top))


def numbers_below_one(x, calls, form, facts, seen=()):
    """(the form in which it stands, the number) for each number of the text above 0 and below 1 that this factor may be; the
    call that hands it in, else this form."""
    if is_number(x):
        return [(form, x)] if 0 < number_of(x) < 1 else []
    use = next((u for u in facts.uses if u.path == x.path and u.binding is not None), None)
    if use is None or x.path in seen:
        return []
    found = []
    for value, inside in value_given(use, calls, facts):
        over = node_at(facts, value.path[:-1])
        found += numbers_below_one(value, inside, over if any(over is call for call, head in facts.notes['calls']) else form, facts, seen + (x.path,))
    return found


def rate_may_come(first, facts):
    """May the output main writes to first have a :rate once the holes are filled (FIND-17): another one that comes before it, or
    one it names before it whose Output comes into a hole or whose name does?"""
    names = [text_of(n.items[1]) for n in sorted(computed_by_main(facts.notes.get('outputs', []), facts), key=lambda n: n.path)]
    before = names[:names.index(first)] if first in names else names
    another, missing = may_write_first(facts), any(name not in island_heads(facts.top).sinks for name in before)
    if (another or missing) and any(is_blank(n) for tree in facts.top if is_call(tree) and tree.items[0].text == 'Venue' for n in tree.items[2:]):
        return True
    return any(':rate' in map(text_of, n.items) and (another or missing and is_blank(n.items[1])) for n in in_venues(facts.top))


@rule('STATE-55')
def fades_with_each_picture(facts):
    first = first_output(facts.top)
    if first is not None and rate_written(first, facts.top) is not None or rate_may_come(first, facts):
        return
    found = {}
    for p in facts.notes.get('prevs', []):
        held = let_value(p.target.binding, facts) if p.head == 'prev' and p.target and p.target.binding else None
        if held is None or not once_a_picture(p.place, facts):
            continue
        for place, calls in arriving(node_at(facts, p.place), facts, faded_on):
            *over, at = place
            times = node_at(facts, tuple(over)) if over else None
            if times and built_in(times, facts) == '*' and faded_on(place, calls, facts) and any(q == held.path for q, inside in arriving(times, facts, faded_on)):
                for i, x in enumerate(times.items):
                    if i not in (0, at):
                        found |= {form.path: (form, number) for form, number in numbers_below_one(x, calls, times, facts) if once_a_picture(form.path, facts)}
    for form, number in found.values():
        yield Finding('W-HINWEIS-39', form.line, f'mit {number.text} verklingt hier etwas je Bild, auf einem Schirm mit 144 Bildern 2,4-mal so schnell wie auf einem mit 60; '
                                                 f'(pow {number.text} (* 60.0 (seconds tick-dt))) rechnet mit der Zeit')
```
