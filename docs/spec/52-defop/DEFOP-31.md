---
type: rule
id: DEFOP-31
title: "Was `|>` ausschreibt"
status: decided
source: "kern 1.2 (K2)"
decisions:
  - "[[ADR-0063]]"
---
# DEFOP-31 Was `|>` ausschreibt

> `(|> a (f b))` ist `(f a b)`; `(|> xs (for-each [x] k))` ist `(for-each [x xs] k)`, der eingesetzte Wert wird die Sammlung des ersten Binders, der keine hat.

Z1.26 ([[ADR-0063]]), der zweite Satz von K2. Eine Kette mit mehr Gliedern setzt Glied für Glied ein: `(|> 1 (+ 2) (* 3))` ist `(* (+ 1 2) 3)`, und der Wert ist 9:

```fuga clean value=9
(|> 1 (+ 2) (* 3))
```

Im `for-each` wird der Wert die Sammlung des ersten Binders, der keine hat; der Wert ist `[2|4|6]`:

```fuga clean value=[2|4|6]
(|> (list 1 2 3) (for-each [x] (* x 2)))
```

Hat der erste Binder eine Sammlung, bekommt der nächste ohne eine den Wert; mit `:index` bleibt die Angabe, wo sie steht. Hier läuft `y` über `[10 20]` und `x` über `[1 2]`, und der Wert ist `[11|22]`:

```fuga clean value=[11|22]
(|> [10 20] (for-each [x [1 2] y] (+ x y)))
```

```fuga clean value=[0|1]
(|> [5 6] (for-each [x :index i] i))
```

Auch in einer Kette darf eine stehen, vorn wie in einem Glied: `(+ (+ 1 2) (+ 3 4))` ist 10.

```fuga clean value=10
(|> (|> 1 (+ 2)) (+ (|> 3 (+ 4))))
```

Hat jeder Binder eine Sammlung, hat der Wert keinen Platz, und `|>` ist anders geschrieben, als der Satz es zeigt (`E-FORM-03`, [[FORM-01]]):

```fuga finding=E-FORM-03@1
(|> [1 2] (for-each [x [3 4]] x))
```

Ebenso, wo der `for-each` keinen Vektor der Binder hat:

```fuga finding=E-FORM-03@1
(|> [1] (for-each x x))
```

Ein Glied ist ein Aufruf; ein bloßer Name oder ein Wert ist keiner, und eine Kette braucht ein Glied:

```fuga finding=E-FORM-03@2
(let [f (fn [x] x)]
  (|> 1 f))
```

```fuga finding=E-FORM-03@1
(|> 1)
```

