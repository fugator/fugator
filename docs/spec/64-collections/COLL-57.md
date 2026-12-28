---
type: rule
id: COLL-57
title: "Warnung ohne :key, wenn die Länge nicht feststeht"
status: decided
diagnostic: W-ZUSTAND-02
decisions:
  - "[[ADR-0052]]"
---
# COLL-57 Warnung ohne `:key`, wenn die Länge nicht feststeht

> `check` warnt mit `W-ZUSTAND-02`, wenn der Körper Zustand hat und die Länge der Sammlung beim Übersetzen nicht feststeht; bei `(range 8)` nicht (G08), über einen Pool auch nicht, weil dort der Platz gilt.

Der zweite Satz von Z2 ([[ADR-0052]], Karte zu Z2). Ohne `:key` ist der Index der Schlüssel ([[EACH-26]]); ändert sich die Länge, rutscht der Zustand zu einem anderen Element. Bei `(range 8)` steht die Länge fest, und es gibt keine Warnung:

```fuga clean value=[0|0|0|0|0|0|0|0],[0|1|2|3|4|5|6|7]
(for-each [i (range 8)] (prev i 0))
```

Über einen Pool gilt der Platz:

```fuga clean value=<0|_|_>,<1|0|_>,<1|1|0>
(let [ps (append (prev ps (pool Int :capacity 3 :domain :cpu)) [1])]
  (for-each [p ps] (prev p 0)))
```

Ebenso über einen Pool auf der GPU:

```fuga clean value=gpu<0|_|_>,gpu<1|0|_>,gpu<1|1|0>
(let [ps (append (prev ps (pool Int :capacity 3)) [1])]
  (for-each [p ps] (prev p 0)))
```

Eine Länge steht fest, wenn der Text sie hinschreibt ([[COLL-66]]), und nach einem `for-each` über Sammlungen mit fester Länge ([[COLL-67]]), sonst nicht ([[COLL-68]]). Hier hat die Liste im ersten Tick ein Element und danach zwei:

```fuga finding=W-ZUSTAND-02@2 value=[0],[5|0],[5|6]
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (< t 1) [5] [5 6])] (prev x 0)))
```

Ohne Zustand im Körper gibt es keine Warnung:

```fuga clean value=[10],[10|12]
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (< t 1) [5] [5 6])] (* x 2)))
```

Zustand im Körper ist, was [[ADR-0042]] Z1 so nennt. Ein `prev` über einem Ausdruck ohne Namen hat seinen Kontext am Ort des `prev` ([[PREV-02]]) und ist eine Zelle im Körper, ebenso der gehaltene Wert eines `every-when` und `(entered?)` in einem eigenen Zweig; bei allen dreien warnt `check`:

```fuga finding=W-ZUSTAND-02@2,W-ZUSTAND-03@2 value=[0],[10|0],[10|12]
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (< t 1) [5] [5 6])] (prev (* x 2) 0)))
```

```fuga finding=W-ZUSTAND-02@2 value=[5],[5|6]
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (< t 1) [5] [5 6])] (every-when true x)))
```

```fuga finding=W-ZUSTAND-02@2 value=[false],[true|false]
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (< t 1) [5] [5 6])] (if (< x 6) (not (entered?)) false)))
```

Ein `prev` auf einen Namen von außerhalb liest dessen Zelle und ist kein Zustand im Körper, so wie ein `fn` `prev` auf äußere Namen lesen darf ([[FN-02]]):

```fuga clean value=[4],[5|6],[6|7],[7|8]
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (< t 1) [5] [5 6])] (+ x (prev t -1))))
```

Ein Operator mit Zustand im Körper ist Zustand dort ([[DEFOP-19]]). Außerhalb des Körpers zählt er nicht:

```fuga finding=W-ZUSTAND-02@3 value=[6],[7|7],[8|8]
(defop zaehle [] -> Int (let [n (+ (prev n 0) 1)] n))
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (< t 1) [5] [5 6])] (+ x (zaehle))))
```

```fuga clean value=[5],[10|12],[15|18],[20|24]
(defop zaehle [] -> Int (let [n (+ (prev n 0) 1)] n))
(let [t (zaehle)]
  (for-each [x (if (< t 2) [5] [5 6])] (* x t)))
```

Ein `audio` im Körper zählt ebenso, denn seine Stimme hängt am Element ([[MEDIA-09]]).

Ohne `:key` hängt der Zähler am Index (das Beispiel kam mit [[ADR-0080]] von [[EACH-25]]):

```fuga finding=W-ZUSTAND-02@2 value=[5],[10|7],[15|14]
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (< t 1) [5] [5 7])]
    (let [n (+ (prev n 0) x)] n)))
```

## Modell

```python
@rule('COLL-57')
def index_with_state(facts):
    for node in facts.notes.get('for-eachs', []):
        pairs, options, body = each_parts(node)
        if ':key' in options or None not in [fixed_length(c, facts, unknown=math.inf) for name, c in pairs] or not lasts_per_element(node, facts):
            continue
        with place(facts):
            kind, typ = known(node, kinds_in(node, facts), facts)[0], resolved(typing(facts).types.get(pairs[0][1].path, ANY))
            if typ != ANY and (kind in ('list', 'seq') or shows_events(pairs[0][1], facts)):      # beside a hole it may be a pool (FIND-17)
                what = 'Zustand' if has_state(node, facts) else 'ein Klang'                            # MEDIA-09
                yield Finding('W-ZUSTAND-02', node.line, f'{what} im Körper, und die Länge der Sammlung steht nicht fest; ohne :key hängt er am Index')
```
