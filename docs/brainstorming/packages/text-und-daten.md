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

**So liest du es.** Sechs Punkte bekommen eine Karte, weil ein Programm aus `korpus/neu/` unter der einen Antwort einen Fehler bekommt und unter der anderen nicht, oder auf der Bühne etwas anderes zeigt (ADR-0079 Satz 1): wie man die Teile eines Paars liest (Karte 1), ob ein `for-each` ein Paar gleich in zwei Namen zerlegt (Karte 2), in welcher Reihenfolge die Einträge einer Map stehen (Karte 3), was als ein Zeichen zählt (Karte 4), wann zwei Texte gleich sind (Karte 5) und ob eine Funktion auf der CPU eine Kurve lesen darf (Karte 6). Die Wurzeln und Konflikte W1 bis W6 haben keine Karte; sie stehen mit Empfehlung und Grund in einem eigenen Abschnitt (ADR-0079 Satz 4). Die kleinen Fragen P1 bis P15 und die Folgerungen Z1 bis Z8 beantwortet der Merge des Pull Requests dieses Pakets; die Entscheidung nennt jede einzeln (ADR-0047 Satz 4). An drei Punkten zweifle ich, ob man ihre Antwort spürt (W4, P4, P5); sie sagen es, und du kannst für sie eine Karte verlangen (ADR-0079 Satz 5). Jeder Satz, den das Paket vorschlägt, steht am Ende unter „Wortlaut der neuen Sätze“ mit seiner Nummer N1 bis N70. Die Ergebnisse in den Tabellen habe ich von Hand aus den Sätzen berechnet; kein Modell rechnet sie heute.

**Zusagen.** [[ZS-10]] (Noch einmal gleich) verlangt „auf der CPU auf das Bit“. Berühren kann das Paket sie an vier Stellen, und jede hat deshalb einen Satz: die Reihenfolge der Einträge einer Map (Karte 3), die Ordnung beim Sortieren mit gleichen Schlüsseln und mit NaN (N38, N40), der Text einer `Float` (N13, N14) und die Fassung von Unicode, aus der `graphemes`, `drop-last-grapheme`, `upper` und `trim` ihre Tabellen nehmen (N21). Die letzte hält, weil eine gebaute Engine genau eine Fassung in sich trägt: Zwei Rechner mit derselben Engine rechnen auf das Bit dasselbe, wie [[AN-02]] es verlangt. Nach einem Update der Engine kann derselbe Text eine andere Zahl von Zeichen haben, wie [[READ-15]] es für die Ziffern schon hinnimmt. Kein Operator hat Zustand oder eine Wirkung; N2 macht sie umgebungsfrei, N4 lässt sie sich als deterministisch ausweisen, und damit fallen sie unter [[ZS-30]] (Gehalten gleich); [[AN-01]] verlangt, dass sie es halten. Die Gesetze [[ZS-20]] bis [[ZS-24]] gelten für sie wie für `+` und `take`. [[ZS-19]] berührt das Paket nicht. Zwei Empfehlungen ändern den Wortlaut entschiedener Regeln: Karte 6 A verengt [[GPU-39]], und W3 ergänzt die Aufzählung in [[RAND-05]]. Heute ist der Pull Request Klasse A, weil er nur dieses Dokument bringt; mit dem Bau wird er Klasse C.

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
| 2 | Zerlegt ein `for-each` ein Paar gleich in zwei Namen? | 31 Zeile 47 `(for-each [[zone liste] (entries gruppen)] …)` | A (ja, im `for-each`): 31 wie geschrieben. B (nein): `E-FORM-03` in Zeile 47. C (überall, wo ein Name gebunden wird): 31 wie geschrieben | [[READ-08]], [[LET-15]] und [[EACH-40]], die sagen, was ein Name im Binder ist; bei C [[LET-01]] und `kern.md` K1 Regel 7 |
| 3 | In welcher Reihenfolge stehen die Einträge einer Map? | 31 Zeile 46 bis 50 und 68: die drei stärksten Zonen an der Wand, zwei davon mit gleicher Dauer | A (wie zuerst vorgekommen): „foyer, bar, hof“. B (nach Schlüssel): „bar, foyer, hof“ | [[EFFECT-16]], das die Reihenfolge der Bibliothek überlässt |
| 4 | Was zählt als ein Zeichen? | 36 Zeile 45 und 46: ein Name bis 24 Zeichen, die Löschtaste nimmt das letzte | A (was man als ein Zeichen sieht): „👩🏽“ zählt 1, und die Löschtaste nimmt es ganz. B (Codepunkt): Es zählt 2, und die Löschtaste lässt „👩“ stehen | keiner; der Befund N36.4 |
| 5 | Wann sind zwei Texte gleich? | 31 Zeile 46 und 68: zwei Besuche in „Süd“, einmal mit einem ü aus einem Codepunkt, einmal aus zweien | A (dieselben Codepunkte): An der Wand steht „Süd“ zweimal, jedes mit einem Teil der Zeit. B (was gleich aussieht): Es steht einmal da | [[IFACE-01]] sagt, dass Strings vergleichen, nicht wie; bei B [[RAND-06]] |
| 6 | Darf eine Funktion auf der CPU eine Kurve lesen? | SZ-17 Zeile 197: `(fold … pen (fn [sz e] … (male …)))`, und `male` liest `(points s.curve)` | A (ja): SZ-17 läuft wie geschrieben. B (nein, wie heute entschieden): `E-GPU-03` | [[GPU-39]]; [[ADR-0092]], Karte K6; [[ADR-0094]], F6 und Z2 |

Ohne Karte bleiben die Wurzeln und Konflikte, die kleinen Fragen und die Folgerungen: Kein Programm aus `korpus/neu/` oder eines Szenarios bekommt unter einer anderen Antwort, die entschiedener Text zulässt, einen anderen Fehler. Eines könnte unter einer anderen Antwort etwas anderes zeigen, `(upper (trim n))` in 31 an einem Namen mit ß; warum ich dafür keine Karte vorschlage, steht bei P5.

## Was schon gilt

- **Lesen.** „Ein Aufruf steht in `( … )`, ein Vektor in `[ … ]`, eine Map in `{ … }`.“ ([[READ-01]]). „Ein Blatt in Anführungszeichen ist ein String.“ ([[READ-05]]); die Folgen nach einem Backslash nennt [[READ-10]]. Was eine Zahl ist, sagt [[READ-06]]: „Ein Blatt aus Ziffern, mit höchstens einem Punkt dazwischen und höchstens einem Minus davor“; einen Exponenten gibt es nicht. „Welche Zeichen Unicode als Ziffer führt, sagt seine neueste Fassung.“ ([[READ-15]]).
- **Zugriff.** `ne-abschluss.md` 6.2, Teil A: „Zugriff in eine Liste, Suche, `get` | nein: `Option`, der Compiler verlangt die Behandlung | entschieden (NE1 Punkt 1, N19.6, N31.8)“; „Zugriff mit Randregel `(at xs i :edge :wrap)`, `:clamp` | nein; dieselben Wörter wie bei Rastern (E9 Regel 3) | neu; … an NM“; „`at!`, `last!` und andere Formen mit `!`; `raise` | ja: Der Autor verlangt es | entschieden (NE3)“. „Nein“ heißt dort: Es scheitert nicht.
- **`Option` und Listen.** [[LIB-44]] bis [[LIB-57]]. „`first` und `last` geben das erste und das letzte Element einer Liste als `(Some x)` und `(None)`, wenn sie leer ist.“ ([[LIB-46]]).
- **Maps.** `kern.md` 5.1: „Liste, Map | persistente Strukturen auf der CPU; kein Operator kopiert eine ganze Liste | E8“. [[EFFECT-16]] zitiert N12: „bei Maps in der Reihenfolge, die NM festlegt“. `nf-abschluss.md` 6, vorgelegt und nicht entschieden, verlangt „eine festgelegte Reihenfolge der Einträge einer Map (N31.5; v0.2 für `:exact`). Welche, entscheidet NM: Schlüsselordnung gibt es in beiden Bibliotheken fertig, Einfügeordnung müsste gebaut werden“; für eine exakte Island folgt dasselbe aus [[ZS-10]]. „Strings, Maps und Listen wechselnder Länge im GPU-Körper sind ein Fehler.“ ([[GPU-41]]).
- **Schlüssel.** „Schlüssel sind `Int`, `String`, `Id` und Enums (P5).“ ([[EACH-21]]); ein Enum, „wenn jeder Payload jedes seiner Fälle ein Schlüssel ist“ ([[EACH-24]]); jeder andere Typ hinter `:key` ist `E-TYP-02` ([[EACH-22]]). „`StrokeId` ist ein Typ der Bibliothek mit `=`, ohne Literal, als Schlüssel brauchbar wie `Id`.“ ([[LIB-58]]).
- **`derive`.** „`derive` ist eine Umschreibung auf `instance`, feldweise, für eine feste Menge von Interfaces der Bibliothek (`Lerp`, `Eq`, `Hash`, `Ord`, …).“ ([[IFACE-07]]); `kern.md` K5 dazu: „Die Menge und die Regel für diskrete Felder gehören zu NM.“ „`(derive Eq T)` gibt `T` ein `=`, das Feld für Feld vergleicht; hat ein Feld kein `=`, ist das `derive` `E-TYP-12`.“ ([[IFACE-14]]). An Werten einer Typvariable braucht `=` das Interface `Eq` und `<` das Interface `Ord` ([[IFACE-15]], [[IFACE-16]]).
- **`hash`.** Die Argumente zählt [[RAND-05]] auf; wie sie gemischt werden, sagt [[RAND-06]].
- **Namen in Bindern.** „`_` ist kein Name“ ([[READ-08]]), es darf im Binder eines `for-each` stehen und bindet nichts ([[LET-15]]), auch zweimal. „Tragen zwei Binder eines `for-each` denselben Namen, meldet der Prüfer `E-NAME-02` am zweiten.“ ([[EACH-40]]).
- **Kurven.** „`(curve xs)` ist die Kurve aus den Eckpunkten der Liste `xs` in ihrer Reihenfolge.“ ([[DRAW-03]]); „Für Deckung, Länge, `:grow`, `:offset` und `.u` ist ein Bezier-Stück die Folge der 16 geraden Stücke zwischen seinen Punkten bei t = 0, 1/16, 2/16, …, 1.“ ([[DRAW-15]]). „Geometrie im Delegate zu lesen ist ein Fehler.“ ([[GPU-39]]); „Eine Geometrie weiterzugeben, in eine Bindung, ein Feld, eine Sammlung oder als Ergebnis, ist kein Lesen; lesen heißt, aus ihr etwas zu rechnen.“ ([[DRAW-04]]).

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

**Warum A.** Unter B sagt erst der Typ des Arguments, ob `(first x)` eine `Option` ist: Wer eine Zeile liest, sieht nicht, ob noch ein `or-else` fehlt. „Ein Name hat eine Signatur“ (`kern.md` K1 Regel 4); Rechenzeichen und `length` über Vektoren sind schon eine Ausnahme ([[ADR-0088]] W2), aber dort bleibt die Bedeutung gleich, hier nicht. **Gegenposition.** 31 ist so geschrieben, wie man es in Clojure oder Haskell gewohnt ist, und `(first p)` steht in einer Kette mit `|>` besser als ein Feldpfad.

**Sätze:** N25.

### Karte 2: Zerlegt ein `for-each` ein Paar gleich in zwei Namen?

**Worum es geht.** `31-daten` geht über die Einträge einer Map und gibt Schlüssel und Wert sofort Namen (Befund N31.7):

```fuga
summen (for-each [[zone liste] (entries gruppen)]
         (pair zone (sum (for-each [b liste] b.dauer))))
```

Heute hält das Modell dort am Kasten `destructuring` in [[48-for-each]] an.

**A (Empfehlung): ja, im Binder eines `for-each`.** Dort darf statt eines Namens ein Vektor aus zwei Namen stehen; das Element ist dann ein Paar, und die Namen sind seine Teile. Statt eines Namens geht `_`, wie überall in einem Binder. Sonst nirgends.

**B: nein.** Man bindet das Paar und liest seine Teile.

**C: überall, wo ein Name gebunden wird:** im `for-each`, im `let` und an den Parametern eines `fn`.

| Programm | A | B | C |
| --- | --- | --- | --- |
| 31 Zeile 47 | wie geschrieben | `E-FORM-03`; `(for-each [e (entries gruppen)] (pair e.first (sum (for-each [b e.second] b.dauer))))` | wie geschrieben |
| `(for-each [[k v] (entries {"a" 1 "b" 2})] (+ v 1))` | `[2 3]` | `E-FORM-03` | `[2 3]` |
| `(for-each [[k _] (entries {"a" 1 "b" 2})] k)` | `["a" "b"]` | `E-FORM-03` | `["a" "b"]` |
| `(for-each [[_ _] (entries {"a" 1 "b" 2})] 0)` | `[0 0]` | `E-FORM-03` | `[0 0]` |
| `(for-each [[k k] (entries {"a" 1})] k)`, `(for-each [[k v] (entries {"a" 1}) :index k] v)` | `E-NAME-02` am zweiten `k` | `E-FORM-03` | `E-NAME-02` |
| `(for-each [[k v] [1 2]] v)` | `E-TYP-09`: ein `Int` ist kein Paar | `E-FORM-03` | `E-TYP-09` |
| `(let [[k v] (pair "a" 1)] v)` | `E-FORM-03` | `E-FORM-03` | 1 |
| `(sort-by summen (fn [[z s]] (- s)))` | `E-FORM-03` | `E-FORM-03` | sortiert |

**Warum A.** Über die Einträge einer Map zu gehen ist der Fall, für den es Paare überhaupt gibt, und die Namen sagen, was in ihnen steckt. Es ist eine Schreibweise, keine neue Bedeutung: `(prev zone …)` im Körper gehört zum Element wie bei jedem Binder ([[EACH-13]]), und `:key zone` geht. **Warum nicht C.** [[LET-01]] sagt „einen Vektor aus Paaren von Name und Ausdruck“, und `kern.md` K1 Regel 7 „`fn` hat nur positionelle Parameter, ohne Typ“; beides müsste sich ändern, ohne dass ein Programm es braucht. Später geht es noch, ohne etwas zu brechen. **Gegenposition.** Unter A lernt man eine Schreibweise, die eine Zeile weiter im `let` nicht geht; B hat keine Ausnahme und kostet in 31 zwei Wörter mehr.

**Sätze:** N26, N27, N28.

### Karte 3: In welcher Reihenfolge stehen die Einträge einer Map?

**Worum es geht.** `group-by` macht aus den Besuchen eine Map von Zone zu Liste, und `entries` gibt sie als Liste von Paaren. Welche Zone zuerst kommt, muss feststehen, sonst zeigt dieselbe Show zweimal etwas Verschiedenes (Befund N31.5). `31-daten` sortiert danach nach der Dauer; `sort-by` lässt Zonen mit gleicher Dauer in der Reihenfolge, in der sie kamen.

