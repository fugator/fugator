---
type: chapter
title: "Sammlungen und Schleifen"
status: draft
date: 2026-12-11
needs:
  - "[[48-for-each]]"
  - "[[50-fn]]"
  - "[[52-defop]]"
---
# Sammlungen und Schleifen

## Aufrufe

```python
OPERATIONS = {            # head: (number of arguments, None for any; the options it takes; positions of its delegates)
    'list': (None, (), ()),
    'range': (1, (), ()),
    'bounded': (2, (), ()),
    'pool': (1, (':capacity', ':init', ':domain', ':overflow'), ()),
    'append': (2, (), ()),
    'filter': (2, (), (1,)),
    'fold': (3, (), (2,)),
    'iterate': (3, (':max',), (2,)),
    'iterate-until': (3, (':max',), (1, 2)),
    'iterate-all': (3, (':max',), (2,)),
    'sum': (1, (), ()),
    'count': (1, (), ()),
    'any': (1, (), ()),
    'all': (1, (), ()),
    'mean': (1, (':else',), ()),
    'min-of': (1, (':else',), ()),
    'max-of': (1, (':else',), ()),
}
AGGREGATES = ('sum', 'count', 'any', 'all', 'mean', 'min-of', 'max-of')


def call_parts(node):
    """The arguments of a call up to its first keyword, then its options by name; None where that does not work out."""
    rest = list(node.items[1:])
    args = []
    while rest and not is_keyword(rest[0]):
        args.append(rest.pop(0))
    words = rest[0::2]
    if len(rest) % 2 or not all(is_keyword(w) for w in words) or len({w.text for w in words}) != len(words):
        return None
    return args, {w.text: v for w, v in zip(words, rest[1::2])}


def type_name(node, scope, owner):
    """Int, Float or Bool where nothing binds the name: the kinds of values the model knows."""
    return is_name(node) and node.text in KINDS and resolve(node, scope, owner, False).binding is None


def scan_operation(node, scope, owner, facts):
    head = node.items[0].text
    parts = call_parts(node)
    if parts is None:
        leave_open(facts, 'signatures', f'{head} in Zeile {node.line} mit einer Angabe ohne Wert oder zweimal')
        return
    args, options = parts
    facts.note('operations', node)
    facts.notes.setdefault('delegates', []).extend(args[i].path for i in OPERATIONS[head][2] if i < len(args))
    if ':init' in options:
        facts.note('delegates', options[':init'].path)
    if with_delegate(node):
        facts.note('delegates', args[1].path)            # the error is E-SAMMLUNG-07, not a function value
    typed = head == 'pool' or (head == 'list' and len(args) == 1 and type_name(args[0], scope, owner))
    if head == 'pool' and not (args and type_name(args[0], scope, owner)):
        leave_open(facts, 'signatures', f'der Typ des Pools in Zeile {node.line}')
    if head == 'pool' and not (':domain' in options and options[':domain'].text == ':cpu'):
        leave_open(facts, 'gpu-pools', f'Pool ohne :domain :cpu in Zeile {node.line}')
    for a in args[1:] if typed else args:
        scan(a, scope, owner, facts)
    for value in options.values():
        if not is_keyword(value):
            scan(value, scope, owner, facts)


for head in OPERATIONS:
    SCANNERS[head] = scan_operation


def scan_vector(node, scope, owner, facts):
    facts.note('vectors', node)
    typed = len(node.items) == 1 and type_name(node.items[0], scope, owner)
    for item in () if typed else node.items:
        scan(item, scope, owner, facts)


def call(f, args, run, node):
    """Call a delegate: a fn or a defop takes the arguments like a call of its name."""
    if not callable(f):
        not_modelled('signatures', f'{show_value(f)} in Zeile {node.line} ist keine Funktion')
    return f(list(args), run, node)


def elements(collection, node):
    return [v for i, v in members(collection, node)]
```

## Listen

