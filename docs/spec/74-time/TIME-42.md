---
type: rule
id: TIME-42
title: "Zeit aus einem Text"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# TIME-42 Zeit aus einem Text

> `(parse-wall-time s)`, `(parse-date s)` und `(parse-time s)` geben für diese Formen `(Some x)` und für jeden anderen Text `(None)`.

Satz N115 zu P5 ([[ADR-0133]]). Wie `parse-int` ([[TEXT-26]]), nur dass auch ein Leerzeichen am Rand keine der Formen ist.

```fuga clean value=true
(and (= (parse-date "24.12.2026") (Some 2026-12-24)) (= (parse-date "2026-12-24") (Some 2026-12-24)))
```

```fuga clean value=(None)
(parse-time "18.30")
```

```fuga clean value=true
(and (= (parse-time "8:30") (Some 08:30)) (is (parse-time " 8:30") None))
```

Der Zeitpunkt der Wetterstation aus F4:

```fuga clean value=true
(= (str (or-else (parse-wall-time "1797965241123") wall-clock)) "2026-12-22 19:47:21")
;; @ 0 wall-clock 2026-12-22T00:00:00+01:00
```

```fuga clean value=true
(= (parse-wall-time "22.12.2026 19:47") (Some (wall-time 2026-12-22 19:47)))
;; @ 0 wall-clock 2026-12-22T19:47:21+01:00
```

```fuga clean value=(None)
(parse-wall-time "gestern")
;; @ 0 wall-clock 2026-12-22T19:47:21+01:00
```

```fuga finding=E-TYP-09@1
(parse-date 2026)
```

## Modell

```python
list_signature('parse-date', [STRING], option(DATE))
list_signature('parse-time', [STRING], option(TIME_OF_DAY))
reading_the_zone('parse-wall-time', [STRING], option(WALL_TIME))


def parsed(head, read):
    def evaluate_parse(node, env, run):
        (s,) = library_values(head, node, env, run)
        found = read(s, run)
        return some_or_none([] if found is None else [found])
    FORMS[head] = evaluate_parse


parsed('parse-date', lambda text, run: any_day_written(text))
parsed('parse-time', lambda text, run: any_time_written(text))
parsed('parse-wall-time', lambda text, run: moment_written(text, zone_of(run)))
```