Drei Besuche, in dieser Folge: Anna 12 Minuten im foyer, Ben 12 in der bar, Cem 5 im hof.

**A (Empfehlung): wie die Schlüssel zuerst vorkamen.** Bei `group-by` in der Folge der Liste, in `{…}` wie geschrieben.

**B: nach dem Schlüssel geordnet.** `Int` nach der Größe, `String` nach Codepunkten, Enums nach der Folge ihrer Fälle, und für `Id` und `StrokeId` braucht es eine Ordnung, die es heute nicht gibt.

| Programm | A | B |
| --- | --- | --- |
| 31, die drei Besuche | an der Wand „foyer, bar, hof“ | „bar, foyer, hof“ |
| 31, später: Anna kommt wieder, ihr erster Besuch ist aus der Liste gefallen (Ben, Cem, Anna) | „bar, foyer, hof“: foyer und bar tauschen den Platz | „bar, foyer, hof“, wie vorher |
| `(for-each [[k v] (entries {"rot" 1 "blau" 2})] k)` | `["rot" "blau"]` | `["blau" "rot"]` |
| `(for-each [[k v] (entries (group-by [3 1 2 5] (fn [n] (mod n 2))))] v)` | `[[3 1 5] [2]]` | `[[2] [3 1 5]]` |
| `(= {"a" 1 "b" 2} {"b" 2 "a" 1})` | falsch (P13) | wahr |

**Warum A.** Eine Regel gilt für jeden Schlüssel, auch für `Id` und `StrokeId`: Ids haben `=`, „und sonst gibt es mit ihm nichts zu rechnen“ ([[ID-01]]); B müsste für beide eine Ordnung erfinden. Wer eine Map hinschreibt, bekommt sie in seiner Reihenfolge zurück. Und aus A kommt man mit `sort-by` nach B, aus B nicht zurück. **Gegenposition.** Unter B hängt eine Map nur von ihrem Inhalt ab, nicht davon, wie sie entstand; in 31 springt bei gleicher Dauer nichts, wenn alte Besuche herausfallen. `nf-abschluss.md` nennt auch die Kosten: Eine Schlüsselordnung gibt es in den Bibliotheken für Rust fertig, die Reihenfolge des ersten Vorkommens muss die Engine bauen. Weil dieses Paket nur ganze Maps macht (`{…}` und `group-by`), ist das heute eine Liste mit einem Index daneben; teurer wird es, wenn später ein Operator einen Eintrag dazugibt oder wegnimmt.

**Sätze:** N35, N65.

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
| `"Müller"`, ü als U+00FC | 6 | 6 | `"Mülle"` | `"Mülle"` |
| `"Müller"`, ü als u und U+0308 | 6 | 7 | `"Mülle"` | `"Mülle"` |
| `"Zoë"`, ë als e und U+0308 | 3 | 4 | `"Zo"` | `"Zoe"` |
| `"👩🏽"` | 1 | 2 | `""` | `"👩"` |
| `"👨‍👩‍👧"` | 1 | 5 | `""` | Vater und Mutter, das Kind fehlt |
| `""` | 0 | 0 | `""` | `""` |

**Warum A.** Die Operatoren heißen so, und auf der Bühne ist B zu sehen: Die Löschtaste nimmt einem Emoji erst die Hautfarbe und dann das Gesicht. **Was es kostet.** Die Engine braucht die Tabelle von Unicode, als erzeugten Code im Repository oder aus einem Crate; für ein Crate braucht es eine Entscheidung von dir (AGENTS.md Regel 27). Mit einer neuen Fassung von Unicode kann ein neues Emoji 1 statt 2 zählen, wie [[READ-15]] es bei den Ziffern hinnimmt. Das Modell darf die Tabellen von Python nicht laden (`docs/conventions.md` nennt die sechs Module, die es darf). Es erkennt ein Zeichen, das sich an das vorige hängt, daran, dass es einen Namen fortsetzen, aber nicht beginnen kann, und zählt die Hautfarben, die Bereiche der Emoji, die Buchstaben der Flaggen und das Bindezeichen U+200D selbst auf. Damit rechnet es jede Zeile der Tabelle. An koreanischen Teilsilben, indischen Schriften und allem anderen, was es so nicht entscheiden kann, hält es am Kasten `unicode` an, wie [[READ-13]].

**Sätze:** N19, N20, N21.

### Karte 5: Wann sind zwei Texte gleich?

**Worum es geht.** [[IFACE-01]] sagt, dass Strings „von selbst“ vergleichen, aber nicht wie. Dasselbe „ü“ kommt in zwei Formen vor: als ein Codepunkt (U+00FC) oder als u mit angehängten Punkten (u, U+0308). Welche ein Gerät schickt, hängt an Tastatur und Betriebssystem; man sieht keinen Unterschied. `31-daten` gruppiert die Besuche nach dem Namen der Zone (Zeile 46) und zeigt die drei stärksten (Zeile 68).

Drei Besuche: Anna 12 Minuten im „Süd“ mit U+00FC, Ben 6 im „Süd“ mit U+0308, Cem 5 im hof.

**A (Empfehlung): dieselben Codepunkte in derselben Folge.** Die zwei „Süd“ sind verschieden.

**B: was gleich aussieht.** Verglichen wird in einer gemeinsamen Form, der Normalform NFC von Unicode.

| Programm | A | B |
| --- | --- | --- |
| 31, die drei Besuche | an der Wand „Süd, Süd, hof“ (12, 6 und 5 Minuten) | „Süd, hof“ (18 und 5) |
| `(= a b)` mit den beiden „Süd“ | falsch | wahr |
| `(= (hash a) (hash b))` | falsch, wie [[RAND-06]] es sagt | muss wahr sein; RAND-06 rechnet aus den Bytes und ändert sich |
| `(= "bar" "bar")`, `(= "bar" "Bar")` | wahr, falsch | wahr, falsch |

**Warum A.** Es ist ein Satz ohne Tabelle, und `=`, `<`, Schlüssel, `hash` und `id-of` reden vom selben Text; B ändert die entschiedene [[RAND-06]] und lässt zwei gleiche Strings verschieden lang sein, wenn man ihre Bytes an ein Gerät schickt. Der Ort, an dem der Unterschied entsteht, ist der Eingang: Dort kann das Paket „Geräte und Ausgänge“ jeden Text, der ankommt, einmal in NFC bringen, und dann steht auch unter A „Süd“ nur einmal an der Wand. **Gegenposition.** Bis jenes Paket das sagt, zeigt 31 unter A zwei gleiche Namen, und niemand im Raum versteht, warum; ein `match` auf `"Süd"` verfehlt sein Ziel. Die Tabellen von Unicode trägt die Engine unter Karte 4 A ohnehin, und Swift vergleicht wie B. Willst du dich nicht auf ein späteres Paket verlassen, ist B richtig.

**Sätze:** N22, N52, unter B auch ein neuer Wortlaut für [[RAND-06]].

### Karte 6: Darf eine Funktion auf der CPU eine Kurve lesen?

**Worum es geht.** Dieses Paket bringt die ersten zwei Operatoren, die aus einer Kurve etwas rechnen, `points` und `length-of`. „Geometrie im Delegate zu lesen ist ein Fehler.“ ([[GPU-39]]), und Delegate ist jeder `fn`, auch der von `fold`. Auch die Antwort, die du am 19.12.2026 auf Karte K6 gewählt hast, sagt: „(length-of s.curve) in einem fn bleibt ein Fehler.“ ([[ADR-0092]]). Einen solchen Operator gab es da noch nicht. SZ-17, das Szenario in Pull Request 348, holt die Stücke des Stifts mit `fold` und projiziert jeden Punkt in die Ebene des Bilds:

```fuga
szene  (fold (prev szene (stored gemalt)) pen
         (fn [sz e] (match e ((Committed s) (male sz ziel starts now s)) (_ sz))))
```

`male` liest `(points s.curve)` (Zeile 170). Es ist ein `defop`, aber der `fn` ruft es auf.

**A (Empfehlung): ja.** Der Fehler gilt im GPU-Körper. Ein `fn`, der auf der CPU rechnet, darf eine Kurve lesen.

**B: nein, wie es heute steht.** Der Fehler gilt in jedem `fn`, auch in dem, was er aufruft.

| Programm | A | B |
| --- | --- | --- |
| SZ-17 Zeile 197 | läuft | `E-GPU-03`; SZ-17 liest die Punkte vorher in einem `for-each` über `pen` (dessen Körper ist kein `fn`), legt sie in einen Record und faltet darüber |
| `(count (filter ks (fn [k] (< 1.0 (length-of k)))))` mit einer Kurve der Länge 3.0 und einer leeren | 1 | `E-GPU-03` |
| `(sort-by striche (fn [s] (- (length-of s.curve))))` | die längsten zuerst | `E-GPU-03` |
| F17 im Fehlerkorpus, `:color (fn [s] (if (> (length-of s.curve) 100.0) (rgb 1 0 0) s.color))` | rot, was lang ist; der Fehlerkorpus erwartet `E-GPU-03` | `E-GPU-03` |
| `(generate (rel 1.0) (fn [p] (length-of k)))` | `E-GPU-03` | `E-GPU-03` |

**Warum A.** Der Grund für das Verbot ist die GPU: Eine Kurve hat keine feste Größe, und ein Shader kann sie nicht lesen. Auf der CPU gibt es ihn nicht, und an die Events des Stifts kommt man vor allem mit `fold`, also mit einem `fn`. Seit [[ADR-0094]] rechnet auch `:color` je Strich auf der CPU, und F17 wäre ein sinnvolles Programm. **Gegenposition.** Du hast es dreimal anders entschieden ([[GPU-39]], K6, Z2 von ADR-0094); unter B muss niemand wissen, welche Slots von `draw-strokes` auf der CPU rechnen. **Was A kostet.** Es ändert den Wortlaut von GPU-39 und die Erläuterung von [[DRAW-04]]; F17 bleibt im Fehlerkorpus stehen, wie es ist, und bekommt einen Eintrag unter `expects` ([[ADR-0037]]).

**Sätze:** N70.

## Wurzeln und Konflikte

Diese Punkte haben keine Karte, weil kein Programm von der Bühne unter einer anderen Antwort anders läuft oder einen anderen Fehler bekommt (ADR-0079 Satz 4). Sie stehen hier, weil an ihnen viele Sätze hängen oder weil die Empfehlung entschiedenen Text auslegt oder ergänzt. Der Merge entscheidet sie.

### W1 Ist eine Map eine Sammlung? (Konflikt)

**Frage.** Darf eine Map dort stehen, wo eine Sammlung erwartet wird: im `for-each`, in `fold`, `filter`, `count`? `kern.md` 5.1 führt sie in der Tabelle der Sammlungen, und „Sammlungen werden durchlaufen“; [[EFFECT-16]] zitiert „bei Maps in der Reihenfolge, die NM festlegt“. Andererseits ist das Ergebnis eines `for-each` von der Art „seiner ersten Sammlung“ ([[EACH-03]]); über eine Map wäre es eine Map, und aus `(for-each [[zone liste] gruppen] (sum …))` wird keine, denn der Körper gibt einen Wert und keinen Schlüssel.

**Empfehlung.** Nein: Man geht über `(entries m)`, eine Liste von Paaren, wie 31 es schreibt. Eine Map an der Stelle einer Sammlung ist `E-TYP-07`, mit dem Vorschlag `(entries m)` (N37). Die Reihenfolge, die EFFECT-16 meint, ist die von `entries`. Das verengt die Tabelle in `kern.md` 5.1, auf die auch [[COLL-01]] zeigt. Wo ein einzelner Wert erwartet wird, ist eine Map `E-TYP-09` wie jeder andere falsche Typ, denn der Vorschlag `for-each` von [[COLL-02]] passt auf sie nicht.

**Warum.** Sonst müsste jede Regel über Sammlungen sagen, was sie über eine Map tut: `:key`, `:index`, Zustand je Element, `append`. **Gegenposition.** `(for-each [[k v] m] …)` wäre ein Wort kürzer.

| Programm | ergibt |
| --- | --- |
| `(for-each [[k v] (entries {"a" 1 "b" 2})] v)` | `[1 2]` |
| `(for-each [e {"a" 1}] 0)` | `E-TYP-07` |
| `(count {"a" 1 "b" 2})` | `E-TYP-07` |
| `(count (entries {"a" 1 "b" 2}))` | 2 |
| `(+ {"a" 1} 1)` | `E-TYP-09` |

**Sätze:** N34, N37.

### W2 `at` mit Randregel (Konflikt)

**Frage.** `ne-abschluss.md` 6.2 sagt von `(at xs i :edge :wrap)`: „nein“, es scheitert nicht, und vom Beispiel der Palette: „`(at palette i)` ist eine `Option`, der Compiler hat einen Ersatz verlangt; mit `:edge :wrap` bricht der Index um. Nichts scheitert.“ Das liest sich, als gäbe `at` mit `:edge` gleich den Wert. Eine leere Liste hat aber keinen, auch nicht im Kreis; und `kern.md` K1 Regel 4 will eine Signatur je Name, nicht zwei je nach Angabe.

**Empfehlung.** `at` gibt immer eine `Option` (N41). Mit `:edge :wrap` oder `:edge :clamp` ist sie nur über einer leeren Liste `(None)` (N42, N43). Eine andere Randregel ist `E-TYP-09` (N44): `:zero` hätte über einer Liste von Records keinen Wert, und `:mirror` schreibt kein Programm.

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

**Sätze:** N41, N42, N43, N44.

### W3 Was `(derive Hash T)` gibt (Konflikt)

**Frage.** 31 schreibt `(derive Eq Hash Besuch)`, und [[IFACE-07]] führt `Hash` in der Menge. [[RAND-05]] zählt die Argumente von `hash` auf: „Zahlen, `Bool`, `String`, `Keyword`, Vektoren, `Color`, Enums ohne Payload, `ShowTime` und `Duration`“; an allem anderen ist `hash` ein Fehler. Records als Schlüssel eines `for-each` schließt [[EACH-22]] aus. Wozu dann `Hash`?

**Empfehlung.** `(derive Hash T)` macht Werte von `T` zu Argumenten von `hash` und `hash-float` und zum Salz von `random`, gemischt wie die Werte ihrer Felder in ihrer Folge (N56): `(hash besuch)` ist `(hash besuch.name besuch.zone besuch.dauer)`, wie ein Vektor schon seine Komponenten gibt. `id-of` und `new-id` nehmen einen solchen Wert dagegen als einen Wert seines Typs (N57): Nach [[ID-04]] heißt gleich „vom selben Typ“, und schon heute gibt `(id-of (vec2 1.0 2.0))` ein anderes `Id` als `(id-of 1.0 2.0)`. Ohne `derive` ist ein Record an allen fünf Stellen `E-TYP-09`. Von selbst haben `Hash` genau die Typen, die RAND-05 nennt (N55); ein `Id` gehört nicht dazu, denn mit ihm gibt es „nichts zu rechnen“ ([[ID-01]]). Schlüssel bleiben, was [[EACH-21]] und [[LIB-58]] sagen, auch in einer Map (N29).

