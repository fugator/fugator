---
type: rule
id: INCR-18
title: "Klein ist abgeleitet"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 15"
---
# INCR-18 Klein ist abgeleitet

> "Klein" ist eine abgeleitete Eigenschaft.

Der letzte Satz von kern 7 Nr. 15, ohne die Klammer mit dem Verweis auf 9.4 am Ende, wie bei [[PREV-01]] ([[ADR-0085]], Z1). Niemand schreibt „klein“ an einen Ausdruck; das Modell leitet es aus dem Text ab. Ein Aufruf eines eigenen Operators ist nicht klein, wenn dessen Körper etwas rechnet, das nicht klein ist, und steht dann je Aufruf im Bericht, mit dem, was in seinem Körper nicht klein ist (P2, P9). Seine Argumente sind seine Eingänge ([[INCR-09]]):

```fuga clean value=3,3,6,6
(defop summe [(k Int)] -> Int
  (fold 0 (range k) (fn [a i] (+ a i))))
(let [n (+ (prev n 0) 1)]
  (summe (if (< n 3) 3 4)))
```

```pycon
>>> report('''(defop summe [(k Int)] -> Int
...   (fold 0 (range k) (fn [a i] (+ a i))))
... (let [n (+ (prev n 0) 1)]
...   (summe (if (< n 3) 3 4)))''')
L S L S  (fold 0 (range k) (fn [a i] (+ a i)))  (im Aufruf (summe (if (< n 3) 3 4)))
L S L S  (range k)  (im Aufruf (summe (if (< n 3) 3 4)))
L S L S  (summe (if (< n 3) 3 4))
```

Das Argument `(* 0 n)` liest `n`, das sich in jedem Tick ändert; sein Wert bleibt 0, und der Aufruf steht:

```pycon
>>> report('(defop summe [(k Int)] -> Int (count (range k)))\n(let [n (+ (prev n 0) 1)] (summe (* 0 n)))')
L S S S  (count (range k))  (im Aufruf (summe (* 0 n)))
L S S S  (range k)  (im Aufruf (summe (* 0 n)))
L S S S  (summe (* 0 n))
```

Ein Operator, dessen Körper klein ist, steht nicht im Bericht:

```pycon
>>> report('(defop doppelt [(k Int)] -> Int (* k 2))\n(let [n (+ (prev n 0) 1)] (doppelt n))')
```

Eine Methode eines Interface rechnet wie ein `defop` ([[59-interfaces]]) und steht ebenso im Bericht:

```pycon
>>> report('''(definterface T [t] (zahl [(n t)] -> t))
... (instance T Int (zahl [n] (count (range n))))
... (+ (zahl 2) (zahl 3))''')
L S S S  (count (range n))  (im Aufruf (zahl 2))
L S S S  (count (range n))  (im Aufruf (zahl 3))
L S S S  (range n)  (im Aufruf (zahl 2))
L S S S  (range n)  (im Aufruf (zahl 3))
L S S S  (zahl 2)
L S S S  (zahl 3)
```

Ein Zweig von `match` und `xfade` rechnet nur seinen Ausdruck, nicht sein Muster ([[MATCH-02]]), und ein Fall eines Enums und ein Record rechnen nichts als ihre Argumente; ein Operator, der nur so rechnet, ist klein, und `:key` ändert nichts:

```fuga finding=W-HINWEIS-01@3 value=[1|1]
(defenum E (A) (B))
(defop f [(e E)] -> Int (match e ((A) 1) (_ 2)))
(for-each [x [1 2] :key x] (f (A)))
```

```fuga finding=W-HINWEIS-01@3 value=[1.0|1.0]
(defenum E (A) (B))
(defop f [(e E)] -> Float (xfade e ((A) 1.0) ((B) 2.0)))
(for-each [x [1 2] :key x] (f (A)))
```

```fuga finding=W-HINWEIS-01@3
(defrecord P (x Int))
(defop f [(k Int)] -> P (P :x k))
(for-each [x [1 2] :key x] (f x))
```

