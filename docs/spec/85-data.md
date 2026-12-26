---
type: chapter
title: "Bibliothek, Teil 2: Paare, Maps und Listen"
status: draft
date: 2026-12-22
needs:
  - "[[59-interfaces]]"
  - "[[70-modules]]"
  - "[[71-incremental]]"
  - "[[73-library]]"
  - "[[75-identity]]"
  - "[[76-camera]]"
  - "[[77-draw]]"
  - "[[82-text]]"
---
# Bibliothek, Teil 2: Paare, Maps und Listen

Das Kapitel bringt aus dem Paket „Text und Daten“ ([[ADR-0112]]) die Paare, die Maps, die übrigen Operatoren an Listen und die beiden Namen, die eine Kurve lesen. Text steht in [[82-text]]; was `derive`, `Eq`, `Ord`, `Hash` und `Lerp` angeht, in [[59-interfaces]]. Was für alle Operatoren des Pakets gilt, in welchem Modul sie liegen, dass sie umgebungsfrei und deterministisch sind und welche in einem GPU-Körper gehen, sagen [[TEXT-01]] bis [[TEXT-05]].

Ein Name dieses Kapitels ist ein Name wie die aus [[73-library]]: Bindet ein `let` oder ein Parameter ihn, ist der Aufruf der Aufruf ihres Werts ([[LET-08]]); nimmt er eine andere Zahl von Argumenten, als seine Regel sagt, ist es `E-AUFRUF-01` ([[DEFOP-34]]). Wo eine Liste erwartet wird und etwas anderes steht, ist es `E-TYP-07` ([[COLL-61]]). Was über eine Liste, eine Map oder eine Kurve läuft oder eine Liste baut, ist nicht klein ([[INCR-17]]), und was eine Liste baut, legt in einem GPU-Körper etwas an ([[GPU-29]]). `at`, `get`, `pair` und `is-none` nehmen nur, was schon da ist. Der `fn` von `sort-by` und `group-by` bekommt die Elemente der Liste, und mit ihnen kommt ihre Rate in seinen Körper ([[INCR-28]]):

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@1,W-KOSTEN-02@3,W-KOSTEN-02@3 value=[1|0]
(sort-by [1 (round-int (seconds now))]
  (fn [x]
    (count [x])))
```

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@1,W-KOSTEN-02@3,W-KOSTEN-02@3
(group-by [1 (round-int (seconds now))]
  (fn [x]
    (count [x])))
```

```pycon
>>> report('(let [xs (range 3)] (count (reverse xs)))')
L S S S  (range 3)
L S S S  (count (reverse xs))
L S S S  (reverse xs)
>>> report('(let [xs (range 3)] (at xs 1))')
L S S S  (range 3)
```

```python
OVER = ('entries', 'keys', 'values', 'put', 'remove', 'from-entries', 'group-by', 'sort-by', 'sort', 'reverse', 'drop', 'set-at',
        'contains?', 'distinct', 'points', 'length-of')
LOOPS.extend(OVER)
OVER_COLLECTION.extend(OVER)
HANDED.update({'group-by': ((0,),), 'sort-by': ((0,),)})    # the key of each comes from an element of the list (INCR-28)
MADE.extend(('entries', 'keys', 'values', 'put', 'remove', 'from-entries', 'group-by', 'sort-by', 'sort', 'reverse', 'drop', 'set-at',
             'distinct', 'split', 'chars'))

A_T, B_T, K_T, V_T = Con('a'), Con('b'), Con('k'), Con('v')    # type variables of the signatures below, beside T


def data_signature(name, params, result, where=()):
    """The signature of a name of this package with the type variables its parameters name; where: the interfaces they
    need, as :where writes them (IFACE-03). A call is typed like one of list_signature (73-library)."""
    LIST_CALLS[name] = Signature(name, params, {}, result, {v.name: v for p in params for v in type_variables(p)}, list(where))
    library_calls(name)
    TYPERS[name] = typed_list_call


def data_values(head, node, env, run):
    """The arguments of a call of a name of this package. Events are one where it takes a list (COLL-74); what it does with
    them as an element, a key or a value, no sentence says."""
    return [v if p.name == 'List' else no_events(v, f'{head} in Zeile {node.line}')
            for p, v in zip(LIST_CALLS[head].positional, library_values(node, env, run))]


def map_value(pairs):
    """The map of these pairs (key, value): a dict keeps the first place and the last value of a key (DATA-11)."""
    return MapValue(tuple(dict(pairs).items()))


def pair_of(a, b):
    return Con('Pair', (a, b))


def map_of(k, v):
    return Con('Map', (k, v))
```

## Paare

