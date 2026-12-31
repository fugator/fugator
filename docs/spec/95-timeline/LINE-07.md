---
type: rule
id: LINE-07
title: "Ein Typ je Spur"
status: decided
decisions:
  - "[[ADR-0145]]"
---
# LINE-07 Ein Typ je Spur

> Alle Werte der `Key` eines `Track` haben einen Typ.

Aus T4 des Pakets ([[ADR-0145]], P11).

```fuga finding=E-TYP-09@4
(defenum Teil (Vorlauf) (Haupt))
(Timeline stueck
  (Track wind (Key 0:00 1.0)
    (Key 0:10 (Vorlauf))))
1
```

Ihn legen die `Key` allein fest, wie der `:default` eines Controls den seinen ([[SRC-25]]); wer sie liest, ändert daran nichts. `0` und `1` sind darum `Int`, auch wo ein `Float` stehen müsste, und eine Spur aus ihnen springt ([[LINE-12]]):

```fuga finding=E-TYP-09@2
(Timeline stueck (Track an (Key 0:00 0) (Key 0:10 1)))
(* 0.5 (track stueck.an (seconds 0.0)))
```

```fuga finding=E-TYP-09@2
(Timeline stueck (Track an (Key 0:00 (let [x 1] x))))
(* 0.5 (track stueck.an (seconds 0.0)))
```

```fuga clean value=0.25
(Timeline stueck (Track an (Key 0:00 0) (Key 0:10 0.5)))
(track stueck.an (seconds 5.0))
```

```fuga finding=E-TYP-01@1
(Timeline stueck (Track an (Key 0:00 (None))))
1
```

Eine Spur aus Funktionen kennt das Modell nicht, wie ein Control aus einer (Kasten `signatures` in [[20-expressions]]):

```fuga clean open=signatures
(defop f [(x Float)] -> Float x)
(Timeline stueck (Track an (Key 0:00 f)))
1
```

Ebenso, wo erst ein Operator die Spur liest; dass der Wert nicht umgebungsfrei ist ([[LINE-08]]), ist ein eigener Fehler:

```fuga finding=E-FREI-01@2,E-TYP-07@2
(Stored s :type Float :else 0.5)
(Timeline t (Track h (Key 0:00 [0.5]) (Key 0:02 (stored s))))
(defop f [(k Duration)] -> (List Float) (track t.h k))
1
```

Die Meldungen nennen die Spur:

```pycon
>>> [f.text for f in typing(gather(read('(Timeline stueck (Track an (Key 0:00 (None))) (Track aus (Key 0:00 1.0) (Key 0:10 true)))'))).found.values()]
['die Spur an hat keinen ganzen Typ', 'die Werte der Spur aus: erwartet Float, ist Bool']
```

```pycon
>>> [f.text for f in typing(gather(read('(Timeline stueck (Track licht (Clip (fn [t] 1.0) 0:00) (Clip (fn [t] true) 0:01)))'))).found.values()]
['ein Clip der Spur licht: erwartet Float, ist Bool']
```

Was in einem Wert steht, prüft der Prüfer wie überall, auch wo niemand die Spur liest; eine Zeit steht dort nicht ([[READ-20]]):

```fuga finding=E-BLATT-01@1,E-TYP-09@2
(Timeline stueck (Track a (Key 0:00 0:20))
  (Track b (Key 0:00 (sqrt true))))
1
```

## Modell

```python
def track_type(part, t):
    """The type of the values of a Track, which nothing that reads it changes (SRC-25)."""
    types, keys, fns = t.facts.notes.setdefault('track-types', {}), pieces_in(part, 'Key'), fns_in(part)
    if part.path not in types:
        types[part.path], before = ANY, len(t.facts.notes.get('waits', []))    # while it is read: a value that reads its own Track is E-FREI-01 (LINE-37)
        typ = t.var(part.line) if keys or fns else ANY
        for key in keys:
            t.expect(typ, type_of(key.args[1], t), key.args[1], f'die Werte der Spur {text_of(part.items[1])}')
        for n, fn in fns:                                 # LINE-49
            t.expect(fn_type([DURATION], typ), type_of(fn, t), fn, f'ein Clip der Spur {text_of(part.items[1])}')
        meet_in(part.path, t)
        if has_function(seen(typ, t)):
            leave_open(t.facts, 'signatures', f'die Spur in Zeile {part.line} hat einen Funktionstyp')
            typ = ANY
        elif keys or fns:
            fixed_alone(typ, part.path, f'die Spur {text_of(part.items[1])}', t, before)
        types[part.path] = typ
    return types[part.path]


DEFINE.append(lambda t: [track_type(part, t) for tree in t.facts.notes.get('timelines', []) for part in named_parts(tree, 'Track')])
```
