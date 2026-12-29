---
type: rule
id: NATIVE-48
title: "Kein Raster an nativem Code der CPU"
status: proposed
decisions:
  - "[[ADR-0168]]"
diagnostic: E-NATIV-02
---
# NATIVE-48 Kein Raster an nativem Code der CPU

> Ohne `:domain :gpu` steht in der Signatur eines `defnative` kein Raster, auch nicht in einem Typ daraus; sonst ist es `E-NATIV-02` an der Definition.

Antwort 1 auf [[NR-181]] ([[ADR-0168]]). Ein Raster, auch ein `GpuValue`, liegt auf der GPU ([[GPU-02]]), und der Code rechnet auf der CPU ([[NATIVE-31]]). Der Compiler verlegt nichts von selbst und fügt keinen `readback` ein ([[GPU-09]]). Schriebe die Signatur es trotzdem, wartete das Bild auf die GPU, und im Text stünde nichts davon.

Eine Kantensuche in Rust soll eine Textur nehmen:

```fuga finding=E-NATIV-02@2 open=native-code
1
(defnative kanten [(t (Texture Float))] -> (List Vec2)
  :crate "fugator-test" :symbol "kanten")
```

Rechnet der Code auf der GPU, darf sie es, solange dort auch herauskommt, was er gibt ([[NATIVE-49]]):

```fuga clean open=native-code
(defnative kanten [(t (Texture Float))] -> (Texture Float)
  :crate "fugator-test" :symbol "kanten" :domain :gpu)
1
```

Einen einzelnen Wert von der GPU liest das Programm mit `readback` und gibt ihn weiter. Dass er einen Tick alt ist, steht dann im Text:

```fuga clean open=native-code
(defnative ton [(n Int)] -> Float
  :crate "fugator-test" :symbol "ton")
(let [ps (pool Float :capacity 2)]
  (ton (readback (count ps) 0)))
```

Auch ein Parameter mit Namen zählt, das Ergebnis und ein Raster in einem Record oder einer Liste:

```fuga finding=E-NATIV-02@1 open=native-code
(defnative f [(x Float) :maske (maske (Texture Float))] -> Float
  :crate "fugator-test" :symbol "f")
1
```

```fuga finding=E-NATIV-02@2 open=native-code
(defrecord Bild (t (Texture Float)))
(defnative f [(x Float)] -> Bild
  :crate "fugator-test" :symbol "f")
1
```

```fuga finding=E-NATIV-02@1 open=native-code
(defnative f [(x Float)] -> (List (GpuValue Float))
  :crate "fugator-test" :symbol "f")
1
```

Ebenso eines, das nur eine Funktion in der Signatur nimmt oder gibt, auch wenn sie in einem Record steht; ohne eines ist sie erlaubt:

```fuga finding=E-NATIV-02@1 open=native-code
(defnative f [(x (Fn [Float] (Texture Float)))] -> Float
  :crate "fugator-test" :symbol "f")
1
```

```fuga finding=E-NATIV-02@2 open=native-code
(defrecord Filter (f (Fn [(Texture Float)] Float)))
(defnative f [(x Filter)] -> Float
  :crate "fugator-test" :symbol "f")
1
```

```fuga clean open=native-code
(defnative f [(x (Fn [Float] Float))] -> Float
  :crate "fugator-test" :symbol "f")
1
```

## Modell

```python
def on_the_cpu(typ, t, met):
    """Does something that a value of this type holds lie on the CPU: the value itself where it has no parts, or one of
    them? met: the types that it does not ask any more."""
    typ = resolved(typ)
    if not isinstance(typ, Con) or typ in met or shape(typ):
        return False
    parts = [part for of in PARTS for part in of(typ, t) or ()] or typ.args
    return not parts or any(on_the_cpu(part, t, (*met, typ)) for part in parts)


def sides(facts):
    """(the body of foreign code, its operator, whether its signature names a raster, whether something it gives lies on the CPU) for each defnative."""
    t = typing(facts)
    for node in facts.notes.get('native-codes', []):
        for sig in [sig for path, sig in t.signatures.items() if lies_in(node.path, path)]:
            types = [*sig.positional, *(typ for typ, value in sig.named.values()), sig.result]
            yield node, sig, any(shape(held) for typ in types for held in types_held(typ, t, functions=True)), on_the_cpu(sig.result, t, (ANY, *map(Con, sig.rigid)))    # what only the library
                                                                                # knows and what a type variable leaves open (box native-variables)


@rule('NATIVE-48')
def raster_on_the_cpu(facts):
    for node, sig, raster, number in sides(facts):
        if ':domain' not in native_options(node) and raster:
            yield Finding('E-NATIV-02', node.line, f'{sig.name} rechnet auf der CPU, und in seiner Signatur steht ein Raster; mit :domain :gpu rechnet er auf der GPU')
```