Was ein `xfade` ansieht, rechnet dagegen; hier steht dort `(count [k])`, und je Element bleibt etwas stehen:

```fuga clean value=[2.0|2.0]
(defenum E (A) (B))
(defop f [(k Int)] -> Float (xfade (if (< (count [k]) 1) (A) (B)) ((A) 1.0) ((B) 2.0)))
(for-each [x [1 2] :key x] (f x))
```

Ob im Körper eines `for-each` etwas je Element stehen bleibt, braucht [[COLL-56]] schon beim Prüfen: wenn im Körper ein Ausdruck steht, der nicht klein ist, auch im Körper eines Operators, den er aufruft. Ob ein Operator der Bibliothek klein ist, weiß das Modell nicht; dort hält es an (Kasten `library`), wie bei `new-id` unter [[EACH-29]]. Eine Liste als Literal im Körper bleibt je Element stehen, und `:key` gibt keinen Hinweis; die eckigen Klammern eines `let` binden Namen und sind keine Liste:

```fuga clean value=[[1|1]|[2|2]]
(for-each [x [1 2] :key x] [x x])
```

```fuga finding=W-HINWEIS-01@1 value=[2|3]
(for-each [x [1 2] :key x] (let [y (+ x 1)] y))
```

Eine Funktion rechnet dort, wo sie aufgerufen wird ([[INCR-20]]). Ruft der Körper eine Funktion, die ein `let` außerhalb bindet, steht, was in ihrem Körper nicht klein ist, je Element; ebenso, wenn das `let` den Namen eines Operators bindet:

```fuga clean value=[0|1]
(let [f (fn [k] (fold 0 (range k) (fn [a i] (+ a i))))]
  (for-each [x [1 2] :key x] (f x)))
```

```fuga finding=W-HINWEIS-01@2 value=[2|3]
(let [f (fn [k] (+ k 1))]
  (for-each [x [1 2] :key x] (f x)))
```

```fuga clean value=[0|1]
(defop summe [(k Int)] -> Int
  (fold 0 (range k) (fn [a i] (+ a i))))
(let [g summe]
  (for-each [x [1 2] :key x] (g x)))
```

Was im Körper eines `fn` steht, rechnet erst dort, wo er aufgerufen wird; ruft ihn im Element niemand auf, steht dort nichts:

```fuga finding=W-HINWEIS-01@1 value=[1|2]
(for-each [x [1 2] :key x] (let [f (fn [k] (count [k]))] x))
```

In den Durchläufen eines `fold` bleibt nichts stehen ([[INCR-21]]); ein `for-each` darin hat nichts, das je Element steht, auch im Körper eines Operators, den nur solche Durchläufe aufrufen:

```fuga finding=W-HINWEIS-01@1 value=4,4,4,4
(fold 0 [1 2] (fn [a y] (+ a (count (for-each [x [1 2] :key x] [x y])))))
```

```fuga finding=W-HINWEIS-01@1 value=4,4,4,4
(defop paare [(k Int)] -> Int (count (for-each [x [1 2] :key x] [x k])))
(fold 0 [1 2] (fn [a y] (+ a (paare y))))
```

Ruft `main` den Operator auf, steht die Liste je Element, auch wenn er sich selbst aufruft: Der Aufruf von außen ist nicht rekursiv.

```fuga clean value=2,2,2,2
(defop paare [(k Int)] -> Int (count (for-each [x [1 2] :key x] [x k])))
(paare 3)
```

```fuga clean value=4,4,4,4
(defop r [(k Int)] -> Int (if (< k 1) 0 (+ (count (for-each [x [1 2] :key x] [x k])) (r (- k 1)))))
(r 2)
```

Klein ist je Ausprägung (kern 9.4): Welche Funktion ein Parameter nennt, weiß erst der Aufruf. Ruft der Körper einen Parameter auf, auch im Körper eines Operators, den er aufruft, hält das Modell an (Kasten `small-instances` in [[71-incremental]]):

```fuga clean open=small-instances
(defop je [(f (Fn [Int] Int))] -> Int
  (count (for-each [x [1 2] :key x] (f x))))
(je (fn [k] (fold 0 (range k) (fn [a i] (+ a i)))))
```