Ein Aufruf eines Namens, den das Modell nicht kennt, ist ein Glied wie jeder andere: Die Kette schreibt `(glatt 1 2)` aus, und dort hält das Modell an (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(|> 1 (glatt 2))
```

Fehlt dem `for-each` der Körper, schreibt die Kette `(for-each [x [1]])` aus; falsch geschrieben ist dieser `for-each`, und der Fehler steht in seiner Zeile 2:

```fuga finding=E-FORM-03@2
(|> [1]
  (for-each [x]))
```

Die Kette rechnet, was sie ausschreibt, auch den Zustand: Hier zählt `prev` in jedem Tick um eins weiter, und die Werte sind 1, 2, 3:

```fuga clean value=1,2,3 ticks=3
(let [n (|> (prev n 0) (+ 1))]
  n)
```

Ebenso über einen Swap: Der `for-each`, den die Kette ausschreibt, findet seine Elemente wieder wie jeder andere ([[SWAP-07]]), und die Zähler laufen weiter:

```fuga clean value=[1|2],[2|4],[3|6],[4|8]
(|> [1 2] (for-each [x] (let [c (+ (prev c 0) x)] c)))
;; === swap 2
(|> [1 2] (for-each [x] (let [c (+ (prev c 0) x)] c)))
```

Der Leser setzt den Aufruf an die Stelle der Kette ([[70-modules]]), und der Prüfer findet, was er dort fände. Eine `Seq` ist kein Ziel von `append` ([[COLL-65]]), und zwei Sammlungen haben verschiedene Längen ([[EACH-10]]):

```fuga finding=E-SAMMLUNG-08@1
(append (|> 3 (range)) [1])
```

```fuga finding=W-HINWEIS-05@1 value=[0|8]
(for-each [i (|> 2 (range)) x [7 8 9]] (* i x))
```

Ebenso an Rastern: zwei verschiedene Größen ([[RASTER-22]]), ein Raster als Bedingung, auch über den Startwert von `iterate` ([[GPU-30]]), Texel aus `Int` unter einem Filter ([[GPU-40]]) und eine übergangene Instanz von `Lerp` ([[RASTER-75]]); zwei Raster gleicher Art stehen in den Zweigen eines `if`:

```fuga finding=E-GROESSE-01@1
(+ (|> (vox 0 2 2) (generate (fn [p] 1.0)))
   (generate (vox 1 2 2) (fn [p] 1.0)))
```

```fuga finding=E-LIFT-01@2
(|> (generate (vox 2 1 1) (fn [p] true))
    (iterate 2 (fn [t i] (if t t t))))
```

```fuga finding=E-LIFT-01@2
(let [ps (pool Float :capacity 8)]
  (if (< 0 (|> ps (count))) 1 2))
```

```fuga finding=E-GPU-14@1 size=2x1
(sample (|> (rel 1.0) (generate (fn [p] 1))) (vec2 0.5 0.5))
```

```fuga finding=W-HINWEIS-17@3 size=2x1
(defrecord Ton (h Float) (s Float))
(instance Lerp Ton (lerp [a b w] (if (< w 0.5) a b)))
(sample (|> (rel 1.0) (generate (fn [p] (Ton :h 0.9 :s 1.0)))) (vec2 0.5 0.5))
```

```fuga clean value=2x1x1[0.25;0.75]
(if true
    (|> (vox 2 1 1) (generate (fn [p] p.uvw.x)))
    (generate (vox 2 1 1) (fn [p] 2.0)))
```

An Events: Zustand über ihnen ([[EACH-31]]) und Zustand aus Nachrichten von außen ([[ISLAND-37]]) sieht er auch, wo eine Kette sie weiterreicht; `n` ist hier eine Zahl, und der Körper liest keine Events ([[EVERY-11]]):

```fuga finding=E-ZUSTAND-01@2
(Pen stift)
(for-each [e (|> (port stift pen) (for-each [x] 1)) :key e] (let [n (+ (prev n 0) 1)] n))
```

```fuga finding=W-HINWEIS-20@2 value=0
(Pen stift)
(let [s (+ (prev s 0) (|> (port stift pen) (count)))] s)
```

```fuga clean value=0,2,2
(defisland ohr :tick 120 :out [(beat (Events Float))] (send 1.0 -> beat))
(let [n (|> (port ohr beat) (count))]
  (every-when true n))
```

Der Anfang einer Kette geht an ihren ersten Aufruf: Ist der ein `defop`, ist die Funktion sein Delegate ([[ID-06]]), an einer Funktion des Programms nicht:

```fuga finding=W-HINWEIS-16@2 open=small-instances
(defop d [(h (Fn [Int] Bool))] -> Bool (h 1))
(|> (fn [x] (= (new-id) (new-id x))) (d))
```

```fuga clean value=false
(let [ap (fn [g] (g 1))]
  (|> (fn [x] (= (new-id) (new-id x))) (ap)))
```

Auch das Ziel hinter `:into` liest er durch die Kette: ob es ein Feld `depth` hat ([[DRAW-51]]) und welche Texel ([[DRAW-93]]), am Namen und an der Stelle selbst:

```fuga finding=E-ZEICHNEN-07@3 size=2x2
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      z (|> m (draw :fragment (fn [f i] (rgb 1.0 1.0 1.0))))]
  (draw m :into z :depth true :fragment (fn [f i] (rgb 1.0 0.0 0.0))))
```

```fuga finding=E-ZEICHNEN-07@2 size=2x2
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])]
  (draw m :into (|> m (draw :fragment (fn [f i] (rgb 1.0 1.0 1.0)))) :depth true :fragment (fn [f i] (rgb 1.0 0.0 0.0))))
```

```fuga finding=E-ZEICHNEN-08@1 size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      :into (|> (rel 1.0) (generate (fn [p] 0.5)))
      :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
