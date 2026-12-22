---
type: rule
id: SIGN-05
title: "Welches `defop` ein Rechenzeichen meint"
status: decided
diagnostic: E-TYP-09
decisions:
  - "[[ADR-0130]]"
implementation: "`own_call`; den Befund gibt der Prüfer der Typen ([[54-types]])"
---
# SIGN-05 Welches `defop` ein Rechenzeichen meint

> Ein Rechenzeichen zwischen zwei Werten, von denen mindestens einer einen eigenen Typ hat, und ein `-` vor einem solchen Wert ist der Aufruf des `defop`, der es für ihre Typen festlegt; gibt es keinen, ist es `E-TYP-09`.

Satz N8 zu Karte 1 ([[ADR-0130]]). Eine Matrix mal einen Vektor:

```fuga clean value=8.0
(defrecord Matrix (a Float) (b Float) (c Float) (d Float))
(defrecord Vektor (x Float) (y Float))
(defop * [(m Matrix) (v Vektor)] -> Vektor
  (Vektor :x (+ (* m.a v.x) (* m.b v.y))
          :y (+ (* m.c v.x) (* m.d v.y))))
(let [m (Matrix :a 1.0 :b 0.5 :c 0.0 :d 1.0)
      v (* m (Vektor :x 2.0 :y 4.0))]
  (+ v.x v.y))
```

Andersherum gibt es sie nicht, und der Prüfer rät es nicht (P1). Die Meldung nennt, was das Programm hat:

```fuga finding=E-TYP-09@6
(defrecord Matrix (a Float) (b Float) (c Float) (d Float))
(defrecord Vektor (x Float) (y Float))
(defop * [(m Matrix) (v Vektor)] -> Vektor v)
(let [m (Matrix :a 1.0 :b 0.5 :c 0.0 :d 1.0)
      v (Vektor :x 2.0 :y 4.0)]
  (* v m))
```

Ohne jede Festlegung, mit einer Zahl daneben und mit einem Vektor der Bibliothek:

```fuga finding=E-TYP-09@2
(defrecord Meter (wert Float))
(+ (Meter :wert 1.0) (Meter :wert 2.0))
```

```fuga finding=E-TYP-09@2
(defrecord Meter (wert Float))
(+ (Meter :wert 1.0) 1.0)
```

```fuga finding=E-TYP-09@2
(defrecord Meter (wert Float))
(* (vec2 1.0 2.0) (Meter :wert 1.0))
```

Das `-` vor einem Wert ist ein eigenes; das mit zwei Parametern hilft ihm nicht, und umgekehrt (P4):

```fuga finding=E-TYP-09@3
(defrecord Meter (wert Float))
(defop - [(a Meter) (b Meter)] -> Meter a)
(- (Meter :wert 2.0))
```

```fuga finding=E-TYP-09@3
(defrecord Meter (wert Float))
(defop - [(a Meter)] -> Meter a)
(- (Meter :wert 2.0) (Meter :wert 1.0))
```

Ein `+` mit einem Argument bleibt `E-AUFRUF-01` ([[LIB-03]]):

```fuga finding=E-AUFRUF-01@3
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(+ (Meter :wert 2.0))
```

Mehr als zwei Argumente rechnen von links ([[LIB-04]], P3), und jeder Schritt sucht sein `defop`: erst `Float` mal `Meter`, dann `Meter` mal `Meter`:

```fuga clean value=24.0
(defrecord Meter (wert Float))
(defop * [(k Float) (m Meter)] -> Meter (Meter :wert (* k m.wert)))
(defop * [(a Meter) (b Meter)] -> Float (* a.wert b.wert))
(* 2.0 (Meter :wert 3.0) (Meter :wert 4.0))
```

```fuga clean value=6.0
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(let [m (+ (Meter :wert 1.0) (Meter :wert 2.0) (Meter :wert 3.0))]
  m.wert)
```

```fuga finding=E-TYP-09@3
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(+ (Meter :wert 1.0) (Meter :wert 2.0) 3.0)
```

Ist der Typ eines Arguments noch offen, wartet der Prüfer, bis ihn etwas festlegt, hier der Aufruf des `fn`. Eine leere Liste legt nichts fest, und die Festlegungen des Zeichens tun es auch nicht; das ist `E-TYP-01` ([[TYPE-13]]):

```fuga clean value=4.0
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(let [f (fn [x] (+ x x))
      m (f (Meter :wert 2.0))]
  m.wert)
```

