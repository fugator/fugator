---
type: rule
id: TEXT-27
title: "`parse-float`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# TEXT-27 `parse-float`

> `(parse-float s)` ist `(Some x)`, wenn `(trim s)` eine Zahl nach [[READ-06]] ist und `x` ihr Wert nach [[NUM-10]], und sonst `(None)`.

Satz N74 zu P17 und W7, Antwort A auf Karte 7 ([[ADR-0112]]).

```fuga clean value=0.5
(or-else (parse-float "0.5") 0.0)
```

```fuga clean value=12.0
(or-else (parse-float "12") 0.0)
```

```fuga clean value=1.5
(or-else (parse-float (join (split "1,5" ",") ".")) 0.0)
```

```fuga clean value=[true|true|true|true]
(for-each [s ["1,5" ".5" "1e5" "NaN"]] (is-none (parse-float s)))
```

Gerundet wird wie bei einem Literal ([[NUM-10]]), und jede `Float` liest sich aus ihrem Text zurück ([[TEXT-09]]):

```fuga clean value=true
(= (or-else (parse-float "0.1") 0.0) 0.1)
```

```fuga clean value=true
(let [x (/ 1.0 3.0)] (= (or-else (parse-float (str x)) 0.0) x))
```

```fuga clean value=-0.0
(or-else (parse-float "-0.0") 1.0)
```

```fuga finding=E-TYP-09@1
(parse-float 1.5)
```

## Modell

```python
list_signature('parse-float', [STRING], option(FLOAT))


@form('parse-float')
def eval_parse_float(node, env, run):
    return some_or_none([x for x in read_number('parse-float', node, env, run, lambda text: True, float_written) if x is not None])


def float_written(text):
    """The Float a number is read as (NUM-10); None where it is beyond the range (TEXT-28)."""
    num, den, negative = exact(text if '.' in text else text + '.0')
    return None if nearest(num, den) == INFINITY else rounded(num, den, negative, text)
```
