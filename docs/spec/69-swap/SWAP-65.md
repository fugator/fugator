---
type: rule
id: SWAP-65
title: "Ein Pool wechselt den Ort"
status: proposed
source: "nd-abschluss.md, Abschnitt 1, E17 Regel 10"
---
# SWAP-65 Ein Pool wechselt den Ort

> Von CPU nach GPU wird hochgeladen, von GPU nach CPU beginnt der Pool neu; der Plan nennt es

Aus der Tabelle in Abschnitt 1, Zeile „E17 Regel 10“, zu W7. Den Plan, der es nennt, kennt das Modell nicht (Kasten `hints`). Den Ort eines Pools sagt `:domain`. Streicht der Swap `:domain :cpu`, liegt der Pool danach auf der GPU, mit allem, was er hält:

```fuga clean value=<1|_|_|_>,<1|1|_|_>,gpu<1|1|1|_>,gpu<1|1|1|1>
(let [ps (append (prev ps (pool Int :capacity 4 :domain :cpu)) [1])]
  ps)
;; === swap 2
(let [ps (append (prev ps (pool Int :capacity 4)) [1])]
  ps)
```

Umgekehrt beginnt er mit seinem Startwert. Auf der GPU war er flüchtig ([[SWAP-58]]), darum braucht das keine Bestätigung:

```fuga clean value=gpu<1|_|_|_>,gpu<1|1|_|_>,<1|_|_|_>,<1|1|_|_>
(let [ps (append (prev ps (pool Int :capacity 4)) [1])]
  ps)
;; === swap 2
(let [ps (append (prev ps (pool Int :capacity 4 :domain :cpu)) [1])]
  ps)
```

Der Zustand der Elemente liegt, wo der Pool liegt ([[SWAP-58]]), und geht mit ihm. Der Zähler jedes Platzes wird mit hochgeladen, zurück beginnt er neu:

```fuga clean value=<1|1>,<2|2>,gpu<3|3>,gpu<4|4>,<1|1>,<2|2> size=2x1
(for-each [p (pool Int :capacity 2 :domain :cpu :init (fn [i] i))]
  (let [n (+ (prev n 0) 1)] n))
;; === swap 2
(for-each [p (pool Int :capacity 2 :init (fn [i] i))]
  (let [n (+ (prev n 0) 1)] n))
;; === swap 4
(for-each [p (pool Int :capacity 2 :domain :cpu :init (fn [i] i))]
  (let [n (+ (prev n 0) 1)] n))
```

Mit dem Ort darf sich die Kapazität ändern ([[SWAP-28]]):

```fuga clean value=<1|_>,<1|1>,gpu<1|1|1|_>
(let [ps (append (prev ps (pool Int :capacity 2 :domain :cpu)) [1])]
  ps)
;; === swap 2
(let [ps (append (prev ps (pool Int :capacity 4)) [1])]
  ps)
```

Sagt erst der Tick, welcher von zwei Pools in der Zelle liegt, und lag vor dem Swap nur einer auf der GPU, weiß das Modell nicht, wohin er gehört (Kasten `gpu-state`):

```fuga clean open=gpu-state ticks=4
(let [t (+ (prev t 0) 1)
      ps (prev ps (pool Int :capacity 2))]
  t)
;; === swap 2
(let [t (+ (prev t 0) 1)
      ps (prev ps (if (< t 9) (pool Int :capacity 2) (pool Int :capacity 2 :domain :cpu)))]
  t)
```

Ändert der Swap daran nichts, bleibt der Pool, wo er ist, mit dem Wert aus dem ersten Tick:

```fuga clean value=gpu<1|1>,gpu<1|1>,gpu<1|1>
(let [t (+ (prev t 0) 1)
      ps (prev ps (if (< t 9) (pool Int :capacity 2 :init (fn [i] t)) (pool Int :capacity 2 :domain :cpu)))]
  ps)
;; === swap 2
(let [t (+ (prev t 0) 1)
      ps (prev ps (if (< t 9) (pool Int :capacity 2 :init (fn [i] t)) (pool Int :capacity 2 :domain :cpu)))]
  ps)
```

Ein `readback` liest einen Pool auf der GPU ([[GPU-71]]). Was es gesehen hat, bleibt deshalb auch dann, wenn das Programm daneben einen Pool auf der CPU hat:

```fuga finding=W-HINWEIS-11@3,W-HINWEIS-11@7 value=[0],[1|2],[2|3],[3|4]
(let [t (+ (prev t 0) 1)
      w (pool Int :capacity 2 :domain :cpu)]
  (readback (pool Int :capacity 2 :init (fn [i] (+ i t))) [0]))
;; === swap 2
(let [t (+ (prev t 0) 1)
      w (pool Int :capacity 2 :domain :cpu)]
  (readback (pool Int :capacity 2 :init (fn [i] (+ i t))) [0]))
```

Schreibt die neue Fassung dem Pool weniger Plätze, fallen die übrigen weg ([[SWAP-31]]), auch bei dem, was noch unterwegs ist:

```fuga finding=W-HINWEIS-11@2,W-HINWEIS-11@5 value=[0],[1|2|3],[2|3],[3|4]
(let [t (+ (prev t 0) 1)]
  (readback (pool Int :capacity 3 :init (fn [i] (+ i t))) [0]))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (readback (pool Int :capacity 2 :init (fn [i] (+ i t))) [0]))
```

Das ist zugleich die einzige Art, den Ort zu wechseln: „Die Domäne eines Pools wechselt nur durch `:domain`.“

## Modell

`cpu` in `Written` sagt, wo ein `pool` seinen Pool anlegt ([[SWAP-28]]), `within_gpu_body` dasselbe für die Zellen in seinen Elementen ([[SWAP-58]]).

```python
def where_it_lies(value, line, old, new):
    """A pool of a cell on the side where the pools of B that it may come from lie (written_pool)."""
    here, there = ({x.cpu for x in pools} for pools in (old, new))
    if not isinstance(value, Pool) or here == there:
        return value
    if len(there) > 1:
        raise Unspecified('gpu-state', f'ob der Pool in Zeile {line} nach dem Swap auf der GPU liegt')
    return replace(value, gpu=not all(there))


def leaves_gpu(cell, there, value, p):
    """Does a pool on the GPU, or a cell in one of its elements, lie on the CPU in B? Then nothing takes it over."""
    if isinstance(value, Pool):
        return value.gpu and all(written_pool(*x, p.b).cpu for x in cell_sources(there, p.b, True))
    return within_gpu_body(cell[0], p.a) and not within_gpu_body(there[0], p.b)
```
