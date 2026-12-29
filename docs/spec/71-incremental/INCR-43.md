---
type: rule
id: INCR-43
title: "Eine Schleife im GPU-Körper ist feste Arbeit"
status: proposed
decisions:
  - "[[ADR-0199]]"
implementation: "`loops` hier, gefragt in `fixed_work` in [[INCR-15]]"
---
# INCR-43 Eine Schleife im GPU-Körper ist feste Arbeit

> Eine Schleife in einem GPU-Körper, deren Grenze beim Übersetzen feststeht, ist feste Arbeit, wenn sie nur Kleines rechnet.

Die Antwort auf die Karte vom 29.12.2026 ([[ADR-0199]], [[NR-255]]). Feste Arbeit ist auf der GPU klein ([[INCR-15]]). Welche Grenze eine Schleife dort braucht, sagt [[GPU-43]]: eine Zahl im Text, als Schrittzahl, hinter `:max` oder an `bounded`. Eine Liste, deren Länge der Text zeigt, hat ihre Grenze an dieser Länge ([[GPU-42]]). Ohne Grenze ist die Schleife ein Fehler, also ist in einem Programm ohne Befund jede Schleife in einem GPU-Körper feste Arbeit.

Ein Bild, das sich mit der Zeit bewegt, bekommt darum keinen Hinweis zu den Kosten ([[INCR-28]]), auch wenn es über eine Liste läuft, deren Länge wechselt. So schreibt man Ringe, Tropfen oder Funken:

```fuga clean value=2x1[7.5;22.5] size=2x1
(defop summe [(punkte (List Float)) (t Float)] -> (Texture Float)
  (generate (rel 1.0) (fn [p]
    (fold 0.0 (bounded punkte 8) (fn [s x] (+ s (* x (+ t p.uv.x))))))))
(summe (filter [10.0 0.0 20.0] (fn [x] (< 0.0 x))) (seconds now))
```

Ebenso hinter `:max`, wo erst der Lauf sagt, wie viele Schritte es werden. Im Korpus folgt `05-raymarch` so je Texel einem Strahl, mit höchstens 96 Schritten:

```fuga clean value=2x1[0.125;0.375] size=2x1
(let [n (+ 1 (round-int (seconds now)))]
  (generate (rel 1.0) (fn [p] (iterate p.uv.x n (fn [x i] (* x 0.5)) :max 8))))
```

```fuga clean value=2x1[1.0;1.5] size=2x1
(generate (rel 1.0) (fn [p]
  (+ (seconds now) (iterate-until p.uv.x (fn [x i] (* x 2.0)) (fn [x] (not (< x 1.0))) :max 8))))
```

Erst recht, wo der Text die Zahl selbst nennt, und an jeder Form, die über eine Liste läuft:

```fuga clean value=2x1[3.0;3.0] size=2x1
(generate (rel 1.0) (fn [p] (+ (seconds now) (float (count (range 3))))))
```

```fuga clean value=2x1[1.75;5.25] size=2x1
(let [xs [1.0 2.0 4.0]]
  (generate (rel 1.0) (fn [p]
    (* p.uv.x (sum (for-each [x xs] (+ x (seconds now))))))))
```

```fuga clean value=2x1[2.0;4.0] size=2x1
(let [xs [1.0 2.0 4.0]]
  (generate (rel 1.0) (fn [p]
    (match (find xs (fn [x] (< (+ (seconds now) (* 4.0 p.uv.x)) x)))
      ((Some x) x)
      (_ 0.0)))))
```

Auf der CPU ist derselbe `fold` nicht klein ([[INCR-17]]):

```fuga finding=W-KOSTEN-02@2 value=7.0
(let [xs [1.0 2.0 4.0] t (seconds now)]
  (fold 0.0 xs (fn [s x] (+ s (* x (+ t 1.0))))))
```

Eine Liste, die der Körper selbst anlegt, ist dort schon ein Fehler ([[GPU-29]]) und bekommt keinen Hinweis zu den Kosten daneben:

```fuga finding=E-GPU-04@2 size=2x1
(generate (rel 1.0) (fn [p]
  (let [xs [p.uv.x (seconds now)]] (sum xs))))
```

Rechnet die Schleife etwas, von dem das Modell nicht weiß, ob es klein ist, hält es an, hier an der Summe über einen Pool (Kasten `gpu-work` in [[71-incremental]]):

```fuga clean open=gpu-work size=2x1
(let [xs [1.0 2.0]
      ps (pool Float :capacity 4 :init (fn [i] 1.5))]
  (generate (rel 1.0) (fn [p]
    (fold (seconds now) xs (fn [s x] (+ s (sum ps)))))))
```

## Modell

```python
def loops(node, facts):
    """Does this form count steps or run over a list? In a GPU body its bound stands in the text, else it is a fault there
    (GPU-42, GPU-43)."""
    is_list = lambda e: getattr(final_type(e, typing(facts)), 'name', None) == 'List'
    return node.items[0].text in ('iterate', 'iterate-until') or any(map(is_list, (node, *node.items[1:])))
```
