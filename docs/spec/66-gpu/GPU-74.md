---
type: rule
id: GPU-74
title: "Ein Raster entsteht nicht im GPU-Körper"
status: decided
diagnostic: E-GPU-04
decisions:
  - "[[ADR-0111]]"
---
# GPU-74 Ein Raster entsteht nicht im GPU-Körper

> `generate`, `fill` und jede geliftete Rechnung über eine Textur oder ein Volumen legen ein Raster an und sind in einem GPU-Körper `E-GPU-04`.

TODO

## Modell

```python
@rule('GPU-74')
def raster_on_the_gpu(facts):
    bodies = gpu_bodies(facts)
    made = calls_of(facts, lambda head: head in ('generate', 'fill')) + [node for node, items in typing(facts).lifts if shows_raster(node, facts)]
    for line in sorted({line for node in made for line in reported(node, bodies)}):
        yield Finding('E-GPU-04', line, 'in einem GPU-Körper entsteht kein Raster; rechne es davor oder lies die Texel mit texel')
```
