---
type: rule
id: HOLE-02
title: "`check` führt, was unfertig ist"
status: decided
decisions:
  - "[[ADR-0125]]"
---
# HOLE-02 `check` führt, was unfertig ist

> `check` führt jedes Loch als unfertig, mit seiner Zeile und dem erwarteten Typ, und jeden Fall, der einem `match` oder einem `xfade` fehlt; das ist weder ein Fehler noch ein Hinweis.

Satz S4b, nach F2 in `ne-abschluss.md` 6.1a: „`check` führt sie als unfertig, mit dem erwarteten Typ.“ In einem Beispiel nennt `unfinished=` die Zeilen ([[ADR-0126]]). Was `check` und `run` zeigen:

```pycon
>>> unfinished_in(read('(let [a 1]\n  (+ a _))'))
[(2, '_, erwartet: Int')]
>>> unfinished_in(read('(if (< 1 2) "ja" _)'))
[(1, '_, erwartet: String')]
>>> unfinished_in(read('(+ 1 (_ 2 3))'))
[(1, '_ am Kopf eines Aufrufs, für den Aufruf erwartet: Int')]
>>> unfinished_in(read('(+ 1 (_ 2 _))'))
[(1, '_ am Kopf eines Aufrufs, für den Aufruf erwartet: Int'), (1, '_, erwartet: ein beliebiger Typ')]
>>> unfinished_in(read('(instance Foo Int (a [n] (_ n)))'))
[(1, '_ am Kopf eines Aufrufs, für den Aufruf erwartet: was das Modell nicht kennt')]
```

Den Typ sagt die Stelle, auch über einen Namen: Hier ist `x` ein `Float`, weil sein Gebrauch einen verlangt. Wo keiner erwartet wird, passt jeder ([[TYPE-35]]):

```pycon
>>> unfinished_in(read('(let [x _]\n  (+ x 0.5))'))
[(1, '_, erwartet: Float')]
>>> unfinished_in(read('(let [x _] 1)'))
[(1, '_, erwartet: ein beliebiger Typ')]
>>> unfinished_in(read('(Stored a :type Int :else 1)\n(defop b [] -> Int (+ (stored a) _))'))
[(2, '_, erwartet: Int')]
```

Ist eine Zahl für ein `Int` zu groß, ist sie ein `Float` ([[TYPE-39]]), und das Loch daneben auch:

```pycon
>>> unfinished_in(read('(let [n 3000000000\n      a (+ n _)]\n  n)'))
[(2, '_, erwartet: Float')]
```

An einem Port sagt ihn das `:out` der Island, am `:init` und am `send` ([[PORT-17]]); an einem Ausgang von `main` sagen ihn die anderen `send` ([[PORT-35]]):

```pycon
>>> unfinished_in(read('(defisland a :tick 60 :out [(n Int :init _)] (send _ -> n))\n(port a n)'))
[(1, '_, erwartet: Int'), (1, '_, erwartet: Int')]
>>> unfinished_in(read('(send _ -> p)\n(send 1.0 -> p)\n(port main p :init 0.0)'))
[(1, '_, erwartet: Float')]
```

Hinter `:resize` steht `:nearest` oder `:reset` ([[RASTER-78]]), auch durch einen Namen, und hinter `:size` im Kopf einer Island eine Größe ([[RASTER-67]]). Was hinter `:port` stehen muss, sagt noch keine Regel; dann kennt das Modell den Typ nicht:

```pycon
>>> unfinished_in(read('(let [s (prev s (fill (pixels 2 1) 0.0) :resize _)] s)'))
[(1, '_, erwartet: ein Wort im Text')]
>>> unfinished_in(read('(let [r _\n      s (prev s (fill (pixels 2 1) 0.0) :resize r)] s)'))
[(1, '_, erwartet: Keyword')]
>>> unfinished_in(read('(defisland a :tick 60 :size _ :out [(n Int :init 1)] (send 1 -> n))'))
[(1, '_, erwartet: eine Größe mit zwei Achsen')]
>>> unfinished_in(read('(OscIn o :port _ :out [(x Float :init 0.0)])\n(port o x)'))
[(1, '_, erwartet: was das Modell nicht kennt')]
>>> unfinished_in(read('(DmxOut b :universe 1 :in [(_ Float :at 1)])'))
[(1, '_, erwartet: was das Modell nicht kennt')]
```

