---
type: rule
id: FADE-27
title: "Ein Zweig ist ein Kontext"
status: decided
decisions:
  - "[[ADR-0070]]"
---
# FADE-27 Ein Zweig ist ein Kontext

> Ein Zweig von `xfade` ist ein Kontext für `(entered?)`.

Z4 ([[ADR-0070]]), aus [[ENTER-02]] mit der Umschreibung auf ein `if` pro Zweig ([[FADE-15]]). `s` ist `(A)` in den Ticks 1 und 2, `(B)` in 3 und 4 und danach wieder `(A)`; `(entered?)` im Zweig von `(A)` ist im ersten und im fünften Tick wahr:

```fuga clean value=1.0,0.0,0.0,0.0,1.0,0.0
(defenum Seite (A) (B))
(let [t (+ (prev t 0) 1)
      s (if (< t 3) (A) (if (< t 5) (B) (A)))]
  (xfade s ((A) (if (entered?) 1.0 0.0)) ((B) 0.0)))
```

Darum ist ein Zweig von `xfade` auch ein eigener Zweig: `(entered?)` in einem Zweig eines `xfade` im Startwert eines `prev` ist `E-REIN-05` ([[ENTER-09]]), und in einem `fn` `E-REIN-01` ([[FN-18]]):

```fuga finding=E-REIN-05@2
(defenum Seite (A) (B))
(let [x (prev x (xfade (A) ((A) (if (entered?) 1.0 0.0)) ((B) 0.0)))]
  x)
```

```fuga finding=E-REIN-01@2
(defenum Seite (A) (B))
(let [f (fn [s] (xfade s ((A) (if (entered?) 1.0 0.0)) ((B) 0.0)))]
  (f (A)))
```

Im ersten Argument liest `(entered?)` den Kontext des `xfade` selbst, und im Startwert ist das kein eigener Zweig:

```fuga clean value=1.0,1.0
(defenum Seite (A) (B))
(let [x (prev x (xfade (if (entered?) (A) (B)) ((A) 1.0) ((B) 0.0)))]
  x)
```

## Modell

Welche Zweige laufen, sagt das `xfade` jeder Funktion in `BRANCHING` ([[63-transitions]]); dem Prüfer sagt es, welche Teile seine Zweige sind (`BRANCHES` in [[ENTER-09]]).

```python
def fade_branches(node, k, facts):
    """Is item k of this call a branch of an xfade the scanner read?"""
    return any(n is node for n in facts.notes.get('xfades', [])) and any(b is node.items[k] for b in xfade_parts(node)[2])


BRANCHES.append(fade_branches)
```
