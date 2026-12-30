---
type: rule
id: GPU-84
title: "Ein Raster und ein Pool auf der GPU aus etwas anderem"
status: decided
diagnostic: E-TYP-09
decisions:
  - "[[ADR-0111]]"
  - "[[ADR-0182]]"
implementation: "`lists_as_texels`, `only_texels` und `texels_written` hier, `raster_made` in [[67-rasters]] und `fixed_size` in [[54-types]]; bis auf die Listen gibt der Prüfer der Typen den Befund."
---
# GPU-84 Ein Raster und ein Pool auf der GPU aus etwas anderem

> Ein Raster und ein Pool auf der GPU aus etwas anderem als Texel-Typen sind `E-TYP-09`, wo keine andere Regel dort einen Code nennt.

Satz N12 zu den Punkten W1 und P4 ([[ADR-0111]], ohne Karte); welche Typen Texel-Typen sind, sagt [[RASTER-90]]. Wo ein Typ dasteht, steht der Fehler an ihm, auch wenn nichts den Operator ruft:

```fuga finding=E-TYP-09@1
(defop f [(b (Texture String))] -> Int 1)
1
```

```fuga finding=E-TYP-09@1
(defrecord Bild (r (Volume (List Int))))
1
```

Sonst steht er am `generate`, am `fill` oder am `pool`:

```fuga finding=E-TYP-09@1 size=2x1
(generate (rel 1.0) (fn [p] (Some 1.0)))
```

```fuga finding=E-TYP-09@1 size=2x1
(fill (rel 1.0) "a")
```

```fuga finding=E-TYP-09@1
(count (pool Id :capacity 4))
```

```fuga finding=E-TYP-09@2
(defrecord Reihe (werte (List Int)))
(count (pool Reihe :capacity 4))
```

```fuga finding=E-TYP-09@2
(defenum Marke (Mit Id) (Ohne))
(count (pool Marke :capacity 4))
```

Ein Record zählt mit allen seinen Feldern:

```fuga finding=E-TYP-09@2 size=2x1
(defrecord Marke (wann Duration))
(generate (rel 1.0) (fn [p] (Marke :wann (seconds 1.0))))
```

Nennt schon eine andere Regel dort den Fehler, bleibt es bei ihrem Code: `E-GPU-04` für einen String oder eine Liste im GPU-Körper ([[GPU-41]], [[GPU-29]]) und `E-GPU-08` für ein Feld `Id` im Element eines Pools auf der GPU ([[GPU-33]]):

```fuga finding=E-GPU-04@1 size=2x1
(generate (rel 1.0) (fn [p] "a"))
```

```fuga finding=E-GPU-08@2
(defrecord Teilchen (id Id) (x Float))
(count (pool Teilchen :capacity 4))
```

Das gilt auch, wo der Delegate ein `defop` ist, der Wert eines `let`, oder ein Feld gibt, das `E-GPU-03` hat ([[GPU-28]]):

```fuga finding=E-GPU-04@2 size=2x1
(defop f [(p a)] -> (List Int) [1])
(generate (rel 1.0) f)
```

```fuga finding=E-GPU-04@2 size=2x1
(generate (rel 1.0) (let [k 1.0]
  (fn [p] (append [k] [k]))))
```

```fuga finding=E-GPU-03@4 size=2x1
(defrecord Reihe (werte (List Int)))
(let [r (Reihe :werte [1])]
  (generate (rel 1.0) (fn [p]
    r.werte)))
```

Kann der Prüfer nicht sagen, ob eine andere Regel dort einen Code nennt, hält er nur an diesem `generate` an (Kasten `fn-flow` in [[64-collections]]) und prüft das nächste:

```fuga finding=E-GPU-04@2,E-TYP-12@2,E-TYP-09@3 open=fn-flow size=2x1
(definterface Hell [t] (hell [(x t)] -> t))
(let [a (generate (rel 1.0) (fn [p] (hell [1])))]
  (generate (rel 1.0) (fn [p] (range 2))))
```

Ebenso, wo er die Liste einer Methode erst an einem Aufruf sieht, hier an `(f p)`:

```fuga clean open=fn-flow
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell (List Int) (hell [x] x))
(defop f [(p a)] -> (List Int) (hell (range 2)))
(let [a (generate (vox 2 1 1) f)
      b (generate (vox 2 1 1) (fn [p] (sum (f p))))]
  1)
```

Ebenso ohne einen solchen Aufruf, wenn der Delegate der Name des Operators ist:

```fuga clean open=fn-flow
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell (List Int) (hell [x] x))
(defop f [(p a)] -> (List Int) (hell (range 2)))
(generate (vox 2 1 1) f)
```

