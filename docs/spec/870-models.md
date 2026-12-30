---
type: chapter
title: "Modelle mit Skelett"
status: draft
date: 2026-12-29
needs:
  - "[[64-collections]]"
  - "[[70-modules]]"
  - "[[72-sources]]"
  - "[[77-draw]]"
  - "[[79-poses]]"
  - "[[87-files]]"
---
# Modelle mit Skelett

Eine Figur aus Blender oder von einer Seite im Netz soll auf der Bühne stehen, sich bewegen und Striche tragen. Das Kapitel bringt die Regeln des Pakets „Modelle“ ([[ADR-0200]]): eine Quelle `Model`, die eine Datei `.fbx`, `.glb` oder `.gltf` liest, und woraus ihr Wert besteht. Alles Weitere ist gewöhnliches Fuga: Die Lagen der Gelenke rechnet ein `fold` mit `compose` ([[MODEL-36]]), die Haut biegt `:vertex` von `draw` ([[DRAW-33]]), und ein gemalter Strich hängt mit `pose` an einem Gelenk ([[POSE-22]]).

Das Kapitel heißt 870, weil es nach [[87-files]] kommt und bis 99 keine Zahl mehr frei ist; geladen wird es nach seinem Namen, vor [[88-failure]].

Das Modell öffnet keine Datei ([[ADR-0133]], T1). Was in einer steht, schreibt das Drehbuch als `(Model …)`, wie [[MODEL-12]] es baut; ein Feld, das fehlt, ist eine leere Liste. In `:images` stehen Bilder mit ihrer Größe wie an einem `Image` ([[87-files]]); das k-te, von 0 an, ist ein Grau vom Wert k. Was der Host aus einer Datei macht, bevor es ankommt, rechnen kleine Funktionen in den Regeln, an Zahlen, wie sie in einer Datei stehen. Eine Ecke heißt hier, was `Corner` ist, also ein Eckpunkt ([[DRAW-17]]), der weiß, welche Gelenke an ihm ziehen.

```python
def model_kind():
    """A source whose content is a value of the program, written in the script as MODEL-12 builds it."""
    return Kind((':file', ':watch', ':preload'), (':file',), (), delivers=outputs_named(**{CONTENT: (hidden('Model'),)}), content=written_out_model)


LISTS = {'joints': '(list Joint)', 'motions': '(list Motion)', 'parts': '(list Part)', 'images': '(list (Texture Color))'}


def written_out_model(node):
    """The Model a line of the script writes, with an empty list for each field that it leaves out and a grey of the value k
    for its k-th image; ValueError where it is not written so."""
    given = pairs_of(node.items[1:], [':' + f for f in LISTS]) if is_form(node, 'Model') else None
    if given is None:
        raise ValueError(text_of(node))
    fields = {word: text_of(value) for word, value in given.items()}
    if ':images' in given:
        fields[':images'] = greys(given[':images'])
    text = ' '.join(f':{f} {fields.get(":" + f, empty)}' for f, empty in LISTS.items())
    return read('\n' * (node.line - 1) + f'(Model {text})')[0]


def greys(images):
    """The pictures of a model: the k-th, from 0 on, is a grey of the value k, as in a folder of pictures (87-files)."""
    sizes = [medium('Image')(image).size for image in images.items]
    return '[' + ' '.join(f'(fill (pixels {w} {h}) (rgb {k}.0 {k}.0 {k}.0))' for k, (w, h) in enumerate(sizes)) + ']'


FILES['Model'] = DEVICES['Model'] = model_kind()
GIVES['model'] = ('Model',)
SCANNERS['model'] = reading_a_source(None)
```

## Die Records

![[MODEL-09]]

![[MODEL-10]]

![[MODEL-11]]

![[MODEL-08]]

![[MODEL-12]]

## Die Quelle

![[MODEL-03]]

![[MODEL-01]]

![[MODEL-02]]

![[MODEL-04]]

![[MODEL-05]]

![[MODEL-06]]

![[MODEL-07]]

## Gelenke

![[MODEL-13]]

![[MODEL-14]]

![[MODEL-15]]

![[MODEL-16]]

![[MODEL-17]]

![[MODEL-19]]

![[MODEL-18]]

## Bewegungen

![[MODEL-41]]

![[MODEL-20]]

![[MODEL-22]]

![[MODEL-21]]

![[MODEL-23]]

![[MODEL-24]]

![[MODEL-25]]

![[MODEL-26]]

## Teile

![[MODEL-27]]

![[MODEL-28]]

![[MODEL-44]]

![[MODEL-29]]

![[MODEL-43]]

![[MODEL-40]]

![[MODEL-30]]

![[MODEL-31]]

![[MODEL-32]]

![[MODEL-33]]

![[MODEL-34]]

![[MODEL-35]]

![[MODEL-36]]

![[MODEL-37]]

![[MODEL-42]]

![[MODEL-38]]

![[MODEL-45]]

## In welchem Modul die Namen liegen

![[MODEL-39]]
