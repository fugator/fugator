---
type: rule
id: FAIL-16
title: "Der Typ von `raise`"
status: decided
decisions:
  - "[[ADR-0125]]"
---
# FAIL-16 Der Typ von `raise`

> `(raise e)` hat den Typ, den seine Stelle erwartet; legt nichts ihn fest, ist es `E-TYP-01`.

Satz W4 ([[ADR-0125]]). „Passt an jede Stelle“ (NE3 Punkt 1) heißt also nicht, dass der Typ offen bleiben darf. Das darf nur ein Loch, denn ein Loch heißt „fehlt noch“ ([[TYPE-13]]):

```fuga clean value=1
(if (< 1 2) 1 (raise "x"))
```

```fuga finding=E-TYP-01@1
(raise "x")
```

```fuga finding=E-TYP-01@1
(let [x (raise "x")] 1)
```

```fuga clean value=1 unfinished=1
(let [x _] 1)
```

Neben einer Zahl erwarten die Rechenzeichen eine Zahl dieses Typs oder einen Vektor aus solchen Zahlen; sagt nichts anderes, welches von beiden, ist es die Zahl. Neben einem Vektor passt beides, und nichts entscheidet:

```fuga finding=W-HINWEIS-30@1 value=2 effects=1->q
(let [x (+ 0 (raise "kaputt"))]
  (send x -> p)
  (send 1 -> q)
  2)
```

```fuga finding=E-TYP-01@1
(+ (raise "x") (vec2 1.0 2.0))
```

Neben einem Raster und einem Wert auf der GPU ist es eine Zahl für jedes Texel ([[RASTER-31]]):

```fuga clean value=_ size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (+ (raise "x") (mean a :else 0.0)))
```

Auch in einem Startwert, der seinen Typ allein sagt ([[PREV-07]]); was daneben im Programm offen ist, sagt er nicht mit:

```fuga finding=W-HINWEIS-30@1 value=1,2
(let [n (+ (prev n (if (< 1 2) 0 (+ 0 (raise "x")))) 1)] n)
```

```fuga finding=W-HINWEIS-30@1 value=1,1
(hold-when true 1 :init (+ 0 (raise "x")))
```

```fuga finding=W-HINWEIS-30@3 value=_
(let [a (raise "x")
      b (+ 1 a)
      c (+ (prev c (+ 0 (raise "y"))) 1)]
  (+ a 0.5))
```

Nur das `raise` nimmt den Typ der Zahl an; was sonst offen ist, bleibt es ([[TYPE-13]]):

```fuga finding=E-TYP-01@1
(let [a (+ 1 (at! [] 0))
      b (+ 1 (raise "x"))]
  b)
```

Neben einem Loch weiß noch niemand, welchen Typ die Stelle erwartet; das ist kein Fehler ([[TYPE-35]]):

```fuga clean value=_ unfinished=1
(+ _ (raise "x"))
```

```fuga clean value=_ unfinished=1
(= (raise "x") _)
```

```fuga clean value=_ unfinished=1
(max _ (raise "x"))
```

Auch in einem Startwert, denn dort legt vielleicht das Loch den Typ fest. Hier passt ein `(ivec2 3 4)`:

```fuga finding=W-HINWEIS-30@1 value=_ unfinished=1
(let [n (prev n (+ 0 (if true _ (raise "x"))))]
  (= n (ivec2 1 2)))
```

## Modell

```python
def raised_beside(t, types, waits, free):
    """Beside a number, + and the like take a number or a vector of such numbers; of a raise there, where nothing else fixes
    its type, they expect the number."""
    raised = [resolved(r) for r in t.facts.notes.get('raised', [])]
    raised += [resolved(r.texel) for r in raised if isinstance(r, Var) and r.texel]      # beside a raster it is one of its texels
    for args, out in waits:
        known = [a for a in args if numeric(seen(a, t))]
        for a in args:
            if known and any(resolved(a) is r for r in raised) and plain(resolved(a)) and resolved(a) not in free:
                unify(known[0], a, t.trail)
                waiting(t)


FAILING.append(raised_beside)
```
