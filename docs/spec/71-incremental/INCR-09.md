---
type: rule
id: INCR-09
title: "Was Eingänge sind"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 14"
---
# INCR-09 Was Eingänge sind

> Eingänge sind Argumente, Eingefangenes, Gelesenes und die Literale im Ausdruck.

Der vierte Satz von kern 7 Nr. 14, wörtlich ([[ADR-0085]]). Ein Name, den der Ausdruck liest und der außerhalb von ihm gebunden ist, ist ein Eingang; ändert sich sein Wert, läuft der Ausdruck:

```fuga clean value=[1|2|3],[1|2|3],[2|4|6],[2|4|6]
(let [n (+ (prev n 0) 1)
      k (if (< n 3) 1 2)]
  (for-each [i [1 2 3]] (* i k)))
```

```pycon
>>> report('''(let [n (+ (prev n 0) 1)
...       k (if (< n 3) 1 2)]
...   (for-each [i [1 2 3]] (* i k)))''')
L S L S  (for-each [i [1 2 3]] (* i k))
L S S S  [1 2 3]
```

Gelesen ist auch, was ein `prev` aus der Zelle eines Namens liest, der außerhalb gebunden ist: der vorige Wert, hier von `k`, das sich in Tick 3 ändert. Der `for-each` legt dafür keine Zelle an ([[FN-02]]):

```fuga clean value=[0|0],[1|2],[1|2],[2|4]
(let [n (+ (prev n 0) 1)
      k (if (< n 3) 1 2)]
  (for-each [i [1 2]] (* i (prev k 0))))
```

```pycon
>>> report('''(let [n (+ (prev n 0) 1)
...       k (if (< n 3) 1 2)]
...   (for-each [i [1 2]] (* i (prev k 0))))''')
L L S L  (for-each [i [1 2]] (* i (prev k 0)))
L S S S  [1 2]
```

Ebenso, wo das `prev` auf den Namen der Bindung blickt, deren Wert der Ausdruck ist: Die Bindung liegt außerhalb des `fold`, und ihr voriger Wert ist ein Eingang. Er ändert sich in jedem Tick, also läuft der `fold` in jedem Tick:

```fuga clean value=3,6,9,12
(let [s (fold (prev s 0) [1 2] (fn [a x] (+ a x)))]
  s)
```

```pycon
>>> report('(let [s (fold (prev s 0) [1 2] (fn [a x] (+ a x)))] s)')
L L L L  (fold (prev s 0) [1 2] (fn [a x] (+ a x)))
L S S S  [1 2]
```

Ebenso, wo das `prev` auf einen Namen blickt, den das `let` erst später bindet ([[LET-03]]): Auch dessen voriger Wert ist ein Eingang, und der `fold` läuft in jedem Tick:

```fuga clean value=3,4,5,6
(let [a (fold (prev b 0) [1 2] (fn [x y] (+ x y)))
      b (+ (prev b 0) 1)]
  a)
```

```pycon
>>> report('(let [a (fold (prev b 0) [1 2] (fn [x y] (+ x y))) b (+ (prev b 0) 1)] a)')
L L L L  (fold (prev b 0) [1 2] (fn [x y] (+ x y)))
L S S S  [1 2]
```

So sammelt ein Programm mit `append`, wie [[PREV-08]] es für Striche zeigt: Das `append` läuft in jedem Tick, und die Liste wächst:

```pycon
>>> report('(let [xs (append (prev xs (list Int)) [1])] (count xs))')
L L L L  (append (prev xs (list Int)) [1])
L - - -  (list Int)
L S S S  [1]
L L L L  (count xs)
```

Gelesen ist auch, was `(entered?)` liest: das Bit eines Kontexts, der außerhalb des Ausdrucks entsteht (P12, [[PURE-49]]). Auf oberster Ebene ist es nur im ersten Tick wahr ([[ENTER-03]]); der `count` läuft im zweiten Tick, weil es sich geändert hat, und steht danach:

```fuga clean value=1,2,2,2
(count (if (entered?) [1] [1 2]))
```

```pycon
>>> report('(count (if (entered?) [1] [1 2]))')
L L S S  (count (if (entered?) [1] [1 2]))
L - - -  [1]
- L S S  [1 2]
```

Läuft der Zweig um den `count` in einem Tick nicht, liest dort niemand das Bit; läuft er danach wieder, ist es wahr wie bei der letzten Auswertung ([[ENTER-01]]), und der `count` steht. Erst in Tick 4 ändert es sich:

```fuga clean value=1,0,1,2
(let [n (+ (prev n 0) 1)]
  (if (= n 2) 0 (count (if (entered?) [1] [1 2]))))
```

```pycon
>>> report('''(let [n (+ (prev n 0) 1)]
...   (if (= n 2) 0 (count (if (entered?) [1] [1 2]))))''')
L - S L  (count (if (entered?) [1] [1 2]))
L - S -  [1]
- - - L  [1 2]
```

Liest ein Operator das Bit, zählt es am Aufruf ([[PURE-52]]), auch über einen zweiten Operator:

```pycon
>>> report('''(defop f [] -> Bool (entered?))
... (defop h [] -> Int (count (if (f) [1] [1 2])))
... (h)''')
L L S S  (count (if (f) [1] [1 2]))  (im Aufruf (h))
L - - -  [1]  (im Aufruf (h))
- L S S  [1 2]  (im Aufruf (h))
L L S S  (h)
```

Ein Ausdruck hinter `:key` läuft für jedes Element, und der Name des Elements ist dort ein Eingang:

```pycon
>>> report('(for-each [x [1 2] :key (count (range x))] (prev x 0))')
L L L L  (for-each [x [1 2] :key (count (range x))] (prev x 0))
L S S S  [1 2]
L L L L  (count (range x))
L L L L  (range x)
```

An Events zählt auch, wann sie ankamen, denn danach ordnet `merge` sie ([[EACH-33]]). Die Island sendet in jedem ihrer Ticks 1 und 2; der erste `for-each` gibt jedes Mal 10 und 20, und doch läuft er:

```fuga clean value=[],[10|3|20|4|10|3|20|4],[10|4|20|5|10|4|20|5]
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e) (send 2 -> e))
(let [n (+ (prev n 0) 1)
      es (port takt e)]
  (merge (for-each [x es] (* x 10))
         (for-each [x es] (+ x n))))
```

```pycon
>>> report('''(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e) (send 2 -> e))
... (let [n (+ (prev n 0) 1)
...       es (port takt e)]
...   (merge (for-each [x es] (* x 10))
...          (for-each [x es] (+ x n))))''')
L L L L  (merge (for-each [x es] (* x 10)) (for-each [x es] (+ x n)))
L L L L  (for-each [x es] (* x 10))
L L L L  (for-each [x es] (+ x n))
```

Gelesen ist ebenso, was ein Port gibt ([[PORT-04]]), und was `control` und `stored` geben, auch im Körper eines Operators, den der Ausdruck aufruft. Die Island `a` sendet zweimal 1, dann 2; `main` liest im ersten Tick den Startwert 0:

```fuga clean value=[0|0],[1|2],[1|2],[2|4]
(defisland a :tick 60 :out [(n Int :init 0)]
  (let [c (+ (prev c 0) 1)]
    (send (if (< c 3) 1 2) -> n)))
(for-each [i [1 2]] (* i (port a n)))
```

```pycon
>>> report('''(defisland a :tick 60 :out [(n Int :init 0)]
...   (let [c (+ (prev c 0) 1)]
...     (send (if (< c 3) 1 2) -> n)))
... (for-each [i [1 2]] (* i (port a n)))''')
L L S L  (for-each [i [1 2]] (* i (port a n)))
L S S S  [1 2]
```

Ebenso, was eine Quelle gibt: Bild, Ton, Wert und Dauer einer Datei, ob sie zu Ende ist ([[FILE-14]], [[FILE-15]], [[FILE-41]]) und wie viele Bilder ein Ordner hat ([[FILE-30]]). Hier kommt der Inhalt in Tick 3 an:

```pycon
>>> klang = '''(Sound a :file "a.wav")
... [{}]
... ;; @ 2 a (Sound :duration 1.5)'''
>>> for form in ('(seconds (duration a))', '(ended? a (seconds 1.0))', '(audio a (seconds 1.0))'):
...     report(klang.format(form))
L S L S  [(seconds (duration a))]
L S L S  [(ended? a (seconds 1.0))]
L S L S  [(audio a (seconds 1.0))]
>>> report('''(File a :file "a.json" :type Int :else 0)
... [(file a)]
... ;; @ 2 a 5''')
L S L S  [(file a)]
>>> report('''(Images a :folder "fotos/" :watch true)
... (count a)
... ;; @ 2 a (Images :size 1 1 :names "a.jpg")''')
L S L S  (count a)
```

Ein Bild aus einer Datei ist auf der GPU klein und rechnet mit seinem Verbraucher; dessen Eingänge sind dann, was für das Bild gelesen wird ([[INCR-33]]): was die Datei zuletzt geliefert hat und welches Bild daraus verlangt ist, bei einem Film also die Zeit. Ein Foto steht, solange kein neues kommt, auch unter einem Namen; ein Film läuft in jedem Tick, ein Standbild daraus steht:

```pycon
>>> for form in ('[(texture a)]', '(let [b (texture a)] [b])'):
...     report(f'''(Image a :file "a.png")
... {form}
... ;; @ 2 a (Image :size 1 1)''', size=(1, 1))
L S L S  [(texture a)]
L S L S  [b]
>>> for form in ('[(texture a)]', '[(texture a (seconds 0.5))]'):
...     report(f'''(Video a :file "a.mov")
... {form}
... ;; @ 0 a (Video :size 1 1 :duration 2.0 :fps 25)''', size=(1, 1))
L L L L  [(texture a)]
L S S S  [(texture a (seconds 0.5))]
```

Ist ein Bild in einem Tick noch nicht da ([[MEDIA-05]]), steht dort ein anderes, und der Verbraucher rechnet neu, danach noch einmal mit dem richtigen:

```pycon
>>> report('''(Video a :file "a.mov")
... [(texture a (seconds 0.5))]
... ;; @ 0 a (Video :size 1 1 :duration 2.0 :fps 10)
... ;; @ 4 a :late 5 :shows 4''', size=(1, 1))
L S L L  [(texture a (seconds 0.5))]
```

Ebenso jedes andere Raster, das ein Name hält: Es zählt mit dem, was sein Ausdruck liest:

```pycon
>>> report('(let [b (generate (rel 1.0) (fn [p] (seconds now)))] [b])', size=(1, 1))
L L L L  [b]
```

Und ob ein Trigger feuert ([[SRC-20]]), ob ein Gerät da ist, schon etwas geschickt hat und wie lange das her ist ([[DEVICE-44]], [[DEVICE-46]], [[DEVICE-47]]), und die Uhr ([[TIME-22]]):

```pycon
>>> for form, line in (('(fired? t)', 't'), ('(ok? mic)', 'mic :gone'), ('(ready? mic)', 'mic level 0.5'), ('(age mic)', 'mic level 0.5')):
...     report(f'(Trigger t)\n(AudioIn mic)\n[{form}]\n;; @ 2 {line}')
L S L L  [(fired? t)]
L S L S  [(ok? mic)]
L S L S  [(ready? mic)]
L L S L  [(age mic)]
>>> report('[wall-clock.time]\n;; @ 0 wall-clock 2026-12-24T18:00:00Z')
L L L L  [wall-clock.time]
```

Eine Uhrzeit ohne Zeitzone gilt in der des Rechners ([[TIME-33]]); die ist auch gelesen. In Tick 3 stellt ihn jemand auf eine andere:

```pycon
>>> report('''[(wall-time 2026-12-24 18:00)]
... ;; @ 0 wall-clock 2026-12-24T18:00:00Z
... ;; @ 4 wall-clock 2026-12-24T18:00:00+02:00''')
L S L S  [(wall-time 2026-12-24 18:00)]
```

Die Literale sind Eingänge: Ein Swap, der eines ändert, lässt den Ausdruck laufen, sonst steht er (P8):

```fuga clean value=6,6,7,7
(fold 0 [1 2 3] (fn [a x] (+ a x)))
;; === swap 2
(fold 0 [1 2 4] (fn [a x] (+ a x)))
```

```pycon
>>> report('''(fold 0 [1 2 3] (fn [a x] (+ a x)))
... ;; === swap 2
... (fold 0 [1 2 4] (fn [a x] (+ a x)))''')
L S L S  (fold 0 [1 2 4] (fn [a x] (+ a x)))
L S L S  [1 2 4]
```

Ebenso ein Name, der danach mit Vorsatz dasteht: `pi` war hier das Element, `x/pi` ist die Zahl der Bibliothek ([[MOD-21]]); der Bericht zeigt den Namen, wie der Leser ihn umgeschrieben hat:

```pycon
>>> report('''(use core :as x)
... (for-each [pi [1.0 2.0]] pi)
... ;; === swap 2
... (use core :as x)
... (for-each [pi [1.0 2.0]] x/pi)''')
L S L S  (for-each [pi [1.0 2.0]] pi)
L S S S  [1.0 2.0]
```

Ein Literal ändert sich auch, wo sein Text bleibt: Wird durch den Swap ein `Float` erwartet, ist die `1` 1.0 ([[NUM-08]]), und der `fold` läuft:

```fuga clean value=3,3,3.0,3.0
(defop f [(x Int)] -> Int x)
(f (fold 0 [1 2] (fn [a x] (+ a x))))
;; === swap 2
(defop f [(x Float)] -> Float x)
(f (fold 0 [1 2] (fn [a x] (+ a x))))
```

```pycon
>>> report('''(defop f [(x Int)] -> Int x)
... (f (fold 0 [1 2] (fn [a x] (+ a x))))
... ;; === swap 2
... (defop f [(x Float)] -> Float x)
... (f (fold 0 [1 2] (fn [a x] (+ a x))))''')
L S L S  (fold 0 [1 2] (fn [a x] (+ a x)))
L S L S  [1 2]
```

Nach einem Swap findet das Modell einen Ausdruck in seinem Körper und in seinem Kontext wieder ([[INCR-40]]): in `main` unter den Ausdrücken der obersten Ebene, denn Definitionen und Deklarationen gehören nicht zu `main` ([[TICK-03]], [[TICK-05]]), im Körper eines Operators in der Instanz, die der Swap findet ([[SWAP-04]]). Was der Swap dort nicht ändert, steht ([[SWAP-15]], [[SWAP-16]]); was es dort nicht gab, läuft zum ersten Mal, denn bei ihm steht noch nichts ([[INCR-19]]). Kommt vor dem `fold` ein Operator dazu, steht der `fold` weiter, ebenso ein Aufruf und sein Körper, wenn sein Operator dadurch weiter unten steht:

```fuga clean value=6,6,6,6
(fold 0 [1 2 3] (fn [a x] (+ a x)))
;; === swap 2
(defop eins [] -> Int 1)
(fold 0 [1 2 3] (fn [a x] (+ a x)))
```

```pycon
>>> report('''(fold 0 [1 2 3] (fn [a x] (+ a x)))
... ;; === swap 2
... (defop eins [] -> Int 1)
... (fold 0 [1 2 3] (fn [a x] (+ a x)))''')
L S S S  (fold 0 [1 2 3] (fn [a x] (+ a x)))
L S S S  [1 2 3]
>>> report('''(defop summe [(k Int)] -> Int (count (range k)))
... (let [n (+ (prev n 0) 1)] (+ n (summe 3)))
... ;; === swap 2
... (defop eins [] -> Int 1)
... (defop summe [(k Int)] -> Int (count (range k)))
... (let [n (+ (prev n 0) 1)] (+ n (summe 3)))''')
L S S S  (count (range k))  (im Aufruf (summe 3))
L S S S  (range k)  (im Aufruf (summe 3))
L S S S  (summe 3)
```

Ändert der Swap einen Operator, läuft der Aufruf, denn sein Code ändert sich; was im Körper nicht klein ist und sich nicht ändert, steht ([[SWAP-15]]):

```fuga clean value=4,5,6,7
(defop summe [(k Int)] -> Int (+ 0 (count (range k))))
(let [n (+ (prev n 0) 1)] (+ n (summe 3)))
;; === swap 2
(defop summe [(k Int) (j Int)] -> Int (+ j (count (range k))))
(let [n (+ (prev n 0) 1)] (+ n (summe 3 0)))
```

```pycon
>>> report('''(defop summe [(k Int)] -> Int (+ 0 (count (range k))))
... (let [n (+ (prev n 0) 1)] (+ n (summe 3)))
... ;; === swap 2
... (defop summe [(k Int) (j Int)] -> Int (+ j (count (range k))))
... (let [n (+ (prev n 0) 1)] (+ n (summe 3 0)))''')
L S S S  (count (range k))  (im Aufruf (summe 3 0))
L S S S  (range k)  (im Aufruf (summe 3 0))
L S L S  (summe 3 0)
```

Hat die alte Fassung den Text eines Ausdrucks nur an einer anderen Stelle, findet der Swap ihn, wie er den Zustand einer Form findet ([[INCR-40]]); hier steht er:

```pycon
>>> report('''(let [n (+ (prev n 0) 1)] (+ n (count [1 2])))
... ;; === swap 2
... (let [n (+ (prev n 0) 1)] (+ 0 n (count [1 2])))''')
L S S S  (count [1 2])
L S S S  [1 2]
```

Argumente zeigt [[INCR-18]], Eingefangenes [[INCR-12]]. In einer Kette ist, was vor einem Glied steht, sein Argument ([[DEFOP-31]]); hier ändert es sich in jedem Tick:

```pycon
>>> report('(let [n (+ (prev n 0) 1)] (|> (range n) (count)))')
L L L L  (count (range n))
L L L L  (range n)
```

## Modell

