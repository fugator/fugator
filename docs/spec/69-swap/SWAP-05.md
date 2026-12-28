---
type: rule
id: SWAP-05
title: "Erst der unveränderte Aufruf, dann die Reihenfolge"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "Schritt 3b"
---
# SWAP-05 Erst der unveränderte Aufruf, dann die Reihenfolge

> (b) Unterscheidet sie nur eine Nummer (mehrere gleiche an einer Bindung, oder Aufrufe ohne Bindung): erst über den unveränderten Aufruf, Wert-Literale nicht mitgezählt, dann über die Reihenfolge der übrigen.

Aus Schritt 3b ([[ADR-0074]], Satz N36). Z7, *Zwei Aufrufe ohne Bindung*: Fassung B vertauscht die Aufrufe. Literale zählen nicht, also unterscheidet der Aufruf die beiden nicht, und es zählt die Reihenfolge: Der erste Aufruf in B bekommt die Zelle des ersten in A. Weil `+` die Summe nicht ändert, sieht man es hier nicht:

```fuga clean value=11,22,33,44,55,66
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(+ (schritte 1) (schritte 10))
;; === swap 3
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(+ (schritte 10) (schritte 1))
```

Mit `-` sieht man es: Der erste Aufruf `(schritte 10)` hält nach dem Swap die 3 des ersten in A und zählt von dort in Schritten von 10, der zweite die 30:

```fuga clean value=-9,-18,-27,-18,-9,0
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(- (schritte 1) (schritte 10))
;; === swap 3
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(- (schritte 10) (schritte 1))
```

Unterscheidet ein Name die Aufrufe, findet jeder seinen unveränderten Aufruf wieder, auch in anderer Reihenfolge: `(schritte k)` hält 30, `(schritte 1)` hält 3:

```fuga clean value=9,18,27,-36,-45,-54
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(let [k 10]
  (- (schritte k) (schritte 1)))
;; === swap 3
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(let [k 10]
  (- (schritte 1) (schritte k)))
```

Erst danach gilt die Reihenfolge, unter denen, die übrig sind: `(schritte k)` findet seinen Aufruf, `(schritte 1)` und `(schritte 2)` sehen gleich aus, und der erste übrige in B bekommt die Zelle des ersten übrigen in A:

```fuga clean value=979,1958,2937,3906,4869,5832
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(let [k 1000]
  (- (schritte k) (+ (schritte 1) (* 10 (schritte 2)))))
;; === swap 3
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(let [k 1000]
  (- (+ (schritte 3) (schritte k)) (* 10 (schritte 4))))
```

Wert-Literale sind Zahlen, Bools und Strings, die keine Struktur sind ([[SWAP-24]], [[SWAP-27]]). Hier unterscheidet jeden Aufruf ein anderer Name, und jeder findet seinen wieder, obwohl Fassung B die Reihenfolge umkehrt und Literale jeder Art ändert:

```fuga clean value=-1910,-3820,-5730,-300074,-300124,-300174
(defop s [(d Int) (an Bool) (w String)] -> Int
  (let [n (+ (prev n 0) (if an d 0))] n))
(let [k 100 b true v "a"]
  (- (s k true "a") (+ (* 10 (s 1 b "a")) (* 1000 (s 2 true v)))))
;; === swap 3
(defop s [(d Int) (an Bool) (w String)] -> Int
  (let [n (+ (prev n 0) (if an d 0))] n))
(let [k 100 b true v "a"]
  (- (s 3 false v) (+ (* 10 (s 5 b "c")) (* 1000 (s k false "c")))))
```

Ändert Fassung B beide Literale, sehen beide Aufrufe gleich aus, und es gilt die Reihenfolge. Die erste Instanz zählt von 1 weiter, die zweite von 10:

```fuga clean value=11,22,33,46,59,72
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(+ (schritte 1) (schritte 10))
;; === swap 3
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(+ (schritte 2) (schritte 11))
```

Sehen mehrere Aufrufe gleich aus, ordnet sie zuerst die Reihenfolge unter ihnen, dann kommen die übrigen. Fassung B stellt `(schritte k)` vor die beiden; es beginnt neu, und sie zählen weiter ([[ADR-0108]]):

```fuga clean value=-9,-18,-27,-44,-55,-66
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(- (schritte 1) (schritte 10))
;; === swap 3
(defop schritte [(d Int)] -> Int
  (let [n (+ (prev n 0) d)] n))
(let [k 0]
  (- (schritte k) (+ (schritte 1) (schritte 10))))
```

Die Kapazität eines Pools ist kein Wert-Literal, sondern Struktur ([[SWAP-26]]). `(teile 2)` und `(teile 5)` unterscheidet also ihr Literal, und jeder findet seinen unveränderten Aufruf und damit den Pool mit seiner Kapazität:

```fuga clean value=0,0,-1,2,3
(defrecord Teil (x Int))
(defop teile [(n Int)] -> Int
  (let [ps (append (prev ps (pool Teil :capacity n :domain :cpu)) [(Teil :x 1)])] (count ps)))
(- (teile 2) (teile 5))
;; === swap 3
(defrecord Teil (x Int))
(defop teile [(n Int)] -> Int
  (let [ps (append (prev ps (pool Teil :capacity n :domain :cpu)) [(Teil :x 1)])] (count ps)))
(- (teile 5) (teile 2))
```