```python
def make_list(args, env, run, node):
    """(list a b c) and [a b c]: the values in their order; (list Int) is an empty list of Int."""
    if len(args) == 1 and is_name(args[0]) and args[0].text in KINDS and args[0].text not in env.places:
        return list_of(KINDS[args[0].text])(())
    return items([evaluate(a, env, run) for a in args], f'die Liste in Zeile {node.line}')


@form('list')
def eval_list(node, env, run):
    return make_list(call_parts(node)[0], env, run, node)


def eval_vector(node, env, run):
    return make_list(node.items, env, run, node)


BRACKETS['['] = (scan_vector, eval_vector)


@rule('COLL-EMPTY')
def empty_list(facts):
    """A list without a type: at the start of a prev PREV-08 says it, elsewhere nothing does (NR-39)."""
    starts = [p.start.path for p in facts.notes.get('prevs', []) if p.start is not None]
    empty = [n for n in facts.notes.get('vectors', []) if not n.items]
    empty += [n for n in facts.notes.get('operations', []) if n.items[0].text == 'list' and len(n.items) == 1]
    for node in empty:
        if node.path in starts:
            not_modelled('signatures', f'leerer Startwert ohne Typ in Zeile {node.line}')
        open_question('NR-39', f'leere Liste ohne Typ in Zeile {node.line}')
    return []
```

## Folgen

```python
@form('range')
def eval_range(node, env, run):
    n = evaluate(call_parts(node)[0][0], env, run)
    if not is_int(n):
        not_modelled('signatures', f'range mit {show_value(n)} in Zeile {node.line}')
    return list_of(int)(range(max(n, 0)))


@form('bounded')
def eval_bounded(node, env, run):
    xs, n = [evaluate(a, env, run) for a in call_parts(node)[0]]
    if not isinstance(xs, Items) or not is_int(n):
        not_modelled('signatures', f'bounded mit {show_value(xs)} und {show_value(n)} in Zeile {node.line}')
    if n < 0:
        open_question('NR-61', f'bounded mit {n} in Zeile {node.line}')
    return type(xs)(xs[:n])
```

## Pools

```python
@form('pool')
def eval_pool(node, env, run):
    args, options = call_parts(node)
    kind = KINDS[args[0].text]
    size = evaluate(options[':capacity'], env, run)
    if not is_int(size) or size < 0:
        not_modelled('signatures', f'Pool mit :capacity {show_value(size)} in Zeile {node.line}')
    ring = ':overflow' in options
    if ':init' not in options:
        return pool_of(kind)((EMPTY,) * size, (0,) * size, (), ring)
    init = evaluate(options[':init'], env, run)
    values = tuple(call(init, [i], run, node) for i in range(size))
    if any(type(v) is not kind for v in values):
        not_modelled('signatures', f':init des Pools in Zeile {node.line} gibt einen Wert anderer Art')
    return pool_of(kind)(values, (1,) * size, tuple(range(size)), ring)


def filled(pool, news, node):
    """append into a pool: each new element into the lowest empty place, in their order; the generation there rises."""
    places, generations, order = list(pool.places), list(pool.generations), list(pool.filled)
    for v in news:
        if type(v) is not pool.kind:
            not_modelled('signatures', f'append in Zeile {node.line}: {show_value(v)} in einen Pool anderer Art')
        free = [i for i, p in enumerate(places) if p is EMPTY]
        if free:
            i = free[0]
        elif pool.ring and order:
            i = order.pop(0)                             # the place filled longest ago
        else:
            continue                                     # full: the new element is dropped, and the runtime warns
        places[i], generations[i] = v, generations[i] + 1
        order.append(i)
    return type(pool)(tuple(places), tuple(generations), tuple(order), pool.ring)


@form('append')
def eval_append(node, env, run):
    xs, ys = [evaluate(a, env, run) for a in call_parts(node)[0]]
    if not isinstance(ys, (Items, Pool)):
        not_modelled('signatures', f'append in Zeile {node.line} bekommt {show_value(ys)} statt einer Sammlung')
    news = elements(ys, node)
    if isinstance(xs, Pool):
        return filled(xs, news, node)
    if not isinstance(xs, Items):
        not_modelled('signatures', f'append in Zeile {node.line} an {show_value(xs)}')
    return items(list(xs) + news, f'append in Zeile {node.line}', xs.kind, ys.kind)
```

## Operatoren mit Delegate

