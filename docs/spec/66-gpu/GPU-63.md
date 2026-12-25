---
type: rule
id: GPU-63
title: "Zustand über einer Seq im GPU-Körper"
status: decided
diagnostic: E-GPU-15
decisions:
  - "[[ADR-0058]]"
---
# GPU-63 Zustand über einer Seq im GPU-Körper

> Zustand im Körper eines `for-each` über eine `Seq` ist in einem GPU-Körper `E-GPU-15`.

Folgerung Z9 ([[ADR-0058]]); [[COLL-07]] sagt: „Zustand im Körper hängt am Index und geht nur auf der CPU.“ Das Beispiel zu Z9, mit `ps` einem Pool auf der GPU:

```fuga finding=E-GPU-15@3
(let [ps (pool Float :capacity 2 :init (fn [i] 1.0))]
  (for-each [t ps]
    (fold 0 (for-each [i (range 4)] (let [n (+ (prev n 0) 1)] n)) (fn [s x] (+ s x)))))
```

Ohne Zustand im Körper geht derselbe `for-each` über eine `Seq` auch im GPU-Körper:

```fuga clean value=gpu<4|4>,gpu<4|4>
(let [ps (pool Float :capacity 2 :init (fn [i] 1.0))]
  (for-each [t ps]
    (fold 0 (for-each [i (range 4)] 1) (fn [s x] (+ s x)))))
```

Über einen Pool mit `:domain :cpu` ist es erlaubt:

```fuga clean value=<4|4>,<8|8>
(let [ps (pool Float :capacity 2 :domain :cpu :init (fn [i] 1.0))]
  (for-each [t ps]
    (fold 0 (for-each [i (range 4)] (let [n (+ (prev n 0) 1)] n)) (fn [s x] (+ s x)))))
```

Kommt die `Seq` an einem Parameter an, steht der Fehler am Aufruf ([[COLL-69]]); über einen Pool auf der CPU ist derselbe Aufruf erlaubt. Dazu kommt die Warnung, dass am Parameter keine feste Länge steht ([[COLL-57]]):

```fuga finding=E-GPU-15@4,W-ZUSTAND-02@2
(defop zaehle [(xs (List Int))] -> Int
  (fold 0 (for-each [i xs] (let [n (+ (prev n 0) 1)] n)) (fn [s x] (+ s x))))
(let [ps (pool Float :capacity 2 :init (fn [i] 1.0))]
  (for-each [t ps] (zaehle (range 4))))
```

Es zählt nur der Aufruf im GPU-Körper. Der Aufruf auf der CPU in derselben Zeile übergibt hier die `Seq`, der im GPU-Körper eine Liste; die liest er ohne `bounded`, und das ist `E-GPU-04` ([[GPU-41]]):

```fuga finding=E-GPU-04@3,W-ZUSTAND-02@2
(defop zaehle [(xs (List Int))] -> Int
  (fold 0 (for-each [i xs] (let [n (+ (prev n 0) 1)] n)) (fn [s x] (+ s x))))
(let [xs [1 2] c (zaehle (range 2)) ps (pool Float :capacity 2 :init (fn [i] 1.0))] (for-each [t ps] (+ (zaehle xs) c)))
```

Außerhalb eines GPU-Körpers fragt die Regel nicht, ob der Körper Zustand hat; dort ist `(entered?)` im Körper wahr, wenn der Index neu ist ([[EACH-14]]):

```fuga clean value=[true],[false]
(for-each [x (range 1)] (entered?))
```

## Modell

```python
@rule('GPU-63')
def state_over_a_seq_on_the_gpu(facts):
    bodies = gpu_bodies(facts)
    for node in facts.notes.get('for-eachs', []):
        reached = [line for body, line in bodies if lies_in(node.path, body)]
        lines = set()
        for name, collection in each_parts(node)[0] if reached and has_state(node, facts) else []:
            with place(facts):
                ways = seq_ways(collection, facts)
                lines |= set(seq_lines(collection, node.line, facts)) if None in reached else set()
                lines |= {entry(way, facts).line for way in ways if entry(way, facts) is not None}
        for line in sorted(lines - {None}):
            yield Finding('E-GPU-15', line, 'Zustand im Körper eines for-each über eine Seq geht nur auf der CPU')
```