Das ergänzt die Aufzählung in RAND-05, die geschlossen ist. Ihr Ende lautet dann: „…, Enums ohne Payload, `ShowTime`, `Duration` und jeder Typ mit `(derive Hash …)`.“ [[ID-03]] und [[ID-04]] halten heute an einem Record am Kasten `library` an und lösen sich damit.

**Warum.** Es ist die einzige Stelle, an der ein Programm von `Hash` etwas hat. Ohne sie wäre `(derive Hash Besuch)` erlaubt und täte nichts.

| Programm | ergibt |
| --- | --- |
| `(defrecord B (n Int) (m Int)) (derive Hash B) (= (hash (B :n 1 :m 2)) (hash 1 2))` | wahr |
| `(defrecord B (n Int)) (hash (B :n 1))` | `E-TYP-09`, wie heute |
| `(defenum F (A) (B (n Int))) (derive Hash F) (= (hash (B 7)) (hash 1 7))` | wahr: die Nummer des Falls, dann der Payload |
| `(defrecord B (n Int)) (derive Hash B) (= (id-of (B :n 1)) (id-of 1))` | falsch: ein `B` ist kein `Int` |
| `(defrecord B (n Int)) (id-of (B :n 1))` | `E-TYP-09`; hielt bisher am Kasten `library` an |
| `(defenum M (R) (W)) (derive Hash M)` | `E-TYP-14`: Ein Enum ohne Payload hat `Hash` von selbst |
| `(defrecord B (i Id)) (derive Hash B)` | `E-TYP-12` |
| `(defrecord B (xs (List Int))) (derive Hash B)` | `E-TYP-12`: eine Liste hat kein `Hash` |
| `(defrecord B (n Int)) (derive Hash B) (for-each [b [(B :n 1)] :key b] 0)` | `E-TYP-02`, wie heute ([[EACH-22]]) |

**Sätze:** N49, N55, N56, N57, N60.

### W4 `derive Lerp` an einem Feld, das nicht mischt (Wurzel)

**Frage.** `kern.md` K5 gibt der Bibliothek „die Regel für diskrete Felder“: Was tut `lerp` mit einem Feld aus `Int`, `Bool`, `String` oder einem Enum?

**Empfehlung.** Nichts von selbst: Hat ein Feld kein `Lerp`, ist `(derive Lerp T)` `E-TYP-12`, wie bei `Eq`, `Ord` und `Hash` (N60). Wer einen solchen Record mischen will, schreibt die Instanz und sagt darin, wann das Feld springt:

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
| `(defenum F (A) (B)) (derive Lerp F)` | `E-TYP-12` (N61) |

**Sätze:** N58, N60, N61.

### W5 `at!`: der Wert hier, das Scheitern im Paket Fehler

**Frage.** `33-schritte` liest in der innersten Schleife mit `(at! xs i)`. Dass `at!` scheitert, wenn es den Platz nicht gibt, ist entschieden (NE3); was Scheitern im Modell tut, sagt erst das Paket Fehler, und Teil 1 hat `at!` deshalb dorthin gegeben.

**Empfehlung.** Dieses Paket bringt den Satz (N45) und den Wert an einem Platz, den es gibt. Gibt es ihn nicht, hält das Modell an einem neuen Kasten `failure` an, bis das Paket Fehler kommt; einen Fehler erfinden muss es dafür nicht.

**Warum.** In 33 gibt es jeden Platz, und mit `at!` und `set-at` ist die Schleife bestimmt. `last!` bringt es nicht: Kein Programm in `korpus/neu/` schreibt es.

| Programm | ergibt |
| --- | --- |
| `(at! [10 20 30] 1)` | 20 |
| `(at! [10 20 30] 3)` | scheitert; das Modell hält am Kasten `failure` an |
| `(+ 1 (at! [1 2] 0))` | 2 |
| `at!` in einem GPU-Körper | der Fehler, den [[GPU-19]] für jedes `!` nennt |

**Sätze:** N3, N45.

### W6 Wer eine Instanz von `Eq`, `Ord` oder `Hash` schreibt (Konflikt)

**Frage.** `kern.md` 3 Nr. 3 spricht von Methoden, die „auch die Bibliothek“ aufruft, „`Eq`, `Hash`, `Ord` an Schlüsseln“, und [[IFACE-07]] nennt `derive` „eine Umschreibung auf `instance`“. Das liest sich, als dürfte ein Programm auch `(instance Eq Dot …)` selbst schreiben. [[IFACE-01]] sagt dagegen: „ein Record erst nach `(derive Eq …)`“.

**Empfehlung.** Nur `derive` schreibt sie; eine `instance` von `Eq`, `Ord` oder `Hash` ist `E-TYP-16` (N63). Eine eigene Instanz schreibt ein Programm für `Lerp` und für seine eigenen Interfaces. Umgekehrt ist auch ein `derive` mit einem Interface des Programms `E-TYP-16`: `derive` weiß nicht, was es dafür schreiben soll. Die Erläuterung von [[MOD-30]] sagt, ein `derive` mit einem eigenen `Eq` „schreibt … eine Instanz des eigenen, und was das gibt, weiß nur die Bibliothek“; mit N63 gibt es dort den Fehler.

**Warum.** Die Bibliothek verlässt sich beim Gruppieren, Sortieren und an Schlüsseln darauf, dass aus a = b auch b = a folgt und dass `<` nicht im Kreis geht. An einer Instanz von Hand kann das kein Prüfer sehen. **Was es kostet.** Zwei Records, die nur in einem Feld verglichen werden sollen, vergleicht man über dieses Feld, `(= a.id b.id)`, und nach einer eigenen Ordnung sortiert man mit `sort-by`. Kein Programm in `korpus/neu/` schreibt eine solche `instance`.

| Programm | ergibt |
| --- | --- |
| `(defrecord L (x Float)) (instance Eq L (= [a b] true))` | `E-TYP-16` |
| `(definterface Mischen [t] (mischen [(a t) (b t)] -> t)) (defrecord L (x Float)) (derive Mischen L)` | `E-TYP-16` |
| `(definterface Mischen [t] (mischen [(a t) (b t)] -> t)) (instance Mischen Float (mischen [a b] a)) (mischen 1.0 2.0)` | 1.0, wie heute |

**Sätze:** N63.

## Kleine Fragen

Bei jeder sagt entschiedener Text die Richtung, oder die Empfehlung ergänzt ihn, wo er schweigt. Der Merge entscheidet sie einzeln (ADR-0047 Satz 4).

**P1 Modul, Reinheit, GPU.** Alle Namen dieses Pakets liegen in `core` (N1): 31 schreibt nur `(use core)` und ruft `format`, `upper`, `trim` und `join`. Das Modul `text` aus [[LIB-01]] bleibt dem Satz (`layout`, `Font`). Die Operatoren sind umgebungsfrei (N2) und deterministisch (N4), und außer `at!` scheitert keiner an seinen Argumenten (N3). Für jeden Wert gilt außerdem, was `kern.md` 3 Nr. 6 sagt: „Über der Größengrenze entsteht er nicht.“ Ein String, der sich in jedem Tick verdoppelt, kommt dort an, und der Ausdruck scheitert; das ist entschieden und steht deshalb in keinem Satz hier. In einem GPU-Körper sind Strings, Maps und Listen wechselnder Länge schon `E-GPU-04` ([[GPU-41]]), ebenso alles, was dort etwas anlegt ([[GPU-29]]); das trifft jeden Operator dieses Pakets, der einen String, eine Map oder eine Liste gibt. `points` und `length-of` lesen eine Kurve und sind dort `E-GPU-03` ([[GPU-39]], [[GPU-24]]), und `at!` ist dort ein Fehler wie jedes `!` ([[GPU-19]]). `pair`, `is-none`, `at` und was `derive` schreibt, legen nichts an und gehen dort (N5). An einer Liste fester Länge hält das Modell dort weiter an [[NR-54]] an.

**P2 `str`.** Hängt die Texte seiner Argumente aneinander, eines oder mehr (N6). Einen Text haben `String`, `Int`, `Float`, `Bool`, `Keyword` und Enums, deren Fälle keinen Payload tragen (N11, N12); alles andere ist `E-TYP-09`, auch eine Farbe oder ein Vektor. Eine Zeit schreibt man als Zahl: `(str (seconds now))`.

| Programm | ergibt |
| --- | --- |
| `(str "Jul" "ia")` | `"Julia"` |
| `(str 3 " von " 5)` | `"3 von 5"` |
| `(str true)`, `(str :closed)` | `"true"`, `":closed"` |
| `(defenum Akt (Intro) (Finale)) (str (Finale))` | `"Finale"` |
| `(str (vec2 1.0 2.0))`, `(str [1 2])` | `E-TYP-09` |
| `(str)` | `E-AUFRUF-01` |

**P3 `format`.** Setzt seine Argumente der Reihe nach an die Stellen `{}` (N7), mit demselben Text wie `str`. Das Muster steht als String im Programm (N8), damit der Prüfer zählen kann: Passt die Zahl der Argumente nicht, ist es `E-AUFRUF-01` (N10). Eine geschweifte Klammer selbst schreibt man doppelt (N9), wie in Rust und Python; gelesen wird das Muster von links. Ist eine Klammer falsch, meldet der Prüfer nur das, denn dann steht nicht fest, wie viele Argumente das Muster braucht. Alle vier Aufrufe in `korpus/neu/` haben ein Muster als Literal und ein Argument.

| Programm | ergibt |
| --- | --- |
| 31 Zeile 55 mit `n` = `"  Anna "`: `(format "Hallo {}" (upper (trim n)))` | `"Hallo ANNA"` |
| SZ-05 Zeile 39 mit 17: `(format "Besucher heute: {}" 17)` | `"Besucher heute: 17"` |
| `(format "{} von {}" 3 5)` | `"3 von 5"` |
| `(format "{} von {}" 3)`, `(format "Hallo" 3)` | `E-AUFRUF-01` |
| `(format "{{{}}}" 3)` | `"{3}"` |
| `(format "{{}}")`, `(format "Hallo")` | `"{}"`, `"Hallo"` |
| `(format "{0}" 3)`, `(format "a}" 3)` | `E-FORM-03` |
| `(let [m "{}"] (format m 3))` | `E-FORM-03` |

**P4 Wie eine `Float` als Text aussieht.** Mit den wenigsten gültigen Ziffern, aus denen beim Lesen wieder dieselbe `Float` wird (N13), dahinter mit Nullen aufgefüllt, immer mit Punkt und nie mit Exponent (N14): So liest [[READ-06]] den Text wieder als dieselbe `Float`. Liegen zwei solche Zahlen gleich nahe, gilt die mit gerader letzter Ziffer; das kommt vor, und zwei Programmbibliotheken könnten es verschieden halten. NaN und Unendlich heißen `NaN`, `inf` und `-inf` (N15); das Modell bildet beide nicht und hält am Kasten `non-finite` an.

| Programm | ergibt |
| --- | --- |
| `(str 0.1)`, `(str (+ 0.1 0.2))` | `"0.1"`, `"0.3"` |
| `(str (/ 1.0 3.0))` | `"0.33333334"` |
| `(str 12.0)`, `(str 12)` | `"12.0"`, `"12"` |
| `(str 0.00001)`, `(str (* 100000.0 100000.0))` | `"0.00001"`, `"10000000000.0"` |
| `(str 123456789.0)` | `"123456790.0"`: Die `Float` ist 123456792, und acht gültige Ziffern genügen |
| `(str 2097152.25)` | `"2097152.2"`: 2097152.3 liegt gleich nahe |
| `(str -0.0)` | `"-0.0"` |

**Zweifel.** Kein Programm in `korpus/neu/` schreibt eine `Float` in einen Text; alle vier `format` nehmen einen String oder einen `Int`. Wer an der Wand „12.3 s“ will und nicht „12.283334 s“, vermisst eine Zahl der Stellen. Ich lasse sie weg, bis ein Programm sie schreibt; `{:.1}` ist als `E-FORM-03` dafür frei (N9). Willst du sie gleich, sag es.

**P5 `upper`, `trim`, `join`.** `upper` nimmt die Großschreibung von Unicode ohne Rücksicht auf eine Sprache, auch wo aus einem Zeichen zwei werden (N16): „Straße“ wird „STRASSE“. Ohne die Regel für zwei Zeichen bliebe ein kleines ß zwischen großen Buchstaben stehen („STRAßE“); ein großes ẞ kennt die Großschreibung von Unicode nicht. `trim` nimmt Leerraum an beiden Enden weg, und Leerraum ist, was Unicode so nennt, auch das geschützte Leerzeichen (N17); beim Lesen eines Programms ist das anders ([[READ-16]]), aber hier kommt der Text von Menschen. `join` nimmt eine `(List String)` und setzt den zweiten String dazwischen (N18). Alle drei Tabellen gelten in der neuesten Fassung von Unicode (N21).

| Programm | ergibt |
| --- | --- |
| `(upper "straße")` | `"STRASSE"` |
| `(trim "  Anna \n")`, `(trim "   ")` | `"Anna"`, `""` |
| `(trim s)` mit `s` aus U+00A0 und `Anna` | `"Anna"` |
| `(join ["foyer" "bar"] ", ")`, `(join ["foyer"] ", ")` | `"foyer, bar"`, `"foyer"` |
| `(join (list String) ", ")` | `""` |
| `(join [1 2] ", ")` | `E-TYP-09` |

**Zweifel.** Heißt ein Besucher „Weiß“, begrüßt ihn 31 mit „HALLO WEISS“. Das sieht man. Eine Karte schlage ich nicht vor, weil von den anderen Antworten die eine („WEIß“) falsch aussieht und die andere („WEIẞ“) eine eigene Regel neben Unicode wäre. Willst du das große ẞ, sag es.

**P6 `derive` an einem Typ, den das Programm nicht definiert.** Hat der Typ das Interface schon, ist es eine zweite Instanz, `E-TYP-14` ([[IFACE-05]]). Hat er es nicht, ist es `E-TYP-12` (N62): `Unit` bekommt so kein `=` ([[IFACE-12]]) und ein `Int` kein `Lerp`. [[IFACE-07]] hält an `(derive Eq Unit)` heute am Kasten `library` an, weil nur die Bibliothek das wusste.

| Programm | ergibt |
| --- | --- |
| `(derive Eq Unit)`, `(derive Lerp Int)`, `(derive Ord Bool)` | `E-TYP-12` |
| `(derive Lerp Float)`, `(derive Ord String)`, `(derive Hash Vec2)` | `E-TYP-14` |

**P7 Paare.** `(pair a b)` gibt ein `(Pair A B)` (N23, N24). Mehr als zwei Teile hat ein Record mit eigenen Namen. Ein Paar ist kein eigener Record: `with` nimmt es nicht ([[REC-11]]), wie einen `Vec2`.

