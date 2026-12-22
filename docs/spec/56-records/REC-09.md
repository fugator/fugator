---
type: rule
id: REC-09
title: "with"
status: decided
decisions:
  - "[[ADR-0063]]"
---
# REC-09 with

> `(with r :feld wert …)` ist der Wert des Records `r` mit neuen Werten für die genannten Felder.

N8 zu P4 ([[ADR-0063]]). `kern.md` 1.3 führt `with` unter den eingebauten Operatoren, mit K13: „Record-Update: `(with p :pos … :age …)` statt den ganzen Record neu zu bauen.“ `e` ist `d` mit einem neuen `x`, `d` bleibt, wie es war; der Wert ist 2.5:

```fuga clean value=2.5
(defrecord Dot (id Int) (x Float))
(let [d (Dot :id 1 :x 0.5)
      e (with d :x 2.0)]
  (+ d.x e.x))
```

Ein Feld, das `with` nicht nennt, behält seinen Wert; der Wert ist 1:

```fuga clean value=1
(defrecord Dot (id Int) (x Float))
(let [d (Dot :id 1 :x 0.5)
      e (with d :x 2.0)]
  e.id)
```

Nennt `with` mehrere Felder, bekommt jedes seinen Wert, wie im Satz `(with p :pos … :age …)`; der Wert ist 2:

```fuga clean value=2
(defrecord Dot (id Int) (x Float))
(let [d (Dot :id 1 :x 0.5)
      e (with d :x 1.5 :id 2)]
  e.id)
```

Der neue Wert hat den Typ des Felds ([[TYPE-05]]):

```fuga finding=E-TYP-09@3
(defrecord Dot (id Int) (x Float))
(let [d (Dot :id 1 :x 0.5)]
  (with d :x true))
```

Einen Wert auf der GPU sieht der Prüfer nicht (Kasten `raster-signatures` in [[67-rasters]]), und das Modell hält beim Rechnen an:

```fuga clean open=raster-signatures
(with (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0) :x 2.0)
```

## Modell

```python
@form('with')
def eval_with(node, env, run):
    r = evaluate(node.items[1], env, run)
    one_kind('with', (r,), ('Record',))
    new = {k.text[1:]: evaluate(v, env, run) for k, v in zip(node.items[2::2], node.items[3::2])}
    for check in BUILDING:
        check(r.name, new.values(), node)
    return Record(r.name, tuple((f, new.get(f, v)) for f, v in r.fields))
```
