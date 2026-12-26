---
type: rule
id: GPU-79
title: "Ein Wert auf der GPU im GPU-Körper"
status: decided
decisions:
  - "[[ADR-0111]]"
---
# GPU-79 Ein Wert auf der GPU im GPU-Körper

> In einem GPU-Körper sind `T` und `(GpuValue T)` derselbe Typ, auf oberster Ebene sind es zwei.

Satz N1, die Antwort „A: Einfach Stoffe“ auf Karte K1 ([[ADR-0111]]). Im GPU-Körper liegt alles auf der GPU ([[GPU-01]]), darum muss der Typ den Ort dort nicht nennen. So rechnet SZ-09 die Nachbarn eines Texels, hier im Kleinen mit einem `Float`:

```fuga clean value=2x1[0.75;0.25] size=2x1
(defop rechts [(c (Texture Float)) (px IVec2)] -> Float
  (texel c (ivec2 (+ px.x 1) px.y) :edge :wrap))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (generate (rel 1.0) (fn [p] (rechts a p.px))))
```

Ein Operator, der den Ort nennt, passt dort ebenso:

```fuga clean value=2x1[0.75;0.25] size=2x1
(defop rechts [(c (Texture Float)) (px IVec2)] -> (GpuValue Float)
  (texel c (ivec2 (+ px.x 1) px.y) :edge :wrap))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (generate (rel 1.0) (fn [p] (rechts a p.px))))
```

Dasselbe gilt für jeden anderen Wert auf der GPU, etwa ein Aggregat, und wo zwei Werte denselben Typ haben müssen:

```fuga clean value=2x1[0.75;0.0] size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))
      m (mean a :else 0.0)]
  (generate (rel 1.0) (fn [p] (let [q (texel a p.px)] (if (< q m) (+ q m) 0.0)))))
```

Das gilt auch für einen Namen, dessen Typ erst ein Gebrauch im GPU-Körper festlegt; ein Raster bleibt dort ein Raster:

```fuga clean value=2x1[1.25;1.75] size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))
      h (fn [b w] (generate (rel 1.0) (fn [p] (+ (if w b b) (texel a p.px)))))]
  (h 1.0 true))
```

```fuga clean value=2x1[1.0;1.0] size=2x1
(defop hell [(b (Texture Float))] -> (GpuValue Float) (mean b :else 0.0))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))
      h (fn [b] (generate (rel 1.0) (fn [p] (+ (hell b) (hell b)))))]
  (h a))
```

Auch ein Interface braucht dort nur für den Texel eine Instanz ([[IFACE-11]]). Kennt der Prüfer das Raster nicht, ist der Texel wie ein Loch, und an ihm fehlt keine ([[TYPE-35]]):

```fuga open=library size=2x1
(definterface Hell [t] (heller [(x t)] -> t))
(instance Hell Float (heller [x] (+ x 0.5)))
(defop h [(x t)] -> t :where [(Hell t)] (heller x))
(generate (rel 1.0) (fn [p] (h (texel nix p.px))))
```

Legt erst ein späterer Aufruf das Raster fest, fragt der Prüfer die Instanz am Typ, den der Texel dann hat:

```fuga finding=E-TYP-12@4 size=2x1
(defrecord R (x Float))
(defop kleiner [(a t) (b t)] -> Bool :where [(Ord t)] (< a b))
(let [a (generate (rel 1.0) (fn [p] (R :x p.uv.x)))
      f (fn [b] (generate (rel 1.0) (fn [p] (if (kleiner (texel b p.px) (texel b p.px)) 1.0 0.0))))]
  (f a))
```

Auf oberster Ebene sind es zwei Typen, und ein Wert auf der GPU steht nicht neben einem der CPU:

```fuga finding=E-TYP-09@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  [(mean a :else 0.0) 1.0])
```

```fuga finding=E-TYP-09@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (if true (mean a :else 0.0) 1.0))
```

```fuga finding=E-TYP-05@2 size=2x1 ticks=2
(let [a (generate (rel 1.0) (fn [p] p.uv.x))
      s (+ (prev s 0.0) (mean a :else 0.0))]
  s)
```

Das `m` im `fn` ist zugleich der Wert des Texels und das Argument von `sin`; beides verträgt sich, auch wo die CPU `f` mit einer Zahl ruft:

```fuga clean value=0.4794255495071411 size=2x1
(let [f (fn [m r]
          (let [a (generate (rel 1.0) (fn [p] (if true m (texel r p.px))))
                b (sin m)]
            b))]
  (f 0.5 (fill (rel 1.0) 0.5)))
```

Das gilt auch, wo der Name nur einmal steht. Neben einem Texel im GPU-Körper nimmt `m` beides, eine Zahl der CPU und einen Wert auf der GPU, eine Textur nicht:

```fuga clean value=2x1[1.0;0.5] size=2x1
(let [f (fn [m r] (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) m (texel r p.px)))))]
  (f 1.0 (fill (rel 1.0) 0.5)))
```

```fuga clean value=2x1[1.0;1.5] size=2x1
(let [f (fn [m r] (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) m (+ 1.0 (texel r p.px))))))]
  (f 1.0 (fill (rel 1.0) 0.5)))
```

```fuga clean value=2x1[0.5;0.75] size=2x1
(let [f (fn [m] (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) m p.uv.x))))]
  (f (mean (fill (rel 1.0) 0.5) :else 0.0)))
```

```fuga finding=E-TYP-09@2 size=2x1
(let [f (fn [m r] (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) m (texel r p.px)))))]
  (f (fill (rel 1.0) 0.25) (fill (rel 1.0) 0.5)))
```

In welchem Zweig er steht, ist gleich, und in den Fällen eines `match` ist es ebenso:

```fuga clean value=2x1[0.5;1.0] size=2x1
(let [f (fn [m r] (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) (texel r p.px) m))))]
  (f 1.0 (fill (rel 1.0) 0.5)))
```

```fuga clean value=2x1[1.0;0.5] size=2x1
(defenum Seite (Links) (Rechts))
(let [f (fn [m r s] (generate (rel 1.0) (fn [p] (match (texel s p.px) ((Links) m) ((Rechts) (texel r p.px))))))]
  (f 1.0 (fill (rel 1.0) 0.5) (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) (Links) (Rechts))))))
```

Bringt der Aufruf einen Typ mit, der neben den Texel nicht passt, ist nur das ein Befund ([[TYPE-20]]); dass ein `Bool` kein `<` hat, kommt nicht dazu:

```fuga finding=E-TYP-09@2 size=2x1
(let [f (fn [m r] (generate (rel 1.0) (fn [p] (if (< (texel r p.px) m) 1.0 0.0))))]
  (f true (fill (rel 1.0) 0.5)))
```

Ebenso, wo zwei Namen denselben Typ haben müssen und nicht haben:

```fuga finding=E-TYP-09@4 size=2x1
(let [f (fn [m r] (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) m r))))]
  (f
    (fill (rel 1.0) 0.5)
    true))
```

Gibt ein `fn` im Körper eine Textur, steht der Befund am Zweig daneben, der nicht passt ([[TYPE-04]]), nicht im `fn`:

```fuga finding=E-TYP-09@5 size=2x1
(let [r (fill (rel 1.0) 0.5)
      g (fn [k] (sin k))]
  (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5)
                                (g r)
                                1.0))))
```

Auch wo den Typ des Namens erst das festlegt, was außen steht, gilt er an jedem Gebrauch. Der Parameter des Delegate hat an einem `vox` kein Feld `nix` ([[REC-04]]), auch wenn der Delegate einen Namen hat, und ein Float keines:

```fuga finding=E-TYP-11@1
(generate (vox 3 2 1) (let [z (fn [p] (- p.nix p.uvw.y))] z))
```

```fuga finding=E-TYP-11@2 size=2x2
(let [t (generate (rel 1.0) (fn [p] p.uv.x))]
  (generate (rel 1.0) (fn [q] (let [s (fn [u v] (+ (sample u v.uv) (texel u v.px)))] (s t 1.0)))))
```

Ebenso fragen dann die Regeln für den GPU-Körper nach dem Typ; ein `String` lebt dort nicht ([[GPU-41]]):

```fuga finding=E-GPU-04@3 size=2x1
(defrecord Q (s String))
(let [i (Q :s "a")]
  (generate (rel 1.0) (fn [p] (let [z (fn [w] (if (= w.s w.s) 1.0 0.0))] (z i)))))
```

```fuga clean value=1x1x1[1.0]
(generate (vox 1 1 1) (let [z (fn [q] (let [g (fn [x] (+ x q.uvw.x))] (g q.uvw.x)))] z))
```

Ein Wert auf der GPU, den ein Record im Delegate trägt, ist dort sein Texel; auf der CPU nimmt ihn ein Feld vom Typ `Float` nicht:

```fuga clean value=2x1[0.5;0.5] size=2x1
(defrecord R (x Float))
(let [f (fn [m]
          (let [b (sin m)
                a (generate (rel 1.0) (fn [p] (let [r (R :x m)] r.x)))]
            a))]
  (f (mean (fill (rel 1.0) 0.5) :else 0.0)))
```

```fuga finding=E-TYP-09@2 size=2x1
(defrecord R (x Float))
(let [f (fn [xs] (for-each [x xs] (R :x x)))]
  (f [(mean (fill (rel 1.0) 0.5) :else 0.0)]))
```

