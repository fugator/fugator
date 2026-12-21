---
type: rule
id: RASTER-17
title: "Ohne Bezugsgröße ist (rel k) ein Fehler"
status: decided
diagnostic: E-GROESSE-02
decisions:
  - "[[ADR-0058]]"
---
# RASTER-17 Ohne Bezugsgröße ist (rel k) ein Fehler

> Hat eine Island keine Bezugsgröße, ist ein `(rel k)` in ihr `E-GROESSE-02`.

Satz N14 zu P4, Karte 7 ([[ADR-0058]]). Im Dokument ist es eine Island ohne `:size`, die nur sendet und `(rel 0.5)` benutzt. Im Modell hat `main` keine Bezugsgröße, wenn das Beispiel keine nennt ([[RASTER-15]]):

```fuga finding=E-GROESSE-02@1
(generate (rel 0.5) (fn [p] 1.0))
```

Ein Volumen braucht keine Bezugsgröße:

```fuga clean value=1x1x1[1.0]
(generate (vox 1 1 1) (fn [p] 1.0))
```

Im Beispiel gilt das auch, wenn `main` mit `output` schreibt: Für das Modell ist `size=` die Größe des Geräts, und ohne das Attribut hat `main` im Beispiel keine ([[ADR-0062]]). Wo niemand eine Größe nennt, etwa in den Programmen der Treiber, die keine Beispiele sind, hat `main` nach [[RASTER-16]] die Größe des Geräts, an das es mit `output` schreibt; die kennt das Modell nicht, es meldet nichts und hält bei den Ausgängen (Kasten `outputs` in [[62-effects]]). Ohne `output` hat `main` dort keine Bezugsgröße. Ein Beispiel ohne Attribut gibt dem Prüfer die Größe `()`, die Treiber geben `None`. Weil das Programm mit `output` zugleich einen Befund hat und anhält, steht es als Sitzung in Python:

```pycon
>>> facts = gather(read('(output main (generate (rel 0.5) (fn [p] 1.0)))'))
>>> facts.size = ()
>>> [(f.code, f.line) for f in RULES['RASTER-17'](facts)]
[('E-GROESSE-02', 1)]
>>> facts.size = None
>>> list(RULES['RASTER-17'](facts))
[]
>>> facts = gather(read('(generate (rel 0.5) (fn [p] 1.0))'))
>>> facts.size = None
>>> [(f.code, f.line) for f in RULES['RASTER-17'](facts)]
[('E-GROESSE-02', 1)]
```

Mit dem Attribut hält das Modell erst bei den Ausgängen:

```fuga clean open=outputs size=2x1
(output main (generate (rel 0.5) (fn [p] 1.0)))
```

## Modell

Ein `(rel k)`, das eine Island außer `main` erreicht, misst die Regel nicht an der Bezugsgröße von `main`; dort hält das Modell an (Kasten `island-rasters` in [[67-rasters]]). Steht es im Körper eines `defop`, den keine Island aufruft, hängt an der Antwort auf [[NR-06]], ob es überhaupt gemessen wird; dort hält das Modell auch an. Einen `defop`, den `main` aufruft, misst die Regel an `main`; der Befund steht an der Zeile des `(rel k)`:

```fuga finding=E-GROESSE-02@1
(defop g [(x Float)] -> Float (let [b (generate (rel 1.0) (fn [p] x))] x))
(g 1.0)
```

Ebenso, wenn `main` es über ein anderes `defop` aufruft:

```fuga finding=E-GROESSE-02@1
(defop h [(x Float)] -> Float (let [b (generate (rel 1.0) (fn [p] x))] x))
(defop g [(x Float)] -> Float (h x))
(g 1.0)
```

```python
@rule('RASTER-17')
def rel_without_size(facts):
    # () : an example without size= (ADR-0062); None: no one names a size, and an output gives main its device's (RASTER-16)
    if facts.size == () or facts.size is None and not facts.notes.get('outputs'):
        for node in facts.notes.get('rel', []):
            if in_other_island(node, facts):
                continue
            if in_uncalled_defop(node, facts):
                leave_open(facts, 'NR-06', f'(rel k) in Zeile {node.line} steht in einem defop, das keine Island aufruft')
            else:
                yield Finding('E-GROESSE-02', node.line, '(rel k) braucht die Bezugsgröße der Island: :size oder einen Ausgang')
```
