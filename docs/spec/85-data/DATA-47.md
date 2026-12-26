---
type: rule
id: DATA-47
title: "Die Wörter hinter einer Angabe"
status: proposed
diagnostic: E-TYP-09
decisions:
  - "[[ADR-0150]]"
---
# DATA-47 Die Wörter hinter einer Angabe

> Hinter `:edge` an `texel` und `sample` steht `:clamp`, `:wrap`, `:zero` oder `:mirror`, hinter `:filter` an `sample` `:nearest`, hinter `:domain` `:cpu` oder `:gpu`, hinter `:overflow` `:ring` und hinter `:read` `:latest`, `:interpolated` oder `:all`; alles andere ist dort `E-TYP-09`.

Satz K10 ([[ADR-0150]]). Welche Wörter es gibt, sagten schon andere Regeln: [[RASTER-42]] bis [[RASTER-46]] für den Rand, [[RASTER-61]] für den Filter, [[GPU-03]] für `:domain`, [[COLL-26]] für `:overflow` und [[PORT-03]] für `:read`. Neu ist, dass ein anderes ein Fehler ist wie an `at` ([[DATA-29]]); der Befund nennt, was dort stehen kann. Das Wort steht im Text des Aufrufs: Ein Name, eine Zahl und ein `if` sind keines davon.

```fuga finding=E-TYP-09@2 size=2x1
(let [b (generate (rel 1.0) (fn [p] 1.0))]
  (sample b (vec2 0.5 0.5) :edge :spiegel))
```

```fuga clean value=gpu[1.0] size=2x1
(let [b (generate (rel 1.0) (fn [p] 1.0))]
  (sample b (vec2 0.5 0.5) :edge :mirror))
```

```fuga finding=E-TYP-09@2 size=2x1
(let [b (generate (rel 1.0) (fn [p] 1.0))]
  (sample b (vec2 0.5 0.5) :filter :linear))
```

```fuga finding=E-TYP-09@2,E-TYP-09@3 size=2x1
(let [b (generate (rel 1.0) (fn [p] 1.0)) rand :wrap]
  [(texel b (ivec2 0 0) :edge rand)
   (texel b (ivec2 0 0) :edge 1)])
```

```fuga finding=E-TYP-09@1
(count (pool Int :capacity 2 :domain :cpu :overflow :drop))
```

```fuga finding=E-TYP-09@1
(count (pool Int :capacity 2 :domain :disk))
```

```fuga finding=E-TYP-09@1
(count (pool Int :capacity 2 :domain (if true :cpu :gpu)))
```

Hinter `:read` steht es an einem Leser, am Eintrag einer Island und an `control`:

```fuga finding=E-TYP-09@2
(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(port a n :read :manchmal)
```

```fuga finding=E-TYP-09@2
(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(defisland b :tick 60 :in [(n Int :from a :read 3)] :out [(m Int :init 0)] (send n -> m))
(port b m)
```

```fuga finding=E-TYP-09@2
(Control c :default 0.5)
(control c :read :oft)
```

Was in einem solchen Ausdruck selbst falsch ist, meldet der Prüfer auch:

```fuga finding=E-TYP-07@2,E-TYP-09@2 size=2x1
(let [b (generate (rel 1.0) (fn [p] 1.0))]
  (sample b (vec2 0.5 0.5) :edge (first 5)))
```

Hat ein Name dort schon einen Befund, bekommt er keinen zweiten ([[TYPE-36]]), auch an `at`:

```fuga finding=E-NAME-01@1
(let [x (at [10 20 30] 1 :edge rand) rand :wrap] x)
```

Ein Loch dort kann noch eines der Wörter werden, auch an `at`. Das Wort steht im Text wie die Zahl, der Text und der Typ aus [[HOLE-05]], also ist auch hier der ganze Aufruf unfertig:

```fuga clean value=_ size=2x1 unfinished=2
(let [b (generate (rel 1.0) (fn [p] 1.0))]
  (sample b (vec2 0.5 0.5) :edge _))
```

```fuga clean value=_ size=2x1 unfinished=2
(let [b (generate (rel 1.0) (fn [p] 1.0))]
  (sample b (vec2 0.5 0.5) :filter _))
```

```fuga clean value=_ size=2x1 unfinished=2
(let [b (generate (rel 1.0) (fn [p] 1.0))]
  (texel b (ivec2 0 0) :edge _))
```

```fuga clean value=_ effects=- unfinished=1
(at [10 20 30] (do (send 1 -> p) 1) :edge _)
```

```fuga clean value=_ effects=- unfinished=1
(count (pool Int :capacity (do (send 1 -> p) 2) :domain _))
```

```fuga clean value=_ effects=- unfinished=1
(count (pool Int :capacity (do (send 1 -> p) 2) :domain :cpu :overflow _))
```

```fuga clean value=_ unfinished=2
(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(port a n :read _)
```

Eine Angabe, die der Operator nicht hat, meldet nur [[DEFOP-34]]:

```fuga finding=E-AUFRUF-01@1
(count [1] :domain 3)
```

## Modell

Ein `:read` an einem Eingang mit Events ist schon nach [[PORT-21]] `E-FORM-03`.

```python
def words_behind(facts):
    """Each option that takes a word, with what stands behind it and the words it may be."""
    for head, word, words in (('texel', ':edge', tuple(EDGES)), ('sample', ':edge', tuple(EDGES)), ('sample', ':filter', (':nearest',)),
                                ('pool', ':domain', (':cpu', ':gpu')), ('pool', ':overflow', (':ring',))):
        for node in facts.notes.get(head if head != 'pool' else 'operations', []):
            if node.items[0].text == head:
                yield word, call_parts(node)[1].get(word), words
    reads = [read_parts(node, 2)[1] for node in facts.notes.get('port-reads', [])]
    reads += [read_parts(node, 1)[1] for node in facts.notes.get('control-reads', [])]
    reads += [e.options for node in facts.notes.get('islands', []) for e in entries(island_head(node), ':in')]
    for pairs in reads:
        yield ':read', next((value for key, value in pairs if key.text == ':read'), None), (':latest', ':interpolated', ':all')


@rule('DATA-47')
def words_of_options(facts):
    for word, given, words in words_behind(facts):
        if given is not None and (no_word_of(words, given, facts) or is_blank(given) and given not in facts.notes.get('holes', [])):    # in the head of an island none is a hole (HOLE-01)
            yield Finding('E-TYP-09', given.line, f'{word} {text_of(given)}; dort steht {" oder ".join(words)}')


IN_TEXT.setdefault('pool', {}).update({':domain': 'ein Wort', ':overflow': 'ein Wort'})
IN_TEXT |= {'port': {':read': 'ein Wort'}, 'control': {':read': 'ein Wort'}, 'at': {':edge': 'ein Wort'}, 'texel': {':edge': 'ein Wort'}, 'sample': {':edge': 'ein Wort', ':filter': 'ein Wort'}}
```