```python
def folded(start, xs, step):
    """fold: step with the value so far and each element in its order, beginning with start."""
    value = start
    for x in xs:
        value = step(value, x)
    return value


@form('fold')
def eval_fold(node, env, run):
    start, xs, f = [evaluate(a, env, run) for a in call_parts(node)[0]]
    return folded(start, elements(xs, node), lambda a, x: call(f, [a, x], run, node))


@form('filter')
def eval_filter(node, env, run):
    xs, keep = [evaluate(a, env, run) for a in call_parts(node)[0]]

    def step(kept, m):
        return kept + [m] if truth(call(keep, [m[1]], run, node), f'der Delegate von filter in Zeile {node.line}') else kept
    kept = folded([], members(xs, node), step)
    if isinstance(xs, Pool):
        places = [i for i, v in kept]
        return type(xs)(tuple(v if i in places else EMPTY for i, v in enumerate(xs.places)), xs.generations,
                        tuple(i for i in xs.filled if i in places), xs.ring)
    return type(xs)(v for i, v in kept)


def steps(node, n, env, run):
    """How many steps: below zero like zero, beyond :max only :max."""
    options = call_parts(node)[1]
    limit = evaluate(options[':max'], env, run) if ':max' in options else None
    if not is_int(n) or (limit is not None and not is_int(limit)):
        not_modelled('signatures', f'{node.items[0].text} in Zeile {node.line} mit {show_value(n)} Schritten')
    if limit is not None and limit < 0:
        open_question('NR-61', f':max {limit} in Zeile {node.line}')
    return max(n, 0) if limit is None else min(max(n, 0), limit)


@form('iterate')
def eval_iterate(node, env, run):
    start, n, f = [evaluate(a, env, run) for a in call_parts(node)[0]]
    return folded(start, range(steps(node, n, env, run)), lambda s, i: call(f, [s, i], run, node))


@form('iterate-all')
def eval_iterate_all(node, env, run):
    start, n, f = [evaluate(a, env, run) for a in call_parts(node)[0]]
    stages = [start]
    for i in range(steps(node, n, env, run)):
        stages.append(call(f, [stages[-1], i], run, node))
    return items(stages, f'iterate-all in Zeile {node.line}')


@form('iterate-until')
def eval_iterate_until(node, env, run):
    value, f, done = [evaluate(a, env, run) for a in call_parts(node)[0]]
    limit = evaluate(call_parts(node)[1][':max'], env, run)
    if not is_int(limit):
        not_modelled('signatures', f'iterate-until in Zeile {node.line} mit :max {show_value(limit)}')
    if limit < 0:
        open_question('NR-61', f':max {limit} in Zeile {node.line}')
    for i in range(limit):
        if truth(call(done, [value], run, node), f'die Bedingung von iterate-until in Zeile {node.line}'):
            return value
        value = call(f, [value, i], run, node)
    return value
```

## Aggregate

```python
def tree(values, combine):
    """Neighbours in pairs, level by level; a last one left over goes up a level unchanged."""
    while len(values) > 1:
        values = [combine(values[i], values[i + 1]) if i + 1 < len(values) else values[i] for i in range(0, len(values), 2)]
    return values[0]


def aggregated(node, env, run):
    """The collection of an aggregate and, where it has one, the value of :else, computed in every tick."""
    xs = evaluate(call_parts(node)[0][0], env, run)
    if not isinstance(xs, (Items, Pool)):
        not_modelled('signatures', f'{node.items[0].text} in Zeile {node.line} bekommt {show_value(xs)} statt einer Sammlung')
    options = call_parts(node)[1]
    return elements(xs, node), xs.kind, (evaluate(options[':else'], env, run) if ':else' in options else None)


@form('sum')
def eval_sum(node, env, run):
    vs, kind, _ = aggregated(node, env, run)
    if vs:
        return tree(vs, lambda a, b: apply_operator('+', [a, b]))
    if kind not in (int, float):
        not_modelled('signatures', f'sum in Zeile {node.line} über eine leere Sammlung ohne Zahlen')
    return kind(0)


@form('count')
def eval_count(node, env, run):
    return len(aggregated(node, env, run)[0])


@form('any')
def eval_any(node, env, run):
    return any([truth(v, f'any in Zeile {node.line}') for v in aggregated(node, env, run)[0]])


@form('all')
def eval_all(node, env, run):
    return all([truth(v, f'all in Zeile {node.line}') for v in aggregated(node, env, run)[0]])


@form('mean')
def eval_mean(node, env, run):
    vs, kind, otherwise = aggregated(node, env, run)
    if not vs:
        return otherwise
    total = tree(vs, lambda a, b: apply_operator('+', [a, b]))
    return apply_operator('/', [total, type(total)(len(vs)) if isinstance(total, (int, float)) else len(vs)])


def extreme(node, env, run, better):
    vs, kind, otherwise = aggregated(node, env, run)

    def pick(a, b):
        if apply_operator('<', [b, a]) if better == 'min' else apply_operator('<', [a, b]):
            return b
        if not apply_operator('<', [a, b] if better == 'min' else [b, a]) and show_value(a) != show_value(b):
            open_question('NR-55', f'{show_value(a)} und {show_value(b)} in Zeile {node.line}')
        return a
    return tree(vs, pick) if vs else otherwise


@form('min-of')
def eval_min_of(node, env, run):
    return extreme(node, env, run, 'min')


@form('max-of')
def eval_max_of(node, env, run):
    return extreme(node, env, run, 'max')
```

