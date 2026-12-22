# Bibliothek Teil 2, Text und Daten: Fragen zum Entscheiden

Paket Bibliothek Teil 2, Text und Daten, [Issue #372](https://github.com/fugator/fugator/issues/372). Stand vor der ersten Karte: 22.12.2026, geprüft an `main` bei 7563afa. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Worum es geht

**Umfang.** Teil 2 der Bibliothek ist in drei Pakete geteilt (`packages/bibliothek-2.md`, „Worum es geht“, im Zweig von Pull Request 349): „Rechnen und Farbe“ (Pull Request 349, gebaut), dieses, und „Operatoren mit Zustand“. So geschnitten hat es der Koordinator, nicht du. Dieses Paket bringt:

1. **Text**: `str`, `format`, `upper`, `trim`, `join`, `graphemes`, `drop-last-grapheme`, und wie eine Zahl als Text aussieht;
2. **Maps und Paare**: den Typ `Map`, `{…}` in einem Ausdruck, `get`, `entries`, `group-by`, den Typ `Pair`, `pair` und ein Paar im Binder eines `for-each`;
3. **Listen**: `sort-by`, `at` mit seiner Randregel, `at!`, `set-at`, dazu `is-none`;
4. **Vergleichen und Ableiten**: `derive` mit `Ord`, `Hash` und `Lerp`, `<` an Strings, `=` an Listen, Maps und Paaren;
5. **Kurven lesen**: `points` und `length-of`, die [[ADR-0094]] und das Paket „Gemälde und Animation“ (Pull Request 348) der Bibliothek geben.

**Stand.** `python model/spec.py run` über die 30 Dateien in `korpus/neu/`: 15-mal hält das Modell an etwas an, das dieses Paket bringt, in drei Dateien. In `31-daten` sind es 7 von 12 Halten, in `36-bedienung` 4 von 16, in `33-schritte` 4 von 11. Hinter Köpfen, die das Modell nicht kennt, meldet es nichts; dort stehen noch `join` (31, Zeile 68), `format` (36, SZ-03-modul und SZ-05) und `points` (SZ-17, das Szenario in Pull Request 348). Unter den Empfehlungen kommt das Modell an allen 15 Stellen vorbei; zwei Zeilen in 31 ändern sich (Karte 1).

**Der Maßstab.** `31-daten` gruppiert Besuche nach Zonen, sortiert sie nach Dauer und zeigt die drei stärksten Zonen an der Wand. `36-bedienung` lässt Besucher ihren Namen tippen. Mit diesem Paket ist in 31 bestimmt, was `top-zonen` und `gruss` rechnen; es bleiben dort 5 Halte, keiner in diesem Paket: `sin` und `cos` (Pull Request 349, dann [[NR-77]]), `hud`, `output` und der Eingang `(port foyer besuche)`.

**So liest du es.** Vier Punkte bekommen eine Karte, weil ein Programm aus `korpus/neu/` unter der einen Antwort einen Fehler bekommt und unter der anderen nicht, oder auf der Bühne etwas anderes zeigt (ADR-0079 Satz 1): wie man die Teile eines Paars liest (Karte 1), ob ein `for-each` ein Paar gleich in zwei Namen zerlegt (Karte 2), in welcher Reihenfolge die Einträge einer Map stehen (Karte 3) und was als ein Zeichen zählt (Karte 4). Die Wurzeln und Konflikte W1 bis W5 haben keine Karte; sie stehen mit Empfehlung und Grund in einem eigenen Abschnitt (ADR-0079 Satz 4). Die kleinen Fragen P1 bis P15 und die Folgerungen Z1 bis Z8 beantwortet der Merge des Pull Requests dieses Pakets; die Entscheidung nennt jede einzeln (ADR-0047 Satz 4). An drei Punkten zweifle ich, ob man ihre Antwort spürt (W4, P4, P6); sie sagen es, und du kannst für sie eine Karte verlangen (ADR-0079 Satz 5). Jeder Satz, den das Paket vorschlägt, steht am Ende unter „Wortlaut der neuen Sätze“ mit seiner Nummer N1 bis N63. Die Ergebnisse in den Tabellen habe ich von Hand aus den Sätzen berechnet; kein Modell rechnet sie heute.

**Zusagen.** [[ZS-10]] (Noch einmal gleich) verlangt „auf der CPU auf das Bit“. Berühren kann das Paket sie an drei Stellen, und jede hat deshalb einen Satz: die Reihenfolge der Einträge einer Map (Karte 3), die Ordnung beim Sortieren mit gleichen Schlüsseln und mit NaN (N37, N39) und der Text einer `Float` (N13). Kein Operator hat Zustand oder eine Wirkung; N2 macht sie umgebungsfrei, N4 lässt sie sich als deterministisch ausweisen, und damit fallen sie unter [[ZS-30]] (Gehalten gleich); [[AN-01]] verlangt, dass sie es halten. Die Gesetze [[ZS-20]] bis [[ZS-24]] gelten für sie wie für `+` und `take`. [[ZS-19]] berührt das Paket nicht. Keine Empfehlung ändert den Text einer versiegelten Entscheidung; W3 ergänzt eine Aufzählung in [[RAND-05]]. Heute ist der Pull Request Klasse A, weil er nur dieses Dokument bringt; mit dem Bau wird er Klasse C.

## Die Grenze

Was die Dokumente vor diesem hierher gegeben haben, und was damit geschieht:

| Was | Woher | Wohin | Warum |
| --- | --- | --- | --- |
| `str`, `format`, `upper`, `trim`, `graphemes` | `bibliothek-1.md` | hierher, mit `join` und `drop-last-grapheme` | 31 und 36 schreiben sie. |
| `lower` | `bibliothek-2.md` | später | Kein Programm in `korpus/neu/` schreibt es. |
| Satz: `layout`, `Font`, `draw-text`, `text`, `hud` | `bibliothek-1.md` | Paket Zeichnen von Text oder Geräte und Ausgänge | Sie machen aus einem String Glyphen oder ein Bild. |
| Maps, `get`, `entries`, `group-by`, Paare | `bibliothek-1.md`, `sammlungen.md` | hierher | |
| `keys`, `values`, eine Map mit einem Eintrag mehr oder weniger, eine Map aus einer Liste von Paaren | `bibliothek-2.md` | später | Kein Programm schreibt sie. Was Karte 3 sagt, gilt dann auch für sie. |
| der Binder, der zerlegt (N31.7) | `sammlungen.md`, `module.md` | hierher (Karte 2) | Er zerlegt ein Paar, und Paare bringt dieses Paket. |
| `sort-by`, `at` mit Randregel, `set-at`, `is-none` | `bibliothek-1.md` | hierher | |
| `at!` | `bibliothek-1.md` gibt es dem Paket Fehler | der Wert hierher, das Scheitern dorthin (W5) | 33 rechnet damit, und an einem Platz, den es gibt, ist nichts offen. |
| `last!`, `Result`, `raise`, `or-else` über `Result` | `bibliothek-1.md` | Paket Fehler | Kein Programm in `korpus/neu/` schreibt `last!`. |
| `derive` mit `Lerp`, `Hash`, `Ord`, eigene Instanzen von `Lerp` | `kern.md` K5, `bibliothek-1.md` | hierher | |
| `=` an Listen | `typen-records-match.md` | hierher (P13) | |
| `points`, `length-of` | [[ADR-0094]], Pull Request 348 | hierher (P14) | |
| `count` über eine Map | `bibliothek-2.md` | entfällt | Nach W1 ist eine Map keine Sammlung; `(count (entries m))` zählt. |
| `(Array T n)`, `array-of` | `typen-records-match.md`, `sammlungen.md` | eigenes Paket mit `Block` und dem `readback` einer Dimension ([[NR-78]]) | 04 und 33 brauchen sie an Ports, die Größe steht im Typ ([[TYPE-14]]), und ob ein `send` aus einer Liste ein `Array` macht, ist eine Frage der Ports. |

## Einteilung: welche Punkte eine Karte bekommen

Die Karten kommen in der Reihenfolge der Tabelle, eine nach der anderen, und erst, wenn du sagst, dass du bereit bist. Karte 1 kommt vor Karte 2, weil ein Paar ohne den Binder über seine Teile gelesen wird.

| Karte | Frage | Programm von der Bühne | was die Antworten daraus machen | entschiedener Text, den sie berührt |
| --- | --- | --- | --- | --- |
| 1 | Wie liest man die Teile eines Paars? | 31 Zeile 49 `(sort-by summen (fn [p] (- (second p))))` und Zeile 50 `(first p)` | A (Felder): Zeile 50 ist `E-TYP-07`, und `second` in Zeile 49 gibt es nicht; beide schreiben `p.second` und `p.first`. B (`first` und `second` als Operatoren): 31 wie geschrieben | [[LIB-46]]; `kern.md` K1 Regel 4; [[LIB-32]] |
| 2 | Zerlegt ein `for-each` ein Paar gleich in zwei Namen? | 31 Zeile 47 `(for-each [[zone liste] (entries gruppen)] …)` | A (ja, im `for-each`): 31 wie geschrieben. B (nein): `E-FORM-03` in Zeile 47. C (überall, wo ein Name gebunden wird): 31 wie geschrieben | [[EACH-06]]; bei C [[LET-01]] und `kern.md` K1 Regel 7 |
| 3 | In welcher Reihenfolge stehen die Einträge einer Map? | 31 Zeile 46 bis 50 und 68: die drei stärksten Zonen an der Wand, zwei davon mit gleicher Dauer | A (wie zuerst vorgekommen): „foyer, bar, hof“. B (nach Schlüssel): „bar, foyer, hof“ | [[EFFECT-16]], das die Reihenfolge der Bibliothek überlässt |
| 4 | Was zählt als ein Zeichen? | 36 Zeile 45 und 46: ein Name bis 24 Zeichen, die Löschtaste nimmt das letzte | A (was man als ein Zeichen sieht): „👩🏽“ zählt 1, und die Löschtaste nimmt es ganz. B (Codepunkt): Es zählt 2, und die Löschtaste lässt „👩“ stehen | keiner; der Befund N36.4 |

Ohne Karte bleiben die Wurzeln und Konflikte, die kleinen Fragen und die Folgerungen: Kein Programm aus `korpus/neu/` oder eines Szenarios bekommt unter einer anderen Antwort, die entschiedener Text zulässt, einen anderen Fehler, und keines zeigt etwas anderes.

## Was schon gilt

- **Lesen.** „Ein Aufruf steht in `( … )`, ein Vektor in `[ … ]`, eine Map in `{ … }`.“ ([[READ-01]]). „Ein Blatt in Anführungszeichen ist ein String.“ ([[READ-05]]); die Folgen nach einem Backslash nennt [[READ-10]]. Eine Zahl ist „ein Blatt aus Ziffern, mit höchstens einem Punkt dazwischen und höchstens einem Minus davor“ ([[READ-06]]); einen Exponenten gibt es nicht. „Welche Zeichen Unicode als Ziffer führt, sagt seine neueste Fassung.“ ([[READ-15]]).
- **Zugriff.** `ne-abschluss.md` 6.2, Teil A: „Zugriff in eine Liste, Suche, `get` | nein: `Option`, der Compiler verlangt die Behandlung | entschieden (NE1 Punkt 1, N19.6, N31.8)“; „Zugriff mit Randregel `(at xs i :edge :wrap)`, `:clamp` | nein; dieselben Wörter wie bei Rastern (E9 Regel 3) | neu; … an NM“; „`at!`, `last!` und andere Formen mit `!`; `raise` | ja: Der Autor verlangt es | entschieden (NE3)“. „Nein“ heißt dort: Es scheitert nicht.
- **`Option` und Listen.** [[LIB-44]] bis [[LIB-57]]. „`first` und `last` geben das erste und das letzte Element einer Liste als `(Some x)` und `(None)`, wenn sie leer ist.“ ([[LIB-46]]).
- **Maps.** `kern.md` 5.1: „Liste, Map | persistente Strukturen auf der CPU; kein Operator kopiert eine ganze Liste | E8“. [[EFFECT-16]] zitiert N12: „bei Maps in der Reihenfolge, die NM festlegt“. `nf-abschluss.md` 6, vorgelegt und nicht entschieden, verlangt „eine festgelegte Reihenfolge der Einträge einer Map (N31.5; v0.2 für `:exact`). Welche, entscheidet NM: Schlüsselordnung gibt es in beiden Bibliotheken fertig, Einfügeordnung müsste gebaut werden“; für eine exakte Island folgt dasselbe aus [[ZS-10]]. „Strings, Maps und Listen wechselnder Länge im GPU-Körper sind ein Fehler.“ ([[GPU-41]]).
- **Schlüssel.** „Schlüssel sind `Int`, `String`, `Id` und Enums (P5).“ ([[EACH-21]]); ein Enum, „wenn jeder Payload jedes seiner Fälle ein Schlüssel ist“ ([[EACH-24]]); jeder andere Typ hinter `:key` ist `E-TYP-02` ([[EACH-22]]).
- **`derive`.** „`derive` ist eine Umschreibung auf `instance`, feldweise, für eine feste Menge von Interfaces der Bibliothek (`Lerp`, `Eq`, `Hash`, `Ord`, …).“ ([[IFACE-07]]); `kern.md` K5 dazu: „Die Menge und die Regel für diskrete Felder gehören zu NM.“ „`(derive Eq T)` gibt `T` ein `=`, das Feld für Feld vergleicht; hat ein Feld kein `=`, ist das `derive` `E-TYP-12`.“ ([[IFACE-14]]). An Werten einer Typvariable braucht `=` das Interface `Eq` und `<` das Interface `Ord` ([[IFACE-15]], [[IFACE-16]]).
- **`hash`.** Die Argumente zählt [[RAND-05]] auf; wie sie gemischt werden, sagt [[RAND-06]].
- **Kurven.** „`(curve xs)` ist die Kurve aus den Eckpunkten der Liste `xs` in ihrer Reihenfolge.“ ([[DRAW-03]]); „Für Deckung, Länge, `:grow`, `:offset` und `.u` ist ein Bezier-Stück die Folge der 16 geraden Stücke zwischen seinen Punkten bei t = 0, 1/16, 2/16, …, 1.“ ([[DRAW-15]]).

## Die Fragen mit Karte

### Karte 1: Wie liest man die Teile eines Paars?

**Worum es geht.** Ein Paar hält zwei Werte, die verschiedene Typen haben dürfen. Es entsteht aus `(pair zone 12.0)` oder ist ein Eintrag einer Map, Schlüssel und Wert. `31-daten` rechnet zu jeder Zone ihre Summe und sortiert:

```fuga
sortiert (sort-by summen (fn [p] (- (second p))))]          ; stabil
(for-each [p (take sortiert n)] (first p))))
```

**A (Empfehlung): Felder, `p.first` und `p.second`.** Wie die Komponenten eines Vektors (`v.x`, [[LIB-32]]) und die Kanäle einer Farbe (`c.r`, [[LIB-42]]). `first` behält eine Bedeutung: das erste Element einer Liste, als `Option`.

**B: Operatoren, `(first p)` und `(second p)`.** `first` gibt dann an einer Liste eine `Option` und an einem Paar den Wert selbst.

| Programm | A | B |
| --- | --- | --- |
| 31 Zeile 49 `(sort-by summen (fn [p] (- (second p))))` | `second` gibt es nicht; `(fn [p] (- p.second))` | sortiert |
| 31 Zeile 50 `(for-each [p …] (first p))` | `E-TYP-07`: ein Paar ist keine Liste; `p.first` | die Namen der Zonen |
| `(let [p (pair "bar" 12.0)] p.second)` | 12.0 | `E-TYP-11`: kein solches Feld |
| `(let [p (pair "bar" 12.0)] (first p))` | `E-TYP-07` | `"bar"` |
| `(first ["bar" "hof"])` | `(Some "bar")` | `(Some "bar")` |

**Warum A.** Unter B sagt erst der Typ des Arguments, ob `(first x)` eine `Option` ist: Wer eine Zeile liest, sieht nicht, ob noch ein `or-else` fehlt. `kern.md` K1 Regel 4 will „ein Name hat eine Signatur“; Rechenzeichen und `length` über Vektoren sind schon eine Ausnahme ([[ADR-0088]] W2), aber dort bleibt die Bedeutung gleich, hier nicht. **Gegenposition.** 31 ist so geschrieben, wie man es in Clojure oder Haskell gewohnt ist, und `(first p)` steht in einer Kette mit `|>` besser als ein Feldpfad.

**Sätze:** N24.

### Karte 2: Zerlegt ein `for-each` ein Paar gleich in zwei Namen?

**Worum es geht.** `31-daten` geht über die Einträge einer Map und gibt Schlüssel und Wert sofort Namen (Befund N31.7):

```fuga
summen (for-each [[zone liste] (entries gruppen)]
         (pair zone (sum (for-each [b liste] b.dauer))))
```

Heute hält das Modell dort am Kasten `destructuring` in [[48-for-each]] an.

**A (Empfehlung): ja, im Binder eines `for-each`.** Dort darf statt eines Namens ein Vektor aus zwei Namen stehen; das Element ist dann ein Paar, und die Namen sind seine Teile. Sonst nirgends.

**B: nein.** Man bindet das Paar und liest seine Teile.

**C: überall, wo ein Name gebunden wird:** im `for-each`, im `let` und an den Parametern eines `fn`.

| Programm | A | B | C |
| --- | --- | --- | --- |
| 31 Zeile 47 | wie geschrieben | `E-FORM-03`; `(for-each [e (entries gruppen)] (pair e.first (sum (for-each [b e.second] b.dauer))))` | wie geschrieben |
| `(for-each [[k v] (entries {"a" 1 "b" 2})] (+ v 1))` | `[2 3]` | `E-FORM-03` | `[2 3]` |
| `(for-each [[k _] (entries {"a" 1 "b" 2})] k)` | `["a" "b"]` | `E-FORM-03` | `["a" "b"]` |
| `(for-each [[k v] [1 2]] v)` | `E-TYP-09`: ein `Int` ist kein Paar | `E-FORM-03` | `E-TYP-09` |
| `(let [[k v] (pair "a" 1)] v)` | `E-FORM-03` | `E-FORM-03` | 1 |
| `(sort-by summen (fn [[z s]] (- s)))` | `E-FORM-03` | `E-FORM-03` | sortiert |

**Warum A.** Über die Einträge einer Map zu gehen ist der Fall, für den es Paare überhaupt gibt, und die Namen sagen, was in ihnen steckt. Es ist eine Schreibweise, keine neue Bedeutung: `(prev zone …)` im Körper gehört zum Element wie bei jedem Binder ([[EACH-13]]), und `:key zone` geht. **Warum nicht C.** [[LET-01]] sagt „einen Vektor aus Paaren von Name und Ausdruck“, und `kern.md` K1 Regel 7 „`fn` hat nur positionelle Parameter, ohne Typ“; beides müsste sich ändern, ohne dass ein Programm es braucht. Später geht es noch, ohne etwas zu brechen. **Gegenposition.** Unter A lernt man eine Schreibweise, die eine Zeile weiter im `let` nicht geht; B hat keine Ausnahme und kostet in 31 zwei Wörter mehr.

**Sätze:** N25, N26, N27.

### Karte 3: In welcher Reihenfolge stehen die Einträge einer Map?

**Worum es geht.** `group-by` macht aus den Besuchen eine Map von Zone zu Liste, und `entries` gibt sie als Liste von Paaren. Welche Zone zuerst kommt, muss feststehen, sonst zeigt dieselbe Show zweimal etwas Verschiedenes (Befund N31.5). `31-daten` sortiert danach nach der Dauer; `sort-by` lässt Zonen mit gleicher Dauer in der Reihenfolge, in der sie kamen.

Drei Besuche, in dieser Folge: Anna 12 Minuten im foyer, Ben 12 in der bar, Cem 5 im hof.

**A (Empfehlung): wie die Schlüssel zuerst vorkamen.** Bei `group-by` in der Folge der Liste, in `{…}` wie geschrieben.

**B: nach dem Schlüssel geordnet.** `Int` nach der Größe, `String` nach Codepunkten, Enums nach der Folge ihrer Fälle, und für `Id` braucht es eine Ordnung, die es heute nicht gibt.

| Programm | A | B |
| --- | --- | --- |
| 31, die drei Besuche | an der Wand „foyer, bar, hof“ | „bar, foyer, hof“ |
| 31, später: Anna kommt wieder, ihr erster Besuch ist aus der Liste gefallen (Ben, Cem, Anna) | „bar, foyer, hof“: foyer und bar tauschen den Platz | „bar, foyer, hof“, wie vorher |
| `(for-each [[k v] (entries {"rot" 1 "blau" 2})] k)` | `["rot" "blau"]` | `["blau" "rot"]` |
| `(for-each [[k v] (entries (group-by [3 1 2 5] (fn [n] (mod n 2))))] v)` | `[[3 1 5] [2]]` | `[[2] [3 1 5]]` |
| `(= {"a" 1 "b" 2} {"b" 2 "a" 1})` | falsch (P13) | wahr |

**Warum A.** Eine Regel gilt für jeden Schlüssel, auch für `Id`: Ids haben `=` und sonst nichts, „und sonst gibt es mit ihm nichts zu rechnen“ ([[ID-01]]); B müsste für sie eine Ordnung erfinden. Wer eine Map hinschreibt, bekommt sie in seiner Reihenfolge zurück. Und aus A kommt man mit `sort-by` nach B, aus B nicht zurück. **Gegenposition.** Unter B hängt eine Map nur von ihrem Inhalt ab, nicht davon, wie sie entstand; in 31 springt bei gleicher Dauer nichts, wenn alte Besuche herausfallen. `nf-abschluss.md` nennt auch die Kosten: Eine Schlüsselordnung gibt es in den Bibliotheken für Rust fertig, die Reihenfolge des ersten Vorkommens muss die Engine bauen. Weil dieses Paket nur ganze Maps macht (`{…}` und `group-by`), ist das heute eine Liste mit einem Index daneben; teurer wird es, wenn später ein Operator einen Eintrag dazugibt oder wegnimmt.

**Sätze:** N34, N60.

### Karte 4: Was zählt als ein Zeichen?

**Worum es geht.** In `36-bedienung` tippt ein Besucher seinen Namen. Er darf 24 Zeichen haben, und die Löschtaste nimmt das letzte (Zeilen 45 und 46):

```fuga
((Zeichen c) (if (< (graphemes s) 24) (str s c) s))
((Loeschen)  (drop-last-grapheme s))
```

Der Befund dazu, N36.4: „Umlaute, Emoji, Eingabemethoden (IME): "ein Zeichen" ist kein Byte und kein Codepunkt.“ Ein „ü“ ist je nach Tastatur und Betriebssystem ein Codepunkt oder zwei (u und zwei Punkte), ein Emoji mit Hautfarbe zwei, eine Familie fünf.

**A (Empfehlung): was man als ein Zeichen sieht**, nach der Regel von Unicode dafür, den erweiterten Graphem-Clustern (Unicode Standard Annex 29), in der neuesten Fassung.

**B: ein Codepunkt.** Einfacher zu rechnen, ohne Tabelle.

| `s` | `(graphemes s)` unter A | unter B | nach `(drop-last-grapheme s)` unter A | unter B |
| --- | --- | --- | --- | --- |
| `"Müller"`, ü als ein Codepunkt | 6 | 6 | `"Mülle"` | `"Mülle"` |
| `"Müller"`, ü als u und zwei Punkte | 6 | 7 | `"Mülle"` | `"Mülle"` |
| `"Zoë"`, ë als e und zwei Punkte | 3 | 4 | `"Zo"` | `"Zoe"` |
| `"👩🏽"` | 1 | 2 | `""` | `"👩"` |
| `"👨‍👩‍👧"` | 1 | 5 | `""` | Vater und Mutter, das Kind fehlt |
| `""` | 0 | 0 | `""` | `""` |

**Warum A.** Die Operatoren heißen so, und auf der Bühne ist B zu sehen: Die Löschtaste nimmt einem Emoji erst die Hautfarbe und dann das Gesicht. **Was es kostet.** Die Engine braucht die Tabelle von Unicode, als erzeugten Code im Repository oder aus einem Crate; für ein Crate braucht es eine Entscheidung von dir (AGENTS.md Regel 27). Mit einer neuen Fassung von Unicode kann ein neues Emoji 1 statt 2 zählen, wie [[READ-15]] es bei den Ziffern hinnimmt. Das Modell kennt aus den Tabellen seines Python nicht jede Klasse, die der Anhang braucht; wo es sie nicht kennt, etwa an koreanischen Teilsilben oder indischen Schriften, hält es am Kasten `unicode` an, wie [[READ-13]].

**Sätze:** N18, N19, N20.

## Wurzeln und Konflikte

Diese Punkte haben keine Karte, weil kein Programm von der Bühne unter einer anderen Antwort anders läuft oder einen anderen Fehler bekommt (ADR-0079 Satz 4). Sie stehen hier, weil an ihnen viele Sätze hängen oder weil die Empfehlung entschiedenen Text auslegt oder ergänzt. Der Merge entscheidet sie.

### W1 Ist eine Map eine Sammlung? (Konflikt)

**Frage.** Darf eine Map dort stehen, wo eine Sammlung erwartet wird: im `for-each`, in `fold`, `filter`, `count`? `kern.md` 5.1 führt sie in der Tabelle der Sammlungen, und „Sammlungen werden durchlaufen“; [[EFFECT-16]] zitiert „bei Maps in der Reihenfolge, die NM festlegt“. Andererseits ist das Ergebnis eines `for-each` von der Art „seiner ersten Sammlung“ ([[EACH-03]]); über eine Map wäre es eine Map, und aus `(for-each [[zone liste] gruppen] (sum …))` wird keine, denn der Körper gibt einen Wert und keinen Schlüssel.

**Empfehlung.** Nein: Man geht über `(entries m)`, eine Liste von Paaren, wie 31 es schreibt. Eine Map an der Stelle einer Sammlung ist `E-TYP-07`, mit dem Vorschlag `(entries m)` (N36). Die Reihenfolge, die EFFECT-16 meint, ist die von `entries`. Das verengt die Tabelle in `kern.md` 5.1.

**Warum.** Sonst müsste jede Regel über Sammlungen sagen, was sie über eine Map tut: `:key`, `:index`, Zustand je Element, `append`. **Gegenposition.** `(for-each [[k v] m] …)` wäre ein Wort kürzer.

| Programm | ergibt |
| --- | --- |
| `(for-each [[k v] (entries {"a" 1 "b" 2})] v)` | `[1 2]` |
| `(for-each [e {"a" 1}] 0)` | `E-TYP-07` |
| `(count {"a" 1 "b" 2})` | `E-TYP-07` |
| `(count (entries {"a" 1 "b" 2}))` | 2 |

**Sätze:** N33, N36.

### W2 `at` mit Randregel (Konflikt)

**Frage.** `ne-abschluss.md` 6.2 sagt von `(at xs i :edge :wrap)`: „nein“, es scheitert nicht, und vom Beispiel der Palette: „`(at palette i)` ist eine `Option`, der Compiler hat einen Ersatz verlangt; mit `:edge :wrap` bricht der Index um. Nichts scheitert.“ Das liest sich, als gäbe `at` mit `:edge` gleich den Wert. Eine leere Liste hat aber keinen, auch nicht im Kreis; und `kern.md` K1 Regel 4 will eine Signatur je Name, nicht zwei je nach Angabe.

**Empfehlung.** `at` gibt immer eine `Option` (N40). Mit `:edge :wrap` oder `:edge :clamp` ist sie nur über einer leeren Liste `(None)` (N41). Eine andere Randregel ist `E-TYP-09` (N42): `:zero` hätte über einer Liste von Records keinen Wert, und `:mirror` schreibt kein Programm.

**Warum.** Der Typ hängt nicht an einer Angabe, und nichts scheitert. Du hast bei `first` und `last` gegen ein `:else` und für `Option` entschieden ([[ADR-0088]], Karte 3); hier gilt dasselbe. **Was es kostet.** Wer aus einer Palette liest, die nie leer ist, schreibt trotzdem ein `or-else`. Kein Programm in `korpus/neu/` schreibt `at`.

| Programm | ergibt |
| --- | --- |
| `(at [10 20 30] 1)` | `(Some 20)` |
| `(at [10 20 30] 3)`, `(at [10 20 30] -1)` | `(None)` |
| `(at [10 20 30] 4 :edge :wrap)`, `(at [10 20 30] -1 :edge :wrap)` | `(Some 20)`, `(Some 30)` |
| `(at [10 20 30] 7 :edge :clamp)`, `(at [10 20 30] -2 :edge :clamp)` | `(Some 30)`, `(Some 10)` |
| `(at (list Int) 0 :edge :wrap)` | `(None)` |
| `(at [10 20 30] 1 :edge :mirror)` | `E-TYP-09` |
| `(or-else (at [10 20 30] 4 :edge :wrap) 0)` | 20 |

**Sätze:** N40, N41, N42.

### W3 Was `(derive Hash T)` gibt (Konflikt)

**Frage.** 31 schreibt `(derive Eq Hash Besuch)`, und [[IFACE-07]] führt `Hash` in der Menge. [[RAND-05]] zählt die Argumente von `hash` auf: „Zahlen, `Bool`, `String`, `Keyword`, Vektoren, `Color`, Enums ohne Payload, `ShowTime` und `Duration`“; an allem anderen ist `hash` ein Fehler. Records als Schlüssel eines `for-each` schließt [[EACH-22]] aus. Wozu dann `Hash`?

**Empfehlung.** `(derive Hash T)` macht Werte von `T` zu Argumenten von `hash`, `hash-float` und `id-of`, gemischt wie die Werte ihrer Felder in ihrer Folge (N53). `(hash besuch)` ist dann `(hash besuch.name besuch.zone besuch.dauer)`, wie ein Vektor schon seine Komponenten gibt. Das ergänzt die Aufzählung in RAND-05 um Typen, für die ein Programm es ausdrücklich verlangt; ein Record ohne `derive` bleibt `E-TYP-09`. Schlüssel bleiben, was [[EACH-21]] sagt, auch in einer Map (N28).

**Warum.** Es ist die einzige Stelle, an der ein Programm von `Hash` etwas hat. Ohne sie wäre `(derive Hash Besuch)` erlaubt und täte nichts.

| Programm | ergibt |
| --- | --- |
| `(defrecord B (n Int) (m Int)) (derive Hash B) (= (hash (B :n 1 :m 2)) (hash 1 2))` | wahr |
| `(defrecord B (n Int)) (hash (B :n 1))` | `E-TYP-09`, wie heute |
| `(defenum F (A) (B (n Int))) (derive Hash F) (= (hash (B 7)) (hash 1 7))` | wahr: die Nummer des Falls, dann der Payload |
| `(defrecord B (xs (List Int))) (derive Hash B)` | `E-TYP-12`: eine Liste hat kein `Hash` |
| `(defrecord B (n Int)) (derive Hash B) (for-each [b [(B :n 1)] :key b] 0)` | `E-TYP-02`, wie heute ([[EACH-22]]) |

**Sätze:** N47, N53, N56.

### W4 `derive Lerp` an einem Feld, das nicht mischt (Wurzel)

**Frage.** `kern.md` K5 gibt der Bibliothek „die Regel für diskrete Felder“: Was tut `lerp` mit einem Feld aus `Int`, `Bool`, `String` oder einem Enum?

**Empfehlung.** Nichts von selbst: Hat ein Feld kein `Lerp`, ist `(derive Lerp T)` `E-TYP-12`, wie bei `Eq`, `Ord` und `Hash` (N56). Wer einen solchen Record mischen will, schreibt die Instanz und sagt darin, wann das Feld springt:

```fuga
(defrecord Look (hell Float) (form Form))          ; Form ist ein Enum
(instance Lerp Look
  (lerp [a b w] (Look :hell (lerp a.hell b.hell w) :form (if (< w 0.5) a.form b.form))))
```

**Warum.** Jede feste Regel ist an einer Stelle falsch. Springt das Feld in der Mitte, wie ein Enum-Control nach `:snap` und wie CSS es tut, bleibt es in `smooth` für immer stehen: `smooth` mischt in jedem Tick mit einem kleinen Gewicht, bei 60 Hz und 0.2 s mit 0.08, und kommt nie über die Hälfte (`korpus/08-smooth`). Springt es sofort zum Ziel, stimmt `smooth`, und in einem `xfade` ist es schon am Anfang der Blende beim neuen Zweig. Hält es den Anfang bis zum Ende, wie [[DRAW-13]] es entlang einer Kurve tut, stimmt der letzte Tick einer Blende, und `smooth` steht wieder. Ein Fehler lässt den Autor wählen, und eine Regel kann später kommen, ohne ein Programm zu brechen.

**Zweifel.** Kein Programm in `korpus/neu/` leitet `Lerp` ab; der alte Korpus tut es in `08-smooth` mit Feldern aus `Float` und `Vec2`, und die gehen. Sobald ein Look ein Enum trägt, spürst du die Antwort beim Schreiben. Willst du lieber eine Regel, sag es, dann bekommt der Punkt eine Karte.

| Programm | ergibt |
| --- | --- |
| `(defrecord L (x Float) (p Vec2)) (derive Lerp L) (let [m (mix (L :x 0.0 :p (vec2 0.0 0.0)) (L :x 1.0 :p (vec2 2.0 4.0)) 0.5)] m.p)` | (1.0, 2.0) |
| `(defrecord L (x Float) (n Int)) (derive Lerp L)` | `E-TYP-12` |
| `(defrecord A (x Float)) (defrecord B (a A)) (derive Lerp A) (derive Lerp B)` | kein Fehler |
| `(defenum F (A) (B)) (derive Lerp F)` | `E-TYP-12` (N57) |

**Sätze:** N54, N56, N57.

### W5 `at!`: der Wert hier, das Scheitern im Paket Fehler

**Frage.** `33-schritte` liest in der innersten Schleife mit `(at! xs i)`. Dass `at!` scheitert, wenn es den Platz nicht gibt, ist entschieden (NE3); was Scheitern im Modell tut, sagt erst das Paket Fehler, und Teil 1 hat `at!` deshalb dorthin gegeben.

**Empfehlung.** Dieses Paket bringt den Satz (N43) und den Wert an einem Platz, den es gibt. Gibt es ihn nicht, hält das Modell an einem neuen Kasten `failure` an, bis das Paket Fehler kommt; einen Fehler erfinden muss es dafür nicht.

**Warum.** In 33 gibt es jeden Platz, und mit `at!` und `set-at` ist die Schleife bestimmt. `last!` bringt es nicht: Kein Programm in `korpus/neu/` schreibt es.

| Programm | ergibt |
| --- | --- |
| `(at! [10 20 30] 1)` | 20 |
| `(at! [10 20 30] 3)` | scheitert; das Modell hält am Kasten `failure` an |
| `(+ 1 (at! [1 2] 0))` | 2 |

**Sätze:** N3, N43.

## Kleine Fragen

Bei jeder sagt entschiedener Text die Richtung, oder die Empfehlung ergänzt ihn, wo er schweigt. Der Merge entscheidet sie einzeln (ADR-0047 Satz 4).

**P1 Modul, Reinheit, GPU.** Alle Namen dieses Pakets liegen in `core` (N1): 31 schreibt nur `(use core)` und ruft `format`, `upper`, `trim` und `join`. Das Modul `text` aus [[LIB-01]] bleibt dem Satz (`layout`, `Font`). Die Operatoren sind umgebungsfrei (N2) und deterministisch (N4), und außer `at!` scheitert keiner (N3). In einem GPU-Körper sind Strings, Maps und Listen wechselnder Länge schon `E-GPU-04` ([[GPU-41]]), ebenso alles, was dort etwas anlegt ([[GPU-29]]); das trifft jeden Operator dieses Pakets, der einen String, eine Map oder eine Liste gibt. `pair`, `is-none`, `at` und was `derive` schreibt, legen nichts an und gehen dort (N5). An einer Liste fester Länge hält das Modell dort weiter an [[NR-54]] an.

**P2 `str`.** Hängt die Texte seiner Argumente aneinander, eines oder mehr (N6). Einen Text haben `String`, `Int`, `Float`, `Bool`, `Keyword` und Enums, deren Fälle keinen Payload tragen (N11, N12); alles andere ist `E-TYP-09`, auch eine Farbe oder ein Vektor. Eine Zeit schreibt man als Zahl: `(str (seconds now))`.

| Programm | ergibt |
| --- | --- |
| `(str "Jul" "ia")` | `"Julia"` |
| `(str 3 " von " 5)` | `"3 von 5"` |
| `(str true)`, `(str :closed)` | `"true"`, `":closed"` |
| `(defenum Akt (Intro) (Finale)) (str (Finale))` | `"Finale"` |
| `(str (vec2 1.0 2.0))`, `(str [1 2])` | `E-TYP-09` |
| `(str)` | `E-AUFRUF-01` |

**P3 `format`.** Setzt seine Argumente der Reihe nach an die Stellen `{}` (N7), mit demselben Text wie `str`. Das Muster steht als String im Programm (N8), damit der Prüfer zählen kann: Passt die Zahl der Argumente nicht, ist es `E-AUFRUF-01` (N10). Eine geschweifte Klammer selbst schreibt man doppelt (N9), wie in Rust und Python. Alle vier Aufrufe in `korpus/neu/` haben ein Muster als Literal und ein Argument.

| Programm | ergibt |
| --- | --- |
| 31 Zeile 55 mit `n` = `"  Anna "`: `(format "Hallo {}" (upper (trim n)))` | `"Hallo ANNA"` |
| SZ-05 Zeile 39 mit 17: `(format "Besucher heute: {}" 17)` | `"Besucher heute: 17"` |
| `(format "{} von {}" 3 5)` | `"3 von 5"` |
| `(format "{} von {}" 3)`, `(format "Hallo" 3)` | `E-AUFRUF-01` |
| `(format "{{{}}}" 3)` | `"{3}"` |
| `(format "{0}" 3)`, `(format "a}" 3)` | `E-FORM-03` |
| `(let [m "{}"] (format m 3))` | `E-FORM-03` |

**P4 Wie eine `Float` als Text aussieht.** Mit den wenigsten Ziffern, aus denen beim Lesen wieder dieselbe `Float` wird, immer mit Punkt und nie mit Exponent (N13): So liest [[READ-06]] den Text wieder als dieselbe `Float`. NaN und Unendlich heißen `NaN`, `inf` und `-inf` (N14); das Modell bildet beide nicht und hält am Kasten `non-finite` an.

| Programm | ergibt |
| --- | --- |
| `(str 0.1)`, `(str (+ 0.1 0.2))` | `"0.1"`, `"0.3"` |
| `(str (/ 1.0 3.0))` | `"0.33333334"` |
| `(str 12.0)`, `(str 12)` | `"12.0"`, `"12"` |
| `(str 0.00001)`, `(str (* 100000.0 100000.0))` | `"0.00001"`, `"10000000000.0"` |
| `(str -0.0)` | `"-0.0"` |

**Zweifel.** Kein Programm in `korpus/neu/` schreibt eine `Float` in einen Text; alle vier `format` nehmen einen String oder einen `Int`. Wer an der Wand „12.3 s“ will und nicht „12.283334 s“, vermisst eine Zahl der Stellen. Ich lasse sie weg, bis ein Programm sie schreibt; `{:.1}` ist als `E-FORM-03` dafür frei (N9). Willst du sie gleich, sag es.

**P5 `upper`, `trim`, `join`.** `upper` nimmt die Großschreibung von Unicode ohne Rücksicht auf eine Sprache, auch wo aus einem Zeichen zwei werden (N15): „Straße“ wird „STRASSE“. `trim` nimmt Leerraum an beiden Enden weg, und Leerraum ist, was Unicode so nennt, auch das geschützte Leerzeichen (N16); beim Lesen eines Programms ist das anders ([[READ-16]]), aber hier kommt der Text von Menschen. `join` nimmt eine `(List String)` und setzt den zweiten String dazwischen (N17). Alle drei Tabellen gelten in der neuesten Fassung von Unicode (N20).

| Programm | ergibt |
| --- | --- |
| `(upper "straße")` | `"STRASSE"` |
| `(trim "  Anna \n")`, `(trim " ")` | `"Anna"`, `""` |
| `(join ["foyer" "bar"] ", ")`, `(join ["foyer"] ", ")` | `"foyer, bar"`, `"foyer"` |
| `(join (list String) ", ")` | `""` |
| `(join [1 2] ", ")` | `E-TYP-09` |

**P6 Wann zwei Strings gleich sind.** Wenn sie dieselben Codepunkte in derselben Folge haben (N21). [[IFACE-01]] sagt, dass Strings „von selbst“ vergleichen, aber nicht wie. Ein „ü“ als ein Codepunkt und eines aus u und zwei Punkten sind damit verschieden, obwohl man es nicht sieht. Der andere Weg wäre, vor dem Vergleich in eine Form zu bringen (NFC); dann hätten zwei gleiche Strings verschiedene `hash` ([[RAND-06]] rechnet aus den Bytes) und verschiedene Zahlen von Codepunkten.

**Zweifel.** Auf der Bühne kann das auffallen: Schreibt ein Gerät „Süd“ mit zwei Codepunkten und das andere mit einem, stehen in 31 zwei Zonen „Süd“ an der Wand. Der bessere Ort dafür ist der Eingang: Das Paket Geräte kann sagen, dass ein Text von außen in NFC ankommt. Kein Programm in `korpus/neu/` zeigt den Unterschied an einem Text, den es selbst schreibt.

**P7 Paare.** `(pair a b)` gibt ein `(Pair A B)` (N23). Mehr als zwei Teile hat ein Record mit eigenen Namen. Ein Paar ist kein eigener Record: `with` nimmt es nicht ([[REC-11]]), wie einen `Vec2`.

| Programm | ergibt |
| --- | --- |
| `(defop f [(p (Pair String Int))] -> Int p.second) (f (pair "a" 1))` | 1 (Karte 1 A) |
| `(f (pair 1 "a"))` mit demselben `f` | `E-TYP-09` |
| `(pair 1)` | `E-AUFRUF-01` |

**P8 `{…}` in einem Ausdruck.** Ist die Map mit diesen Einträgen, Schlüssel und Wert abwechselnd, beides Ausdrücke (N29). Damit beantwortet das Paket N31.6: Es ist dieselbe Klammer, aber nicht dieselbe Bedeutung wie in `(Preset calm {wobble 0.0 hue 0.0})` und `(Cue 1 "Intro" :set {szene (Intro)})`. Dort steht sie in einer Deklaration, `wobble` ist der Name eines Controls und keine Variable, und die Werte haben verschiedene Typen; was sie dort heißt, sagt die Deklaration, wie bei einem Timecode ([[READ-20]]). Steht ein Schlüssel zweimal da, gilt der letzte Wert am Platz des ersten, mit einer Warnung zur Laufzeit (N31), wie `ne-abschluss.md` es für doppelte Schlüssel sagt: „festgelegtes Ergebnis, Warnung zur Laufzeit“. Eine leere Map `{}` braucht wie `[]` eine Stelle, die ihren Typ festlegt; sonst ist sie `E-TYP-01` ([[TYPE-13]]).

| Programm | ergibt |
| --- | --- |
| `(get {"a" 1 "b" 2} "b")` | `(Some 2)` |
| `(let [n 3] (get {n (* n n)} 3))` | `(Some 9)` |
| `(get {"a" 1 "b" 2.0} "a")` | `(Some 1.0)`: die 1 ist eine `Float`, wie in `[1 2.0]` |
| `{"a" 1 "b" true}` | `E-TYP-09` |
| `{"a" 1 "b"}` | `E-FORM-03` (N30) |
| `{1.5 "a"}` | `E-TYP-02`: `Float` ist kein Schlüssel (N28) |
| `(entries {"a" 1 "b" 2 "a" 3})` | die Paare `"a"` 3 und `"b"` 2, mit einer Warnung |
| `(let [m {}] 1)` | `E-TYP-01` |

**P9 `get`, `entries`, `group-by`.** `(get m k)` ist eine `Option` (N32), wie entschieden. `(entries m)` ist die Liste der Paare (N33). `(group-by xs f)` ruft `f` je Element einmal und sammelt die Elemente mit gleichem Schlüssel in der Folge von `xs` (N35). `f` ist ein Delegate wie der von `filter`: rein, mit den Codes aus [[COLL-30]].

| Programm | ergibt |
| --- | --- |
| `(get {"a" 1} "c")` | `(None)` |
| `(get {"a" 1} 1)` | `E-TYP-09` |
| `(or-else (get (group-by [1 2 3 4] (fn [n] (mod n 2))) 0) (list Int))` | `[2 4]` |
| `(entries (group-by (list Int) (fn [n] n)))` | `[]` |
| `(group-by [1.5 2.5] (fn [x] x))` | `E-TYP-02` |
| `(group-by [1 2] (fn [n] (prev n 0)))` | `E-REIN-01` |

**P10 `sort-by`.** Aufsteigend nach dem Schlüssel, Elemente mit gleichem Schlüssel behalten ihre Folge (N37); 31 verlässt sich darauf („stabil“) und sortiert mit `(- …)` absteigend. Der Schlüssel braucht `Ord` (N38). NaN steht hinter jeder anderen Zahl (N39): `ne-abschluss.md` 6.5 gibt der Bibliothek die Frage, „was … Sortieren mit NaN ergeben“. `<` ist mit NaN immer falsch ([[NUM-18]]); ohne einen Satz hinge die ganze Reihenfolge davon ab, wie sortiert wird. Weil auch `(- NaN)` NaN ist, steht in 31 eine Zone mit kaputter Summe am Ende und nie an der Spitze.

| Programm | ergibt |
| --- | --- |
| `(sort-by [3 1 2] (fn [n] n))` | `[1 2 3]` |
| `(sort-by [3 1 2] (fn [n] (- n)))` | `[3 2 1]` |
| `(sort-by ["b2" "a1" "b1"] (fn [s] (graphemes s)))` | `["b2" "a1" "b1"]`, alle gleich lang |
| `(sort-by ["Zoo" "anna" "Öl"] (fn [s] s))` | `["Zoo" "anna" "Öl"]` (P11) |
| `(sort-by [1.0 NaN 0.5] …)` mit einem gerechneten NaN | 0.5, 1.0, NaN; das Modell hält am Kasten `non-finite` an |
| `(sort-by [(vec2 1.0 0.0)] (fn [v] v))` | `E-TYP-12`: `Vec2` hat kein `Ord` |

**P11 Was `Ord` hat.** `Int`, `Float`, `String`, `ShowTime` und `Duration` von selbst (N49); ein Record oder Enum nach `(derive Ord …)`. `<` an einem Typ ohne `Ord` ist `E-TYP-12`, wie `=` an einem ohne `Eq` heute; an Vektoren bleibt es `E-TYP-09`, wie das Modell es schon meldet. Strings ordnet `<` nach Codepunkten (N50), wie Islands nach ihrem Namen ([[ISLAND-25]]): Alle Großbuchstaben kommen vor den kleinen und Umlaute hinter z. Eine Ordnung wie im Telefonbuch hängt an der Sprache und braucht große Tabellen; kein Programm sortiert nach einem String. Records ordnet das erste Feld, in dem einer vor dem anderen steht (N51), Enums erst der Fall in der Folge von `defenum`, dann der Payload (N52).

| Programm | ergibt |
| --- | --- |
| `(< "bar" "foyer")`, `(< "a" "ab")` | wahr, wahr |
| `(< "Zoo" "anna")`, `(< "Öl" "anna")` | wahr, falsch |
| `(defrecord V (a Int) (b Int)) (derive Ord V) (< (V :a 1 :b 9) (V :a 2 :b 0))` | wahr |
| `(defrecord V (a Int)) (< (V :a 1) (V :a 2))` | `E-TYP-12` |
| `(defenum G (Klein) (Gross)) (derive Ord G) (< (Klein) (Gross))` | wahr |
| `(< true false)` | `E-TYP-12` |
| `(defop groesste [(x t) (y t)] -> t :where [(Ord t)] (if (< x y) y x)) (groesste "a" "b")` | `"b"` |

**P12 `derive`.** Die feste Menge ist `Eq`, `Ord`, `Hash` und `Lerp` (N47), die [[IFACE-07]] nennt; mehrere in einem `derive` stehen für mehrere (N48), wie in 31 Zeile 40. Ein Feld ohne das Interface macht das `derive` zu `E-TYP-12` (N56), wie [[IFACE-14]] es für `Eq` sagt. Eine eigene Instanz schreibt ein Programm nur für `Lerp` und für seine eigenen Interfaces: `Eq`, `Ord` und `Hash` ruft die Bibliothek an Schlüsseln und beim Sortieren auf (`kern.md` 3 Nr. 3), und eine Instanz, nach der a = b gilt und b = a nicht, fände kein Prüfer. Eine `instance` von ihnen ist deshalb `E-TYP-16` (N58), ebenso ein `derive` mit einem Interface des Programms: Dafür weiß `derive` nicht, was es schreiben soll.

| Programm | ergibt |
| --- | --- |
| 31 Zeile 40 `(derive Eq Hash Besuch)`, dann `(= b b)` | wahr |
| `(defrecord L (x Float)) (derive Eq Eq L)` | `E-TYP-14` ([[IFACE-05]]) |
| `(defrecord L (x Float)) (instance Eq L (= [a b] true))` | `E-TYP-16` |
| `(definterface Mischen [t] (mischen [(a t) (b t)] -> t)) (defrecord L (x Float)) (derive Mischen L)` | `E-TYP-16` |
| `(derive Lerp Vec2)` | `E-TYP-14`: `Vec2` hat schon eines ([[LIB-40]]) |

**P13 `=` an Listen, Maps und Paaren.** Zwei Listen sind gleich, wenn sie gleich lang und Platz für Platz gleich sind (N59); zwei Maps, wenn ihre `entries` gleich sind, unter Karte 3 A also auch in der Reihenfolge (N60), denn sonst gäben zwei gleiche Maps verschiedene Anzeigen; ein Paar vergleicht, ordnet und mischt wie ein Record aus zwei Feldern, wenn beide Teile es können (N61). Hat ein Teil kein `=`, ist es `E-TYP-12`. Damit geht `(derive Eq T)` auch für einen Record mit einer Liste. `Ord` und `Hash` haben Listen und Maps nicht; kein Programm braucht es.

| Programm | ergibt |
| --- | --- |
| `(= [1 2] [1 2])`, `(= [1 2] [1 2 3])` | wahr, falsch |
| `(= (pair 1 "a") (pair 1 "a"))` | wahr |
| `(sort-by [(pair 2 "a") (pair 1 "b") (pair 1 "a")] (fn [p] p))` | die Paare 1 `"a"`, 1 `"b"`, 2 `"a"` |
| `(defrecord L (xs (List Int))) (derive Eq L) (= (L :xs [1]) (L :xs [1]))` | wahr; hielt bisher am Kasten `library` an |
| `(defrecord K (n Int)) (= [(K :n 1)] [(K :n 1)])` | `E-TYP-12` |

**P14 `points` und `length-of`.** `(points c)` gibt die Eckpunkte zurück, aus denen `(curve xs)` die Kurve gemacht hat, Anker und Griffe (N62): SZ-17 projiziert so jeden Punkt eines Strichs in die Ebene des Bilds. `(length-of c)` ist die Länge der geraden Stücke, mit denen auch `:grow` misst ([[DRAW-15]], [[DRAW-60]]), addiert vom Anfang an (N63), ohne Drehung oder Größe von außen. SZ-17 braucht `length-of` nicht; es steht hier, weil Pull Request 348 beide zusammen hierher gibt und der Satz schon gerechnet wird.

| Programm | ergibt |
| --- | --- |
| `(points (curve [(vec2 0.0 0.0) (vec2 1.0 0.0)]))` | `[(0.0, 0.0) (1.0, 0.0)]` |
| `(length-of (curve [(vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 2.0 0.0) (vec2 3.0 0.0)]))` | 3.0 |
| `(length-of (curve [(vec2 0.0 0.0) (vec2 0.0 1.0) (vec2 1.0 1.0) (vec2 1.0 0.0)]))` | 1.9969313 |
| `(length-of (curve [(vec2 0.0 0.0) (vec2 1.0 0.0)]))`, `(length-of (curve (list Vec2)))` | 0.0: kein volles Stück ([[DRAW-11]]) |
| `(points [1 2])` | `E-TYP-09` |

**P15 `set-at` und `is-none`.** `(set-at xs i x)` gibt die Liste mit `x` am Platz `i` (N44). Gibt es den Platz nicht, bleibt die Liste, wie sie ist, und die Runtime warnt (N45): `set-at` trägt kein `!` und darf nach NE3 nicht scheitern; „festgelegtes Ergebnis, Warnung zur Laufzeit“ ist der Weg, den `ne-abschluss.md` dafür geht. `(is-none o)` ist `(is o None)` in einem Wort (N46, [[LIB-56]]); 36 Zeile 27 schreibt es. `is-some` schreibt kein Programm.

| Programm | ergibt |
| --- | --- |
| `(set-at [10 20 30] 1 5)` | `[10 5 30]` |
| `(set-at [10 20 30] 3 5)`, `(set-at [10 20 30] -1 5)` | `[10 20 30]`, mit einer Warnung |
| `(set-at [10 20 30] 1 "a")` | `E-TYP-09` |
| `(is-none (first (list Int)))`, `(is-none (first [1]))` | wahr, falsch |
| `(is-none 1)` | `E-TYP-09` |

## Folgerungen aus entschiedenem Text und den Empfehlungen

Sie brauchen keine Antwort, nur deine Bestätigung beim Merge.

- **Z1 Die Kästen geben 15 Halte in `korpus/neu/` frei**, 14 am Kasten `library` und den einen am Kasten `destructuring`, der damit wegfällt. Vom Kasten `values` in [[20-expressions]] geht der Teil über Maps weg.
- **Z2 [[IFACE-15]] und [[IFACE-16]] werden rechenbar.** `:where [(Ord t)]` und `:where [(Eq t)]` halten heute am Kasten `library` an, weil beide Interfaces der Bibliothek gehören; mit N47 kennt das Modell sie.
- **Z3 Eine Map ist ein Wert der CPU.** Sie steht in einem `prev`, an einem Port und in einem `Stored` wie eine Liste ([[STORE-07]]). In einem GPU-Körper ist sie `E-GPU-04` ([[GPU-41]]).
- **Z4 Texte und Maps bleiben stehen, solange ihre Eingänge gleich sind.** Was „einen String baut“ und was über eine Sammlung rechnet, ist nicht klein ([[INCR-07]], [[INCR-15]]): `(join zonen ", ")` läuft nur, wenn sich `zonen` ändert.
- **Z5 „Ein Typ enthält sich selbst nur in einer Liste.“** ([[TYPE-11]]) gilt weiter: Ein Record `Ort` mit einem Feld `(Map String Ort)` ist ein Fehler, mit `(Map String (List Ort))` nicht.
- **Z6 Keine neue Regel für das Filtern von Rastern.** Pull Request 337 schreibt, was `sample` an einem Raster aus Records mit `(derive Lerp T)` tut: Feld für Feld filtern. Das ist, was N54 rechnet.
- **Z7 `(derive Lerp Look)` in 08-smooth ist `E-TYP-16`.** Das Programm definiert sein eigenes `Lerp`, und das verdeckt das der Bibliothek ([[70-modules]]); für ein Interface des Programms weiß `derive` nicht, was es schreiben soll (N58). Ohne die eigene Definition gälte die Zeile: `Look` hat nur Felder aus `Float` und `Vec2`. 08 ist Archiv und bleibt, wie es ist; was der Prüfer dort meldet, steht unter `expects` ([[ADR-0037]]).
- **Z8 [[PURE-18]] zeigt `at!` mit einem Kasten.** `(defop erstes [(xs (List Int))] -> Int :pure (at! xs 0))` mit `(erstes (list 1 2))` ergibt nun 1; das Beispiel verliert `open=library`. Ebenso ändern sich die Beispiele, die heute zeigen, dass `(derive Eq Hash B)`, `(derive Lerp Look)`, `<` an Strings und `=` an Listen am Kasten anhalten ([[IFACE-07]], [[59-interfaces]], [[54-types]], [[NR-101]]); welche es sind, nennt die Entscheidung einzeln.

## Der Korpus unter den Empfehlungen

| Datei | Stelle | unter den Empfehlungen | was die Datei dann schreibt |
| --- | --- | --- | --- |
| `neu/31-daten.fuga` | Zeile 49 `(second p)` | `second` gibt es nicht; das Modell hält weiter am Kasten `library` an (Karte 1 A) | `(sort-by summen (fn [p] (- p.second)))` |
| `neu/31-daten.fuga` | Zeile 50 `(first p)` | `E-TYP-07` (Karte 1 A) | `(for-each [p (take sortiert n)] p.first)` |

Unter Karte 1 B bleibt 31, wie es ist. Unter Karte 2 B kommt `E-FORM-03` in Zeile 47 dazu. Die Karten 3 und 4 ändern keinen Text. Ich empfehle, dass der Bau die beiden Zeilen so umschreibt, wie die Antworten es sagen.

Im alten Korpus, der bleibt, wie er ist, schreibt 14-kamera `(at past 29)` ohne die `Option` zu behandeln; das ist `E-TYP-09` oder ein Halt weiter vorn, sobald das Modell bis dorthin liest (die Einträge unter `expects`, [[ADR-0037]]).

## Neue Codes

Keine. Es gelten `E-FORM-03` für eine falsche Schreibweise, `E-AUFRUF-01` für eine falsche Zahl von Argumenten ([[DEFOP-34]]), `E-TYP-01` ([[TYPE-13]]), `E-TYP-02` für einen Typ, der kein Schlüssel ist ([[EACH-22]]), `E-TYP-07` ([[COLL-61]]), `E-TYP-09`, `E-TYP-12` für ein fehlendes Interface ([[IFACE-14]]), `E-TYP-14` für eine zweite Instanz ([[IFACE-05]]), `E-TYP-16` ([[IFACE-09]]), `E-NAME-02` ([[MATCH-10]]), `E-REIN-01` ([[COLL-30]]) und `E-GPU-04`. Ein Kasten kommt dazu, `failure` (W5).

## Nicht in diesem Paket

| Was | Wohin | Grund |
| --- | --- | --- |
| was ein Scheitern tut: `at!` ohne Platz, `last!`, `raise`, `Result`, `catch`, `try` | Paket Fehler | W5 |
| `layout`, `Font`, `draw-text`, `text`, `hud` | Zeichnen von Text, Geräte und Ausgänge | „Die Grenze“; das Modul `text` ist für sie frei. |
| was ein Text von außen für eine Form hat (NFC) | Geräte und Ausgänge | P6 |
| `(Array T n)`, `array-of`, `Block` | eigenes Paket, mit [[NR-78]] | „Die Grenze“ |
| `keys`, `values`, `lower`, `is-some`, `sort`, `split`, Zahl der Stellen in `format` | wenn ein Programm sie braucht | P4, P15 |
| einen Eintrag in eine Map geben oder aus ihr nehmen, zwei Maps verbinden | wenn ein Programm es braucht | Karte 3 nennt, was es kostet. |
| ein Paar zerlegen im `let` und im `fn` | wenn ein Programm es braucht | Karte 2 C |
| eine Ordnung für Strings nach einer Sprache | wenn ein Programm sie braucht | P11 |
| `{…}` in `Presets`, `Cues` und `:capture` | Show | P8 |
| Operatoren mit Zustand, `ease` | Paket 3 „Operatoren mit Zustand“ | |
| `extend` einer Kurve | Paket „Gemälde und Animation“ oder später | [[ADR-0094]], Folgen; kein Programm in `korpus/neu/` außer 15 |
| Interfaces mit mehreren Typparametern | Paket Interfaces ([[NR-41]]) | |

## Überschneidungen mit offenen Pull Requests

- Pull Request 349 (Bibliothek Teil 2, Rechnen und Farbe) bringt keinen dieser Namen. Der Bau hier kommt nach ihm und nimmt sein Kapitel mit, wenn er `main` hereinholt; `smooth`, das `Lerp` braucht, kommt mit Paket 3.
- Pull Request 348 (Gemälde und Animation) braucht `points` für SZ-17 und baut darauf nichts, was hier anders ausgehen könnte. Seine Animationen leiten Schlüssel aus Records ab, deren Felder mischen; was ein Feld tut, das nicht mischt, sagt es selbst (dort nach [[DRAW-13]]), nicht `Lerp`.
- Pull Request 337 (Zeichnen und Raster): Z6.
- Pull Request 365 (Rechnen mit Bildern) ändert, wie das Modell Operatoren der Bibliothek über Raster typt. Hier rechnet kein Operator über Raster; der Bau nimmt die Fassung, die auf `main` ist.
- Pull Request 366 (Befunde eines Programms mit mehreren Fehlern) ändert, was der Prüfer neben einem Fehler noch meldet, nicht, welchen Fehler es gibt.

## Was der Bau rechnet

Nach den Karten bringt der eine Pull Request: die Entscheidung (vorgesehen ist ADR-0112) mit den Sätzen N1 bis N63 und jedem Punkt ohne Karte; die Kapitel `82-text` (Präfix `TEXT`) und `85-data` (Präfix `DATA`) mit den Regeln dieses Pakets; was `derive`, `Ord`, `Hash` und `Lerp` angeht, als Regeln in [[59-interfaces]]; im Modell Strings, Maps und Paare als Werte, die Signaturen im Prüfer und den Binder in [[48-for-each]]; die zwei Zeilen in 31. Eine Frage, die der Bau trifft, wird NR-120 und folgende, bis NR-129.

## Belege

- Halte je Datei: `python model/spec.py run` über jede Datei in `korpus/neu/`, an `main` 7563afa am 22.12.2026. In 31: Zeilen 40, 46, 47, 49, 52, 54, 55; in 33: zweimal 33, 38, 41; in 36: 27, zweimal 45, 46.
- Aufrufe, die hinter unbekannten Köpfen stehen, von Hand aus den Dateien; SZ-17 aus dem Zweig von Pull Request 348 bei d36a965.
- Codes, die ein Satz nicht selbst nennt, am Modell an `main` nachgeprüft, an einem Operator, den es kennt: `(first (vec2 1.0 2.0))` gibt `E-TYP-07`, `(let [p (vec2 1.0 2.0)] p.first)` `E-TYP-11`, `[true 2.0]` `E-TYP-09`, `(let [m []] 1)` `E-TYP-01`, ein zweites `(derive Eq L)` `E-TYP-14`, `(< (vec2 1.0 2.0) (vec2 1.0 2.0))` `E-TYP-09`, `(lerp true false 0.5)` `E-TYP-12`.
- Der Text einer `Float`: in Python für jede Zahl der Stellen von 1 an gerundet und zurückgelesen in binary32, bis dieselbe Zahl herauskam. Codepunkte und Großschreibung mit Python 3.13 (Unicode 15.1). Die Zahl der Graphem-Cluster in Karte 4 von Hand nach den Regeln GB9 (Erweiterungszeichen) und GB11 (Emoji mit ZWJ) des Anhangs.
- Die Längen in P14 mit `stroke_points` aus [[DRAW-60]], an `main` 7563afa.
- Das Gewicht von `smooth` in W4: 1 − e^(−(1/60)/0.2) = 0.080.

## Was danach passiert

Vor der ersten Karte hält eine frische Durchsicht jeden Punkt gegen den entschiedenen Text; was sie findet, kommt hierher, die Liste in den Pull Request. Dann warten die Karten, bis du sagst, dass du bereit bist, eine nach der anderen. Danach baut der Pull Request; er nimmt `main` einmal, bekommt eine Durchsicht und wartet auf „merge PR <n>“.

## Wortlaut der neuen Sätze

Jeder Satz ist eine Regel. Wo eine Karte ihn ändert, steht es dabei.

**Namen und Eigenschaften** (P1, W5)

- N1: Die Namen für Text und Daten, die die Bibliothek gibt, liegen in `core`.
- N2: Die Operatoren für Text und Daten sind umgebungsfrei.
- N3: Kein Operator für Text und Daten außer `at!` scheitert.
- N4: Die Operatoren für Text und Daten weisen sich als deterministisch aus.
- N5: `pair`, `is-none`, `at` und die Instanzen, die `derive` schreibt, gehen auch in einem GPU-Körper.

**Text** (P2 bis P6, Karte 4)

- N6: `(str a …)` hängt die Texte seiner Argumente, eines oder mehr, in ihrer Folge aneinander.
- N7: `(format muster a …)` ist `muster`, in dem jedes `{}` der Reihe nach durch den Text des nächsten Arguments ersetzt ist.
- N8: `muster` ist ein String im Text des Aufrufs; ein anderer Ausdruck dort ist `E-FORM-03`.
- N9: In `muster` stehen `{{` und `}}` für `{` und `}`, und jede andere geschweifte Klammer, die nicht zu einem `{}` gehört, ist `E-FORM-03`.
- N10: Nimmt ein `format` nach `muster` nicht so viele Argumente, wie `muster` `{}` hat, ist es `E-AUFRUF-01`.
- N11: Einen Text haben `String`, `Int`, `Float`, `Bool`, `Keyword` und Enums, deren Fälle keinen Payload tragen; ein anderes Argument von `str` und `format` ist `E-TYP-09`.
- N12: Der Text eines `String` ist er selbst, der eines `Int` seine Ziffern, mit einem Minus davor unter null, der eines `Bool` `true` oder `false`, der eines `Keyword` das Keyword mit seinem Doppelpunkt und der eines Falls sein Name.
- N13: Der Text einer `Float` ist die Zahl mit den wenigsten Ziffern, die als `Float` gelesen sie ergibt, und unter diesen die nächste, ohne Exponent und mit mindestens einer Ziffer vor und nach dem Punkt.
- N14: Der Text von NaN ist `NaN`, der von Unendlich `inf` und der von minus Unendlich `-inf`.
- N15: `(upper s)` ersetzt jedes Zeichen von `s` durch seine volle Großschreibung nach Unicode, ohne Rücksicht auf eine Sprache.
- N16: `(trim s)` ist `s` ohne die Zeichen an Anfang und Ende, die nach Unicode Leerraum sind (White_Space).
- N17: `(join xs s)` hängt die Strings der Liste `xs` in ihrer Folge aneinander, mit `s` zwischen je zweien.
- N18 (Karte 4 A): `(graphemes s)` ist die Zahl der erweiterten Graphem-Cluster von `s` nach Unicode Standard Annex 29. Unter B „die Zahl der Codepunkte von `s`“.
- N19 (Karte 4 A): `(drop-last-grapheme s)` ist `s` ohne sein letztes erweitertes Graphem-Cluster und an einem leeren String der leere String. Unter B „ohne seinen letzten Codepunkt“.
- N20: Was N15, N16 und N18 von Unicode nehmen, sagt seine neueste Fassung.
- N21: Zwei Strings sind gleich, wenn sie dieselben Codepunkte in derselben Folge haben.

**Paare** (Karte 1, Karte 2, P7)

- N22: `(Pair A B)` ist der Typ eines Paars aus einem Wert vom Typ `A` und einem vom Typ `B`.
- N23: `(pair a b)` ist das Paar aus `a` und `b`.
- N24 (Karte 1 A): Die Teile eines Paars sind seine Felder `first` und `second`. Unter B „`(first p)` und `(second p)` geben den ersten und den zweiten Teil des Paars `p`.“
- N25 (Karte 2 A): Steht im Binder eines `for-each` statt eines Namens ein Vektor aus zwei Namen, sind die Elemente Paare, und die Namen sind ihr erster und ihr zweiter Teil. Unter B fällt der Satz weg; unter C gilt er auch im `let` und an den Parametern eines `fn`.
- N26 (Karte 2 A): Ein anderer Vektor an dieser Stelle ist `E-FORM-03`. Unter B „ein Vektor“.
- N27 (Karte 2 A): Derselbe Name zweimal in einem solchen Vektor ist `E-NAME-02`. Unter B fällt der Satz weg.

**Maps** (Karte 3, W1, P8, P9)

- N28: `(Map K V)` ist der Typ einer Map von Schlüsseln aus `K` zu Werten aus `V`; ist `K` nach [[EACH-21]] und [[EACH-24]] kein Schlüssel, ist es `E-TYP-02`.
- N29: In einem Ausdruck ist `{k v …}` die Map, die zu jedem Schlüssel `k` den Wert `v` dahinter hält.
- N30: Eine ungerade Zahl von Ausdrücken in `{…}` ist `E-FORM-03`.
- N31: Kommt in `{…}` ein Schlüssel mehrmals vor, gilt der letzte Wert am Platz des ersten, und die Runtime warnt.
- N32: `(get m k)` ist `(Some v)` mit dem Wert `v`, den die Map `m` zu `k` hält, und `(None)`, wenn sie keinen hält.
- N33: `(entries m)` ist die Liste der Einträge der Map `m`, jeder ein Paar aus Schlüssel und Wert.
- N34 (Karte 3 A): Die Einträge einer Map stehen in der Folge, in der ihre Schlüssel zuerst vorkamen. Unter B „aufsteigend nach ihrem Schlüssel: `Int` und `String` nach `<`, Enums nach N52“, und für `Id` ein weiterer Satz.
- N35: `(group-by xs f)` ist die Map, die zu jedem Schlüssel `(f x)` die Liste der Elemente `x` von `xs` mit diesem Schlüssel hält, in der Folge von `xs`.
- N36: Eine Map, wo eine Sammlung erwartet wird, ist `E-TYP-07`, mit dem Vorschlag `(entries m)`.

**Listen** (W2, W5, P10, P15)

- N37: `(sort-by xs f)` ist die Liste `xs`, aufsteigend nach `(f x)` geordnet; Elemente, von denen keines vor dem anderen steht, behalten ihre Folge.
- N38: Hat der Typ von `(f x)` kein `Ord`, ist `sort-by` `E-TYP-12`.
- N39: Für `sort-by` steht NaN hinter jeder anderen `Float`, auch in einem Teil des Schlüssels.
- N40: `(at xs i)` ist `(Some x)` mit dem Element `x` am Platz `i` der Liste `xs`, von 0 an gezählt, und `(None)`, wenn es den Platz nicht gibt.
- N41: Mit `:edge :clamp` nimmt `at` für einen Platz, den es nicht gibt, den nächsten, den es gibt, und mit `:edge :wrap` zählt es im Kreis.
- N42: Eine andere Randregel an `at` als `:clamp` und `:wrap` ist `E-TYP-09`.
- N43: `(at! xs i)` ist das Element am Platz `i` der Liste `xs`, von 0 an gezählt, und scheitert, wenn es den Platz nicht gibt.
- N44: `(set-at xs i x)` ist die Liste `xs` mit `x` am Platz `i`.
- N45: Gibt es den Platz `i` nicht, ist `(set-at xs i x)` gleich `xs`, und die Runtime warnt.
- N46: `(is-none o)` ist `(is o None)`.

**Vergleichen und Ableiten** (W3, W4, P11 bis P13)

- N47: Die Interfaces, für die `derive` eine Instanz schreibt, sind `Eq`, `Ord`, `Hash` und `Lerp`.
- N48: `(derive A B … T)` steht für `(derive A T)`, `(derive B T)` und so fort.
- N49: `Int`, `Float`, `String`, `ShowTime` und `Duration` haben `Ord` von selbst.
- N50: `<` ordnet zwei Strings nach dem ersten Codepunkt, in dem sie sich unterscheiden, und stellt einen String vor jeden längeren, der mit ihm beginnt.
- N51: `(derive Ord T)` ordnet zwei Records nach dem ersten Feld, in dem einer vor dem anderen steht.
- N52: `(derive Ord E)` ordnet zwei Werte eines Enums nach der Folge ihrer Fälle in `defenum` und bei gleichem Fall nach dem Payload wie die Felder eines Records.
- N53: Nach `(derive Hash T)` nehmen `hash`, `hash-float` und `id-of` einen Wert von `T` wie die Werte seiner Felder in ihrer Folge, bei einem Enum die Nummer seines Falls ab 0 und dahinter die Werte seines Payloads.
- N54: `(derive Lerp T)` mischt zwei Records Feld für Feld, jedes Feld mit dem `Lerp` seines Typs.
- N55: `<` an einem Record oder Enum ohne `Ord` und an `Bool`, `Keyword`, `Id`, Listen und Maps ist `E-TYP-12`.
- N56: Hat ein Feld oder ein Payload das Interface nicht, ist das `derive` `E-TYP-12`.
- N57: `(derive Lerp E)` für ein Enum `E` ist `E-TYP-12`.
- N58: Eine `instance` von `Eq`, `Ord` oder `Hash` und ein `derive` mit einem Interface des Programms sind `E-TYP-16`.
- N59: Zwei Listen sind gleich, wenn sie gleich viele Elemente haben und jedes gleich dem am selben Platz ist.
- N60 (Karte 3 A): Zwei Maps sind gleich, wenn ihre `entries` gleich sind. Unter B ebenso.
- N61: Ein Paar hat `Eq`, `Ord` und `Hash`, wenn beide Teile es haben, und rechnet damit wie ein Record mit den Feldern `first` und `second`.

**Kurven** (P14)

- N62: `(points c)` ist die Liste der Eckpunkte der Kurve `c` in ihrer Reihenfolge.
- N63: `(length-of c)` ist die Summe der Längen der geraden Stücke der Kurve `c` nach [[DRAW-15]], vom Anfang an addiert, als `Float`.
