---
type: rule
id: LINE-28
title: "Kein Teil, den es lesen kann"
status: decided
decisions:
  - "[[ADR-0145]]"
diagnostic: E-TIMELINE-02
---
# LINE-28 Kein Teil, den es lesen kann

> Nennt `track`, `texture`, `audio`, `playhead` oder `passed?` keinen Teil einer `Timeline`, den es lesen kann, meldet der Prüfer `E-TIMELINE-02`.

T22 des Pakets ([[ADR-0145]], Karte 4). Verschrieben, eine Spur aus Werten als Bild, eine aus Filmen als Wert, eine Spur statt der `Timeline` und eine statt einer Marke:

```fuga finding=E-TIMELINE-02@4,E-TIMELINE-02@5,E-TIMELINE-02@6,E-TIMELINE-02@7,E-TIMELINE-02@8,E-TIMELINE-02@9 size=1x1
(Video film :file "wal.mp4")
(Timeline stueck
  (Track wind (Key 0:00 0.0)) (Track bild (Clip film 0:00)) (Marker sturm 2:00))
(let [k (playhead stueck.wind)
      a (track stueck.wnd k)
      b (texture stueck.wind k)
      c (track stueck.bild k)
      d (passed? stueck.wind k)
      e (track stueck k)]
  1)
```

Jedes an dem, was es lesen kann:

```fuga clean value=true size=1x1
(Video film :file "wal.mp4")
(Timeline stueck
  (Track wind (Key 0:00 0.0)) (Track bild (Clip film 0:00)) (Marker start 0:00))
(let [k (playhead stueck)
      a (track stueck.wind k)
      b (texture stueck.bild k)
      c (audio stueck.bild k)]
  (passed? stueck.start k))
```

Ohne eine `Timeline`, mit einem Ausdruck statt eines Namens und ohne alles:

```fuga finding=E-TIMELINE-02@1,E-TIMELINE-02@2,E-TIMELINE-02@3,E-TIMELINE-02@4
(let [k (playhead stueck)
      a (track (+ 1 2) k)
      b (passed? stueck.sturm k)
      c (track)]
  1)
```

`texture` kann keinen Klang zeigen, und `audio` kein Bild abspielen:

```fuga finding=E-TIMELINE-02@5,E-TIMELINE-02@6 size=1x1
(Image titel :file "titel.png")
(Sound gong :file "gong.wav")
(Timeline stueck
  (Track bild (Clip titel 0:00)) (Track ton (Clip gong 0:00)))
(let [k (playhead stueck) a (texture stueck.ton k)
      b (audio stueck.bild k)]
  1)
```

Wann `texture` und `audio` eine `Timeline` meinen, sagt [[LINE-38]]. Eine Spur aus `Clip`, die alle rechnen, liest auch `track` ([[LINE-43]]).

Die Meldung sagt, was es gibt:

```pycon
>>> [f.text for f in no_part_to_read(gather(read('(Timeline stueck (Track wind (Key 0:00 0.0)) (Marker sturm 2:00))\n[(track stueck.wnd (seconds 0)) (passed? stueck.wind (seconds 0)) (playhead stuck)]')))]
['stueck.wnd ist kein Teil, den track lesen kann; das geht mit stueck.wind', 'stueck.wind ist kein Teil, den passed? lesen kann; das geht mit stueck.sturm', 'stuck ist kein Teil, den playhead lesen kann; das geht mit stueck']
```

Kann der Name aus einem Modul kommen, das nicht im Programm steht, meldet ihn der Prüfer nicht ([[MOD-52]]):

```fuga finding=E-MODUL-01@1
(use buehne)
(playhead stueck)
```

Ebenso, wo der Name schon `E-NAME-07` ist, weil ihn das Modul so nicht sieht:

```fuga finding=E-NAME-07@4,E-NAME-07@5
(use core :as c)
(use media)
(Timeline stueck (Track wind (Key 0:00 0.0)))
(let [a (track c/stueck.wind (seconds 0.0))
      b (playhead c/stueck)]
  1)
```

Steht dort noch ein Loch, ist das kein Fehler ([[HOLE-02]]); das Modell hält an, wie an jeder Form, die noch keine Quelle nennt:

```fuga clean open=library unfinished=2
(Timeline stueck (Track wind (Key 0:00 0.0)))
(track _ (seconds 0.0))
```

```pycon
>>> gather(read('(track _ _)')).undetermined
['library: (track _ _) in Zeile 1']
```

Nennt eine Form keinen Teil, ist das der einzige Fehler an ihr ([[TYPE-25]]):

