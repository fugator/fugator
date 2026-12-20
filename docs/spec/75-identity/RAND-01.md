---
type: rule
id: RAND-01
title: "random, random2 und random3"
status: decided
decisions:
  - "[[ADR-0092]]"
---
# RAND-01 `random`, `random2` und `random3`

> `(random salz…)` gibt eine `Float` von 0 bis unter 1 aus dem Seed der Island, der Aufrufstelle, dem Tick und dem Salz, ohne Sitzung; das Salz kann fehlen; `random2` und `random3` geben einen `Vec2` und einen `Vec3`, jede Komponente wie `random` mit ihrer Nummer als letztem Salz.

Satz N45 ([[ADR-0092]]), aus `kern.md` 4.6 Nr. 2 und E8. Was der Seed und der Tick sind, sagt [[RAND-03]], was die Aufrufstelle ist, [[RAND-02]], und wie die Zahl aus ihnen wird, [[RAND-04]]. Die Zahl liegt in jedem Tick von 0 bis unter 1:

```fuga clean value=true,true,true
(let [r (random)] (and (>= r 0.0) (< r 1.0)))
```

Mit dem Salz 7 an derselben Stelle gibt jeder Tick eine andere Zahl; `q` hält die vom Tick davor:

```fuga clean value=0.5983622074127197,0.37461864948272705,0.3525694012641907
(let [r (random 7) q (prev r -1.0)] r)
```

```fuga clean value=-1.0,0.5983622074127197,0.37461864948272705
(let [r (random 7) q (prev r -1.0)] q)
```

`random3` gibt einen `Vec3`, dessen Komponenten `random` mit dem Salz 1 und dann 0, 1 und 2 sind; `random2` die ersten beiden davon:

```fuga clean value=0.39249205589294434
(let [v (random3 1)] v.x)
```

```fuga clean value=0.9884089827537537
(let [v (random3 1)] v.z)
```

```fuga clean value=true
(let [v (random2 1)]
  (= v.y (hash-float 0 (hash "/main/v#0") 0 0 1 1)))
```

Ganz verglichen, im ersten Tick an der Stelle `/main#0`:

```fuga clean value=true
(= (random2 1) (vec2 0.33840084075927734 0.413546085357666))
```

```fuga clean value=true
(= (random3 1) (vec3 0.33840084075927734 0.413546085357666 0.49064821004867554))
```

Das Salz geht in `hash-float` ein ([[RAND-04]]) und hat darum einen der Typen, aus denen `hash` rechnet ([[RAND-05]]); ein anderer ist ein Fehler des Typs:

```fuga finding=E-TYP-09@1
(random (id-of 1))
```

## Modell

Ohne Sitzung heißt: Was den Lauf erkennt (`run_of`), geht nicht in die Zahl ein. Eine Zahl `h` aus `hash` macht `fraction` zu einer `Float` ([[RAND-05]]).

```python
for head in ('random', 'random2', 'random3'):
    typer(head)(lambda node, t, head=head: hash_typed(head, node, t, 0, {'random': FLOAT, 'random2': VEC2, 'random3': VEC3}[head]))


def drawn(node, env, run, *salt):
    """random with this salt at this call (RAND-04)."""
    kept, tick = run_of(node, run, node.items[0].text)
    text, keys = call_site(node, env)
    return fraction(mixed(words_of([0, hash_of([text], env), tick & MASK, tick >> WORD & MASK] + list(salt), env)))


@form('random')
def eval_random(node, env, run):
    return drawn(node, env, run, *library_values('random', node, env, run))


@form('random2')
def eval_random2(node, env, run):
    salt = library_values('random2', node, env, run)
    return Vector(tuple(drawn(node, env, run, *salt, n) for n in range(2)))


@form('random3')
def eval_random3(node, env, run):
    salt = library_values('random3', node, env, run)
    return Vector(tuple(drawn(node, env, run, *salt, n) for n in range(3)))
```