| Programm | ergibt |
| --- | --- |
| `(defop f [(p (Pair String Int))] -> Int p.second) (f (pair "a" 1))` | 1 (Karte 1 A) |
| `(f (pair 1 "a"))` mit demselben `f` | `E-TYP-09` |
| `(pair 1)` | `E-AUFRUF-01` |

**P8 `{…}` in einem Ausdruck.** Ist die Map mit diesen Einträgen, Schlüssel und Wert abwechselnd, beides Ausdrücke (N30). Damit beantwortet das Paket N31.6: Es ist dieselbe Klammer, aber nicht dieselbe Bedeutung wie in `(Preset calm {wobble 0.0 hue 0.0})` und `(Cue 1 "Intro" :set {szene (Intro)})`. Dort steht sie in einer Deklaration, `wobble` ist der Name eines Controls und keine Variable, und die Werte haben verschiedene Typen; was sie dort heißt, sagt die Deklaration, wie bei einem Timecode ([[READ-20]]). Steht ein Schlüssel zweimal da, gilt der letzte Wert am Platz des ersten, mit einer Warnung zur Laufzeit (N32), wie `ne-abschluss.md` es für doppelte Schlüssel sagt: „festgelegtes Ergebnis, Warnung zur Laufzeit“. Eine leere Map `{}` braucht wie `[]` eine Stelle, die ihren Typ festlegt; sonst ist sie `E-TYP-01` ([[TYPE-13]]).

| Programm | ergibt |
| --- | --- |
| `(get {"a" 1 "b" 2} "b")` | `(Some 2)` |
| `(let [n 3] (get {n (* n n)} 3))` | `(Some 9)` |
| `(get {"a" 1 "b" 2.0} "a")` | `(Some 1.0)`: die 1 ist eine `Float`, wie in `[1 2.0]` |
| `{"a" 1 "b" true}` | `E-TYP-09` |
| `{"a" 1 "b"}` | `E-FORM-03` (N31) |
| `{1.5 "a"}` | `E-TYP-02`: `Float` ist kein Schlüssel (N29) |
| `{:a 1}` | `E-TYP-02`: Ein Keyword ist auch keiner ([[EACH-22]]); man schreibt `{"a" 1}` oder nimmt ein Enum |
| `(count (entries (group-by striche (fn [s] s.id))))` mit zwei Strichen, `s.id` eine `StrokeId` | 2 ([[LIB-58]]) |
| `(entries {"a" 1 "b" 2 "a" 3})` | die Paare `"a"` 3 und `"b"` 2, mit einer Warnung |
| `(let [m {}] 1)` | `E-TYP-01` |

**P9 `get`, `entries`, `group-by`.** `(get m k)` ist eine `Option` (N33), wie entschieden. `(entries m)` ist die Liste der Paare (N34). `(group-by xs f)` ruft `f` je Element einmal und sammelt die Elemente mit gleichem Schlüssel in der Folge von `xs` (N36). `f` ist ein Delegate wie der von `filter`: rein, mit den Codes aus [[COLL-30]].

| Programm | ergibt |
| --- | --- |
| `(get {"a" 1} "c")` | `(None)` |
| `(get {"a" 1} 1)` | `E-TYP-09` |
| `(or-else (get (group-by [1 2 3 4] (fn [n] (mod n 2))) 0) (list Int))` | `[2 4]` |
| `(entries (group-by (list Int) (fn [n] n)))` | `[]` |
| `(group-by [1.5 2.5] (fn [x] x))` | `E-TYP-02` |
| `(group-by [1 2] (fn [n] (prev n 0)))` | `E-REIN-01` |

**P10 `sort-by`.** Aufsteigend nach dem Schlüssel, Elemente mit gleichem Schlüssel behalten ihre Folge (N38); 31 verlässt sich darauf („stabil“) und sortiert mit `(- …)` absteigend. Der Schlüssel braucht `Ord` (N39). NaN steht hinter jeder anderen Zahl (N40): `ne-abschluss.md` 6.5 gibt der Bibliothek die Frage, „was … Sortieren mit NaN ergeben“. `<` ist mit NaN immer falsch ([[NUM-18]]); ohne einen Satz hinge die ganze Reihenfolge davon ab, wie sortiert wird. Weil auch `(- NaN)` NaN ist, steht in 31 eine Zone mit kaputter Summe am Ende und nie an der Spitze.

| Programm | ergibt |
| --- | --- |
| `(sort-by [3 1 2] (fn [n] n))` | `[1 2 3]` |
| `(sort-by [3 1 2] (fn [n] (- n)))` | `[3 2 1]` |
| `(sort-by ["b2" "a1" "b1"] (fn [s] (graphemes s)))` | `["b2" "a1" "b1"]`, alle gleich lang |
| `(sort-by ["Zoo" "anna" "Öl"] (fn [s] s))` | `["Zoo" "anna" "Öl"]` (P11) |
| `(sort-by [1.0 NaN 0.5] …)` mit einem gerechneten NaN | 0.5, 1.0, NaN; das Modell hält am Kasten `non-finite` an |
| `(sort-by [(vec2 1.0 0.0)] (fn [v] v))` | `E-TYP-12`: `Vec2` hat kein `Ord` |

**P11 Was `Ord` hat.** `Int`, `Float`, `String`, `ShowTime` und `Duration` von selbst (N51); ein Record oder Enum nach `(derive Ord …)`. `<` an einem Typ ohne `Ord` ist `E-TYP-12`, wie `=` an einem ohne `Eq` heute (N59); an Vektoren, an `Color` und an `Id` bleibt es `E-TYP-09`, wie das Modell es schon meldet und [[ID-01]] es zeigt. `min`, `max` und `clamp` nehmen, was `<` nimmt ([[LIB-14]]). Strings ordnet `<` nach Codepunkten (N52), wie Islands nach ihrem Namen ([[ISLAND-25]]): Alle Großbuchstaben kommen vor den kleinen und Umlaute hinter z. Eine Ordnung wie im Telefonbuch hängt an der Sprache und braucht große Tabellen; kein Programm sortiert nach einem String. Records ordnet das erste Feld, in dem einer vor dem anderen steht (N53), Enums erst der Fall in der Folge von `defenum`, dann der Payload (N54).

| Programm | ergibt |
| --- | --- |
| `(< "bar" "foyer")`, `(< "a" "ab")` | wahr, wahr |
| `(< "Zoo" "anna")`, `(< "Öl" "anna")` | wahr, falsch |
| `(defrecord V (a Int) (b Int)) (derive Ord V) (< (V :a 1 :b 9) (V :a 2 :b 0))` | wahr |
| `(defrecord V (a Int)) (< (V :a 1) (V :a 2))` | `E-TYP-12` |
| `(defenum G (Klein) (Gross)) (derive Ord G) (< (Klein) (Gross))` | wahr |
| `(< true false)`, `(min true false)`, `(< (Some 1) (Some 2))` | `E-TYP-12` |
| `(< (id-of 1) (id-of 2))` | `E-TYP-09`, wie heute |
| `(min "foyer" "bar")` | `"bar"` |
| `(defop groesste [(x t) (y t)] -> t :where [(Ord t)] (if (< x y) y x)) (groesste "a" "b")` | `"b"` |

**P12 `derive`.** Die feste Menge ist `Eq`, `Ord`, `Hash` und `Lerp` (N49), die [[IFACE-07]] nennt; mehrere in einem `derive` stehen für mehrere (N50), wie in 31 Zeile 40. Dass man sie so schreiben darf, zeigt schon ein Beispiel von IFACE-07 mit `(derive Eq Hash B)`; offen war nur, was es gibt, deshalb hat der Punkt keine Karte. Ein Feld ohne das Interface macht das `derive` zu `E-TYP-12` (N60), wie [[IFACE-14]] es für `Eq` sagt. Wer eine Instanz selbst schreiben darf, steht in W6.

| Programm | ergibt |
| --- | --- |
| 31 Zeile 40 `(derive Eq Hash Besuch)`, dann `(= b b)` | wahr |
| `(defrecord L (x Float)) (derive Eq Eq L)` | `E-TYP-14` ([[IFACE-05]]) |
| `(derive Lerp Vec2)` | `E-TYP-14`: `Vec2` hat schon eines ([[LIB-40]]) |

**P13 `=` an Listen, Maps und Paaren.** Zwei Listen sind gleich, wenn sie gleich lang und Platz für Platz gleich sind (N64); zwei Maps, wenn ihre `entries` gleich sind, unter Karte 3 A also auch in der Reihenfolge (N65), denn sonst gäben zwei gleiche Maps verschiedene Anzeigen; ein Paar vergleicht, ordnet und mischt wie ein Record aus zwei Feldern, wenn beide Teile es können (N67). Hat ein Element oder ein Wert kein `=`, hat es auch die Liste oder die Map nicht (N66), wie bei den Enums ([[IFACE-08]]), und der Vergleich ist `E-TYP-12`. Damit geht `(derive Eq T)` auch für einen Record mit einer Liste. `Ord`, `Hash` und `Lerp` haben Listen und Maps nicht; kein Programm braucht es. An Pools und Kurven hält `=` weiter am Kasten `library` an ([[IFACE-12]], [[DRAW-01]]).

| Programm | ergibt |
| --- | --- |
| `(= [1 2] [1 2])`, `(= [1 2] [1 2 3])` | wahr, falsch |
| `(= (pair 1 "a") (pair 1 "a"))` | wahr |
| `(let [p (lerp (pair 0.0 0.0) (pair 1.0 2.0) 0.5)] p.second)` | 1.0 |
| `(lerp (pair 0.0 1) (pair 1.0 2) 0.5)` | `E-TYP-12`: `Int` hat kein `Lerp` |
| `(sort-by [(pair 2 "a") (pair 1 "b") (pair 1 "a")] (fn [p] p))` | die Paare 1 `"a"`, 1 `"b"`, 2 `"a"` |
| `(defrecord L (xs (List Int))) (derive Eq L) (= (L :xs [1]) (L :xs [1]))` | wahr; hielt bisher am Kasten `library` an |
| `(defrecord K (n Int)) (= [(K :n 1)] [(K :n 1)])`, `(= (nothing) (nothing))` | `E-TYP-12` |

**P14 `points` und `length-of`.** `(points c)` gibt die Eckpunkte zurück, aus denen `(curve xs)` die Kurve gemacht hat, Anker und Griffe (N68): SZ-17 projiziert so jeden Punkt eines Strichs in die Ebene des Bilds. `(length-of c)` ist die Länge der geraden Stücke, mit denen auch `:grow` misst ([[DRAW-15]], [[DRAW-60]]), addiert vom Anfang an (N69), ohne Drehung oder Größe von außen. Wo man beide aufrufen darf, entscheidet Karte 6; in einem GPU-Körper nicht (P1). SZ-17 braucht `length-of` nicht; es steht hier, weil Pull Request 348 beide zusammen hierher gibt und der Satz schon gerechnet wird.

| Programm | ergibt |
| --- | --- |
| `(points (curve [(vec2 0.0 0.0) (vec2 1.0 0.0)]))` | `[(0.0, 0.0) (1.0, 0.0)]` |
| `(length-of (curve [(vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 2.0 0.0) (vec2 3.0 0.0)]))` | 3.0 |
| `(length-of (curve [(vec2 0.0 0.0) (vec2 0.0 1.0) (vec2 1.0 1.0) (vec2 1.0 0.0)]))` | 1.9969313 |
| `(length-of (curve [(vec2 0.0 0.0) (vec2 1.0 0.0)]))`, `(length-of (curve (list Vec2)))` | 0.0: kein volles Stück ([[DRAW-11]]) |
| `(points [1 2])` | `E-TYP-09` |

**P15 `set-at` und `is-none`.** `(set-at xs i x)` gibt die Liste mit `x` am Platz `i` (N46). Gibt es den Platz nicht, bleibt die Liste, wie sie ist, und die Runtime warnt (N47): `set-at` trägt kein `!` und darf nach NE3 nicht scheitern; „festgelegtes Ergebnis, Warnung zur Laufzeit“ ist der Weg, den `ne-abschluss.md` dafür geht. `(is-none o)` ist wahr, wenn `o` `(None)` ist (N48); 36 Zeile 27 schreibt es. Es ist ein Operator und keine Umschreibung auf `(is o None)`: Ein `Int` darin ist deshalb `E-TYP-09` und nicht `E-MUSTER-02` ([[LIB-56]]). `is-some` schreibt kein Programm.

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
- **Z2 [[IFACE-15]] und [[IFACE-16]] werden rechenbar.** `:where [(Ord t)]` und `:where [(Eq t)]` halten heute am Kasten `library` an, weil beide Interfaces der Bibliothek gehören; mit N49 kennt das Modell sie.
- **Z3 Eine Map ist ein Wert der CPU.** Sie steht in einem `prev`, an einem Port und in einem `Stored` wie eine Liste ([[STORE-07]]). In einem GPU-Körper ist sie `E-GPU-04` ([[GPU-41]]).
- **Z4 Texte und Maps bleiben stehen, solange ihre Eingänge gleich sind.** Was „einen String baut“ und was über eine Sammlung rechnet, ist nicht klein ([[INCR-07]], [[INCR-15]]): `(join zonen ", ")` läuft nur, wenn sich `zonen` ändert.
- **Z5 „Ein Typ enthält sich selbst nur in einer Liste.“** ([[TYPE-11]]) gilt weiter: Ein Record `Ort` mit einem Feld `(Map String Ort)` ist ein Fehler, mit `(Map String (List Ort))` nicht.
- **Z6 Keine neue Regel für das Filtern von Rastern.** Pull Request 337 schreibt, was `sample` an einem Raster aus Records mit `(derive Lerp T)` tut: Feld für Feld filtern. Das ist, was N58 rechnet.
- **Z7 `(derive Lerp Look)` in 08-smooth ist `E-TYP-16`.** Das Programm definiert sein eigenes `Lerp`, und das verdeckt das der Bibliothek ([[70-modules]]); für ein Interface des Programms weiß `derive` nicht, was es schreiben soll (N63). Ohne die eigene Definition gälte die Zeile: `Look` hat nur Felder aus `Float` und `Vec2`. 08 ist Archiv und bleibt, wie es ist; was der Prüfer dort meldet, steht unter `expects` ([[ADR-0037]]).
- **Z8 Entschiedene Beispiele, die heute an einem Kasten anhalten, bekommen ein Ergebnis.** [[PURE-18]] `(erstes (list 1 2))` mit `at!` ergibt 1. `{:a 1}` in [[READ-01]] und zweimal in [[20-expressions]] und `{:if 1}` in [[READ-11]] werden `E-TYP-02`; der Bau stellt neben sie eines mit einem String als Schlüssel. Dazu kommen `(for-each [[a b] [1 2]] a)` in [[48-for-each]], `derive`, `:where`, `<` und `=` in [[59-interfaces]], [[IFACE-05]], [[IFACE-07]], [[IFACE-08]], [[IFACE-12]], [[IFACE-14]], [[IFACE-15]], [[IFACE-16]] und [[NR-95]], die eigene Instanz von `Lerp` in [[FADE-19]], `(derive Eq P)` in [[MOD-30]], `(min true false)` in [[LIB-14]], `at!` in [[NR-101]], ein Record in [[ID-03]] und [[ID-04]] und `length-of` in [[GPU-28]], [[GPU-39]] und [[DRAW-04]] (die ersten und das letzte nach Karte 6). Was genau sich ändert, zählt der Bau, und die Entscheidung nennt jedes einzeln.

