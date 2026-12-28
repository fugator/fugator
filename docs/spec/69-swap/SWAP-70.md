---
type: rule
id: SWAP-70
title: "Ein Typ, der in ein anderes Modul wandert"
status: interpretation
---
# SWAP-70 Ein Typ, der in ein anderes Modul wandert

> Wandert ein Record, ein Enum oder ein Interface unverändert in ein anderes Modul, ist es für den Swap dasselbe.

Eine Auslegung. „Wandert ein `defop` unverändert in ein anderes Modul, behält jede Instanz ihre Zellen“, und „Sein Code ist unverändert, solange seine Namen dasselbe meinen“ (Dokument des Pakets, P15; [[ADR-0074]]). Hält eine Zelle des Operators einen Record, der mit ihm wandert, geht das nur, wenn der Record derselbe bleibt ([[SWAP-04]]). Für die Zelle eines `let` in `main` sagt es kein Satz; [[SWAP-11]] verlangt einen verträglichen Typ, und nach [[MOD-04]] sind zwei gleiche Records in zwei Modulen zwei Typen. Hier wandert `Stand` allein, und `k` zählt weiter:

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

Aus zwei gleichen Typen wird hier einer. Er ist einer der beiden; die Zelle des anderen hat danach einen anderen Typ:

```fuga clean open=shapes ticks=4
(module haupt)
(use a :as x)
(use b :as y)
(let [k (prev k (x/An))
      l (prev l (y/An))]
  [(= k (x/An)) (= l (y/An))])
;; ---
(module a)
(defenum Licht (An) (Aus))
;; ---
(module b)
(defenum Licht (An) (Aus))
;; === swap 2
(module haupt)
(use c)
(let [k (prev k (An))
      l (prev l (An))]
  [(= k (An)) (= l (An))])
;; ---
(module c)
(defenum Licht (An) (Aus))
```

Wandern zwei gleiche zugleich, sagt der Text nicht, welcher Typ welcher ist, und das Modell hält an:

```fuga clean open=shapes ticks=4
(module haupt)
(use a :as x)
(use b :as y)
(let [k (prev k (x/An))
      l (prev l (y/An))]
  [(= k (x/An)) (= l (y/An))])
;; ---
(module a)
(defenum Licht (An) (Aus))
;; ---
(module b)
(defenum Licht (An) (Aus))
;; === swap 2
(module haupt)
(use c :as x)
(use d :as y)
(let [k (prev k (x/An))
      l (prev l (y/An))]
  [(= k (x/An)) (= l (y/An))])
;; ---
(module c)
(defenum Licht (An) (Aus))
;; ---
(module d)
(defenum Licht (An) (Aus))
```

## Modell

Ein Wert trägt im Modell den Namen seines Typs, und eine Zelle hält ihn über den Swap. Deshalb gibt `typed_as_before` nicht den Werten andere Namen, sondern der neuen Fassung die, die ihre Werte tragen: Ein Typ, der gewandert ist, heißt in ihr weiter wie vorher, und ein anderer, der jetzt so heißt, bekommt einen freien Namen. `Session.types` merkt sich, welcher Name im Text zu welchem gehört, für den nächsten Swap.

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
    versions, or that wandered, keeps its name, and no other gets it. And these names, by the one in the text."""
    def types(trees):
        return {t.items[1].text: t for t in trees if is_call(t) and t.items[0].text in ('defrecord', 'defenum', 'definterface')}

    def free(name, used):
        while name in used:
            name = name[:-1] + "'}"
        return name
    used = [*s.types.values()]
    names = {name: s.types.get(name) or free(name, used) for t in types(trees).values() for name in names_given(t)}
    old, new, chosen = types(s.islands.trees), types(renamed_words(trees, names)), {}
    same = same_code(old, new, [(x, y) for x in old for y in new])
    pairs = [(x, y) for x, y in same if (x, x) not in same and (y, y) not in same]
    for x, y in pairs:
        if sum(x == v for v, _ in pairs) > 1 < sum(y == w for _, w in pairs):
            raise Unspecified('shapes', f'welcher von mehreren gleichen Typen {written_name(x)} der in Zeile {old[x].line} ist')
        if y not in chosen and x not in chosen.values():
            chosen[y] = x
    kept = {n: m for x, y in same_code(old, new, [(x, y) for y, x in chosen.items()]) for n, m in zip(names_given(new[y]), names_given(old[x]))}
    names = {name: kept.get(now) or (free(now, used + [*kept.values()]) if now in kept.values() else now) for name, now in names.items()}
    return renamed_words(trees, names), {name: now for name, now in names.items() if name != now}
```
