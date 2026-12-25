---
type: rule
id: MOD-31
title: "Kein Typ heißt wie ein eingebauter"
status: decided
diagnostic: E-NAME-02
decisions:
  - "[[ADR-0073]]"
---
# MOD-31 Kein Typ heißt wie ein eingebauter

> Ein Record, ein Enum, ein Fall oder ein Interface, das wie ein eingebauter Typ oder wie `Ok`, `Err`, `Some` oder `None` heißt, meldet der Prüfer mit `E-NAME-02`.

N36 zu F11, Karte 11 ([[ADR-0073]]).

```fuga finding=E-NAME-02@1
(defenum Wahl (Some) (Keins))
(match (Some) ((Some) 1) (_ 2))
```

```fuga finding=E-NAME-02@1
(defrecord Float (x Int))
(defop f [(x Float)] -> Float x)
(f 1.5)
```

Der Befund nennt den Namen, wie er im Text steht:

```pycon
>>> [f.text for f in RULES['MOD-31'](gather(read('(defrecord Float (x Int))\n1')))]
['Float heißt wie ein eingebauter Typ oder Fall']
```

`Option` ist das eingebaute Enum mit `Some` und `None` ([[LIB-44]]):

```fuga finding=E-NAME-02@1
(defenum Option (Ja) (Nein))
1
```

Was die Sprache selbst schreibt, behält dabei seinen Typ. Wo das Programm den Namen gebraucht, zeigt erst die Reparatur, was er meint; der Gebrauch ist wie ein Loch ([[FIND-12]]):

```fuga finding=E-NAME-02@1
(defrecord Float (x Int))
(+ 1 1.0)
```

```fuga finding=E-NAME-02@1
(defrecord List (x Int))
(= [1] [2])
```

So ist es auch in einem Programm mit einer Island, mit dem Namen als Kopf eines Typs und in einem Feld des Records selbst, der sich darum nicht enthält ([[TYPE-11]]):

```fuga finding=E-NAME-02@2
(defisland i :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(defrecord Float (x Int))
(defop f [(x Float)] -> Float x)
(f 1.5)
```

```fuga finding=E-NAME-02@1
(defrecord List (x Int))
(defop f [(xs (List Int))] -> Int (count xs))
(f [1 2])
```

```fuga finding=E-NAME-02@1
(defrecord Int (x Int))
1
```

Eine Instanz für den Namen kann die für den Typ der Sprache sein oder die für den des Programms, und eine Instanz oder ein `:where` mit einem solchen Interface meint wohl dieses:

```fuga finding=E-NAME-02@2
(definterface N [t] (m [(x t)] -> Int))
(defrecord Float (x Int))
(instance N Float (m [x] 1))
(m 1.0)
```

```fuga finding=E-NAME-02@1
(defenum Seq (Klein) (Gross))
(derive Ord Seq)
(< (Klein) (Gross))
```

```fuga finding=E-NAME-02@1
(definterface Float [t] (halb [(x t)] -> t))
(instance Float Int (halb [x] x))
(defop f [(x t)] -> t :where [(Float t)] (halb x))
(f 1)
```

```fuga finding=E-FORM-03@3,E-NAME-02@2
(definterface N [t] (m [(x t)] -> Int))
(defrecord Float (x Int))
(instance N Float (m [x]))
(m 1.0)
```

Ebenso für ein Raster und für einen Wert auf der GPU:

```fuga finding=E-NAME-02@2 size=2x2
(definterface N [t] (m [(x t)] -> Float))
(defrecord Float (x Int))
(instance N (Texture Float) (m [x] 1.0))
(m (generate (rel 1.0) (fn [p] 1.0)))
```

```fuga finding=E-NAME-02@1 size=2x2
(definterface Int [t] (m [(x t)] -> Float))
(instance Int (Texture Float) (m [x] 1.0))
(m (generate (rel 1.0) (fn [p] 1.0)))
```

```fuga finding=E-NAME-02@1 size=2x2
(definterface Int [t] (m [(x t)] -> Float))
(instance Int (GpuValue Float) (m [x] (* 10.0 x)))
(generate (rel 1.0) (fn [p] (m p.uv.x)))
```

Wo keine Instanz den Typ und das Interface nennt, fehlt sie auch nach der Reparatur ([[IFACE-11]]):

```fuga finding=E-NAME-02@2,E-TYP-12@4
(definterface N [t] (m [(x t)] -> Int))
(defrecord Float (x Int))
(instance N Float (m [x] 1))
(m 1)
```

```fuga finding=E-NAME-02@3,E-TYP-12@6
(definterface N [t] (m [(x t)] -> Int))
(definterface M [t] (k [(x t)] -> Int))
(defrecord Float (x Int))
(instance N Float (m [x] 1))
(instance M Int (k [x] 1))
(k 1.0)
```

## Modell

Heißen die Fälle anders, meldet der Prüfer nichts:

```fuga clean value=1
(defenum Wahl (Etwas) (Keins))
(match (Etwas) ((Etwas) 1) (_ 2))
```

```python
BUILT_IN = KNOWN + TYPE_HEADS + ('Option', 'Result', 'Error', 'Ok', 'Err', 'Some', 'None')     # the built-in types and cases (kern 2 Nr. 4, LIB-44, FAIL-17, FAIL-27)


@rule('MOD-31')
def named_like_built_in(facts):
    for name, kind, enum, line in type_names_of(facts):
        if name.text.split('{')[0] in BUILT_IN:
            yield Finding('E-NAME-02', line, f'{name.text.split("{")[0]} heißt wie ein eingebauter Typ oder Fall')


def taken_from_the_language(facts):
    """Which of the two a use of such a name means shows only the repair, so it is like a hole (FIND-12)."""
    return [name.text for name, *_ in type_names_of(facts) if name.text.split('{')[0] in BUILT_IN]


LIKE_HOLES.append(taken_from_the_language)
```