Ruft den Operator auch eine Methode, sieht der Prüfer nicht, was dort ankommt; ob [[GPU-41]] die Liste meldet, weiß er dann nicht:

```fuga clean open=fn-flow size=2x1
(definterface Hell [t] (hell [(x t)] -> Float))
(defop h [(xs (List Int))] -> (List Int) xs)
(defop g [(p a)] -> (List Int) (h (range 2)))
(instance Hell Float (hell [x] (float (sum (g x)))))
(let [b (generate (rel 1.0) (fn [p] (hell p.uv.x)))
      a (generate (rel 1.0) g)]
  1)
```

Bekommt eine Methode anderswo im Programm eine `Seq`, ändert das nichts an einer Liste, die sicher nicht von ihr kommt:

```fuga finding=E-TYP-09@4 size=2x1
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell (List Int) (hell [x] x))
(defop f [(p a)] -> (List Int) (let [g (fn [q] q)] (g (range 2))))
(let [z (hell (range 2))] (generate (vox 2 1 1) f))
```

Nicht jede Liste hat im GPU-Körper einen Fehler: Eine mit fester Länge ist dort lesbar, und `range` ist eine Folge. Als Texel bleibt sie `E-TYP-09`:

```fuga finding=E-TYP-09@1 size=2x1
(generate (rel 1.0) (fn [p] (range 2)))
```

```fuga finding=E-TYP-09@2 size=2x1
(let [xs [1.0 2.0]]
  (generate (rel 1.0) (fn [p] xs)))
```

Auch er ist ein Befund der Typen, und je Zeile gibt es davon einen ([[TYPE-21]]):

```fuga finding=E-TYP-09@1 size=2x1
[(generate (rel 1.0) (fn [p] (range 1))) (generate (rel 1.0) (fn [p] (range 2)))]
```

Bekommt ein `generate` seine Funktion von woanders, steht der Fehler, wo er stünde, wenn sie direkt am `generate` stünde ([[ADR-0182]]). Den String meldet also [[GPU-41]] an der Funktion, und am `generate` steht keiner:

```fuga finding=E-GPU-04@2 size=2x1
(let [h (fn [f] (generate (rel 1.0) f))]
  (h (fn [p] "a")))
```

Eine Folge ist im GPU-Körper erlaubt und nur als Texel falsch. Ihr Fehler steht auch hier am `generate`:

```fuga finding=E-TYP-09@1 size=2x1
(let [h (fn [f] (generate (rel 1.0) f))]
  (h (fn [p] (range 2))))
```

Kommen zwei Funktionen dorthin, zählt jede für sich, hier eine Liste, die der Körper anlegt, und eine mit fester Länge von außen:

```fuga finding=E-TYP-09@1,E-GPU-04@3 size=2x1
(let [h (fn [f] (generate (rel 1.0) f))
      xs [1.0 2.0]
      a (h (fn [p] (append [p.uv.x] [1.0])))
      b (h (fn [p] xs))]
  1)
```

Gibt die zweite eine Zahl, passt sie nicht zur ersten. Der String hat seinen Fehler schon an der ersten, und am `generate` steht keiner:

```fuga finding=E-GPU-04@2,E-TYP-10@3 size=2x1
(let [h (fn [f] (generate (rel 1.0) f))
      a (h (fn [p] "a"))
      b (h (fn [p] 1.0))]
  1)
```

Ist der Delegate der Name eines Operators, zählt, was dessen Aufruf gibt, nicht das `:default` seines Parameters. Den String meldet auch hier [[GPU-41]], einmal:

```fuga finding=E-GPU-04@3 size=2x1
(defop matt [(p a) :k (k Float :default 1.0)] -> String
  "a")
(generate (rel 1.0) matt)
```

Ebenso bei einer Liste. Die, die der Aufruf anlegt, hat ihren Fehler schon ([[GPU-29]]), und die Folge im `:default` gibt er nicht:

```fuga finding=E-GPU-04@3 size=2x1
(defop matt [(p a) :k (k (List Int) :default (range 2))] -> (List Int)
  (append [1] [2]))
(generate (rel 1.0) matt)
```

An der Funktion steht der Fehler auch, wo der String erst durch den Aufruf eines Operators mit einer Typvariable kommt:

```fuga finding=E-GPU-04@2 size=2x1
(defop fest [(x t)] -> (Fn [a] t)
  (fn [p] x))
(generate (rel 1.0) (fest "a"))
```

Kommt auf demselben Weg eine Folge, steht er am `generate`:

```fuga finding=E-TYP-09@3 size=2x1
(defop fest [(x t)] -> (Fn [a] t)
  (fn [p] x))
(generate (rel 1.0) (fest (range 2)))
```

Endet eine der Funktionen in einem Loch, kann dort eine Liste stehen, die ihren Fehler selbst hat ([[FIND-17]]); die andere hat ihn schon:

```fuga finding=E-GPU-04@2 unfinished=3 size=2x1
(let [h (fn [f] (generate (rel 1.0) f))
      a (h (fn [p] (append [p.uv.x] [1.0])))
      b (h (fn [p] (let [k 1.0] _)))]
  1)
```

```fuga finding=E-TYP-09@1 unfinished=3 size=2x1
(let [h (fn [f] (generate (rel 1.0) f))
      a (h (fn [p] (range 2)))
      b (h (fn [p] _))]
  1)
```

Sagt der Operator selbst, dass er eine Liste gibt, hilft kein Inhalt des Lochs:

```fuga finding=E-TYP-09@3 unfinished=2 size=2x1
(defop f [(p a)] -> (List Int)
  _)
(generate (rel 1.0) f)
```

Aus Texel-Typen geht beides:

```fuga clean value=gpu[0]
(defrecord Teilchen (pos Vec2) (alter Float))
(count (pool Teilchen :capacity 8))
```

## Modell

```python
def only_texels(typ, node, t):
    """What stands as the texels of a raster at this node is a texel type; what the delegate of a generate gives as a
    String or a list, lists_as_texels looks at."""
    whole = seen(typ, t)
    part = no_texel_at(whole, node, t)
    if part is not None and not (built_in(node, t.facts) == 'generate' and whole.name in ('String', 'List')):
        t.report('E-TYP-09', node.line, NO_TEXEL + show_type(part))


NO_TEXEL = 'ein Texel hat einen Texel-Typ, nicht '


def texels_given(delegate, facts):
    """The expressions whose values a delegate gives, one of each function that comes there, whoever gives it (functions_from)."""
    return {place: node_at(facts, place) for around, worth in bodies_computed(facts) if lies_in(delegate.path, around)
            for function in functions_from(delegate.path, worth, facts) for place, there in bodies_of(function, facts)[:1]}.values()


def has_a_code(node, gives, facts):
    """Does another rule report the String or the list that this expression in a GPU body gives: GPU-41 a String and a list
    of no fixed length, GPU-28 a field, GPU-29 what is made there?"""
    made, unknown, typ = behind_names(node, facts), [], final_type(node, typing(facts))
    if (typ == STRING or is_variable(typ) and gives == STRING or is_field_path(node)
            or loose_lists(facts, unknown)(node) != set() or is_made(made, facts) and reported(made, gpu_bodies(facts)) != []):
        return True
    if unknown:
        raise unknown[0]                                 # whether GPU-41 reports it, nobody knows
    found = following(facts)
    if any(found.lost(node, shape) for shape in found.arriving(node).values()):
        not_modelled('fn-flow', f'ob in Zeile {node.line} eine Seq ankommt')     # nor in the defop whose bare name the delegate is
    return False


def wrong_texel(node, gives, t):
    """Does this expression give what the generate gets? What gives something else is another fault, E-TYP-10 (ADR-0182)."""
    typ = final_type(node, t)
    return typ == gives or type_variables(typ) != []


@rule('GPU-84')
def lists_as_texels(facts):
    """One per line, and none where the checker of the types has one there (TYPE-21)."""
    t, found = typing(facts), {}
    for node in facts.notes.get('generate', []):
        fn = final_type(node.items[2], t) if len(node.items) > 2 else ANY
        gives = fn.args[-1] if isinstance(fn, Con) and fn.name == 'Fn' else ANY
        if isinstance(gives, Con) and gives.name in ('String', 'List') and ('E-TYP-09', node.line) not in t.found:
            given = texels_given(node.items[2], facts)
            given = [e for e in given if wrong_texel(e, gives, t)] or given
            with place(facts):
                rest = [e for e in given if not has_a_code(e, gives, facts)]
                if len(rest) == len(given) or not all(only_holes(e, facts) for e in rest):      # beside one that has, what stands in a hole may have one, too (FIND-17)
                    found.setdefault(node.line, NO_TEXEL + show_type(gives))
    for line, text in sorted(found.items()):
        yield Finding('E-TYP-09', line, text)


def texels_written(typ, node, t):
    """(Texture T), (Volume T) and (GpuValue T) as they are written; what the program defines is known only later."""
    if shape(typ) and not is_variable(typ.args[0]):
        t.at_end.append(lambda: only_texels(typ.args[0], node, t))


WRITTEN.append(texels_written)
```