```fuga clean value=6.0
(defrecord Matrix (a Float) (d Float))
(defrecord Vektor (x Float) (y Float))
(defop * [(m Matrix) (v Vektor)] -> Vektor
  (Vektor :x (* m.a v.x) :y (* m.d v.y)))
(let [m (Matrix :a 2.0 :d 1.0)
      f (fn [v] (* m v))
      v (f (Vektor :x 1.0 :y 4.0))]
  (+ v.x v.y))
```

```fuga finding=E-TYP-01@3
(defrecord Meter (wert Float))
(defop + [(m Meter) (ms (List Meter))] -> Meter m)
(+ (Meter :wert 1.0) [])
```

```fuga finding=E-TYP-09@4
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(let [m (Meter :wert 1.0)
      f (fn [x] (+ m x))]
  (f 2.0))
```

`|>` setzt wie immer das erste Argument ein ([[DEFOP-29]], Z5):

```fuga clean value=6.0
(defrecord Meter (wert Float))
(defop * [(m Meter) (k Float)] -> Meter (Meter :wert (* k m.wert)))
(let [m (|> (Meter :wert 3.0) (* 2.0))]
  m.wert)
```

Ein eigenes Rechenzeichen darf andere rufen, auch in einem `fold`. 0 plus 1/2 plus 1/3 sind 5/6 (P6):

```fuga clean value=56
(defrecord Bruch (z Int) (n Int))
(defop + [(a Bruch) (b Bruch)] -> Bruch
  (Bruch :z (+ (* a.z b.n) (* b.z a.n)) :n (* a.n b.n)))
(let [s (fold (Bruch :z 0 :n 1)
              [(Bruch :z 1 :n 2) (Bruch :z 1 :n 3)]
              (fn [a b] (+ a b)))]
  (+ (* 10 s.z) s.n))
```

`sum` und `mean` rechnen nicht über eigene Typen, denn welcher Bruch 0 ist, weiß die Bibliothek nicht ([[COLL-50]], P6):

```fuga finding=E-TYP-09@3
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(sum [(Meter :wert 1.0) (Meter :wert 2.0)])
```

Ruft ein Rechenzeichen sich selbst, läuft es bis zur Grenze der Tiefe, wie jeder Operator ([[PURE-29]], Z2):

```fuga clean open=depth
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (+ a b))
(let [m (+ (Meter :wert 1.0) (Meter :wert 2.0))]
  m.wert)
```

`prev` darf außen stehen, beim Aufrufer (Z3): 0.5, 1.0 und 1.5 Meter in drei Ticks:

```fuga clean value=0.5,1.0,1.5
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(let [weg (+ (prev weg (Meter :wert 0.0)) (Meter :wert 0.5))]
  weg.wert)
```

Ein Typ, den die Signatur offen lässt, ist kein eigener. Über ihm bleibt ein Rechenzeichen `E-TYP-09` ([[LIB-33]]):

```fuga finding=E-TYP-09@3
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(defop doppelt [(x t)] -> t (+ x x))
```

## Modell

```python
def own_call(head, args, node, t):
    """The type of a call of + - * / where an argument has a type of the program: the result of the own sign for the
    types of the arguments, once they are known whole; none is E-TYP-09. None where no argument has such a type."""
    if not any(is_record(seen(a, t), t) or is_enum(seen(a, t), t) for a in args):
        return None
    expect_float(head, args, node, t)
    out = t.var(node.line)

    def check():
        types = [show_type(seen(a, t)) for a in args]
        found = {tuple(show_type(typ) for typ in sig.positional): sig for sig in own_signatures(head, len(args), t)}
        if tuple(types) in found:
            t.facts.notes.setdefault('own-calls', {})[(node.path, len(node.items))] = found[tuple(types)].name
            unify(out, found[tuple(types)].result, t.trail)
        else:
            t.report('E-TYP-09', node.line, no_own_sign(head, types, found))
            t.give_up(out)
    t.soon(check, lambda: not any(open_vars(seen(a, t)) for a in args))
    return out


def no_own_sign(head, types, found):
    """What the finding says: what the program has for the sign, or how to write what is missing."""
    params = ' '.join(f'({name} {typ})' for name, typ in zip('ab', types))
    has = ', '.join(written_sign(sig.name) for sig in found.values())
    return written_name(f"{head} mit {' und '.join(types)} gibt es nicht; "
                        + (f'das Programm hat {has}' if has else f'schreibe (defop {head} [{params}] -> … …)'))


def typed_like_its_sign(t):
    """A call the reader wrote with the name of an own sign has the type the sign has there."""
    for node, b in t.facts.notes.get('defops', []):
        if is_sign(b.name):
            t.callers[b] = lambda call, t, sign=b.name[0]: operator(sign, call, [type_of(a, t) for a in call.items[1:]], t)


OWN.append(own_call)
DECLARE.append(typed_like_its_sign)
```
