---
type: rule
id: NATIVE-25
title: "Die Angaben"
status: decided
diagnostic: E-FORM-03
implementation: "`code_fault` und `code_written_wrong` hier; melden lässt es `scan_defop` in [[52-defop]], das `DEFOP_FAULTS` fragt"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-25 Die Angaben

> Die übrigen Angaben eines `defnative` sind `:state :opaque`, `:snapshot`, `:deterministic`, `:pure`, `:total`, `:small` und `:domain :gpu`, jede höchstens einmal; anderes meldet der Prüfer mit `E-FORM-03`.

Satz N25, die Antwort A auf Karte 4 ([[ADR-0131]]): Eine Angabe steht da oder nicht, ohne `true` und `false`, wie `:pure` am `defop` ([[PURE-16]]). Was gilt, wenn sie fehlt, sagen [[NATIVE-26]] bis [[NATIVE-31]].

```fuga clean open=native-code
(defnative lbm-step [(hindernisse (Texture Float)) (zufluss Vec2)] -> (Texture Vec2)
  :crate "fugator-fluid" :symbol "Lbm2d"
  :state :opaque :snapshot :deterministic :total :small :domain :gpu)
1
```

Die Reihenfolge ist frei, auch zu den Wörtern aus [[NATIVE-24]]:

```fuga clean open=native-code
(defnative f [(x Float)] -> Float
  :pure :symbol "f" :deterministic :crate "a")
(f 1.0)
```

Auch vor ihnen zählt jede; `:pure` und Zustand gehen nicht zusammen ([[NATIVE-35]]):

```fuga finding=E-REIN-06@1 open=native-code
(defnative f [(x Float)] -> Float
  :state :opaque :crate "a" :symbol "f" :pure)
1
```

Mit einem Wert dahinter ist es ein Fehler, in der Zeile, in der er steht ([[DEFOP-21]]):

```fuga finding=E-FORM-03@3
(defnative f [(x Float)] -> Float
  :crate "a" :symbol "f" :pure
  true)
1
```

```fuga finding=E-FORM-03@2
(defnative f [(x Float)] -> Float
  :crate "a" :symbol "f" :state :opaque :snapshot false)
1
```

`:state` und `:domain` stehen nur mit ihrem Wert:

```fuga finding=E-FORM-03@3
(defnative f [(x Float)] -> Float
  :crate "a" :symbol "f"
  :state)
1
```

```fuga finding=E-FORM-03@3
(defnative f [(x Float)] -> Float
  :crate "a" :symbol "f"
  :domain :cpu)
1
```

Zweimal dieselbe:

```fuga finding=E-FORM-03@3
(defnative f [(x Float)] -> Float
  :crate "a" :symbol "f" :small
  :small)
1
```

```fuga finding=E-FORM-03@4
(defnative f [(x Float)] -> Float
  :pure
  :crate "a" :symbol "f"
  :pure)
1
```

Ein anderes Wort, wie `:reset` und `:capabilities` in der alten Fassung von `23-auswege`, gibt es nicht. Neu beginnen kann jeder ([[NATIVE-42]]), und zu lesen gibt es nichts ([[NATIVE-39]]):

```fuga finding=E-FORM-03@3
(defnative f [(x Float)] -> Float
  :wasm "f.wasm" :export "f"
  :capabilities [])
1
```

`:where` und `:gpu` stehen nur am `defop`:

```fuga finding=E-FORM-03@2
(defnative f [(x Float)] -> Float
  :gpu :crate "a" :symbol "f")
1
```

Die Wörter, die entschiedener Text sonst noch für nativen Code nennt, fehlen mit Absicht: „übernehmen“ beim Swap, Strukturstellen, „übersteht Abbrüche“, Thread und Kosten, Fähigkeiten der Venue. Der erste Operator, der eines braucht, bringt es mit; bis dahin gilt die vorsichtige Lesart.

## Modell

```python
def code_fault(options, line):
    """Where and why these options of a defnative, whose definition begins at this line, break their notation, as (line, text): the
    first thing that is no option, one that stands twice or with a wrong value; no code, or two; :snapshot without state
    (NATIVE-32). None if nothing does."""
    found, k = {}, 0
    while k < len(options):
        word, value = text_of(options[k]), options[k + 1] if k + 1 < len(options) else None
        if word in found or not (word in ALONE_THERE or word in WITH_VALUE and value is not None and WITH_VALUE[word](value)):
            return options[k].line, f'{word} ist dort keine Angabe eines defnative'
        found[word] = options[k].line
        k += 2 if word in WITH_VALUE else 1
    if {*found} & {':crate', ':symbol', ':wasm', ':export'} not in ({':crate', ':symbol'}, {':wasm', ':export'}):
        return line, 'ein defnative nennt seinen Code mit :crate und :symbol oder mit :wasm und :export'
    if ':snapshot' in found and ':state' not in found:
        return found[':snapshot'], ':snapshot ohne :state :opaque: Es gibt keinen Zustand zu sichern'
    return None


def code_written_wrong(defop, facts):
    code = defop.items[-1]
    fault = code_fault(code.items[1:], defop.line) if is_call(code) and code.items[0].text in (CODE, SMALL_CODE) else None
    if fault is not None:
        facts.malformed.append((fault[0], f'defnative {defop.items[1].text}: {fault[1]}'))
    return fault is not None


DEFOP_FAULTS.append(code_written_wrong)
```