```fuga clean open=small-instances
(defop mit [(f (Fn [Int] Int)) (k Int)] -> Int
  (f k))
(let [f (fn [k] (fold 0 (range k) (fn [a i] (+ a i))))]
  (for-each [x [1 2] :key x] (mit f x)))
```

Welche Instanz ein Aufruf einer Methode nimmt, sagt erst der Typ an seiner Stelle ([[IFACE-11]]). Der Bericht nimmt die, die rechnet; der Prüfer fragt jede Instanz des Interfaces. Sagen alle dasselbe, gilt es, auch wo ein `let` die Methode an einen Namen bindet:

```fuga finding=W-HINWEIS-01@4 value=[2|3]
(definterface T [t] (zahl [(n t)] -> t))
(instance T Int (zahl [n] (+ n 1)))
(instance T Float (zahl [n] n))
(for-each [x [1 2] :key x] (zahl x))
```

```fuga finding=W-HINWEIS-01@4 value=[2|3]
(definterface T [t] (zahl [(n t)] -> t))
(instance T Int (zahl [n] (+ n 1)))
(instance T Float (zahl [n] n))
(let [f zahl] (for-each [x [1 2] :key x] (f x)))
```

Sagen sie Verschiedenes, hält das Modell am selben Kasten an; hier ist nur die Instanz für `Float` klein:

```fuga clean open=small-instances
(definterface T [t] (zahl [(n t)] -> t))
(instance T Int (zahl [n] (count (range n))))
(instance T Float (zahl [n] n))
(for-each [x [1 2] :key x] (zahl x))
```

```fuga clean open=small-instances
(definterface T [t] (zahl [(n t)] -> t))
(instance T Int (zahl [n] (count (range n))))
(instance T Float (zahl [n] n))
(let [f zahl] (for-each [x [1 2] :key x] (f x)))
```

```pycon
>>> report('''(definterface T [t] (zahl [(n t)] -> t))
... (instance T Int (zahl [n] (count (range n))))
... (instance T Float (zahl [n] n))
... (+ (zahl 2) (int (zahl 0.5)))''')
L S S S  (count (range n))  (im Aufruf (zahl 2))
L S S S  (range n)  (im Aufruf (zahl 2))
L S S S  (zahl 2)
```

Ein `fn`, der über einen Pool auf der GPU läuft und in seinem Körper wieder bei demselben Aufruf ankommt, ist rekursiv wie ein Operator ([[INCR-07]]) und nicht klein; er ist auch ein Kreis ([[CYCLE-01]]):

```fuga finding=E-KAUSAL-01@2,W-KOSTEN-02@2,W-KOSTEN-02@2,W-KOSTEN-02@3
(let [ps (pool Float :capacity 2 :init (fn [i] 1.5))
      f (fn [p] (< (count (filter ps f)) (floor-int (seconds now))))]
  (filter ps f))
```

Bindet ein `let` den `fn` an einen Namen, rechnet er dort, wo der Name aufgerufen wird ([[INCR-20]]): Ruft ihn `main` auf, bleibt die Liste je Element stehen; bekommt ihn ein `fold`, bleibt nichts stehen ([[INCR-21]]), ebenso, wenn ein `fold` den Namen eines Operators bekommt:

```fuga clean value=2,2,2,2
(let [f (fn [k] (count (for-each [x [1 2] :key x] [x k])))]
  (f 1))
```

```fuga finding=W-HINWEIS-01@1 value=4,4,4,4
(let [f (fn [a k] (+ a (count (for-each [x [1 2] :key x] [x k]))))]
  (fold 0 [1 2] f))
```

```fuga finding=W-HINWEIS-01@1 value=4,4,4,4
(defop schritt [(a Int) (k Int)] -> Int (+ a (count (for-each [x [1 2] :key x] [x k]))))
(fold 0 [1 2] schritt)
```

Einen Operator, den niemand aufruft, prüft [[COLL-56]], wie er geschrieben steht; dort bleibt die Liste je Element stehen, auch wenn ihn nur ein Operator aufruft, den niemand aufruft:

```fuga clean value=1,1,1,1
(defop paare [(k Int)] -> Int (count (for-each [x [1 2] :key x] [x k])))
(defop zwei [] -> Int (paare 2))
1
```

Geht der `fn` als Wert weiter, an einen Parameter oder an einen anderen Namen, weiß erst die Ausprägung, die ihn aufruft, ob dort etwas stehen bleibt:

```fuga clean open=small-instances
(defop mit [(f (Fn [Int] Int))] -> Int (f 1))
(mit (fn [k] (count (for-each [x [1 2] :key x] [x k]))))
```

```fuga clean open=small-instances
(let [f (fn [k] (count (for-each [x [1 2] :key x] [x k])))
      g f]
  (g 1))
```

Ob ein Operator der Bibliothek klein ist, den das Modell nicht kennt, weiß es nicht; dort hält es an (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(for-each [x [1 2] :key x] (no-such-op x))
```

## Modell

Was ein Ausdruck rechnet, reicht nicht in den Körper eines `fn`; der rechnet, wo er aufgerufen wird ([[INCR-20]]). Ob im Körper eines `for-each` etwas je Element stehen bleibt, fragt zuerst, ob dort etwas rechnet, das nicht klein ist, dann, ob dort, wo der `for-each` läuft, etwas stehen bleiben kann ([[INCR-21]]). Wo er im Körper eines Operators oder eines `fn` steht, folgt das Modell dem Namen, unter dem er aufgerufen wird: dem Namen des Operators oder dem Namen, an den ein `let` den `fn` bindet ([[INCR-20]]); ein `fn`, den kein `let` bindet, läuft, wo er geschrieben steht.

```python
def uses_leading_to(form, facts):
    """The uses of a name that may lead to this defop or method (led_to in PURE-31)."""
    return [u for u in facts.uses if any(f is form for f in led_to(u, facts))]


def recursive(form, facts):
    """Does the defop or the method call itself, also through others?"""
    return any(lies_in(u.path, p) for p in reach(form.path, facts) for u in uses_leading_to(form, facts))


def written_body(form):
    """What a defop, which lies on the top level, or a method, which lies in its instance, computes."""
    return defop_parts(form)[3] if len(form.path) == 1 else form.items[2:]


def large(form, facts):
    """Is a call of this defop or method not small: is it recursive, or does its body compute something that is not small?"""
    return recursive(form, facts) or any(computes_not_small(computing(b), facts) for b in written_body(form))


def agreed(answers, use):
    """What holds of every instance the name of a method may lead to; where they differ, only the type at the call says it."""
    if len(set(answers)) > 1:
        not_modelled('small-instances', f'welche Instanz {use.name} in Zeile {use.line} nimmt')
    return any(answers)


def not_small(node, facts, seen=()):
    """Is this expression not small: a list or a map written out, a form that runs over a collection, or a call of a defop or a method that is
    recursive or computes something in its body that is not small? seen holds the forms on the way to it: one that comes
    back to itself is recursive too."""
    if any(v is node for v in facts.notes.get('vectors', []) + facts.notes.get('maps', [])):
        return True
    if not is_call(node):
        return False
    head = node.items[0]
    if built_in(node, facts) in LOOPS:
        return node.path in seen or not fixed_work(node, facts, seen + (node.path,))
    if head.text not in FORMS and head.text not in OPERATORS and not any(u.path == head.path for u in facts.uses):
        not_modelled('library', f'ob {head.text} in Zeile {node.line} klein ist')
    return any(agreed([large(form, facts) for form in led_to(u, facts)], u) for u in facts.uses if u.path == head.path)


def computing(node):
    """The node and what computes where it computes, but not the body of a fn, which computes where it is called, and
    not a branch of a match or an xfade as such, nor its pattern, which computes nothing (MATCH-02, FADE-22)."""
    yield node
    if is_call(node) and node.items[0].text == 'fn':
        return
    kids = list(getattr(node, 'items', ()))
    if is_call(node) and node.items[0].text == 'match' and match_parts(node) is not None:
        kids = node.items[:2] + tuple(e for p, e in match_parts(node)[1])
    elif is_call(node) and node.items[0].text == 'xfade' and xfade_parts(node) is not None:
        weights, options, branches = xfade_parts(node)
        kids = [weights, *options.values()] + [b.items[1] for b in branches]
    for kid in kids:
        yield from computing(kid)


def body_called(use, facts, seen):
    """The body that a call computes where it stands (INCR-20), by the name at its head: of a defop, of a method, or of the fn that
    a let binds to the name, also through a name that a let binds to another; a record or a case of an enum has none.
    Which function a parameter or another value names, only an instance knows (kern 9.4)."""
    led = led_to(use, facts)
    if led:
        if len(led) > 1:
            agreed([large(form, facts) for form in led], use)
        return written_body(led[0])
    form = node_at(facts.top, use.binding.place)
    if is_call(form) and form.items[0].text in ('defrecord', 'defenum'):
        return []
    if is_call(form) and form.items[0].text == 'let' and use.binding.place not in seen:
        value = let_parts(form)[1][use.binding.index]
        if is_call(value) and value.items[0].text == 'fn' and fn_parts(value):
            return fn_parts(value)[1]
        named = next((u for u in facts.uses if u.path == value.path and u.binding is not None), None)
        if named is not None:
            return body_called(named, facts, seen + (use.binding.place,))
    not_modelled('small-instances', f'welche Funktion {use.name} in Zeile {use.line} nennt')


def computes_not_small(nodes, facts, seen=()):
    """Does something that is not small compute where these nodes compute, also in the bodies they call?"""
    for n in nodes:
        if not_small(n, facts, seen):
            return True
        use = next((u for u in facts.uses if is_call(n) and u.path == n.items[0].path and u.binding is not None), None)
        if use is not None and id(use.binding) not in seen and any(
                computes_not_small(computing(b), facts, seen + (id(use.binding),)) for b in body_called(use, facts, ())):
            return True
    return False


def stands_where(path, facts, seen=()):
    """Can something stand where the part at this path computes? In the body of a defop or of a fn, where they are
    called (INCR-20); not where a form over a collection runs them (INCR-21); as written, where nothing names them."""
    for i in reversed(range(1, len(path))):
        around = node_at(facts.top, path[:i])
        if is_call(around) and around.items[0].text in ('fn', 'defop') or any(around is m for node in facts.notes.get('instance-forms', []) for m in node.items[3:]):
            return around.path not in seen and calls_stand(named_at(around, facts), facts, seen + (around.path,))
    return True


def named_at(function, facts):
    """Where a function is named: a defop or a method by its name, a fn that is the value of a let binding by the bound name, any
    other fn where it is written."""
    if function.items[0].text != 'fn':
        return [u.path for u in uses_leading_to(function, facts)]
    form = node_at(facts.top, function.path[:-2]) if len(function.path) > 2 else None
    if is_call(form) and form.items[0].text == 'let' and function.path[-2] == 1:
        return [u.path for u in facts.uses if u.binding is not None and u.binding.place == form.path
                and let_parts(form)[1][u.binding.index] is function]
    return [function.path]


def calls_stand(places, facts, seen):
    """Can something stand where the function named at these places runs? At the head of a call, where that call can
    stand; as the function of a form over a collection, not. Which function a parameter or another value names, only
    an instance knows (kern 9.4)."""
    for p in places:
        holder = node_at(facts.top, p[:-1]) if len(p) > 1 else None
        if not is_call(holder) or p[-1] != 0 and built_in(holder, facts) not in OVER_COLLECTION:
            not_modelled('small-instances', f'wo die Funktion in Zeile {node_at(facts.top, p).line} läuft')
    return not places or any(stands_where(p, facts, seen) for p in places if p[-1] == 0)


def stands_in(node, facts):
    """Does something stand per element in the body of this for-each?"""
    return any(computes_not_small(computing(b), facts) for b in each_parts(node)[2]) and stands_where(node.path, facts)


STANDING.append(stands_in)
```
