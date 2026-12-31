---
type: chapter
title: "Werte und Rechnungen auf der GPU"
status: draft
date: 2026-12-14
needs:
  - "[[62-effects]]"
  - "[[63-transitions]]"
  - "[[64-collections]]"
---
# Werte und Rechnungen auf der GPU

Das Kapitel bringt die Regeln des Pakets Raster und GPU ([[ADR-0058]]) dazu, wo ein Wert liegt und wo gerechnet wird (W7, kern 6.3, kern 9.2 und 9.4): welche Werte auf der GPU liegen, welche Stellen GPU-Körper sind, was dort nicht geht, wie Schleifen dort begrenzt sind und wie ein Wert mit `readback` zurück auf die CPU kommt. Was ein Raster ist, wie `generate` rechnet, wie geliftet wird und was Größen, Randregeln, Formate und `sample` sind, steht in [[67-rasters]].

## Werte auf der GPU

Ein Raster ist im Modell seine Größe und seine Texel in Zeilenfolge ([[RASTER-55]]): in einer Zeile nach steigendem `x`, die Zeilen nach steigendem `y`, in einem Volumen die Schichten nach steigendem `z`. Ein Raster mit null Dimensionen, ein Wert auf der GPU, hat genau einen Texel. In den Beispielen steht vor den Texeln die Größe, Breite mal Höhe und, bei einem Volumen, Tiefe; zwischen zwei Texeln einer Zeile steht `;`, zwischen zwei Zeilen `|` und zwischen zwei Schichten `||`. Das Raster `[1.0 2.0 | 3.0 4.0]` aus dem Dokument des Pakets steht so als `2x2[1.0;2.0|3.0;4.0]`, ein Wert auf der GPU als `gpu[2.5]`, ein Pool auf der GPU als `gpu<1|_|3>` ([[48-for-each]]). Ein Leerzeichen trennt dort die Ticks; deshalb steht keines darin.

```python
from dataclasses import dataclass


@dataclass(frozen=True)
class Raster:
    """A raster: its size, () for a value on the GPU with no dimension, (w, h) for a texture, (w, h, d) for a volume;
    its texels in the order of the rows (RASTER-55)."""
    size: tuple
    texels: tuple

    def __str__(self):
        if not self.size:
            return f'gpu[{show_value(self.texels[0])}]'
        return 'x'.join(str(n) for n in self.size) + '[' + in_rows(self.texels, self.size) + ']'


def in_rows(texels, size):
    """The texels as the examples write them: ; between two of a row, | between two rows, || between two layers."""
    if len(size) == 1:
        return ';'.join(show_value(t) for t in texels)
    step = len(texels) // size[-1]
    return ('|' * (len(size) - 1)).join(in_rows(texels[i:i + step], size[:-1]) for i in range(0, len(texels), step))
```

![[GPU-01]]

![[GPU-02]]

![[GPU-03]]

![[GPU-04]]

![[GPU-79]]

![[GPU-80]]

![[GPU-81]]

![[GPU-82]]

## Was der Typ über einen Wert auf der GPU zeigt

Für viele Regeln muss der Prüfer wissen, ob an einer Stelle ein Raster steht oder ein Pool auf der GPU, bevor das Programm läuft. Ein Raster zeigt der Typ, mit der Zahl seiner Dimensionen ([[RASTER-91]]). Ein Pool hat auf der CPU und auf der GPU denselben Typ; wo er liegt, sieht der Prüfer am Text: an einem Pool ohne `:domain :cpu` und an `filter`, `append` und `for-each` über ihn ([[64-collections]]).

Die Beispiele zeigen es an einer Bedingung, die ein Raster ist ([[GPU-30]]): durch `prev`, durch ein `if`, durch den Körper eines `let`, durch `not` und durch einen Operator, den das Programm definiert:

```fuga finding=E-LIFT-01@1 size=2x1
(let [s (prev s (generate (rel 1.0) (fn [p] true)))] (if s 1.0 2.0))
```

```fuga finding=E-LIFT-01@1 size=2x1
(if (if true (generate (rel 1.0) (fn [p] true)) (generate (rel 1.0) (fn [p] false))) 1.0 2.0)
```

```fuga finding=E-LIFT-01@1 size=2x1
(if (let [a 1] (not (generate (rel 1.0) (fn [p] true)))) 1.0 2.0)
```

```fuga finding=E-LIFT-01@2 size=2x1
(defop f [(x Bool)] -> Bool (not x))
(if (f (generate (rel 1.0) (fn [p] true))) 1.0 2.0)
```

Haben die Zweige eines `if` verschiedene Typen, ist das der Fehler, und es hat selbst keinen mehr:

```fuga finding=E-TYP-09@1 size=2x1
(if (if true (generate (rel 1.0) (fn [p] true)) (generate (vox 2 1 1) (fn [p] true))) 1.0 2.0)
```

Im Delegate von `iterate` hat der bisherige Wert den Typ des Startwerts; der zweite Parameter, die Nummer des Schritts, ist ein `Int`:

```fuga finding=E-LIFT-01@1 size=2x1
(iterate (generate (rel 1.0) (fn [p] true)) 2 (fn [t i] (if t t t)))
```

```fuga clean value=2x1[false;false] size=2x1
(iterate (generate (rel 1.0) (fn [p] true)) 2 (fn [t i] (if (< i 1) (not t) t)))
```

Den Typ des Parameters eines `fn`, den niemand aufruft, legt nichts fest; hier ist der `fn` der Wert von `main`, und das ist `E-FUNKTION-02` ([[FN-32]]), ohne einen Befund dieses Kapitels:

```fuga finding=E-FUNKTION-02@1
(fn [t] (if t 1.0 2.0))
```

```python
def shown(node, facts):
    """What the type shows of a value on the GPU: the number of its dimensions, 0, 2 or 3, for a raster; 'pool' for a
    pool on the GPU; None for anything else."""
    typ = final_type(node, typing(facts))
    if shape(typ):
        return dict(zip(RASTERS, (0, 2, 3)))[typ.name]
    return 'pool' if pool_kind(node, facts) == 'gpu-pool' else None


def shows_raster(node, facts):
    """Is this a texture or a volume?"""
    return shown(node, facts) in (2, 3)
```

## GPU-Körper

![[GPU-05]]

Ein GPU-Körper rechnet, was in ihm steht, und was er aufruft: den Körper eines `defop`, den einer Methode in der Instanz, die der Aufruf nimmt ([[IFACE-11]]), den der Instanzen von `Lerp`, mit denen die Bibliothek mischt, und den einer Funktion, für die ein Name in ihm steht, ob ein `let` in ihm oder außerhalb ihn bindet und über wie viele Namen: eines `fn` oder des `defop` oder der Methode, deren bloßer Name sie ist ([[FN-05]]). Was dort nicht geht, meldet der Prüfer am Aufruf im GPU-Körper ([[GPU-23]], [[GPU-25]]); was im GPU-Körper selbst steht, an seiner Stelle. Der Prüfer sammelt deshalb zu jedem GPU-Körper die Körper, die er erreicht, jeden mit der Zeile des Aufrufs, über den er ihn erreicht.

Im Körper eines generischen `defop` sagt der Typ allein nicht, welche Instanz der Aufruf einer Methode nimmt; der Prüfer nimmt sie, wenn alle Aufrufe des `defop` dieselbe festlegen ([[GPU-80]]), und hält sonst an (Kasten `signatures` in [[20-expressions]]):