## Der Korpus unter den Empfehlungen

| Datei | Stelle | unter den Empfehlungen | was die Datei dann schreibt |
| --- | --- | --- | --- |
| `neu/31-daten.fuga` | Zeile 49 `(second p)` | `second` gibt es nicht; das Modell hält weiter am Kasten `library` an (Karte 1 A) | `(sort-by summen (fn [p] (- p.second)))` |
| `neu/31-daten.fuga` | Zeile 50 `(first p)` | `E-TYP-07` (Karte 1 A) | `(for-each [p (take sortiert n)] p.first)` |

Unter Karte 1 B bleibt 31, wie es ist. Unter Karte 2 B kommt `E-FORM-03` in Zeile 47 dazu. Die Karten 3, 4 und 5 ändern keinen Text. Unter Karte 6 B bekommt SZ-17 `E-GPU-03` in Zeile 197, und das Paket „Gemälde und Animation“ schreibt es um. Ich empfehle, dass der Bau die beiden Zeilen so umschreibt, wie die Antworten es sagen.

Im alten Korpus, der bleibt, wie er ist, schreibt 14-kamera `(at past 29)` ohne die `Option` zu behandeln; das ist `E-TYP-09` oder ein Halt weiter vorn, sobald das Modell bis dorthin liest (die Einträge unter `expects`, [[ADR-0037]]).

## Neue Codes

Keine. Es gelten `E-FORM-03` für eine falsche Schreibweise, `E-AUFRUF-01` für eine falsche Zahl von Argumenten ([[DEFOP-34]]), `E-TYP-01` ([[TYPE-13]]), `E-TYP-02` für einen Typ, der kein Schlüssel ist ([[EACH-22]]), `E-TYP-07` ([[COLL-61]]), `E-TYP-09`, `E-TYP-12` für ein fehlendes Interface ([[IFACE-14]]), `E-TYP-14` für eine zweite Instanz ([[IFACE-05]]), `E-TYP-16` ([[IFACE-09]]), `E-NAME-02` ([[EACH-40]]), `E-REIN-01` ([[COLL-30]]), `E-GPU-03` ([[GPU-39]]) und `E-GPU-04` ([[GPU-41]]). Ein Kasten kommt dazu, `failure` (W5).

## Nicht in diesem Paket

| Was | Wohin | Grund |
| --- | --- | --- |
| was ein Scheitern tut: `at!` ohne Platz, `last!`, `raise`, `Result`, `catch`, `try` | Paket Fehler | W5 |
| `layout`, `Font`, `draw-text`, `text`, `hud` | Zeichnen von Text, Geräte und Ausgänge | „Die Grenze“; das Modul `text` ist für sie frei. |
| in welcher Form ein Text von außen ankommt (NFC) | Geräte und Ausgänge | Karte 5 |
| `=` an Pools und Kurven | wenn ein Programm es braucht | P13 |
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
- Pull Request 348 (Gemälde und Animation) braucht `points` für SZ-17, und zwar in einem `fn`: Karte 6 entscheidet, ob SZ-17 so bleibt. Seine Animationen leiten Schlüssel aus Records ab, deren Felder mischen; was ein Feld tut, das nicht mischt, sagt es selbst (dort nach [[DRAW-13]]), nicht `Lerp`.
- Pull Request 337 (Zeichnen und Raster): Z6.
- Pull Request 365 (Rechnen mit Bildern) ändert, wie das Modell Operatoren der Bibliothek über Raster typt. Hier rechnet kein Operator über Raster; der Bau nimmt die Fassung, die auf `main` ist. Seine Sätze N11 und N13 zählen auf, was in einem Raster und in einem Pool stehen darf, und ein Paar steht in keiner der beiden Listen: In einem GPU-Körper darf man mit einem Paar rechnen (N5), als Texel oder Element eines Pools ist es `E-TYP-09`. Kein Programm braucht es dort.
- Pull Request 366 (Befunde eines Programms mit mehreren Fehlern) sagt, was der Prüfer neben einem Fehler noch meldet, und in P3, welcher Code gilt, wo zwei passen. Die Codes in den Tabellen hier sind die, die das Modell heute an ähnlichen Stellen gibt; wo P3 dort einen anderen verlangt, gilt er.

## Was der Bau rechnet

Nach den Karten bringt der eine Pull Request: die Entscheidung (vorgesehen ist ADR-0112) mit den Sätzen N1 bis N70 und jedem Punkt ohne Karte; die Kapitel `82-text` (Präfix `TEXT`) und `85-data` (Präfix `DATA`) mit den Regeln dieses Pakets; was `derive`, `Ord`, `Hash` und `Lerp` angeht, als Regeln in [[59-interfaces]]; im Modell Strings, Maps und Paare als Werte, die Signaturen im Prüfer und den Binder in [[48-for-each]]; die zwei Zeilen in 31. Eine Frage, die der Bau trifft, wird NR-120 und folgende, bis NR-129.

## Belege

- Halte je Datei: `python model/spec.py run` über jede Datei in `korpus/neu/`, an `main` 7563afa am 22.12.2026. In 31: Zeilen 40, 46, 47, 49, 52, 54, 55; in 33: zweimal 33, 38, 41; in 36: 27, zweimal 45, 46.
- Aufrufe, die hinter unbekannten Köpfen stehen, von Hand aus den Dateien; SZ-17 aus dem Zweig von Pull Request 348 bei d36a965.
- Codes, die ein Satz nicht selbst nennt, am Modell an `main` nachgeprüft, an einem Operator, den es kennt: `(first (vec2 1.0 2.0))` gibt `E-TYP-07`, `(let [p (vec2 1.0 2.0)] p.first)` `E-TYP-11`, `[true 2.0]` `E-TYP-09`, `(let [m []] 1)` `E-TYP-01`, ein zweites `(derive Eq L)` `E-TYP-14`, `(< (vec2 1.0 2.0) (vec2 1.0 2.0))` `E-TYP-09`, `(lerp true false 0.5)` `E-TYP-12`.
- Der Text einer `Float`: in Python für jede Zahl der Stellen von 1 an gerundet und zurückgelesen in binary32, bis dieselbe Zahl herauskam. 2097152.2 und 2097152.3 geben beide 2097152.25. Codepunkte und Großschreibung mit Python 3.13 (Unicode 15.1). Die Zahl der Graphem-Cluster in Karte 4 von Hand nach den Regeln GB9 (Erweiterungszeichen) und GB11 (Emoji mit ZWJ) des Anhangs.
- Die Längen in P14 mit `stroke_points` aus [[DRAW-60]], an `main` 7563afa.
- Das Gewicht von `smooth` in W4: 1 − e^(−(1/60)/0.2) = 0.080.

## Was danach passiert

Eine frische Durchsicht hat jeden Punkt gegen den entschiedenen Text gehalten (23 Einwände, 11 davon zwingend). Was sie fand, ist hier eingearbeitet; die Liste steht im Pull Request. Nun warten die Karten, bis du sagst, dass du bereit bist, eine nach der anderen. Danach baut der Pull Request; er nimmt `main` einmal, bekommt eine Durchsicht und wartet auf „merge PR <n>“.

## Wortlaut der neuen Sätze

Jeder Satz ist eine Regel. Wo eine Karte ihn ändert, steht es dabei.

**Namen und Eigenschaften** (P1, W5)

- N1: Die Namen für Text und Daten, die die Bibliothek gibt, liegen in `core`.
- N2: Die Operatoren für Text und Daten sind umgebungsfrei.
- N3: Kein Operator für Text und Daten außer `at!` scheitert an seinen Argumenten.
- N4: Die Operatoren für Text und Daten weisen sich als deterministisch aus.
- N5: `pair`, `is-none`, `at` und die Instanzen, die `derive` schreibt, gehen auch in einem GPU-Körper.

**Text** (P2 bis P5, Karte 4, Karte 5)

- N6: `(str a …)` hängt die Texte seiner Argumente, eines oder mehr, in ihrer Folge aneinander.
- N7: `(format muster a …)` ist `muster`, von links gelesen, in dem jedes `{}` durch den Text des nächsten Arguments ersetzt ist.
- N8: `muster` ist ein String im Text des Aufrufs; ein anderer Ausdruck dort ist `E-FORM-03`.
- N9: In `muster` stehen `{{` und `}}` für `{` und `}`, und jede andere geschweifte Klammer, die nicht zu einem `{}` gehört, ist `E-FORM-03`.
- N10: Stehen hinter einem `muster` ohne falsche Klammer nicht so viele Argumente, wie es `{}` hat, ist das `format` `E-AUFRUF-01`.
- N11: Einen Text haben `String`, `Int`, `Float`, `Bool`, `Keyword` und Enums, deren Fälle keinen Payload tragen; ein anderes Argument von `str` und `format` ist `E-TYP-09`.
- N12: Der Text eines `String` ist er selbst, der eines `Int` seine Ziffern, mit einem Minus davor unter null, der eines `Bool` `true` oder `false`, der eines `Keyword` das Keyword mit seinem Doppelpunkt und der eines Falls sein Name.
- N13: Der Text einer `Float` ist die Zahl mit den wenigsten gültigen Ziffern, die als `Float` gelesen sie ergibt, unter diesen die nächste und bei zwei gleich nahen die mit gerader letzter Ziffer.
- N14: Der Text einer `Float` steht ohne Exponent, bis zum Punkt mit Nullen aufgefüllt und mit mindestens einer Ziffer vor und nach dem Punkt.
- N15: Der Text von NaN ist `NaN`, der von Unendlich `inf` und der von minus Unendlich `-inf`.
- N16: `(upper s)` ersetzt jeden Codepunkt von `s` durch seine volle Großschreibung nach Unicode, ohne Rücksicht auf eine Sprache.
- N17: `(trim s)` ist `s` ohne die Codepunkte an Anfang und Ende, die nach Unicode Leerraum sind (White_Space).
- N18: `(join xs s)` hängt die Strings der Liste `xs` in ihrer Folge aneinander, mit `s` zwischen je zweien.
- N19 (Karte 4 A): `(graphemes s)` ist die Zahl der erweiterten Graphem-Cluster von `s` nach Unicode Standard Annex 29. Unter B „die Zahl der Codepunkte von `s`“.
- N20 (Karte 4 A): `(drop-last-grapheme s)` ist `s` ohne sein letztes erweitertes Graphem-Cluster und an einem leeren String der leere String. Unter B „ohne seinen letzten Codepunkt“.
- N21: Was die Operatoren für Text von Unicode nehmen, sagt seine neueste Fassung.
- N22 (Karte 5 A): Zwei Strings sind gleich, wenn sie dieselben Codepunkte in derselben Folge haben. Unter B „wenn sie in der Normalform NFC von Unicode dieselben Codepunkte in derselben Folge haben“, und in [[RAND-06]] zählen für einen `String` dann die Bytes dieser Form.

**Paare** (Karte 1, Karte 2, P7)

- N23: `(Pair A B)` ist der Typ eines Paars aus einem Wert vom Typ `A` und einem vom Typ `B`.
- N24: `(pair a b)` ist das Paar aus `a` und `b`.
- N25 (Karte 1 A): Die Teile eines Paars sind seine Felder `first` und `second`. Unter B „`(first p)` und `(second p)` geben den ersten und den zweiten Teil des Paars `p`.“
- N26 (Karte 2 A): Steht im Binder eines `for-each` statt eines Namens ein Vektor aus zwei Teilen, jeder ein Name oder `_`, sind die Elemente Paare, und seine Namen sind ihr erster und ihr zweiter Teil. Unter B fällt der Satz weg; unter C gilt er auch im `let` und an den Parametern eines `fn`.
- N27 (Karte 2 A): Ein anderer Vektor an dieser Stelle ist `E-FORM-03`. Unter B „ein Vektor“.
- N28 (Karte 2 A): Die Namen in einem solchen Vektor sind Binder des `for-each` wie jeder andere ([[EACH-40]]). Unter B fällt der Satz weg.

**Maps** (Karte 3, W1, P8, P9)

- N29: `(Map K V)` ist der Typ einer Map von Schlüsseln aus `K` zu Werten aus `V`; ist `K` nach [[EACH-21]], [[EACH-24]] und [[LIB-58]] kein Schlüssel, ist es `E-TYP-02`.
- N30: In einem Ausdruck ist `{k v …}` die Map, die zu jedem Schlüssel `k` den Wert `v` dahinter hält.
- N31: Eine ungerade Zahl von Ausdrücken in `{…}` ist `E-FORM-03`.
- N32: Kommt in `{…}` ein Schlüssel mehrmals vor, gilt der letzte Wert am Platz des ersten, und die Runtime warnt.
- N33: `(get m k)` ist `(Some v)` mit dem Wert `v`, den die Map `m` zu `k` hält, und `(None)`, wenn sie keinen hält.
- N34: `(entries m)` ist die Liste der Einträge der Map `m`, jeder ein Paar aus Schlüssel und Wert.
- N35 (Karte 3 A): Die Einträge einer Map stehen in der Folge, in der ihre Schlüssel zuerst vorkamen. Unter B „aufsteigend nach ihrem Schlüssel: `Int` und `String` nach `<`, Enums nach N54“, und für `Id` und `StrokeId` ein weiterer Satz.
- N36: `(group-by xs f)` ist die Map, die zu jedem Schlüssel `(f x)` die Liste der Elemente `x` von `xs` mit diesem Schlüssel hält, in der Folge von `xs`.
- N37: Eine Map, wo eine Sammlung erwartet wird, ist `E-TYP-07`, mit dem Vorschlag `(entries m)`.

**Listen** (W2, W5, P10, P15)