```

Ein Salz, das die Kette gibt, ist ein Salz: `random` bekommt hier `p.px`, liest also den Ort des Texels ([[RAND-08]]):

```fuga clean value=2x1x1[0.0;0.0]
(generate (vox 2 1 1) (fn [p] (* 0.0 (|> p.px (random)))))
```

Bei mehreren Gliedern steht im letzten alles, was davor steht: `(|> p.px.x (hash) (random))` ist `(random (hash p.px.x))`. Das Salz liest also auch hier den Ort; `(vox 2 1 1)` in der Kette ist kein Texel, und den Fehler hat nur das Raster im Delegate ([[GPU-84]]); jede der zwei Listen von `history` steht im GPU-Körper ([[STATE-03]]); und `(not (is (prev ph (Nass)) Trocken))` ist eine Kante von Hand ([[STATE-17]]):

```fuga clean value=2x1x1[0.0;0.0]
(generate (vox 2 1 1) (fn [p] (* 0.0 (|> p.px.x (hash) (random)))))
```

```fuga finding=E-GPU-04@1 size=2x1
(generate (rel 1.0) (fn [p] (|> 2 (vox 1 1) (fill 1.0))))
```

```fuga finding=E-GPU-04@4,E-GPU-04@5
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (for-each [p ps]
    (|> p
        (history :depth 2)
        (history :depth 3)
        (count))))
```

```fuga finding=W-HINWEIS-21@3 value=false,false,true,false
(defenum Farbe (Nass) (Trocken))
(let [t (+ (prev t 0) 1) ph (if (< t 3) (Nass) (Trocken))]
  (and (|> (prev ph (Nass)) (is Trocken) (not)) true (is ph Trocken)))
```

Eine Kette, die den Aufruf eines Records, eines Falls oder eines anderen großgeschriebenen Namens ausschreibt, ist auf oberster Ebene eine Deklaration wie er ([[TICK-05]], [[REC-15]]):

```fuga clean open=library
1
(|> 1 (Foo 1))
```

```fuga clean open=library
(defenum E (A Int) (B))
(|> 1 (A))
```

In der Deklaration, die eine Kette ausschreibt, darf wieder eine stehen:

```fuga clean value=2.0
(|> x (Control :default (|> 1.0 (+ 1.0))))
(control x)
```

Welchen Namen ein Wort nennt, sagt seine Stelle in dem Aufruf, den die Kette ausschreibt: `p/hell` steht dort hinter `control` und meint das Control des Moduls `pult` ([[MOD-21]]), auch neben einem `defop` desselben Namens:

```fuga clean value=1.5
(use pult :as p)
(defop hell [] -> Int 1)
(|> p/hell (control) (+ 0.5))
;; ---
(module pult)
(Control hell :default 1.0)
```

Ebenso, was `port` liest und worin ein `if` nach einem Trigger fragt; vor der ersten Nachricht ist `x` sein `:init` ([[PORT-20]]):

```fuga clean value=2.5,3.0
(use pult :as p)
(if (|> p/los (fired?)) 0.0 (+ (|> p/a (port x)) 2.0))
;; ---
(module pult)
(Trigger los)
(defisland a :tick 60 :out [(x Float :init 0.5)] (send 1.0 -> x))
```

Mit `:as` heißt das Control nur `p/hell`; `hell` ohne Vorsatz sieht das Wurzelmodul auch in der Kette nicht ([[MOD-13]]):

```fuga finding=E-NAME-07@2
(use pult :as p)
(|> hell (control))
;; ---
(module pult)
(Control hell :default 1.0)
```

Auch `readback` und `send` sind Glieder: Der Startwert von `readback` hat keinen eigenen Zustand ([[GPU-58]]) und fehlt nicht ([[GPU-49]]), und `p` ist ein Ausgang von `main` ([[PORT-32]]):

```fuga finding=E-REIN-05@2
(defop z [] -> Float (let [n (+ (prev n 0.0) 1.0)] n))
(|> (mean (generate (vox 2 1 1) (fn [p] 1.0)) :else 0.0) (readback (z)))
```

```fuga finding=E-GPU-13@1
(|> 1.0 (readback))
```

```fuga clean value=0,1,1
(|> 1 (send -> p))
(port main p :init 0)
```

Das gilt auch, wenn danach noch ein Glied kommt:

```fuga clean value=0,1,1
(|> 1 (send -> p) (do))
(port main p :init 0)
```

Ein Wert auf der GPU in einer anderen Island als `main` steht auch in einer Kette für den Prüfer da (Kasten `island-rasters` in [[67-rasters]]):

```fuga clean open=island-rasters
(defisland a :tick 60
  (|> (vox 2 1 1) (generate (fn [p] 1.0))))
