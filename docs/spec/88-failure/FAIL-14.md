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
    raise Missing(NoValue(*(v for f, v in e.fields)) if isinstance(e, Record) else NoValue(e))
```