- N38: `(sort-by xs f)` ist die Liste `xs`, aufsteigend nach `(f x)` geordnet; Elemente, von denen keines vor dem anderen steht, behalten ihre Folge.
- N39: Hat der Typ von `(f x)` kein `Ord`, ist `sort-by` `E-TYP-12`.
- N40: Für `sort-by` steht NaN hinter jeder anderen `Float`, auch in einem Teil des Schlüssels.
- N41: `(at xs i)` ist `(Some x)` mit dem Element `x` am Platz `i` der Liste `xs`, von 0 an gezählt, und `(None)`, wenn es den Platz nicht gibt.
- N42: Mit `:edge :clamp` nimmt `at` für einen Platz, den es nicht gibt, den nächsten, den es gibt, und mit `:edge :wrap` zählt es im Kreis.
- N43: An einer leeren Liste gibt `at` auch mit einer Randregel `(None)`.
- N44: Eine andere Randregel an `at` als `:clamp` und `:wrap` ist `E-TYP-09`.
- N45: `(at! xs i)` ist das Element am Platz `i` der Liste `xs`, von 0 an gezählt, und scheitert, wenn es den Platz nicht gibt.
- N46: `(set-at xs i x)` ist die Liste `xs` mit `x` am Platz `i`.
- N47: Gibt es den Platz `i` nicht, ist `(set-at xs i x)` gleich `xs`, und die Runtime warnt.
- N48: `(is-none o)` ist wahr, wenn die `Option` `o` `(None)` ist, und sonst falsch.

**Vergleichen und Ableiten** (W3, W4, W6, P6, P11 bis P13)

- N49: Die Interfaces, für die `derive` eine Instanz schreibt, sind `Eq`, `Ord`, `Hash` und `Lerp`.
- N50: `(derive A B … T)` steht für `(derive A T)`, `(derive B T)` und so fort.
- N51: `Int`, `Float`, `String`, `ShowTime` und `Duration` haben `Ord` von selbst.
- N52 (Karte 5 A): `<` ordnet zwei Strings nach dem ersten Codepunkt, in dem sie sich unterscheiden, und stellt einen String vor jeden längeren, der mit ihm beginnt. Unter B gilt das für ihre Form in NFC.
- N53: `(derive Ord T)` ordnet zwei Records nach dem ersten Feld, in dem einer vor dem anderen steht.
- N54: `(derive Ord E)` ordnet zwei Werte eines Enums nach der Folge ihrer Fälle in `defenum` und bei gleichem Fall nach dem Payload wie die Felder eines Records.
- N55: `Hash` haben von selbst die Typen, die [[RAND-05]] als Argumente von `hash` nennt.
- N56: Nach `(derive Hash T)` nehmen `hash`, `hash-float` und das Salz von `random`, `random2` und `random3` einen Wert von `T` wie die Werte seiner Felder in ihrer Folge, bei einem Enum die Nummer seines Falls ab 0 und dahinter die Werte seines Payloads.
- N57: Nach `(derive Hash T)` nehmen `id-of` und `new-id` einen Wert von `T` als einen Wert dieses Typs, verschieden von jedem Wert eines anderen Typs.
- N58: `(derive Lerp T)` mischt zwei Records Feld für Feld, jedes Feld mit dem `Lerp` seines Typs.
- N59: `<` an Werten eines Typs ohne `Ord`, der weder ein Vektor noch `Color` noch `Id` ist, ist `E-TYP-12`.
- N60: Hat ein Feld oder ein Payload das Interface nicht, ist das `derive` `E-TYP-12`.
- N61: `(derive Lerp E)` für ein Enum `E` ist `E-TYP-12`.
- N62: Ein `derive` für einen Typ, den das Programm nicht definiert und der das Interface nicht hat, ist `E-TYP-12`.
- N63: Eine `instance` von `Eq`, `Ord` oder `Hash` und ein `derive` mit einem Interface des Programms sind `E-TYP-16`.
- N64: Zwei Listen sind gleich, wenn sie gleich viele Elemente haben und jedes gleich dem am selben Platz ist.
- N65 (Karte 3 A): Zwei Maps sind gleich, wenn ihre `entries` gleich sind. Unter B ebenso.
- N66: Hat ein Element einer Liste oder ein Wert einer Map kein `=`, hat die Liste oder die Map kein `=`.
- N67: Ein Paar hat `Eq`, `Ord`, `Hash` und `Lerp`, wenn beide Teile es haben, und rechnet damit wie ein Record mit den Feldern `first` und `second`.

**Kurven** (P14, Karte 6)

- N68: `(points c)` ist die Liste der Eckpunkte der Kurve `c` in ihrer Reihenfolge.
- N69: `(length-of c)` ist die Summe der Längen der geraden Stücke der Kurve `c` nach [[DRAW-15]], vom Anfang an addiert, als `Float`.
- N70 (Karte 6 A): In einem GPU-Körper eine Geometrie zu lesen ist ein Fehler, in einem `fn` auf der CPU nicht. Der Satz tritt an die Stelle von [[GPU-39]]. Unter B bleibt GPU-39, und der Satz lautet „Ein `fn` liest eine Geometrie auch dann, wenn ein Operator, den er aufruft, sie liest.“

## Nachtrag 1, 22.12.2026, 18:09 UTC: Namen, die gewöhnliche Programme brauchen

**Anlass.** Der Thread „Fuga als allgemeine Sprache planen“ hat heute 20 kleine Programme ohne Malen geschrieben. Ihnen fehlten `split`, `parse-int`, `parse-float`, `sort`, `reverse`, `drop`, `contains?`, `distinct`, `keys`, `values` und eine Zahl der Stellen in `format`; keinen davon bringt das Dokument bisher. `keys`, `values`, `sort`, `split` und die Stellen stehen unter „Nicht in diesem Paket“ mit „wenn ein Programm sie braucht“. Jetzt brauchen Programme sie. Der Koordinator hat mich gebeten, sie hier vorzuschlagen; von dir kommt der Auftrag nicht. Die Programme liegen noch nicht im Repository; was der Nachtrag aus ihnen braucht, steht hier.

**Warum hier und nicht als eigenes Paket.** Es sind dieselben zwei Kapitel, `82-text` und `85-data`, und jeder Name steht auf einem, den dieses Paket schon bringt: `split` ist die Umkehrung von `join`, `sort` ist `sort-by`, `keys` und `values` lesen `entries`. Ein eigenes Paket brauchte eine zweite Entscheidung und einen zweiten Bau.

**Was sich am Dokument ändert.** Dazu kommen N71 bis N88, W7 und P16 bis P20. N5, N9 und N10 bekommen einen neuen Wortlaut; er steht unten. Der Zweifel in P4 (Zahl der Stellen) ist damit erledigt. Von der Zeile „`keys`, `values`, `lower`, `is-some`, `sort`, `split`, Zahl der Stellen in `format`“ bleiben nur `lower` und `is-some` draußen. Die sechs Karten ändern sich nicht. Eine neue Karte gibt es nicht: Kein Programm aus `korpus/neu/` und keines der 20 bekommt unter einer anderen Antwort einen anderen Fehler oder zeigt etwas anderes; nur hielte `g09-csv` unter W7 B an, bis das Paket Fehler da ist, und rechnete dann dasselbe. An W7 zweifle ich, weil es ein Konflikt mit einer entschiedenen Zeile ist; du kannst dafür eine Karte verlangen (ADR-0079 Satz 5). Die Ergebnisse habe ich wieder von Hand aus den Sätzen berechnet.

### Was die Programme damit schreiben

Eine CSV-Datei lesen, sortieren und zeigen (`g09-csv`, gekürzt um die Deklaration):

```fuga
(defrecord Zeile (name String) (punkte Int))
(let [zeilen (for-each [z (split "Anna;12\nBen;7\nCem;31" "\n")]
               (let [teile (split z ";")]
                 (Zeile :name (at! teile 0) :punkte (or-else (parse-int (at! teile 1)) 0))))]
  (join (for-each [z (sort-by zeilen (fn [z] (- z.punkte)))] (format "{}: {}" z.name z.punkte)) ", "))
```

Das ergibt `"Cem: 31, Anna: 12, Ben: 7"`.

Die häufigsten Wörter eines Textes (`g03-woerter`):

```fuga
(let [woerter (split "rot blau rot gruen blau rot" " ")
      gruppen (group-by woerter (fn [w] w))
      paare   (for-each [p (entries gruppen)] (pair p.first (count p.second)))]
  (take (sort-by paare (fn [p] (- p.second))) 2))
```

Das ergibt die Paare `"rot"` 3 und `"blau"` 2.

| Programm | heute von Hand | mit dem Nachtrag |
| --- | --- | --- |
| `g07-labyrinth` | `(defop kennt [(xs (List Int)) (x Int)] -> Bool (any (for-each [y xs] (= x y))))` | `(contains? xs x)` |
| `g08-statistik` | `(sort-by xs (fn [x] x))` | `(sort xs)` |
| `g12-snake`, der Schwanz rückt nach | `(take-last s.leib (- (count s.leib) 1))` | `(drop s.leib 1)` |
| `g12-snake`, sie beißt sich | `(any (for-each [q s.leib] (= q k)))` | `(contains? s.leib k)` |

`reverse`, `distinct`, `keys`, `values`, `parse-float` und die Stellen schreibt keines der 20 Programme selbst; sie stehen auf der Liste, die der Thread aus ihnen gezogen hat. `reverse` kommt im alten Korpus vor (`27-bloom`).

### W7: Was `parse-int` und `parse-float` geben, wenn der Text keine Zahl ist

**Der Konflikt.** NE1 Punkt 1 sagt: „Daten können falsch sein oder fehlen (Text von außen, Zugriff in eine Liste, Suche): Das sind Werte, `Result` und `Option`. Der Compiler verlangt, dass sie behandelt werden.“ Welches von beiden, sagt erst die Tabelle in `ne-abschluss.md` 6.2, Teil A: „Text von außen lesen | nein: `Result` | entschieden“. Eine Zahl aus einer Datei oder aus einem Eingabefeld ist Text von außen.

**A (Empfehlung): `Option`.** `(Some 12)` oder `(None)`, wie bei `at`, `get`, `find` und `first`. Das ist eine Ausnahme von der Zeile der Tabelle, nur für diese beiden Operatoren. Bei einer Zahl gibt es einen einzigen Grund, warum es nicht geht: Der Text ist keine Zahl. Den Text hat das Programm noch in der Hand und kann ihn melden. Für Formate, bei denen man wissen will, wo der Fehler sitzt (JSON, ein Protokoll), bleibt die Zeile, wie sie ist.

**B: `Result`.** `(Ok 12)` oder `(Err …)`, wie die Zeile es sagt. `Result` bringt erst das Paket Fehler ([[LIB-45]]: „`or-else` über `Result` gehört zum Paket Fehler.“), und was in dem `Err` steht, ist nicht entschieden. Bis dahin hielte jede Zeile an, die eine Zahl liest.

| Programm | A | B |
| --- | --- | --- |
| `(or-else (parse-int "12") 0)` | 12 | hält am Kasten `library` an, bis das Paket Fehler kommt; dann 12 |
| `(or-else (parse-int "zwölf") 0)` | 0 | ebenso; dann 0 |
| `(match (parse-int "7") ((Some n) n) ((None) -1))` | 7 | ein Fehler: man schreibt `(Ok n)` und `(Err e)` |
| `(+ (parse-int "7") 1)` | `E-TYP-09`: eine `Option` ist keine Zahl | ein Fehler, ebenso |

**Gegenposition.** Wer eine Datei prüft, will oft die Zeile mit dem Fehler melden, und unter B trüge der Wert sie schon bei sich. Unter A schreibt man es selbst: `(match (parse-int t) ((Some n) …) ((None) (format "keine Zahl: {}" t)))`.

**Sätze:** N73, N74, N75.

### Kleine Fragen

**P16 `split`.** `(split s t)` schneidet `s` überall, wo `t` steht, und wirft keinen Teil weg, auch keinen leeren (N71). So stimmt die Zahl der Spalten, wenn in einer Zeile eine leer ist, und für jeden Trenner ist `(join (split s t) t)` wieder `s`. Der Preis: Endet eine Datei mit einem Zeilenumbruch, ist der letzte Teil leer; man schreibt `(split (trim datei) "\n")`. Verglichen werden Codepunkte, wie bei `=` (Karte 5). Ein leerer Trenner schneidet nichts (N72); den Text in Zeichen zu zerlegen braucht kein Programm, und was ein Zeichen ist, entscheidet erst Karte 4.

| Programm | ergibt |
| --- | --- |
| `(split "Anna;12" ";")` | `["Anna" "12"]` |
| `(split "Anna;;12" ";")` | `["Anna" "" "12"]` |
| `(split "a\nb\n" "\n")`, `(split (trim "a\nb\n") "\n")` | `["a" "b" ""]`, `["a" "b"]` |
| `(split "foyer, bar" ", ")` | `["foyer" "bar"]` |
| `(split "aaa" "aa")` | `["" "a"]`: von links |
| `(split "Anna" ";")`, `(split "" ";")` | `["Anna"]`, `[""]` |
| `(split "Anna" "")` | `["Anna"]` |
| `(join (split "1,5" ",") ".")` | `"1.5"` |
| `(split "Anna" 1)`, `(split "Anna")` | `E-TYP-09`, `E-AUFRUF-01` |

**P17 Was eine Zahl ist.** Dasselbe wie im Text eines Programms ([[READ-06]]): Ziffern, höchstens ein Punkt dazwischen, höchstens ein Minus davor (N73, N74). Es gibt so nur eine Schreibweise für Zahlen, und `parse-float` liest jede endliche `Float` zurück, die `str` geschrieben hat (N13, N14). Leerraum an den Enden zählt nicht: Eine Datei von einem Windows-Rechner lässt an jeder Zeile ein U+000D stehen, das niemand sieht, und ein strenges `parse-int` machte daraus still eine 0. Eine Zahl, die nicht in ihren Typ passt, ist `(None)` (N75) und nicht die nächste Grenze; ein Unendlich kommt so nicht von außen herein.

| Programm | ergibt |
| --- | --- |
| `(parse-int "12")`, `(parse-int "-3")`, `(parse-int "007")` | `(Some 12)`, `(Some -3)`, `(Some 7)` |
| `(parse-int " 12\r")` | `(Some 12)` |
| `(parse-int "12.0")`, `(parse-int "1 000")`, `(parse-int "+5")`, `(parse-int "")` | jedes Mal `(None)` |
| `(parse-int "2147483648")` | `(None)`: zu groß |
| `(parse-float "0.5")`, `(parse-float "12")` | `(Some 0.5)`, `(Some 12.0)` |
| `(parse-float "1,5")`, `(parse-float ".5")`, `(parse-float "1e5")`, `(parse-float "NaN")` | jedes Mal `(None)` |
| `(parse-float (join (split "1,5" ",") "."))` | `(Some 1.5)` |
| `(parse-int 12)` | `E-TYP-09` |

Ein Messgerät kann `1.5e-3` oder `+12` schicken; das liest `parse-float` nicht. Ich lasse es weg, bis ein Programm es braucht: Wer es später erlaubt, macht aus einem `(None)` ein `(Some …)`.

**P18 Zahl der Stellen in `format`.** `{:.1}` schreibt eine `Float` mit einer Stelle hinter dem Punkt, wie in Rust (N76). Zwischen Punkt und Klammer steht genau eine Ziffer, 0 bis 9; mehr als neun Stellen trägt eine `Float` selten, und alle gibt `str`. Gerundet wird die `Float`, wie sie ist, bei Gleichstand zur geraden Ziffer, wie bei `round` ([[LIB-22]]) (N77). Eine gerundete Null trägt kein Minus (N79): Rust schreibt für -0.04 `-0.0`, und eine Anzeige, die um null zittert, wechselte dann ständig ihr Vorzeichen.

