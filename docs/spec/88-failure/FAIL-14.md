---
type: rule
id: FAIL-14
title: "`raise`"
status: decided
decisions:
  - "[[ADR-0125]]"
---
# FAIL-14 `raise`

> `(raise e)` hat nie einen Wert. `e` ist ein `String`, dann scheitert es mit diesem Text, oder ein `Error`, dann reicht es ihn unverändert weiter.

Satz S6a zu P6 ([[ADR-0125]]). Der Text ist, was man im `Error` liest ([[FAIL-17]]):

```fuga clean value="leer"
(match (catch (if (< 1 2) (raise "leer") 1))
  ((Ok v) "ok")
  ((Err f) f.text))
```

Wer einen Fehler fängt und ihn doch nicht behandeln will, reicht ihn weiter. Dabei geht nichts verloren, auch nicht, ob am Anfang ein Loch stand:

```fuga clean value="at!"
(match (catch (match (catch (at! [1 2] 5)) ((Ok v) v) ((Err f) (raise f))))
  ((Ok v) "ok")
  ((Err f) f.text))
```

```fuga clean value=true unfinished=1
(match (catch (match (catch (+ 1 _)) ((Ok v) v) ((Err f) (raise f))))
  ((Ok v) false)
  ((Err f) f.unfinished))
```

`e` wird gerechnet wie jedes Argument. Fehlt ihm selbst der Wert, gilt dessen Fehler ([[FAIL-19]]):

```fuga clean value="at!"
(match (catch (+ 1 (raise (at! ["leer"] 5)))) ((Ok v) "ok") ((Err f) f.text))
```

## Modell

```python
library_calls('raise')
LIBRARY_MODULES['core'].add('raise')
LIBRARY_NAMES.append('raise')


@typer('raise')
def type_raise(node, t):
    """A raise fits every place (FAIL-16); behind it stands a text or an Error (FAIL-15)."""
    out = t.var(node.line, left='call')
    t.facts.notes.setdefault('raised', []).append(out)

    def typed(args):
        def check():
            whole = seen(args[0], t)
            if whole not in (STRING, ERROR, ANY):
                t.report('E-TYP-09', t.origin(node.items[1]).line, f'raise mit {show_type(whole)}; es nimmt einen String oder einen Error')
                t.give_up(whole, out)
        t.known(args[0], check)
        return out
    return library_typed('raise', node, t, 1, 1, typed)


@form('raise')
def eval_raise(node, env, run):
    (e,) = library_values(node, env, run)
    raise Missing(NoValue(*(v for f, v in e.fields)) if isinstance(e, Record) else NoValue(e, False))
```
