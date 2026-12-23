---
type: rule
id: FAIL-27
title: "`Result`"
status: decided
decisions:
  - "[[ADR-0125]]"
---
# FAIL-27 `Result`

> `Result` ist ein eingebautes Enum mit den Fällen `(Ok v)` und `(Err e)`; `(Result T E)` nennt die Typen von `v` und `e`, und `(Result T)` heißt `(Result T Error)`.

## Modell

```python
RESULT = 'Result'
WITH_ONE_TYPE.append(RESULT)
WITH_TWO_TYPES.append(RESULT)
LEFT_OUT[RESULT] = ERROR
IN_NO_MODULE.extend([RESULT, 'Ok', 'Err'])
library_calls('Ok', 'Err')


def result_type(v, e):
    return Con(RESULT, (v, e))


def of_result(typ, t):
    """The types of the payloads of a Result by its cases; None for another type."""
    return {'Ok': [typ.args[0]], 'Err': [typ.args[1]]} if isinstance(typ, Con) and typ.name == RESULT else None


@typer('Ok', 'Err')
def type_result_case(node, t):
    head, args = node.items[0].text, [type_of(a, t) for a in node.items[1:]]
    if len(args) != 1 or is_keyword(node.items[1]):
        t.report('E-AUFRUF-02', node.line, f'{head} hat 1 Teil im Payload, nach Position')
        t.give_up(*args)
        return ANY
    other = t.var(node.line, left='empty')
    return result_type(args[0], other) if head == 'Ok' else result_type(other, args[0])


@form('Ok')
def eval_ok(node, env, run):
    return Case('Ok', tuple(library_values(node, env, run)))


@form('Err')
def eval_err(node, env, run):
    return Case('Err', tuple(library_values(node, env, run)))


def result_pattern(node, t):
    v, e = t.var(node.line), t.var(node.line)
    return result_type(v, e), [v if node.items[0].text == 'Ok' else e]


for case in ('Ok', 'Err'):
    BARE[case] = lambda node, t: bare_name(node.text, t.use_at[node.path], t, 'E-AUFRUF-02')
    LIBRARY_CASES[case] = result_pattern
LIBRARY_PAYLOADS.update({'Ok': ('der Wert',), 'Err': ('der Fehler',)})
CASES.append(of_result)
HOLDS[RESULT] = lambda value, args, holds: isinstance(value, Case) and value.name in ('Ok', 'Err') and holds(value.payload[0], args[value.name == 'Err'])
KEYS.append(lambda typ, t: every_of(is_key(resolved(a), t) for a in typ.args) if of_result(typ, t) else None)
KEY_PARTS.append(lambda typ, t: typ.args if of_result(typ, t) else None)


def result_equality(whole, node, t):
    """A Result has = where both of its types have it, like every enum (IFACE-01)."""
    if of_result(whole, t) is None:
        return None
    answers = [has_equality(seen(a, t), node, t) for a in whole.args]
    return False if False in answers else ONLY_LIBRARY if None in answers else True


EQUALITY.append(result_equality)
```