```fuga finding=E-GPU-04@5 size=2x1
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell String (hell [x] (if (= x "a") 1.0 0.0)))
(instance Hell Float (hell [x] x))
(defop je [(x s)] -> Float :where [(Hell s)] (hell x))
(generate (rel 1.0) (fn [p] (je "a")))
```

```fuga clean open=signatures size=2x1
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell String (hell [x] (if (= x "a") 1.0 0.0)))
(instance Hell Float (hell [x] x))
(defop je [(x s)] -> Float :where [(Hell s)] (hell x))
(let [a (je "a")] (generate (rel 1.0) (fn [p] (+ a (je p.uv.x)))))
```

Gefragt ist das nur, wo ein GPU-Körper die Methode nennt. Hier nennt sie der `fold` auf der CPU, und der GPU-Körper liest nur, was er ergibt:

```fuga clean value=2x1[4.5;4.5] size=2x1
(definterface Z [t] (zu [(a t) (b t)] -> t))
(instance Z Int (zu [a b] (+ a b)))
(instance Z Float (zu [a b] (+ a b)))
(defop alle [(xs (List s)) (z s)] -> s :where [(Z s)] (fold z xs zu))
(let [n (+ (float (alle [1 2] 0)) (alle [1.5] 0.0))] (generate (rel 1.0) (fn [p] n)))
```

Einen generischen Operator, den niemand aufruft, gibt es zu keinem Typ, und kein GPU-Körper in ihm läuft ([[GPU-80]]):

```fuga clean value=1
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell Float (hell [x] x))
(instance Hell Int (hell [n] 1.0))
(defop zeig [(s t)] -> (Texture Float) :where [(Hell t)] (generate (rel 1.0) (fn [p] (hell s))))
1
```

Ein Aufruf, der selbst falsch ist, führt zu keiner Instanz, und es bleibt bei seinem Fehler:

```fuga finding=E-AUFRUF-01@4 size=2x1
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell Float (hell [x] x))
(instance Hell Int (hell [n] 1.0))
(defop f [(n Int)] -> Float (hell n 1))
(generate (rel 1.0) (fn [p] (f 3)))
```

Ein Aufruf über ein Raster liftet eine Methode wie einen Operator ([[RASTER-31]]), und ihr Körper rechnet je Texel:

```fuga finding=E-GPU-04@4 size=2x1
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell Float (hell [x] (if (= "a" "b") 1.0 x)))
(instance Hell Int (hell [n] 1.0))
(hell (generate (rel 1.0) (fn [p] p.uv.x)))
```

Ein Wert auf der GPU nimmt die Instanz seines Texels ([[GPU-79]]):

```fuga finding=E-GPU-04@4 size=2x1
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell Float (hell [x] (if (= "a" "b") 1.0 x)))
(instance Hell Int (hell [n] 1.0))
(let [m (mean (generate (rel 1.0) (fn [p] p.uv.x)) :else 0.0)] (generate (rel 1.0) (fn [p] (hell m))))
```

Auch was in der Bibliothek mischt, `lerp`, `mix`, `xfade` und `smooth`, ruft die Instanzen von `Lerp` auf, die das Programm schreibt ([[IFACE-28]]), und der Prüfer folgt ihm wie dem Aufruf einer Methode:

```fuga finding=E-GPU-04@4 size=2x1
(defrecord Stufe (n Float))
(instance Lerp Stufe (lerp [a b w] (if (= "a" "b") a b)))
(generate (rel 1.0) (fn [p]
  (let [s (mix (Stufe :n p.uv.x) (Stufe :n 1.0) 0.5)]
    s.n)))
```

Mischt es Feld für Feld oder Teil für Teil, ruft es die Instanz jedes Teils auf; hier ist nur die von `Hell` falsch:

```fuga finding=E-GPU-04@9 size=2x1
(defrecord Stufe (n Float))
(defrecord Hell (h Float))
(defrecord Bild (s Stufe) (h Hell))
(instance Lerp Stufe (lerp [a b w] (Stufe :n (+ a.n b.n))))
(instance Lerp Hell (lerp [a b w] (if (= "a" "b") a b)))
(derive Lerp Bild)
(generate (rel 1.0) (fn [p]
  (let [b (Bild :s (Stufe :n p.uv.x) :h (Hell :h 1.0))
        m (lerp b b 0.5)]
    m.s.n)))
```

Über Rastern mischt es Texel für Texel, und die Instanz des Texels rechnet je Texel ([[FADE-52]]); eine Instanz für das Raster selbst nicht ([[RASTER-32]]):

```fuga finding=E-GPU-04@3 size=2x1
(defrecord Stufe (n Float))
(instance Lerp Stufe (lerp [a b w] (if (= "a" "b") a b)))
(let [s (lerp (generate (rel 1.0) (fn [p] (Stufe :n p.uv.x))) (generate (rel 1.0) (fn [p] (Stufe :n 1.0))) 0.5)]
  s.n)
```

```fuga finding=E-GPU-04@3 size=2x1
(defrecord Stufe (n Float))
(instance Lerp Stufe (lerp [a b w] (if (= "a" "b") a b)))
(let [s (smooth (generate (rel 1.0) (fn [p] (Stufe :n p.uv.x))) 0.5)]
  s.n)
```

```fuga finding=E-GPU-04@4 size=2x1
(defenum Seite (Links) (Rechts))
(defrecord Stufe (n Float))
(instance Lerp Stufe (lerp [a b w] (if (= "a" "b") a b)))
(let [s (xfade (Links)
          ((Links) (generate (rel 1.0) (fn [p] (Stufe :n p.uv.x))))
          ((Rechts) (generate (rel 1.0) (fn [p] (Stufe :n 1.0)))))]
  s.n)
```

```fuga clean value=2x1[0.0;0.0] size=2x1
(defenum Seite (Links) (Rechts))
(instance Lerp (Texture Float) (lerp [a b w] (if (= "a" "b") a b)))
(xfade (Links) ((Links) (fill (rel 1.0) 0.0)) ((Rechts) (fill (rel 1.0) 1.0)))
```

Ruft auch die CPU den `defop` auf, zählt für den GPU-Körper nur, was texelweise rechnet, und für die CPU nur das andere. Hier mischt die Instanz auf der CPU und die Bibliothek je Texel:

```fuga clean value=2x1[4.5;4.5] size=2x1
(defrecord Stufe (n Float))
(instance Lerp Stufe (lerp [a b w] (Stufe :n (+ a.n b.n))))
(defop halb [(a t) (b t)] -> t :where [(Lerp t)] (mix a b 0.5))
(let [s (halb (Stufe :n 1.0) (Stufe :n 2.0))]
  (+ s.n (halb (fill (rel 1.0) 1.0) (fill (rel 1.0) 2.0))))
```

Hier rechnet dieselbe Instanz an beiden Orten, auf der CPU mit einem Raster in einer Schleife ([[GPU-46]]) und je Texel im GPU-Körper:

```fuga finding=E-SCHLEIFE-02@2,E-GPU-04@3,E-SCHLEIFE-02@3 size=2x1
(defrecord Stufe (n Int))
(instance Lerp Stufe (lerp [a b w] (let [f (iterate (fill (rel 1.0) 1.0) a.n (fn [t i] (* t 0.5)))] b)))
(defop halb [(a t) (b t)] -> t :where [(Lerp t)] (mix a b 0.5))
(let [s (halb (Stufe :n 1) (Stufe :n 2))
      r (halb (fill (rel 1.0) (Stufe :n 1)) (fill (rel 1.0) (Stufe :n 1)))] s.n)
```