In einer Liste gilt der Typ des ersten Gebrauchs, und jeder spätere, der etwas anderes hineinlegt, bekommt einen Befund ([[TYPE-22]]):

```fuga finding=E-TYP-10@4,E-TYP-10@5 size=2x1
(let [r (fill (rel 1.0) 0.5)
      n []
      a (append n [1.0])
      b (append n [(mean r :else 0.0)])
      c (append n [(mean r :else 0.0)])]
  1)
```

Neben einem Element, das es nicht gibt, sagt nichts, dass es ein Wert der CPU ist:

```fuga clean value=[] size=2x1
(let [m (mean (fill (rel 1.0) 0.5) :else 0.0)]
  (for-each [x []] (= m x)))
```

Auch `with` rechnet, wo es steht, und einen Record auf der GPU nimmt es auf der CPU nicht:

```fuga finding=E-TYP-09@5 size=2x1
(defrecord R (x Float))
(let [r (R :x 1.0)
      m (texel (fill (rel 1.0) r) (ivec2 0 0))]
  (with
    m
    :x 2.0))
```

Auch `:fragment` an `draw` ist ein GPU-Körper ([[GPU-05]]); ein Texel, den `sample` dort liest, oder ein Wert auf der GPU färbt den Bildpunkt wie jeder andere:

```fuga clean value=gpu[0.21875] size=2x2
(let [b (generate (rel 1.0) (fn [p] (rgb 1.0 0.5 0.0)))
      d (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (sample b (vec2 0.5 0.5))))
      m (mean d :else (rgb 0.0 0.0 0.0))]
  m.g)
```

```fuga clean value=2x2[0.5;0.1875|0.1875;0.0] size=2x2
(let [m (mean (fill (rel 1.0) 0.5) :else 0.0)]
  (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace :fragment (fn [f i] m)))
```

Der Delegate von `filter` und der hinter `:init` stehen nicht in der Liste von [[GPU-05]]; auch über einen Pool auf der GPU rechnen sie auf oberster Ebene, und ein Wert der GPU braucht dort `readback`:

```fuga finding=E-TYP-09@3 size=2x1
(let [m (mean (fill (rel 1.0) 0.5) :else 0.0)
      ps (append (pool Float :capacity 2) [0.25 0.75])]
  (filter ps (fn [x] (< x m))))
```

Ein `match` im GPU-Körper fragt den Wert des Texels, auch im Payload eines Falls ([[MATCH-04]], [[MATCH-06]]); dort ist auch ein Name, der ein Fall ist, `E-MUSTER-03` ([[MATCH-05]]):

```fuga clean value=2x1[1.0;2.0] size=2x1
(defenum Stufe (An) (Aus))
(let [a (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) (An) (Aus))))]
  (generate (rel 1.0) (fn [p] (match (texel a p.px) ((An) 1.0) ((Aus) 2.0)))))
```

```fuga clean value=2x1[1.0;2.0] size=2x1
(defenum Stufe (An) (Aus))
(let [a (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) (An) (Aus))))]
  (generate (rel 1.0) (fn [p] (match (Some (texel a p.px)) ((Some (An)) 1.0) ((Some (Aus)) 2.0) ((None) 3.0)))))
```

```fuga clean value=_ unfinished=3 size=2x1
(defenum Stufe (An) (Aus))
(let [a (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) (An) (Aus))))]
  (generate (rel 1.0) (fn [p] (match (Some (texel a p.px)) ((Some (An)) 1.0) ((None) 3.0)))))
```

```fuga finding=E-MUSTER-03@3 size=2x1
(defenum Stufe (An) (Aus))
(let [a (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) (An) (Aus))))]
  (generate (rel 1.0) (fn [p] (match (texel a p.px) (An 1.0)))))
```

Auch in einer Liste oder einem `Some` ist er dort sein Texel. Verglichen werden die Zahlen, hier 2 mit 2 und mit 3, und 2.0 mit 2.0 und mit 1.0:

```fuga clean value=2x1[1.0;0.0] size=2x1
(let [s  (sum (generate (pixels 2 1) (fn [p] 1)))
      xs [s]]
  (generate (rel 1.0) (fn [p] (if (contains? xs (+ p.px.x 2)) 1.0 0.0))))
```

```fuga clean value=2x1[1.0;0.0] size=2x1
(let [s (Some (sum (generate (pixels 2 1) (fn [p] 1.0))))]
  (generate (rel 1.0) (fn [p] (if (= s (Some (if (= p.px.x 0) 2.0 1.0))) 1.0 0.0))))
```

```fuga finding=E-TYP-12@2 size=2x1
(let [s (Some (sum (generate (pixels 2 1) (fn [p] 1.0))))]
  (= s s))
```

In einer Funktion, die niemand aufruft, steht er nicht auf oberster Ebene; sie hat keinen Befund:

```fuga clean value=1 size=2x1
(let [s (Some (sum (generate (pixels 2 1) (fn [p] 1.0))))
      f (fn [x] (= s (Some x)))]
  1)
```

Weiß nur die Bibliothek, ob es das `=` im GPU-Körper gibt, hält das Modell dort an; auf oberster Ebene bleibt es ein Fehler:

```fuga open=library size=2x1
(let [s (sum (generate (pixels 2 1) (fn [p] 1.0)))
      m (pool Float :capacity 2 :domain :gpu)]
  (generate (rel 1.0) (fn [p] (if (= (pair s m) (pair s m)) 1.0 0.0))))
```

```fuga finding=E-TYP-12@3 size=2x1
(let [s (sum (generate (pixels 2 1) (fn [p] 1.0)))
      m (pool Float :capacity 2 :domain :cpu)]
  (= (pair s m) (pair s m)))
```

Ebenso nimmt ein Aufruf dort die Instanz für das Paar aus den Texeln ([[IFACE-11]]), und die Regeln für den GPU-Körper sehen sie an:

```fuga clean value=2x1[7.0;7.0] size=2x1
(definterface Hell [t] (heller [(x t)] -> Float))
(instance Hell (Pair Float Int) (heller [x] 7.0))
(let [s (sum (generate (pixels 2 1) (fn [p] 1.0)))]
  (generate (rel 1.0) (fn [p] (heller (pair s 1)))))
```

```fuga finding=E-GPU-04@5 size=2x1
(definterface Hell [t] (heller [(x t)] -> Float))
(instance Hell (Pair Float Int) (heller [x] (if (= "a" "b") 1.0 2.0)))
(instance Hell (Pair Int Int) (heller [x] 1.0))
(let [s (sum (generate (pixels 2 1) (fn [p] 1.0)))]
  (generate (rel 1.0) (fn [p] (heller (pair s 1)))))
```

```fuga clean value=2x1[7.0;7.0] size=2x1
(instance Lerp (Option Float) (lerp [a b t] (Some 7.0)))
(let [s (Some (sum (generate (pixels 2 1) (fn [p] 1.0))))]
  (generate (rel 1.0) (fn [p] (or-else (mix s s 0.5) 0.0))))
```

Auf oberster Ebene ist ein `match` über den Wert auf der GPU allein `E-LIFT-01` ([[GPU-30]]), und ein Muster im Payload hat dort einen anderen Typ als er:

```fuga finding=E-LIFT-01@3 size=2x1
(defenum Stufe (An) (Aus))
(let [a (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) (An) (Aus))))]
  (match (texel a (ivec2 0 0)) ((An) 1.0) ((Aus) 2.0)))
```

```fuga finding=E-MUSTER-02@3 size=2x1
(defenum Stufe (An) (Aus))
(let [a (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) (An) (Aus))))]
  (match (Some (texel a (ivec2 0 0))) ((Some (An)) 1.0) ((Some (Aus)) 2.0) ((None) 3.0)))
```

Der Befund steht am letzten Ausdruck eines `let`, wie überall ([[TYPE-28]]):

```fuga finding=E-TYP-05@3,W-ZUSTAND-03@2 size=2x1
(let [m (mean (fill (rel 1.0) 1.0) :else 0.0)]
  (prev (let [k 1]
          m) 1.0))
```

## Modell

```python
def run_places(node, t):
    """Where what stands at this node computes: there, and a function where it is called or goes to (goes_to)."""
    if not shown_fn(final_type(node, t)):
        return [node.path]
    found, elsewhere = goes_to(node, t.facts)
    return [call for call, args in found] + [e for e in elsewhere if not not_chosen(e[:-1], t.facts)]


def two_types(t):
    """Where a (GpuValue T) met a T on the top level, that is a finding of the place (sides in 54-types). Elsewhere the model
    stops if only the library knows what holds there."""
    for node, text, code in t.sides:
        on_the_top = [on_top(node_at(t.facts, place), t.facts) for place in run_places(node, t)]
        if code == 'library':
            if not all(on_the_top):
                leave_open(t.facts, code, f'{text}, im GPU-Körper in Zeile {node.line} vielleicht doch')
            continue
        given = defop_of_result(node, t.facts) if code == 'E-TYP-09' else None
        if given is not None:
            for call in calls_on_top(given, t.facts):
                t.report('E-TYP-09', call.line, f'{text}; auf oberster Ebene braucht es dort -> (GpuValue …), oder readback im Körper holt den Wert auf die CPU')
        elif any(on_the_top):
            node, code = t.blamed(node, code) if code != 'E-TYP-10' else (node, code)
            t.report(code, node.line, f'{text}; ein Wert der GPU kommt nur über readback auf die CPU')


AT_LAST.append(two_types)
```
