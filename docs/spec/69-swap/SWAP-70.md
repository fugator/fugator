---
type: rule
id: SWAP-70
title: "Ein Typ, der in ein anderes Modul wandert"
status: decided
decisions:
  - "[[ADR-0183]]"
---
# SWAP-70 Ein Typ, der in ein anderes Modul wandert

> Wandert ein Record, ein Enum oder ein Interface unverändert in ein anderes Modul, ist es für den Swap dasselbe.

Satz aus [[ADR-0183]], so wie er bis dahin als Auslegung hier stand. „Wandert ein `defop` unverändert in ein anderes Modul, behält jede Instanz ihre Zellen“, und „Sein Code ist unverändert, solange seine Namen dasselbe meinen“ (Dokument des Pakets, P15; [[ADR-0074]]). Hält eine Zelle des Operators einen Record, der mit ihm wandert, geht das nur, wenn der Record derselbe bleibt ([[SWAP-04]]). Für die Zelle eines `let` in `main` sagte es kein Satz; [[SWAP-11]] verlangt einen verträglichen Typ, und nach [[MOD-04]] sind zwei gleiche Records in zwei Modulen zwei Typen. Hier wandert `Stand` allein, und `k` zählt weiter:

```fuga clean value=1,2,3,40,50
(defrecord Stand (n Int))
(let [k (Stand :n (+ (let [v (prev k (Stand :n 0))] v.n) 1))]
  k.n)
;; === swap 3
(module haupt)
(use zeug)
(let [k (Stand :n (+ (let [v (prev k (Stand :n 0))] v.n) 1))]
  (* 10 k.n))
;; ---
(module zeug)
(defrecord Stand (n Int))
```

Mit einem Enum wandern seine Fälle, auch wenn das alte Modul danach ein anderes Enum desselben Namens hat. `k` hält weiter das `An` von vorher, und `l` beginnt neu:

```fuga clean value=true,true,[true|true],[true|true]
(module haupt)
(use a)
(let [k (prev k (An))]
  (= k (An)))
;; ---
(module a)
(defenum Licht (An) (Aus))
;; === swap 2
(module haupt)
(use b)
(use a :as x)
(let [k (prev k (An))
      l (prev l (x/An))]
  [(= k (An)) (= l (x/An))])
;; ---
(module b)
(defenum Licht (An) (Aus))
;; ---
(module a)
(defenum Licht (Rot) (An))
```

Kommt es erst mit einem späteren Swap, ist es ebenso ein anderes:

```fuga clean value=1,1,1,1,[1|5],[1|5]
(module haupt)
(use a)
(let [k (prev k (An 1))]
  (match k ((An n) n)))
;; ---
(module a)
(defenum Licht (An (n Int)))
;; === swap 2
(module haupt)
(use b)
(let [k (prev k (An 1))]
  (match k ((An n) n)))
;; ---
(module b)
(defenum Licht (An (n Int)))
;; === swap 4
(module haupt)
(use b)
(use a :as x)
(let [k (prev k (An 1))
      l (prev l (x/An 5))]
  [(match k ((An n) n)) (match l ((x/An n) n))])
;; ---
(module b)
(defenum Licht (An (n Int)))
;; ---
(module a)
(defenum Licht (An (n Int)))
```

Zwei neue, die unter alten Namen kommen, bleiben zwei. `Stand` in `a` und in `b` sind ab Tick 2 zwei gleiche Records in zwei Modulen ([[MOD-04]]), und die Zelle von `h` hält den aus `b`. Tauscht der nächste Swap sie, hat die Zelle einen anderen Typ (Kasten `shapes`):

```fuga clean open=shapes ticks=6
(module haupt)
(use a)
(let [g (Stand :n (+ (let [v (prev g (Stand :n 0))] v.n) 1))]
  g.n)
;; ---
(module a)
(defrecord Stand (n Int))
;; === swap 1
(module haupt)
(use b)
(let [g (Stand :n (+ (let [v (prev g (Stand :n 0))] v.n) 1))]
  g.n)
;; ---
(module b)
(defrecord Stand (n Int))
;; === swap 2 confirm
(module haupt)
(use b)
(use a :as x)
(use c :as y)
(let [h (Stand :m (+ (let [v (prev h (Stand :m 0))] v.m) 1))]
  h.m)
;; ---
(module c)
(defrecord Stand (n Int))
;; ---
(module b)
(defrecord Stand (m Int))
;; ---
(module a)
(defrecord Stand (m Int))
;; === swap 4
(module haupt)
(use a)
(use b :as x)
(use c :as y)
(* 10 (let [h (Stand :m (+ (let [v (prev h (Stand :m 0))] v.m) 1))]
  h.m))
;; ---
(module c)
(defrecord Stand (n Int))
;; ---
(module b)
(defrecord Stand (m Int))
;; ---
(module a)
(defrecord Stand (m Int))
```