Auf der CPU rechnet eine Instanz nur, wo ein Aufruf ihr dort den Typ gibt. Hier geben ihn beide Aufrufe von `halb` je Texel, einer angehoben über ein Raster und einer im GPU-Körper; der Körper der Instanz hat darum keinen Befund an seiner eigenen Zeile:

```fuga finding=E-GPU-04@3,E-SCHLEIFE-02@3,E-GPU-04@5,E-SCHLEIFE-02@5 size=2x1
(defrecord Stufe (n Int))
(instance Lerp Stufe (lerp [a b w] (let [f (iterate (fill (rel 1.0) 1.0) a.n (fn [t i] (* t 0.5)))] b)))
(defop halb [(a t) (b t)] -> t :where [(Lerp t)] (mix a b 0.5))
(let [r (halb (fill (rel 1.0) (Stufe :n 1)) (fill (rel 1.0) (Stufe :n 1)))]
  (+ r.n (generate (rel 1.0) (fn [p] (let [s (halb (Stufe :n 1) (Stufe :n 2))] s.n)))))
```

Auch hier ruft die CPU `halb` nur mit `Float` auf, und `texel` in der Instanz ist kein Fehler; der Prüfer hält nur an, weil er für den GPU-Körper die Instanz nicht kennt:

```fuga clean open=signatures size=2x1
(defrecord Bild (t (Texture Float)) (n Float))
(instance Lerp Bild (lerp [a b w] (if (< (texel a.t (ivec2 0 0)) 0.5) a b)))
(defop halb [(a t) (b t)] -> t :where [(Lerp t)] (mix a b 0.5))
(let [r (fill (rel 1.0) 0.25) k (halb 1.0 2.0)]
  (generate (rel 1.0) (fn [p] (let [s (halb (Bild :t r :n p.uv.x) (Bild :t r :n 1.0))] (+ k s.n)))))
```

Gibt die CPU ihm den Typ der Instanz, hat ihr Körper den Befund, auch über einen zweiten `defop` und wo ein `fn` mischt:

```fuga finding=E-SCHLEIFE-02@2,E-GPU-04@6,E-SCHLEIFE-02@6 size=2x1
(defrecord Stufe (n Int))
(instance Lerp Stufe (lerp [a b w] (let [f (iterate (fill (rel 1.0) 1.0) a.n (fn [t i] (* t 0.5)))] b)))
(defop halb [(a t) (b t)] -> t :where [(Lerp t)] (let [f (fn [w] (mix a b w))] (f 0.5)))
(defop ganz [(a t) (b t)] -> t :where [(Lerp t)] (halb a b))
(let [s (ganz (Stufe :n 1) (Stufe :n 2))]
  (+ s.n (generate (rel 1.0) (fn [p] (let [s (ganz (Stufe :n 1) (Stufe :n 2))] s.n)))))
```

Ebenso rechnet auf der CPU nur die Methode, deren Typ ein Aufruf dort hat. `texel` steht hier nur je Texel:

```fuga clean value=2x1[1.25;1.75] size=2x1
(defrecord Bild (t (Texture Float)) (n Float))
(definterface Wahl [t] (nimm [(a t)] -> t))
(instance Wahl Bild (nimm [a] (if (< (texel a.t (ivec2 0 0)) 0.5) a a)))
(instance Wahl Float (nimm [a] a))
(let [r (fill (rel 1.0) 0.25) k (nimm 1.0)]
  (generate (rel 1.0) (fn [p] (let [s (nimm (Bild :t r :n p.uv.x))] (+ k s.n)))))
```

Lässt ein Loch offen, welche Instanz ein Aufruf auf der CPU nimmt ([[HOLE-03]]), bekommt keine von ihnen dafür einen Befund:

```fuga clean value=_ size=2x1 unfinished=5
(defrecord Bild (t (Texture Float)) (n Float))
(definterface Wahl [t] (nimm [(a t)] -> t))
(instance Wahl Bild (nimm [a] (if (< (texel a.t (ivec2 0 0)) 0.5) a a)))
(instance Wahl Float (nimm [a] a))
(let [r (fill (rel 1.0) 0.25) k (nimm _)]
  (generate (rel 1.0) (fn [p] (let [s (nimm (Bild :t r :n p.uv.x))] (+ k s.n)))))
```

Hält eine Funktion sich selbst, folgt der Prüfer jeder genau so, wie sie steht. Hier gibt `um` der Funktion darunter eine andere, als es bekommt, und das `if` rechnet darum nie auf der GPU:

```fuga clean value=2x1[1.0;1.0] size=2x1
(let [um   (fn [f] (fn [q] (f (fn [p] 1.0))))
      ruf  (fn [h] (h (fn [p] (if (= "a" "b") 1.0 2.0))))
      zwei (fn [d] (ruf (um (um d))))]
  (zwei (fn [q] (generate (rel 1.0) q))))
```

Daran ändert ein Fehler an einer anderen Stelle nichts:

```fuga finding=E-TYP-09@4 size=2x1
(let [um   (fn [f] (fn [q] (f (fn [p] 1.0))))
      ruf  (fn [h] (h (fn [p] (if (= "a" "b") 1.0 2.0))))
      zwei (fn [d] (ruf (um (um d))))]
  (+ 1 true)
  (zwei (fn [q] (generate (rel 1.0) q))))
```

Und ein Loch auch nicht, neben dem der Prüfer nicht jeden Typ kennt:

```fuga clean value=_ size=2x1 unfinished=1
(let [um   (fn [f] (fn [q] (f (fn [p] (+ _ 1.0)))))
      ruf  (fn [h] (h (fn [p] (if (= "a" "b") 1.0 2.0))))
      zwei (fn [d] (ruf (um (um d))))]
  (zwei (fn [q] (generate (rel 1.0) q))))
```

Das kommt immer zu einem Ende, wo die Typen passen und kein Name im Kreis steht. Sonst kann ein `fn` sich selbst ohne Ende bekommen, und der Prüfer hört auf, sobald ein Aufruf, der nicht zu seiner Funktion passt, eine übergibt, die sich selbst hält:

```fuga finding=E-TYP-09@1
(let [x (fn [y] (y (fn [z] (y z))))] (x x))
```

```fuga finding=E-KAUSAL-01@1,E-REIN-01@1
(let [x (fn [y] (prev y (x x)))] x)
```

Einen Record ohne `(derive Lerp …)` mischt niemand Feld für Feld ([[IFACE-28]]); hier fehlt nur die Instanz:

```fuga finding=E-TYP-12@4 size=2x1
(defrecord Stufe (n Float))
(instance Lerp Stufe (lerp [a b w] (if (= "a" "b") a b)))
(defrecord Bild (s Stufe))
(generate (rel 1.0) (fn [p] (let [m (mix (Bild :s (Stufe :n 1.0)) (Bild :s (Stufe :n p.uv.x)) 0.5)] m.s.n)))
```

Legen die Aufrufe eines generischen `defop` verschiedene Instanzen fest, hält der Prüfer an derselben Stelle an wie bei einer Methode, auch wenn für einen davon die Bibliothek selbst mischt; ruft ihn niemand auf, läuft kein GPU-Körper in ihm:

