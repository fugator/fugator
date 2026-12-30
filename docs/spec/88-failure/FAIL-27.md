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

Satz S1a, Johannes' Antwort auf Karte 1 ([[ADR-0125]]). So steht es in `34-protokolle`: `(Events (Result Wetter))`. Dort ist `e` ein `Error`:

```fuga clean value=["ok"|"leer"]
(defrecord Wetter (temp Float))
(defop warum [(r (Result Wetter))] -> String (match r ((Ok _) "ok") ((Err e) e.text)))
[(warum (Ok (Wetter :temp 15.0)))
 (warum (Err (Error :text "leer" :unfinished false)))]
```

Wer eigene Gründe hat, nennt sie als zweiten Typ:

```fuga clean value=1.5,-1.0
(defenum Grund (KeinNetz) (KeinSensor))
(defop messen [(an Bool)] -> (Result Float Grund) (if an (Ok 1.5) (Err (KeinSensor))))
(let [t (+ (prev t 0) 1)]
  (match (messen (= t 1)) ((Ok v) v) ((Err (KeinNetz)) 0.0) ((Err (KeinSensor)) -1.0)))
```

```fuga finding=E-TYP-09@2
(defenum Grund (KeinNetz) (KeinSensor))
(defop messen [] -> (Result Float) (Err (KeinSensor)))
(match (messen) ((Ok v) v) ((Err _) 0.0))
```

Es ist ein Enum wie `Option`: `match` braucht beide Fälle ([[MATCH-06]]), und `=` gibt es, wo beide Typen eines haben ([[IFACE-01]]); `Error` hat es erst nach einem `derive`:

```fuga clean value=_ unfinished=1
(match (catch (at! [1] 1)) ((Ok v) v))
```

```fuga clean value=true
(defenum Grund (KeinNetz))
(= (Ok 1) (if (< 1 2) (Ok 1) (Err (KeinNetz))))
```

```fuga finding=E-TYP-12@1
(= (Ok 1) (Ok 1))
```

```fuga clean value=true
(derive Eq Error)
(= (Ok 1) (Ok 1))
```

Schlüssel eines `for-each` oder einer Map ist es, wo beide Typen es sind ([[EACH-24]]):

```fuga clean value=2
(defop zahl [(r (Result Int String))] -> Int (or-else (get {r 2} r) 0))
(zahl (Err "a"))
```

```fuga finding=E-TYP-02@1
(defop zahl [(r (Result String Float))] -> Int (or-else (get {r 2} r) 0))
(zahl (Err 1.0))
```

```fuga finding=E-TYP-02@1
{(Ok 1) 2}
```

`is` fragt nach dem Fall ([[LIB-56]]), und ein Pool trägt es, wo er beide Typen trägt ([[COLL-73]]):

```fuga clean value=[true|false|true]
(let [fehlt (catch (at! [1] 5))
      da (catch (at! [1] 0))]
  [(is fehlt Err) (is da Err) (is da Ok)])
```

```fuga clean value=0
(count (pool (Result Int Id) :capacity 2 :domain :cpu))
```

```fuga finding=E-TYP-09@1
(count (pool (Result Int) :capacity 2 :domain :cpu))
```

Es geht auch durch einen Port, und ein Wert aus dem Drehbuch, der den Typ nicht hat, hält das Modell an wie bei jedem anderen ([[PORT-17]]):

```fuga clean value=7,1,-1,3
(defisland a :tick 60 :out [(r (Result Int String) :init (Ok 7))]
  (let [t (+ (prev t 0) 1)]
    (send (if (= t 2) (Err "leer") (Ok t)) -> r)))
(match (port a r) ((Ok v) v) ((Err _) -1))
```

```fuga clean open=signatures ticks=2
(defisland a :tick 60 :in [(r (Result Int String) :init (Ok 7))] :out [(n Int :init 0)]
  (send (match r ((Ok v) v) ((Err _) -1)) -> n))
(port a n)
;; @ 1 a r (Ok "x")
```