Ein Interface nimmt seine Methoden mit. `zaehler` verlangt danach dasselbe `Zahl` und zählt weiter:

```fuga clean value=1,2,3,40,50
(definterface Zahl [t] (zahl [(x t)] -> Int))
(instance Zahl Int (zahl [x] x))
(defop zaehler [(s a)] -> Int :where [(Zahl a)]
  (let [n (+ (prev n 0) (zahl s))] n))
(zaehler 1)
;; === swap 3
(module haupt)
(use zeug)
(* 10 (zaehler 1))
;; ---
(module zeug)
(definterface Zahl [t] (zahl [(x t)] -> Int))
(instance Zahl Int (zahl [x] x))
(defop zaehler [(s a)] -> Int :where [(Zahl a)]
  (let [n (+ (prev n 0) (zahl s))] n))
```

Steht dort, wo es war, jetzt ein Operator mit dem Namen einer seiner Methoden, bleibt jeder, was er ist. Zwei Module tauschen hier, und `(y/zahl t)` zählt weiter:

```fuga clean value=[3|2],[6|6],[9|12],[12|20],[15|30]
(module haupt)
(use a :as x)
(use b :as y)
(let [t (+ (prev t 0) 1)] [(x/zahl t) (y/zahl t)])
;; ---
(module a)
(definterface Zahl [t] (zahl [(x t)] -> Int))
(instance Zahl Int (zahl [x] (* 3 x)))
;; ---
(module b)
(defop zahl [(x Int)] -> Int (let [n (+ (prev n 0) (* 2 x))] n))
;; === swap 2
(module haupt)
(use b :as x)
(use a :as y)
(let [t (+ (prev t 0) 1)] [(x/zahl t) (y/zahl t)])
;; ---
(module b)
(definterface Zahl [t] (zahl [(x t)] -> Int))
(instance Zahl Int (zahl [x] (* 3 x)))
;; ---
(module a)
(defop zahl [(x Int)] -> Int (let [n (+ (prev n 0) (* 2 x))] n))
```

Hat Fassung B den Typ noch in seinem Modul und dazu einen gleichen in einem anderen, ist er nicht gewandert, und der andere ist ein anderer Typ ([[MOD-04]]). Was dann mit der Zelle geschieht, sagt E17 (Kasten `shapes` in [[69-swap]]):

```fuga clean open=shapes ticks=4
(module haupt)
(use a)
(use b :as y)
(let [k (prev k (An))]
  (= k (An)))
;; ---
(module a)
(defenum Licht (An) (Aus))
;; ---
(module b)
;; === swap 2
(module haupt)
(use a :as x)
(use b)
(let [k (prev k (An))]
  (= k (An)))
;; ---
(module a)
(defenum Licht (An) (Aus))
;; ---
(module b)
(defenum Licht (An) (Aus))
```

Hier steht daneben noch ein gleicher in `c`, und er bleibt dort. Gewandert ist also der aus `a`, und `zaehler` zählt weiter:

```fuga clean value=1,2,3,40,50
(module haupt)
(use a)
(use c :as y)
(zaehler 1)
;; ---
(module a)
(defrecord Stand (n Int))
(defop zaehler [(s Int)] -> Int
  (let [z (Stand :n (+ (let [v (prev z (Stand :n 0))] v.n) s))] z.n))
;; ---
(module c)
(defrecord Stand (n Int))
;; === swap 3
(module haupt)
(use b)
(use c :as y)
(* 10 (zaehler 1))
;; ---
(module b)
(defrecord Stand (n Int))
(defop zaehler [(s Int)] -> Int
  (let [z (Stand :n (+ (let [v (prev z (Stand :n 0))] v.n) s))] z.n))
;; ---
(module c)
(defrecord Stand (n Int))
```

Wandern zwei gleiche zugleich, ist jeder in Fassung B einer von ihnen. Ein Operator, der keinen in einer Zelle hält, behält seine Zellen, und der Körper eines `every-when`, der einen nennt, ist derselbe und läuft nicht ([[EVERY-20]]):