```fuga clean open=signatures size=2x1
(defrecord Stufe (n Float))
(instance Lerp Stufe (lerp [a b w] (if (= "a" "b") a b)))
(defop halb [(a t) (b t)] -> t :where [(Lerp t)] (mix a b 0.5))
(let [s (halb (Stufe :n 0.0) (Stufe :n 1.0))]
  (generate (rel 1.0) (fn [p] (halb s.n p.uv.x))))
```

```fuga clean value=1 size=2x1
(defrecord Stufe (n Float))
(instance Lerp Stufe (lerp [a b w] (if (= "a" "b") a b)))
(defop halb [(a t) (b t)] -> (Texture t) :where [(Lerp t)] (generate (rel 1.0) (fn [p] (mix a b 0.5))))
1
```

```python
GPU_BODIES = []           # functions(facts) giving the expressions that are the body of a GPU body, each a body or the fn that has it, or its name (chapter 67)


def bodies_written(facts):
    """The places of the GPU bodies as the text writes them."""
    return [node.path for hook in GPU_BODIES for node in hook(facts)]


def computed_on_the_gpu(facts):
    """The GPU bodies and what a call in one reaches (computed_per_element), also those of the functions that come there as a
    value. A call that lifts a defop or a method computes its body per texel (GPU-05), and so does an instance of Lerp with
    which the library mixes texel by texel (FADE-52)."""
    if 'on-the-gpu' not in facts.notes:                   # once: every rule on GPU bodies asks for it, at many places
        facts.notes['on-the-gpu'] = computed_per_element([node for hook in GPU_BODIES for node in hook(facts)], facts, bodies_lifted(facts))
    return facts.notes['on-the-gpu']


def gpu_bodies(facts):
    """The same, each only as (its place, its line)."""
    return [(place, line) for place, worth, line in computed_on_the_gpu(facts)]


def lifts(place, facts):
    """Is the call at this place lifted over a raster, a value on the GPU too (RASTER-30)?"""
    return any(node.path == place and shape(final_type(node, typing(facts))) for node, items in typing(facts).lifts)


def texel_by_texel(typ, use, facts):
    """Does the library mix this type there texel by texel: a raster without an instance of its own (FADE-52), or in a call that is lifted?"""
    return ('Lerp', show_type(typ)) not in facts.notes['instance-of'] if shape(typ) else lifts(use.path[:-1], facts)


def behind_names(node, facts, seen=()):
    """The expression a name stands for, which a let binds to it, also through further names; any other node is itself."""
    e = None if node.path in seen else bound_expression(node, facts)
    return node if e is None else behind_names(e, facts, seen + (node.path,))


def types_fixed(use, facts):
    """For each type variable of what this use names the type its place fixes."""
    given = typing(facts).facts.notes.get('instantiated', {})
    return given.get(use.path, given.get(use.path[:-1], {}))


def types_at_use(use, facts, worth=None):
    """The types the place of this use fixes for the type variables that choose where the name leads (choosing), in a defop
    also through what its calls give, each with these calls (at_calls); or only what they are in one call of it (worth,
    from bodies_computed)."""
    types = choosing(use, types_fixed(use, facts), facts).values()
    return ([there for typ in types for there in ((typ, ()), *at_calls(typ, use.path, facts))] if worth is None
            else [(substituted(typ, dict(worth)), ()) for typ in types])


def ways_and_calls(use, facts, texels=None, worth=None):
    """The ways the name at this use may go, each as the forms it leads to (led_to in PURE-31): the defop; of several
    methods each whose instance is for a type the place has (IFACE-11); where the library mixes, for each type the place
    has the methods of all the instances that compute there, which may be none (instances_at). Each with the calls that give
    the type. texels: only for the types it mixes texel by texel, or only for the others. worth: see types_at_use."""
    forms, types, found = led_to(use, facts), types_at_use(use, facts, worth), []
    if use.binding is not None and len(forms) < 2:
        return [([form], ()) for form in forms]
    table, derived = facts.notes['instance-of'], facts.notes['derived']['Lerp']
    fields = {name: parts for name, parts in facts.notes['fields'].items() if name in derived}
    for typ, calls in types:
        if texels not in (None, texel_by_texel(typ, use, facts)):
            continue
        if use.binding is not None:
            own = instance_for(node_at(facts, use.binding.place).items[1].text, typ, table)
            taken = [] if own is None else [own]
        else:
            taken = instances_at('Lerp', typ, table, fields)
        way = [m for m in forms if any(lies_in(m.path, inst.path) for inst in taken)]
        if way if use.binding is not None else not type_variables(typ):       # what the calls give for them comes beside
            found.append((way, calls))
    return found


def ways_of(use, facts, texels=None, worth=None):
    """These ways, each once."""
    ways = [way for way, calls in ways_and_calls(use, facts, texels, worth)]
    return [way for i, way in enumerate(ways) if way not in ways[:i]]


def left_open(use, facts):
    """Does a hole leave open which instance the name at this use takes (HOLE-03)? Then it leads to none."""
    return any(ANY in parts_of(typ) for typ, calls in types_at_use(use, facts))


def not_known(path, facts):
    """May this form call what it gets, or leave it be (FIND-17): not_chosen, and a call of a method whose instance a hole leaves open?"""
    methods = [i.path for i in facts.notes.get('interfaces', [])]
    return not_chosen(path, facts) or any(u.binding is not None and u.binding.place in methods and left_open(u, facts)
                                          for use in facts.uses if use.path == path + (0,) for u in uses_behind(use, facts))


def left_parameters(path, facts):
    """The parameters that get what stands at this place, of each method its call may run where a hole leaves open which one."""
    return [b for call, head in facts.notes.get('calls', []) for k, e in enumerate(call.items[1:]) if e.path == path and not_known(call.path, facts)
            for method in led_to(uses_behind(head, facts)[-1], facts) for b in facts.bindings if b.place == method.path and b.index == k]


def may_put_there(path, facts):
    """May the call that gets what stands at this place compute it in a GPU body (FIND-17): one that is not chosen yet, or one
    that a hole may make a call of a method which does, or which gives it on?"""
    return not_chosen(path[:-1], facts) or any(
        u.path[-1] != 0 or any(lies_in(u.path, body) for body in bodies_written(facts)) for u in uses_of(left_parameters(path, facts), facts))


def all_ways(use, facts):
    """The same, and each way there may be where no type says one, as in a generic defop that nothing calls."""
    return ways_of(use, facts) or [[form] for form in led_to(use, facts) if not left_open(use, facts)] + [[]] * (use.binding is None)


def leads(use, facts):
    """The defops and the methods the name at this use may lead to, on any of these ways."""
    return [form for way in all_ways(use, facts) for form in way]


def alternatives(use, facts):
    """The defops and the methods the name at this use may lead to, in groups of which one runs in any case: alone where the
    types say which, together where a hole leaves it open, and then with None where the library may mix without them (FIND-17)."""
    forms, types = led_to(use, facts), choosing(use, types_fixed(use, facts), facts).values()
    if use.binding is not None and len(forms) < 2 or not any(ANY in parts_of(typ) for typ in types):
        return [[form] for form in forms]
    return [forms + [None] * (use.binding is None)]


def sure(use, facts):
    """Does no hole leave open where the name at this use leads? A defop is what it is, whatever a hole gives it."""
    return use.binding is not None and len(led_to(use, facts)) < 2 or not left_open(use, facts)


def one_way(use, facts, texels=None):
    """What the name at this use leads to where there is one way, nothing where there is none; where there are several, the model stops."""
    ways, stop = ways_of(use, facts, texels), f'welche Instanz {use.name} in Zeile {use.line} nimmt'
    if len(ways) > 1 and f'signatures: {stop}' not in facts.undetermined:
        leave_open(facts, 'signatures', stop)
    return ways[0] if len(ways) == 1 and sure(use, facts) else []


def called_from(place, facts, leading=one_way):
    """The bodies a call at this place reaches, each with the line of the call: of a defop or a method, of
    the instances of Lerp with which the library mixes there, and of a function a name there stands for, a fn or the bare
    name of a defop or a method, which is a fn that calls it (FN-05). leading: which ones a name leads to."""
    fns = {fn.path for fn, owner in facts.notes.get('fns', [])}
    heads = {id(head) for head in facts.notes.get('called', [])}
    bare = {use.path: use for use in facts.uses if id(use) not in heads}
    named = [(behind_names(node_at(facts, u.path), facts).path, u.line) for u in facts.uses if lies_in(u.path, place)]
    return ([(form.path, call.line) for call, head in facts.notes.get('calls', []) if lies_in(call.path, place) for form in leading(head, facts)]
            + [(form.path, use.line) for use in mixes(facts) if lies_in(use.path, place) for form in leading(use, facts)]
            + [(path, line) for path, line in named if path in fns]
            + [(form.path, line) for path, line in named if path in bare for form in leading(bare[path], facts)])


def functions_from(place, worth, facts):
    """The functions that the expression at this place gives, each as the place of the fn, the defop or the method, what the
    names are worth in its body, and the line where a name gives it, None for a fn.
    worth: pairs of a parameter, by its id, and the functions that come there, or of a type variable and its type."""
    known = facts.notes.setdefault('functions', {})      # asked once
    if (place, worth) not in known:
        known[place, worth] = frozenset()                # a call that must first be computed itself gives none
        known[place, worth] = frozenset(functions_given(place, worth, facts))
    return known[place, worth]


def functions_given(place, worth, facts):
    """The same, worked out: only a let, a fn, a name and the call of what gives a function give one (FN-29)."""
    node = node_at(facts, place)
    if isinstance(node, Seq):
        call = next(((call, head) for call, head in facts.notes.get('calls', []) if call.path == place), None)
        if call is not None:
            return [found for function in functions_from(call[1].path, worth, facts)
                    for found in functions_from(*bodies_of(function, facts, call[0], worth)[0], facts)]
        if built_in(node, facts) == 'fn':
            return [(place, frozenset(pair for pair in worth if isinstance(pair[0], str) or pair[0] in names_behind(place, facts)), None)]
        return functions_from(node.items[-1].path, worth, facts) if built_in(node, facts) in ('let', 'do', '|>') else []
    use = next((use for use in facts.uses if use.path == place and use.binding is not None), None)
    if use is None:
        return []
    if bound_by_let(use.binding, facts):
        return functions_from(bound_expression(node, facts).path, worth, facts)
    if use.binding.index is not None and all(form.path != use.binding.place for form in facts.notes.get('interfaces', [])):
        return dict(worth).get(id(use.binding), [])
    types = {name: substituted(typ, dict(worth)) for name, typ in types_fixed(use, facts).items() if use.binding.index is None}
    once = [substituted(typ, {}) for typ, calls in types_at_use(use, facts)]      # what goes through a call twice is not followed: a type could grow for ever
    return [(form.path, frozenset((name, typ) for name, typ in types.items() if typ in once), use.line) for form in ways_led(use, worth, facts)]


def types_in(worth):
    """Of what the names are worth only the types of the type variables."""
    return frozenset(pair for pair in worth if isinstance(pair[0], str))


def functions_within(worth):
    """The functions that come to the parameters there, and those that come to theirs."""
    return [f for name, functions in worth if isinstance(functions, frozenset) for function in functions for f in (function, *functions_within(function[1]))]


def names_behind(place, facts, seen=()):
    """The ids of the names that stand at this place, and of those behind the names of a let there."""
    met = {id(use.binding): use.path for use in facts.uses if lies_in(use.path, place) and id(use.binding) not in seen}
    behind = [bound_expression(node_at(facts, path), facts) for path in met.values()]
    return {*met, *(name for e in behind if e is not None for name in names_behind(e.path, facts, (*seen, *met)))}


def unwound(functions, worth):
    """These functions for an operator that may call itself: one that holds functions from here, where the names are worth that,
    comes beside them instead of around them. Otherwise each call could put one more around the others, for ever."""
    held = functions_within(worth)
    return frozenset(found for function in functions for within in [functions_within(function[1])]
                     for found in ([function] if function in held or not any(f in held for f in within) else
                                   [(place, frozenset(), line) for place, there, line in (function, *within)]))


def known_to_fit(form, call, given, facts):
    """Is it known that this call has the types of what it calls: each expression given that of its parameter, the call that of the body?"""
    t = typing(facts)
    pairs = [(e, t.own.get(b)) for b, e in given] + [(call, t.types.get(form.items[-1].path))]
    return all(e.path in t.types and typ is not None and show_type(t.types[e.path]) == show_type(typ) and '?' not in show_type(typ) for e, typ in pairs)


def without_end(functions, facts):
    """May a fn come to itself for ever where a call hands on these functions and is not known to fit? Only where one of them holds
    itself, in a program whose types do not fit or with a name in a circle (CYCLE-01): calls that fit come to an end."""
    return any(f[0] == function[0] for function in functions for f in functions_within(function[1])) and bool(typing(facts).found or circles(facts))


def ways_led(use, worth, facts, texels=None):
    """The defops and the methods the name at this use leads to in one call of the operator it stands in, on all its ways there."""
    return [form for way in ways_of(use, facts, texels, worth) for form in way] if sure(use, facts) else []


def bodies_of(function, facts, call=None, worth=None, called=True):
    """What such a function computes when this call calls it, where the names are worth that, or, without a call, the library:
    the places of its body, that of its value first, with what the names are worth there, and each default that the call leaves in place.
    worth: None where the functions that the call gives count already where they stand. called: False where only a hole may
    call it, and what stands there for its named parameters nobody knows (FIND-17)."""
    place, there, line = function
    form = node_at(facts, place)
    params, given, defaults, begins = [b for b in facts.bindings if b.place == place], {}, {}, 2
    if any(form is defop for defop, own in facts.notes.get('defops', [])):
        begins = 5
        positional, named = param_parts(defop_parts(form)[1]) or ((), ())
        given = dict(passed(call, form)) if call is not None and (positional or named) else {}
        defaults = {p.items[0].text: p.items[3] for word, p in named if called and len(p.items) == 4 and p.items[0].text not in given}
    elif call is not None:
        given = {b.name: e for b in params for k, e in enumerate(call.items[1:]) if k == b.index}
    come = {b: functions_from(defaults[b.name].path, types_in(there), facts) if b.name in defaults else functions_from(given[b.name].path, worth, facts)
            for b in params if b.name in defaults or b.name in given and worth is not None}
    fits_it = call is not None and known_to_fit(form, call, [(b, given[b.name]) for b in params if b.name in given], facts)
    come = {id(b): unwound(functions, worth or ()) if place in forms_in_circle(facts) or not fits_it and without_end(functions, facts) else functions
            for b, functions in come.items() if functions}
    known = frozenset({**dict(there), **come}.items())
    return [(e.path, known) for e in reversed(form.items[begins:])] + [(e.path, types_in(there)) for e in defaults.values()]


def bodies_begun(place, worth, facts, given=None, texels=None):
    """The bodies that what stands at this place computes: of the functions called there, of those named there without a call,
    and of the instances with which the library mixes there. Each with what the names are worth in it, and with the line there.
    given: worth where the functions that a call there gives are followed, None where they count already where they stand.
    texels: only what is lifted there, or mixed texel by texel."""
    calls, heads = facts.notes.get('calls', []), {head.path for call, head in facts.notes.get('calls', [])}
    found = [(function, call, call.line) for call, head in calls if lies_in(call.path, place) and (texels is None or lifts(call.path, facts))
             for function in functions_from(head.path, worth, facts)]
    found += [(function, None, use.line) for use in facts.uses if texels is None and lies_in(use.path, place) and use.path not in heads
              for function in functions_from(use.path, worth, facts)]
    found += [((form.path, frozenset(), None), None, use.line) for use in mixes(facts) if lies_in(use.path, place) for form in ways_led(use, worth, facts, texels)]
    return [(*body, line) for function, call, line in found for body in bodies_of(function, facts, call, given)]


def bodies_reached(found, facts):
    """These bodies, each with what the names are worth there and with a line or None, and those they reach, each with its line
    or with that of the first call. On the CPU it follows the functions that a call gives; on the GPU all that stands there counts."""
    for place, worth, line in found:                      # it grows while it is read
        begun = [(body, there, at if line is None else line) for body, there, at in bodies_begun(place, worth, facts, worth if line == 'CPU' else None)]
        found += [entry for entry in dict.fromkeys(begun) if entry not in found]
    return found


def bodies_computed(facts):
    """What the program computes, once for each way it may be called: the forms at the top, and each body with what its
    parameters and its type variables are worth there; of a defop that nothing calls, with its defaults, but where a hole
    may call it."""
    if 'computed' not in facts.notes:
        found = facts.notes['computed'] = bodies_reached([(form.path, frozenset(), 'CPU') for form in facts.top], facts)
        for defop, own in facts.notes.get('defops', []):
            if all(place != defop.items[-1].path for place, worth, line in found):
                found += [(*body, 'CPU') for body in bodies_of((defop.path, frozenset(), None), facts, called=not called_by_holes(defop, facts))]
                bodies_reached(found, facts)
    return [(place, worth) for place, worth, line in facts.notes['computed']]


def bodies_lifted(facts):
    """The bodies that compute texel by texel because a call is lifted, or because the library mixes so."""
    return [entry for place, worth in bodies_computed(facts) for entry in bodies_begun(place, worth, facts, None, True)]


def computed_per_element(nodes, facts, also=()):
    """The bodies that compute per element, and those they reach, each as (its place, what the names are worth there, the line
    of the call or of the name that leads there, None for what stands there itself): of the function that comes to each of
    these nodes, whoever gives it, or the node itself where it is a body; and these also. What an operator that is not
    chosen yet gets there, it may leave be, and what gives on a hole may give a fn (FIND-17)."""
    found, bodies = list(also), [body.path for body in pool_bodies(facts)]
    for node in nodes:
        there = [worth for place, worth in bodies_computed(facts) if lies_in(node.path, place)]
        begun = [(*body, function[2]) for worth in there for function in functions_from(node.path, worth, facts) for body in bodies_of(function, facts)]
        found += begun or [(node.path, worth, None) for worth in there if node.path in bodies or not only_holes(node, facts)]
    return bodies_reached(list(dict.fromkeys(found)), facts)


def belongs_to(place, body):
    """Does what stands at this place, which binds a name or holds a state, belong to this body: in it, or as the form
    whose body it is, for its parameters?"""
    return lies_in(place, body) or place == body[:-1]


def calls_of(facts, wanted):
    """Every call whose head the function accepts (built_in), in the order of the text."""
    found, todo = [], list(facts.top)
    while todo:
        node = todo.pop()
        if isinstance(node, Seq):
            todo += node.items
            if built_in(node, facts) is not None and wanted(built_in(node, facts)):
                found.append(node)
    return sorted(found, key=lambda n: n.path)


def bounded_lists(facts):
    """The places of what stands under a bounded, or where a hole at the head of a call may still become one (FIND-17)."""
    calls = [n for n in facts.notes.get('operations', []) if n.items[0].text == 'bounded']
    calls += [n for tree in facts.top for n in inside(tree) if is_call(n) and is_blank(n.items[0])]
    return {n.items[1].path for n in calls if len(n.items) == 3}


def reported(node, bodies):
    """The lines at which what stands at this node in a GPU body is reported: its own line, or the line of each call that reaches it."""
    return sorted({node.line if line is None else line for place, line in bodies if lies_in(node.path, place)})


def carries(typ, wanted, t, met=()):
    """Does a value of this type carry one of the wanted type: in a field, in a payload, in a list or behind Some? A
    function carries none of what it takes and gives."""
    typ = resolved(typ)
    if not isinstance(typ, Con) or typ.name == 'Fn' or typ in met:
        return False
    parts = [part for of in PARTS for part in of(typ, t) or ()] + list(typ.args)
    return any(resolved(part) == wanted or carries(part, wanted, t, (*met, typ)) for part in parts)


def at_calls(typ, path, facts, way=()):
    """What a type at this place in a defop stands for, where a call of the defop, or its bare name, gives something for a
    type variable in it, also through the calls of the operator that call stands in; each with these calls, from the inside
    out. way: the calls so far; each goes in once."""
    given = facts.notes.get('instantiated', {})
    inner = [(use.path, substituted(typ, given.get(use.path, {}))) for use, defop in calls_and_names(facts) if lies_in(path, defop.path) and use.path not in way]
    return [m for place, there in inner if there != typ for m in ((there, (*way, place)), *at_calls(there, place, facts, (*way, place)))]


def lines_where(holds, typ, node, facts):
    """The lines at which a GPU body has at this node a type of which this holds: the type there, with what the call that the
    body computes gives for its type variables (GPU-80)."""
    return {node.line if line is None else line for place, worth, line in computed_on_the_gpu(facts)
            if lies_in(node.path, place) and holds(substituted(typ, dict(types_in(worth))))}


def asked_there(holds, facts):
    """The interface, the node and the lines (lines_where) of each type of which an interface is asked (note_yes), and what a
    defop asks with :where, at each call of it there, whoever gives it (FN-05)."""
    yield from ((interface, node, lines_where(holds, whole, node, facts)) for interface, whole, node in facts.notes.get('has', []))
    for place, worth, line in computed_on_the_gpu(facts):
        signature = typing(facts).signatures.get(place[:-1])
        for interface, var in signature.where if signature is not None else ():
            yield interface, node_at(facts, place), {line} if holds(dict(worth).get(var, ANY)) else set()


def gives_one_of(node, facts):
    """The expressions of which this form gives on one: its branches, or what stands last in it."""
    head = built_in(node, facts)
    return [branch.items[-1] for branch in node.items[2:]] if head == 'match' else node.items[{'if': 2, 'let': -1, 'do': -1}[head]:] if head in ('if', 'let', 'do') else []


def only_holes(node, facts, seen=()):
    """Does no more than a hole say what this gives: a hole, a name for one, a call of an operator that is not chosen yet, or
    a form or a function that gives on nothing but such?"""
    node = behind_names(node, facts)
    parts = [] if node.path in seen else gives_one_of(node, facts) or [form.items[-1] for form in forms_run(node, facts)]
    return not_known(node.path, facts) or bool(parts) and all(only_holes(e, facts, (*seen, node.path)) for e in parts)


def typed_from_beside(node, facts, there):
    """Is only another expression at fault for the type of this hole, such as another branch or another function in its place?
    There it stands, too, and if a hole stood there, this one could be something else (FIND-17). there: function(node, facts)
    -> the lines at which a GPU body has that type at this node."""
    if not only_holes(node, facts) or not there(node, facts):
        return False
    beside = [path for path in typing(facts).types if not lies_in(node.path, path) and there(node_at(facts, path), facts)]
    return not there(node, typed_again(typing(facts), {'apart': facts.notes.get('apart', {}) | dict.fromkeys(beside, ())}).facts)


def met_on_the_gpu(wanted, facts):
    """The lines at which a GPU body has a value of the wanted type: as the value of an expression, or inside what it
    compares, orders or hashes, which reads every field (IFACE-07; an instance of Lerp says itself what it reads). That
    finding stands where the comparison begins (FIND-07)."""
    t = typing(facts)

    def wants(typ):
        return resolved(typ) == wanted

    def standing(node, facts=facts):
        return lines_where(wants, final_type(node, typing(facts)), node, facts)
    found = [standing(node) for path in t.types for node in [node_at(facts, path)] if not typed_from_beside(node, facts, standing)]
    found += [lines for interface, node, lines in asked_there(lambda typ: carries(typ, wanted, t), facts) if interface != 'Lerp']
    found += [lines for interface, node, lines in asked_there(wants, facts) if interface != 'Lerp' and not any(standing(a) for a in getattr(node, 'items', ()))]
    return sorted(set().union(*found))


def on_top(node, facts):
    """Does what stands at this node compute on the top level, outside every GPU body (GPU-07)? In the body of a
    function each place it runs from says it (GPU-80); in that of an instance, only the calls that give its type lead further."""
    written, todo, seen = bodies_written(facts), [(node.path, ())], []
    while todo:
        place, calls = todo.pop()
        if any(lies_in(place, body) for body in written):
            continue
        around = [f for f in functions(facts) if lies_in(place, f.path) and place != f.path]
        if not around:
            return True
        function = max(around, key=lambda f: len(f.path))
        by = calls[0] if calls and any(call.path == calls[0] and defop is function for call, defop in calls_and_names(facts)) else None
        places = [(p, giving or calls[by is not None:]) for p, call, giving in runs_from(function, facts) if by in (None, call)]
        todo += [p for p in places if p not in seen]
        seen += places
    return False


def functions(facts):
    """The defops, the fns and the methods of the instances."""
    return ([node for word in ('defops', 'fns') for node, owner in facts.notes.get(word, [])]
            + [m for node in facts.notes.get('instance-forms', []) for m in node.items[3:]])


def runs_from(function, facts):
    """The places where this function is called, a method by its name, one of Lerp also where the library mixes with it, and
    where a value that stands for it (FN-05) goes with no call to see (goes_to in 63-transitions); each with the place of
    the call or of the value, and for an instance with the calls of the defops around that give its type. A call that is
    lifted is none, nor is a mix texel by texel: there it computes in a GPU body; an operator that is not chosen yet may
    make a GPU body of what it gets (FIND-17)."""
    places = [(call.path, call.path, ()) for call, defop in operator_calls(facts) if defop is function and not lifts(call.path, facts)]
    named = [use for use in facts.uses if use.binding is not None and use.binding.name == function.items[0].text
             and use.binding.place in [i.path for i in facts.notes.get('interfaces', [])] and not lifts(use.path[:-1], facts)]
    ways = [(use, way) for use in named for way in ways_and_calls(use, facts) or [([function], ())] * (not left_open(use, facts))]
    ways += [(use, way) for use in mixes(facts) for way in ways_and_calls(use, facts, False)]
    values = [(use, calls) for use, (forms, calls) in ways if any(m is function for m in forms)]
    values += [(use, ()) for use, defop in bare_operator_names(facts) if defop is function]
    values += [(fn, ()) for fn, owner in facts.notes.get('fns', []) if fn is function]
    for value, calls in values:
        found, elsewhere = goes_to(value, facts)
        places += [(p, value.path, calls) for p in [call for call, args in found] + [e for e in elsewhere if not may_put_there(e, facts)]]
    return places


def pools_in_each(node, facts):
    """The kinds of the pools a for-each runs over, None for a collection that is none."""
    return [pool_kind(c, facts) for name, c in each_parts(node)[0]]


def pool_bodies(facts):
    """The body of a for-each over a pool on the GPU is a GPU body (GPU-05)."""
    return [b for node in facts.notes.get('for-eachs', []) if pools_in_each(node, facts)[0] == 'gpu-pool' for b in each_parts(node)[2]]


GPU_BODIES.append(pool_bodies)
IN_GPU_BODY.append(lambda node, facts: any(lies_in(node.path, body) for body in bodies_written(facts)))
IN_GPU_BODY.append(lambda node, facts: any(form.items[0].text == 'fn' and may_put_there(form.path, facts) for form in functions_around(node.path, facts)))      # a hole may make one of it (FIND-17)
```