| Programm | ergibt |
| --- | --- |
| `(format "{:.1} s" 12.283334)` | `"12.3 s"` |
| `(format "{:.2}" 0.5)`, `(format "{:.0}" 3.7)` | `"0.50"`, `"4"` |
| `(format "{:.2}" 0.125)`, `(format "{:.0}" 2.5)` | `"0.12"`, `"2"`: Gleichstand, die gerade Ziffer |
| `(format "{:.1}" 99.96)` | `"100.0"` |
| `(format "{:.1}" -0.04)` | `"0.0"` |
| `(format "{}: {:.1} m" "Julia" 1.25)` | `"Julia: 1.2 m"` |
| `(format "{:.1}" 3)` | `"3.0"`: Das Literal ist dort eine `Float` ([[NUM-08]]) |
| `(let [n (count [1 2])] (format "{:.1}" n))`, `(format "{:.1}" "a")` | `E-TYP-09` |
| `(format "{:.10}" 0.5)`, `(format "{:.}" 0.5)`, `(format "{:1}" 0.5)` | `E-FORM-03` |
| `(format "{:.1}")` | `E-AUFRUF-01` |

**P19 `sort`, `reverse`, `drop`.** `sort` ist `sort-by` mit dem Element selbst als Schlüssel (N81), also aufsteigend, mit NaN am Ende und `E-TYP-12` ohne `Ord`. Absteigend schreibt man `(reverse (sort xs))`. `drop` ist das Gegenstück zu `take` ([[LIB-50]]) mit derselben Regel am Rand (N83): `(append (take xs n) (drop xs n))` ist für jedes `n` wieder `xs`.

| Programm | ergibt |
| --- | --- |
| `(sort [3 1 2])`, `(sort ["hof" "bar"])` | `[1 2 3]`, `["bar" "hof"]` |
| `(sort [(vec2 1.0 0.0)])` | `E-TYP-12` |
| `(reverse [1 2 3])`, `(reverse (list Int))` | `[3 2 1]`, `[]` |
| `(reverse (sort [3 1 2]))` | `[3 2 1]` |
| `(drop [1 2 3] 1)`, `(drop [1 2 3] 5)`, `(drop [1 2 3] -1)` | `[2 3]`, `[]`, `[1 2 3]` |
| `(reverse "Anna")`, `(drop "Anna" 1)` | `E-TYP-07`: ein String ist keine Liste, wie bei `take` |

**P20 `contains?`, `distinct`, `keys`, `values`.** `contains?` fragt eine Liste, ob ein gleiches Element darin steht (N84), `distinct` behält von gleichen Elementen das erste (N85). Beide brauchen `=` (N86). Das Fragezeichen tragen auch `ok?` und `ready?` in `ne-abschluss.md`. Eine Map fragt man mit `get`: `(contains? m k)` ist `E-TYP-07`, denn sie ist keine Sammlung (W1), und ob Schlüssel oder Werte gemeint sind, sähe man nicht. `keys` und `values` stehen in der Folge von `entries` (N87, N88), also in der, die Karte 3 festlegt.

| Programm | ergibt |
| --- | --- |
| `(contains? [1 2 3] 2)`, `(contains? (list Int) 2)` | wahr, falsch |
| `(contains? [1.0 2.0] 2)` | wahr: Die 2 ist dort eine `Float` |
| `(contains? ["foyer"] 1)` | `E-TYP-09` |
| `(contains? {"a" 1} "a")` | `E-TYP-07`, mit dem Vorschlag `(entries m)` (N37) |
| `(defrecord K (n Int)) (contains? [(K :n 1)] (K :n 1))` | `E-TYP-12`: `K` hat kein `=` |
| `(distinct ["rot" "blau" "rot"])` | `["rot" "blau"]` |
| `(distinct [0.0 -0.0])` | `[0.0]`: Beide sind gleich ([[NUM-17]]) |
| `(keys {"rot" 3 "blau" 2})`, `(values {"rot" 3 "blau" 2})` | `["rot" "blau"]`, `[3 2]` (Karte 3 A) |
| `(sum (values {"rot" 3 "blau" 2}))` | 5 |
| `(keys [1 2])` | `E-TYP-09`: eine Liste ist keine Map |

**Wer die Namen schon benutzt.** `18-klang` nennt sein Keyboard `keys`, `g08-statistik` bindet im `let` den Namen `sort`. Beides bleibt richtig: Was das Programm selbst benennt, verdeckt einen Namen der Bibliothek.

**Zusagen.** [[ZS-10]] hält auch hier: N74 rundet wie ein Literal ([[NUM-10]]), N77 sagt die Ziffern genau, und die Folge von `distinct`, `keys` und `values` steht im Satz. Nichts davon hat Zustand oder eine Wirkung, und keiner der Namen scheitert (N2 bis N4 gelten auch für sie). Was eine Liste oder einen String gibt, ist in einem GPU-Körper `E-GPU-04` wie in P1.

### Wortlaut der Sätze aus Nachtrag 1

Drei Sätze ersetzen ihren alten Wortlaut:

- N5: `pair`, `is-none`, `at`, `contains?` und die Instanzen, die `derive` schreibt, gehen auch in einem GPU-Körper.
- N9: In `muster` stehen `{{` und `}}` für `{` und `}`, und jede andere geschweifte Klammer, die nicht zu einem `{}` oder zu einem `{:.n}` mit genau einer Ziffer `n` gehört, ist `E-FORM-03`.
- N10: Stehen hinter einem `muster` ohne falsche Klammer nicht so viele Argumente, wie es Stellen `{}` und `{:.n}` hat, ist das `format` `E-AUFRUF-01`.

Neu sind:

- N71: `(split s t)` ist die Liste der Teile von `s` vor, zwischen und hinter den Stellen, an denen `t` in `s` steht, von links gesucht und ohne Überlappung, auch der leeren.
- N72: `(split s "")` ist die Liste, in der nur `s` steht.
- N73 (W7 A): `(parse-int s)` ist `(Some n)`, wenn `(trim s)` eine Zahl ohne Punkt nach [[READ-06]] ist und `n` ihr Wert, und sonst `(None)`.
- N74 (W7 A): `(parse-float s)` ist `(Some x)`, wenn `(trim s)` eine Zahl nach [[READ-06]] ist und `x` ihr Wert nach [[NUM-10]], und sonst `(None)`.
- N75 (W7 A): Liegt die Zahl außerhalb des Bereichs von `Int` oder von `Float`, geben `parse-int` und `parse-float` `(None)`.
- N76: Ein `{:.n}` in `muster`, mit einer Ziffer `n`, wird durch das nächste Argument ersetzt, eine `Float`, gerundet auf `n` Stellen hinter dem Punkt.
- N77: Gerundet wird dort der genaue Wert der `Float` zur nächsten Zahl mit so vielen Stellen und bei Gleichstand zu der mit gerader letzter Ziffer.
- N78: Mit `{:.0}` steht kein Punkt im Text.
- N79: Ist die gerundete Zahl null, steht kein Minus davor.
- N80: NaN und Unendlich stehen an einer Stelle `{:.n}` mit ihrem Text nach N15.
- N81: `(sort xs)` ist `(sort-by xs (fn [x] x))`.
- N82: `(reverse xs)` ist die Liste `xs` in umgekehrter Folge.
- N83: `(drop xs n)` ist die Liste `xs` ohne ihre ersten `n` Elemente, leer, wenn sie nicht mehr hat, und ganz, wenn `n` kleiner als 1 ist.
- N84: `(contains? xs x)` ist wahr, wenn ein Element der Liste `xs` gleich `x` ist, und sonst falsch.
- N85: `(distinct xs)` ist die Liste der Elemente von `xs`, vor denen kein gleiches steht, in ihrer Folge.
- N86: Hat der Typ der Elemente kein `=`, sind `contains?` und `distinct` `E-TYP-12`.
- N87: `(keys m)` ist die Liste der Schlüssel der Map `m`, in der Folge von `(entries m)`.
- N88: `(values m)` ist die Liste der Werte der Map `m`, in der Folge von `(entries m)`.

## Nachtrag 2, 22.12.2026, 18:27 UTC: deine Antworten

| Karte | Antwort | Uhrzeit (UTC) |
| --- | --- | --- |
| 1 Wie liest man die beiden Teile eines Paars, etwa Zone und Summe? | „A: p.first und p.second“ (empfohlen) | 18:02:23 |
| 2 Darf ein for-each ein Paar gleich in zwei Namen zerlegen? | „C: Überall, auch im let und fn“ (empfohlen war A) | 18:22:35 |
| 3 In welcher Reihenfolge stehen die Einträge einer Map? | „A: Wie zuerst vorgekommen“ (empfohlen) | 18:22:54 |
| 4 Was zählt in einem Text als ein Zeichen? | „A: Was man als eins sieht“ (empfohlen) | 18:25:18 |
| 5 Wann sind zwei Texte gleich, etwa „Süd“ mit zwei Schreibweisen des ü? | „A: Bei denselben Codepunkten“ (empfohlen) | 18:25:52 |
| 6 Darf eine Funktion auf der CPU die Punkte einer Kurve lesen? | „A: Ja, nur auf der GPU nicht“ (empfohlen) | 18:27:19 |

An fünf Karten hast du gewählt, was ich empfohlen habe; ihre Sätze gelten so, wie sie oben unter A stehen. Karte 2 ist die Ausnahme.

### Karte 2 C: Ein Paar zerlegen, überall, wo ein Name gebunden wird

Der Vektor aus zwei Namen steht jetzt auch im `let` und an den Parametern eines `fn`. Ein `defop` bleibt draußen: Seine Parameter tragen einen Typ, und die Karte nannte nur `let` und `fn`. Auch hinter `:index` steht weiter ein einzelner Name.

| Programm | ergibt |
| --- | --- |
| `(let [[k v] (pair "a" 1)] v)`, `(let [[_ v] (pair "a" 1)] v)` | 1 |
| `(fold 0 (entries {"a" 1 "b" 2}) (fn [s [k v]] (+ s v)))` | 3 |
| `(sort-by [(pair "bar" 2) (pair "hof" 1)] (fn [[z s]] s))` | die Paare `"hof"` 1 und `"bar"` 2 |
| `(let [f (fn [[a b]] a)] (f (pair 1 2)))` | 1 |
| `(let [[a b] (pair (+ (prev a 0) 1) 0)] a)`, Ticks 1 bis 3 | 1, 2, 3: Ein Name im Vektor hat eine Zelle wie jeder andere |
| `(let [[a b] (pair 1 a)] b)` | `E-KAUSAL-01`, ein Kreis wie bei `(let [x x] x)`: Beide Namen hängen am ganzen Paar |
| `(let [[a a] (pair 1 2)] a)`, `(let [a 1 [a b] (pair 2 3)] a)` | `E-NAME-02` |
| `(fold 0 (entries {"a" 1}) (fn [s [s v]] v))` | `E-NAME-02` |
| `(let [[a b] 1] a)`, `(let [[x y] (vec2 1.0 2.0)] x)` | `E-TYP-09`: kein Paar. Heute ist es `E-FORM-03` |
| `(let [[a b c] (pair 1 2)] a)`, `(let [[a [b c]] (pair 1 (pair 2 3))] a)` | `E-FORM-03`: genau zwei Teile, jeder ein Name oder `_` |
| `(defop f [[a b]] -> Int a)`, `(for-each [x [1 2] :index [a b]] x)` | `E-FORM-03`, wie heute |

**Was sich an entschiedenem Text ändert.** Auf der Karte stand, dass sich zwei entschiedene Sätze ändern. Beim Ausarbeiten ist es einer: [[LET-01]] sagt „einen Vektor aus Paaren von Name und Ausdruck“ und bekommt den neuen Wortlaut unten. [[FN-01]] („`fn` hat nur positionelle Parameter, ohne Typ.“) stimmt weiter, denn auch ein zerlegter Parameter steht an seinem Platz und trägt keinen Typ. [[LET-02]], [[LET-06]], [[FN-07]] und [[EACH-40]] gelten für die Namen im Vektor wörtlich mit.

**Im Korpus.** 31 Zeile 47 bleibt wie geschrieben. Für die Zeilen 49 und 50 gibt es damit zwei Schreibweisen, `(fn [p] (- p.second))` und `(fn [[zone s]] (- s))`; der Bau nimmt die erste, wie oben gesagt.

**Neuer Wortlaut:**

- N26: Im Binder eines `for-each`, im Vektor eines `let` und an der Stelle eines Parameters eines `fn` darf statt eines Namens ein Vektor aus zwei Teilen stehen, jeder ein Name oder `_`; der Wert dort ist dann ein Paar, und die Namen sind sein erster und sein zweiter Teil.
- N27: Ein anderer Vektor an einer dieser Stellen ist `E-FORM-03`.
- N28: Die Namen in einem solchen Vektor sind dort gebunden wie jeder andere Name des `for-each`, des `let` oder des `fn`.
- N89, an der Stelle von [[LET-01]]: Ein `let` hat die Gestalt `(let [name ausdruck …] körper)`: einen Vektor aus Paaren von Name und Ausdruck, danach einen Körper; statt eines Namens darf ein Vektor aus zwei Namen stehen, der ein Paar zerlegt.

## Nachtrag 3, 22.12.2026, 18:41 UTC: eine Karte zu W7

W7 bekommt nun doch eine Karte. Du hast um 18:37:48 „Mehr Karten“ geschrieben, und der Koordinator hat daraufhin um diese gebeten, weil A eine Ausnahme von einer entschiedenen Zeile ist. In Nachtrag 1 stand, dass kein Programm der Bühne die Antwort zeigt; für `g09-csv` stimmt das nicht ganz: Unter B hält es an, bis das Paket Fehler `Result` und `or-else` darüber bringt. Was jede Antwort aus den Programmen macht, steht in der Tabelle zu W7; dazu eine Zeile, wie sie in einer Besucherzählung aus einer Datei steht:

| Programm | A | B |
| --- | --- | --- |
| `(sum (for-each [t (split "12,,7" ",")] (or-else (parse-int t) 0)))` | 19: Die leere Spalte zählt als 0 | hält am Kasten `library` an, bis das Paket Fehler kommt; dann 19 |
| `(match (parse-int "zwölf") ((Some n) (str n)) ((None) "keine Zahl"))` | `"keine Zahl"` | ein Fehler: man schreibt `((Ok n) …)` und `((Err e) …)`, und `e` nennt den Grund |

Unter A bleiben N73 bis N75, wie sie stehen. Unter B heißt es in ihnen `(Ok n)` und `(Ok x)` statt `(Some n)` und `(Some x)` und `(Err …)` statt `(None)`; was in dem `Err` steht, entscheidet dann das Paket Fehler.