Einem Eingang sagt ihn sein Eintrag, auch wenn er von `main` liest. Und wo etwas im Text stehen muss ([[HOLE-05]]), steht das dabei; verdeckt eine Bindung den Namen, ist es ein Aufruf wie jeder andere:

```pycon
>>> unfinished_in(read('(defisland a :tick 60 :in [(n Int :from main :init _)] :out [(m Int :init 0)] (send n -> m))'))
[(1, '_, erwartet: Int')]
>>> unfinished_in(read('(every _ (format _ (pulse-every 2 :phase _)))'))
[(1, '_, erwartet: Int im Text'), (1, '_, erwartet: String im Text'), (1, '_, erwartet: Int im Text')]
>>> unfinished_in(read('(let [every (fn [n x] x)]\n  (every _ 1))'))
[(2, '_, erwartet: ein beliebiger Typ')]
```

Zuerst kommen die Löcher in der Folge des Textes, dann ein `match` oder `xfade` mit den Fällen, die ihm fehlen ([[MATCH-06]], [[FADE-12]]):

```pycon
>>> p = '(defenum Licht (Hell) (Dunkel) (Aus))\n(defop hell [(l Licht)] -> Float (match l ((Hell) 1.0)))\n(+ (hell (Aus)) _)'
>>> unfinished_in(read(p))
[(3, '_, erwartet: Float'), (2, 'einem match fehlt (Dunkel), (Aus)')]
```

```fuga clean value=1.0,1.0 unfinished=2
(defenum Licht (Hell) (Dunkel))
(let [l (Hell)] (xfade l :time 1.0 ((Hell) 1.0)))
```

Eine Zeile mit zwei Löchern steht zweimal da, und ein Befund daneben ändert nichts:

```fuga finding=E-TYP-09@1 unfinished=1,1
(+ _ (if 1 2 _))
```

## Modell

```python
def unfinished_in(trees):
    """(line, what) for each hole of the program, with the type its place expects, and for each match and xfade that lacks
    a case. The types are computed anew with a type nothing has fixed at each hole; for the checker a hole has any type
    (TYPE-06)."""
    facts = gather(trees)
    facts.notes = notes_copy(typing(facts).facts.notes['untyped']) | {'expected': {}}
    typing(facts)
    out, bound = [], {u.path for u in facts.uses if u.binding is not None}
    for node in {n.path: n for n in facts.notes.get('holes', []) if not ways_beside(n.path, facts.top)}.values():
        call = tree_at(facts, node.path[:-1]) if len(node.path) > 1 else node
        at_head = is_call(call) and node is call.items[0] and (call.path in facts.notes['expected'] or not is_declaration(facts.top[node.path[0]]))
        typ = facts.notes['expected'].get(node.path[:-1] if at_head else node.path)
        if is_call(call) and is_name(call.items[0]) and call.items[0].path not in bound and node.path in unwritten(call):
            shown = f'{unwritten(call)[node.path]} im Text'
        elif node in head_sizes(facts):
            shown = 'eine Größe mit zwei Achsen'
        elif typ is None:                                 # no type is asked for there, as in a field of a declaration
            shown = 'was das Modell nicht kennt'
        else:
            shown = 'ein beliebiger Typ' if isinstance(resolved(typ), Var) or resolved(typ) == ANY else show_type(typ)
        out.append((node.line, f'_ am Kopf eines Aufrufs, für den Aufruf erwartet: {shown}' if at_head else f'_, erwartet: {shown}'))
    return out + [(node.line, f'einem {text_of(node.items[0])} fehlt {", ".join(cases)}') for node, cases in facts.notes.get('missing-cases', {}).values()
                  if not ways_beside(node.path, facts.top)]
```