![[DATA-01]]

![[DATA-02]]

![[DATA-03]]

## Ein Paar zerlegen

![[DATA-04]]

![[DATA-05]]

![[DATA-06]]

![[DATA-45]]

![[NR-120]]

In einer Kette setzt `|>` die Sammlung des Binders ein, der keine hat ([[DEFOP-31]]); ein Paar zerlegt der `for-each` auch neben ihm, und `:key` kennt beide Namen. Ausgeschrieben steht hier `(for-each [[c d] [(pair 7 8)] x [(pair 5 6)] :key c] …)`:

```fuga finding=W-HINWEIS-01@1 value=[20]
(|> [(pair 5 6)] (for-each [[c d] [(pair 7 8)] x :key c] (+ c d x.first)))
```

```fuga finding=W-HINWEIS-01@1 value=[7]
(|> [(pair 7 8)] (for-each [[c _] :key c] c))
```

Ohne Kette steht hinter jedem Binder seine Sammlung, auch wenn sie ein Vektor aus zwei Namen ist:

```fuga finding=W-HINWEIS-01@2 value=[5|5]
(let [p (pair 1 2) q (pair 3 4)]
  (for-each [[a b] [p q] [c d] [q p] :key a] (+ b c)))
```

## Was ein Paar kann

![[DATA-07]]

Sagt erst der Aufruf eines `fn`, was in dem Paar steht, fragt der Prüfer noch einmal, sobald er es weiß: Eine Liste hat kein `Hash`, und ein Enum mit Payload hat es nur nach `derive` ([[IFACE-25]]):

```fuga finding=E-TYP-09@1
(let [f (fn [x] (hash (pair x 1)))] (f [2]))
```

```fuga finding=E-TYP-09@2
(defenum E (A) (B Int))
(let [f (fn [x] (hash-float (pair 1 (pair x 1))))] (f (B 3)))
```

```fuga finding=E-TYP-09@1
(let [f (fn [x] (id-of (pair x 1)))] (f [2]))
```

```fuga clean value=true
(let [f (fn [x] (hash (pair x 1)))] (= (f 2) (hash 2 1)))
```

In einem GPU-Körper zählt ein Wert auf der GPU auch als Teil eines Paars wie sein Texel ([[GPU-79]]), ausgeschrieben, hinter einem `fn` und auch, wenn das ganze Paar von außen kommt; auf der obersten Ebene nicht:

```fuga clean value=2x1[0.9058013558387756;0.9058013558387756] size=2x1
(let [s (sum (generate (pixels 2 1) (fn [p] 1.0)))]
  (generate (rel 1.0) (fn [p] (hash-float (pair s 1)))))
```

```fuga clean value=2x1[0.9058013558387756;0.9058013558387756] size=2x1
(let [f (fn [s] (generate (rel 1.0) (fn [p] (hash-float (pair s 1)))))]
  (f (sum (generate (pixels 2 1) (fn [p] 1.0)))))
```

```fuga clean value=2x1[0.9058013558387756;0.9058013558387756] size=2x1
(let [q (pair (sum (generate (pixels 2 1) (fn [p] 1.0))) 1)]
  (generate (rel 1.0) (fn [p] (hash-float q))))
```

```fuga clean value=2x1[0.9058013558387756;0.9058013558387756] size=2x1
(let [f (fn [q] (generate (rel 1.0) (fn [p] (hash-float q.second))))]
  (f (pair 2 (pair (sum (generate (pixels 2 1) (fn [p] 1.0))) 1))))
```

```fuga finding=E-TYP-09@2 size=2x1
(let [s (sum (generate (pixels 2 1) (fn [p] 1.0)))]
  (hash-float (pair s 1)))
```

```fuga finding=E-TYP-09@2 size=2x1
(let [f (fn [q] (hash-float q))]
  (f (pair (sum (generate (pixels 2 1) (fn [p] 1.0))) 1)))
```

Ebenso vergleicht ihn dort `=`, `<` und was aus ihnen kommt ([[DATA-07]]), auch wo das andere Paar keinen Wert der GPU trägt:

```fuga clean value=2x1[1.0;0.0] size=2x1
(let [s (sum (generate (pixels 2 1) (fn [p] 1.0)))]
  (generate (rel 1.0) (fn [p] (if (= (pair s p.px.x) (pair 2.0 0)) 1.0 0.0))))
```

```fuga clean value=2x1[1.0;0.0] size=2x1
(let [s (sum (generate (pixels 2 1) (fn [p] 1.0)))
      q (pair s 0)]
  (generate (rel 1.0) (fn [p] (if (<= (pair s p.px.x) q) 1.0 0.0))))
```