## Was der Prüfer an den Aufrufen sieht

```python
def with_delegate(node):
    """An aggregate called with a fn after its collection."""
    args = call_parts(node)[0]
    return (node.items[0].text in AGGREGATES and len(args) == 2 and is_call(args[1])
            and args[1].items[0].text == 'fn')


@rule('COLL-SIGNATURES')
def operation_signatures(facts):
    for node in facts.notes.get('operations', []):
        head = node.items[0].text
        count, words, delegates = OPERATIONS[head]
        args, options = call_parts(node)
        if count is not None and len(args) != count and not with_delegate(node):
            not_modelled('signatures', f'{head} in Zeile {node.line} mit {len(args)} Argumenten')
        for word, value in options.items():
            if word not in words:
                not_modelled('signatures', f'die Angabe {word} an {head} in Zeile {node.line}')
        if head == 'pool' and (':capacity' not in options or (':overflow' in options and options[':overflow'].text != ':ring')):
            not_modelled('signatures', f'pool in Zeile {node.line}')
    return []


def over_collection(node, facts):
    """Is what an aggregate takes a collection? A raster is none (kern 5.1); where the text does not show it, the model stops."""
    if collection_kind(call_parts(node)[0][0], facts) is None:
        not_modelled('rasters', f'{node.items[0].text} in Zeile {node.line} über etwas, das keine Sammlung sein muss')
    return True


@rule('COLL-07')
def aggregate_with_delegate(facts):
    for node in facts.notes.get('operations', []):
        if with_delegate(node) and over_collection(node, facts):
            yield Finding('E-SAMMLUNG-07', node.line, f'{node.items[0].text} nimmt genau eine Sammlung und keinen Delegate')


@rule('COLL-01')
def aggregate_without_else(facts):
    for node in facts.notes.get('operations', []):
        if (node.items[0].text in ('mean', 'min-of', 'max-of') and ':else' not in call_parts(node)[1]
                and call_parts(node)[0] and over_collection(node, facts)):
            yield Finding('E-SAMMLUNG-01', node.line, f'{node.items[0].text} braucht :else für eine leere Sammlung')


@rule('COLL-MAX')
def until_without_max(facts):
    for node in facts.notes.get('operations', []):
        if node.items[0].text == 'iterate-until' and ':max' not in call_parts(node)[1]:
            yield Finding('E-SCHLEIFE-01', node.line, 'iterate-until braucht :max')
```

## Was ein Ausdruck ist, soweit der Text es zeigt