![[GPU-06]]

![[GPU-07]]

## Was der Compiler tut und was nie

![[GPU-08]]

![[GPU-09]]

![[GPU-10]]

![[GPU-11]]

![[GPU-89]]

![[GPU-12]]

![[GPU-13]]

![[GPU-14]]

![[GPU-15]]

## Dieselbe Rechnung

![[GPU-16]]

Wie weit eine Rechnung auf der GPU von dieser Bedeutung abweichen darf, sagt die Annahme [[AN-03]] in [[80-guarantees]].

Geht eine Rechnung in einen Vergleich, kann eine winzige Abweichung viel ausmachen. Wo sie das darf, sagen die nächsten fünf:

![[GPU-74]]

![[GPU-75]]

![[GPU-76]]

![[GPU-77]]

![[GPU-78]]

![[NR-100]]

![[GPU-17]]

## Was in einem GPU-Körper nicht scheitert

![[GPU-18]]

![[GPU-19]]

![[GPU-20]]

## Die Zusage `:gpu` und der Weg durch Aufrufe

![[GPU-21]]

![[GPU-22]]

![[GPU-23]]

![[GPU-24]]

![[GPU-25]]

## Was auf der GPU nicht geht (kern 9.2)

„Jede Zeile ist ein Fehler an der Stelle, die es verlangt, mit dem Ausweg in der Meldung (W7).“ Jede der sechzehn Zeilen ist eine Regel, mit dem Code, den das Dokument des Pakets ihr gibt; den Ausweg nennt die Meldung. Das Modell prüft Code und Zeile, den Text der Meldung nicht ([[GPU-10]]).

