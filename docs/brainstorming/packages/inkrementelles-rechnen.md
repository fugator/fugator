# Inkrementelles Rechnen: Fragen zum Entscheiden

Paket Inkrementelles Rechnen, [Issue #244](https://github.com/fugator/fugator/issues/244). Stand vor der ersten Karte: 16.12.2026, geprüft an `main` bei 79d2b79; am 17.12.2026 nachgeprüft an `main` bei b77987e, wo jedes Programm dieses Dokuments dasselbe gibt und die genannten Stellen aus Korpus und Szenarien unverändert sind. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Worum es geht

**Umfang.** Das Paket bringt „Rechnen nur bei Änderung“ in die Spezifikation: wann ein Tick etwas neu rechnet, das keinen Zustand hat, was davon zugesagt ist und woran man es sieht. Entschieden ist das seit dem 03.12.2026 (NF Schritt 3, erster Teil, `nf-abschluss.md` Abschnitt 5: „Johannes zur zweiten Fassung: "passt so"“). Zum Paket gehören:

- `kern.md` 7 Nr. 14 bis 18: Rechnen nur bei Änderung, Klein, Je Kontext, Zustand und Wirkungen bleiben, Fehler bleiben nicht stehen;
- der erste Satz von `kern.md` 7 Nr. 13, „Gerechnet wird nur, was in diesem Tick gebraucht wird“, und die Sätze von Nr. 13, die noch keine Regel tragen. Das Modell rechnet heute jede Bindung eines `let`, auch eine, die niemand braucht; [[LET-16]], [[EFFECT-08]], ADR-0053 und ADR-0054 sagen das ausdrücklich;
- die elfte Invariante „Gehalten gleich“ (`nf-abschluss.md` Abschnitt 5, Punkt 1) als Zusage ZS-30;
- was `explain` und `check` darüber zeigen (`kern.md` 6.5 und 9.3, Nachträge vom 03.12.2026; `nf-abschluss.md` Abschnitt 5, Punkt 11) und die abgeleitete Eigenschaft „klein“ (`kern.md` 9.4);
- der Kasten `smallness` in 64-collections, an dem heute vier Beispiele anhalten: die von [[COLL-55]] und [[COLL-56]] (decided), das Beispiel am Kasten selbst und eines im Kapitel 54-types.

**Stand.** Auf `main` bei 79d2b79 rechnet das Modell in jedem Tick alles, was der Prüfer durchlässt, jede Bindung eines `let` eingeschlossen ([[LET-05]], Funktion `eval_let`). Was neu gerechnet wird und was stehen bleibt, kennt es nicht. `python model/spec.py sources` zählt für `kern.md` 7 zwanzig Sätze; sieben haben eine Regel, zwei weitere über ihre Quellen, und keiner von Nr. 14 bis 19 hat eine. Nr. 13 zählt, weil [[IF-02]] seinen zweiten Satz zur Hälfte trägt. Zu

```fuga
(let [a (* 340282346638528859811704183484516925440.0 2.0)]
  1)
```

sagt `spec.py run` `not determined  non-finite: * mit 3.4028234663852886e+38 und 2.0 ergibt Unendlich`, obwohl niemand `a` braucht; ADR-0054 zeigt genau dieses Programm unter „Beispiele“ und sagt dazu: „Ob `a` gerechnet wird, sagt `kern.md` 7 Nr. 13 ("Gerechnet wird nur, was in diesem Tick gebraucht wird"), und das setzt das Modell noch nicht um.“

**So liest du es.** Nach ADR-0079 bekommt eine Karte nur, was man beim Schreiben oder auf der Bühne spürt. Dieses Paket handelt davon, was der Rechner wann rechnet. Nach der elften Invariante ändert das keinen Wert, keinen Zustand, keinen Fehler und keine Wirkung; es ändert Rechenzeit und Speicher. Deshalb bekommt kein Punkt von sich aus eine Karte (Abschnitt „Einteilung“). Du entscheidest alles mit dem Merge des Pull Requests dieses Pakets; die Entscheidung und „For Johannes“ nennen dann jeden Punkt einzeln mit den Regeln, in die er eingeht (ADR-0047 Satz 4). Einen Punkt, den du auf einer Karte willst, bekommst du auf einer Karte (ADR-0079 Satz 5). Am 17.12.2026 um 10:48:47 UTC hast du auf die Frage, welche Punkte du auf Karten entscheiden willst, „F2 und F3 als Karten“ gewählt; F2, F3a und F3b bekommen deshalb je eine Karte, in dieser Folge. Die Werte in den Beispielen habe ich mit `spec.py run` auf `main` gerechnet, wo das Modell heute schon rechnet, sonst von Hand aus den Sätzen. Was läuft und was steht, rechnet das Modell heute nicht; das steht von Hand aus den Sätzen da. Was ich lese, ohne dass ein Satz es sagt, heißt „Lesart“. Zu den Wörtern: „steht“ heißt, ein Wert bleibt vom letzten Mal (`nf-abschluss.md`: „gehalten und "steht" (ein Wert bleibt vom letzten Mal)“); „hält an“ heißt, das Modell bestimmt nichts; „hält genau“ ist der Wortlaut von `kern.md` 7 Nr. 20 über `every-when`.

**Was entschieden ist und was du hier siehst.** Den Wortlaut der Entscheidung hält `nf-abschluss.md` Abschnitt 5 fest; `kern.md` 7 Nr. 13 bis 18 schreibt ihn zusammen und lässt dabei einiges weg (Z2). Wo beide dasselbe sagen, zitiere ich `kern.md`, weil `check` den Wortlaut einer Regel mit der Quelle `kern 7 Nr. 14` dort sucht. Wo nur `nf-abschluss.md` einen Satz hat, zitiere ich ihn von dort. Neu formuliert, und damit erst mit deinem Merge entschieden, sind nur die Sätze unter „Neuer Wortlaut“ (N1 bis N7).

**Zusagen.** Neu ist ZS-30 „Gehalten gleich“. [[ZS-10]] (Noch einmal gleich) und [[ZS-19]] (Nie im selben Tick) bleiben, wie sie sind: Ein Tick, der nur rechnet, was gebraucht wird, ergibt bei jeder Wiederholung dasselbe. Die fünf Gesetze [[ZS-20]] bis [[ZS-24]] vergleichen Werte und Fehler zweier Programme. Mit F4 bekommen manche kleinen Programme Werte, die heute anhalten, weil eine Bindung, die niemand braucht, nicht mehr gerechnet wird; die Gesetze sehen dann mehr Fälle, und keiner ihrer Sätze hängt daran, ob etwas gerechnet wird, das niemand braucht. Ob einer der neuen Fälle ein Gesetz verletzt, zeigt erst `check` am Bau. ZS-25 spricht über Islands und bleibt unberührt.

## Einteilung: welche Punkte eine Karte bekommen

Eine Karte bekommt ein Punkt nur, wenn ein Programm eines Szenarios oder des Korpus unter seinen Antworten einen Fehler bekommt oder nicht, oder anders aussieht, klingt oder abläuft; ein Unterschied, den nur eine Messung zeigt, zählt nicht (ADR-0079 Sätze 1 und 2).

Was neu gerechnet wird, ändert nach der elften Invariante keinen Wert, keinen Zustand, keinen Fehler und keine Wirkung („Gehalten gleich“, Z1). Es ändert, wie lange ein Tick rechnet und wie viel Speicher stehen bleibt. Ob das auf der Bühne als Ruckeln zu sehen ist, hängt am Rechner und an der Größe der Daten; ich zähle es nach Satz 2 als Messung. Was man vom Rechnen spürt und was entschieden ist, fragt das Paket nicht neu: dass ein Fehler in etwas, das niemand braucht, in diesem Tick nicht existiert (`kern.md` 7 Nr. 13; als Regel bringt den Satz erst INCR-04, und der Prüfer meldet dort trotzdem, [[IF-03]], [[ADR-0019]]), dass eine Wirkung in jedem Tick ihres Kontexts geschieht ([[EFFECT-09]]), dass Zustand läuft, auch wenn niemand ihn braucht (`kern.md` 4.1 Nr. 6, [[PREV-03]]), und dass nach einem Defekt von selbst zurückkehrt, was wieder geht (Nr. 18).

| Punkt | Art | Karte | warum |
| --- | --- | --- | --- |
| F1 Wie das Modell zeigt, was läuft und was steht | Wurzel | keine | trägt fast jede Regel des Pakets; kein Programm der Bühne ändert sich |
| F2 Was auf der GPU klein ist | Konflikt zwischen `kern.md` 7 Nr. 14 und Nr. 15 | Karte 1, auf dein Verlangen (ADR-0079 Satz 5) | ändert, was zugesagt ist, nicht was zu sehen ist. Mit dem Hinweis aus F3 bekommen SZ-08 und SZ-10 unter B Hinweise, unter A keine. Ein Hinweis ist kein Fehler; ob er als Spüren beim Schreiben zählt, sagt ADR-0079 nicht, und im Zweifel wählt das Dokument nichts (ADR-0079, „Folgen“) |
| F3 Wie `check` den Hinweis findet, dass etwas in jedem Tick läuft | Zweifel an zwei Stellen, die die Raten nicht regeln (F3a Zelle, F3b `every-when`) | Karte 2 (F3a) und Karte 3 (F3b), auf dein Verlangen | unter den Antworten bekommen 36-bedienung, 18-klang und SZ-12 einen Hinweis oder keinen; wie bei F2 kein Fehler |
| F4 „Gebraucht in diesem Tick“ im Modell | Wurzel | keine | entschieden; ändert Urteile des Modells, nicht die Bedeutung eines Programms |
| F5 Ob `Bool` klein ist | Konflikt zwischen dem Wortlaut von `kern.md` 7 Nr. 15 und seinem Sinn | keine | ändert nur, was zugesagt ist |
| P2 bis P12 | kleine Fragen | keine | folgen entschiedenem Text; jede nennt ihr Vorbild |
| T1 bis T4 | Fragen an die Werkzeuge | keine | sagen nichts über Fuga |
| Z1 bis Z8 | Folgerungen | keine | entschiedener Text, der Regel wird, oder was daraus folgt |
| N1 bis N7 | neuer Wortlaut | keine | sagen, was F2, F3, F5 und P7 empfehlen, und die beiden Hinweise |

## Was schon gilt

| Was gilt | Quelle | Regeln auf `main` |
| --- | --- | --- |
| Eine Form braucht ihre Bedingung und nur den Zweig oder Körper, der läuft | `kern.md` 7 Nr. 13 | [[IF-02]] |
| Der Prüfer meldet auch, was er in einem Zweig, der nie läuft, und in einer Bindung, die niemand braucht, findet; Nr. 13 spricht vom Rechnen im Tick | ADR-0019 | [[IF-03]] |
| Ob der Ausdruck an `_` gerechnet wird, sagt `kern.md` 7 Nr. 13 | ADR-0036 P6 | [[LET-16]] (proposed) |
| Eine Wirkung ist eine Wurzel dessen, was gerechnet wird | ADR-0041 Z5 | [[EFFECT-08]] (proposed) |
| Eine Wirkung geschieht in jedem Tick, in dem ihr Kontext läuft, auch wenn sich ihr Wert nicht geändert hat | ADR-0041 Z3, aus `kern.md` 7 Nr. 17 | [[EFFECT-09]] (proposed) |
| Die Wirkungen eines Ticks folgen ihrer Stelle im Text, gleich in welcher Reihenfolge gerechnet wird | ADR-0041 | [[EFFECT-14]] |
| Zustand existiert, solange sein Kontext existiert, und läuft nur, wenn der Kontext aktiv ist | `kern.md` 4.1 Nr. 6, erste beiden Sätze | [[PREV-03]]; den Nachtrag vom 02.12.2026 („Ob Zustand läuft, hängt nie daran, ob jemand seinen Wert braucht oder ansieht.“) trägt keine Regel, er wird INCR-27 |
| Der Startwert eines `prev` ist ein fauler Ausdruck; er wird nur berechnet, wenn ein Leser keinen vorigen Wert findet | `kern.md` 4.1, E6 | [[PREV-06]] |
| `every-when`: Der Körper läuft bei der ersten Aktivierung und in jedem Tick, in dem `c` wahr ist; dazwischen bleibt der Wert | `kern.md` 7 Nr. 9 | [[EVERY-02]] |
| Lesen ist ein Eingang am Ort des Aufrufs; was ein Operator liest, leitet der Compiler ab | ADR-0042 | [[PURE-51]], [[PURE-52]] |
| Eine Funktion hängt nur an den Argumenten und an dem, was sie an ihrem Ort einfängt und liest; ein Operator in ihr liest, wo er aufgerufen wird | `kern.md` 3 Nr. 4 | [[FN-04]], [[FN-11]] |
| Was rekursiv ist | ADR-0042 | [[PURE-25]] |
| `:key` ohne Zustand im Körper gibt `W-HINWEIS-01`, außer im Körper bleibt etwas je Element stehen | ADR-0052 Z4 | [[COLL-55]], [[COLL-56]] |
| Ein Tick, dessen Argument steht, ergibt bei jeder Wiederholung dasselbe, auf der CPU auf das Bit | N1, zehnte Invariante | [[ZS-10]] |

## Wurzeln und Konflikte

Keiner dieser Punkte bekommt von sich aus eine Karte (ADR-0079 Satz 4); F2 und F3 bekommen sie, weil du sie verlangt hast (Satz 5). Jeder nennt die empfohlene Antwort und ihren Grund.

### F1 Wie das Modell zeigt, was läuft und was steht (Wurzel)

**Warum es offen ist.** Die Sätze von Nr. 14 bis 17 sprechen über das Rechnen, nicht über Werte. `nf-abschluss.md` sagt im Befund 1: „Ob etwas neu gerechnet wird, lässt sich an Werten nicht sehen. Ein reiner Ausdruck ist eine Funktion seiner Eingänge, und seit Schritt 2 kennt der Compiler alle. Zu sehen ist es an der Zeit und am Speicher.“ Ein Beispiel, das nur Werte zeigt, scheitert deshalb nie, wenn das Modell hier falsch rechnet, und `mutation.py` fände jede Zeile dieses Codes überlebend. Entschieden ist, wo man es sieht: „Dazu zeigt `explain` je Ausdruck, der nicht klein ist, wie oft er läuft und warum“ (`kern.md` 6.5, Nachtrag), und die elfte Invariante ist „als Test“ entschieden: „Ein Lauf, der in jedem Tick alles neu rechnet, ergibt bei denselben Ticks dasselbe wie einer, der stehen lässt“. NM hat dazu „ein Zähler "wie oft gerechnet" je Ausdruck für Tests“ bekommen. Offen ist, was davon das Modell rechnet.

**Antworten.**

- **A (Empfehlung) Bericht und zweiter Lauf.** Das Modell führt je Ausdruck, der nicht klein ist, und je Kontext Buch, was er in jedem Tick tut: er läuft, er steht, er darf laufen oder stehen (ein Eingang ging hin und zurück), oder er wird nicht gebraucht. Das ist der Teil von `explain`, der sagt, „wie oft er läuft und warum“ (Z7). Dazu prüft ZS-30 an den kleinen Programmen und an den Beispielen, dass ein Lauf, der stehen lässt, was der Bericht „steht“ nennt, dieselben Werte, Zellen, Fehler und Wirkungen ergibt wie das Modell heute.
- **B Nur der zweite Lauf.** ZS-30 vergleicht beide Läufe; einen Bericht gibt es nicht. Die Regeln von Nr. 14 bis 17 bekommen keine Beispiele, die scheitern, wenn das Modell zu viel oder zu wenig stehen lässt, solange die Werte stimmen.
- **C Nur der Bericht.** Das Modell sagt, was steht, prüft aber nicht, ob ein Lauf, der es stehen lässt, dasselbe ergibt.

**Grund für A.** Nur der Bericht macht die Zusage prüfbar: Ein Beispiel, das sagt, dass die Liste in den Ticks 2 bis 4 steht, scheitert, wenn das Modell sie dort rechnet. Nur der zweite Lauf prüft, dass die Eingänge, nach denen der Bericht „steht“ sagt, vollständig sind. `nf-abschluss.md` fand genau so einen Denkfehler in der ersten Fassung (Z3 dort): „Ohne Regel bliebe `(fold xs 0.0 f)` stehen, obwohl `f` ein Control liest, das sich geändert hat: ein falscher Wert.“ Unter C fiele ein solcher Fehler im Modell nicht auf, unter B gäbe es nichts zu prüfen außer Werten. Z15 von NF nennt den zweiten Lauf ausdrücklich: „Ein Lauf ohne Stehenlassen zum Vergleich ist der Test der Invariante“.

**Beispiel.** Unter A, mit der Schreibweise aus T1 (L läuft, S steht, D darf laufen oder stehen, – nicht gebraucht):

```fuga
(let [n  (+ (prev n 0) 1)
      k  (if (< n 3) 1 2)
      xs (for-each [i [1 2 3]] (* i k))]
  (fold 0 xs (fn [a x] (+ a x))))
```

Werte 6, 6, 12, 12 (`spec.py run`). `k` ist 1, 1, 2, 2.

| Ausdruck | Tick 1 | 2 | 3 | 4 |
| --- | --- | --- | --- | --- |
| `[1 2 3]` | L | S | S | S |
| `(for-each [i [1 2 3]] (* i k))` | L | S | L | S |
| `(fold 0 xs …)` | L | S | L | S |

`(prev n 0)`, `(+ … 1)`, `(< n 3)`, das `if` und `(* i k)` rechnen auf Zahlen ohne Schleife, sind klein und stehen nicht im Bericht (P2). Der zweite Lauf lässt den `for-each` in den Ticks 2 und 4 stehen und rechnet in jedem Tick dieselben Werte; ZS-30 gilt. Unter B sähe man nur die Werte, unter C nur die Tabelle.

**Folgen.** Unter A entstehen das Kapitel 71-incremental mit dem Bericht (Gerüst) und die Zusage ZS-30 in 80-guarantees. Jede Regel aus Nr. 14 bis 17 bekommt Beispiele als Bericht (T1). Ob die Engine am Bericht gemessen wird, entscheidet dieses Paket nicht ([[ADR-0054]] misst Befunde, Werte und Wirkungen; „Nicht in diesem Paket“).

### F2 Was auf der GPU klein ist (Konflikt)

**Die Texte.** `kern.md` 7 Nr. 14 nennt in der Klammer, was nicht klein ist: „was über eine Sammlung, einen Block oder ein Raster rechnet, was rekursiv ist, was einen String baut, was nativer Code liefert“. Nr. 15 sagt, was klein ist: „Klein ist auf der CPU eine Rechnung auf Zahlen, Vektoren, Farben, Enums und Records daraus, ohne Schleife, ohne Rekursion und ohne nativen Code, der sich nicht als klein ausweist; auf der GPU feste Arbeit je Texel oder je Element.“ `nf-abschluss.md` Punkt 4 nennt dazu, was auf der GPU feste Arbeit ist: „(Lifting und Texel-Operatoren nach E9; der Körper eines `for-each` über einen Pool ohne Zustand)“, und sagt über Kleines im Verschmelzen: „Kleines darf sie auch mit einem Verbraucher verschmelzen, der öfter läuft, und es läuft dann mit ihm.“ Nr. 14 sagt außerdem: „Ein Wert auf der GPU und ein undurchsichtiger Wert aus nativem Code gelten als geändert, sobald sie neu gerechnet oder geliefert wurden.“ Ein geliftetes `(* bild 2.0)` rechnet über ein Raster (nach Nr. 14 nicht klein, also zugesagt) und ist feste Arbeit je Texel (nach Nr. 15 und NF Punkt 4 klein, also nichts zugesagt). Raster liegen immer auf der GPU ([[GPU-02]]).

**Antworten.**

- **A (Empfehlung) Nr. 15 bestimmt auf der GPU, und Kleines läuft mit seinem Verbraucher.** Feste Arbeit je Texel oder je Element ist klein, auch wenn sie ein ganzes Raster oder einen ganzen Pool füllt: was NF Punkt 4 in der Klammer nennt und `generate` mit einem Delegate fester Arbeit. „was über eine Sammlung, einen Block oder ein Raster rechnet“ meint in Nr. 14 bei Rastern, was nicht feste Arbeit je Texel ist: ein Aggregat über ein Raster, `fold` und `iterate` auf oberster Ebene über Raster (eine Folge von Passes, `kern.md` 6.3 Nr. 2), ein Delegate mit einer Schleife ohne feste Zahl von Schritten, `draw`. Ein kleines Ergebnis auf der GPU, das ein Verbraucher braucht, der nicht klein ist, rechnet die Runtime mit diesem Verbraucher; die Eingänge des Verbrauchers sind dann die Eingänge seiner kleinen Teile, und er steht, solange keiner davon sich ändert.
- **A1 Nr. 15 bestimmt auf der GPU, ohne den Zusatz.** Wie A, aber ein kleines Ergebnis auf der GPU darf die Runtime in jedem Tick rechnen, und dann gilt es nach Nr. 14 als geändert. Ein Verbraucher, der nicht klein ist, darf dann in jedem Tick laufen: Hinter einer Kette gelifteter Operatoren steht nichts zugesagt, außer mit `^materialize`, das dieses Paket nicht bringt.
- **B Nr. 14 bestimmt.** Jeder Ausdruck, der ein Raster liefert, ist nicht klein und steht, solange sich keiner seiner Eingänge ändert. Klein ist auf der GPU nur, was innerhalb eines GPU-Körpers für einen Texel gerechnet wird.

**Grund für A.** `nf-abschluss.md` rechnet unter „Durchgespielt“ genau diesen Fall: „zehn punktweise Effekte hintereinander, jeder mit einem eigenen Control | Die Runtime verschmilzt sie zu einem Kernel; er läuft, wenn sich eines der Controls oder das Bild ändert. Mit `^materialize` nach dem vierten Effekt steht dessen Ergebnis, und bei einer Änderung am fünften laufen nur die letzten sechs“. Unter B dürfte die Runtime die zehn Effekte nicht verschmelzen: Der erste hängt an Bild und erstem Control, der letzte an allen zehn, und verschmelzen darf sie Teile, die nicht klein sind, nur „wo alle Teile an denselben Eingängen hängen“ (Nr. 15). Unter A1 liefe der Kernel in jedem Tick, wenn die Runtime will; „er läuft, wenn sich eines der Controls oder das Bild ändert“ sagt aber, dass er sonst steht. A ist die Lesart, unter der beide Sätze der Zeile gelten, und „es läuft dann mit ihm“ aus Punkt 4 sagt, dass Kleines nicht für sich läuft, wenn es mit einem Verbraucher verschmolzen ist. Die Grundsätze in `kern.md` 6.2 Nr. 5 („"Pass" ist kein Begriff der Sprache; Verschmelzen ist Optimierung“) und in `nf-abschluss.md` Befund 3 („für eine Addition ist Nachsehen teurer als Rechnen“) zeigen in dieselbe Richtung.

**Was A an entschiedenem Text verengt.** Die Klammer von Nr. 14 gilt für Raster nur dort, wo die Arbeit nicht fest je Texel ist; das sagt NF Punkt 4 mit seiner Klammer schon für Lifting, Texel-Operatoren und Pools. Neu ist der Zusatz: Ein kleines GPU-Ergebnis, das ein Verbraucher mitrechnet, wird nicht für sich „neu gerechnet oder geliefert“ im Sinn von Nr. 14 Satz 6 (INCR-11). Auf der CPU bleibt es bei Nr. 15: „Auf der CPU ist nichts klein, was über eine Sammlung läuft.“

**Beispiele (von Hand; das Modell braucht für Raster eine Bezugsgröße, `size=` nach [[ADR-0062]], und kennt kein Aggregat über ein Raster).**

```fuga
(let [n (+ (prev n 0) 1)
      k (if (< n 3) 1.0 2.0)
      b (generate (rel 1.0) (fn [p] (* 0.0 k)))]
  (* b 2.0))
```

Werte in jedem Tick ein Raster aus 0.0. Unter A und A1 stehen `(generate …)` und `(* b 2.0)` nicht im Bericht; beide sind klein. Unter B stehen beide im Bericht, mit L S L S: In Tick 3 ändert sich `k`, `generate` läuft, und sein Raster gilt als geändert, obwohl es bitweise dasselbe ist (INCR-11); also läuft auch `(* b 2.0)`. Ein Aggregat `a` über `(* b 2.0)` ist unter jeder Antwort nicht klein: unter A L S L S (es hängt über kleine Teile an `k`), unter A1 L D D D, unter B L S L S.

**Am Programm einer Bühne.** In SZ-08 (Projection Mapping, Zeile 65 bis 78) wandert ein Lichtband über die Wand. `t` kommt aus `now`, und `bild-w` und die beiden Bilder der Wand aus `wandbild` sind je ein `generate` mit fester Arbeit je Texel. Unter A und A1 sind sie klein: `check` sagt nichts dazu, und `explain` nennt sie nicht. Unter B sind sie nicht klein und hängen an `now`, und `check` gibt dreimal `W-KOSTEN-02` (N1): an `bild-w` und an beiden Aufrufen von `wandbild`, obwohl sich das Bild in jedem Tick ändern muss, weil das Band wandert. Ebenso SZ-10 (Zeile 63 bis 67): unter A und A1 kein Hinweis, unter B `W-KOSTEN-02` am `fill`. Bild und Ablauf sind unter jeder Antwort dieselben; die Antworten trennen sich beim Schreiben an den Hinweisen und in der Zusage, ob ein Aggregat hinter kleinen GPU-Teilen steht (oben).

**Folgen.** Unter A und A1 leitet das Modell „klein“ für GPU-Körper aus der Arbeit je Texel ab; unter B ist jeder Ausdruck mit einem Raster als Wert nicht klein. Unter A reichen die Eingänge eines Verbrauchers durch seine kleinen GPU-Teile hindurch. Nr. 14 sagt das Hochladen einer Sammlung oder eines Bildes auf die GPU unter jeder Antwort zu. F2 entscheidet mit, welche Programme der Szenarien den Hinweis aus F3 bekommen (SZ-08, SZ-10; Tabelle in F3).

### F3 Wie `check` den Hinweis findet, dass etwas in jedem Tick läuft (Zweifel)

**Die Texte.** `nf-abschluss.md` Abschnitt 5, Punkt 11: „`check` gibt einen Hinweis, wenn etwas, das nicht klein ist, in jedem Tick läuft, weil ein einzelner Eingang sich in jedem Tick ändert, und wenn so etwas in einer Funktion steht, die nativer Code je Element aufruft. Die Raten des Blueprints bleiben als Analyse dafür und für das Hoisting; sie sind keine Bedeutung.“ Was die Raten sind, zitiert `nf-abschluss.md` unter „Ausgangslage“ aus dem Blueprint: „Rate-Analyse als eigener Pass: Const < OnChange < PerFrame < PerElement/PerPixel, jeder Teilausdruck bekommt das Maximum seiner Inputs.“ Befund 5: „Die Raten des Blueprints (Const, OnChange, PerFrame) sagen, wie oft sich etwas höchstens ändern kann. Ob es sich in einem Tick geändert hat, sagen sie nicht: Eine Zelle mit den Strichen kann sich in jedem Tick ändern und tut es fast nie.“ Was sich in jedem Tick ändert, sagt Punkt 2: „`now`, `random` und `new-id` ändern sich in jedem Tick; nativer Code, der etwas außerhalb seiner Argumente liest, zählt ebenso.“

**Was damit entschieden ist.** `check` findet den Hinweis über die Raten: Jeder Teilausdruck bekommt das Maximum der Raten seiner Eingänge, `now`, `random`, `new-id` und nativer Code, der außerhalb seiner Argumente liest, haben die Rate „in jedem Tick“, und etwas, das nicht klein ist und diese Rate hat, bekommt `W-KOSTEN-02` (N1). Die Rate geht durch jede Rechnung hindurch; ob ein Teil in einem Operator steht, ändert nichts. Damit bekommen 01-julia in Zeile 55 und `projekt/lib/pinsel` denselben Hinweis, wie `explain` dort „wegen `now`“ sagt. Auch `(grow tiefe (floor (/ (seconds now) 5.0)))` bekommt ihn, obwohl der Baum nur alle fünf Sekunden neu gebaut wird (`nf-abschluss.md`, „Durchgespielt“): Raten sagen, wie oft sich etwas höchstens ändern kann (Befund 5). Das ist eine Eigenschaft der Analyse, die NF gewählt hat, keine Abweichung von Punkt 11. Ein Hinweis nur dort, wo ein Operator selbst `now` liest, oder einer erst aus dem Lauf, widerspräche dem letzten Satz von Punkt 11.

**Was die Raten nicht sagen.** Zwei Stellen nennt kein Text:

- **F3a Die Rate einer Zelle.** **A (Empfehlung)** Eine Zelle hat für den Hinweis die höchste Rate der Eingänge der Rechnung, die ihr den neuen Wert gibt, ohne ihren eigenen vorigen Wert (N2). **B** Eine Zelle hat die Rate „in jedem Tick“, weil sie sich in jedem Tick ändern kann (Befund 5: „Eine Zelle mit den Strichen kann sich in jedem Tick ändern“). Grund für A: Punkt 11 spricht von etwas, das läuft, „weil ein einzelner Eingang sich in jedem Tick ändert“, und nennt als Beispiel „in jedem Tick, wegen `now` über `zeichne-striche`“; unter B bekommt fast alles, was nicht klein ist und an Zustand hängt, den Hinweis, und er sagt dann nichts mehr. Preis von A: A ist keine obere Grenze. Etwas, das an einem reinen Zähler wie `(+ (prev n 0) 1)` hängt, läuft in jedem Tick und bekommt keinen Hinweis; `explain` zeigt es („in jedem Tick, wegen `n`“). A verengt damit, was Befund 5 für Zellen sagt.
- **F3b Der Körper eines `every-when`.** **A (Empfehlung)** Im Körper eines `every-when` gibt `check` `W-KOSTEN-02` nicht (N3). **B** Der Körper hat die Rate seiner Eingänge wie jeder andere Ausdruck, und der Hinweis kommt auch dort. Grund für A: `every-when` ist das Mittel, das `kern.md` 7 Nr. 20 für Rechnungen nennt, die nur ab und zu laufen sollen („`(every-when c körper)` hält genau, auch Kleines“); unter B bekäme gerade dieses Mittel den Hinweis. Preis von A: Ein `every-when`, dessen Bedingung in jedem Tick wahr ist, verdeckt einen Neubau in jedem Tick. A ist eine Ausnahme, die die Raten nicht kennen.

**Programme des Korpus und der Szenarien.** Das Modell liest `now`, `random` und `new-id` nicht (Kästen `time-values` in [[60-islands]] und `library` in [[20-expressions]]); diese Ergebnisse sind von Hand. SZ-08 bis SZ-12 lese ich von `main` (8e472fc).

| Programm | Stelle | F3a A | F3a B |
| --- | --- | --- | --- |
| 01-julia, Zeile 53 bis 55 | `t (seconds now)`; `draw-strokes` mit `:grow (fn [s] (smoothstep 0 0.4 (- t (seconds s.born))))` | `W-KOSTEN-02` in Zeile 55 | ebenso |
| `projekt/lib/pinsel`, Zeile 8 bis 16 | `zeichne-striche` mit `(let [t (seconds now)] (draw-strokes …))` | `W-KOSTEN-02` an jedem Aufruf | ebenso |
| 15-strich-leben, Zeile 77 | `aged (for-each [s touched] …)`; `step-phase` liest `now` | `W-KOSTEN-02` in Zeile 77 | ebenso |
| 15-strich-leben, Zeile 59 | `touched (fold (prev strokes (list Stroke)) input …)`; die Zelle `strokes` bekommt ihren Wert aus `aged` | `W-KOSTEN-02` in Zeile 59, obwohl der `fold` nur läuft, wenn jemand malt (`nf-abschluss.md` zu `15`) | ebenso |
| 31-daten, Zeile 62 | `baum (grow (control tiefe) (control saat))`; `grow` ruft `(random seed)` | `W-KOSTEN-02` in Zeile 62 | ebenso |
| angenommen (NF) | `(grow tiefe (floor (/ (seconds now) 5.0)))` | `W-KOSTEN-02` | ebenso |
| angenommen | derselbe Baum im Körper von `(every-when (pulse-every 300) …)` | kein Hinweis unter F3b A, `W-KOSTEN-02` unter F3b B | ebenso |
| SZ-08, Zeile 65 bis 78 | `t (seconds now)` geht in `generate` (`bild-w`, `wandbild`) | unter F2 A kein Hinweis (alles darin ist klein); unter F2 B `W-KOSTEN-02` an `bild-w` und an beiden Aufrufen von `wandbild` | ebenso |
| SZ-10, Zeile 63 bis 67 | `schlag` aus `now` geht über `strobe` und `nachleuchten` in `fill` | unter F2 A kein Hinweis; unter F2 B `W-KOSTEN-02` am `fill`, denn `y` in `nachleuchten` nimmt `x` im selben Tick | ebenso |
| SZ-12, Zeile 97 bis 105 | `garten` altert in jedem Tick (`:alter (+ p.alter dt)`); `striche` und `gebogen` rechnen darüber | kein Hinweis, wenn `tick-dt` nicht die Rate „in jedem Tick“ hat; sonst `W-KOSTEN-02` an `striche` und `gebogen` | `W-KOSTEN-02` an `striche` und `gebogen` |
| 36-bedienung, Zeile 24, 32 und 41 | `gegriffen` und `karten` rechnen über die Zelle `karten`, `name` über die Zelle `name`; einen neuen Wert bekommen beide nur, wenn jemand den Tisch berührt oder tippt (die Ports `unten` und `tipp` bringen Ereignisse, `finger` ändert sich, wenn sich ein Finger bewegt) | kein Hinweis | `W-KOSTEN-02` in Zeile 24, 32 und 41 |
| 18-klang, Zeile 60, 70 und 76 | `held`, `voices` und `mix` rechnen über die Zelle `voices` und über die Phase `ph` in `saw`; `mix` läuft in jedem Tick, denn Klang wird je Abtastung gerechnet | kein Hinweis, solange `tick-rate` und das `smooth` der Bibliothek in Zeile 75 nicht die Rate „in jedem Tick“ haben; das sagt kein Text | `W-KOSTEN-02` in Zeile 60, 70 und 76 |
| 18-klang, Zeile 86 und 87 | `(every 256 (rms-of verlauf))` misst den Pegel jedes 256. Mal; `(every n k)` steht für `(every-when (pulse-every n) k)` | unter derselben Bedingung wie Zeile 76 kein Hinweis unter F3b A und unter F3b B, denn an `verlauf` kommt nichts mit der Rate „in jedem Tick“ | kein Hinweis unter F3b A; unter F3b B `W-KOSTEN-02` in Zeile 87, obwohl der Körper nur jedes 256. Mal läuft |

In 31-daten ist der Hinweis ein Fund: `random` liest den Tick (`kern.md` 4.6 Nr. 2, Nachtrag: „`random` und `new-id` lesen Tick und Kontext“), also wird der Baum in jedem Tick neu und anders gebaut. Der Nachtrag sagt dazu: „Wer einen Wert nur aus einem Seed will, nimmt `hash`“, und „(`31` hat beides verwechselt)“. In 15-strich-leben Zeile 59 ist der Hinweis zu vorsichtig, wie beim Baum aus `floor`: Die Zelle kann sich in jedem Tick ändern und tut es fast nie, genau der Fall aus Befund 5. Welche Rate `tick-dt` hat, sagt kein Text; in einer Island mit festem Takt ändert es sich nicht, und SZ-12 hängt daran.

Am deutlichsten trennt F3a 36-bedienung: Unter B sagt `check` an drei Stellen „in jedem Tick“, obwohl dort nur etwas läuft, wenn jemand den Tisch berührt oder tippt; unter A sagt es nichts. 18-klang zeigt den Preis von A: Was dort in jedem Tick läuft, läuft wirklich in jedem Tick, und unter A sagt `check` dazu nichts; unter B kommen drei Hinweise, an denen man in einer Island für Klang nichts ändern kann. F3b trennt an 18-klang nur unter F3a B; unter F3a A zeigt kein Programm aus Korpus und Szenarien einen Unterschied, nur ein angenommenes wie der Baum im Körper eines `every-when` oben.

**Karten.** Unter den Antworten zu F3a und F3b bekommen 36-bedienung, 18-klang und SZ-12 beim Schreiben einen Hinweis oder keinen; ein Fehler ist es nicht, und Bild, Klang und Ablauf bleiben dieselben. ADR-0079 Satz 1 nennt Fehler, Bild, Klang und Ablauf; von sich aus bekäme F3 deshalb keine Karte (ADR-0079, „Folgen“). Du hast sie verlangt (Satz 5): F3a und F3b bekommen je eine Karte, F3a zuerst, weil an 18-klang die Antwort zu F3b an F3a hängt. Dasselbe gilt für F2, das an SZ-08 und SZ-10 dieselbe Art Unterschied zeigt.

### F4 „Gebraucht in diesem Tick“ im Modell (Wurzel)

**Der Text.** `kern.md` 7 Nr. 13: „Gerechnet wird nur, was in diesem Tick gebraucht wird: Von einer Senke, einer Wirkung oder einer Zelle, die in diesem Tick läuft, führt ein Weg dorthin, der durch keinen inaktiven Zweig geht.“ Dazu `nf-abschluss.md` Abschnitt 5, Punkt 6: „Was länger nicht gebraucht wurde, wird beim nächsten Bedarf neu gerechnet, wenn sich inzwischen ein Eingang geändert hat.“

**Warum es eine Wurzel ist.** Der Satz ist entschieden; das Modell setzt ihn für Bindungen nicht um. ADR-0053 sagt dazu: „Was entschieden ist, aber noch nicht als Regel im Modell steht, etwa `kern.md` 7 Nr. 13 ("Gerechnet wird nur, was in diesem Tick gebraucht wird"), kommt erst in die Engine, wenn das Modell es umsetzt.“ Der Bericht aus F1 braucht den Satz für sein „nicht gebraucht“. Baut das Paket ihn, ändern sich Urteile des Modells: Ein Programm, das heute an einer Bindung anhält, die niemand braucht, bekommt Werte.

**Empfehlung.** Das Modell rechnet eine Bindung nur, wenn sie in diesem Tick gebraucht wird; das ist INCR-01 für `let`, kein neuer Satz. Gebraucht wird, wohin ein Weg führt von dem Wert, den die Island als Ausgang gibt (bei `main` ihr Wert), von jeder Wirkung und von jeder Zelle, deren Kontext in diesem Tick läuft, durch keinen inaktiven Zweig (P7). Ein Operator braucht alle seine Argumente.

**Beispiele (Werte heute mit `spec.py run`, nach dem Bau von Hand).**

```fuga
(let [a (* 340282346638528859811704183484516925440.0 2.0)]
  1)
```

Heute `not determined  non-finite`; nach dem Bau 1, 1, 1, 1.

```fuga
(let [x (* 340282346638528859811704183484516925440.0 2.0)]
  (if false x 0.0))
```

Heute hält das Modell an `non-finite`; nach dem Bau 0.0, 0.0, 0.0, 0.0. Herausgezogen in einen Operator wird `x` ein Argument, und das Modell hält weiter an (`kern.md` 7 Nr. 13: „Wer einen Teil in einen Operator herauszieht, macht aus einem Namen, den nur ein Zweig braucht, ein Argument, das immer gebraucht wird.“):

```fuga
(defop wahl [(x Float) (c Bool)] -> Float
  (if c x 0.0))
(wahl (* 340282346638528859811704183484516925440.0 2.0) false)
```

Heute und nach dem Bau `not determined  non-finite`.

Eine Zelle läuft, auch wenn niemand ihren Wert braucht, und braucht dafür ihren Namen:

```fuga
(let [n (+ (prev n 0) 1)
      x (+ 1 (prev x 0))]
  (if (< n 3) 0 x))
```

Heute 0, 0, 3, 4, nach dem Bau ebenso: In den Ticks 1 und 2 braucht `main` `x` nicht, aber die Zelle von `(prev x 0)` läuft und braucht `x`. Würde `x` erst in Tick 3 gerechnet, wäre der Wert 0, 0, 1, 2.

**Folgen.** Die Werte eines Programms ändern sich dadurch nicht, nur wo das Modell sie heute nicht bestimmt. Was sich am Urteil des Modells ändert, zählt `risk` am Bau; ich erwarte nur Programme, die heute nicht bestimmt sind und dann Werte bekommen. Die Wirkungen bleiben in ihrer Folge ([[EFFECT-14]]: „gleich in welcher Reihenfolge gerechnet wird“). Was der Prüfer findet, bleibt ([[IF-03]]). Die Notiz [[LET-16]] bekommt Code statt „noch keine“; dasselbe gilt für [[EFFECT-08]].

### F5 Ob `Bool` klein ist (Konflikt)

**Der Text.** Nr. 15: „Klein ist auf der CPU eine Rechnung auf Zahlen, Vektoren, Farben, Enums und Records daraus, ohne Schleife, ohne Rekursion und ohne nativen Code, der sich nicht als klein ausweist; auf der GPU feste Arbeit je Texel oder je Element.“ `Bool` steht nicht darin, und ein `Bool` ist kein Enum: `kern.md` 9.2 nennt `Int`, `Bool` und Enum nebeneinander. Nach dem Wortlaut ist eine Rechnung auf `Bool` nicht klein und nach Nr. 14 zugesagt.

**Antworten.**

- **A (Empfehlung)** `Bool` zählt wie eine Zahl: Eine Rechnung auf `Bool`, ohne Schleife, ohne Rekursion und ohne nativen Code, ist klein.
- **B Der Wortlaut.** Eine Rechnung auf `Bool`, etwa `(not an)` oder `(and a b)`, ist nicht klein; sie steht im Bericht, und die Runtime muss ihren Wert vom letzten Mal halten, solange sich ihre Eingänge nicht ändern.

**Grund für A.** Nr. 15 nimmt aus, wofür „Nachsehen teurer als Rechnen“ ist (`nf-abschluss.md` Befund 3: „für eine Addition ist Nachsehen teurer als Rechnen“); ein `Bool` ist kleiner als jede Zahl. Ein Vergleich wie `(< n 3)` rechnet auf Zahlen und ist unter beiden Antworten klein; unter B stünde aber jedes `(not …)` im Bericht. A verengt die Zusage von Nr. 14 um Rechnungen auf `Bool`; kein Programm sieht anders aus.

**Was sonst nicht klein ist (unter beiden Antworten).** Listen, Maps, `Seq`, Pools, Strings, `Events`, Funktionen und Raster, und ein Record oder Enum, das einen davon enthält. `Keyword`, `Id` und `Unit` nennt Nr. 15 nicht; ich lese die Aufzählung wörtlich und zähle sie nicht dazu, denn ein Wert, der nicht klein ist, bekommt nur eine Zusage mehr.

## Kleine Fragen

Die Empfehlungen hier sagen, was kein Text sagt, und folgen dabei dem Vorbild, das bei jeder steht. Keine bekommt eine Karte.

**P2 Klein ist ein Ausdruck nach seiner eigenen Arbeit.** Empfehlung: Ob ein Ausdruck klein ist, hängt an dem, was er selbst rechnet, nicht an seinen Teilen. `(+ (fold 0 xs f) 1)` ist klein, `(fold 0 xs f)` darin nicht. `let`, `if`, `match`, ein Name und ein `fn` rechnen nichts Eigenes; sie stehen nicht im Bericht, und was sie weiterreichen, steht dort, wo es gerechnet wird. Ein Aufruf eines eigenen Operators ist klein, wenn dessen Körper für diese Argumente klein ist („je Ausprägung“, `kern.md` 9.4). Ein Aufruf eines rekursiven Operators ist nie klein ([[PURE-25]]). Grund: Nr. 14 sagt die Zusage je Ausdruck zu, und Nr. 15 erlaubt, „Kleines auch mit einem Verbraucher, der öfter läuft“ zu verschmelzen; beides geht nur, wenn jeder Ausdruck für sich klein ist oder nicht. Das ist eine Lesart von „ohne Schleife“ in Nr. 15: Die Schleife in `(fold 0 xs f)` zählt beim `fold`, nicht bei dem `+`, das sein Ergebnis bekommt.

**P3 Bitweise bei zusammengesetzten Werten.** Empfehlung: Eine Liste, ein Record oder ein Enum ist bitweise ein anderer, wenn sich die Form unterscheidet (Länge, Fall, Feld) oder eine Zahl darin in ihren Bits; `-0.0` ist nicht `0.0`, ein NaN mit denselben Bits ist derselbe Wert. Grund: NE 6.5, Vorgabe an NF: „Für "hat sich geändert" (Rechnen nur bei Änderung, `changed?`) wird bitweise verglichen, sonst zählt ein NaN in jedem Tick als Änderung.“ [[ZS-10]] vergleicht im Modell ebenso: „Die Prüfung vergleicht die Werte deshalb als Text“.

**P4 Eine Zelle als Eingang.** Empfehlung: Der Wert einer Zelle wird in jedem Tick ihres Kontexts neu geliefert; er hat sich geändert, wenn er bitweise ein anderer ist als im Tick davor. Grund: Nr. 14, „neu gerechnet oder neu geliefert“, und Nr. 17: „die Rechnung, die einer Zelle ihren neuen Wert gibt, bleibt stehen wie jede andere“; `nf-abschluss.md` Punkt 7 fügt an: „(der vorige Wert der Zelle gehört dazu)“.

**P5 Der erste Bedarf läuft.** Empfehlung: Wird ein Ausdruck in einem Kontext zum ersten Mal gebraucht, läuft er: im ersten Tick, in einem Zweig beim ersten Eintritt, für ein Element mit einem neuen Schlüssel. Grund: Ohne Auswertung davor gibt es nichts, das stehen könnte; `nf-abschluss.md` zu 25: „einmal gebaut, danach steht die Liste“.

**P6 Nach dem Verlassen eines Zweigs mit Reset beim Eintritt darf er laufen.** Empfehlung: In einem Zweig mit Reset beim Eintritt, `(reset-when (entered?) …)` (dafür stehen `:on-enter :reset` und `:inactive :reset`, [[42-reset-when]]), darf ein Ausdruck beim nächsten Eintritt laufen, auch wenn sich seine Eingänge nicht geändert haben; der Bericht sagt dort D. Ein `reset-when` mit einer anderen Bedingung gibt nichts frei: Was darin nicht klein ist, steht im Tick des Neubeginns, wenn sich seine Eingänge nicht geändert haben. Grund: Nr. 16 erlaubt das Freigeben nur „ein Zweig mit Reset beim Eintritt“ und nur „nach dem Verlassen“. Ob die Runtime freigibt, wählt sie; nach ZS-30 ergibt beides dasselbe.

**P7 Was eine Senke ist.** Empfehlung: Senken sind der Wert von `main`, die Ausgänge einer Island und was eine Wirkung hinausgibt; dazu zählt jede Zelle, deren Kontext in diesem Tick läuft, als Wurzel, auch im Körper eines `for-each`, dessen Ergebnis niemand braucht. Dann wird seine Sammlung gerechnet, weil die Element-Körper nur existieren, „solange der Schlüssel vorkommt“ (N5). Das geht über den Weg in INCR-01 hinaus: Die Sammlung braucht dort niemand über einen Weg, sie wird gerechnet, damit die Zellen ihre Kontexte haben; ein Fehler in ihr existiert dann (INCR-04). Grund: `kern.md` 4.1 Nr. 6, Nachtrag: „Ob Zustand läuft, hängt nie daran, ob jemand seinen Wert braucht oder ansieht.“ (INCR-27), und `kern.md` 7 Nr. 13 nennt Zellen als Anfang eines Wegs. Dieselbe Frage stellt eine Wirkung im Körper eines solchen `for-each`: Sie ist eine Wurzel ([[EFFECT-08]]), und ihr Kontext existiert nur, wenn die Sammlung gerechnet wird; ich empfehle für sie dasselbe. `readback` ist Zustand und läuft ebenso mit seinem Kontext (`kern.md` 6.3 Nr. 4, Nachtrag).

**P8 Eine Liste als Literal ist ein Ausdruck.** Empfehlung: `[1 2 3]` ist ein Ausdruck, der nicht klein ist; mit den Listen, die als Literal in ihm stehen, ist er einer. Er läuft beim ersten Bedarf und steht danach, solange kein Swap ihn ändert. Grund: Nr. 14 zählt „die Literale im Ausdruck“ zu den Eingängen; `nf-abschluss.md` zu 25: „Die Eingänge sind Literale: einmal gebaut, danach steht die Liste (zugesagt).“

**P9 Ein Aufruf eines Operators.** Empfehlung: Der Aufruf steht im Bericht als eigener Ausdruck, wenn er nicht klein ist, und was in seinem Körper nicht klein ist, steht je Aufruf darunter. Grund: Nr. 16, „je Aufruf eines Operators“, und `kern.md` 4.1 Nr. 2: Der Kontext eines Parameters ist „die Aufruf-Instanz“.

**P10 Im Körper eines `every-when`.** Empfehlung: Läuft der Körper nicht, wird nichts in ihm gebraucht. Läuft er, gilt Nr. 14 in ihm wie überall: Was sich seit seiner letzten Auswertung nicht geändert hat, steht. Grund: [[EVERY-02]] und Nr. 20 („hält genau, auch Kleines“) sagen, wann der Körper läuft; Nr. 14 sagt für jeden Ausdruck, wann er neu gerechnet wird.

**P11 Der Startwert eines `prev`.** Empfehlung: Der Startwert wird nur gebraucht, wenn ein Leser keinen vorigen Wert findet; sonst steht er im Bericht mit –. Grund: [[PREV-06]]: „Er wird nur berechnet, wenn ein Leser keinen vorigen Wert findet.“

**P12 Was das Modell als „Gelesenes“ zählt.** Empfehlung: Gelesen sind die Werte, die [[PURE-49]] einen Operator lesen lässt. Das Modell liefert davon Ports und Controls, soweit [[61-ports]] sie kennt, `(entered?)` und `tick-rate`; an `tick-dt`, `now`, `random` und `new-id` hält es an. Lesen durch einen aufgerufenen Operator zählt am Aufruf ([[PURE-52]]). Grund: Nr. 14 zählt „Gelesenes“ zu den Eingängen; was gelesen wird, steht im Tick fest ([[PURE-53]]).

## Fragen an die Werkzeuge

Sie sagen nichts über Fuga; sie legen fest, wie das Modell zeigt, was die Regeln sagen. Keine bekommt eine Karte.

**T1 Wie ein Beispiel zeigt, was läuft.** Empfehlung: in ` ```pycon `-Blöcken, mit einer Funktion des Kapitels 71-incremental, etwa `runs(program, ticks=4)`. Sie gibt je Ausdruck, der nicht klein ist, und je Kontext eine Zeile mit einem Zeichen je Tick: `L` läuft, `S` steht, `D` darf laufen oder stehen, `-` nicht gebraucht. Nach einem D bleibt es bei D, bis sich ein Eingang ändert: Ob die Runtime im Tick mit D gerechnet hat, entscheidet, ob seit der letzten Auswertung ein Eingang hin und zurück ging (INCR-08). Ein Ausdruck in einem Element steht mit dem Index oder Schlüssel seines Elements da. Keine neue Angabe an ` ```fuga `-Blöcken; so zeigt schon [[ISLAND-03]] die Zustellung mit einer Funktion des Kapitels. Grund: Eine neue Angabe ändert, was `spec.py` liest, und wäre eine Entscheidung über das Werkzeug; eine Funktion des Kapitels ist Gerüst. Gegen T1 spricht, dass `risk` die Ausgabe eines ` ```pycon `-Blocks nur dort als Urteil zählt, wo sie an einer offenen Frage anhält (T4).

**T2 Wie ZS-30 geprüft wird.** Empfehlung: Die Funktion der Zusage bekommt ein Programm, rechnet es vier Ticks wie heute und vier Ticks mit einem Speicher, der stehen lässt, was der Bericht „steht“ oder „darf“ nennt, und vergleicht Werte, Zellen, Fehler und Wirkungen als Text, wie [[ZS-10]]. Der Treiber `small.py` legt ihr die kleinen Programme vor, in denen etwas steht, das nicht klein ist; dazu die Beispiele mit Werten. Grund: Nur dort kann ein Lauf, der stehen lässt, anders ausgehen. Kosten: Jedes solche Programm wird zweimal gerechnet. Wie viele das sind, misst der Bau; die Arbeit am schnelleren Prüfen (Pull Requests 241 und 243) ist dabei zu beachten.

**T3 Wo der Code liegt.** Empfehlung: Dass eine Bindung erst gerechnet wird, wenn sie gebraucht wird, steht in `eval_let` ([[LET-05]]). „Klein“ leitet das Kapitel 71-incremental ab; [[COLL-56]] in 64-collections braucht es früher und bekommt es über eine Liste zum Einhängen, wie [[20-expressions]] sie für andere Kapitel hat. Der Bericht und der zweite Lauf sind Gerüst in 71-incremental. Grund: Kapitel laden in ihrer Reihenfolge, und 64-collections lädt vor 71.

**T4 `risk` und der Bericht.** Empfehlung: kein neuer Check. Ändert sich, was der Bericht sagt, ändert sich die Ausgabe eines ` ```pycon `-Blocks, und `check` meldet es; einen Klassenwechsel für eine solche Änderung sieht `risk` nicht vor. Grund: Der Bericht ist kein Urteil über Werte, Fehler und Wirkungen; wer daran etwas ändern will, schlägt einen Check vor (AGENTS.md Regel 17 und 18).

## Folgerungen zum Bestätigen

**Z1 Die Sätze, die wortgleich Regeln werden.** Jeder Satz wird eine Regel im Kapitel 71-incremental (Präfix `INCR`), eine Regel je Satz. Die Beispiele stehen im Abschnitt „Beispiele zu den Sätzen“.

| Regel | Satz | Quelle |
| --- | --- | --- |
| INCR-01 | „Gerechnet wird nur, was in diesem Tick gebraucht wird: Von einer Senke, einer Wirkung oder einer Zelle, die in diesem Tick läuft, führt ein Weg dorthin, der durch keinen inaktiven Zweig geht.“ | `kern.md` 7 Nr. 13 |
| INCR-02 | „Was länger nicht gebraucht wurde, wird beim nächsten Bedarf neu gerechnet, wenn sich inzwischen ein Eingang geändert hat.“ | `nf-abschluss.md` 5, Punkt 6 |
| INCR-03 | „Ein Operator braucht alle seine Argumente“ | NE 5.2b Regel 2, zitiert in `nf-abschluss.md` 5 und `kern.md` 7 Nr. 13 |
| INCR-04 | „Ein Fehler in etwas, das in diesem Tick niemand braucht, existiert in diesem Tick nicht.“ | `kern.md` 7 Nr. 13 |
| INCR-05 | „Wer einen Teil in einen Operator herauszieht, macht aus einem Namen, den nur ein Zweig braucht, ein Argument, das immer gebraucht wird.“ | `kern.md` 7 Nr. 13 |
| INCR-06 | „Ein reiner Ausdruck wird nicht neu gerechnet, solange sich seit seiner letzten Auswertung keiner seiner Eingänge geändert hat; sein Wert bleibt stehen.“ | `kern.md` 7 Nr. 14 |
| INCR-07 | „Das ist zugesagt für alles, was nicht klein ist (was über eine Sammlung, einen Block oder ein Raster rechnet, was rekursiv ist, was einen String baut, was nativer Code liefert), und für das Hochladen einer Sammlung oder eines Bildes auf die GPU.“ | `kern.md` 7 Nr. 14 |
| INCR-08 | „Ging ein Eingang hin und zurück, darf die Runtime neu rechnen.“ | `kern.md` 7 Nr. 14 |
| INCR-09 | „Eingänge sind Argumente, Eingefangenes, Gelesenes und die Literale im Ausdruck.“ | `kern.md` 7 Nr. 14 |
| INCR-10 | „Ein Wert ändert sich, wenn er neu gerechnet oder neu geliefert wird und danach bitweise ein anderer ist als davor.“ | `kern.md` 7 Nr. 14 |
| INCR-11 | „Ein Wert auf der GPU und ein undurchsichtiger Wert aus nativem Code gelten als geändert, sobald sie neu gerechnet oder geliefert wurden.“ | `kern.md` 7 Nr. 14 |
| INCR-12 | „Eine Funktion hat sich geändert, wenn sich etwas geändert hat, das sie einfängt oder liest; ebenso eine Deklaration, die ein Aufruf nennt, mit ihren Daten und Delegates.“ | `nf-abschluss.md` 5, Punkt 2 |
| INCR-13 | „`now`, `random` und `new-id` ändern sich in jedem Tick; nativer Code, der etwas außerhalb seiner Argumente liest, zählt ebenso.“ | `nf-abschluss.md` 5, Punkt 2 |
| INCR-14 | „Für kleine Rechnungen ist nichts zugesagt.“ | `kern.md` 7 Nr. 15 |
| INCR-15 | „Klein ist auf der CPU eine Rechnung auf Zahlen, Vektoren, Farben, Enums und Records daraus, ohne Schleife, ohne Rekursion und ohne nativen Code, der sich nicht als klein ausweist; auf der GPU feste Arbeit je Texel oder je Element.“ | `kern.md` 7 Nr. 15 |
| INCR-16 | „Verschmelzen darf die Runtime überall, wo alle Teile an denselben Eingängen hängen; Kleines auch mit einem Verbraucher, der öfter läuft.“ | `kern.md` 7 Nr. 15 |
| INCR-17 | „Auf der CPU ist nichts klein, was über eine Sammlung läuft.“ | `kern.md` 7 Nr. 15 |
| INCR-18 | „"Klein" ist eine abgeleitete Eigenschaft“ | `kern.md` 7 Nr. 15 und 9.4 |
| INCR-19 | „Was steht, gehört zum Ausdruck in dem Kontext, in dem er gerechnet wird, und lebt so lange wie dieser Kontext, wie eine Zelle: je Aufruf eines Operators, je Zweig, je Element eines `for-each`.“ | `kern.md` 7 Nr. 16 |
| INCR-20 | „Eine Funktion wird dort gerechnet, wo sie aufgerufen wird.“ | `kern.md` 7 Nr. 16 |
| INCR-21 | „In den Durchläufen von `fold` und `iterate`, in rekursiven Aufrufen, in GPU-Körpern und wenn nativer Code eine Funktion aufruft, bleibt nichts stehen.“ | `kern.md` 7 Nr. 16 |
| INCR-22 | „Ein inaktiver Zweig behält, was in ihm steht; ein Zweig mit Reset beim Eintritt darf es nach dem Verlassen freigeben“ | `kern.md` 7 Nr. 16 |
| INCR-23 | „Zustand läuft mit seinem Kontext (4.1 Nummer 6); die Rechnung, die einer Zelle ihren neuen Wert gibt, bleibt stehen wie jede andere, wenn sich an ihren Eingängen nichts geändert hat.“ | `kern.md` 7 Nr. 17 |
| INCR-24 | „Nativer Zustand läuft in jedem Tick seines Kontexts.“ | `kern.md` 7 Nr. 17 |
| INCR-25 | „Fehler bleiben nicht stehen: Worin beim letzten Mal etwas ohne Wert blieb, auch gefangen, das wird beim nächsten Bedarf neu gerechnet.“ | `kern.md` 7 Nr. 18 |
| INCR-26 | „Dazu zeigt `explain` je Ausdruck, der nicht klein ist, wie oft er läuft und warum ("läuft nicht", "einmal", "bei Änderung von …", "in jedem Tick, wegen …", "mit seinem Verbraucher"), und was steht, seit wann und mit wie viel Speicher; stehende Raster zählen ins Budget.“ | `kern.md` 6.5, Nachtrag vom 03.12.2026 |
| INCR-27 | „Ob Zustand läuft, hängt nie daran, ob jemand seinen Wert braucht oder ansieht.“ | `kern.md` 4.1 Nr. 6, Nachtrag vom 02.12.2026 |
| ZS-30 | „Ob die Runtime einen reinen Ausdruck neu rechnet oder seinen Wert vom letzten Mal stehen lässt, ändert keinen Wert, keinen Zustand, keinen Fehler und keine Wirkung. Ein Lauf, der in jedem Tick alles neu rechnet, ergibt bei denselben Ticks dasselbe wie einer, der stehen lässt; auf der CPU auf das Bit, auf der GPU so genau, wie zwei Läufe desselben Kernels übereinstimmen. Ausgenommen sind Defekte und nativer Code, der sich nicht als deterministisch ausweist.“ | `nf-abschluss.md` 5, Punkt 1 (elfte Invariante) |

Bei INCR-03, INCR-18 und INCR-22 fällt am Ende die Klammer mit der Quelle weg, wie bei [[PREV-01]]. Die Überschriften der Nummern („Rechnen nur bei Änderung“, „Klein.“, „Je Kontext.“, „Zustand und Wirkungen bleiben, wie sie sind.“) werden keine Regeln; sie fassen zusammen, was die Sätze danach sagen. Der Satz „Eine Wirkung geschieht in jedem Tick, in dem ihr Kontext läuft; Raten beim Senden gehören NG.“ aus Nr. 17 wird keine neue Regel; ihn trägt [[EFFECT-09]] (Z3). Der Satz aus `nf-abschluss.md` Punkt 8, „So kehrt nach einem Defekt von selbst zurück, was wieder geht, und die Regeln für anhaltende Fehler (NE 6.2) zählen weiter Ticks.“, wird keine Regel: Seine erste Hälfte folgt aus INCR-25 und steht dort als Beispiel, seine zweite gehört zu den Regeln für anhaltende Fehler (Kasten `failure`). INCR-26 beginnt mit „Dazu“, weil `kern.md` 6.5 davor sagt, was `explain` sonst zeigt; die Notiz nennt den Satz davor. ZS-30 trägt den Namen „Gehalten gleich“ als Titel, nicht im Wortlaut, wie [[ZS-10]]. INCR-27 ist ein Satz aus `kern.md` 4.1, den keine Regel trägt ([[PREV-03]] trägt die ersten beiden Sätze von Nr. 6); P7 und N5 brauchen ihn. Seinen Teil „oder ansieht“ zeigt das Modell nicht, denn in ihm sieht niemand hin.

ZS-30 ruht auf [[AN-01]] („Nativer Code hält, was er angibt (rein, deterministisch, Snapshot, klein)“), [[AN-02]] und [[AN-03]]. Grad: 2 im Ausschnitt des Modells, wie [[ZS-10]].

**Z2 Wo `kern.md` den Wortlaut kürzt.** `nf-abschluss.md` Abschnitt 5 ist der Text, zu dem du „passt so“ gesagt hast. `kern.md` 7 lässt weg: in Nr. 14 „nativer Code, der etwas außerhalb seiner Argumente liest, zählt ebenso“ und bei der Deklaration „mit ihren Daten und Delegates“ (deshalb zitieren INCR-12 und INCR-13 NF); in Nr. 15 „selbst“ in „sich nicht selbst als klein ausweist (NJ)“, die Klammer zur GPU („Lifting und Texel-Operatoren nach E9; der Körper eines `for-each` über einen Pool ohne Zustand“) und den Satz über `^materialize`; in Nr. 16 „(nach `:key` oder Index)“ und „dort läuft das Ganze oder nichts“; in Nr. 17 „(der vorige Wert der Zelle gehört dazu)“ und „ob sich ihr Wert geändert hat oder nicht“; in Nr. 18 den Satz, den INCR-26 trägt; aus Punkt 6 den Satz, den INCR-02 trägt. Nichts davon widerspricht `kern.md`. Was NF mehr sagt, nehmen die Beispiele mit: P4 („der vorige Wert der Zelle“), die Elemente nach Schlüssel oder Index unter INCR-19, das Ganze oder nichts unter INCR-21.

**Z3 Was andere Regeln schon tragen.** [[EFFECT-09]] trägt den Satz über Wirkungen aus Nr. 17 (seine Notiz sagt es: „Aus kern 7 Nr. 17“); [[PREV-03]] sagt, was der Anfang von INCR-23 („Zustand läuft mit seinem Kontext (4.1 Nummer 6)“) nur mit einem Verweis wiederholt; [[IF-02]] trägt die erste Hälfte des zweiten Satzes von Nr. 13, INCR-03 die zweite. Wie `sources` solche Sätze zählt, ist Sache des Pakets Kern-Verweise (Pull Request 221).

**Z4 Wo eine Funktion rechnet und wo sie liest.** INCR-20 sagt: „Eine Funktion wird dort gerechnet, wo sie aufgerufen wird.“ [[FN-04]] und `kern.md` 3 Nr. 4 sagen, dass sie liest, was am Kontext hängt, „dort, wo sie steht, nicht dort, wo sie aufgerufen wird“. Beides gilt zusammen: Was steht, liegt am Ort des Aufrufs; was sie liest, liest sie an ihrem Ort. Die Prosa in [[50-fn]] („Der Körper eines `fn` rechnet an dem Ort, an dem er geschrieben steht“) und in [[60-islands]] („der Körper eines `fn` rechnet dort, wo er steht“) sagt dann „liest“ statt „rechnet“; der Bau ändert die Sätze der Prosa, keine Regel.

**Z5 Der Kasten `smallness` geht.** Mit „klein“ im Modell rechnet [[COLL-56]] seine Ausnahme. Die Beispiele, die heute am Kasten halten, bekommen ein Ergebnis (Abschnitt „Was der Bau an entschiedenen Regeln ändert“).

**Z6 Was die Sätze von Nr. 13 schon sagen.** ADR-0053 und ADR-0054 vermerken, dass das Modell `kern.md` 7 Nr. 13 noch nicht umsetzt, und lassen die Engine bis dahin wie das Modell halten. Mit F4 setzt es ihn um; die Engine folgt nach ADR-0053 Satz 2. Die versiegelten Texte ändern sich nicht; ihr Beispiel in ADR-0054 trägt keine Angaben. Danach gibt das Modell Werte, wo die Engine heute anhält, etwa beim Beispiel von ADR-0054. Sobald der Commit, an dem die Engine gemessen wird, über diesen Bau rückt, braucht jedes solche Anhalten einen Grund in ihrer Liste mit der Nummer eines Issues (ADR-0054 Satz 6); das ist Arbeit der Engine nach dem Bau.

**Z7 `explain` und der Bericht.** INCR-26 ist der Satz, an dem der Bericht aus F1 hängt. Das Modell zeigt davon „wie oft er läuft und warum“: Aus der Folge der Zeichen ergeben sich die Wörter von `explain` („läuft nicht“ für eine Folge aus –, „einmal“ für L und danach S, „bei Änderung von …“ mit den Eingängen, die sich geändert haben, „in jedem Tick, wegen …“, „mit seinem Verbraucher“ nur für Kleines, das im Bericht nicht steht). Was steht, seit wann, mit wie viel Speicher und das Budget kennt das Modell nicht (Kasten `memory` in 71-incremental).

**Z8 Element und Schlüssel.** Je Element heißt nach Schlüssel, wenn `:key` steht, sonst nach Index (`nf-abschluss.md` Punkt 5: „je Element eines `for-each` (nach `:key` oder Index)“; [[EACH-20]]). Kommt vorn ein Element dazu, verschieben sich ohne `:key` die Plätze, und jedes Element mit geändertem Wert läuft (`nf-abschluss.md` zu `(for-each [k karten :key k.id] (layout k.titel …))`: „ohne `:key` verschieben sich die Plätze, und alle werden neu gesetzt“).

## Neuer Wortlaut

Diese Sätze stehen in keinem entschiedenen Text; sie werden mit deinem Merge entschieden.

- **N1 (F3, nach NF Punkt 11)** „Hat etwas, das nicht klein ist, nach den Raten die Rate "in jedem Tick", gibt `check` den Hinweis `W-KOSTEN-02`.“ Die Raten und dass jeder Teilausdruck das Maximum seiner Eingänge bekommt, sind entschieden; neu ist nur der Wortlaut.
- **N2 (F3a, Antwort A)** „Eine Zelle hat für den Hinweis die höchste Rate der Eingänge der Rechnung, die ihr den neuen Wert gibt, ohne ihren eigenen vorigen Wert.“
- **N3 (F3b, Antwort A)** „Im Körper eines `every-when` gibt `check` den Hinweis `W-KOSTEN-02` nicht.“
- **N4 (`kern.md` 9.3, NF Punkt 11, ohne neue Bedeutung)** „Steht etwas, das nicht klein ist, in einer Funktion, die nativer Code je Element aufruft, gibt `check` den Hinweis `W-KOSTEN-03`.“
- **N5 (P7)** „Eine Zelle im Körper eines `for-each` läuft, solange ihr Kontext läuft und ihr Schlüssel vorkommt, auch wenn niemand das Ergebnis des `for-each` braucht; seine Sammlung wird dafür gerechnet.“
- **N6 (F2, Antwort A)** „Ein kleines Ergebnis auf der GPU, das ein Verbraucher braucht, der nicht klein ist, rechnet die Runtime mit diesem Verbraucher, und die Eingänge des Verbrauchers sind dann die Eingänge seiner kleinen Teile.“
- **N7 (F5, Antwort A)** „Eine Rechnung auf `Bool` ohne Schleife, ohne Rekursion und ohne nativen Code ist klein.“

Die Empfehlungen P2 bis P12 werden keine eigenen Sätze. Sie lesen einen Satz aus Z1 und gehen als Beispiele in dessen Regel ein, als Lesart dort, wo sie mehr sagen als der Satz: P2 in INCR-15, P3 in INCR-10, P4 in INCR-10 und INCR-23, P5 in INCR-06, P6 in INCR-22, P7 in INCR-01 und N5, P8 und P12 in INCR-09, P9 in INCR-19, P10 in INCR-06, P11 in INCR-01.

## Beispiele zu den Sätzen

Die Werte sind von `spec.py run` auf `main`, wo es rechnet; was läuft und steht, ist von Hand. Schreibweise wie in F1: L läuft, S steht, D darf laufen oder stehen, – nicht gebraucht. Wo das Modell nach dem Bau anhält, steht der Kasten dabei.

**INCR-01.** Die Beispiele aus F4: Eine Bindung eines `let`, die niemand braucht, wird nicht gerechnet. Dazu: Eine Wirkung braucht niemanden, der ihren Wert liest ([[EFFECT-08]]); ihr Ausdruck wird gerechnet, auch an `_`.

**INCR-02.** Was gebraucht wurde und dann nicht, wird beim nächsten Bedarf neu gerechnet, wenn sich inzwischen ein Eingang geändert hat:

```fuga
(let [n  (+ (prev n 0) 1)
      xs (for-each [i [1 2 3]] (* i n))]
  (if (= n 2) 0 (fold 0 xs (fn [a x] (+ a x)))))
```

Werte 6, 0, 18, 24 (`spec.py run`).

| Ausdruck | 1 | 2 | 3 | 4 |
| --- | --- | --- | --- | --- |
| `[1 2 3]` | L | – | S | S |
| `(for-each [i [1 2 3]] (* i n))` | L | – | L | L |
| `(fold 0 xs …)` | L | – | L | L |

In Tick 3 hat sich `n` seit der letzten Auswertung in Tick 1 geändert. Ohne Änderung steht er wieder: Das Beispiel unter INCR-22 gibt L – S S. Wird er erst in Tick 3 zum ersten Mal gebraucht, `(if (< n 3) 0 (fold …))` mit den Werten 0, 0, 18, 24, ist das der erste Bedarf (P5): – – L L.

**INCR-03, INCR-05.** Die Beispiele mit `wahl` in F4.

**INCR-04.** Ein Fehler existiert nur, wo jemand den Wert braucht. Das Modell kennt kein Scheitern (Kasten `failure` in [[50-fn]]); von Hand, mit einem Operator der Bibliothek, der scheitert:

```fuga
(let [n (+ (prev n 0) 1)
      x (teuer)]
  (if (< n 3) 0 x))
```

Scheitert `(teuer)`, gibt es in den Ticks 1 und 2 keine Meldung, und der Wert ist 0; in Tick 3 fehlt der Wert von `main`, und der Fehler wird gemeldet (`nf-abschluss.md`, „Durchgespielt“: „Solange `c` falsch ist, wird `x` nicht gerechnet, und es gibt keine Meldung. Wird `c` wahr, scheitert `x`, und der Fehler wird gemeldet“). Das Modell hält am Kasten `library`.

**INCR-06, INCR-07 (Sammlung), P8.** Was an Literalen hängt, läuft einmal:

```fuga
(let [xs (for-each [i [1 2 3]] (* i 2))]
  (fold 0 xs (fn [a x] (+ a x))))
```

Werte 12, 12, 12, 12.

| Ausdruck | 1 | 2 | 3 | 4 |
| --- | --- | --- | --- | --- |
| `[1 2 3]` | L | S | S | S |
| `(for-each [i [1 2 3]] (* i 2))` | L | S | S | S |
| `(fold 0 xs …)` | L | S | S | S |

Ändert sich ein Eingang in jedem Tick, läuft es in jedem Tick:

```fuga
(let [n  (+ (prev n 0) 1)
      xs (for-each [i [1 2 3]] (* i n))]
  (fold 0 xs (fn [a x] (+ a x))))
```

Werte 6, 12, 18, 24; `[1 2 3]` L S S S, der `for-each` und der `fold` L L L L.

**INCR-07 (Hochladen).** Von Hand: Eine Liste, die von der CPU in einen GPU-Körper geht, wird hochgeladen, wenn sie sich geändert hat, sonst nicht. Dasselbe sagt `kern.md` 6.4 Nr. 1 für Geometrie: „Sie wird nur bei anderem Wert neu hochgeladen (E12); seit NF Schritt 3 gilt das für jede Sammlung und jedes Bild, die von der CPU auf die GPU gehen (7 Nummer 14).“ Das Modell hält heute an einer Liste im GPU-Körper an ([[NR-54]], mit der Meldung „eine Liste fester Länge im GPU-Körper“ aus [[GPU-41]]), und ein Hochladen als eigenen Schritt kennt es nicht. Die Regel bekommt deshalb für das Hochladen kein Beispiel mit Werten, sondern einen Kasten `uploads` in 71-incremental; ihre Beispiele zeigen die Zusage für Sammlungen.

**INCR-07 (rekursiv).** Ein Aufruf eines rekursiven Operators steht, solange seine Argumente gleich bleiben; in seinen rekursiven Aufrufen steht nichts (INCR-21):

```fuga
(defop tiefe [(n Int)] -> Int
  (if (< n 1) 0 (+ 1 (tiefe (- n 1)))))
(tiefe 3)
```

Werte 3, 3, 3, 3 (`spec.py run`). Bericht: `(tiefe 3)` L S S S, die Aufrufe darin stehen nicht im Bericht.

**INCR-08.** Ein Eingang geht hin und zurück:

```fuga
(let [n  (+ (prev n 0) 1)
      k  (if (= n 2) 2 1)
      xs (for-each [i [1 2 3]] (* i k))]
  (if (= n 2) k (fold 0 xs (fn [a x] (+ a x)))))
```

Werte 6, 2, 6, 6. In Tick 2 braucht niemand `xs`, aber `main` braucht `k`, und `k` wird 2. In Tick 3 ist `k` wieder 1, wie bei der letzten Auswertung des `for-each`.

| Ausdruck | 1 | 2 | 3 | 4 |
| --- | --- | --- | --- | --- |
| `(for-each [i [1 2 3]] (* i k))` | L | – | D | D |
| `(fold 0 xs …)` | L | – | S | S |

In Tick 4 bleibt der `for-each` bei D: Stand er in Tick 3, ist seine letzte Auswertung die aus Tick 1, und seitdem ging `k` hin und zurück (T1). Der `fold` steht in Tick 3 so oder so: Läuft der `for-each`, ist sein Ergebnis bitweise dasselbe wie in Tick 1, und `xs` hat sich nicht geändert. Bräuchte `main` in Tick 2 `k` nicht, würde `k` dort nicht gerechnet, hätte sich nie geändert, und der `for-each` stünde in Tick 3 mit S.

**INCR-09, INCR-12 (eine Funktion als Eingang).** Was ein `fn` einfängt, ist ein Eingang dessen, der ihn bekommt:

```fuga
(let [n (+ (prev n 0) 1)
      g (if (< n 3) 1 2)
      f (fn [a x] (+ a (* x g)))]
  (fold 0 [1 2 3] f))
```

Werte 6, 6, 12, 12; der `fold` L S L S. Ohne den Satz über Funktionen stünde der `fold` in Tick 3, und ein Lauf, der stehen lässt, gäbe 6, 6, 6, 6; ZS-30 fände das.

**INCR-10, P3.** Bitweise: `-0.0` ist nicht `0.0`.

```fuga
(let [n  (+ (prev n 0) 1)
      z  (if (< n 3) 0.0 -0.0)
      xs (for-each [i [1.0 2.0]] (* i z))]
  (fold 1.0 xs (fn [a x] (/ a (+ x 1.0)))))
```

`z` ist 0.0, 0.0, −0.0, −0.0; `(= 0.0 -0.0)` gibt `true` (`spec.py run`), aber die Bits unterscheiden sich, und der `for-each` läuft in Tick 3: L S L S. Seine Elemente sind dann −0.0 und −0.0, und `(+ x 1.0)` gibt 1.0 wie vorher; der `fold` läuft in Tick 3, weil sich `xs` geändert hat, und gibt wieder 1.0: L S L S. Werte 1.0, 1.0, 1.0, 1.0 (`spec.py run`).

**INCR-11.** Ein Wert auf der GPU gilt als geändert, sobald er neu gerechnet wurde. Das Programm in F2 zeigt es unter B: In Tick 3 ändert sich `k`, `(generate …)` läuft und gibt bitweise dasselbe Raster, und `(* b 2.0)` läuft trotzdem: beide L S L S, Werte in jedem Tick ein Raster aus 0.0 (von Hand; ein Beispiel braucht `size=`, [[ADR-0062]]). Auf der CPU stünde der Verbraucher in Tick 3, weil sein Eingang bitweise derselbe ist (INCR-10). Das Modell vergleicht Raster nicht; es zählt jedes neu gerechnete Raster als geändert.

**INCR-13.** `now`, `random` und `new-id` hält das Modell an (Kästen `time-values` und `library`). Von Hand: `(for-each [s striche] (wackeln s (seconds now)))` läuft in jedem Tick.

**INCR-14 bis INCR-18, F5, P2.** Was im Bericht steht:

| Ausdruck | klein? | warum |
| --- | --- | --- |
| `(+ (prev n 0) 1)` | ja | Rechnung auf Zahlen |
| `(< n 3)`, `(if (< n 3) 1 2)` | ja | Vergleich von Zahlen; `if` rechnet nichts Eigenes (P2) |
| `(not an)` | ja unter F5 A | Rechnung auf `Bool` |
| `(* i k)` im Körper eines `for-each` | ja | eine Rechnung je Element auf Zahlen |
| `(for-each [i [1 2 3]] …)` | nein | läuft über eine Sammlung |
| `(fold 0 xs f)`, `(filter xs f)`, `(iterate 0 3 f)` | nein | laufen über eine Sammlung oder in Schritten |
| `[1 2 3]`, `(range 3)` | nein | bauen eine Liste |
| `(+ (fold 0 xs f) 1)` | ja | das `+` rechnet auf Zahlen; der `fold` darin steht für sich im Bericht (P2) |
| ein Aufruf eines eigenen Operators, dessen Körper einen `fold` enthält | nein | je Ausprägung (P2) |
| `(generate (rel 1.0) (fn [p] 0.5))` | ja unter F2 A und A1 | feste Arbeit je Texel |

**INCR-16.** Verschmelzen sieht man an keinem Wert. Der Bericht zeigt, wo es erlaubt ist: Teile, die nicht klein sind, dürfen nur dann zusammen laufen, wenn ihre Zeilen in jedem Tick dieselben sind; liefe ein Teil mit einem anderen, dessen Eingänge sich geändert haben, verletzte das INCR-06. Gegen den Satz verstößt also, wer zwei Teile mit verschiedenen Zeilen zusammen rechnet:

```fuga
(let [n  (+ (prev n 0) 1)
      k  (if (< n 3) 1 2)
      xs (for-each [i [1 2 3]] (* i 2))
      ys (for-each [x xs] (* x k))]
  (fold 0 ys (fn [a y] (+ a y))))
```

Werte 12, 12, 24, 24 (`spec.py run`). `xs` hat L S S S, `ys` und der `fold` haben L S L S. Die Runtime darf `ys` und den `fold` verschmelzen, `xs` nicht mit ihnen: Sonst liefe `xs` in Tick 3. Das Beispiel zur Kette aus `nf-abschluss.md`, `(|> xs (for-each [x] (* x 2.0)) (filter (fn [x] (> x 0.0))) (for-each [x] (sqrt x)))`: Alle drei hängen nur an `xs`; ändert sich `xs`, laufen alle drei, sonst keiner. `|>` und `sqrt` kennt das Modell nicht (Kästen `rewrites` und `library`).

**INCR-19, Z8.** Je Element:

```fuga
(let [n  (+ (prev n 0) 1)
      xs (if (< n 3) [1 2] [1 5])]
  (for-each [k xs] (fold 0 (range k) (fn [a y] (+ a y)))))
```

Werte `[0|1]`, `[0|1]`, `[0|10]`, `[0|10]`.

| Ausdruck | 1 | 2 | 3 | 4 |
| --- | --- | --- | --- | --- |
| `[1 2]` | L | S | – | – |
| `[1 5]` | – | – | L | S |
| `(for-each [k xs] …)` | L | S | L | S |
| `(range k)` im Element 0 | L | S | S | S |
| `(fold 0 (range k) …)` im Element 0 | L | S | S | S |
| `(range k)` im Element 1 | L | S | L | S |
| `(fold 0 (range k) …)` im Element 1 | L | S | L | S |

Im Element 0 ist `k` in jedem Tick 1; dass die Liste in Tick 3 eine andere ist, ändert dort nichts. Mit `:key k` gehört der `fold` zum Schlüssel: Schlüssel 1 L S S S, Schlüssel 2 L S und danach nicht mehr, Schlüssel 5 – – L S (P5).

**INCR-20.** Eine Funktion steht dort, wo sie aufgerufen wird:

```fuga
(let [f (fn [k] (fold 0 (range k) (fn [a i] (+ a i))))]
  (for-each [x [1 2]] (f x)))
```

Werte `[0|1]` in jedem Tick (`spec.py run`). Bericht: `[1 2]` L S S S, der `for-each` L S S S, `(range k)` und `(fold 0 (range k) …)` je im Element 0 und im Element 1 L S S S.

**INCR-21.** In den Durchläufen eines `fold` steht nichts:

```fuga
(let [n (+ (prev n 0) 1)
      k (if (< n 3) 1 2)]
  (fold 0 [[1 2] [3 4]] (fn [a x] (+ a (* k (fold 0 x (fn [b y] (+ b y))))))))
```

Werte 10, 10, 20, 20 (`spec.py run`). Der äußere `fold` L S L S, weil seine Funktion `k` einfängt; der innere `fold` steht nicht im Bericht: Er läuft in jedem Durchlauf, wenn der äußere läuft, und sonst nicht („dort läuft das Ganze oder nichts“, `nf-abschluss.md` Punkt 5).

**INCR-22, P6.** Ein Zweig, der nicht läuft, behält, was in ihm steht:

```fuga
(let [n (+ (prev n 0) 1)]
  (if (= n 2) 0 (fold 0 [1 2 3] (fn [a x] (+ a x)))))
```

Werte 6, 0, 6, 6. Bericht: `[1 2 3]` und der `fold` L – S S. Mit `(reset-when (= n 3) …)` um den `fold` stünde in Tick 3 D (P6).

**INCR-23, P4, P11.** Eine Zelle, deren Eingänge sich nicht ändern:

```fuga
(let [xs (prev xs (for-each [i [1 2 3]] (* i 2)))]
  (fold 0 xs (fn [a x] (+ a x))))
```

Werte 12, 12, 12, 12. Der Startwert, der `for-each`, wird nur in Tick 1 gebraucht: L – – –. Der Wert der Zelle ist in jedem Tick bitweise derselbe; der `fold` L S S S.

**INCR-24.** Nativer Zustand, etwa `delay`, läuft in jedem Tick seines Kontexts; das Modell kennt keinen nativen Operator (Kasten `native-state` in [[42-reset-when]]).

**INCR-25.** Von Hand, `nf-abschluss.md`, „Durchgespielt“: „`(try (teuer-nativ x) :else ersatz)`: der native Operator scheitert an einem Defekt (das GPU-Gerät geht verloren) und ginge danach wieder; `x` ändert sich nicht | Solange etwas darin ohne Wert bleibt, wird bei jedem Bedarf neu gerechnet; das Ergebnis kehrt von selbst zurück“. Das Modell kennt weder Scheitern noch `try` (Kasten `failure`). So kehrt nach einem Defekt von selbst zurück, was wieder geht (`nf-abschluss.md` Punkt 8).

**INCR-26, Z7.** Zum Beispiel unter INCR-02 sagt `explain` für den `for-each`: „läuft nicht“ in Tick 2, sonst „bei Änderung von `n`“. Zum ersten Beispiel unter INCR-06: „einmal“.

**P10.** Im Körper eines `every-when`:

```fuga
(let [n (+ (prev n 0) 1)]
  (every-when (= n 3) (fold 0 [1 2 3] (fn [a x] (+ a x)))))
```

Werte 6, 6, 6, 6 (`spec.py run`). Der Körper läuft in Tick 1 (erste Aktivierung) und in Tick 3. Bericht: `[1 2 3]` und der `fold` L – S –. In Tick 3 läuft der Körper, aber der `fold` steht, weil sich keiner seiner Eingänge geändert hat.

**N1 bis N4.** Die Tabelle in F3. Zu N2: Unter A hat die Zelle `strokes` in 15-strich-leben die Rate „in jedem Tick“, weil ihr neuer Wert aus `aged` kommt und `aged` `now` liest; eine Zelle, die nur zählt, `(+ (prev n 0) 1)`, hat sie nicht. Das Modell hält an `now`, `random`, `new-id` und an nativem Code an; `W-KOSTEN-02` und `W-KOSTEN-03` zeigt es erst, wenn diese Teile im Modell sind.

**N6.** Das Beispiel in F2: Das Aggregat über `(* b 2.0)` hat unter A L S L S.

**N7.** Die Zeile `(not an)` unter INCR-14 bis INCR-18.

**N5.** Eine Zelle im Körper eines `for-each`, dessen Ergebnis niemand braucht:

```fuga
(let [n  (+ (prev n 0) 1)
      zs (for-each [x [10 20]] (let [c (+ (prev c 0) 1)] (+ x c)))]
  (if (< n 3) [0 0] zs))
```

Werte `[0|0]`, `[0|0]`, `[13|23]`, `[14|24]` (`spec.py run`; heute, weil das Modell jede Bindung rechnet, nach dem Bau wegen N5). Die Zellen `c` laufen in den Ticks 1 und 2, obwohl `main` `zs` nicht braucht. Liefe der `for-each` erst in Tick 3, wäre der Wert dort `[11|21]`.

**ZS-30.** Die Beispiele unter INCR-09 und INCR-12 (eine Funktion als Eingang) und unter INCR-08: Ein Lauf, der stehen lässt, was der Bericht „steht“ nennt, gibt dieselben Werte wie der Lauf, der alles rechnet. So sähe ein Verstoß aus: ein Speicher, der die Funktion nicht als Eingang zählt, gibt 6, 6, 6, 6 statt 6, 6, 12, 12.

## Was der Bau an entschiedenen Regeln ändert

| Regel | Beispiel | heute | nach dem Bau |
| --- | --- | --- | --- |
| [[COLL-55]] (decided) | `(for-each [x [1 2] :key x] (* x 2))` | hält am Kasten `smallness` | `W-HINWEIS-01` in Zeile 1, Werte `[2|4]` |
| [[COLL-56]] (decided) | `(for-each [x [1 2] :key x] (fold 0 (range x) (fn [a i] (+ a i))))` | hält am Kasten `smallness` | kein Hinweis, Werte `[0|1]` |

Dazu ändern sich, ohne eine entschiedene Regel: das Beispiel am Kasten `smallness` in 64-collections, `(for-each [x [1 2] :key x] (+ x 1))` (`W-HINWEIS-01`, Werte `[2|3]`), das Beispiel mit `zaehlen` in 54-types (`W-HINWEIS-01` in Zeile 2, Wert 2), die Angabe `implementation` von [[LET-16]] und [[EFFECT-08]] (proposed) und die Prosa in [[50-fn]] (Z4). Beide Beispiele von COLL-55 und COLL-56 bekommen ein Ergebnis, wo heute keines ist, und sagen dasselbe wie ihr Satz; sie gehen in die Entscheidung des Pakets ein und werden mit deinem Merge entschieden.

Welche weiteren Beispiele und kleinen Programme durch F4 Werte bekommen, zeigt `risk` am Bau.

## Neue Codes

| Code | Art | Satz |
| --- | --- | --- |
| `W-KOSTEN-02` | Hinweis | N1 (F3), mit N2 und N3 |
| `W-KOSTEN-03` | Hinweis | N4 |

`W-KOSTEN-01` (Textur pro Element) gehört dem Paket Raster und GPU; die beiden neuen Hinweise sprechen ebenfalls über Kosten.

## Nicht in diesem Paket

| Was | wohin | warum |
| --- | --- | --- |
| `kern.md` 7 Nr. 19: Swap als Änderung, was stehen bleibt, `:const` | Paket Speichern und Laden (Pull Request 211, N46 bis N48) | dort zugeordnet; „bleibt stehen“ meint dort, was dieses Paket „steht“ nennt |
| `kern.md` 7 Nr. 20: `every-when` hält genau; Abschalten und Überbrücken als Gesten; Name `bypass` | [[EVERY-02]], [[ZS-20]], [[EFFECT-06]]; NM und Werkzeuge | die Form gibt es; die Gesten sind Werkzeug |
| `^materialize` (`nf-abschluss.md` Punkt 4) | Werkzeuge, NM | eine Schreibweise für Hinweise am Ausdruck hat `10-reading` nicht |
| Rechnen neben dem Tick, vorab rechnen, `ready` (NF Schritt 3, zweiter Teil) | eigenes Paket | nicht entschieden |
| Raten beim Senden, eine Quelle sagt, wann sie neu geliefert hat | NG | Vorgabe an NG |
| was nativer Code je Eingang erfährt, die Angabe „klein“ an `defnative` | NJ | Vorgabe an NJ; im Modell Kasten `library` |
| `changed?`, der Zähler „wie oft gerechnet“ als Operator | NM | Vorgabe an NM |
| Kosten im Preflight | NK | Vorgabe an NK |
| Speicher und Budget dessen, was steht (INCR-26, zweiter Teil) | Kasten `memory` | das Modell kennt keinen Speicher |
| was gerechnet wird, solange jemand es ansieht (`kern.md` 4.1 Nr. 6, Nachtrag: „außer solange jemand es ansieht (nur in `:develop` und `:rehearsal`)“), und die neunte Invariante „Hinsehen ändert nichts“ | Werkzeuge, `:develop` | im Modell sieht niemand hin |
| ob die Engine am Bericht gemessen wird | späteres Paket der Engine | [[ADR-0054]] misst Befunde, Werte und Wirkungen |
| `now`, `random`, `new-id`, Strings, Blöcke | Kästen `time-values`, `library`, `values`, Takt der Blöcke | Teile außerhalb des Pakets |

## Überschneidungen mit offenen Pull Requests

- **Speichern und Laden (Pull Request 211).** Es nimmt `kern.md` 7 Nr. 19 und zitiert Nr. 14 in seiner Karte F5 (ob ein `every-when`-Körper nach dem Swap läuft, wenn nur ein Name neuen Code hat; entschieden „A: Nein, nur eigener Code“). Sein N47 sagt „bleibt stehen“, was dieses Paket mit dem Bericht zeigt. Es reserviert ZS-26 bis ZS-29 und das Kapitel 69-swap; dieses Paket nimmt ZS-30 und 71-incremental. Wer zuerst auf `main` ist, gibt dem anderen die Sätze; wer als zweiter baut, zeigt „bleibt stehen“ nach einem Swap im Bericht.
- **Übergänge (Pull Request 199).** `xfade` rechnet einen Zweig, solange sein Gewicht über 0 liegt (`kern.md` 8 Nr. 2), und der Payload eines ausblendenden Zweigs wird gehalten. Unter F4 ist ein Zweig mit Gewicht 0 ein inaktiver Zweig: Nichts darin wird gebraucht, und was darin steht, bleibt (INCR-22). Was dieses Paket am Bericht zeigt, zeigt es dort ebenso, sobald `xfade` im Modell ist.
- **Restfragen (Pull Request 206).** NR-57 ist dort mit „Ja, das ist Zustand“ entschieden: Ein Körper, der das Bit seines Elements liest, hat Zustand. Ein solcher Körper bekommt dann kein `W-HINWEIS-01` ([[COLL-55]]), unabhängig von „klein“.
- **Lizenzen und Spikes (Pull Request 246).** Es nimmt ADR-0083 und ADR-0084; dieses Paket nimmt deshalb ADR-0085 (in der Planung des Projekts so eingetragen). Inhaltlich keine Berührung.
- **Module (Pull Request 212).** Keine Berührung; seine Kapitel und Codes nimmt dieses Paket nicht.
- **Kern-Verweise (Pull Request 221).** [[EFFECT-09]] und [[PREV-03]] tragen Sätze aus Nr. 17 in anderen Worten (Z3); ob `sources` sie dafür zählt, sagt jenes Paket.
- **Reparaturen (Issue #228, Pull Request 245, Entwurf).** Es fasst [[COLL-55]] und [[COLL-56]] als Paar aus altem und neuem Satz an, dazu [[CYCLE-01]], [[LET-04]] und [[DEFOP-05]], die nur `prev` nennen, wo [[LET-03]] `prev` und `readback` nennt. Sein Dokument legt die Beispiele von COLL-55 und den Code `key_without_state` zu COLL-56. Was es an COLL-55 und COLL-56 ändert, nimmt der Bau dieses Pakets mit: Die Beispiele unter „Was der Bau an entschiedenen Regeln ändert“ gehen dann an die Notiz, die dort steht. P7 zählt `readback` wie eine Zelle als Wurzel.
- **Schnelleres Prüfen (Pull Requests 237, 241, 243).** ZS-30 rechnet Programme zweimal (T2); der Bau misst die Zeit gegen die Budgets, die Pull Request 241 einführt.
- **Szenarien (Pull Request 224, seit 8e472fc auf `main`).** Dieses Dokument steht auf 79d2b79 und liest SZ-08 bis SZ-12 von `main`: SZ-08 und SZ-10 lesen `now`, SZ-12 rechnet über einen Garten, der in jedem Tick altert. In F3 stehen SZ-08 und SZ-12; SZ-10 rechnet aus `now` nur Kleines, das danach durch eine Zelle geht (`nachleuchten`), und bekommt unter A und B keinen Hinweis. SZ-09 und SZ-11 lesen weder `now` noch `random`.

## Belege

- `python model/spec.py sources` auf 79d2b79: `kern.md` 7 hat 20 Sätze, 7 mit Regel und 2 über ihre Quellen; ohne Regel 1, 2, 5, 8, 11, 14, 15, 16, 17, 18, 19.
- `python model/spec.py run` auf 79d2b79 für jedes Programm, bei dem „`spec.py run`“ steht, mit den genannten Werten; zu `(let [a (* 340282346638528859811704183484516925440.0 2.0)] 1)` `not determined  non-finite`, zu `(let [x y] 1)` `not determined  library: Name y in Zeile 1` (der Prüfer der Typen hält an `y`; daran ändert F4 nichts).
- Am Kasten `smallness` halten vier Beispiele: [[COLL-55]], [[COLL-56]], das Beispiel am Kasten in 64-collections und `zaehlen` in 54-types.
- `kern.md` 7 Nr. 13 bis 18, 4.1 Nr. 6, 4.6 Nr. 2, 6.3 Nr. 4, 6.5, 9.3 und 9.4; `nf-abschluss.md` Abschnitt 5 (Entscheidung, Ausgangslage, Befund, Prüfung Z1 bis Z16, Vorschlag 1 bis 13, Durchgespielt, Grenzen, Vorgaben); Korpus 01-julia (Zeilen 38 bis 63), 15-strich-leben, 18-klang, 25-szene3d, 31-daten, 36-bedienung, `projekt/lib/pinsel`.

## Was danach passiert

Sagst du, dass du bereit bist, gibt es keine Karte, außer du willst F2, F3 oder einen anderen Punkt auf einer. Dann baut der Pull Request: ADR-0085 mit jedem Punkt einzeln, das Kapitel 71-incremental mit INCR-01 bis INCR-27 und den Sätzen N1 bis N7, ZS-30, die Hinweise `W-KOSTEN-02` und `W-KOSTEN-03`, die Kästen `memory` und `uploads`, Code im Modell und einen Review mit frischem Kontext. Gemergt wird nur auf dein „merge PR n“.