```python
def node_at(facts, path):
    node = facts.top[path[0]]
    for k in path[1:]:
        node = node.items[k]
    return node


def bound_expression(node, facts):
    """The expression a let binds to the name at this node; None where a let does not bind it."""
    use = next((u for u in facts.uses if u.path == node.path), None)
    if use is None or use.binding is None:
        return None
    owner = node_at(facts, use.binding.place)
    if not (is_call(owner) and owner.items[0].text == 'let'):
        return None
    return let_parts(owner)[1][use.binding.index]


def hidden(node, facts):
    """Does a binding hide the head of this call?"""
    return any(u.path == node.items[0].path and u.binding is not None for u in facts.uses)


def collection_kind(node, facts, seen=()):
    """'list', 'seq' or 'pool' where the text shows what the collection is; None where it does not."""
    if node.path in seen:
        return None
    seen += (node.path,)
    if isinstance(node, Seq) and node.open == '[':
        return 'list'
    if is_name(node):
        e = bound_expression(node, facts)
        return None if e is None else collection_kind(e, facts, seen)
    if not is_call(node) or hidden(node, facts):
        return None
    head, args = node.items[0].text, node.items[1:]
    if head in ('list', 'iterate-all'):
        return 'list'
    if head in ('range', 'bounded', 'neighbours'):
        return 'seq'
    if head == 'pool':
        parts = call_parts(node)
        return 'pool' if parts and ':domain' in parts[1] and text_of(parts[1][':domain']) == ':cpu' else 'gpu-pool'
    if head == 'for-each' and each_parts(node) is not None:
        return collection_kind(each_parts(node)[0][0][1], facts, seen)
    if head in ('filter', 'append') and args:
        kind = collection_kind(args[0], facts, seen)
        return None if head == 'append' and kind == 'seq' else kind
    if head == 'prev' and len(args) == 2:
        kind = collection_kind(args[1], facts, seen)
        return 'list' if kind == 'seq' else kind
    if head == 'if' and len(args) == 3:
        kinds = {collection_kind(b, facts, seen) for b in args[1:]}
        return kinds.pop() if len(kinds) == 1 else None
    if head == 'let' and let_parts(node) is not None:
        return collection_kind(let_parts(node)[2][-1], facts, seen)
    return None


def fixed_length(node, facts, seen=()):
    """The length of a collection where the text writes it down; None where it does not."""
    if node.path in seen:
        return None
    seen += (node.path,)
    if isinstance(node, Seq) and node.open == '[':
        return 0 if len(node.items) == 1 and is_name(node.items[0]) and node.items[0].text in KINDS else len(node.items)
    if is_name(node):
        e = bound_expression(node, facts)
        return None if e is None else fixed_length(e, facts, seen)
    if not is_call(node) or hidden(node, facts):
        return None
    head, args = node.items[0].text, node.items[1:]
    if head == 'list':
        return 0 if len(args) == 1 and is_name(args[0]) and args[0].text in KINDS else len(args)
    if head == 'range' and len(args) == 1 and is_number(args[0]) and '.' not in args[0].text:
        return max(integer(args[0].text), 0)
    return None
```

## Pools, Folgen und Schlüssel im `for-each`

```python
def kinds_in(node, facts):
    """The kinds of the collections of a for-each, as far as the text shows them."""
    return [collection_kind(c, facts) for name, c in each_parts(node)[0]]


def known(node, kinds):
    if None in kinds:
        not_modelled('signatures', f'die Art einer Sammlung des for-each in Zeile {node.line}')
    return kinds


@rule('COLL-POOLKEY')
def key_at_pool(facts):
    for node in facts.notes.get('for-eachs', []):
        if ':key' in each_parts(node)[1] and 'pool' in known(node, kinds_in(node, facts)):
            yield Finding('E-SAMMLUNG-03', node.line, ':key an einem for-each über einen Pool mit :domain :cpu')


@rule('COLL-TWOPOOLS')
def two_pools(facts):
    for node in facts.notes.get('for-eachs', []):
        kinds = kinds_in(node, facts)
        if len(kinds) > 1 and known(node, kinds).count('pool') > 1:
            yield Finding('E-SAMMLUNG-04', node.line, 'for-each über zwei Pools mit :domain :cpu')


@rule('COLL-BESIDE')
def pool_beside(facts):
    for node in facts.notes.get('for-eachs', []):
        kinds = kinds_in(node, facts)
        if len(kinds) > 1 and 'pool' in known(node, kinds) and any(k in ('list', 'seq') for k in kinds):
            yield Finding('E-SAMMLUNG-05', node.line, 'neben einem Pool steht eine Liste oder Seq')


@rule('COLL-SEQKEY')
def key_at_seq(facts):
    for node in facts.notes.get('for-eachs', []):
        if ':key' in each_parts(node)[1] and 'seq' in known(node, kinds_in(node, facts)):
            yield Finding('E-SAMMLUNG-06', node.line, ':key an einem for-each über eine Seq')


@rule('COLL-LENGTHS')
def lengths_differ(facts):
    for node in facts.notes.get('for-eachs', []):
        collections = [c for name, c in each_parts(node)[0]]
        if len(collections) < 2 or ':wrap' in each_parts(node)[1] or {'pool', 'gpu-pool'} & set(kinds_in(node, facts)):
            continue                                     # beside a pool nothing may stand (COLL-…)
        lengths = [fixed_length(c, facts) for c in collections]
        if None in lengths:
            open_question('NR-54', f'die Länge einer Sammlung des for-each in Zeile {node.line}')
        if len(set(lengths)) > 1:
            yield Finding('W-HINWEIS-05', node.line, f'die Sammlungen haben die Längen {lengths}; ohne :wrap läuft der for-each bis zur kürzesten')
```