```

Wie jeder Kopf einer Umschreibung verdeckt eine Bindung `|>` ([[LET-11]]); dann ist es der Aufruf ihres Werts, und der Wert ist 3:

```fuga clean value=3
(let [|> (fn [a b] (+ a b))]
  (|> 1 2))
```

Auch ein Glied ist dann ein Aufruf, und was in ihm steht, prüft `check` auch in einer Kette, die keine ist ([[FIND-09]]):

```fuga finding=E-FORM-03@2,E-TYP-09@2
(let [derive (fn [a b] a)]
  (|> 1 (derive (not 1)) 5))
```

```fuga finding=E-FORM-03@2,E-TYP-09@2
(let [cond (fn [a b] a)]
  (|> 1 (cond (not 1)) 5))
```

```fuga finding=E-FORM-03@1
(|> 1 (derive (not 1)) 5)
```

## Modell

```python
BINDING = ('let', 'fn', 'for-each', 'match', 'xfade')     # the forms that bind names in an expression (FIND-10)


def piped(node, is_form):
    """(|> a (f b) (g c)) written out: (g (f a b) c), the value in the first place of each call; in a for-each the
    collection of the first binder that has none. None where the chain holds no call, a form other than for-each
    (DEFOP-32), or a for-each with no binder free."""
    if len(node.items) < 3:
        return None
    value = node.items[1]
    for e in node.items[2:]:
        if is_blank(e):                                  # a step that is not written yet is a call without its operator (HOLE-03)
            e = Seq('(', (e,), e.line, e.path)
        if not (is_call(e) and (is_name(e.items[0]) or is_blank(e.items[0]))):
            return None
        if e.items[0].text == 'for-each' and is_form(e) and len(e.items) > 1 and free_binder(e.items[1], value) is not None:
            value = Seq('(', (e.items[0], free_binder(e.items[1], value)) + e.items[2:], e.line, e.path)
        elif is_form(e):
            return None
        else:
            value = Seq('(', (e.items[0], value) + e.items[1:], e.line, e.path)
    return value


def free_binder(vector, value):
    """The binders of a for-each with the value as the collection of the first that has none; None where none is free."""
    if not (isinstance(vector, Seq) and vector.open == '['):
        return None
    items, k = vector.items, 0
    while k < len(items):
        following = items[k + 1:]
        if is_keyword(items[k]) or following and not is_keyword(following[0]):
            k += 2
        else:
            return Seq('[', items[:k + 1] + (value,) + items[k + 1:], vector.line, vector.path)
    return None


def expressions_in_chain(node, form):
    """The expressions in a chain that is not written as one (FIND-09): its value and what stands in its steps, also in one
    that is itself a chain. form: does the language mean a form with this step, and not a name of the program?"""
    value = node.items[1:2] if len(node.items) > 2 else ()        # one alone may be the value or a step
    out = list(value)
    for e in node.items[1 + len(value):]:
        head = e.items[0].text if is_call(e) and form(e) else None
        out += ([e] if not is_call(e) else [] if head in (*BINDING, *DEFINITIONS) else expressions_in_cond(e) if head == 'cond'
                else expressions_in_chain(e, form) if head == '|>' else e.items[1:])
    return tuple(out)


@scanner('|>')
def scan_pipe(node, scope, owner, facts):
    form = lambda e: e.items[0].text in KERN_FORMS and (e.items[0].text in CORE_FORMS or resolve(e.items[0], scope, owner).binding is None)
    whole = piped(node, form)
    if whole is None:
        facts.malformed.append((node.line, '|> ist nicht als (|> wert (f a …) …) aus Aufrufen und for-each geschrieben'))
        return apart(node, expressions_in_chain(node, form), scope, owner, facts)
    facts.note('chains', (node, whole))                  # the reader puts the call in its place (chapter 70)
    scan(whole, scope, owner, facts)
```