Auch dort steht `(Result Int)` für `(Result Int Error)`:

```fuga clean value=0,7,-1,-1
(defisland a :tick 60 :in [(r (Result Int) :init (Ok 7))] :out [(n Int :init 0)]
  (send (match r ((Ok v) v) ((Err e) (if e.unfinished -2 -1))) -> n))
(port a n)
;; @ 1 a r (if true (Err (Error :text "leer" :unfinished false)) (Ok 1))
```

```fuga clean open=signatures ticks=2
(defisland a :tick 60 :in [(r (Result Int) :init (Ok 7))] :out [(n Int :init 0)]
  (send (match r ((Ok v) v) ((Err _) -1)) -> n))
(port a n)
;; @ 1 a r (if true (Err "leer") (Ok 1))
```

Jeder der beiden Fälle hat genau einen Teil, nach Position ([[ENUM-05]]):

```fuga finding=E-AUFRUF-02@1,E-AUFRUF-02@2,E-AUFRUF-02@3
(let [a (Ok 1 2)
      b (Err)
      c (Ok :wert 1)]
  (match a ((Ok v) (size-of v)) ((Err _) 0)))
```

Aus diesem Fehler folgt kein zweiter, auch wo den Typ eines Teils nichts festlegt ([[TYPE-20]]):

```fuga finding=E-AUFRUF-02@1
(let [a (Ok [] [])]
  1)
```

Steht ein Fall im Payload, zählt der Prüfer wie bei jedem Enum Teil für Teil ([[MATCH-06]]); hier hat jeder Fall einen Zweig:

```fuga clean value=1
(match (catch (at! [(Some 1)] 0))
  ((Ok (Some x)) x)
  ((Ok (None)) 0)
  ((Err _) 0))
```

`Result`, `Ok` und `Err` sind Namen der Sprache ([[MOD-31]]):

```fuga finding=E-NAME-02@1
(defenum Antwort (Ok) (Nein))
1
```

```fuga finding=E-NAME-02@1
(defenum Result (Gut) (Schlecht))
(match (Gut) ((Gut) 1) ((Schlecht) 2))
```

```fuga finding=E-NAME-02@1
(defenum Result (Gut) (Schlecht))
(defop f [(r Result)] -> Result r)
(match (f (Gut)) ((Gut) 1) ((Schlecht) 2))
```

Ohne ihren Teil sind sie kein Wert, wie `Some` ohne seinen ([[LIB-44]]):

```fuga finding=E-AUFRUF-02@1,E-AUFRUF-02@2
(let [a Ok
      b Err]
  1)
```

## Modell

```python
RESULT = 'Result'
WITH_ONE_TYPE.append(RESULT)
WITH_TWO_TYPES.append(RESULT)
LEFT_OUT[RESULT] = ERROR
library_calls('Ok', 'Err')


def result_type(v, e):
    return Con(RESULT, (v, e))


def of_result(typ, t):
    """The types of the payloads of a Result by its cases; None for another type, also an own one of this name (MOD-31)."""
    return {'Ok': [typ.args[0]], 'Err': [typ.args[1]]} if isinstance(typ, Con) and typ.name == RESULT and typ.args else None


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
HOLDS[RESULT] = lambda value, args, holds: isinstance(value, Case) and value.name in ('Ok', 'Err') and holds(value.payload[0], (*args, Atom(ERROR.name, None))[value.name == 'Err'])
KEYS.append(lambda typ, t: every_of(is_key(resolved(a), t) for a in typ.args) if of_result(typ, t) else None)
KEY_PARTS.append(lambda typ, t: typ.args if of_result(typ, t) else None)


def result_equality(whole, node, t):
    """A Result has = where both of its types have it, like every enum (IFACE-01)."""
    if of_result(whole, t) is None:
        return None
    answers = [isinstance(seen(a, t), Var) or has_equality(seen(a, t), node, t) for a in whole.args]
    return False if False in answers else ONLY_LIBRARY if None in answers else True


EQUALITY.append(result_equality)
```