## Zustand im Körper

```python
def innermost_context(start, node):
    """Walking from start down to node: 'branch' if the last context passed is a branch of an if, 'element' if the body of a for-each."""
    here, last = start, None
    for k in node.path[len(start.path):]:
        if is_call(here) and here.items[0].text in ('if', 'for-each') and k >= 2:
            last = 'branch' if here.items[0].text == 'if' else 'element'
        here = here.items[k]
    return last


def has_state(node, facts):
    """Does a cell arise in the body of this for-each (kern 3 Nr. 1)? Where the model does not know, it stops."""
    body = each_parts(node)[2]
    inside = [b for b in body]
    for p in facts.notes.get('prevs', []):
        if any(lies_in(p.place, b.path) for b in inside):
            if p.target is None or p.target.binding is None or lies_in(p.target.binding.place, node.path):
                return True
    if any(lies_in(n.path, b.path) for n in facts.notes.get('every-whens', []) for b in inside):
        return True
    entered = [(b, e) for e in facts.notes.get('entered', []) for b in inside if lies_in(e.path, b.path)]
    if any(innermost_context(b, e) == 'branch' for b, e in entered):
        return True
    for b, e in entered:
        open_question('NR-57', f'(entered?) in Zeile {e.line} liest das Element des for-each in Zeile {node.line}')
    for call_, defop in operator_calls(facts):
        if any(lies_in(call_.path, b.path) for b in inside) and in_body(defop, state_places(facts), facts):
            not_modelled('derived', f'{defop.items[1].text} in Zeile {call_.line} kann Zustand haben')
    return False


@rule('COLL-INDEX')
def index_with_state(facts):
    for node in facts.notes.get('for-eachs', []):
        if ':key' in each_parts(node)[1] or None not in [fixed_length(c, facts) for name, c in each_parts(node)[0]]:
            continue
        if has_state(node, facts) and known(node, kinds_in(node, facts))[0] != 'pool':
            open_question('NR-54', f'die Länge der Sammlung des for-each in Zeile {node.line}')
    return []


@rule('COLL-KEYHINT')
def key_without_state(facts):
    for node in facts.notes.get('for-eachs', []):
        if ':key' in each_parts(node)[1] and not has_state(node, facts):
            not_modelled('derived', f'ob im Körper des for-each in Zeile {node.line} etwas je Element stehen bleibt (klein)')
    return []


@rule('COLL-KEYPURE')
def state_in_key(facts):
    for node in facts.notes.get('for-eachs', []):
        key = each_parts(node)[1].get(':key')
        if key is None:
            continue
        for p in facts.notes.get('prevs', []):
            if lies_in(p.place, key.path) and (p.target is None or p.target.binding is None
                                               or lies_in(p.target.binding.place, node.path)):
                yield Finding('E-REIN-01', p.line, 'Zustand im Ausdruck hinter :key')
        for n in facts.notes.get('every-whens', []):
            if lies_in(n.path, key.path):
                yield Finding('E-REIN-01', n.line, 'Zustand im Ausdruck hinter :key: every-when')
        for e in facts.notes.get('entered', []):
            if lies_in(e.path, key.path) and branch_between(key, e):
                yield Finding('E-REIN-01', e.line, 'Zustand im Ausdruck hinter :key: (entered?) in einem eigenen Zweig')
        for call_, defop in operator_calls(facts):
            if lies_in(call_.path, key.path) and in_body(defop, state_places(facts), facts):
                not_modelled('derived', f'{defop.items[1].text} in Zeile {call_.line} hinter :key kann Zustand haben')
```

## Kleine Programme

```small
(list {} {})
```
