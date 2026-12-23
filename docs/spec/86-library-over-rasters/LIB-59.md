---
type: rule
id: LIB-59
title: "Reine Namen der Bibliothek über Rastern"
status: decided
decisions:
  - "[[ADR-0111]]"
---
# LIB-59 Reine Namen der Bibliothek über Rastern

> Ein reiner Name der Bibliothek außer `lerp` und `mix` wird an einem Aufruf über Raster geliftet, wenn er dort nur Texel-Typen nimmt und gibt.

TODO

## Modell

```python
OVER_RASTERS = ('and', 'or', '>', '<=', '>=', 'not=', 'min', 'max', 'clamp', 'abs', 'sqrt', 'floor', 'ceil', 'round', 'fract',
                'floor-int', 'ceil-int', 'round-int', 'int', 'float', 'vec2', 'vec3', 'ivec2', 'ivec3', 'rgb', 'rgba', 'dot',
                'length', 'distance', 'normalize', 'over', 'hash', 'hash-float', 'random', 'random2', 'random3', 'sin', 'cos',
                'tan', 'asin', 'acos', 'atan', 'atan2', 'exp', 'log', 'pow', 'unit-circle', 'angle-of', 'rotate',
                'limit-length', 'smoothstep', 'step', 'noise2', 'noise3', 'fbm', 'fade', 'shift-hue', 'luma', 'gradient-map')


def values_in(node):
    """The arguments of a call and the values of its options."""
    return [a for a in node.items[1:] if not is_keyword(a)]


def typed_over_rasters(typer):
    """The typer of the name sees of each raster the type of its texels; what it gives is the type of one texel (lifted)."""
    def typed(node, t):
        places = [a.path for a in values_in(node)]
        whole = [type_of(a, t) for a in values_in(node)]
        texels = {path: texel_view(got, t) for path, got in zip(places, whole)}
        t.given.update(texels)
        t.types.update(texels)
        result = typer(node, t)
        t.types.update(zip(places, whole))
        for path in places:
            del t.given[path]
        only_beside_texels(whole, whole, node, t)
        return lifted(result, whole, node, t)
    return typed


def computed_over_rasters(compute):
    """The call over rasters computes texel by texel: its arguments once, then the name for the values at each texel,
    each under a name no Fuga name looks like."""
    def over(node, env, run):
        if not any(run.types.get(written(a.path), '').startswith(tuple(f'({name} ' for name in RASTERS)) for a in values_in(node)):
            return compute(node, env, run)
        names = [f'Texel {k}' for k in range(len(values_in(node)))]
        atoms = iter([Atom(name, a.line, a.path) for name, a in zip(names, values_in(node))])
        call = Seq(node.open, node.items[:1] + tuple(a if is_keyword(a) else next(atoms) for a in node.items[1:]), node.line, node.path)
        return over_texels([evaluate(a, env, run) for a in values_in(node)],
                           lambda values: compute(call, Env({**env.values, **dict(zip(names, values))}, env.places), run), node.items[0].text)
    return over


for name in OVER_RASTERS:
    TYPERS[name] = typed_over_rasters(TYPERS[name])
    FORMS[name] = computed_over_rasters(FORMS[name])
```
