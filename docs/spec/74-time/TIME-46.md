---
type: rule
id: TIME-46
title: "Ein falsches Muster"
status: decided
decisions:
  - "[[ADR-0133]]"
diagnostic: E-FORM-03
---
# TIME-46 Ein falsches Muster

> Ein anderer Buchstabe, einer, dessen Teil `x` nicht hat, und ein `muster`, das kein `String` im Text ist, sind `E-FORM-03`.

Satz N119 zu P4 ([[ADR-0133]]). Ein Loch dort ist kein Fehler, sondern macht den ganzen Aufruf unfertig ([[HOLE-05]]).

```fuga finding=E-FORM-03@1
(format-time 18:30 "dd")
```

```fuga finding=E-FORM-03@1
(format-time 2026-12-24 "d.M.yy")
```

```fuga finding=E-FORM-03@1
(format-time 2026-12-24 "d.M.yyyy HH")
```

```fuga finding=E-FORM-03@1
(format-time 18:30 "HH:mm Uhr")
```

```fuga finding=E-FORM-03@1
(let [m "HH:mm"] (format-time 18:30 m))
```

Von einer anderen Angabe als `:lang` sagt kein Satz etwas; dort hält das Modell an:

```fuga clean open=signatures
(format-time 18:30 "HH:mm" :zone "UTC")
```

```fuga clean open=signatures
(format-time zeit "HH:mm" :zone "UTC")
```

```fuga clean open=signatures
(format-time 18:30 "HH:mm" :lang)
```

```fuga clean open=signatures
(format-time 18:30 "HH:mm" :lang "fr")
```

Ebenso, wo unter den Argumenten ein Name steht:

```fuga clean open=signatures
(let [p "HH:mm"]
  (format-time 18:30 p :sprache "de"))
```

```fuga clean open=signatures
(defop anzeige [(x TimeOfDay)] -> String
  (format-time x "HH:mm" :sprache "de"))
(anzeige 18:30)
```

Von einem Wert, den nur die Bibliothek kennt, weiß der Prüfer nicht, welche Teile er hat:

```fuga clean open=library
(format-time (last-change) "HH:mm")
```

Am Zeitpunkt geht beides:

```fuga clean value=true
(= (format-time wall-clock "d.M. H 'Uhr'") "22.12. 19 Uhr")
;; @ 0 wall-clock 2026-12-22T19:47:21+01:00
```

Mit einem `WallTime` hängt das Ergebnis an der Zone des Rechners, wie sein Text ([[TIME-43]]), mit einer Uhrzeit an nichts:

```fuga finding=E-FREI-01@2
(defop text [(z WallTime)] -> String (format-time z "HH:mm"))
(Stored s :type String :else (let [f text] ""))
1
```

```fuga clean value="18:30"
(Stored s :type String :else (format-time 18:30 "HH:mm"))
(stored s)
```

## Modell

```python
IN_TEXT['format-time'] = {2: 'String'}


def format_parts(node):
    """(format-time x pattern) or (format-time x pattern :lang l), None for any other option."""
    parts = call_parts(node)
    return None if parts is None or set(parts[1]) - {':lang'} else parts


@scanner('format-time')
def scan_format_time(node, scope, owner, facts):
    parts = format_parts(node)
    if parts is None:
        leave_open(facts, 'signatures', f'{text_of(node)} in Zeile {node.line}')
        return
    for item in parts[0]:
        scan(item, scope, owner, facts)


@typer('format-time')
def type_format_time(node, t):
    parts = format_parts(node)
    if parts is None:
        return ANY
    args, lang = [type_of(a, t) for a in parts[0]], parts[1].get(':lang')
    if len(args) != 2:
        t.miscalled(node, f'format-time mit {len(args)} Argumenten')
        return STRING
    t.known(args[0], lambda: pattern_fits(seen(args[0], t), *parts[0], lang, node, t))
    return STRING


LANGUAGES = ('de', 'en')


def pattern_fits(typ, time, pattern, lang, node, t):
    """Is what is given a time, and has it what each letter of the pattern stands for?"""
    if typ == ANY:
        return
    if typ.name not in OF_TIMES:
        mismatched('format-time', typ, time, t)
    elif not is_string(pattern):
        if not is_blank(pattern):
            t.report('E-FORM-03', pattern.line, 'das Muster von format-time ist kein String im Text des Aufrufs')
    else:
        if typ == WALL_TIME:
            zone_read(node, t)
        parts = [part for part, itself in time_pattern(string_of(pattern.text)) if not itself]
        spoken = lang is not None and is_string(lang) and string_of(lang.text) in LANGUAGES
        for part in parts:
            if part not in OF_TIMES[typ.name]:
                t.report('E-FORM-03', pattern.line, f'{part} steht im Muster für nichts, was {typ.name} hat')
            elif part in WORDS_FOR and not spoken:
                t.report('E-FORM-03', pattern.line, f'{part} braucht :lang "de" oder :lang "en"')
        if lang is not None and not spoken and not set(parts) & set(WORDS_FOR):
            leave_open(t.facts, 'signatures', f':lang {text_of(lang)} an format-time in Zeile {node.line}')


@rule('TIME-46')
def patterns_of_times(facts):
    return typed_findings(facts, 'E-FORM-03')
```
