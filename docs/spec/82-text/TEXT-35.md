---
type: rule
id: TEXT-35
title: "`starts-with?`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# TEXT-35 `starts-with?`

> `(starts-with? s t)` ist wahr, wenn `s` mit den Codepunkten von `t` beginnt, auch mit einem leeren `t`, und sonst falsch.

Satz N91 aus Nachtrag 5, zu Karte 5 und P21 ([[ADR-0112]]).

```fuga clean value=true
(starts-with? "# Titel" "# ")
```

```fuga clean value=false
(starts-with? "Anna" "an")
```

```fuga clean value=false
(starts-with? "Hanna" "anna")
```

```fuga clean value=true
(starts-with? "Anna" "")
```

```fuga clean value=false
(starts-with? "" "A")
```

Verglichen werden Codepunkte, wie bei `=` ([[TEXT-32]]) und `split`: Ein ë aus zwei Codepunkten beginnt mit einem e.

```pycon
>>> run_program(read('(starts-with? "e\u0308" "e")'), 1), run_program(read('(starts-with? "\u00eb" "e")'), 1)
([True], [False])
```

```fuga finding=E-TYP-09@1
(starts-with? 12 "1")
```

## Modell

```python
list_signature('starts-with?', [STRING, STRING], BOOL)


@form('starts-with?')
def eval_starts_with(node, env, run):
    s, t = library_values('starts-with?', node, env, run)
    return s.startswith(t)
```