Ein Aufruf, der Zeichen für Zeichen derselbe ist, ist unverändert, auch wenn der Swap den Körper des Operators ändert und dort aus dem Wert eine Schrittzahl wird:

```fuga clean value=-9,-18,-27,36,45,54
(defop zaehl [(n Int) (d Int)] -> Int (let [s (+ (prev s 0) (* d n))] s))
(let [k 1 j 10] (- (zaehl 1 k) (zaehl 1 j)))
;; === swap 3
(defop zaehl [(n Int) (d Int)] -> Int (let [s (+ (prev s 0) (* d (count (range n))))] s))
(let [k 1 j 10] (- (zaehl 1 j) (zaehl 1 k)))
```

Ebenso, wenn der Swap den Typ des Parameters ändert und die 1 damit ein `Float` ist:

```fuga clean value=9,18,27,-36,-45,-54
(defop zaehl [(d Int) (x Int)] -> Int (let [n (+ (prev n 0) d)] n))
(let [k 10 j 1] (- (zaehl k 1) (zaehl j 1)))
;; === swap 3
(defop zaehl [(d Int) (x Float)] -> Int (let [n (+ (prev n 0) d)] n))
(let [k 10 j 1] (- (zaehl j 1) (zaehl k 1)))
```

Zwei Aufrufe, von denen einer `pi` schreibt und der andere `x/pi`, sind verschiedene, wo `pi` ein eigener Name ist ([[MOD-21]]); auch hier findet jeder seinen, obwohl der Swap sie vertauscht:

```fuga clean value=[5.0|3.1415927410125732],[10.0|6.2831854820251465],[9.42477798461914|15.0],[12.566370964050293|20.0]
(use core :as x)
(let [pi 5.0]
  [(let [b (+ (prev b 0.0) pi)] b) (let [b (+ (prev b 0.0) x/pi)] b)])
;; === swap 2
(use core :as x)
(let [pi 5.0]
  [(let [b (+ (prev b 0.0) x/pi)] b) (let [b (+ (prev b 0.0) pi)] b)])
```

Ein Loch ist kein Literal, also ist die Form mit `_` hier eine andere als die beiden davor. Unverändert ist nur die mit 10 und 1, und die Zahlen neben dem Loch sind im Lauf `Int` ([[TYPE-39]]) wie zuvor:

```fuga clean value=[10|0],[1|0],[0|1],[0|1] unfinished=5
(let [n (+ (prev n 0) 1)]
  (list (if (< 0 n) (if (entered?) 10 1) 0) (if (< 5 n) (if (entered?) 20 2) 0)))
;; === swap 2
(let [n (+ (prev n 0) 1)]
  (list (if (< 5 n) (if (entered?) 20 _) 0) (if (< 0 n) (if (entered?) 10 1) 0)))
```

Ändert sich der Operator zugleich, und ein anderes Modul enthält jetzt eine Kopie von dem, was er war ([[SWAP-04]]), findet der Swap seine Aufrufe ebenso am Text, 6 und 30:

```fuga clean value=[10|1],[20|3],[30|6],[26|80],[51|130]
(module haupt)
(use a)
(let [t (+ (prev t 0) 1)]
  [(zaehler 10) (zaehler t)])
;; ---
(module a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; === swap 3
(module haupt)
(use a)
(use b :as y)
(let [t (+ (prev t 0) 1)]
  [(zaehler t) (zaehler 10)])
;; ---
(module a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (* 5 s))] n))
;; ---
(module b)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
```

Zieht zugleich um, was im Aufruf steht, bleibt der Aufruf unverändert. `mal` steht in Fassung B in `b`, und die beiden halten 12 und 60:

```fuga clean value=[20|2],[40|6],[60|12],[52|160],[102|260]
(module haupt)
(use a)
(let [t (+ (prev t 0) 1)]
  [(zaehler (mal 10)) (zaehler (mal t))])
;; ---
(module a)
(defop mal [(x Int)] -> Int (* 2 x))
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
;; === swap 3
(module haupt)
(use a)
(use b)
(use c :as y)
(let [t (+ (prev t 0) 1)]
  [(zaehler (mal t)) (zaehler (mal 10))])
;; ---
(module a)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) (* 5 s))] n))
;; ---
(module b)
(defop mal [(x Int)] -> Int (* 2 x))
;; ---
(module c)
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
```

## Modell

`assigned` führt die Schritte einer Zuordnung aus, für Instanzen ([[SWAP-04]]) wie für Formen ([[SWAP-19]]): In jedem Schritt findet, was auf beiden Seiten denselben Schlüssel hat, einander, der Reihe nach oder nur, wo es auf jeder Seite genau eines ist. `by_text` gibt die Schritte für das, was sonst nur eine Nummer unterscheidet: erst der unveränderte Aufruf, dann die Reihenfolge, beides zuerst unter dem, was in derselben Form steht ([[SWAP-20]]). `texts_of` sagt, welche Aufrufe unverändert sind. Zwei Literale vergleicht es, wo sie am selben Platz zweier Formen stehen, die bis auf ihre Literale gleich sind. Ist an diesem Platz nicht klar, ob sie zählen, gibt es eine Lesart für jede Möglichkeit, und `mated` ordnet nur zu, wo alle Lesarten dasselbe ergeben.