```fuga finding=E-TIMELINE-02@2
(Timeline stueck (Track wind (Key 0:00 0.0)))
(let [x (None) a (track stueck.wnd x)] 1)
```

Heißen zwei Timelines gleich, ist nur das der Fehler ([[LINE-01]]); lesen lassen sich die Teile von beiden:

```fuga finding=E-NAME-02@2
(Timeline stueck (Track wind (Key 0:00 0.0)))
(Timeline stueck (Track hell (Key 0:00 0.0)))
(+ (track stueck.wind (seconds 1.0)) (track stueck.hell (seconds 1.0)))
```

Welche der beiden Spuren eines Namens gemeint ist, sagt nichts; ihr Typ ist darum kein zweiter Fehler ([[TYPE-36]]):

```fuga finding=E-NAME-02@2
(Timeline stueck (Track wind (Key 0:00 0)))
(Timeline stueck (Track wind (Key 0:00 true)))
(if (track stueck.wind (seconds 1.0)) 1 2)
```

```fuga finding=E-NAME-02@3
(Timeline stueck
  (Track wind (Key 0:00 0))
  (Track wind (Key 0:00 true)))
(if (track stueck.wind (seconds 1.0)) 1 2)
```

Eine Spur, in der `Key` und `Clip` stehen, ist falsch geschrieben ([[LINE-05]]), und auch das ist der einzige Fehler:

```fuga finding=E-TIMELINE-01@2
(Video wal :file "wal.mp4")
(Timeline stueck (Track wind (Key 0:00 0.0) (Clip wal 0:10)))
(track stueck.wind (seconds 1.0))
```

Was nichts liest, hat auch keinen Typ; der Befund steht darum auch bei denen der Typen, und eine Zusage rechnet ein solches Programm nicht ([[ZS-30]]):

```pycon
>>> [f.line for f in typed_findings(gather(read('(Timeline stueck)\n(track stueck.wind (seconds 1.0))')), 'E-TIMELINE-02')]
[2]
```

## Modell

```python
def readable(head, facts):
    """What a reader with this head can name: the names of the parts, as it writes them."""
    out = []
    for tree in facts.notes.get('timelines', []):
        name = text_of(tree.items[1])
        if head == 'playhead':
            out.append(name)
        elif head == 'passed?':
            out += [f'{name}.{text_of(p.items[1])}' for p in named_parts(tree, 'Marker')]
        else:
            out += [f'{name}.{text_of(p.items[1])}' for p in named_parts(tree, 'Track') if reads_it(head, p, facts)]
    return out


def reads_it(head, track, facts):
    """Can this form read this Track? What is not written as it must be, its own rule reports."""
    pieces = [e.items[0].text for e in track.items[2:] if is_form(e, 'Key') or is_form(e, 'Clip')]
    if head == 'track' and set(pieces) == {'Clip'}:       # LINE-43; a hole may become a fn
        return fns_in(track) != [] and all(is_call(clip.args[0]) or is_blank(clip.args[0]) for clip in pieces_in(track, 'Clip'))
    if pieces and READS_TRACK[head] not in pieces:
        return False
    kinds = [kind_of(clip.args[0].text, facts) for clip in pieces_in(track, 'Clip') if not is_call(clip.args[0])]
    return head == 'track' or all(kind in GIVES[head] for kind in kinds if kind in CLIPS)


def named_part(node, facts):
    return len(node.items) > 1 and text_of(node.items[1]) in readable(node.items[0].text, facts)


def still_named(node, facts):
    """May a hole in the Timeline this form names become the part it reads: a whole entry, or the name of one (FIND-17)?"""
    name, part = named_in(node)
    tree = timeline_named(name, facts.top) if part else None
    return tree is not None and (any(map(is_blank, tree.items[2:])) or f'{name}._' in readable(node.items[0].text, facts))


@rule('LINE-28')
def no_part_to_read(facts):
    for node in facts.notes.get('timeline-reads', []):
        head, said = node.items[0].text, text_of(node.items[1]) if len(node.items) > 1 else 'nichts'
        if said != '_' and not named_part(node, facts) and not still_named(node, facts) and not from_outside(node, said, facts):
            there = ', '.join(name for name in readable(head, facts) if not name.endswith('._'))
            yield Finding('E-TIMELINE-02', node.line, f'{said} ist kein Teil, den {head} lesen kann' + (f'; das geht mit {there}' if there else ''))


TYPINGS.append(lambda facts: list(no_part_to_read(facts)))    # what reads nothing has no type, and ZS-30 does not run it alone
```
