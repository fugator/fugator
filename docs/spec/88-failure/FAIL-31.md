---
type: rule
id: FAIL-31
title: "`or-else` über einem `Result`"
status: decided
decisions:
  - "[[ADR-0125]]"
---
# FAIL-31 `or-else` über einem `Result`

> `(or-else r x)` ist über einem `Result` der Wert in `(Ok v)` und sonst `x`; `x` wird immer gerechnet.

Satz S9a zu P9 ([[ADR-0125]]); über einer `Option` sagt es [[LIB-45]]. Dass ein Name über zwei Typen geht, ist eine Ausnahme der Sprache wie bei den Rechenzeichen (W5):

```fuga clean value=0
(or-else (catch (at! [1 2] 5)) 0)
```

```fuga clean value=2
(or-else (catch (at! [1 2] 1)) 0)
```

```fuga clean value=1
(or-else (Some 1) 0)
```

Weil `x` immer gerechnet wird, hat `or-else` keinen Wert, wo `x` keinen hat. Gemeint ist dann ein `match`:

```fuga clean value=_
(or-else (catch (at! [1] 0)) (raise "x"))
```

Welcher der beiden Typen gemeint ist, sagt das erste Argument oder eine andere Stelle; sagt es keine, ist es `E-TYP-01` ([[TYPE-13]]):

```fuga finding=E-TYP-09@1
(or-else 1 0)
```

Steht an der ersten Stelle ein Loch, kann es beides werden. Steht es an der zweiten, sagt die erste, was dort erwartet wird, und welchen Typ das Ganze hat ([[TYPE-34]]):

```fuga clean value=_ unfinished=1
(or-else _ (None))
```

```fuga finding=E-TYP-09@1 unfinished=1
(+ 1 (or-else (Some "a") _))
```

Passt die erste nicht, ist das ein Befund, auch wo die zweite schon einen hat:

```fuga finding=E-TYP-09@1,E-TYP-07@2
(or-else 1
  (filter 1 (fn [x] true)))
```

```fuga finding=E-AUFRUF-01@1
(or-else (Some 1))
```

## Modell

```python
def over_either(head, of_option, of_a_result):
    """The type of a call whose first argument is an Option or a Result: once its type is known, it says which."""
    def typed_over_either(node, t):
        if misfit(of_option, node.items[1:]) is not None:
            return call_with(of_option, node, t)
        args, out = [(a, type_of(a, t)) for a in node.items[1:]], t.var(node.line, left=WAITS)
        t.facts.notes.setdefault('follows', []).append(([got for a, got in args], out))    # what a hole here leaves open (TYPE-35)
        t.facts.notes.setdefault('taken-apart', []).append(args[0][1])

        def check():
            if seen(args[0][1], t) == ANY and any_of([got for a, got in args], t):
                return t.becomes(ANY, out, node)          # a hole there may be either
            t.given.update({a.path: got for a, got in args})
            sig = of_a_result if of_result(seen(args[0][1], t), t) else of_option
            t.becomes(call_with(sig, node, t), out, node)
            for a, got in args:
                del t.given[a.path]
        t.known(args[0][1], check)
        return out
    library_calls(head)
    TYPERS[head] = typed_over_either


over_either('or-else', OR_ELSE, Signature('or-else', [result_type(R_T, E_T), R_T], {}, R_T, {'r': R_T, 'e': E_T}))


@form('or-else')
def eval_or_else_either(node, env, run):
    r, x = library_values(node, env, run)
    return r.payload[0] if r.name in ('Some', 'Ok') else x
```