Die Eingänge eines Ausdrucks sind sein Text mit den Literalen darin, jedes als `Int` oder `Float`, wie es dort steht ([[NUM-08]]), der Text jedes Operators und jeder Methode, die er aufruft oder als Funktion nennt, auch über andere, bei einer Methode der ihrer Instanz ([[IFACE-11]]), Aufruf für Aufruf (`Code` in [[59-interfaces]]), und der Text jeder Deklaration, die eine Form darin nennt, die liest ([[INCR-12]]); dazu der Wert jedes Namens, den er liest und der außerhalb von ihm gebunden ist, und wo ein `prev` auf den Namen zurückblickt, was dessen Zelle hält, auch wo der Name noch keinen Wert hat, weil der Ausdruck selbst ihn rechnet oder weil er erst später im `let` steht ([[LET-03]]). Gelesen ist außerdem, was beim Rechnen ein `port`, ein `control`, ein `stored`, eine Quelle (`fired?`, `ok?`, `ready?`, `age`, `texture`, `audio`, `file`, `duration`, `ended?` und `count` über einem Ordner), `(entered?)`, `random`, `random2`, `random3` und `new-id` geben ([[RAND-07]]), welche Schrift hinter `:font` gilt ([[LETTER-08]]), und was `now`, `wall-clock`, `tick-dt` und `tick-rate` sind; gibt `texture` ein Bild, zählt statt des Rasters, was dafür gelesen wird, und wo die Zeitzone des Rechners gilt, auch sie (`READ` in [[20-expressions]]); alles je Stelle des Lesens und Kontext (`Report.read` in [[71-incremental]]); was eine Deklaration ändert, ändert, was dort gelesen wird ([[INCR-12]]). Was gelesen ist, vergleicht der Bericht in der Folge, in der es gelesen wurde.

```python
# What reads what no name of the program holds (RAND-07); count reads how many pictures a folder has (FILE-30).
READING = ['port', 'control', 'stored', 'fired?', 'ok?', 'ready?', 'age', 'position', 'texture', 'audio', 'file', 'duration', 'ended?', 'count',
           'entered?', 'random', 'random2', 'random3', 'new-id']    # a list: 94-states and 95-timeline add their own
READS_BEHIND = []                                        # the keywords behind which a form names a declaration it reads (chapter 96)
READ_NAMES = ('now', 'wall-clock', 'tick-dt', 'tick-rate')             # names the island gives, read where they stand


def inputs(report, node, env, run):
    """The inputs of an expression as they are now, besides what it read while it computed."""
    out = {'code': code_of(report.trees, node.path)}
    for u in names_read(written(node.path), facts_of(report.trees)):
        name = u.name.split('.')[0]
        if name in (env.places if u.in_prev else env.values):    # a :key has no cell of its own names
            now = run.cells.get((env.places[name], name), START) if u.in_prev else env.values[name]
            out[(name, u.in_prev)] = value_of(report, now, run)
    return out


def names_read(path, facts):
    """The uses of names in the part of the program at this place that are bound outside it."""
    return [u for u in facts.uses if u.binding is not None and lies_in(u.path, path) and not lies_in(u.binding.place, path)]


def names_asked(node, facts):
    """Where a form names a declaration it reads: its first argument, or what stands behind a keyword of READS_BEHIND."""
    if built_in(node, facts) is None:
        return ()
    first = [node.items[1]] if node.items[0].text in READING and len(node.items) > 1 else []
    return (*first, *(b for a, b in zip(node.items, node.items[1:]) if text_of(a) in READS_BEHIND))


def code_of(trees, path):
    """The code of what computes at a place of the run: its text, with what its literals are, and that of each defop and of
    each method it reaches, of a method that of the instance taken there (IFACE-11), and the text of each declaration that
    a form in them reads (INCR-12)."""
    facts, types = facts_of(trees), types_of(trees)
    declared = {text_of(t.items[1]): t for t in trees if is_declaration(t)}

    def text(p):
        node = node_at(trees, written(p))
        return (as_code(node), [types.get(n.path) for n in nodes_in(node) if is_number(n)],
                [as_code(declared[name]) for n in nodes_in(node) for x in names_asked(n, facts) if not bound_here(x, facts)
                 for name in [text_of(x).partition('.')[0]] if name in declared])      # of a part of a Timeline, the Timeline

    def calls(p):
        return ([(use.path, place_beside(p, use.path) + (AT,) + defop.path) for use, defop in calls_and_names(facts) if lies_in(use.path, written(p))]
                + [(use.path, place) for use, place in instances_taken(p, trees)])
    return Code([path], text, calls, trees)
```