![[GPU-26]]

![[GPU-27]]

![[GPU-28]]

![[GPU-29]]

![[GPU-30]]

![[GPU-31]]

![[GPU-32]]

![[GPU-33]]

![[GPU-34]]

![[GPU-35]]

![[GPU-88]]

![[GPU-36]]

![[GPU-37]]

![[GPU-38]]

![[GPU-39]]

![[GPU-40]]

![[GPU-41]]

![[GPU-83]]

![[GPU-84]]

## Schleifen

![[GPU-42]]

![[GPU-70]]

![[NR-85]]

![[GPU-43]]

![[GPU-44]]

![[GPU-45]]

![[GPU-46]]

![[GPU-69]]

![[GPU-47]]

![[GPU-48]]

## `readback`

`(readback g start)` bringt einen Wert der GPU auf die CPU. Was nach `start` steht, sind seine Angaben: `:latest` allein, `:delay k` und `:scale s`. Auf `g` blickt es wie ein `prev` zurück: als bloßer Name oder Feldpfad auch nach vorn, und ein Kreis durch ein `readback` ist keiner ([[GPU-49]], [[LET-03]]). Für die Regeln über Zustand ist es ein `prev` über einem Ausdruck ohne Namen, mit seinem Startwert an derselben Stelle ([[GPU-54]], [[GPU-58]]); der Prüfer schreibt es deshalb auch so auf, mit seinem Kopf, damit [[PREV-01]] und [[PREV-05]] es auslassen. Eine Angabe, die keine dieser drei ist, oder `:latest` und `:delay` zusammen nennt kein Text; und das Modell hält an (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures size=2x1
(readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) 0.0 :offset 1)
```

```fuga clean open=raster-signatures size=2x1
(readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) 0.0 :latest :delay 2)
```

Dasselbe gilt für `:delay` ohne Zahl dahinter:

```fuga clean open=raster-signatures size=2x1
(readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) 0.0 :delay)
```

Und für etwas, das kein Keyword ist; was es ist, sieht sich der Prüfer nicht an:

```fuga clean open=raster-signatures size=2x1
(readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) 0.0 [])
```

Ein `readback` ohne Wert hat nicht die Schreibweise seiner Form ([[FORM-01]]):

```fuga finding=E-FORM-03@1
(readback)
```

Fehlt nur der Startwert, meldet er das und sonst nichts:

```fuga finding=E-GPU-13@1
(readback [])
```

```python
def readback_parts(node):
    """(g, the start value or None, the options by name or None where they do not work out); :latest stands alone."""
    g, rest = node.items[1], list(node.items[2:])
    start = rest.pop(0) if rest and not is_keyword(rest[0]) else None
    options = {}
    while rest:
        word = rest.pop(0)
        if not is_keyword(word) or word.text in options or (word.text != ':latest' and not rest):
            return g, start, None
        options[word.text] = None if word.text == ':latest' else rest.pop(0)
    if set(options) - {':latest', ':delay', ':scale'} or {':latest', ':delay'} <= set(options):
        return g, start, None
    return g, start, options