```fuga finding=E-TYP-12@2 size=2x1
(let [s (sum (generate (pixels 2 1) (fn [p] 1.0)))]
  (= (pair s 1) (pair s 1)))
```

```fuga finding=E-TYP-12@2 size=2x1
(let [s (sum (generate (pixels 2 1) (fn [p] 1.0)))]
  (< (pair s 1) (pair s 1)))
```

Verlangt ein Operator mit `:where` ein Interface, hat das Paar dort die Instanz des Paars aus den Texeln:

```fuga clean value=2x1[0.9058013558387756;0.9058013558387756] size=2x1
(defop f [(x t)] -> Float :where [(Hash t)] (hash-float x))
(let [s (sum (generate (pixels 2 1) (fn [p] 1.0)))]
  (generate (rel 1.0) (fn [p] (f (pair s 1)))))
```

```fuga finding=E-TYP-12@3 size=2x1
(defop f [(x t)] -> Float :where [(Hash t)] (hash-float x))
(let [s (sum (generate (pixels 2 1) (fn [p] 1.0)))]
  (f (pair s 1)))
```

Ein Wert auf der GPU bleibt auch als Teil eines Paars oder einer Map dort, wenn `main` ihn sendet ([[RASTER-93]]):

```pycon
>>> [show_effect(e) for e in run_ticks(read('(let [r (generate (vox 2 1 1) (fn [p] 1.0))] (send (pair (sum r) 1) -> p))'), 1)[0][1]]
['(pair gpu[2.0] 1)->p']
>>> [show_effect(e) for e in run_ticks(read('(send {1 (pool Int :capacity 2)} -> p)'), 1)[0][1]]
['{1 gpu<_|_>}->p']
```

## Maps

![[DATA-08]]

![[DATA-09]]

![[DATA-10]]

![[DATA-11]]

![[DATA-12]]

![[DATA-13]]

![[DATA-14]]

![[DATA-17]]

![[DATA-18]]

![[DATA-41]]

![[DATA-42]]

![[DATA-43]]

![[DATA-44]]

![[DATA-15]]

![[DATA-16]]

![[DATA-19]]

## Listen ordnen

![[DATA-20]]

![[DATA-21]]

![[DATA-22]]

![[DATA-23]]

![[DATA-24]]

![[DATA-25]]

## Der Platz in einer Liste

![[DATA-26]]

![[DATA-27]]

![[DATA-28]]

![[DATA-29]]

![[DATA-47]]

![[DATA-30]]

![[DATA-31]]

![[DATA-32]]

## In einer Liste suchen

![[DATA-33]]

![[DATA-34]]

![[DATA-35]]

![[DATA-36]]

## Gleiche Listen

![[DATA-37]]

![[DATA-38]]

![[DATA-46]]

![[NR-123]]

## Kurven lesen

![[DATA-39]]

![[DATA-40]]

## Was durch einen Port kommt

Was für Texte gilt, gilt auch hier ([[82-text]]): Ein Wert aus einem `port` hat den Typ des Ports ([[PORT-17]]).

```fuga clean value=20,30
(defisland a :tick 120 :out [(n Int :init 1)] (send 2 -> n))
(or-else (at [10 20 30] (port a n)) 0)
```

```fuga finding=E-TYP-09@2
(defisland a :tick 120 :out [(n Float :init 1.0)] (send 2.0 -> n))
(at [10 20 30] (port a n) :edge :wrap)
```

```fuga finding=E-TYP-09@2
(defisland a :tick 120 :out [(n Int :init 1)] (send 2 -> n))
(entries (port a n))
```

```fuga finding=E-TYP-09@2
(defisland a :tick 120 :out [(n Int :init 1)] (send 2 -> n))
(is-none (port a n))
```

```fuga finding=E-TYP-09@2
(defisland a :tick 120 :out [(n Int :init 1)] (send 2 -> n))
(points (port a n))
```

```fuga finding=E-TYP-09@2
(defisland a :tick 120 :out [(n Int :init 1)] (send 2 -> n))
(from-entries [(port a n)])
```

Ein Schlüssel ist er nur, wenn er einer sein kann ([[DATA-08]]) und zu den anderen der Map passt; neben einem `Float` sind auch `1` und `2` welche ([[NUM-08]]):

```fuga clean value="eins","zwei"
(defisland a :tick 120 :out [(n Int :init 1)] (send 2 -> n))
(or-else (get {1 "eins" 2 "zwei"} (port a n)) "")
```

```fuga finding=E-TYP-02@2
(defisland a :tick 120 :out [(n Float :init 1.0)] (send 2.0 -> n))
{(port a n) 1}
```