```fuga clean value=[1|1],[2|1],[3|1],[4|1],[5|1]
(module haupt)
(use a)
(use c :as y)
(let [t (+ (prev t 0) 1)]
  [(zaehler 1) (every-when (= t 1) (let [p (Stand :n t)] p.n))])
;; ---
(module a)
(defrecord Stand (n Int))
(defop zaehler [(s Int)] -> Int
  (let [p (Stand :n s)
        n (+ (prev n 0) p.n)] n))
;; ---
(module c)
(defrecord Stand (n Int))
;; === swap 3
(module haupt)
(use b)
(use d :as y)
(let [t (+ (prev t 0) 1)]
  [(zaehler 1) (every-when (= t 1) (let [p (Stand :n t)] p.n))])
;; ---
(module b)
(defrecord Stand (n Int))
(defop zaehler [(s Int)] -> Int
  (let [p (Stand :n s)
        n (+ (prev n 0) p.n)] n))
;; ---
(module d)
(defrecord Stand (n Int))
```

Hält eine Zelle einen von ihnen, sagt kein Satz, welcher er in Fassung B ist. Das Modell hält an (Kasten `shapes`), ebenso, wo aus einem zwei werden:

```fuga clean open=shapes ticks=4
(module haupt)
(use a)
(let [k (prev k (An))]
  (= k (An)))
;; ---
(module a)
(defenum Licht (An) (Aus))
;; === swap 2
(module haupt)
(use b :as x)
(use c :as y)
(let [k (prev k (x/An))
      l (prev l (y/An))]
  [(= k (x/An)) (= l (y/An))])
;; ---
(module b)
(defenum Licht (An) (Aus))
;; ---
(module c)
(defenum Licht (An) (Aus))
```

Und fällt einer von zweien weg, bleibt der andere, was er war. `zaehler` zählt weiter:

```fuga clean value=1,2,3,40,50
(module haupt)
(use a)
(use b :as y)
(zaehler 1)
;; ---
(module a)
(defrecord Stand (n Int))
(defop zaehler [(s Int)] -> Int
  (let [z (Stand :n (+ (let [v (prev z (Stand :n 0))] v.n) s))] z.n))
;; ---
(module b)
(defrecord Stand (n Int))
;; === swap 3
(module haupt)
(use a)
(* 10 (zaehler 1))
;; ---
(module a)
(defrecord Stand (n Int))
(defop zaehler [(s Int)] -> Int
  (let [z (Stand :n (+ (let [v (prev z (Stand :n 0))] v.n) s))] z.n))
```

## Modell

Ein Wert trägt im Modell den Namen seines Typs, und eine Zelle hält ihn über den Swap. Deshalb gibt `typed_as_before` nicht den Werten andere Namen, sondern der neuen Fassung die, die ihre Werte tragen: Ein Typ, der gewandert ist, heißt in ihr weiter wie vorher, und ein anderer, der im Text jetzt so heißt, bekommt einen freien Namen. `Session.types` merkt sich, welcher Name im Text zu welchem gehört, für den nächsten Swap.

```python
def renamed_words(trees, names):
    """The program with other names for these words."""
    def over(node):
        if isinstance(node, Atom):
            first, dot, rest = node.text.partition('.')
            return type(node)(names.get(first, first) + dot + rest, node.line, node.path)
        return Seq(node.open, tuple(map(over, node.items)), node.line, node.path)
    return written_anew(trees, tuple(map(over, trees)))


def typed_as_before(trees, s):
    """The new version with the names that the values of the session carry for its types and interfaces: one that is in both
    versions, or that wandered, keeps its name, and no other gets it, an operator neither. And these names, by the one in the text."""
    def free(name, used):
        while name in used:
            name = name.replace('}', "'}")
        return name
    used = [*s.types.values()]
    operators = [t for t in trees if is_call(t) and t.items[0].text in ('defop', 'defnative')]
    names = {name: s.types.get(name) or free(name, used) for t in (*type_forms(trees).values(), *operators) for name in names_given(t)}
    old, new = type_forms(s.islands.trees), type_forms(renamed_words(trees, names))
    same = same_code(old, new)
    gone, kept = [(x, y) for x, y in same if (x, x) not in same and (y, y) not in same], {}
    for x, y in gone:
        if sum(x == v or y == w for v, w in gone) == 1:
            kept |= zip(names_given(new[y]), names_given(old[x]))
    names = {name: kept.get(now) or (free(name, [*used, *kept.values(), *names.values()]) if now in kept.values() else now) for name, now in names.items()}
    return renamed_words(trees, names), {name: now for name, now in names.items() if name != now}
```