@scanner('readback')
def scan_readback(node, scope, owner, facts):
    if len(node.items) < 2:
        facts.malformed.append((node.line, 'readback ohne Wert'))
        return apart(node, (), scope, owner, facts)
    g, start, options = readback_parts(node)
    if options is None:
        leave_open(facts, 'raster-signatures', f'readback in Zeile {node.line} mit einer Angabe, die kein Text nennt')
    elif ':scale' in options:
        facts.note('scaled', node)
    if is_name(g) or begins_with_name(g):                # it looks back like a prev (GPU-49)
        facts.uses.append(resolve(g, scope, owner, True))
    else:
        scan(g, scope, owner, facts)
    facts.note('readbacks', node)
    facts.note('prevs', PrevNote(node.line, node.path, g, None, start, False, 'readback'))    # state like a prev (GPU-54, GPU-58)
    for item in node.items[2:]:
        if not is_keyword(item):
            scan(item, scope, owner, facts)


@typer('readback')
def type_readback(node, t):
    """A readback is a prev, and its start value alone gives it its type (PREV-07), a number literal without a point there
    an Int (PREV-08): of a (GpuValue T) it gives a T (GPU-85), of a pool on the GPU a list (GPU-71), which gives an empty
    list there its elements. An Image, which a texture gives (GPU-51), the model does not know."""
    g, start, options = readback_parts(node)
    got = type_of(g, t)
    rest = {a.path: type_of(a, t) for a in node.items[3:] if a is not start}     # a keyword has the type Keyword (TYPE-19)
    scale = (options or {}).get(':scale')
    if scale is not None:
        t.expect(FLOAT, rest[scale.path], scale, 'die Zahl hinter :scale')
    t.give_up(*rest.values())
    if start is None:
        t.give_up(got)
        return ANY
    cell = type_of(start, t)
    for v in open_vars(cell):
        if v.number:
            unify(v, INT, t.trail)

    def check():
        whole = seen(got, t)
        if scale is not None and shape(whole) not in ('Texture', 'Volume'):
            t.report('E-TYP-09', node.line, f':scale liest eine Textur kleiner zurück, nicht {show_type(whole)} (RASTER-80)')
        if shape(whole) == 'Texture':
            leave_open(t.facts, 'library', f'readback in Zeile {node.line} gibt ein Image')
        elif whole.name == 'Pool' and pool_on_gpu(g, t) is not False:
            t.expect(Con('List', whole.args), cell, start, 'der Startwert von readback')
        elif shape(whole) != 'Volume':                    # GPU-73 names that
            t.expect(Con('GpuValue', (cell,)), got, g, 'readback')
        t.give_up(cell)
    t.known(got, check)
    return cell
