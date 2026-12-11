# Sammlungen: Fragen zum Entscheiden

Paket Sammlungen, [Issue #151](https://github.com/fugator/fugator/issues/151). Stand vor der ersten Karte: 11.12.2026, geprüft an `main` bei 610e1d2. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5). Der Text bis zur ersten Karte stammt aus dem Claude Doc „Sammlungen: Fragen zum Entscheiden“, Revision 14 vom 10.12.2026, mit den Änderungen, die vor der ersten Karte nötig waren: Einteilung, Antworten und Beispiele zu jeder Frage mit Karte, Beispiele zu jedem neuen Satz, der Stand von `main`.

## Worum es geht

**Umfang.** Das Paket fragt, was `kern.md` 4.5 (Zustand pro Element), 5.1 (Arten), 5.2 (`for-each`) und 5.3 (eingebaute Operatoren mit Delegate) offenlassen. Wo `kern.md` anders formuliert als `korpus/befunde.md`, gilt der Wortlaut dort (E2, E3, E8, E10, E11, W4). Dazu kommen die Nachträge aus NE 5.2b, NF Schritt 1 und 3 und ND. Was nur auf der GPU gilt (die Tabelle in kern 9.2, GPU-Pools, `neighbours`, Sammlungen im GPU-Körper), gehört zum Paket Raster und GPU, das auf diesem aufbaut.

**Stand.** Auf `main` bei 610e1d2 meldet `python model/spec.py check` „Result: ok“. Das Modell kennt noch keine Sammlung. Zu `(for-each [x (list 1 2 3)] (* x 2))` sagt `spec.py run` „not determined library: Form for-each“, zu `[1 2 3]` als Wert „not determined values: Klammer [“, und ebenso hält es an `fold`, `sum`, `iterate`, `append` und `range`. Von den 14 nummerierten Sätzen in 4.5, 5.2 und 5.3 hat noch keiner eine Regel (`spec.py sources`). Zum `for-each` stehen als `proposed` auf `main`: EFFECT-05 (Körper vom Typ `Unit`) und EFFECT-16 (Reihenfolge der Wirkungen) aus ADR-0041, LET-10 (vergebene Namen) aus ADR-0040 und PREV-08 (leerer Startwert) aus ADR-0036.

**So liest du es.** F1 bis F4 sind Wurzelfragen: Ihre Antwort trägt viele Regeln. Die kleinen Fragen P1 bis P13, die Folgerungen Z1 bis Z15 und der Wortlaut N1 bis N26 bekommen nur dann eine eigene Karte, wenn die Empfehlung entschiedenen Text ändert, verengt oder eine Ausnahme von ihm macht, wenn entschiedene Texte einander widersprechen, oder wenn das zweifelhaft ist (ADR-0047 Satz 1 und 2). Welche das sind, sagt der nächste Abschnitt, „Einteilung“: zwanzig Karten, je eine Frage. Zu jeder Frage mit Karte stehen hier die Antworten mit Beispielen und ihrem Ergebnis unter jeder Antwort. Was keine Karte bekommt, entscheidest du mit dem Merge des Pull Requests dieses Pakets; die Entscheidung und „For Johannes“ nennen dann jeden dieser Punkte einzeln mit den Regeln, in die er eingeht (ADR-0047 Satz 4). Weil das Modell an jedem `for-each` anhält, habe ich die Werte von Hand aus den Sätzen gerechnet; nur die Summen in P7 rechnet `spec.py` schon. Was ich lese, ohne dass ein Satz es sagt, heißt „Lesart“.

**Zusagen.** Jede empfohlene Antwort hängt nur an dem, was im Tick feststeht: an den Elementen, ihrer Reihenfolge, ihren Schlüsseln und Positionen. Damit hält ZS-10 (Noch einmal gleich), und P7 legt fest, was ZS-10 für `sum` und `mean` auf das Bit braucht. ZS-19 (Nie im selben Tick) berührt das Paket nicht. Die fünf Gesetze ZS-20 bis ZS-24 (ADR-0049, `proposed`) sprechen über `every-when`, `reset-when`, einen Namen für den ganzen Ausdruck, `if` und `prev`; das Paket ändert keine dieser Formen. Ob sie auch über Programme mit `for-each` halten, zeigt der Bau, sobald das Modell `for-each` rechnet. Keine Antwort ändert eine versiegelte Entscheidung. Wo eine Antwort Programme des Korpus zum Fehler macht, führt die Entscheidung sie nach ADR-0037 als erwartete Befunde; das geht auf `main` schon (F12 bei ADR-0039). ADR-0036 (Werte und Typen), ADR-0040 (Namen) und ADR-0042 (Reinheit), auf die sich das Paket stützt, sind entschieden; die Records von ADR-0036 und ADR-0040 sind auf `main`, der von ADR-0042 ist PR 128.

## Einteilung: welche Punkte eine Karte bekommen

Eine eigene Karte bekommen die Wurzelfragen und die Konflikte: Punkte, an denen entschiedene Texte einander widersprechen, ohne dass entschiedener Text sagt, welcher gilt, oder an denen die Empfehlung entschiedenen Text ändert, verengt oder eine Ausnahme von ihm macht. Im Zweifel bekommt ein Punkt eine Karte, ebenso, wenn du es verlangst (ADR-0047 Satz 1 und 2). Bevor die erste Karte kam, hat ein Review mit frischem Kontext jeden Punkt gegen den entschiedenen Text gehalten (siehe „Belege“). Die Karten kommen in der Reihenfolge der Tabelle, eine nach der anderen; was zusammengehört, folgt aufeinander. Das Review fand P6, P10 und Z2 zweifelhaft und P4 nach dem Wortlaut der Befunde anders gelagert, als die erste Fassung der Einteilung sagte; so stehen sie jetzt hier.

| Karte | Punkt | Art | entschiedener Text, den er berührt |
| --- | --- | --- | --- |
| 1 | F1 Art des Ergebnisses eines `for-each` | Wurzel: trägt N1, N2, P4, die Zeile Events in P11 und Z7 | kern 5.2 Nr. 1 nennt die Art nur über Pool und `Seq` (Nr. 4 und 5) |
| 2 | N2 `merge` über Events jeder Herkunft | Konflikt: erweitert, was `merge` nimmt | kern 5.1 und E2: „`merge` führt Ports in dieser Ordnung zusammen“ |
| 3 | P4 Pool oder Events neben einer zweiten Sammlung | Zweifel: Die Empfehlung folgt E2 und W4 Regel 5, die nach der Vorrede von kern gelten; ob „Listen“ dort Events ausschließt, sagt kein Satz. | kern 5.2 Nr. 2: „Mehrere Sammlungen laufen bis zur kürzesten Länge.“ E2: „mehrere Listen mit kürzester Länge“; W4 Regel 5: „Ohne `:wrap` bleibt es bei der kürzesten Länge. Gilt für Listen und `Seq` auf der CPU; über Pools bleibt E11.“ |
| 4 | F2 doppelte Schlüssel | Wurzel: trägt N3, Z6 und die Folgen für `(entered?)`; verengt unter A kern 4.5 Nr. 2 | kern 4.5 Nr. 3: „Bei doppelten Schlüsseln bekommt das erste Element den Zustand, dazu ein Fehlerstatus“; Nr. 2: „Zustand im Element-Körper lebt, solange der Schlüssel bei einer Aktivierung des `for-each` vorkommt“ |
| 5 | N3 der Rang bei `new-id` und beim Swap | Konflikt: ändert, was E8 gibt | E8: „`(new-id salz…)` aus Session, logischer Island, Aufrufstelle samt Element-Schlüssel, Tick und Salz“ |
| 6 | P5 Enum als Schlüssel | Konflikt: verengt kern 4.5 Nr. 3 | kern 4.5 Nr. 3: „Schlüssel sind Ganzzahl, String, `Id` oder Enum.“ E3: „Schlüssel: Ganzzahl, String, ID, Enum.“ |
| 7 | P6 was hinter `:key` stehen darf | Zweifel: ob „rein“ kern 5.2 Nr. 2 verengt | kern 5.2 Nr. 2: „Angaben: `:index i`, `:key ausdruck`, `:wrap true`.“ kern 9.1 nennt `:key` nicht. |
| 8 | Z2 die Warnung ohne `:key` | Zweifel: ob „wechselnde Länge“ als „beim Übersetzen nicht fest“ den Satz verengt | kern 4.5 Nr. 3 und E3: „Ohne `:key` gilt der Index, mit Warnung bei wechselnder Länge“ |
| 9 | Z5 jeder Zustand über Events | Zweifel: E3 nennt `prev`, kern 4.5 Nr. 4 „Zustand“ | E3: „`prev` im `for-each` über `(Events T)` ist ein Fehler.“ kern 4.5 Nr. 4: „Zustand im Körper eines `for-each` über Events ist ein Fehler“; die Vorrede von kern: „bei Abweichung gilt er“ |
| 10 | F3 `Seq` als Typ | Wurzel: trägt N4, P13 und Z10 | kern 5.1 führt `Seq` als eigene Art; E11 |
| 11 | P13 `:key` über einer `Seq` | Konflikt: verengt kern 5.2 Nr. 2 | kern 5.2 Nr. 2: „Angaben: `:index i`, `:key ausdruck`, `:wrap true`.“ Nur Nr. 4 nimmt den Pool aus; Nr. 5: „Zustand im Körper hängt am Index“ |
| 12 | F4 `append` | Wurzel: trägt N5, N6, P12, Z9 und vier erwartete Befunde | E11: „`append` (Liste, `Seq` oder Pool) füllt den niedrigsten freien Platz zuerst“ |
| 13 | P3 `:key` und zwei Pools am CPU-Pool | Konflikt: E11 gegen E3 und kern 9.2 | E11: „kein `:key`“, „Kein `for-each` über zwei Pools“; E3: „GPU: … kein `:key`“; kern 9.2, Ausweg zu `E-GPU-01`: „Platz und Generation, oder `:domain :cpu`“ |
| 14 | P8 was ein Pool trägt | Konflikt: weitet kern 5.1 und E11 | E11 und kern 5.1: „Records fester Größe“ |
| 15 | P1 Teil 1 `iterate-until` an `:max` ohne Warnung | Konflikt: Ausnahme von NE 5.2b Folge 1 | NE 5.2b Folge 1: „ist eine Grenze erreicht und das Ergebnis festgelegt, ist es eine Warnung zur Laufzeit, und das Programm rechnet weiter.“ |
| 16 | P1 Teil 3 Schrittzahl unter null | Zweifel: Ob das eine Grenze im Sinn von Folge 1 ist, sagt kein Text. | NE 5.2b Folge 1, wie oben |
| 17 | P1 Teil 4 `:max` an `iterate` auf der CPU | Zweifel: Ob E10 nur für Shader und Raster spricht, sagt kein Text. | E10: „Schrittzahl darf ein CPU-Wert sein; ist sie kein Literal, ist `:max` Pflicht.“ |
| 18 | P2 Index für den Schritt-Delegate von `iterate-until` und `iterate-all` | Zweifel: ob das kern 5.3 Nr. 1 erweitert | kern 5.3 Nr. 1 und E2: „`iterate` (mit Index)“, bei `iterate-until` kein Index; E10 nennt `iterate-all` „wie `iterate`“ |
| 19 | P10 die Reihenfolge der Argumente von `fold` | Zweifel: Der einzige entschiedene Text, der `fold` schreibt, setzt die Sammlung vorn. | `nf-abschluss.md` Zeilen 429 und 477: `(fold xs 0.0 f)` |
| 20 | P11 Operatoren über mehrere Arten | Konflikt: kern 5 und E11 gegen K1 Regel 4 | K1 Regel 4: „Ein Name hat eine Signatur; Überladung nach Typ geht nur über Interfaces.“ |

Ohne Karte bleiben die Punkte, bei denen die Prüfung keinen entschiedenen Text fand, den sie ändern oder verengen, und keinen Widerspruch. Du entscheidest sie mit dem Merge; die Entscheidung und „For Johannes“ nennen jeden einzeln mit den Regeln, in die er eingeht (ADR-0047 Satz 4):

- P1 Teil 2 (`iterate` über `:max` hinaus mit Warnung): folgt NE 5.2b Folge 1.
- P1 Teil 5 (`(range n)` ist 0 bis n − 1): E11 nennt nur die Quelle `(range n)`.
- P7 (der Baum): E2 verlangt eine feste Reihenfolge im Baum und nennt keine.
- P9 (`[a b c]` als Liste): READ-01 liest die Klammer; was sie als Wert bedeutet, sagt kein Satz.
- P12 (`:overflow :ring`): E11 nennt die Angabe nur.
- Z1, Z3, Z4 und Z6 bis Z15: Sie folgen aus entschiedenem Text oder sind die einzige Lesart, die ich finde. Bei Z15 sagt die Vorrede von kern, welcher Text gilt, wo kern und die Befunde verschieden lauten.
- Der Wortlaut N1 und N4 bis N26: Er sagt, was die Antworten sagen, zu denen er gehört.

## Was schon gilt

Diese Sätze sind entschieden; das Paket fragt nur, was sie offenlassen. Die Spalte rechts nennt den Fall im Fehlerkorpus, wo es einen gibt.

| Was gilt | Quelle | Fall |
| --- | --- | --- |
| `for-each` ist die einzige Form pro Element; das Ergebnis ist der Wert des Körpers pro Element | kern 5.2 Nr. 1, E2 |  |
| Hat der Körper den Typ `Unit`, hat der `for-each` den Typ `Unit`; seine Wirkungen folgen der Reihenfolge der Elemente | ADR-0041 N2 und P5, als EFFECT-05 und EFFECT-16 auf `main` |  |
| Zustand pro Element: die Liste im `prev` (überall) oder Zustand im Element-Körper; dieser lebt, solange der Schlüssel bei einer Aktivierung des `for-each` vorkommt | E3, kern 4.5 Nr. 1 und 2 |  |
| Schlüssel sind Ganzzahl, String, `Id` oder Enum; ohne `:key` gilt der Index, mit Warnung bei wechselnder Länge | E3, kern 4.5 Nr. 3 | F15 `E-TYP-02`, W02 `W-ZUSTAND-02` |
| Bei doppelten Schlüsseln bekommt das erste Element den Zustand; die Runtime warnt, das Programm rechnet weiter | E3, kern 4.5 Nr. 3, NE 5.2b Folge 1 |  |
| `:key` ohne Zustand im Körper gibt einen Hinweis, außer im Körper bleibt etwas je Element stehen | kern 4.5 Nr. 3, Nachtrag NF Schritt 3 | W05 `W-HINWEIS-01` |
| Ein `prev` im `for-each` über Events ist ein Fehler; kern 4.5 Nr. 4 sagt „Zustand“ | E3, kern 4.5 Nr. 4 | F08 `E-ZUSTAND-01` |
| Derselbe Operator mit Zustand in mehreren Zweigen sind mehrere Instanzen; `check` warnt | kern 4.5 Nr. 5 | W01 `W-ZUSTAND-01` |
| Mehrere Sammlungen laufen bis zur kürzesten Länge; mit `:wrap true` bestimmt die erste die Länge (Listen und `Seq` auf der CPU); `:index` und `:key` beziehen sich auf die erste; `check` gibt Hinweise bei bekannten, verschiedenen Längen und bei `:wrap` an nur einer Sammlung | kern 5.2 Nr. 2, W4 Regel 5 und 6 |  |
| Wer eine Sammlung übergibt, wo ein Element erwartet wird, bekommt einen Fehler mit dem Vorschlag `for-each` | kern 5.2 Nr. 3, W4 Regel 4 | noch keiner; kern 10.4 vermerkt ihn |
| Pool: feste Plätze, belegt oder leer, Identität Platz plus Generation, Reihenfolge ist Platzordnung; `for-each` über belegte Plätze mit gleicher Belegung, kein `:key`, nie über zwei Pools; `filter` leert Plätze; `append` füllt den niedrigsten freien Platz; `fold` nur auf der CPU | kern 5.2 Nr. 4, 5.3 Nr. 4, E11 | F14, F58, F59 (GPU) |
| `Seq`: begrenzt, nicht gespeichert; `for-each` und `filter` darüber liefern wieder eine `Seq`, `fold` und Aggregate verbrauchen sie; zur Liste wird sie, wo gespeichert wird | kern 5.1, 5.2 Nr. 5, E11 | F18 `E-GPU-04` (GPU) |
| Die Delegates von `filter`, `fold`, `iterate`, `iterate-until` und `iterate-all` sind rein; ein `for-each` ohne Zustand im Körper ist rein | kern 5.3 Nr. 1, 9.1, ADR-0042 Z1 |  |
| `iterate-until` prüft zuerst, `:max` ist Pflicht; `iterate-all` liefert alle Stufen samt Startwert | kern 5.3 Nr. 1, E2, E10 | F10 `E-SCHLEIFE-01` |
| Im Shader und über Raster ist `:max` Pflicht, wo die Schrittzahl kein Literal ist | kern 6.3 Nr. 2, E10 | F52 `E-SCHLEIFE-02` (GPU) |
| Aggregate `sum`, `mean`, `count`, `any`, `all`, `min-of`, `max-of` nehmen genau eine Sammlung und keinen Delegate, mit fester Reihenfolge im Baum; `:else` ist Pflicht bei `mean`, `min-of`, `max-of` | kern 5.3 Nr. 3, E2, E9 Regel 16, E11 | F62 `E-SAMMLUNG-01` |
| `:else` an einem Aggregat fängt nichts; es gilt für leere und fehlende Daten | NE 5.2b Regel 7 |  |
| Fehlt die Sammlung, läuft kein Element, und alle bleiben bestehen; fehlt das Ergebnis des Körpers für ein Element, fehlt das Ergebnis des `for-each`; fehlt ein Durchlauf eines `fold`, fehlt der `fold` | NE 5.2b Regel 4 |  |
| Ein leerer Startwert braucht seinen Typ, wie `(list Stroke)`; `_` als Binder eines `for-each` bindet nichts | ADR-0036 F2 (als PREV-08 auf `main`) und P6 (entschieden, noch ohne Regel) | F05 `E-TYP-01` |
| Ein Binder heißt nicht wie eine der 17 Kernformen | ADR-0040 N1, als LET-10 auf `main` |  |

Welche dieser Sätze wortgleich Regeln werden, steht unter den Folgerungen.

## Wurzelfragen

Vier Fragen tragen den Rest. F1 sagt, was ein `for-each` liefert; F2, was ein doppelter Schlüssel kostet; F3, ob `Seq` ein Typ ist; F4, was `append` nimmt. Sie hängen kaum aneinander: Unter jeder Antwort auf eine bleiben die anderen offen.

| Nr | Frage | Empfehlung | hängt an |
| --- | --- | --- | --- |
| F1 | Welche Art hat das Ergebnis eines `for-each`, vor allem über Events? | A: die Art der ersten Sammlung; über Events wieder Events an denselben Positionen | `01-julia`, `15-strich-leben`, `projekt/welt` |
| F2 | Was bekommen weitere Elemente mit demselben Schlüssel? | A: je einen eigenen Zustand nach ihrem Rang unter den Gleichen | kern 4.5 Nr. 3, NE 5.2b Folge 1 |
| F3 | Ist `Seq` ein eigener Typ? | A: nein; für den Typ ist sie eine Liste, „nicht gespeichert“ wird abgeleitet | kern 5.1, E11, ADR-0036 F1 |
| F4 | Hängt `append` ein Element an oder eine Sammlung? | A: eine Sammlung, weil die Klammer in E11 nennt, was angehängt wird; ein Element als `(list x)` | E11, K1 Regel 4, fünf Aufrufe im Korpus |

### F1 Welche Art hat das Ergebnis eines `for-each`?

**Empfehlung A:** Das Ergebnis hat die Art der ersten Sammlung. Über Events entstehen wieder Events, jedes an der Position seines Elements in der Tick-Ordnung.

**Warum es offen ist.** kern 5.2 Nr. 1 sagt: „Das Ergebnis ist der Wert des Körpers pro Element (E2).“ Welche Art dieses Ergebnis hat, steht nur für zwei Fälle da: über einen Pool „Ergebnis mit gleicher Belegung“ (Nr. 4), über eine `Seq` „entsteht wieder eine `Seq`“ (Nr. 5). Ist der Körper `Unit`, ist der `for-each` `Unit` (ADR-0041, N2). Für Listen und Events fehlt der Satz. Events „leben einen Tick, mit Position in der Tick-Ordnung; `merge` führt Ports in dieser Ordnung zusammen“ (kern 5.1, E2). Drei Programme rechnen damit, dass ein `for-each` über Events wieder etwas ist, das `merge` in dieser Ordnung zusammenführt: `01-julia`, `15-strich-leben` und `projekt/welt`. Der Kommentar in `01` sagt, was gemeint ist: „Stift und Kommandos in der Zustellordnung des Ticks, dann ein fold.“

```
(let [input   (merge (for-each [e pen] (FromPen e))
                     (for-each [c cmd] (FromCmd c)))
      strokes (fold (prev strokes (list Stroke)) input
                (fn [acc in]
                  (match in
                    ((FromPen (Committed s)) (append acc (Stroke :id s.id …)))
                    ((FromCmd (Clear))       (list Stroke))
                    …)))]
  …)
```

In der Zeile mit `append` hängt `01-julia` ein einzelnes Element an (Zeile 44). Unter F4 A heißt sie `(append acc (list (Stroke :id s.id …)))`; für F1 ändert das nichts.

**Antworten.**

- **A** Die erste Sammlung bestimmt die Art: Aus einer Liste wird eine Liste, aus Events werden Events an denselben Positionen, Pool und `Seq` wie entschieden. Es ist dieselbe Regel wie für `:index` und `:key`, die sich auf die erste Sammlung beziehen (Nr. 2).
- **B** Über Events entsteht eine Liste in Tick-Ordnung. Danach sind die Positionen weg; `merge` müsste Listen nehmen und könnte sie nur hintereinanderhängen.
- **C** Ein `for-each` über Events, dessen Körper nicht `Unit` ist, ist ein Fehler; umformen heißt dann `fold`. Die drei Programme bekommen einen Fehler.

**Beispiele.** Die Island `world` aus `01-julia` bekommt in einem Tick, in dieser Ordnung: einen fertigen Strich P1 vom Stift, das Kommando `(Clear)`, einen fertigen Strich P2 vom Stift. Die Leinwand war leer.

| Antwort | `input` | `strokes` am Ende des Ticks |
| --- | --- | --- |
| A | Events: `(FromPen (Committed P1))`, `(FromCmd (Clear))`, `(FromPen (Committed P2))` | ein Strich, P2 |
| B | zwei Listen, `[(FromPen …P1) (FromPen …P2)]` und `[(FromCmd (Clear))]`; was `merge` damit tut, sagt kein Satz. Hängt es sie in der Reihenfolge der Argumente hintereinander, kommt `(Clear)` zuletzt | leer |
| C | Fehler am ersten `for-each` | – |

Über Events mit zwei Noten der Stärke 0.5 und 0.25 ergibt `(sum (for-each [n noten] n.vel))` unter A und B 0.75, unter C einen Fehler. Mit Zustand im Körper, wie `(sum (for-each [n noten :key n.note] (smooth n.vel 0.1)))` in F08, bleibt es unter jeder Antwort `E-ZUSTAND-01`.

**Gründe für A.**

- Ein Satz für alle Arten, und er stimmt mit den beiden entschiedenen Fällen überein.
- Was `01-julia` will, geht ohne Umweg: jede Quelle in einen gemeinsamen Typ, dann `merge` in Tick-Ordnung, dann ein `fold`. Vor dem Umformen zusammenführen geht nicht, weil `pen` und `cmd` verschiedene Typen tragen.
- Das Ergebnis lebt wie seine Elemente einen Tick. Wer daraus eine Liste will, sagt es: mit `fold` wie `01-julia` oder mit `(gather c events)` aus der Bibliothek, der „Liste aller Events seit dem letzten `c`“ (E14). Unter B wäre es eine Liste, die ohne beides in einem `prev` landen kann.

**Gegenposition.** B ist für den Typ einfacher: Was aus einem `for-each` kommt, ist außer bei Pool und `Seq` immer eine Liste, und `merge` bleibt ein Operator nur für Ports. Wer zwei Quellen in Tick-Ordnung zusammenführen will, bräuchte dann einen eigenen Operator, der beim Zusammenführen umformt.

**Folgen unter A (die du nicht genannt hast).**

1. `filter` über Events liefert Events an den Positionen der Elemente, die bleiben (P11).
2. `merge` nimmt dann Events jeder Herkunft, nicht nur Ports, wie kern 5.1 sie nennt. Stehen zwei Events an derselben Position, etwa aus zwei `for-each` über denselben Port, kommt zuerst das aus dem früheren Argument. Das ändert, was kern 5.1 sagt, und bekommt eine eigene Karte (N2, gleich unten).
3. Ob ein Pool oder Events neben einer zweiten Sammlung im selben `for-each` stehen dürfen, fragt P4.
4. Ist der Körper `Unit`, bleibt es bei ADR-0041: Der `for-each` hat den Typ `Unit` (EFFECT-05), und seine Wirkungen folgen der Tick-Ordnung (EFFECT-16).
5. Ein `for-each` über eine Map bleibt offen; ihre Reihenfolge legt NM fest (siehe „Nicht in diesem Paket“).

#### N2 `merge` über Events jeder Herkunft (eigene Karte)

Gilt nur, wenn du F1 mit A beantwortest. kern 5.1 sagt nach E2: „`merge` führt Ports in dieser Ordnung zusammen“. Unter F1 A sind auch die Ergebnisse eines `for-each` oder `filter` über einen Port Events; ob `merge` sie nimmt, sagt kein Satz, und `01-julia`, `15-strich-leben` und `projekt/welt` rechnen damit.

**Antworten.**

- **A** (Empfehlung) `merge` führt Events jeder Herkunft in der Tick-Ordnung zusammen; stehen zwei an derselben Position, kommt zuerst das aus dem früheren Argument.
- **B** `merge` nimmt nur Ports, wie kern 5.1 es sagt. Wer die Events aus zwei `for-each` zusammen verarbeiten will, faltet jede Quelle für sich, und ihre Reihenfolge zueinander ist verloren.

**Beispiele.** Am Port `p` kommen in einem Tick zwei Events, e1 und e2. `A` und `B` sind die Fälle eines Enum.

| Programm | A | B |
| --- | --- | --- |
| `(merge (for-each [e p] (A e)) (for-each [e p] (B e)))` | `(A e1)`, `(B e1)`, `(A e2)`, `(B e2)` | Fehler am `merge`, weil ein Argument kein Port ist; der Code kommt mit den Signaturen |
| `input` in `01-julia`, wie unter F1 | Events in Tick-Ordnung; am Ende des Ticks ein Strich, P2 | Fehler am `merge` |
| `(merge pen-a pen-b)` mit zwei Ports | wie entschieden, in Tick-Ordnung | wie A |

### F2 Was bekommen weitere Elemente mit demselben Schlüssel?

**Empfehlung A:** Jedes weitere Element mit demselben Schlüssel hat einen eigenen Zustand nach seinem Rang unter den Gleichen: das erste den des Schlüssels, wie entschieden, das zweite den des zweiten mit diesem Schlüssel, und so fort. Die Warnung zur Laufzeit bleibt.

**Warum es offen ist.** kern 4.5 Nr. 3: „Bei doppelten Schlüsseln bekommt das erste Element den Zustand, dazu ein Fehlerstatus (Nachtrag vom 02.12.2026, NE: eine Warnung zur Laufzeit; das Programm rechnet weiter).“ Was die anderen Elemente rechnen, sagt kein Satz. Weil das Programm weiterrechnet, braucht jedes einen Wert, und wenn der Körper sendet, eine Antwort darauf, wie oft. Unter A endet der Zustand des zweiten Gleichen, sobald es nur noch ein Element mit dem Schlüssel gibt, obwohl der Schlüssel noch vorkommt; das verengt kern 4.5 Nr. 2 („Zustand im Element-Körper lebt, solange der Schlüssel bei einer Aktivierung des `for-each` vorkommt“) für doppelte Schlüssel.

**Antworten.**

- **A** Eigener Zustand nach dem Rang unter den Gleichen; er bleibt, solange es so viele Gleiche gibt.
- **B** Frischer Zustand in jedem Tick: Startwerte, `(entered?)` wahr; am Ende des Ticks verfällt er. Nur das erste Element hat Zustand, der bleibt.
- **C** Weitere Elemente fallen aus dem Ergebnis; ihr Körper läuft nicht.

**Beispiele.** `strokes` hat in jedem Tick drei Striche mit den Ids 1, 2 und 2.

```
(for-each [s strokes :key s.id]
  (let [n (+ (prev n 0) 1)] n))
```

| Antwort | Tick 1 | Tick 2 | Tick 3 |
| --- | --- | --- | --- |
| A | `[1 1 1]` | `[2 2 2]` | `[3 3 3]` |
| B | `[1 1 1]` | `[2 2 1]` | `[3 3 1]` |
| C | `[1 1]` | `[2 2]` | `[3 3]` |

In jedem Tick warnt die Runtime, dass Schlüssel 2 doppelt ist. Mit einer Wirkung, wie in `15-strich-leben`:

```
(for-each [s strokes :key s.id]
  (let [ph s.phase]
    (when (and (is ph Dry) (not (is (prev ph (Wet)) Dry)))
      (send (Dried s.id) -> notes))))
```

Strich 2 steht zweimal in der Liste und wird in Tick 10 trocken.

| Antwort | was `notes` bekommt |
| --- | --- |
| A | zweimal `(Dried 2)` in Tick 10, danach nichts |
| B | in Tick 10 zweimal `(Dried 2)`, danach in jedem Tick einmal, weil das zweite Element in jedem Tick frisch beginnt und sein `prev` `(Wet)` liefert: bei `:tick 120` 120 Nachrichten in der Sekunde |
| C | einmal `(Dried 2)` in Tick 10 |

Verschwindet das erste der beiden, bekommt unter A und B das verbleibende den Zustand des ersten: Der Rang zählt, nicht welches Element es war.

**Gründe für A.**

- Kein Element verschwindet, und keines sendet in jedem Tick neu. Ein doppelter Schlüssel ändert nur, wem bei einer Umstellung welcher Zustand gehört.
- `new-id` hängt an der „Aufrufstelle samt Element-Schlüssel“ (E8). Zählt der Rang zum Schlüssel, bekommen zwei Gleiche verschiedene Ids; unter B bekämen sie im selben Tick dieselbe.
- Es ist dieselbe Regel wie ohne `:key`, nur innerhalb der Gleichen: Dort hängt der Zustand am Index, hier am Rang.

**Gegenposition.** B nimmt den Satz am wörtlichsten: Nur das erste Element hat Zustand, der bleibt, und dass die anderen in jedem Tick neu beginnen, macht den Fehler sichtbar. C hält das Ergebnis frei von Elementen mit unklarem Zustand, nimmt aber Elemente aus Bild und Liste.

**Folgen unter A (die du nicht genannt hast).**

1. Der Rang zählt überall mit, wo ein Satz den Element-Schlüssel nennt: bei `new-id` (E8) und beim Swap, der Elemente nach ihrem Schlüssel zuordnet (ND). Das ändert, was E8 gibt, und bekommt eine eigene Karte (N3, gleich unten).
2. `(entered?)` ist für ein zweites Element mit demselben Schlüssel wahr in dem Tick, in dem es dazukommt (kern 4.4 Nr. 2).

#### N3 Der Rang bei `new-id` und beim Swap (eigene Karte)

Gilt nur, wenn du F2 mit A beantwortest. E8 bildet `(new-id salz…)` „aus Session, logischer Island, Aufrufstelle samt Element-Schlüssel, Tick und Salz“; zwei Elemente mit demselben Schlüssel bekämen danach im selben Tick dieselbe Id. Unter F2 A hat jedes von ihnen einen eigenen Zustand; zählt der Rang auch hier, ändert das, was E8 gibt.

**Antworten.**

- **A** (Empfehlung) Der Rang zählt überall, wo ein Satz den Element-Schlüssel nennt: `new-id` gibt zwei Gleichen verschiedene Ids, und beim Swap bekommt das zweite Element mit einem Schlüssel, was das zweite vorher hatte.
- **B** Der Rang zählt nur für den Zustand im Körper. `new-id` hängt am Schlüssel allein, wie E8 es sagt; was ein Swap mit zwei Gleichen tut, bleibt bei ND.

**Beispiele.** `strokes` hat in jedem Tick drei Striche mit den Ids 1, 2 und 2.

| Programm | A | B |
| --- | --- | --- |
| `(for-each [s strokes :key s.id] (let [id (prev id (new-id "strich"))] id))`: eine Id je Element, beim Entstehen gebildet | drei verschiedene Ids | zwei verschiedene: Das zweite und das dritte Element bekommen dieselbe |
| der Zähler aus F2; nach Tick 3 ein Swap, der den Körper zu `(let [n (+ (prev n 0) 1)] (* 10 n))` ändert und `:key` lässt | Tick 4: `[40 40 40]` | Tick 4: Strich 1 gibt 40; was die beiden mit der Id 2 bekommen, sagt ND |

### F3 Ist `Seq` ein eigener Typ?

**Empfehlung A:** Nein. Für den Typ ist eine `Seq` eine Liste: `(range 4)` hat den Typ `(List Int)`. „Begrenzt und nicht gespeichert“ ist eine Eigenschaft, die der Compiler ableitet, wie „klein“ (kern 9.4), und sie zählt dort, wo E11 sie braucht.

**Warum es offen ist.** kern 5.1 führt `Seq` als eigene Art: eine „begrenzte, nicht gespeicherte Folge (`range`, `neighbours`, `bounded`); wird zur Liste, wo gespeichert wird (auf der CPU von selbst, auf der GPU ein Fehler)“. E11 nennt die Stellen: „Zur Liste wird sie nur, wo gespeichert wird (`prev`, `send`, Record-Feld)“. Ob `Seq` ein Typ ist, den man schreibt und gegen den geprüft wird, sagt kein Satz. Das Modell braucht aber einen Typ für `(range 4)`, seit ADR-0036 Typen über das ganze `let` bestimmt. `26-schwarm` wünscht sich `(Seq T :max n)` (Befund N26.2).

**Antworten.**

- **A** Kein eigener Typ; eine `Seq` ist für Typen eine Liste.
- **B** Eigener Typ `(Seq T)`, den man in Signaturen schreibt; wo eine Liste erwartet wird, wird eine `Seq` von selbst zu einer.
- **C** Eigener Typ, zur Liste wird sie nur an den drei Stellen aus E11; an einem Parameter vom Typ `(List T)` ist sie ein Fehler.

**Beispiele.**

```
(defop summe [(xs (List Int))] -> Int
  (fold 0 xs (fn [a x] (+ a x))))
(summe (range 4))
```

| Antwort | `(summe (range 4))` | `(defop f [(xs (Seq Int))] -> Int (count xs))` |
| --- | --- | --- |
| A | 6 | Fehler: unbekannter Typ `Seq` (TYPE-09, ADR-0036 Z10) |
| B | 6; `(range 4)` wird beim Aufruf zur Liste | gültig |
| C | Fehler am Argument: `(Seq Int)` ist keine `(List Int)` | gültig |

Unter jeder Antwort gilt dasselbe für `(prev xs (range 4))`: Die Zelle hält die Liste `[0 1 2 3]`.

**Gründe für A.**

- Ein Typ weniger, und jede Operation auf Listen geht auf `range` und auf das, was ein `for-each` über `range` liefert.
- Auf der CPU ändert es nichts an der Bedeutung: E11 sagt selbst, dass dort eine `Seq` von selbst zur Liste wird.
- Was auf der GPU zählt, die Grenze und das Verbot zu speichern, hängt am Ort und an `:max`, nicht am Typ. Das klärt das Paket Raster und GPU, auch den Wunsch `(Seq T :max n)`.

**Gegenposition.** Mit eigenem Typ sieht man an der Signatur, dass ein Operator nichts speichert, und auf der GPU könnte der Typ die Grenze tragen. C hält sich am engsten an den Wortlaut von E11.

**Folgen unter A (die du nicht genannt hast).**

1. kern 5.2 Nr. 5 und E11 sprechen dann über die abgeleitete Eigenschaft: Was ein `for-each` oder `filter` über eine nicht gespeicherte Folge liefert, ist wieder nicht gespeichert.
2. Ob über einer `Seq` ein `:key` stehen darf, fragt P13 mit eigener Karte: kern 5.2 Nr. 2 nennt `:key` unter den Angaben jedes `for-each`, Nr. 5 sagt „Zustand im Körper hängt am Index“, E11 „Index als Schlüssel“.

### F4 Hängt `append` ein Element an oder eine Sammlung?

**Empfehlung A:** `append` nimmt eine Sammlung: `(append xs ys)` hängt die Elemente von `ys` an `xs` an, an einen Pool in die niedrigsten freien Plätze. Ein einzelnes Element schreibt man als Liste: `(append acc (list s))`.

**Warum es offen ist.** E11: „`append` (Liste, `Seq` oder Pool) füllt den niedrigsten freien Platz zuerst und erhöht die Generation; voll: neue verfallen (Zahl verspätet im Fehlerstatus) oder `:overflow :ring`.“ Die Klammer lässt zwei Lesarten zu. Nennt sie, was angehängt wird, nimmt `append` eine Sammlung. Nennt sie, woran angehängt wird, nimmt es ein Element, und der niedrigste freie Platz gilt nur am Pool. Der Korpus schreibt beides. `02-partikel` hängt eine `Seq` an einen Pool (`(append new)` in einer Kette mit `|>`, Zeile 33), `31-daten` eine Liste an eine Liste (Zeile 33). Fünf Aufrufe hängen ein einzelnes Element an eine Liste: `01-julia` Zeile 44, `15-strich-leben` Zeile 63, `18-klang` Zeile 63, `projekt/welt` Zeile 22 und F05 im Fehlerkorpus, Zeile 7. Beides unter einem Namen verbietet K1 Regel 4: „Ein Name hat eine Signatur; Überladung nach Typ geht nur über Interfaces.“

**Antworten.**

- **A** Die Klammer nennt, was angehängt wird: eine Sammlung. Die fünf Aufrufe schreiben das Element als `(list …)`.
- **B** Die Klammer nennt, woran angehängt wird; angehängt wird ein Element. Für eine Sammlung kommt ein zweiter Name, etwa `concat`, den Befund N31.3 schon sucht; `02-partikel` und `31-daten` ändern sich.
- **C** Beides: Ist das zweite Argument eine Sammlung, wird sie angehängt, sonst das Element. Das braucht eine Ausnahme von K1 Regel 4, und in einem generischen `defop` mit `(append xs x)` lässt sich nicht sagen, welches gemeint ist, weil eine Typvariable auch für eine Liste steht (W4 Regel 3).

**Beispiele.**

| Aufruf | A | B | C |
| --- | --- | --- | --- |
| `(append (list 1 2) (list 3 4))` | `[1 2 3 4]` | Fehler `E-TYP-06`: erwartet `Int`, bekommt `(List Int)`, mit dem Vorschlag `for-each` (kern 5.2 Nr. 3) | `[1 2 3 4]` |
| `(append (list 1 2) 3)` | Fehler `E-TYP-07` (Element statt Sammlung), mit dem Vorschlag `(list 3)` | `[1 2 3]` | `[1 2 3]` |
| Pool mit vier Plätzen, belegt 0 (a) und 2 (b); `(append ps neu)` mit `neu` = x, y, z | Plätze a, x, b, y; z verfällt, und die Runtime warnt | Fehler; `(concat ps neu)` ergibt dasselbe wie A | wie A |

**Gründe für A.**

- „füllt den niedrigsten freien Platz“ setzt einen Pool voraus. Nennte die Klammer das Ziel, stünden dort mit Liste und `Seq` zwei Ziele ohne Plätze, und an eine `Seq`, die nichts speichert, hängt man nichts an.
- Ein Element als Liste kostet ein Wort, mit P9 nur zwei Klammern: `(append acc [s])`.
- `append` passt in Ketten über Sammlungen wie in `02`.

**Gegenposition.** B ist bequemer für den häufigsten Fall, fünf von sieben Aufrufen, und so kennt man es aus anderen Sprachen: ein Element anhängen, eine Sammlung verketten. Die Klammer in E11 lässt auch diese Lesart zu.

**Folgen unter A (die du nicht genannt hast).** Ein Element an der Stelle der Sammlung bekommt den neuen Code `E-TYP-07` („Element statt Sammlung“, das Gegenstück zu `E-TYP-06` aus Z8). Der Korpus bleibt, wie er ist (ADR-0017); die Entscheidung führt nach ADR-0037 vier erwartete Befunde: `E-TYP-07` in `01-julia` Zeile 44, `15-strich-leben` Zeile 63, `18-klang` Zeile 63 und `projekt/welt` Zeile 22. F05 erwartet `E-TYP-01` und bleibt ein gültiger Fall, weil der Treiber des Korpus einen Fehlerfall annimmt, solange sein Code unter den Befunden ist. Unter B bekämen `02-partikel` und `31-daten` je einen Typfehler in Zeile 33.

## Kleine Fragen

Jede dieser Fragen hat eine Antwort, die ich empfehle. Eine eigene Karte bekommen nur die, die die Einteilung nennt: P1 Teile 1, 3 und 4, P2, P3, P4, P5, P6, P8, P10, P11 und P13; bei ihnen stehen die Antworten mit Beispielen unter jeder Antwort. Die übrigen, P1 Teile 2 und 5, P7, P9 und P12, entscheidest du mit dem Merge; willst du eine davon auf einer Karte, bekommt sie eine (ADR-0047 Satz 2).

| Nr | Frage | Empfehlung | Karte |
| --- | --- | --- | --- |
| P1 | Was gilt an den Grenzen der Schleifen? | an `:max` von `iterate-until` die Stufe nach `:max` Schritten, ohne Warnung; `iterate` über `:max` hinaus mit Warnung; unter null wie null; auf der CPU ist `:max` an `iterate` freiwillig; `(range n)` ist 0 bis n−1 | Teile 1, 3 und 4 |
| P2 | Wo beginnt der Index? | bei 0; der Schritt-Delegate von `iterate`, `iterate-until` und `iterate-all` bekommt Wert und Index | ja |
| P3 | Gehen `:key` oder zwei Pools an einem Pool auf der CPU? | nein, wie E11; eigene Codes am CPU-Pool | ja |
| P4 | Darf ein Pool oder Events neben einer zweiten Sammlung stehen? | nein; Listen und `Seq` dürfen nebeneinander stehen | ja |
| P5 | Wann ist ein Enum ein Schlüssel? | wenn jeder Payload ein Schlüssel ist | ja |
| P6 | Was darf hinter `:key` stehen? | ein reiner Ausdruck | ja |
| P7 | Welcher Baum gilt für `sum` und `mean`? | Nachbarn paarweise, Stufe für Stufe | nein |
| P8 | Was trägt ein Pool? | Werte fester Größe, nicht nur Records; auf der CPU auch `Id` | ja |
| P9 | Was ist `[a b c]` in einem Ausdruck? | eine Liste | nein |
| P10 | In welcher Reihenfolge stehen die Argumente von `fold`? | `(fold start xs f)`, wie im Korpus | ja |
| P11 | Wie passen Operatoren über mehrere Arten zu K1 Regel 4? | sie gehören zur Bibliothek, wie die Rechnungen mit Vektoren; das Interface dazu bleibt bei NJ | ja |
| P12 | Was tut `:overflow :ring`? | es ersetzt das am längsten belegte Element | nein |
| P13 | Darf über einer `Seq` ein `:key` stehen? | nein: der Zustand hängt dort am Index (kern 5.2 Nr. 5); das verengt Nr. 2 | ja |

### P1 Grenzen der Schleifen

**Empfehlung.** (1) Ist `iterate-until` nach `:max` Schritten nicht fertig, ist sein Wert die Stufe nach `:max` Schritten, ohne Warnung. (2) Ist die Schrittzahl von `iterate` größer als `:max`, macht es `:max` Schritte, und die Runtime warnt. (3) Eine Schrittzahl unter null zählt wie null, ohne Warnung: `iterate` liefert den Startwert, `(range n)` ist leer. (4) Auf der CPU ist `:max` an `iterate` freiwillig, auch wenn die Schrittzahl kein Literal ist; Pflicht ist es, wo E10 es verlangt, im Shader und über Raster. (5) `(range n)` liefert die Ganzzahlen von 0 bis n−1.

**Warum.** kern 5.3 Nr. 1 macht `:max` an `iterate-until` zur Pflicht, sagt aber nicht, was beim Erreichen herauskommt. Zu (1): `:max` ist dort die zweite Bedingung, an der die Schleife endet, und Programme rechnen damit. `05-raymarch` prüft nach der Schleife `m.hit` und zeichnet sonst den Himmel; Strahlen, die etwa 1,6 bis 3,7 Grad unter dem Horizont auf die Ebene zulaufen, kommen in 96 Schritten nicht an und erreichen `:max` in jedem Bild (Rechnung unter „Belege“). Eine Warnung käme dort ohne Ende. Kein Wert wäre gegen NE 5.2b Folge 3: Im GPU-Körper scheitert nichts. Zu (2): Wer `iterate` n Schritte rechnen lässt und weniger bekommt, bekommt nicht, was er schrieb; dafür sagt NE 5.2b Folge 1: „ist eine Grenze erreicht und das Ergebnis festgelegt, ist es eine Warnung zur Laufzeit, und das Programm rechnet weiter.“ Zu (4): E10 sagt „Schrittzahl darf ein CPU-Wert sein; ist sie kein Literal, ist `:max` Pflicht“ im Absatz über Schleifen im Shader und über Raster, kern 6.3 Nr. 2 im Kapitel über die GPU. Auf der CPU braucht auch ein `for-each` über `(range n)` keine Grenze (`(range (* n n))` in `24-delegates`), und kein Programm im Korpus lässt `iterate` auf der CPU eine Schrittzahl rechnen, die kein Literal ist. (5) ist eine Lesart aus `33-schritte`, wo `(range 39)` über die 39 Glieder zwischen 40 Punkten läuft. `(range 0 6)` und `(range 6 12)` in `09-licht` und `projekt/licht` haben zwei Argumente; kern 10.4 vermerkt sie schon als Verstoß gegen K1 Regel 4 (keine Überladung nach der Anzahl der Argumente), und ihr Code kommt mit den Signaturen.

**Beispiele.** `(iterate-until 0 (fn [x i] (+ x 1)) (fn [x] (> x 100)) :max 5)` ergibt 5. `(iterate 1 n (fn [s i] (* s 2)) :max 8)` ergibt bei n = 3 den Wert 8, bei n = 10 den Wert 256 mit Warnung, bei n = −2 den Wert 1. `(range 3)` ist `[0 1 2]`; `(range 0)` und `(range -1)` sind leer.

**Gegenposition.** Zu (1): auch an `:max` von `iterate-until` warnen, wie NE 5.2b Folge 1 es allgemein sagt. In `17-rauch` ist `:max` ein Netz, das nie greifen sollte (128 Schritte zu 0.02 kommen auf 2.56, mehr als die Diagonale der Box mit 1.73), und dort sagte die Warnung etwas; wie sie aus einem GPU-Körper ankäme, nur als Zahl über `readback` (E11), klärt das Paket Raster und GPU. Zu (4): `:max` überall verlangen, damit ein `defop` mit `iterate` auf CPU und GPU gleich gilt.

**Karten zu P1.** Drei Teile bekommen eine eigene Karte: Teil 1, weil er eine Ausnahme von NE 5.2b Folge 1 macht, Teil 3 und Teil 4, weil zweifelhaft ist, ob sie Folge 1 und E10 verengen. Teil 2 und Teil 5 entscheidest du mit dem Merge.

*Teil 1: `iterate-until` an `:max`.*

- **A** (Empfehlung) Der Wert ist die Stufe nach `:max` Schritten, ohne Warnung: `:max` ist eine zweite Bedingung, die das Programm selbst geschrieben hat.
- **B** Derselbe Wert, und die Runtime warnt in jedem Tick, in dem `:max` greift, wie NE 5.2b Folge 1 es allgemein sagt.

| Programm | A | B |
| --- | --- | --- |
| `(iterate-until 0 (fn [x i] (+ x 1)) (fn [x] (> x 100)) :max 5)` | 5 | 5, mit Warnung in jedem Tick |
| `(iterate-until 0 (fn [x i] (+ x 1)) (fn [x] (> x 3)) :max 5)` | 4 | 4 |
| `05-raymarch`, ein Strahl 2 Grad unter dem Horizont | Himmel, ohne Warnung | Himmel, und in jedem Bild eine Warnung für jeden solchen Pixel; wie sie aus dem GPU-Körper ankommt, klärt Raster und GPU |

*Teil 3: eine Schrittzahl unter null.*

- **A** (Empfehlung) Sie zählt wie null, ohne Warnung.
- **B** Sie zählt wie null, und die Runtime warnt, weil eine Grenze erreicht und das Ergebnis festgelegt ist (NE 5.2b Folge 1).
- **C** Der Ausdruck scheitert: Er hat in diesem Tick keinen Wert (NE 5.2b Regel 1). Im GPU-Körper, wo nichts scheitern kann (Folge 3), klärt es Raster und GPU.

| Programm | A | B | C |
| --- | --- | --- | --- |
| `(iterate 1 n (fn [s i] (* s 2)) :max 8)` mit n = −2 | 1 | 1, mit Warnung | kein Wert |
| `(range k)` mit k = −1 | leer | leer, mit Warnung | kein Wert |
| `(for-each [i (range (- n 1))] i)` mit n = 0 | leer | leer, mit Warnung in jedem Tick, in dem n = 0 ist | kein Wert: Die Sammlung fehlt, kein Element läuft (NE 5.2b Regel 4) |

*Teil 4: `:max` an `iterate` auf der CPU.*

- **A** (Empfehlung) Auf der CPU ist `:max` freiwillig, auch wenn die Schrittzahl kein Literal ist; Pflicht ist es im Shader und über Raster (E10, kern 6.3 Nr. 2).
- **B** E10 gilt überall: Ist die Schrittzahl kein Literal, ist `:max` Pflicht, auch auf der CPU; ohne `:max` ist es `E-SCHLEIFE-02`, wie F52 über Raster.

| Programm | A | B |
| --- | --- | --- |
| `(iterate 1 (count xs) (fn [s i] (* s 2)))` mit `xs` = `[7 7 7]` | 8 | `E-SCHLEIFE-02` |
| dasselbe mit `:max 8` | 8 | 8 |
| `(iterate 1 3 (fn [s i] (* s 2)))` | 8 | 8 |
| Korpus und Probe | kein Programm ändert sich | kein Programm ändert sich: Auf der CPU steht kein `iterate` mit einer Schrittzahl, die kein Literal ist |

### P2 Wo der Index beginnt

**Empfehlung.** `:index` eines `for-each` zählt ab 0; über einen Pool ist er die Platznummer, ebenfalls ab 0. Der Schritt-Delegate von `iterate`, `iterate-until` und `iterate-all` bekommt den Wert und den Index, und der Index ist die Zahl der Schritte davor: 0 im ersten Schritt. Die Bedingung von `iterate-until` bekommt nur den Wert, wie in allen Aufrufen des Korpus (`(fn [m] …)`, F10 `(fn [g] …)`).

**Warum.** E2 nennt den Index nur bei `iterate`. Alle sieben Aufrufe von `iterate-until` in Korpus und Probe schreiben den Delegate mit zwei Parametern, `(fn [m i] …)`, und `05-raymarch` zählt mit `:steps (+ i 1)`; `33-schritte` erkennt das erste Glied an `(= i 0)`. F52 der Probe schreibt `(fn [t] …)` und bekäme neben `E-SCHLEIFE-02` einen zweiten Fehler; der Treiber des Korpus nimmt einen Fehlerfall an, solange sein Code unter den Funden ist.

**Karte zu P2** (Zweifel an kern 5.3 Nr. 1). Dass der Index eines `for-each` bei 0 beginnt, ist nicht zweifelhaft; die Karte fragt nur nach dem Schritt-Delegate.

- **A** (Empfehlung) Der Schritt-Delegate von `iterate`, `iterate-until` und `iterate-all` bekommt den Wert und die Zahl der Schritte davor; die Bedingung von `iterate-until` bekommt nur den Wert.
- **B** Nur `iterate` und `iterate-all` geben einen Index, wie kern 5.3 Nr. 1 „(mit Index)“ bei `iterate` schreibt und E10 `iterate-all` „wie `iterate`“ nennt; der Schritt-Delegate von `iterate-until` bekommt nur den Wert, wie seine Bedingung.

| Programm | A | B |
| --- | --- | --- |
| `(iterate-until 0 (fn [x i] (+ x i)) (fn [x] (> x 5)) :max 10)` | 6 (Stufen 0, 0, 1, 3, 6) | Fehler: Der Delegate hat zwei Parameter und bekommt einen; der Code kommt mit den Signaturen |
| `(iterate-until 0 (fn [x] (+ x 2)) (fn [x] (> x 5)) :max 10)` | Fehler: Der Delegate hat einen Parameter und bekommt zwei | 6 (Stufen 0, 2, 4, 6) |
| die sieben Aufrufe von `iterate-until` in Korpus und Probe, alle mit `(fn [m i] …)` | gültig; `05-raymarch` zählt mit `:steps (+ i 1)` | je ein Fehler; `05-raymarch` müsste selbst zählen, mit `:steps (+ m.steps 1)` |
| `(iterate 1 3 (fn [s i] (+ s i)))` | 4 (Stufen 1, 1, 2, 4) | 4 |

### P3 `:key` und zwei Pools an einem Pool auf der CPU

**Empfehlung.** E11 gilt für jeden Pool: kein `:key` und kein `for-each` über zwei Pools, auch mit `:domain :cpu`. Am GPU-Pool bleiben die Codes `E-GPU-01` (F14) und `E-GPU-10` (F59); am CPU-Pool heißen sie `E-SAMMLUNG-03` und `E-SAMMLUNG-04`. Der Ausweg in der Meldung zu `E-GPU-01` nennt dann nur Platz und Generation.

**Warum.** kern 5.2 Nr. 4 und E11 sagen „kein `:key`“ und „Kein `for-each` über zwei Pools“, ohne nach der Domäne zu unterscheiden, und E11 verlangt „Gleiche Bedeutung auf CPU und GPU“. Anders E3, dessen „kein `:key`“ unter „GPU:“ steht, und kern 9.2, das beides in der Tabelle der GPU führt und für `:key` den Ausweg „Platz und Generation, oder `:domain :cpu`“ nennt. E11 ist aus E3 entstanden (seine Überschrift nennt es) und sagt es für jeden Pool; darum folge ich E11. Damit ändert sich der Ausweg in kern 9.2. `formal.md` fragt es als Probe R1.

**Beispiel.** Mit `(defrecord Teilchen (id Int) (pos Vec2))` ist `(for-each [p (prev ps (pool Teilchen :capacity 64 :domain :cpu)) :key p.id] …)` ein Fehler `E-SAMMLUNG-03`: Ein Pool hat keinen `:key`; der Zustand gehört zum Platz und seiner Generation.

**Gegenposition.** `:key` am CPU-Pool erlauben, wie E3 und der Ausweg in 9.2 es nahelegen. Dann ist `:key` je nach Domäne gültig oder ein Fehler, und der Zustand gehört auf der CPU dem Schlüssel, auf der GPU dem Platz; E11 will auf beiden dieselbe Bedeutung.

**Karte zu P3** (Konflikt: E11 gegen E3 und kern 9.2).

- **A** (Empfehlung) E11 gilt für jeden Pool: kein `:key` und kein `for-each` über zwei Pools, auch mit `:domain :cpu` (`E-SAMMLUNG-03`, `E-SAMMLUNG-04`); der Ausweg in der Meldung zu `E-GPU-01` nennt nur noch Platz und Generation.
- **B** Am CPU-Pool geht `:key`, weil E3 ihn nur für die GPU verbietet und kern 9.2 `:domain :cpu` als Ausweg nennt; der Zustand gehört dort dem Schlüssel, am GPU-Pool dem Platz. Zwei Pools bleiben ein Fehler (E11), am CPU-Pool `E-SAMMLUNG-04`.

Mit `(defrecord Teilchen (id Int) (pos Vec2))`; `ps` und `qs` sind Pools mit `:domain :cpu`:

| Programm | A | B |
| --- | --- | --- |
| `(for-each [p ps :key p.id] (smooth p.pos 0.2))` | `E-SAMMLUNG-03` | gültig; der Zustand von `smooth` gehört zu `p.id` und bleibt, wenn dasselbe Teilchen nach `filter` und `append` in einem anderen Platz steht |
| `(for-each [p ps] (smooth p.pos 0.2))` | gültig; der Zustand gehört zum Platz und beginnt bei neuer Generation neu | gültig, ebenso |
| `(for-each [p ps q qs] p)` | `E-SAMMLUNG-04` | `E-SAMMLUNG-04` |
| `:key` an einem GPU-Pool (F14) | `E-GPU-01`; Ausweg: Platz und Generation | `E-GPU-01`; Ausweg: Platz und Generation, oder `:domain :cpu` |

### P4 Ein Pool oder Events neben einer zweiten Sammlung

**Empfehlung.** Ein Pool und Events stehen in einem `for-each` allein. Listen und `Seq` dürfen nebeneinander stehen, auch gemischt. Sonst ist es ein Fehler, `E-SAMMLUNG-05`, mit dem Vorschlag `:index` oder `(prev p.feld start)`.

**Warum.** Was das dritte Element einer Liste mit dem dritten Event eines Ports oder dem dritten belegten Platz eines Pools zu tun hat, sagt kein Satz. W4 Regel 5 nennt `:wrap` nur für „Listen und `Seq` auf der CPU; über Pools bleibt E11“, und E11 verbietet zwei Pools. Im Korpus mischt kein `for-each`: 61 haben eine Sammlung, `33-schritte` hat zwei Listen und F59 zwei Pools. kern 5.2 Nr. 2 sagt „Mehrere Sammlungen laufen bis zur kürzesten Länge.“ Der Wortlaut der Befunde, der nach der Vorrede von kern bei einer Abweichung gilt, ist enger: „mehrere Listen mit kürzester Länge“ (E2) und zu `:wrap` „Ohne `:wrap` bleibt es bei der kürzesten Länge. Gilt für Listen und `Seq` auf der CPU; über Pools bleibt E11.“ (W4 Regel 5). Nach ihm folgt die Empfehlung entschiedenem Text, und B weitet ihn. Ob „Listen“ dort Events ausschließt, sagt kein Satz; darum bekommt P4 eine Karte, als Zweifel.

**Beispiel.** `(for-each [e pen i (range 3)] …)` mit `pen` vom Typ `(Events PenEvent)` ist ein Fehler; gemeint ist meist `(for-each [e pen :index i] …)`. `(for-each [x xs i (range 3)] …)` ist gültig und läuft bis zur kürzeren Länge.

**Gegenposition.** Mit F1 A ließe sich mischen, die erste Sammlung bestimmt die Art; Events daneben würden nach ihrer Zählung gepaart. Ob das jemand braucht, zeigt der Korpus nicht.

**Karte zu P4** (Zweifel: kern 5.2 Nr. 2 sagt „Sammlungen“, E2 „Listen“).

- **A** (Empfehlung) Ein Pool und Events stehen in einem `for-each` allein; Listen und `Seq` dürfen nebeneinander stehen. Sonst `E-SAMMLUNG-05`, mit dem Vorschlag `:index` oder `(prev p.feld start)`.
- **B** Jede Mischung geht, wie kern 5.2 Nr. 2 es für mehrere Sammlungen sagt; das weitet E2, das „mehrere Listen“ sagt: Gepaart wird nach der Reihenfolge, Events nach Position, ein Pool nach belegten Plätzen, bis zur kürzesten Länge; die Art des Ergebnisses bestimmt die erste Sammlung (F1). Zwei Pools bleiben ein Fehler (E11).

`pen` hat den Typ `(Events PenEvent)` und in diesem Tick fünf Events:

| Programm | A | B |
| --- | --- | --- |
| `(for-each [e pen i (range 3)] i)` | `E-SAMMLUNG-05`; gemeint ist meist `(for-each [e pen :index i] i)` | Events mit den Werten 0, 1 und 2 an den Positionen der ersten drei Events |
| `(for-each [i (range 3) e pen] i)` | `E-SAMMLUNG-05` | die Liste `[0 1 2]` |
| `(for-each [x xs i (range 3)] (* x i))` mit `xs` = `[5 6 7 8]` | `[0 6 14]` | `[0 6 14]` |

### P5 Wann ein Enum ein Schlüssel ist

**Empfehlung.** Ein Enum ist ein Schlüssel, wenn jeder Payload jedes Falls ein Schlüssel ist; sonst `E-TYP-02`, wie F15 für `Float`.

**Warum.** kern 4.5 Nr. 3 sagt „Schlüssel sind Ganzzahl, String, `Id` oder Enum“ und nichts zum Payload. Ein `Float` ist kein Schlüssel (F15) und soll keiner werden, weil ein Enum ihn trägt. Die Empfehlung verengt damit kern 4.5 Nr. 3; darum bekommt P5 eine Karte.

**Beispiel.** `(defenum Ziel (Wand (nr Int)) (Boden))` ist ein Schlüssel, `(defenum Ton (Hz (f Float)))` nicht: `:key x.ziel` ist gültig, `:key x.ton` gibt `E-TYP-02`.

**Gegenposition.** Nur Enums ohne Payload; oder jedes Enum, das `=` hat (ADR-0036 F3), auch mit `Float` darin.

**Karte zu P5** (Konflikt: verengt kern 4.5 Nr. 3).

- **A** (Empfehlung) Ein Enum ist ein Schlüssel, wenn jeder Payload jedes seiner Fälle ein Schlüssel ist; sonst `E-TYP-02`.
- **B** Jedes Enum ist ein Schlüssel, wie kern 4.5 Nr. 3 es sagt.
- **C** Nur ein Enum ohne Payload ist ein Schlüssel.

Mit `(defenum Farbe (Rot) (Blau))`, `(defenum Ziel (Wand (nr Int)) (Boden))` und `(defenum Ton (Hz (f Float)))`:

| `:key` | A | B | C |
| --- | --- | --- | --- |
| `x.farbe` | gültig | gültig | gültig |
| `x.ziel` | gültig | gültig | `E-TYP-02` |
| `x.ton` | `E-TYP-02`, wie F15 für einen `Float` | gültig: Der `Float`, den F15 als Schlüssel verbietet, ist im Enum einer | `E-TYP-02` |

### P6 Was hinter `:key` stehen darf

**Empfehlung.** Der Ausdruck hinter `:key` ist rein: kein Zustand, kein `send`, mit den Codes des `fn`, `E-REIN-01` und `E-REIN-02`. Lesen darf er. Er wird für jedes Element gerechnet und sieht die Binder.

**Warum.** Der Schlüssel bestimmt, welcher Zustand zu welchem Element gehört. Zustand im Schlüssel bräuchte selbst einen Schlüssel, und kein Satz sagt, wem er gehört. Die Codes sind die der Delegates von `filter`, `fold` und `iterate`, die nach ADR-0042 P1 die Codes des `fn` bekommen; auch `:key` wird je Element gerechnet. Ein `:key`, das etwas aus der Umgebung liest, hat kern 10.3 für NM vorgemerkt, mit dem Vorschlag eines Hinweises von `check`; das bleibt dort.

**Beispiel.** Neben `(defop zaehle [] -> Int (let [n (+ (prev n 0) 1)] n))` ist `(for-each [s strokes :key (zaehle)] …)` ein Fehler `E-REIN-01`. `(for-each [s strokes :key (+ s.id versatz)] …)` mit `versatz` aus dem umgebenden `let` ist gültig.

**Karte zu P6** (Zweifel: verengt kern 5.2 Nr. 2). kern 5.2 Nr. 2 nennt „`:key ausdruck`“ ohne Einschränkung, und kern 9.1 führt `:key` nicht unter den Stellen, an denen Reinheit verlangt ist. Ob die Empfehlung den Satz verengt oder nur füllt, was er offenlässt, ist zweifelhaft; darum bekommt P6 eine Karte.

- **A** (Empfehlung) Der Ausdruck hinter `:key` ist rein: Zustand dort ist `E-REIN-01`, eine Wirkung `E-REIN-02`; lesen darf er.
- **B** Hinter `:key` darf jeder Ausdruck stehen. Er wird je Element gerechnet wie der Körper; sein Zustand hängt am Index, weil er seinen eigenen Schlüssel erst liefert, und seine Wirkungen folgen der Reihenfolge der Elemente.

Neben `(defop zaehle [] -> Int (let [n (+ (prev n 0) 1)] n))`, mit drei Strichen in `strokes`:

| Programm | A | B |
| --- | --- | --- |
| `(for-each [s strokes :key (zaehle)] s)` | `E-REIN-01` | gültig; in Tick 1 haben alle drei den Schlüssel 1, in Tick 2 alle den Schlüssel 2: doppelte Schlüssel in jedem Tick, und die Runtime warnt |
| `(for-each [s strokes :key (do (send s.id -> log) s.id)] s)` | `E-REIN-02` | gültig; `log` bekommt in jedem Tick die drei Ids in der Reihenfolge der Striche |
| `(for-each [s strokes :key (+ s.id versatz)] s)` mit `versatz` aus dem umgebenden `let` | gültig | gültig |

### P7 Der Baum bei `sum` und `mean`

**Empfehlung.** Nachbarn paarweise, Stufe für Stufe: erst das erste Element mit dem zweiten, das dritte mit dem vierten und so fort, dann die Summen ebenso; ein übriges letztes Element geht unverändert eine Stufe höher. `mean` teilt diese Summe durch die Zahl der Elemente, über `Int` wie jede Division zweier `Int` zur Null hin gerundet (NUM-13). `min-of` und `max-of` vergleichen im selben Baum.

**Warum.** E2: „Parallel sind nur benannte Aggregate mit fester Baum-Reihenfolge“; welcher Baum, sagt kein Satz. `Float` ist auf CPU und GPU binary32 (ADR-0017), und die Reihenfolge ändert die Bits; ZS-10 verlangt auf der CPU dasselbe auf das Bit. Paarweise Nachbarn lassen sich auf der GPU in Blöcken rechnen, denn jeder Block aus 2^k benachbarten Elementen ist ein Teilbaum. Für `count`, `any` und `all` ändert die Reihenfolge nichts; bei `min-of` und `max-of` nur, welches von zwei gleichen Elementen herauskommt, etwa `0.0` oder `-0.0`. Was `min` und `max` mit NaN ergeben, hat kern 10.3 an NM gegeben; im festen Baum kommt auch dann auf CPU und GPU dasselbe heraus. Über `Int` entsteht kein `Float` von selbst (NUM-05): `(mean (list 1 2) :else 0)` ist 1.

**Beispiel.** `(sum (list 100000000.0 1.0 -100000000.0 1.0))` in binary32. Die drei Rechnungen hat `spec.py run` auf `main` nachgerechnet:

| Reihenfolge | Rechnung | Ergebnis |
| --- | --- | --- |
| Nachbarn paarweise (Empfehlung) | `(+ (+ 100000000.0 1.0) (+ -100000000.0 1.0))`; `100000000.0` plus `1.0` bleibt in binary32 `100000000.0` | 0.0 |
| Hälften, Element i mit i + n/2, wie oft auf der GPU | `(+ (+ 100000000.0 -100000000.0) (+ 1.0 1.0))` | 2.0 |
| von links nach rechts | `(+ (+ (+ 100000000.0 1.0) -100000000.0) 1.0)` | 1.0 |

**Gegenposition.** `mean` nur über `Float` und Vektoren und über `Int` ein Typfehler, damit niemand unbemerkt abrundet. Für den Baum: Hälften, wie viele Reduktionen auf der GPU rechnen; dann gilt dieser Baum auch auf der CPU.

### P8 Was ein Pool trägt

**Empfehlung.** Ein Pool trägt Werte fester Größe: im GPU-Pool Texel-Typen, wie E9 Regel 7 sie nennt (aus Zahlen, Enums ohne Payload), und Records daraus; im CPU-Pool auch `Id`. Ein `for-each` über einen Pool, dessen Körper eine Zahl liefert, ergibt einen Pool dieser Zahlen mit gleicher Belegung.

**Warum.** E11 sagt „Records fester Größe“, und F76 meldet ein Feld wechselnder Größe mit `E-SAMMLUNG-02`. kern 5.2 Nr. 4 gibt dem `for-each` aber ein „Ergebnis mit gleicher Belegung“, und ein Körper wie `p.age` liefert einen `Float`. Aggregate nehmen keinen Delegate, und `fold` geht über einen GPU-Pool nicht; dort ist `(sum (for-each [p ps] p.age))` der einzige Weg, ein Feld über die belegten Plätze zu summieren. F53 der Probe liest das Ergebnis schon so („Pool von Boid2“). `Id` zwingt nach E11 auf die CPU und ist im GPU-Pool ein Fehler; im CPU-Pool trägt G14 der Probe ein Feld `(id Id)` und faltet mit `fold`. Lesart: E11 meint die feste Größe, nicht den Record. Damit weitet die Empfehlung E11 und kern 5.1; darum bekommt P8 eine Karte.

**Beispiel.** `(sum (for-each [p ps] p.age))` ist die Summe der Alter über die belegten Plätze, und `(pool Float :capacity 8)` ist gültig. Nach dem Wortlaut wäre beides ein Fehler.

**Gegenposition.** Nur Records, wie E11 es schreibt. Dann bräuchte es für ein Feld über einen GPU-Pool ein Aggregat mit Projektion, das E11 gerade ausschließt.

**Karte zu P8** (Konflikt: weitet kern 5.1 und E11).

- **A** (Empfehlung) Ein Pool trägt Werte fester Größe: im GPU-Pool Texel-Typen und Records daraus, im CPU-Pool auch `Id`. Ein `for-each` über einen Pool, dessen Körper eine Zahl liefert, ergibt einen Pool dieser Zahlen mit gleicher Belegung.
- **B** Ein Pool trägt nur Records fester Größe, wie E11 es schreibt. Ein Pool aus Zahlen ist ein Fehler, `E-SAMMLUNG-02`, auch als Ergebnis eines `for-each`.

`ps` ist ein GPU-Pool mit vier Plätzen, belegt 0 mit `age` 1.0 und 2 mit `age` 2.5:

| Programm | A | B |
| --- | --- | --- |
| `(sum (for-each [p ps] p.age))` | 3.5 | `E-SAMMLUNG-02` am `for-each`; über einen GPU-Pool gibt es dann keinen Weg, ein Feld zu summieren, weil Aggregate keinen Delegate nehmen und `fold` dort nicht geht (E11) |
| `(pool Float :capacity 8)` | gültig | `E-SAMMLUNG-02` |
| ein Pool mit `:domain :cpu` aus Records mit einem Feld vom Typ `Id`, wie G14 der Probe | gültig | gültig |

### P9 `[a b c]` als Wert

**Empfehlung.** In einem Ausdruck ist ein Vektor in eckigen Klammern eine Liste: `[a b c]` ist `(list a b c)`. Ein leerer `[]` bekommt seinen Typ aus dem Gebrauch, wie jeder Ausdruck nach ADR-0036 F1. Als Startwert eines `prev` reicht das nicht, dort verlangt ADR-0036 F2 den Typ: `(prev xs [])` ist `E-TYP-01`, wie `(prev strokes (list))` in F05. Was ein Vektor als Angabe einer Deklaration oder Definition ist, etwa `:range [0 1]`, sagt der Typ der Angabe; das regelt P9 nicht.

**Warum.** READ-01 liest `[ … ]` als Vektor; was er als Wert bedeutet, überlässt `20-expressions` den Kapiteln. Die meisten Vektoren im Korpus stehen als Angabe: 162 in 76 Dateien, davon `:range [0 1]` an Controls 53-mal und die Ports in `:in` und `:out` 61-mal. Ihre Bedeutung gehört zu den Deklarationen (NK) und den Ports (NG). In einem Ausdruck stehen zehn, in drei Programmen: `(snap q [0.5 0.75 1.0])` in `37-last`, `(Polyline [(vec3 …) …])` im `:path` einer Deklaration in `28-ledraum` und acht im `:handle` einer Deklaration in `13-geraet`, etwa `(Step lamp [(Write …)])` und `(if (> h 3000) [(Warn …)] [])`. Die Beispiele in `42-reset-when`, `46-entered` und `62-effects` schreiben schon `(for-each [p [1 2 3]] …)`.

**Gegenposition.** `[ … ]` nur in Bindungen und Angaben; in einem Ausdruck ein Fehler mit dem Vorschlag `(list …)`. Die drei Programme bekämen Fehler, und die Beispiele in `42-reset-when`, `46-entered` und `62-effects` müssten sich ändern.

### P10 Die Argumente von `fold`

**Empfehlung.** `(fold start xs f)`: erst der Startwert, dann die Sammlung, dann der Delegate `(fn [bisher x] …)`, der den Wert bisher und das Element bekommt.

**Warum.** So schreiben es alle 32 Aufrufe in Korpus und Probe. In `16-abend` fließt ein Zustand mit `|>` durch `fold`: `(|> (prev betrieb (Aus)) (fold op on-cmd) (on-time tick-dt ton-fertig))`. `nf-abschluss.md` schreibt zweimal `(fold xs 0.0 f)`, als Beispiel für eine andere Regel (Z3 dort); die Reihenfolge ändert daran nichts.

**Gegenposition.** Erst die Sammlung, wie bei `filter`: Dann liest sich `(|> xs (filter f) (fold 0 g))` in einem Zug. Die 32 Aufrufe änderten sich.

**Karte zu P10** (Zweifel). Kein Satz nennt die Reihenfolge der Argumente. Der einzige entschiedene Text, der `fold` schreibt, setzt die Sammlung vorn: `nf-abschluss.md`, Zeile 429, „Ohne Regel bliebe `(fold xs 0.0 f)` stehen“, und Zeile 477, „`(let [f (fn [a x] (+ a (* x (control gain))))] (fold xs 0.0 f))`“. Beide Stellen sprechen über eine andere Regel (Z3 dort); ob sie die Reihenfolge festlegen, ist zweifelhaft, darum bekommt P10 eine Karte.

- **A** (Empfehlung) `(fold start xs f)`, wie alle 32 Aufrufe in Korpus und Probe.
- **B** `(fold xs start f)`, wie `nf-abschluss.md` schreibt; dann nehmen `filter` und `fold` die Sammlung zuerst. Die 32 Aufrufe bleiben im Korpus (ADR-0017) und werden zu Fehlern, die die Entscheidung als erwartet führt (ADR-0037).

| Programm | A | B |
| --- | --- | --- |
| `(fold 10 (list 1 2) (fn [a x] (- a x)))` | 7 | Fehler: `10` steht, wo die Sammlung stehen muss (`E-TYP-07`) |
| `(fold (list 1 2) 10 (fn [a x] (- a x)))` | Fehler: `10` steht, wo die Sammlung stehen muss (`E-TYP-07`) | 7 |
| `16-abend`: `(|> (prev betrieb (Aus)) (fold op on-cmd) …)` | Der Zustand fließt als Startwert in den `fold`. | Typfehler: Der Zustand steht, wo die Sammlung stehen muss. |

### P11 Ein Name über mehrere Arten

**Empfehlung.** Die eingebauten Operatoren über Sammlungen gehören zur Bibliothek, wie ADR-0036 P1 es für die Rechnungen mit Vektoren sagt (`(* v 2.0)`, W4), und nehmen die Arten, die kern 5 und E11 ihnen nennen. Bis NJ sagt, wie ein Interface sie trägt, kennt das Modell sie als Tabelle (Lesart). `for-each` ist eine Kernform und gehört nicht dazu; was es über jede Art liefert, sagen F1 und kern 5.2.

| Operator | Liste | `Seq` | Pool | Events | Quelle |
| --- | --- | --- | --- | --- | --- |
| `filter` | Liste | `Seq` | Pool, geleerte Plätze | Events an ihren Positionen | E11; Events nach F1 (Lesart) |
| `fold` | ja | ja | nur auf der CPU | ja | E11; Events: `01-julia` |
| Aggregate | ja | ja | ja | ja | E11; Pool: `(count ps)` in `02-partikel`; Events: F08 |
| `append` | als Ziel und als Angehängtes | als Angehängtes | als Ziel und als Angehängtes | – | F4, E11 |
| `merge` | – | – | – | Events | E2, F1 |

**Warum.** K1 Regel 4: „Ein Name hat eine Signatur; Überladung nach Typ geht nur über Interfaces.“ kern 5 und E11 geben aber demselben Namen mehrere Arten: `filter` über Listen und Pools, `fold` und Aggregate über `Seq`, Pools und Events. Ein Interface dafür bräuchte einen Parameter für die Art der Sammlung neben dem Typ der Elemente. Ein eigenes Interface hat nach ADR-0036 P1 einen Typparameter; ob es mehrere geben darf, fragt NR-41, offen auf `main`, für NJ. Bis dahin ist die Tabelle der Sache nach eine Ausnahme von K1 Regel 4 für die Bibliothek, und ich sage es so, statt es zu verdecken.

**Gegenposition.** Die Ausnahme als Satz neben K1 Regel 4 in kern 10.2 schreiben; das ändert entschiedenen Text. Oder je Art ein eigener Name, etwa `fold-pool`; dagegen steht E11, das dieselben Namen nennt.

**Karte zu P11** (Konflikt: kern 5 und E11 gegen K1 Regel 4).

- **A** (Empfehlung) Die Operatoren nehmen die Arten, die kern 5 und E11 ihnen nennen, wie die Tabelle oben sagt. Sie gehören zur Bibliothek, wie die Rechnungen mit Vektoren (ADR-0036 P1), und das Modell kennt sie als Tabelle, bis NJ sagt, wie ein Interface sie trägt (NR-41). Die Entscheidung nennt das eine Ausnahme von K1 Regel 4 für die Bibliothek.
- **B** K1 Regel 4 gilt: Jeder dieser Operatoren nimmt nur Listen und, unter F3 A, `Seq`. Über einen Pool und über Events geht nur `for-each`. Das ändert auch E11, das `filter` und `fold` über einen Pool nennt („`filter` leert Plätze“, „`fold` über einen Pool nur auf der CPU“).
- **C** Das Modell rechnet sie über Listen und `Seq` und hält über einem Pool und über Events am Kasten `interfaces`, bis NJ entscheidet.

| Programm | A | B | C |
| --- | --- | --- | --- |
| `(fold 0 (list 1 2 3) (fn [a x] (+ a x)))` | 6 | 6 | 6 |
| `(count ps)` mit einem CPU-Pool, belegt 0 und 2, wie in `02-partikel` | 2 | Typfehler: erwartet eine Liste | hält am Kasten |
| der `fold` über die Events aus `merge` in `01-julia` | rechnet, wie unter F1 | Typfehler am `fold` | hält am Kasten |
| `(sum (for-each [p ps] p.age))` aus P8 | 3.5 | Typfehler am `sum` | hält am Kasten |

### P12 `:overflow :ring`

**Empfehlung.** Ist ein Pool mit `:overflow :ring` voll, ersetzt ein neues Element das, dessen Platz am längsten belegt ist; der Platz bekommt eine neue Generation, also beginnt der Zustand dort neu, und `(entered?)` ist wahr (E11). Am längsten belegt heißt: am frühesten belegt, in der Reihenfolge des Belegens, also `:init` in Platzordnung, danach jedes `append` in der Reihenfolge seiner Elemente. Kommen in einem Tick mehr neue Elemente, als der Pool fasst, bleiben die letzten. Ohne `:overflow :ring` verfallen die neuen, die keinen Platz finden, in ihrer Reihenfolge, und die Runtime warnt mit ihrer Zahl.

**Warum.** E11 nennt `:overflow :ring` nur; im Korpus steht es nirgends. Ring heißt, dass das Neue das Älteste verdrängt. Ohne eine Ordnung des Belegens wäre bei mehreren Plätzen aus demselben Tick nicht gesagt, welcher geht.

**Beispiel.** Drei Plätze sind in Tick 1, 2 und 3 mit a, b und c belegt worden. In Tick 4 leert `filter` Platz 1, und `append` füllt ihn mit d. Kommt in Tick 5 e dazu, ersetzt es nach der Empfehlung a, das am längsten belegt ist. Ein Ringzeiger, der nach dem zuletzt beschriebenen Platz weiterzählt, ersetzte c. Kommen in Tick 6 vier neue Elemente f, g, h und i, verdrängen f, g und h die Elemente c, d und e, und i verdrängt f: Es bleiben g, h und i.

**Gegenposition.** Der Ringzeiger ist auf der GPU billiger: ein Zähler statt einer Ordnung über alle Plätze.

### P13 `:key` über einer `Seq`

**Empfehlung.** Über einer `Seq` hängt der Zustand im Körper am Index, wie kern 5.2 Nr. 5 sagt; ein `:key` dort ist ein Fehler, `E-SAMMLUNG-06`, mit dem Vorschlag, den `for-each` über die Liste laufen zu lassen, aus der die Folge kommt.

**Warum.** kern 5.2 Nr. 5: „Über eine `Seq` entsteht wieder eine `Seq`; Zustand im Körper hängt am Index und geht nur auf der CPU (E11).“ E11: „Zustand im Körper über einer `Seq`: Index als Schlüssel, nur CPU.“ Bei Listen sagt E3 „Ohne `:key` gilt der Index“; bei der `Seq` fehlt das „ohne“. Ob ein `:key` den Index ersetzen darf, sagt kein Satz, und im Korpus steht keiner über einer `Seq`. Nach F3 A ist eine `Seq` für den Typ eine Liste; dass sie eine `Seq` ist, leitet der Compiler ab, und daran hängt der Fehler. Die Empfehlung verengt kern 5.2 Nr. 2, das `:key ausdruck` unter den Angaben jedes `for-each` nennt und nur den Pool ausnimmt (Nr. 4); darum bekommt P13 eine Karte.

**Beispiel.** `(for-each [b (bounded bodies 8) :key b.id] (smooth b.pos 0.2))` ist `E-SAMMLUNG-06`. `(bounded (for-each [b bodies :key b.id] (smooth b.pos 0.2)) 8)` ist gültig und hält den Zustand je Körper.

**Gegenposition.** `:key` auch über einer `Seq` erlauben: kern 5.2 Nr. 5 und E11 beschreiben dann nur den Fall ohne `:key`, wie E3 bei Listen. So hatte ich es unter F3 zuerst gelesen.

**Karte zu P13** (Konflikt: verengt kern 5.2 Nr. 2).

- **A** (Empfehlung) Über einer `Seq` hängt der Zustand am Index; ein `:key` dort ist `E-SAMMLUNG-06`, mit dem Vorschlag, über die Liste zu laufen, aus der die Folge kommt.
- **B** `:key` geht über jeder Sammlung außer dem Pool (Nr. 2 und Nr. 4). Über einer `Seq` ersetzt er den Index wie bei einer Liste (E3: „Ohne `:key` gilt der Index“); Nr. 5 und E11 sprechen dann vom Fall ohne `:key`.

| Programm | A | B |
| --- | --- | --- |
| `(for-each [b (bounded bodies 8) :key b.id] (smooth b.pos 0.2))` | `E-SAMMLUNG-06` | gültig; der Zustand von `smooth` gehört zu `b.id`, auch wenn sich die Reihenfolge von `bodies` ändert |
| `(bounded (for-each [b bodies :key b.id] (smooth b.pos 0.2)) 8)` | gültig; der Zustand hängt an `b.id`, und `bounded` schneidet danach ab | gültig, ebenso |
| `(for-each [b (bounded bodies 8)] (smooth b.pos 0.2))` | gültig; der Zustand hängt am Index | gültig, ebenso |

## Folgerungen zum Bestätigen

Diese Sätze folgen aus entschiedenem Text oder sind die einzige Lesart, die ich finde; wo es eine Lesart ist, steht es dabei. Sie werden Regeln mit Beispielen; die Beispiele stehen unter der Tabelle. Eigene Karten bekommen Z2 und Z5, weil zweifelhaft ist, ob Z2 kern 4.5 Nr. 3 verengt und ob Z5 E3 erweitert; die übrigen entscheidest du mit dem Merge.

| Nr | Satz | Grund |
| --- | --- | --- |
| Z1 | Der Zustand eines Elements bleibt in jedem Tick, in dem der `for-each` nicht läuft, weil sein Zweig inaktiv ist oder seine Sammlung fehlt. Er endet im ersten Tick, in dem der `for-each` läuft und der Schlüssel fehlt; kommt der Schlüssel wieder, beginnt er mit dem Startwert. | kern 4.5 Nr. 2 („solange der Schlüssel bei einer Aktivierung des `for-each` vorkommt; danach gilt wieder der Startwert“), NE 5.2b Regel 4, E14 |
| Z2 | Ohne `:key` ist der Index der Schlüssel. `check` warnt mit `W-ZUSTAND-02`, wenn der Körper Zustand hat und die Länge der Sammlung beim Übersetzen nicht feststeht; bei `(range 8)` nicht (G08), über einen Pool auch nicht, weil dort der Platz gilt. | kern 4.5 Nr. 3, E3, E11, W02, G08; „wechselnde Länge“ als „beim Übersetzen nicht fest“ ist Lesart |
| Z3 | Schlüssel sind `Int`, `String`, `Id` und Enums (P5). Jeder andere Typ hinter `:key` ist `E-TYP-02`, auch `Bool`, `Keyword`, `Float` (F15) und Records. Ein Typ der Bibliothek als Schlüssel, wie `StrokeId` in `15-strich-leben` oder die Id eines `Body` in `03-foyer`, muss einer dieser Typen sein; welcher, legt die Bibliothek fest. | kern 4.5 Nr. 3, als abgeschlossene Liste gelesen |
| Z4 | `:key` ohne Zustand im Körper gibt `W-HINWEIS-01`, außer im Körper bleibt etwas je Element stehen. Das hängt an „klein“ (kern 9.4); bis das Modell „klein“ kennt, hält es dort an. | kern 4.5 Nr. 3, Nachtrag NF Schritt 3 in kern 9.3, W05 |
| Z5 | Ein `prev` im Körper eines `for-each` über Events ist `E-ZUSTAND-01`, auch in einem Operator, den der Körper aufruft, wie `smooth` in F08, und auch mit `:key`. Ebenso jeder andere Zustand: `every-when`, ein `for-each` mit Zustand, `(entered?)` in einem eigenen Zweig, nativer Zustand. | E3 nennt `prev`, kern 4.5 Nr. 4 „Zustand“; F08. Dass jeder Zustand gemeint ist, ist Lesart (was Zustand hat: ADR-0042 Z1) |
| Z6 | Ein Name im Körper hat das Element als Kontext: Ein `prev` im Körper gehört zum Element, auch auf den Binder, `(prev s start)` ist, was dasselbe Element im vorigen Lauf war; ein Name außerhalb ist für alle Elemente derselbe. `(entered?)` im Körper ist wahr, wenn Schlüssel oder Index neu sind, über einen Pool bei neuer Generation. `reset-when` um einen `for-each` lässt den Zustand aller Elemente neu beginnen. | kern 4.1 Nr. 2, 4.4 Nr. 2, 4.5 Nr. 1, E4, E11 |
| Z7 | Die Elemente laufen in der Reihenfolge ihrer Sammlung, und das Ergebnis hat diese Reihenfolge: bei Listen nach Index, bei Pools nach Platz, bei Events nach Position; die Wirkungen im Körper folgen ihr (EFFECT-16). Ohne `:wrap` läuft ein `for-each` über mehrere Sammlungen bis zur kürzesten; mit `:wrap true` bestimmt die erste die Länge, die weiteren werden im Kreis gelesen, und ist eine leer, ist das Ergebnis leer. `check` gibt einen Hinweis, wenn zwei Längen beim Übersetzen bekannt und verschieden sind (`W-HINWEIS-05`) und wenn `:wrap` bei nur einer Sammlung steht (`W-HINWEIS-06`). | kern 5.2 Nr. 1 und 2, W4 Regel 5 und 6, E11, ADR-0041 P5 |
| Z8 | Wer eine Sammlung übergibt, wo ein Element erwartet wird, bekommt `E-TYP-06` mit dem Vorschlag `for-each`: `(sin (list 0.0 1.0))`. Über Sammlungen wird nie geliftet; eine Typvariable steht dabei auch für eine Liste. | kern 5.1, 5.2 Nr. 3, W4 Regel 1, 3 und 4 |
| Z9 | Ein `for-each` über einen Pool läuft über die belegten Plätze, `:index` ist die Platznummer, das Ergebnis hat dieselbe Belegung. `count` zählt die belegten Plätze. `filter` leert Plätze, ohne zu verschieben. `append` füllt die niedrigsten freien Plätze in der Reihenfolge der neuen Elemente; die Generation steigt, der Zustand dort beginnt neu, und `(entered?)` ist wahr. Ist der Pool voll, verfallen die übrigen, und die Runtime warnt. Ohne `:init` ist ein Pool leer; mit `:init` ist jeder Platz belegt, Platz i mit dem Wert des Delegates für i. | kern 5.2 Nr. 4, 5.3 Nr. 4, 4.4 Nr. 2, E11, NE 5.2b Folge 1; `:init` ist Lesart aus E11 („`:init` freiwillig (sonst leer)“) und Befund N26.6 |
| Z10 | Eine `Seq` wird erst gespeichert, wo sie in einem `prev`, einem `send` oder einem Feld landet. `for-each` und `filter` über sie liefern wieder eine, `fold` und Aggregate verbrauchen sie. `(bounded xs n)` schneidet nach n Elementen ab, und die Runtime warnt. So baut `(mean (for-each [o nb] o.pos) :else b.pos)` keine Liste. | kern 5.1, 5.2 Nr. 5, E11, NE 5.2b Folge 1, Befund N26.3 |
| Z11 | Die Delegates von `filter`, `fold`, `iterate`, `iterate-until` und `iterate-all` bekommen die Codes des `fn`, `E-REIN-01` und `E-REIN-02`. `iterate-until` prüft zuerst: Erfüllt schon der Startwert die Bedingung, ist er das Ergebnis. Ohne `:max` ist es `E-SCHLEIFE-01` (F10). `iterate-all` liefert eine Liste der n+1 Stufen samt Startwert. Was an `iterate` ohne `:max` gilt, sagt P1 (4). | kern 5.3 Nr. 1, 9.1, E2, E10, ADR-0042 P1 |
| Z12 | `fold` und `iterate-until` sind die Grundoperatoren. Im Modell sind `filter` und `iterate` über `fold` geschrieben, `iterate` als `fold` über `(range n)`. | kern 5.3 Nr. 2, E2 („im Referenz-Interpreter als `fold` definiert“) |
| Z13 | Über eine leere Sammlung ergeben `sum` und `count` 0, `any` falsch und `all` wahr; diese vier haben kein `:else`. `mean`, `min-of` und `max-of` brauchen `:else` (`E-SAMMLUNG-01`, F62); sein Wert gilt, wenn die Sammlung leer ist. `:else` ist ein Argument und wird in jedem Tick gerechnet: Fehlt sein Wert, fehlt der des Aggregats, auch über eine Sammlung, die nicht leer ist; einen Fehler fängt es nicht. Ein Aggregat mit Delegate ist `E-SAMMLUNG-07`. `26-schwarm` schreibt noch `(mean nb (fn [o] o.pos) :empty b.pos)`, in Zeile 36 und 37, mit Delegate und dem alten Namen; die Entscheidung führt dort `E-SAMMLUNG-07` und `E-SAMMLUNG-01` als erwartet (ADR-0037). Der Code für die unbekannte Angabe `:empty` kommt mit den Signaturen. | kern 5.3 Nr. 3, E2, E9 Regel 16, E11 (mit N11), kern 1.1, NE 5.2b Regel 2 und 7, kern 10.4; die Werte über leere Sammlungen und dass die vier kein `:else` haben, sind Lesart: N11 (`nd-abschluss.md`) nennt `:else` an einem „Aggregat über eine leere Sammlung“, ohne zu sagen, an welchen |
| Z14 | „`for-each` braucht seine Sammlung. Fehlt sie, läuft kein Element, und alle Elemente bleiben bestehen: Das ist Pause, nicht das Ende der Instanz (E14 meint mit dem fehlenden Schlüssel eine vorhandene Sammlung ohne ihn). Fehlt das Ergebnis des Körpers für ein Element, fehlt das Ergebnis des `for-each`; die Zellen der anderen Elemente laufen weiter. Fehlt ein Durchlauf eines `fold`, fehlt der `fold`.“ Und: „Für `(entered?)` zählt ein Tick nicht, in dem ein Zweig oder ein Element nur deshalb nicht lief, weil ein Wert fehlte: Läuft danach dasselbe weiter, gibt es keinen Eintritt (Ergänzung zu E7).“ | NE 5.2b Regel 4 und 5, wörtlich; Regel 5 steht für Zweige schon als Kasten `missing-value-entry` in `46-entered` |
| Z15 | Wortgleich werden Regeln, je mit Beispielen: kern 4.5 Nr. 1 bis 5, 5.2 Nr. 1 bis 5, 5.3 Nr. 1 bis 4 und NE 5.2b Regel 4 und 5. Wo kern anders lautet als `befunde.md`, wird der Wortlaut dort die Regel: bei 4.5 Nr. 1 mit „(überall)“ aus E3, bei 4.5 Nr. 4 „`prev` im `for-each` über `(Events T)` ist ein Fehler“ aus E3 (was darüber hinaus gilt, sagt Z5), bei 5.2 Nr. 2 mit „mehrere Listen mit kürzester Länge“ aus E2 (dazu P4), bei 5.3 Nr. 2 mit „im Referenz-Interpreter als `fold` definiert“ aus E2 (Z12), bei 5.3 Nr. 4 mit „(Liste, `Seq` oder Pool)“ und „(Zahl verspätet im Fehlerstatus)“ aus E11, gelesen nach F4 und NE 5.2b Folge 1. Für einen Körper vom Typ `Unit` gilt statt 5.2 Nr. 1, 4 und 5 schon EFFECT-05 (ADR-0041); EFFECT-16 bleibt, wie es ist. Die Regeln kommen mit dem Pull Request dieses Pakets und sind mit deinem Merge `decided` (ADR-0043 Satz 8); was das Modell noch nicht zeigen kann (GPU-Pools, Raster, `neighbours`), steht an einem Kasten. | kern, Vorrede: „Der Wortlaut der Entscheidungen bleibt in `korpus/befunde.md`; bei Abweichung gilt er.“ AGENTS.md Regeln 8 bis 10; wie Z11 bei Werte und Typen und Z16 bei Reinheit |

### Z2 Die Warnung ohne `:key` (eigene Karte)

kern 4.5 Nr. 3: „Ohne `:key` gilt der Index, mit Warnung bei wechselnder Länge (E3, F15, W02).“ E3: „Ohne `:key` gilt der Index, mit Warnung bei wechselnder Länge.“ Z2 liest „wechselnde Länge“ als „Länge beim Übersetzen nicht fest“, so wie der Fall W02 die Warnung von `check` erwartet. Ob das den Satz verengt oder nur liest, ist zweifelhaft; darum bekommt Z2 eine Karte.

- **A** (Empfehlung) `check` warnt mit `W-ZUSTAND-02`, wenn der Körper Zustand hat und die Länge der Sammlung beim Übersetzen nicht feststeht; über einen Pool nicht, weil dort der Platz gilt.
- **B** Die Runtime warnt in jedem Tick, in dem sich die Länge gegen den vorigen Lauf geändert hat; `check` warnt nicht. W02 bekäme seine Warnung nicht mehr.
- **C** Beides: `check` wie A, und die Runtime wie B.

| Programm | A | B | C |
| --- | --- | --- | --- |
| `(for-each [x xs] (prev x 0))`, `xs` aus einem Port, in jedem Tick drei Elemente | `W-ZUSTAND-02` von `check` | keine Warnung | `W-ZUSTAND-02` von `check` |
| dasselbe, in Tick 5 vier Elemente | `W-ZUSTAND-02` von `check`; zur Laufzeit nichts | eine Warnung zur Laufzeit in Tick 5 | beides |
| `(for-each [i (range 8)] (prev i 0))` (G08) | keine Warnung | keine Warnung | keine Warnung |
| W02: `(for-each [b (port kinect bodies)] (smooth b.pos 0.2))` | `W-ZUSTAND-02`, wie W02 erwartet | `check` meldet nichts; W02 bekommt seinen Code nicht | `W-ZUSTAND-02` |

### Z5 Zustand über Events (eigene Karte)

E3 sagt: „`prev` im `for-each` über `(Events T)` ist ein Fehler.“ kern 4.5 Nr. 4 sagt: „Zustand im Körper eines `for-each` über Events ist ein Fehler (E3, F08).“ Nach der Vorrede von kern gilt bei einer Abweichung der Wortlaut der Befunde, und Z15 macht den von E3 zur Regel. Ob „`prev`“ dort für jeden Zustand steht, ist Lesart; die Probe meldet jeden Zustand.

- **A** (Empfehlung) Jeder Zustand im Körper ist `E-ZUSTAND-01`: `prev`, auch in einem aufgerufenen Operator wie `smooth` in F08, `every-when`, ein `for-each` mit Zustand, `(entered?)` in einem eigenen Zweig und nativer Zustand (was Zustand hat: ADR-0042 Z1).
- **B** Nur `prev` ist ein Fehler, wie E3 es sagt, auch in einem aufgerufenen Operator. Anderer Zustand hängt wie über einer Liste am Index oder am `:key` und lebt, solange der Schlüssel bei jeder Aktivierung vorkommt (kern 4.5 Nr. 2).

`noten` hat den Typ `(Events Note)`:

| Programm | A | B |
| --- | --- | --- |
| `(sum (for-each [n noten :key n.note] (smooth n.vel 0.1)))` (F08) | `E-ZUSTAND-01` | `E-ZUSTAND-01`: `smooth` hat ein `prev` |
| `(for-each [n noten :key n.note] (if (> n.vel 0.5) (entered?) false))` | `E-ZUSTAND-01` | gültig: je Notennummer wahr in dem Tick, in dem ihr Zweig zu laufen beginnt; kam die Note im Tick davor nicht vor, beginnt ihr Zustand neu |

### Beispiele zu den Folgerungen

Von Hand aus den Sätzen gerechnet, wie die übrigen Werte.

| Nr | Programm | Ergebnis |
| --- | --- | --- |
| Z1 | `(for-each [s strokes :key s.id] (let [n (+ (prev n 0) 1)] n))`; Strich 7 ist in Tick 1 bis 3 da, fehlt in Tick 4 und ist in Tick 5 wieder da | für Strich 7: 1, 2, 3, dann 1 in Tick 5. Steht der `for-each` in einem Zweig, der in Tick 4 nicht läuft: 4 in Tick 5 |
| Z2 | `(for-each [x xs] (prev x 0))` mit `xs` aus einem Port | `W-ZUSTAND-02`; über `(range 8)` kein Hinweis (G08) |
| Z3 | `:key s.w` mit `w` vom Typ `Float`; `:key s.aktiv` mit `Bool` | je `E-TYP-02` |
| Z4 | `(for-each [s strokes :key s.id] (* s.w 2.0))` | `W-HINWEIS-01` (W05); mit einem `prev` im Körper nicht |
| Z6 | `(let [a (+ (prev a 0) 1)] (for-each [x (list 1 2)] a))` in Tick 2 | `[2 2]`: Der Name außerhalb ist für alle Elemente derselbe |
| Z6 | `(for-each [s strokes :key s.id] (prev s.x 0.0))` | je Strich sein `x` aus dem vorigen Lauf; für einen neuen Strich 0.0, und `(entered?)` ist für ihn wahr |
| Z7 | `(for-each [i (range 5) c (list 1 2) :wrap true] c)` | `[1 2 1 2 1]`; ohne `:wrap` `[1 2]`, und `check` gibt `W-HINWEIS-05` |
| Z7 | `(for-each [x (list 1 2 3) y (list 1 2)] (+ x y))` | `[2 4]`, und `check` gibt `W-HINWEIS-05` |
| Z7 | `(for-each [x xs :wrap true] x)` | `W-HINWEIS-06` |
| Z8 | `(sin (list 0.0 1.0))` | `E-TYP-06`, mit dem Vorschlag `(for-each [x (list 0.0 1.0)] (sin x))` |
| Z9 | Pool mit vier Plätzen, belegt 0 (`age` 1.0) und 2 (`age` 2.5): `(count ps)`; `(for-each [p ps :index i] i)`; `(filter ps (fn [p] (> p.age 2.0)))` | 2; ein Pool mit 0 an Platz 0 und 2 an Platz 2 (unter P8 A; unter P8 B `E-SAMMLUNG-02`); Platz 0 wird leer, Platz 2 bleibt, nichts rückt nach |
| Z9 | `(pool Teilchen :capacity 3 :init (fn [i] (Teilchen :id i :pos (vec2 0.0 0.0))))` | drei belegte Plätze mit den Ids 0, 1 und 2; ohne `:init` ein leerer Pool |
| Z10 | `(bounded (list 1 2 3) 2)`; `(bounded (list 1 2 3) 5)` | `[1 2]`, und die Runtime warnt; `[1 2 3]` ohne Warnung |
| Z10 | `(prev xs (range 4))` | Die Zelle hält die Liste `[0 1 2 3]`. |
| Z11 | `(filter xs (fn [x] (> x (prev x 0))))` | `E-REIN-01` |
| Z11 | `(iterate-until 5 (fn [x i] (+ x 1)) (fn [x] (> x 3)) :max 10)`; dasselbe ohne `:max` | 5, der Startwert; ohne `:max` `E-SCHLEIFE-01` (F10) |
| Z11 | `(iterate-all 1 3 (fn [s i] (* s 2)))` | `[1 2 4 8]` |
| Z12 | `(iterate 1 3 (fn [s i] (* s 2)))` und `(fold 1 (range 3) (fn [s i] (* s 2)))` | beide 8 |
| Z13 | `(sum (list Int))`, `(count (list Int))`, `(any (list Bool))`, `(all (list Bool))` | 0, 0, falsch, wahr |
| Z13 | `(mean (list Float) :else 1.0)`; `(mean xs)` | 1.0; ohne `:else` `E-SAMMLUNG-01` (F62) |
| Z13 | `(mean xs :else y)` mit `xs` = `[2.0]` und `y` ohne Wert in diesem Tick | kein Wert |
| Z13 | `(mean nb (fn [o] o.pos) :else b.pos)` | `E-SAMMLUNG-07` |
| Z14 | der Zähler aus Z1; `strokes` hat in Tick 4 keinen Wert | für Strich 7: 3 in Tick 3, kein Wert in Tick 4, 4 in Tick 5; in Tick 5 ist `(entered?)` nicht wahr |
| Z14 | Der Körper scheitert in einem Tick für ein Element. | Der `for-each` hat in diesem Tick keinen Wert; die Zähler der anderen Elemente laufen weiter. |
| Z15 | die Sätze aus kern und NE, wortgleich | Ihre Beispiele sind die der Zeilen, die sie auslegen: 4.5 Nr. 1 und 2 bei Z1 und Z6, Nr. 3 bei Z2, Z3 und F2, Nr. 4 bei Z5; 5.2 Nr. 1 bei N1, Nr. 2 bei Z7, Nr. 3 bei Z8, Nr. 4 bei Z9, Nr. 5 bei Z10 und P13; 5.3 Nr. 1 bei Z11 und N7 bis N13, Nr. 2 bei Z12, Nr. 3 bei Z13, N19 und N20, Nr. 4 bei Z9, N5 und N25; NE 5.2b Regel 4 und 5 bei Z14. Zu 4.5 Nr. 5: `(for-each [x xs] (if (> x 0.0) (smooth x 0.1) (smooth x 0.1)))` gibt `W-ZUSTAND-01`. |

Neu sind diese Codes; die Zahlen schlage ich vor, damit Beispiele sie nennen können. `W-HINWEIS-04` ist schon vergeben (Probe W08), darum beginnen die neuen Hinweise bei `-05`.

| Code | wofür | wo |
| --- | --- | --- |
| `E-SAMMLUNG-03` | `:key` an einem Pool der CPU | P3 |
| `E-SAMMLUNG-04` | `for-each` über zwei Pools der CPU | P3 |
| `E-SAMMLUNG-05` | ein Pool oder Events neben einer zweiten Sammlung | P4 |
| `E-SAMMLUNG-06` | `:key` über einer `Seq` | P13 |
| `E-SAMMLUNG-07` | ein Aggregat mit Delegate; die Probe meldet das noch unter `E-SAMMLUNG-01`, das für F62 (`mean` ohne `:else`) bleibt | Z13 |
| `E-TYP-06` | Sammlung statt Element | Z8 |
| `E-TYP-07` | Element statt Sammlung | F4 |
| `W-HINWEIS-05` | zwei bekannte, verschiedene Längen ohne `:wrap` | Z7 |
| `W-HINWEIS-06` | `:wrap` an nur einer Sammlung | Z7 |

## Nicht in diesem Paket

| Punkt | wohin |
| --- | --- |
| Was auf der GPU nicht geht (kern 9.2): `:key` am GPU-Pool, `fold` über einen GPU-Pool (`E-GPU-09`), Speichern im GPU-Körper (`E-GPU-04`), eine CPU-Liste im GPU-Körper mit Obergrenze (V4), `neighbours`, `send` und native Operatoren pro Element, `Id` im GPU-Pool, Zustand über einer `Seq` auf der GPU; Probe NR12 `(List Emitter :max 8)` und NR13 (Listen im GPU-Körper) | Raster und GPU (kern 6) |
| Wie eine Warnung aus einem GPU-Körper ankommt (E11: Ereignisse aus dem Pool nur als Zahl über `readback`); `:max` an `iterate` im Shader und über Raster (kern 6.3 Nr. 2, F52) und an einem `defop`, den CPU und GPU aufrufen | Raster und GPU |
| Aggregate über Raster und `:else` an `mean` über ein Raster (Probe R2); `(Seq T :max n)` (N26.2); `(range n :max m)` in `02-partikel` (K15), eine `Seq` der CPU mit Obergrenze, die an einen GPU-Pool angehängt wird | Raster und GPU |
| `(Array T n)` mit der Größe im Typ: `readback` mit einer Dimension (E10), der Port `(Array Vec2 40)` in `33-schritte`, dem eine Liste gesendet wird, `(Array Float 8)` in `04-audio`, das Ergebnis eines `defnative` in `23-auswege` | Raster und GPU (E10); die Typen mit Größe mit K20 |
| Maps: Reihenfolge, `for-each` über eine Map, `entries` (N31.5, N31.6) | NM |
| Binder, die zerlegen: `[[zone liste] (entries gruppen)]` in `31-daten` (N31.7); das Modell hält an einem Binder, der kein Name ist | NH |
| `flatten` und ein `for-each`, das Listen zusammenfügt (N31.3); `retain`, `remove-where`, `update-where`, `first`, `at!`, `set-at` und die anderen Operatoren auf Listen | NM |
| `with` (K13) | Records, NM |
| eine Kurzform, ein gescheitertes Element zu überspringen (NE) | NM |
| ein `:key`, das etwas aus der Umgebung liest: Vorschlag eines Hinweises von `check` (kern 10.3) | NM |
| `collect` in `39-kalibrierung`, eine Schleife im Prozess, die Werte sammelt (N39.2) | NI |
| ein Wert, der mit Zustand von Element zu Element geht: Seit E2 gibt es dafür keine Form (Nebenbefund in NF Schritt 1, vorgemerkt in kern 10.3) | eine eigene Frage an den Kern, wenn ein Programm sie braucht |
| Elemente beim Swap: Zuordnung nach Schlüssel, geänderter `:key` oder geänderte Platzzahl setzt zurück (E3), Tausch zweier Elemente | ND |
| Was die Laufzeit hält: persistente Listen und Maps, In-place (E8), die Zuordnung bei `:key` im Sample-Takt (E8), Speicher einer Region freigeben (E3) | Laufzeit und Blueprint |
| Der Code für einen Aufruf mit zu vielen oder zu wenigen Argumenten, etwa `(range 0 6)` in `09-licht` und `projekt/licht`, und für eine unbekannte Angabe wie `:empty` in `26-schwarm` | die Signaturen (Kasten `signatures`) |

## Belege

- Korpus und Probe: 161 Dateien `.fuga`, 82 unter `korpus/` (mit `korpus/fehler` und `korpus/projekt`) und 79 unter `probe/v2/neu`. Gezählt mit einem Leser für die Klammern, Kommentare ausgenommen.
- `for-each`: 63 in 38 Dateien, 61 mit einer Sammlung, zwei mit zweien (`33-schritte` mit zwei Listen, F59 mit zwei Pools). `:key` steht zehnmal an einem `for-each`, keines über einer `Seq`; `:index` zweimal, `:wrap` nie; jeder Körper ist ein einzelner Ausdruck. Über Events laufen die beiden in `01-julia`, `15-strich-leben` und `projekt/welt`, die `merge` zusammenführt, dazu `19-fehler`, `34-protokolle` und `35-speichern` mit einem Körper vom Typ `Unit` und F08.
- `fold`: 32 Aufrufe, alle mit dem Startwert vorn, einmal mit `|>` (`16-abend`). `iterate-until`: 7 Aufrufe, alle mit `(fn [m i] …)`, alle außer F10 mit `:max`. `iterate`: 5 Aufrufe, 4 mit zwei Parametern im Delegate; auf der CPU keiner mit einer Schrittzahl, die kein Literal ist.
- `append`: fünfmal mit einem Element (`01-julia` Zeile 44, `15-strich-leben` 63, `18-klang` 63, `projekt/welt` 22, F05 7), zweimal mit einer Sammlung (`02-partikel` 33, `31-daten` 33). `range` mit zwei Argumenten: `09-licht` Zeile 17 und 18, `projekt/licht` 5 und 6. `:overflow`: nie.
- Vektoren in eckigen Klammern, Bindungen ausgenommen: 162 als Angabe einer Deklaration oder Definition in 76 Dateien (`:range` 53, `:out` 43, `:in` 18, `:do` 9, `:size` 9 und andere), zehn in Ausdrücken in drei Programmen (`13-geraet` acht, `28-ledraum` einer, `37-last` einer).
- `05-raymarch`: Einer Ebene 0.6 unter der Kamera nähert sich ein Strahl, der im Winkel θ nach unten läuft, in jedem Schritt um den Faktor 1 − sin θ; ein Treffer verlangt weniger als 0.001. In 96 Schritten trifft er erst ab etwa 3,7 Grad, und unter etwa 1,65 Grad endet er vorher an `(> m.dist 20.0)`. Dazwischen erreicht er `:max` in jedem Bild. Gerechnet für eine Kamera in Höhe der Kugelmitte, ohne die Kugel.
- `spec.py run` auf `main` 610e1d2: `(for-each [x (list 1 2 3)] (* x 2))` ergibt „not determined library: Form for-each“; `(sum (list 1.0 2.0))`, `(iterate 1 3 (fn [s i] (* s 2)))`, `(append (list 1 2) (list 3 4))`, `(range 3)` und `(fold 0 [1 2 3] (fn [a x] (+ a x)))` ergeben „not determined library: Operator …“; `[1 2 3]` ergibt „not determined values: Klammer [“. Die drei Rechnungen aus P7 rechnet es: 0.0, 2.0 und 1.0.
- `spec.py check` auf 610e1d2: „Result: ok“, 832 Beispiele ok, Wortlaut 154 von 154, Siegel 40 von 40; Korpus: 72 Programme nicht bestimmt, von 88 Fehlerfällen 8 mit ihrem Code und 80 nicht bestimmt, F12 mit dem, was ADR-0039 erwartet. `spec.py sources`: 22 von 110 nummerierten Sätzen haben eine Regel, aus 4.5, 5.2 und 5.3 keiner. Die erste Fassung dieses Dokuments war an 67f9c04 geprüft; seitdem kamen die Records von ADR-0036, ADR-0037 und ADR-0040 auf `main` und die Entscheidungen ADR-0043 bis ADR-0049. Geändert hat das hier die Verweise auf Regeln und Records.
- Gegenprobe: Ein Agent mit frischem Blick hat die erste Fassung gelesen und 24 Einwände gebracht; diese Fassung hat sie eingearbeitet. Dadurch geändert: die Empfehlung zu P1 (1) und (4), F4 als zwei Lesarten, P3 mit E3, P8 mit `Id`, die Zählung in P9, die Tabelle in P11, die Ordnung in P12, Z5, Z11, Z13, Z14 im Wortlaut und Z15 mit den Unterschieden zwischen kern und `befunde.md`. Neu sind P13 und die Codes `E-TYP-07`, `E-SAMMLUNG-06` und `-07`; die Hinweise heißen jetzt `W-HINWEIS-05` und `-06`.
- Review der Einteilung vor der ersten Karte (ADR-0047 Satz 3): Ein Agent mit frischem Kontext hat am 11.12.2026 gegen 12:15 UTC jeden Punkt dieses Dokuments an c66083c gegen den entschiedenen Text gehalten und 16 Einwände gebracht, 7 davon zwingend. Eingearbeitet: P6, P10 und Z2 bekommen eine Karte (zwanzig statt siebzehn); P4 nennt den Wortlaut von E2 und W4 Regel 5 und ist ein Zweifel; F2 nennt kern 4.5 Nr. 2; der Index geht an den Schritt-Delegate, nicht an die Bedingung von `iterate-until` (P2, N13); N16 nimmt zwei Pools aus; fehlende Hinweise in Z7 und N3; eine dritte Antwort zu P1 Teil 3; P11 B nennt E11; F4 B nennt `E-TYP-06`; Z9 nennt P8; Z13 als Lesart; Z15 mit E2 bei 5.2 Nr. 2 und 5.3 Nr. 2 und mit NE 5.2b Regel 5; `E-SAMMLUNG-07` sagt, was es von `E-SAMMLUNG-01` trennt.

## Was danach passiert

Die Karten kommen eine nach der anderen in der Reihenfolge der Einteilung, jede mit einer Nachricht, die ihre Beispiele nennt. Jede Wahl schreibe ich sofort mit Datum und Uhrzeit in den Text des Pull Requests. Ab der ersten Karte ändert sich an diesem Dokument nur noch sein Ende: Was eine Wahl anders macht als hier, steht in einem Nachtrag mit Datum und Uhrzeit. Danach bringt derselbe Pull Request alles Übrige (ADR-0043 Satz 6): die Entscheidung ADR-0051 mit deinen Antworten, jedem Satz, der eine Regel wird, und jedem Punkt ohne Karte; die Regeln in `48-for-each` und `64-collections` mit ihren Beispielen; den Code für `for-each`, `filter`, `fold`, `range`, die `iterate`-Formen, `append` und die Aggregate. Was Typen, Records oder Enums braucht, die das Modell noch nicht rechnet, hält an einem Kasten; wo dieses Dokument für ein solches Beispiel ein Ergebnis nennt, nennen die Entscheidung und „For Johannes“ es als Abweichung. Was die GPU betrifft, gehört nicht zum Paket. Der Pull Request ist Klasse C. Mit deinem „merge PR n“ für ihn ist das Paket entschieden, und seine Regeln sind `decided` (ADR-0043 Satz 8 und 9). Raster und GPU baut darauf auf.

## Wortlaut der neuen Sätze

Jeder Satz wird eine Regel und sagt nur, was die Empfehlung sagt; so zitiert ihn die Entscheidung im Pull Request des Pakets. Der Wortlaut bekommt keine eigene Karte (ADR-0047 Satz 2), außer N2 und N3, die selbst Konflikte sind. Wählst du auf einer Karte eine andere Antwort, steht der neue Wortlaut in einem Nachtrag am Ende, bevor gebaut wird. Die Spalte „mehr als in der Empfehlung“ nennt, was ein Satz über die Empfehlung hinaus festlegt oder was neben ihm gilt; die letzte Spalte ein Beispiel mit Ergebnis, von Hand gerechnet. Die Folgerungen Z1 bis Z15 stehen schon als Sätze in ihrer Tabelle, ihre Beispiele darunter.

| Nr | zu | Satz | mehr als in der Empfehlung | Beispiel |
| --- | --- | --- | --- | --- |
| N1 | F1 | Hat der Körper eines `for-each` nicht den Typ `Unit`, hat sein Ergebnis die Art seiner ersten Sammlung: über eine Liste eine Liste, über Events Events, jedes an der Position seines Elements in der Tick-Ordnung. | „nicht den Typ `Unit`“ grenzt gegen EFFECT-05 ab; Pool und `Seq` sagt kern 5.2 Nr. 4 und 5 schon | `(for-each [x (list 1 2 3)] (* x 2))` ergibt `[2 4 6]`; `(for-each [e pen] 1)` mit zwei Events e1 und e2 ergibt Events `1` und `1` an deren Positionen |
| N2 | F1 | `merge` führt Events jeder Herkunft in der Tick-Ordnung zusammen; stehen zwei an derselben Position, kommt zuerst das aus dem früheren Argument. | Folge 2 unter F1 A; eigene Karte | die Tabelle unter N2 |
| N3 | F2 | Haben mehrere Elemente denselben Schlüssel, hat jedes einen eigenen Zustand nach seinem Rang unter den Gleichen: das erste den des Schlüssels, das zweite den des zweiten Elements mit diesem Schlüssel, und so fort. | der Rang zählt auch bei `new-id` und beim Swap (Folge 1 unter F2 A); eigene Karte | die Tabellen unter F2 und N3 |
| N4 | F3 | Eine `Seq` hat den Typ einer Liste; dass sie begrenzt ist und nicht gespeichert wird, leitet der Compiler ab. | `(Seq …)` als Typ ist damit unbekannt (ADR-0036 Z10) | `(range 4)` hat den Typ `(List Int)`; `(defop f [(xs (Seq Int))] -> Int (count xs))` ist ein Fehler, unbekannter Typ (TYPE-09) |
| N5 | F4 | `(append xs ys)` hängt die Elemente der Sammlung `ys` an `xs` an, an einen Pool in die niedrigsten freien Plätze. |  | `(append (list 1 2) (list 3 4))` ergibt `[1 2 3 4]`; den Pool zeigt die Tabelle unter F4 |
| N6 | F4 | Steht an der Stelle von `ys` ein Element, ist es `E-TYP-07`, mit dem Vorschlag `(list …)`. | der Code | `(append (list 1 2) 3)` ist `E-TYP-07`, mit dem Vorschlag `(list 3)` |
| N7 | P1 | Ist `iterate-until` nach `:max` Schritten nicht fertig, ist sein Wert die Stufe nach `:max` Schritten. | ohne Warnung; eigene Karte (P1 Teil 1) | `(iterate-until 0 (fn [x i] (+ x 1)) (fn [x] (> x 100)) :max 5)` ergibt 5 |
| N8 | P1 | Ist die Schrittzahl von `iterate` größer als `:max`, macht es `:max` Schritte, und die Runtime warnt. |  | `(iterate 1 n (fn [s i] (* s 2)) :max 8)` ergibt bei n = 10 den Wert 256, und die Runtime warnt |
| N9 | P1 | Eine Schrittzahl unter null zählt wie null. | gilt auch für `(range n)`; eigene Karte (P1 Teil 3) | dasselbe ergibt bei n = −2 den Wert 1; `(range -1)` ist leer |
| N10 | P1 | Auf der CPU ist `:max` an `iterate` freiwillig, auch wenn die Schrittzahl kein Literal ist. | eigene Karte (P1 Teil 4) | `(iterate 1 (count xs) (fn [s i] (* s 2)))` mit `xs` = `[7 7 7]` ergibt 8 |
| N11 | P1 | `(range n)` liefert die ganzen Zahlen von 0 bis n − 1 in aufsteigender Folge. | aufsteigend | `(range 3)` ist `[0 1 2]`, `(range 0)` ist leer |
| N12 | P2 | Der Index eines `for-each` beginnt bei 0. | auch die Platznummer eines Pools; zu P2, dessen Karte nur nach den Delegates fragt | `(for-each [x (list 5 6 7) :index i] i)` ergibt `[0 1 2]` |
| N13 | P2 | Der Schritt-Delegate von `iterate`, `iterate-until` und `iterate-all` bekommt den Wert und die Zahl der Schritte davor; die Bedingung von `iterate-until` bekommt nur den Wert. | eigene Karte (P2) | `(iterate 1 3 (fn [s i] (+ s i)))` ergibt 4 |
| N14 | P3 | `:key` an einem `for-each` über einen Pool mit `:domain :cpu` ist `E-SAMMLUNG-03`. | der Ausweg in kern 9.2 nennt nur noch Platz und Generation; eigene Karte (P3) | `(for-each [p ps :key p.id] p)` mit einem CPU-Pool `ps` ist `E-SAMMLUNG-03` |
| N15 | P3 | Ein `for-each` über zwei Pools mit `:domain :cpu` ist `E-SAMMLUNG-04`. | eigene Karte (P3) | `(for-each [p ps q qs] p)` mit zwei CPU-Pools ist `E-SAMMLUNG-04` |
| N16 | P4 | Steht in einem `for-each` neben Events eine zweite Sammlung oder neben einem Pool eine Liste oder `Seq`, ist es `E-SAMMLUNG-05`. | Listen und `Seq` dürfen nebeneinander stehen; Vorschlag `:index` oder `(prev p.feld start)`; eigene Karte (P4) | `(for-each [e pen i (range 3)] i)` mit Events `pen` ist `E-SAMMLUNG-05` |
| N17 | P5 | Ein Enum ist ein Schlüssel, wenn jeder Payload jedes seiner Fälle ein Schlüssel ist. | eigene Karte (P5) | `:key x.ziel` mit `(defenum Ziel (Wand (nr Int)) (Boden))` ist gültig, `:key x.ton` mit `(defenum Ton (Hz (f Float)))` ist `E-TYP-02` |
| N18 | P6 | Zustand im Ausdruck hinter `:key` ist `E-REIN-01`, eine Wirkung dort `E-REIN-02`. | Lesen bleibt erlaubt; eigene Karte (P6) | neben `(defop zaehle [] -> Int (let [n (+ (prev n 0) 1)] n))` ist `(for-each [s strokes :key (zaehle)] s)` `E-REIN-01`, `(for-each [s strokes :key (do (send s.id -> log) s.id)] s)` ist `E-REIN-02`, `:key (+ s.id versatz)` ist gültig |
| N19 | P7 | `sum` und `mean` addieren Nachbarn paarweise, Stufe für Stufe, und ein übriges letztes Element geht unverändert eine Stufe höher. | `min-of` und `max-of` vergleichen im selben Baum | `(sum (list 100000000.0 1.0 -100000000.0 1.0))` ergibt 0.0; `(sum (list 1 2 3))` ergibt 6 |
| N20 | P7 | `mean` teilt diese Summe durch die Zahl der Elemente. | über `Int` zur Null hin gerundet (NUM-13) | `(mean (list 1 2) :else 0)` ergibt 1, `(mean (list 1.0 2.0) :else 0.0)` ergibt 1.5 |
| N21 | P8 | Ein Pool trägt Werte fester Größe: im GPU-Pool Texel-Typen und Records daraus, im CPU-Pool auch `Id`. | ein `for-each` mit einer Zahl im Körper ergibt einen Pool von Zahlen; eigene Karte (P8) | `(sum (for-each [p ps] p.age))` über einen Pool, belegt 0 mit `age` 1.0 und 2 mit 2.5, ergibt 3.5 |
| N22 | P9 | In einem Ausdruck ist `[a b c]` die Liste `(list a b c)`. | Angaben von Deklarationen und Definitionen regelt der Satz nicht | `(count [1 2 3])` ergibt 3; `(prev xs [])` ist `E-TYP-01` |
| N23 | P10 | `(fold start xs f)` ruft `f` mit dem Wert bisher und jedem Element von `xs` in dessen Reihenfolge, beginnend mit `start`. | eigene Karte (P10) | `(fold 10 (list 1 2) (fn [a x] (- a x)))` ergibt 7, gerechnet als `(- (- 10 1) 2)` |
| N24 | P11 | Die eingebauten Operatoren über Sammlungen gehören zur Bibliothek und nehmen die Arten, die kern 5 und E11 ihnen nennen. | die Tabelle unter P11; das Interface bleibt NJ (NR-41); eigene Karte (P11) | `(count ps)` mit einem CPU-Pool, belegt 0 und 2, ergibt 2 |
| N25 | P12 | Ist ein Pool mit `:overflow :ring` voll, ersetzt ein neues Element das, dessen Platz am längsten belegt ist. | die Ordnung des Belegens: `:init` nach Platz, dann jedes `append` nach seinen Elementen | das Beispiel unter P12: Nach Tick 6 bleiben g, h und i |
| N26 | P13 | Ein `:key` an einem `for-each` über eine `Seq` ist `E-SAMMLUNG-06`. | Vorschlag: über die Liste laufen, aus der die Folge kommt; eigene Karte (P13) | `(for-each [b (bounded bodies 8) :key b.id] b)` ist `E-SAMMLUNG-06` |

## Nachtrag vom 11.12.2026, 12:45 UTC

Die Entscheidung dieses Pakets heißt ADR-0052, nicht ADR-0051, wie es „Was danach passiert“ und die Karte zu P11 sagen: Die Nummer ADR-0051 war schon für die Antwort auf NR-53 (Punkt und Leerraum) vergeben. Am Inhalt ändert das nichts. Der Nachtrag kam nach der letzten Karte; unter ihm stand keine Wahl.