```fuga finding=E-TYP-02@2
(defisland a :tick 120 :out [(n Float :init 1.0)] (send 2.0 -> n))
(get {1 "eins" 2 "zwei"} (port a n))
```

```fuga finding=E-TYP-09@2
(defisland a :tick 120 :out [(n String :init "x")] (send "y" -> n))
(remove {1 "eins"} (port a n))
```

```fuga finding=E-TYP-09@2
(defisland a :tick 120 :out [(n String :init "x")] (send "y" -> n))
(put {1 "eins"} (port a n) "zwei")
```

```fuga finding=E-TYP-02@2
(defisland a :tick 120 :out [(n Bool :init false)] (send true -> n))
(group-by [1 2] (fn [x] (port a n)))
```

Auch Paare und Maps gehen durch einen Port; ob ein Wert dort den Typ des Ports hat, sagt für sie `HOLDS` ([[PORT-17]]):

```fuga clean value=1,2
(defisland a :tick 120 :out [(m (Map String Int) :init {"a" 1})] (send {"a" 2} -> m))
(or-else (get (port a m) "a") 0)
```

```fuga clean value=1,2
(defisland a :tick 120 :out [(q (Pair String Int) :init (pair "a" 1))] (send (pair "a" 2) -> q))
(let [x (port a q)] x.second)
```

```python
HOLDS.update({'Map': lambda value, args, holds: isinstance(value, MapValue) and
                                                every_of(holds(part, typ) for entry in value.entries for part, typ in zip(entry, args)),
              'Pair': lambda value, args, holds: isinstance(value, PairValue) and
                                                 every_of(map(holds, (value.first, value.second), args))})
```

Schickt das Drehbuch einen Wert, der den Typ nicht hat, hält das Modell an wie bei einer Liste ([[PORT-17]]):

```fuga clean open=signatures ticks=2
(defisland a :tick 60 :in [(m (Map String Int) :init {"a" 1})] :out [(n Int :init 0)]
  (send (or-else (get m "a") 0) -> n))
(port a n)
;; @ 1 a m {"a" "b"}
```

```fuga clean open=signatures ticks=2
(defisland a :tick 60 :in [(m (Map String Int) :init {"a" 1})] :out [(n Int :init 0)]
  (send (or-else (get m "a") 0) -> n))
(port a n)
;; @ 1 a m {1 2}
```

```fuga clean open=signatures ticks=2
(defisland a :tick 60 :in [(q (Pair String Int) :init (pair "a" 1))] :out [(n Int :init 0)]
  (send q.second -> n))
(port a n)
;; @ 1 a q (pair "a" "b")
```

```fuga clean open=signatures ticks=2
(defisland a :tick 60 :in [(q (Pair String Int) :init (pair "a" 1))] :out [(n Int :init 0)]
  (send q.second -> n))
(port a n)
;; @ 1 a q (pair 1 2)
```

```fuga clean open=signatures ticks=2
(defisland a :tick 60 :in [(q (Pair String Int) :init (pair "a" 1))] :out [(n Int :init 0)]
  (send q.second -> n))
(port a n)
;; @ 1 a q 7
```

```fuga clean open=signatures ticks=2
(defisland a :tick 60 :in [(m (Map String Int) :init {"a" 1})] :out [(n Int :init 0)]
  (send (or-else (get m "a") 0) -> n))
(port a n)
;; @ 1 a m 7
```

Wo ein Operator dieses Kapitels eine Liste nimmt, nimmt er auch Events ([[COLL-74]]):

```fuga clean value=[],[2|2]
(defisland a :tick 120 :out [(n (Events Int))] (send 2 -> n))
(reverse (port a n))
```

```fuga clean value=0,2
(defisland a :tick 120 :out [(n (Events Int))] (send 2 -> n))
(or-else (at (port a n) 0) 0)
```

Was er mit Events als Teil eines Paars oder als Wert einer Map tut, sagt kein Satz; dort hält das Modell am Kasten `signatures` in [[20-expressions]] an:

```fuga clean open=signatures
(defisland a :tick 120 :out [(n (Events Int))] (send 2 -> n))
(let [q (pair (port a n) 1)] q.second)
```

```fuga clean open=signatures
(defisland a :tick 120 :out [(n (Events Int))] (send 2 -> n))
(pair (port a n) 1)
```

## Kleine Programme

Die kleinen Programme des Treibers bekommen aus diesem Kapitel keinen Baustein: Ihre Ausdrücke sind `Int` und `Bool`, und wie eine Liste an `:key`, `prev` und `for-each` steht, führen sie schon mit den Sammlungen vor ([[64-collections]]).