```

Was `readback` liest, prüft der Prüfer wie jeden Ausdruck. Den Typ des Startwerts legt der Startwert allein fest ([[PREV-07]]), nicht der Wert der GPU; hier sagt er nicht, woraus die Liste ist, und zum Wert passt er nicht:

```fuga finding=E-TYP-09@1
(readback (+ 1 true) 0.0)
```

Auch was als vierte Angabe dasteht, prüft er; was es bedeutet, sagt kein Text, und dort hält das Modell an:

```fuga finding=E-TYP-09@1 open=raster-signatures size=2x1
(readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) 0.0 (+ 1 true))
```

```fuga finding=E-TYP-09@1 size=2x1 ticks=2
(readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) [] :latest)
```

Über einer Textur gäbe es ein `Image` ([[GPU-51]]), und das Modell hält an; dass dem `[]` ein Element fehlt, ist dann kein Befund:

```fuga finding=W-HINWEIS-11@1 open=library size=2x1
(readback (fill (rel 1.0) 0.5) [])
```

Eine Zahl ohne Punkt als Startwert ist ein `Int` ([[PREV-08]]), und neben `0.5` passt sie nicht:

```fuga finding=E-TYP-09@1
(+ (readback 1 0) 0.5)
```

![[GPU-49]]

![[GPU-85]]

![[GPU-50]]

![[GPU-51]]

![[GPU-71]]

![[GPU-72]]

![[GPU-73]]

![[NR-78]]

![[GPU-52]]

![[GPU-53]]

![[GPU-54]]

![[GPU-55]]

![[GPU-56]]

![[GPU-57]]

![[GPU-58]]

![[GPU-59]]

![[GPU-60]]

![[NR-81]]

![[GPU-86]]

![[NR-202]]

## Pools auf der GPU

![[GPU-61]]

![[GPU-62]]

![[GPU-63]]

## `:exact`

![[GPU-64]]

![[GPU-65]]

![[GPU-66]]

## Wenn die GPU verloren geht

Setzt der Treiber die GPU zurück, legt die Engine Gerät, Ressourcen und Pipelines neu an (`ne-abschluss.md` 6.4 Punkt 6). Das Modell rechnet ohne Grafikkarte; die Regel sagt nur, wann der nächste Versuch kommt.

![[GPU-87]]

## Meldungen

![[GPU-67]]

![[GPU-68]]

## Kleine Programme

Was dieses Kapitel den kleinen Programmen des Treibers beisteuert (`{}` steht für einen Ausdruck), nach [[ADR-0061]] nur in Programmen bis 4 Knoten:

```small 4
(readback {} {})
```
