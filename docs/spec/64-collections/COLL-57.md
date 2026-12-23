---
type: rule
id: COLL-57
title: "Warnung ohne :key, wenn die Länge nicht feststeht"
status: decided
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

Wann eine Länge beim Übersetzen feststeht, sagt der Text nicht ([[NR-54]]). Das Modell kennt sie, wo der Text sie hinschreibt (`fixed_length` in [[64-collections]]), und hält sonst an, wo der Körper Zustand hat. Hier hat die Liste im ersten Tick ein Element und danach zwei; das Dokument gab dafür `W-ZUSTAND-02`:

```fuga clean open=NR-54
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (< t 1) [5] [5 6])] (prev x 0)))
```

Hier wechselt die Länge von Tick zu Tick; sie steht also unter jeder Antwort auf [[NR-54]] nicht fest, und die Warnung käme unter jeder. Sehen kann das Modell den Wechsel aber erst beim Rechnen, und die Warnung gibt der Prüfer, der nur den Text liest. Welche Längen er ohne Lauf kennt, sagt nach der zweiten Antwort erst die Liste dessen, was der Compiler ausrechnet. Darum hält das Modell an, wo der Text die Länge nicht hinschreibt, und `W-ZUSTAND-02` zeigt es erst, wenn [[NR-54]] beantwortet ist.

Ohne Zustand im Körper gibt es keine Warnung:

```fuga clean value=[10],[10|12]
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (< t 1) [5] [5 6])] (* x 2)))
```

Zustand im Körper ist, was [[ADR-0042]] Z1 so nennt. Ein `prev` über einem Ausdruck ohne Namen hat seinen Kontext am Ort des `prev` ([[PREV-02]]) und ist eine Zelle im Körper, ebenso der gehaltene Wert eines `every-when` und `(entered?)` in einem eigenen Zweig; an allen dreien hält das Modell an derselben Frage an:

```fuga finding=W-ZUSTAND-03@2 open=NR-54
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (< t 1) [5] [5 6])] (prev (* x 2) 0)))
```

```fuga clean open=NR-54
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (< t 1) [5] [5 6])] (every-when true x)))
```

```fuga clean open=NR-54
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (< t 1) [5] [5 6])] (if (< x 6) (not (entered?)) false)))
```

Ein `prev` auf einen Namen von außerhalb liest dessen Zelle und ist kein Zustand im Körper, so wie ein `fn` `prev` auf äußere Namen lesen darf ([[FN-02]]):

```fuga clean value=[4],[5|6],[6|7],[7|8]
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (< t 1) [5] [5 6])] (+ x (prev t -1))))
```

Ein Operator mit Zustand im Körper ist Zustand dort ([[DEFOP-19]]), und das Modell hält an [[NR-54]] an. Außerhalb des Körpers zählt er nicht:

```fuga clean open=NR-54
(defop zaehle [] -> Int (let [n (+ (prev n 0) 1)] n))
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (< t 1) [5] [5 6])] (+ x (zaehle))))
```

```fuga clean value=[5],[10|12],[15|18],[20|24]
(defop zaehle [] -> Int (let [n (+ (prev n 0) 1)] n))
(let [t (zaehle)]
  (for-each [x (if (< t 2) [5] [5 6])] (* x t)))
```

Wann die Länge beim Übersetzen feststeht, ist offen ([[NR-54]]); das Modell hält an, wo der Text die Länge nicht hinschreibt (das Beispiel kam mit [[ADR-0080]] von [[EACH-25]]):

```fuga clean open=NR-54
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
        if ':key' in options or None not in [fixed_length(c, facts) for name, c in pairs]:
            continue
        if kinds_in(node, facts)[0] in ('pool', 'gpu-pool') or not has_state(node, facts):
            continue
        with place(facts):
            known(node, kinds_in(node, facts), facts)
            open_question('NR-54', f'die Länge der Sammlung des for-each in Zeile {node.line}')
    return []
```