## Nachtrag 4, 22.12.2026, 18:42 UTC: deine Antwort zu W7

| Karte | Antwort | Uhrzeit (UTC) |
| --- | --- | --- |
| 7 Was gibt `parse-int`, wenn der Text keine Zahl ist? | „A: Option, also (Some 12) oder (None)“ (empfohlen) | 18:40:29 |

Damit gelten N73, N74 und N75, wie sie in Nachtrag 1 stehen, und die Zeile „Text von außen lesen | nein: `Result`“ aus `ne-abschluss.md` 6.2 gilt für `parse-int` und `parse-float` nicht. Die Überschrift von Nachtrag 3 nennt eine falsche Uhrzeit: Er wurde um 18:38 UTC geschrieben, vor der Karte.

## Nachtrag 5, 22.12.2026, 19:26 UTC: Zeichen eines Textes, eine Map ändern, führende Nullen

**Anlass.** Der Thread „Was Fuga noch nicht ausdrücken kann“ hat heute 99 Programme geschrieben und dabei Lücken gesucht. Du hast um 19:22:22 UTC auf der Karte „Sollen wir diese vier Lücken jetzt angehen?“ mit „Ja, alle vier“ geantwortet. Auf ihr stand: „Zeichen eines Textes, Ändern einer Map und Zahlen mit führenden Nullen kämen noch in PR 374 (Text und Daten), der gerade gebaut wird.“ Dass sie kommen, ist damit entschieden; wie sie heißen und was sie genau tun, schlägt dieser Nachtrag vor.

**Was sich am Dokument ändert.** Dazu kommen N90 bis N97 und P21 bis P23. N9 und N10 bekommen noch einmal einen neuen Wortlaut, weil `format` eine dritte Art Stelle bekommt. In „Nicht in diesem Paket“ fallen `lower` und „einen Eintrag in eine Map geben oder aus ihr nehmen“ weg; zwei Maps zu verbinden bleibt draußen, `fold` mit `put` tut es. Eine Karte gibt es zu einer Frage, der 8: wo ein Eintrag steht, dessen Wert man ändert.

### Was die Programme damit schreiben

Die Prüfziffer einer ISBN (`59-isbn`) musste bisher um jede Ziffer ein Leerzeichen setzen und den Text daran zerlegen. Jetzt:

```fuga
(defop gueltig [(isbn String)] -> Bool
  (let [ziffern (flatten (for-each [c (chars isbn)] (match (parse-int c) ((Some n) [n]) ((None) (list Int)))))]
    (and (= (count ziffern) 13)
         (= 0 (mod (sum (for-each [z ziffern :index i] (* z (if (= (mod i 2) 0) 1 3)))) 10)))))
(gueltig "978-3-16-148410-0")
```

Das ergibt wahr.

| Programm | heute von Hand | mit dem Nachtrag |
| --- | --- | --- |
| das letzte Zeichen (`d6-chars`) | `(last (split (str "\|" s) (str "\|" (drop-last-grapheme s))))` | `(last (chars s))` |
| `20-markdown`, eine Überschrift erkennen | `(and (not (= s "")) (= (or-else (first (split s a)) "x") ""))` | `(starts-with? s a)` |
| `d8-mapneu`, einen Eintrag setzen | sieben Zeilen mit `entries`, `filter`, `append` und `group-by` | `(put m "b" 2)` |
| `33-stundenplan`, eine Uhrzeit | `(str (if (< m 600) "0" "") (/ m 60) ":" (if (< (mod m 60) 10) "0" "") (mod m 60))` | `(format "{:02}:{:02}" (/ m 60) (mod m 60))` |

### Karte 8: Wo steht ein Eintrag, dessen Wert man ändert?

Karte 3 hat die Folge einer Map entschieden: „A: Wie zuerst vorgekommen“. Eine Map zu ändern gab es da noch nicht, und auf der Bühne sieht man den Unterschied. Eine Punktetafel zeigt je Spieler eine Zeile:

```fuga
(defop tafel [(m (Map String Int))] -> String
  (join (for-each [[name n] (entries m)] (format "{} {}" name n)) ", "))
(tafel (put {"Ben" 7 "Cem" 31} "Ben" 9))
```

**A (Empfehlung): Er bleibt an seinem Platz.** Die Zeile bleibt stehen, nur die Zahl wechselt. Ein neuer Schlüssel kommt ans Ende. So sagt es schon N32 für `{…}`: „gilt der letzte Wert am Platz des ersten“.

**B: Er rückt ans Ende.** Die Zeile springt nach unten, und die Tafel ordnet sich bei jedem Punkt um. Dafür steht immer hinten, was sich zuletzt geändert hat.

| Programm | A | B |
| --- | --- | --- |
| die Tafel oben | `"Ben 9, Cem 31"` | `"Cem 31, Ben 9"` |
| `(keys (put {"rot" 3 "blau" 2} "rot" 5))` | `["rot" "blau"]` | `["blau" "rot"]` |
| `(keys (put {"rot" 3 "blau" 2} "gelb" 1))` | `["rot" "blau" "gelb"]` | ebenso |
| `(keys (put (remove {"rot" 3 "blau" 2} "rot") "rot" 5))` | `["blau" "rot"]` | ebenso: Was entfernt war, ist neu |
| `(= (put {"rot" 3 "blau" 2} "rot" 3) {"rot" 3 "blau" 2})` | wahr | falsch: gleich sind zwei Maps nur in derselben Folge (N65) |

**Gegenposition.** Eine Liste der Gäste, die zuletzt etwas geschickt haben, bekommt man unter B geschenkt. Unter A schreibt man `(put (remove m k) k v)`, und es steht da, was gemeint ist. Umgekehrt käme man von B nicht nach A.

**Sätze:** N93; unter B heißt sein Ende „und `k` steht dann am Ende“.

### Kleine Fragen

**P21 Zeichen eines Textes.** `graphemes` ist schon vergeben: Es zählt die Zeichen (N19), und das Korpus benutzt es so. Die Liste heißt darum `chars`; so haben sie auch die Programme genannt, als es sie noch nicht gab. Ein Zeichen ist, was Karte 4 A sagt, das erweiterte Graphem-Cluster, und einen eigenen Typ bekommt es nicht: Jedes Element ist ein `String` (N90). Damit gilt für jeden Text, dass `(count (chars s))` gleich `(graphemes s)` ist und `(join (chars s) "")` wieder `s`. Das erste, das letzte und das n-te Zeichen geben `first`, `last` und `at`, ein Stück `take` und `drop`. `starts-with?` vergleicht Codepunkte wie `=` und `split` (Karte 5), und mit dem leeren Text beginnt jeder (N91). `lower` ist das Gegenstück zu `upper` (N16), ein Codepunkt nach dem anderen (N92); ein griechisches Σ am Ende eines Wortes wird deshalb σ und nicht ς.

| Programm | ergibt |
| --- | --- |
| `(chars "Fuga")`, `(chars "")` | `["F" "u" "g" "a"]`, `[]` |
| `(chars "Zoë")` mit einem ë aus zwei Codepunkten | drei Zeichen |
| `(last (chars "Fuga"))`, `(at (chars "Fuga") 1)` | `(Some "a")`, `(Some "u")` |
| `(join (reverse (chars "Fuga")) "")` | `"aguF"` |
| `(join (drop (chars "# Titel") 2) "")` | `"Titel"` |
| `(chars 12)` | `E-TYP-09` |
| `(starts-with? "# Titel" "# ")`, `(starts-with? "Anna" "an")` | wahr, falsch |
| `(starts-with? "Anna" "")`, `(starts-with? "" "A")` | wahr, falsch |
| `(starts-with? 12 "1")` | `E-TYP-09` |
| `(lower "Straße 5B")`, `(lower "ÖZGÜR")` | `"straße 5b"`, `"özgür"` |
| `(lower 1)` | `E-TYP-09` |

**P22 Eine Map ändern.** `put` setzt einen Eintrag, `remove` nimmt einen heraus, `from-entries` baut eine Map aus Paaren und ist damit die Umkehrung von `entries`. Wie überall in Fuga ändert sich dabei kein Wert: Heraus kommt eine neue Map. `put` ist das Gegenstück zu `get`; `set-at` bleibt den Listen. Einen Schlüssel, den es nicht gibt, zu entfernen, ist kein Versehen: Danach ist er nicht da, wie verlangt. `remove` warnt deshalb nicht, anders als `set-at` ohne Platz (N95). Kommt ein Schlüssel in den Paaren mehrmals vor, gilt dasselbe wie in `{…}` (N32): der letzte Wert am Platz des ersten, und die Runtime warnt (N97), denn sonst verschwände ein Wert still. Wer den letzten will, schreibt `fold` mit `put`, wer alle will, `group-by`.

| Programm | ergibt |
| --- | --- |
| `(get (put {"rot" 3} "rot" 5) "rot")`, `(get (put {"rot" 3} "blau" 2) "blau")` | `(Some 5)`, `(Some 2)` |
| `(keys (remove {"rot" 3 "blau" 2} "rot"))`, `(keys (remove {"rot" 3} "gelb"))` | `["blau"]`, `["rot"]` |
| `(values (from-entries [(pair "rot" 5) (pair "blau" 2)]))` | `[5 2]` |
| `(= (from-entries (entries m)) m)`, für jede Map `m` mit `=` | wahr |
| `(from-entries (filter (entries m) (fn [[k v]] (> v 2))))` | die Map mit den Einträgen über 2 |
| `(values (from-entries [(pair "a" 1) (pair "b" 2) (pair "a" 3)]))` | `[3 2]`, mit Warnung |
| `(fold {"a" 1 "b" 2} (entries {"b" 5 "c" 6}) (fn [m [k v]] (put m k v)))` | die Map mit `"a"` 1, `"b"` 5, `"c"` 6 |
| `(put {"a" 1.0} "a" 2)` | die Map mit `"a"` 2.0: Das Literal ist dort eine `Float` ([[NUM-08]]) |
| `(put {"a" 1} "a" "x")`, `(put {"a" 1} 1 1)`, `(remove {"a" 1} 1)` | `E-TYP-09` |
| `(put [1 2] 0 5)`, `(from-entries [1 2])` | `E-TYP-09`: eine Liste ist keine Map, ein `Int` kein Paar |
| `(from-entries [(pair 1.5 2)])` | `E-TYP-02`: Eine `Float` ist kein Schlüssel (N29) |

**P23 Führende Nullen.** `{:02}` schreibt ein `Int` mit wenigstens zwei Ziffern, wie es Python und Rust auch schreiben (N94). Die Programme haben es so hingeschrieben, ohne dass es das gab. Gezählt werden die Ziffern, nicht die Zeichen: -5 wird `-05`. Python und Rust zählen das Minus mit und schreiben `-5`; auf einer Anzeige wechselte dann bei jedem Vorzeichen die Zahl der Ziffern. Eine `Float` nimmt die Stelle nicht: Was dort die Ziffer zählt, die Stellen vor dem Punkt oder alle Zeichen, liest jeder anders, und eine Uhr zählt mit `Int`. Rechtsbündig mit Leerzeichen (`{:>3}`) kommt nicht: Das braucht eine Schrift mit gleich breiten Zeichen, und ein Programm auf der Bühne setzt Text mit `layout`.

| Programm | ergibt |
| --- | --- |
| `(format "{:02}:{:02}" 9 5)` | `"09:05"` |
| `(format "{:03}" 7)`, `(format "{:02}" 123)` | `"007"`, `"123"`: abgeschnitten wird nichts |
| `(format "{:02}" -5)`, `(format "{:02}" 0)` | `"-05"`, `"00"` |
| `(format "{:02}" 9.5)`, `(format "{:02}" "9")` | `E-TYP-09` |
| `(format "{:00}" 5)`, `(format "{:2}" 5)`, `(format "{:012}" 5)`, `(format "{:02.1}" 5.0)` | `E-FORM-03` |
| `(format "{:02}")` | `E-AUFRUF-01` |

**Zusagen.** [[ZS-10]] hält: Die Folge einer Map steht in N93 bis N97, und was `chars` trennt, sagt derselbe Anhang wie bei `graphemes`. Keiner der neuen Namen hat Zustand oder eine Wirkung, und keiner scheitert; N2 bis N4 gelten auch für sie. In einem GPU-Körper geht keiner, denn dort gibt es weder Strings noch Maps (P1).

### Wortlaut der Sätze aus Nachtrag 5

Zwei Sätze ersetzen ihren Wortlaut aus Nachtrag 1:

- N9: In `muster` stehen `{{` und `}}` für `{` und `}`, und jede andere geschweifte Klammer, die nicht zu einem `{}`, zu einem `{:.n}` mit genau einer Ziffer `n` oder zu einem `{:0n}` mit genau einer Ziffer `n` von 1 bis 9 gehört, ist `E-FORM-03`.
- N10: Stehen hinter einem `muster` ohne falsche Klammer nicht so viele Argumente, wie es Stellen `{}`, `{:.n}` und `{:0n}` hat, ist das `format` `E-AUFRUF-01`.

Neu sind:

- N90: `(chars s)` ist die Liste der erweiterten Graphem-Cluster von `s` nach Unicode Standard Annex 29 in ihrer Folge, jedes ein `String`.
- N91: `(starts-with? s t)` ist wahr, wenn `s` mit den Codepunkten von `t` beginnt, auch mit einem leeren `t`, und sonst falsch.
- N92: `(lower s)` ersetzt jeden Codepunkt von `s` durch seine volle Kleinschreibung nach Unicode, ohne Rücksicht auf eine Sprache und auf die Nachbarn.
- N93 (Karte 8 A): `(put m k v)` ist die Map `m` mit dem Wert `v` zum Schlüssel `k`, am Platz, den `k` in `m` hat, und sonst am Ende.
- N94: Ein `{:0n}` in `muster`, mit einer Ziffer `n` von 1 bis 9, wird durch das nächste Argument ersetzt, ein `Int`, mit so vielen Nullen vor seinen Ziffern, dass es wenigstens `n` sind.
- N95: `(remove m k)` ist die Map `m` ohne den Eintrag zum Schlüssel `k` und `m` selbst, wenn sie keinen hat.
- N96: `(from-entries ps)` ist die Map, die zu jedem Paar der Liste `ps` dessen ersten Teil als Schlüssel und dessen zweiten als Wert hält, in der Folge von `ps`.
- N97: Kommt in `ps` ein Schlüssel mehrmals vor, gilt in `(from-entries ps)` der letzte Wert am Platz des ersten, und die Runtime warnt.

## Nachtrag 6, 22.12.2026, 19:31 UTC: deine Antwort auf Karte 8

| Karte | Antwort | Uhrzeit (UTC) |
| --- | --- | --- |
| 8 Wo steht ein Eintrag einer Map, nachdem du seinen Wert geändert hast? | „A: Er bleibt an seinem Platz“ (empfohlen) | 19:31:23 |

Damit gilt N93, wie er in Nachtrag 5 steht.