```python
import itertools


@dataclass(frozen=True)
class Filled:
    """A literal in a form a swap compares: in which version, where it stands, its text, its type, and whether it is of
    structure: 2, of a value: 0, or whether the model cannot tell: 1 (SWAP-24)."""
    version: int
    path: tuple
    text: str
    type: str
    sure: int


def parted(node):
    """A form with a gap for each literal, and the literals."""
    if isinstance(node, Seq):
        parts = [parted(n) for n in node.items]
        return (node.open, tuple(form for form, _ in parts)), [x for _, xs in parts for x in xs]
    return ('', [node]) if is_literal(node) else (ending(node.text) or as_code(node), [])     # SWAP-53


def texts_of(xs, ys, p, hints):
    """The text of each form as the swap compares it, with the names of these hints, as a number, the same for the same text: a literal of structure
    counts, of one of a value only the type (SWAP-27). Literals at the same place of forms that are alike but for literals
    count all or none: all if they are of structure in one version (SWAP-54). Where that is not clear, since some of one
    version are and others are not, their types differ or the model cannot tell, there is a text for each way to count
    them."""
    parts, places, group, ways = {}, {}, {}, {}
    for version, (zs, side) in enumerate(((xs, p.a), (ys, p.b))):
        read = p.reads(side, hints)                      # with the names that hints give (SWAP-46)
        for z in zs:
            form, literals = parted(read(z[1].node))
            parts[z] = form, [Filled(version, n.path, n.text, side.types.get(n.path),
                                     2 if n.path in side.fixed else int(n.path in side.unclear)) for n in literals]
    for z, (form, literals) in parts.items():
        if max(sum(z[0] == q[0] for q in zs) for zs in (xs, ys)) > 1:       # else its text tells nothing apart
            for k, x in enumerate(literals):
                places.setdefault((form, k), []).append(x)
    for alike in places.values():
        one = frozenset(q for x in alike for q in group.get(x, (x,)))
        group.update(dict.fromkeys(one, one))
    for one in group.values():
        texts, types, sure = {x.text for x in one}, {x.type for x in one}, {x.sure for x in one}
        by_version = {}
        for x in one:
            by_version.setdefault(x.version, set()).add(x.sure)
        if len(texts) == 1 or {2} in by_version.values():
            ways[one] = [None]                           # the same, whatever it is, or of structure in one version
        elif len(types) == 1 and sure == {0}:
            ways[one] = [*sure]
        else:
            ways[one] = [None, *sure]
    texts = set()
    for above in (dict(zip(ways, way)) for way in itertools.product(*ways.values())):       # which count: None is all
        found = [(form, tuple(x in group and (x.text if above[group[x]] is None or x.sure > above[group[x]] else x.type) for x in literals))
                 for form, literals in parts.values()]
        texts.add(tuple(found.index(text) for text in found))
    return [dict(zip(parts, text)) for text in sorted(texts)]


def assigned(xs, ys, steps):
    """Pairs of A and B: in each step, what has the same key on both sides, in order; under `one` only where each side has
    exactly one with this key. A key may ask for the pairs found before, so after new pairs the first step comes again;
    a key that is false pairs nothing."""
    pairs, step = {}, 0
    while step < len(steps):
        key, one = steps[step]
        old = [(key(x, pairs), x) for x in xs if x not in pairs]
        new = [(key(y, pairs), y) for y in ys if y not in pairs.values()]
        before = len(pairs)
        for k in {k for k, x in old if k}:
            ca, cb = ([z for q, z in zs if q == k] for zs in (old, new))
            if not one or len(ca) == len(cb) == 1:
                pairs.update(zip(ca, cb))
        step = 0 if len(pairs) > before else step + 1
    return pairs


def by_text(around, text):
    """The steps for what only a number would tell apart: first what lies in the same form, which `around` gives as B has
    it (SWAP-20), unchanged and then in order; then what is left, unchanged and then in order."""
    return [(lambda x, pairs: (x[0], around(x, pairs), text(x)), False),
            (lambda x, pairs: (x[0], around(x, pairs)), False),
            (lambda x, pairs: (x[0], text(x)), False),
            (lambda x, pairs: x[0], False)]


def mated(p, xs, ys, around, more=(), hints=None):
    """The pairs by text, then by the steps in `more`; where there are several ways to compare the texts, all must give
    the same pairs."""
    texts = texts_of(xs, ys, p, hints or p.hints)
    pairs = assigned(xs, ys, by_text(around, texts[0].get) + list(more))
    if any(pairs != assigned(xs, ys, by_text(around, text.get) + list(more)) for text in texts[1:]):
        not_modelled('structure', 'ob ein Literal Struktur ist, von dem die Zuordnung abhängt')
    return pairs
```
