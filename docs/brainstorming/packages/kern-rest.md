# Kern-Rest: die 16 Sätze von `kern.md`, die noch keine Regel zählt

Paket Kern-Rest, [Issue #338](https://github.com/fugator/fugator/issues/338). Geschrieben am 22.12.2026, geprüft an `main` bei c2fef68; seither ist Pull Request 319 auf `main` (a08912d), und `python model/spec.py sources` zählt dort dieselben Zahlen. Dieses Paket hat keine Karte. Als „Stand vor der ersten Karte“ ([[ADR-0043]] Satz 7) gilt darum der Commit, der die Durchsicht mit frischem Blick einarbeitet; der Pull Request nennt ihn. Ab einer Karte, oder sobald du das Dokument gelesen hast, kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Worum es geht

**Anlass.** Johannes schrieb am 22.12.2026 um 11:52:54 UTC: „Btw. Haben Grade nahezu unbegrenzte Tokens ... Bis 25.12“. Sein Ziel seit dem 17.12.: das Modell in Python dieses Jahr fertig, die Engine ab Januar. Der Koordinator gab diesem Thread daraufhin die 16 nummerierten Sätze von `kern.md`, die `python model/spec.py sources` auf `main` bei c2fef68 ohne Regel zählt: „For each one, find out what it needs: a rule and code in the model, only a reference to rules that already carry it, or a reason why the model leaves it out.“ Dazu: „Preparing only: no cards and no building until he says so.“ und „Leave out whatever can only be decided after the GPU spikes in January, and say which sentences those are.“ Dieses Dokument ist die Vorbereitung; es enthält keinen Code. Wo ein Ergebnis „heute“ heißt, hat das Modell es an c2fef68 gerechnet; die Ergebnisse unter den neuen Sätzen sind von Hand aus ihrem Wortlaut gerechnet.

**Ergebnis.** Jeder der 16 Sätze ist unten Teil für Teil gegen die Regeln gehalten. Es ergeben sich vier Gruppen:

| Gruppe | Sätze | was der Bau bringt |
| --- | --- | --- |
| Regeln tragen sie schon ganz, nur zählt es kein Weg | kern 2 Nr. 8, 4.1 Nr. 4, 4.6 Nr. 1, 4.6 Nr. 2 | je einen Eintrag unter `covers` von ADR-0106 |
| Es fehlt eine Regel mit Code | kern 4.4 Nr. 2, 7 Nr. 11 | eine Regel für den Eintritt in einen Zweig von `match` (N1); einen Hinweis für Zustand aus Nachrichten von außen an der falschen Stelle (N2 bis N4), mit `covers` |
| Was fehlt, ist kein Inhalt des Modells, sondern Werkzeug, Formatierer oder Stil | kern 2 Nr. 10, 10.2 Nr. 8 | eine neue Eigenschaft `outside` (Wurzel R1), mit je einem Eintrag |
| Nicht in diesem Paket | kern 2 Nr. 11, 2 Nr. 13, 3 Nr. 9, 4.1 Nr. 9, 4.4 Nr. 6, 6.4 Nr. 1, 7 Nr. 5, 7 Nr. 20 | nichts; unten steht je, wohin der Satz gehört |

| Stand | mit Regel | über Quellen | über eine Entscheidung | außerhalb des Modells | ohne |
| --- | --- | --- | --- | --- | --- |
| `main` bei c2fef68 und a08912d | 54 | 17 | 23 | — | 16 |
| mit diesem Paket (Empfehlung) | 55 | 17 | 28 | 2 | 8 |
| ohne R1 | 55 | 17 | 28 | — | 10 |
| ohne R1 und ohne den Eintrag zu kern 4.1 Nr. 4 (K1) | 55 | 17 | 27 | — | 11 |

Mit dem Paket „Operatoren mit Zustand“ der Bibliothek Teil 2 (eigener Thread) kommt kern 4.4 Nr. 6 dazu; dann bleiben sieben.

**Nur nach den Spikes im Januar.** Nur ein Teil von kern 7 Nr. 5 hängt an der Hardware: Rückstand, Aufholen und Hänger sind Zeit auf echter Hardware, und [[ADR-0084]] zitiert aus Abschnitt 15 von `blueprint-v4.md` für S3 „S3 Ausgänge: mehrere Fenster mit verschiedenen Bildraten, Present-Schicht, Frame Pacing, Device Lost, Fallback-Prozess“ (der Abschnitt selbst ist nicht entschieden). kern 4.1 Nr. 9 (native Operatoren) wartet nicht auf einen Spike, sondern auf das Thema Native (NJ): Keiner der drei Spikes misst nativen Zustand. Der Zweifel zu kern 4.6 Nr. 1 hängt an [[NR-13]] (ein `Id` in einem GPU-Körper), das der Plan der Pakete zu den Fragen legt, die auf die GPU-Spikes warten; den Satz trägt er nicht (Z1).

**Was sich an Urteilen ändert.** Unter der Empfehlung ändert keine Antwort einen Wert oder einen Fehler, den das Modell heute einem Programm gibt, und kein Beispiel einer entschiedenen Regel. Neu sind: Werte für Programme, die heute am Kasten `match-entry` anhalten (N1), dort auch `E-REIN-05` nach [[ENTER-09]], und ein Hinweis, wo heute keiner steht (N2 bis N4). `kern.md` bleibt, wie es ist ([[conventions]], „Übergang“).

**So liest du es.** Keine Karte (Abschnitt „Einteilung“); einen Punkt kannst du dir als Karte holen, am ehesten den Hinweis N2 bis N4. Zuerst Wurzel, Konflikte und Zweifel, dann die Sätze, je mit dem kern-Satz, den Regeln, die ihn tragen, dem, was sie nicht tragen, und dem Vorschlag. Dein Merge des Pull Requests entscheidet jeden Punkt so, wie er hier steht ([[ADR-0047]] Satz 4).

## Einteilung: welche Punkte eine Karte bekommen

Keiner. Nach [[ADR-0079]] Satz 1 bekommt ein Punkt eine Karte „nur, wenn man seine Antwort beim Schreiben oder auf der Bühne spürt: wenn ein Programm eines Szenarios oder des Korpus unter den Antworten einen Fehler bekommt oder nicht, oder anders aussieht, klingt oder abläuft.“ Je Punkt:

| Punkt | Art | spürbar? | Karte |
| --- | --- | --- | --- |
| R1 Eigenschaft `outside` | Wurzel; Ausnahme zu [[ADR-0078]] Karte 2 A (Konflikt) | nein: ändert nur Zahlen von `sources` und `gaps` | nein (Satz 4) |
| K1 Eintrag zu kern 4.1 Nr. 4 | Konflikt mit [[ADR-0078]] Karte 2 A und [[ADR-0098]] „Folgen“ | nein | nein (Satz 4) |
| N1 Eintritt in einen Zweig von `match` | Satz aus entschiedenem Text (E7); Zweifel, was „derselbe Zweig“ ist (Z5) | kein Programm des Korpus oder der Szenarien liest `(entered?)` in einem Zweig von `match`; `SZ-01` liest es in einem Zweig von `xfade`, den [[FADE-15]] schon auf ein `if` umschreibt | nein |
| N2 bis N4 Hinweis nach W5 Regel 5 | Frage ohne entschiedene Antwort (das Kriterium); die Empfehlung liest „von außen“ (Konflikt) | `19-fehler`, `SZ-11` und `SZ-12` bekommen einen Hinweis, kein Fehler; welche, hängt an der Antwort (Z2) | nein (Satz 4); auf deinen Wunsch ja (Satz 5) |
| die übrigen Einträge unter `covers` | Zuordnung | nein | nein |
| Z1 bis Z5 | Zweifel | nein | nein |

Verlangst du für einen Punkt eine Karte, bekommt er eine ([[ADR-0079]] Satz 5).

## Wurzel, Konflikte und Zweifel (ohne Karte)

### R1 Sätze, deren Rest kein Inhalt des Modells ist

**Die Lage.** Zwei Sätze sagen fast nur etwas über Werkzeuge, den Formatierer und den Stil: kern 2 Nr. 10 („Werkzeuge ändern gezielt; die kanonische Form gilt für neu Geschriebenes und als Formatierer“) und 10.2 Nr. 8 („Stilregel für Bibliothek, Formatierer und LLM, kein Fehler“). Was sie über Fuga selbst sagen, tragen schon Regeln. Der Rest wird nie eine Regel des Modells: Das Modell hat keine Werkzeuge und keinen Formatierer, und eine Stilregel, die „kein Fehler“ ist, gibt keinem Programm ein anderes Urteil. Unter [[ADR-0078]] Karte 2 A kommen solche Sätze auf keine Liste: „14 Einträge; die acht halb getragenen bleiben in gaps, bis ihr Rest eine Regel hat.“ Ihr Rest bekommt aber nie eine Regel, und `gaps`, aus dem Issues geschnitten werden, nennt sie dann für immer.

**Vorschlag (empfohlen): eine eigene Liste `outside`.** Nach dem Vorbild von [[ADR-0078]], mit drei Sätzen:

> W1. Eine entschiedene Entscheidung kann unter der Eigenschaft `outside` nummerierte Sätze von `kern.md` nennen, deren Teile Regeln tragen, bis auf Teile, die nur Werkzeuge, den Formatierer oder eine Stilregel betreffen, die kein Fehler ist, jeden mit den Regeln, die ihn tragen.
>
> W2. `python model/spec.py sources` zählt einen solchen Satz in einer eigenen Spalte, und `gaps` zählt ihn dann nicht als Satz ohne Regel.
>
> W3. `check` meldet einen Eintrag, dessen Satz es in `kern.md` nicht gibt, der eine Notiz nennt, die keine Regel, Zusage oder Annahme mit dem Status `decided` oder `proposed` ist, oder dessen Satz auch ein Eintrag unter `covers` nennt.

Zu W1: Ein Eintrag hat die Form von `covers`, `"kern X Nr. N [[REGEL]] …"`, ein Eintrag je Zeile, mit mindestens einer Regel. Die Entscheidung nennt je Eintrag, welche Teile außerhalb des Modells liegen und warum. Die Eigenschaft liegt außerhalb des Siegels, wie `covers` und `errata`; eine Änderung an ihr gibt `risk` die Klasse C, wie bei `covers` („the properties of a decided decision changed“).

Zu W2: Die Spalte heißt „outside the model“ und steht zwischen „through a decision“ und „without a rule“; die letzte Zeile nennt alle vier Zahlen und den Rest, etwa: „55 of 110 numbered sentences have a rule, 17 more through the sources they name, 28 more through a decision, 2 more outside the model; 8 have none.“ Ein Satz, der schon auf einem anderen Weg zählt, zählt nur dort. Für den „Übergang“ ([[conventions]]) steht ein so gezählter Satz nicht als Regel; was das für `kern.md` heißt, lässt R1 der späteren Entscheidung, die [[ADR-0078]] unter „Folgen“ nennt: „Was das für `kern.md` heißt, sagt eine spätere Entscheidung.“

Zu W3: Gemeldet werden auch ein Eintrag ohne diese Form und derselbe Satz zweimal. Die Meldungen nach dem Muster von `covers`: `outside "…", which is not "kern <X> Nr. <N> [[<rule>]] …"`, `outside kern X Nr. N, which is no numbered sentence of kern.md`, `outside kern X Nr. N a second time`, `outside kern X Nr. N with …, which is …, not a rule, guarantee or assumption that is decided or proposed` und neu `outside kern X Nr. N, which covers names too`.

Beispiele, von Hand: Mit den zwei Einträgen unten zeigt `sources` 2 Nr. 10 und 10.2 Nr. 8 in der Spalte „outside the model“; `gaps` nennt die zwei nicht mehr. Ein Eintrag `"kern 2 Nr. 99 [[LET-01]]"` meldet `outside kern 2 Nr. 99, which is no numbered sentence of kern.md`; ein Eintrag `"kern 2 Nr. 8 [[ISLAND-09]]"` neben dem Eintrag zu 2 Nr. 8 unter `covers` meldet `outside kern 2 Nr. 8, which covers names too`; ein Eintrag `"kern 2 Nr. 10 [[NR-13]]"` meldet `outside kern 2 Nr. 10 with NR-13, which is a question that is open, not a rule, guarantee or assumption that is decided or proposed`; ein Eintrag `"kern 2 Nr. 10"` ohne Regel meldet `outside "kern 2 Nr. 10", which is not "kern <X> Nr. <N> [[<rule>]] …"`.

**Was R1 an entschiedenem Text ändert (Konflikt).** R1 ist eine Ausnahme zu [[ADR-0078]] Karte 2 A: Die zwei Sätze verlassen `gaps`, obwohl ihr Rest keine Regel hat. Der Grund steht in der Begründung der Antwort, die du auf Karte 2 gewählt hast: „Die Zahl soll sagen, welcher Satz als Regel steht; unter A zeigt gaps weiter, wo noch Inhalt fehlt.“ Bei diesen zwei Sätzen fehlt dem Modell kein Inhalt; die Spalte „through a decision“ behält ihre Bedeutung, denn `outside` zählt getrennt. Ändern würde R1:

- [[ADR-0078]] „Zu Satz 2“: „die letzte Zeile nennt alle drei Zahlen und den Rest“. Sie nennt dann vier Zahlen und den Rest.
- [[ADR-0072]] „Folgen“ in der Fassung von [[ADR-0078]] („Was an entschiedenem Text nicht mehr gilt“): „Jetzt auch nur, wenn ihn kein Eintrag unter `covers` einer entschiedenen Entscheidung nennt.“ Dann auch nur, wenn ihn kein Eintrag unter `outside` nennt.
- [[conventions]], der Absatz zu `sources` und `gaps`: eine vierte Spalte und die Bedingung von `gaps`.

R1 ändert nicht, was für den „Übergang“ gilt ([[conventions]]: „`kern.md` wird abschnittsweise abgelöst, wenn alle Sätze eines Abschnitts als Regel stehen.“; [[ADR-0078]] „Zu Satz 2“: „Für den „Übergang“ steht ein so gezählter Satz als Regel.“).

**Gegenposition 1: nicht zählen.** Die zwei Sätze bleiben in `gaps`, und ADR-0106 nennt ihren Grund nur als Text, wie Antwort D von Karte 1 in [[ADR-0078]]. Kein Werkzeug und kein entschiedener Text ändert sich. Dagegen: Jedes spätere Paket, das `gaps` liest, prüft sie wieder, wie es dieses Paket tun musste.

**Gegenposition 2: unter `covers`, mit erweitertem Begriff „getragen“.** Ein Teil, der nur Werkzeuge betrifft, gälte als getragen, wenn die Entscheidung ihn nennt. Dagegen: Dann zählte „through a decision“ Sätze, deren Rest nie eine Regel wird, und das widerspräche der Begründung von Karte 2 oben.

**Ohne R1** zählen die zwei Sätze nicht, und alles andere dieses Pakets gilt unverändert.

### K1 kern 4.1 Nr. 4 hat [[ADR-0058]] geändert (Konflikt)

kern 4.1 Nr. 4: „Vorwärtsverweise gibt es nur in `prev`, als bloßer Name oder Feldpfad, auf einen Namen im selben oder einem umgebenden `let` (E1, E5, F02).“ [[ADR-0058]] hat diesen Satz mit Karte 8 erweitert: „[[LET-03]] bekommt den Wortlaut N15, „Vorwärtsverweise gibt es nur in `prev` und `readback`, als bloßer Name oder Feldpfad, auf einen Namen im selben oder einem umgebenden `let`.“ […] `kern.md` bleibt, wie es ist; LET-03 nennt statt der Quelle diese Entscheidung, und seine Prosa zitiert den alten Satz.“ Seither zählte der Satz nur noch über den `source` von [[LET-07]], und den hat [[ADR-0098]] entfernt: „Mit dem `source` von [[LET-07]] fällt der Weg, auf dem `python model/spec.py sources` kern 4.1 Nr. 4 zählte: Diesen Satz hat [[ADR-0058]] (N15, Karte 8) in [[LET-03]] geändert, und keine Regel trägt ihn mehr in seinem Wortlaut. Die Zählung sinkt deshalb von 95 auf 94 der 110 nummerierten Sätze.“

**Der Konflikt.** Das „nur in `prev`“ des alten Satzes stimmt nicht mehr: [[LET-03]] erlaubt Vorwärtsverweise auch in `readback`. Ein Eintrag unter `covers` sagt nach [[ADR-0078]] Karte 2 A, dass Regeln den Satz ganz tragen, und [[ADR-0098]] hat festgehalten, dass der Satz nicht mehr zählt.

**Empfehlung: der Eintrag `"kern 4.1 Nr. 4 [[LET-03]] [[LET-07]]"`, mit diesem Grund in ADR-0106.** Der Satz gilt heute in der Fassung, die [[ADR-0058]] entschieden hat, und die trägt [[LET-03]] ganz; dem Modell fehlt zu diesem Satz nichts, und `gaps` nennt sonst einen Satz, für den es kein Issue mehr gibt. Das ist derselbe Grund wie bei R1, nur ohne neue Eigenschaft. **Gegenposition:** kein Eintrag; der Satz bleibt, wie [[ADR-0098]] es sagt, ohne Zählung, und die Zahl „ohne“ ist eins höher. [[ADR-0078]] „Neue Wortlaute“ ist kein Vorbild: Dort blieb der Inhalt der Sätze gleich, hier hat er sich geändert.

Der Fehler des Modells bei `prev` über einem Feldpfad ([Issue #312](https://github.com/fugator/fugator/issues/312), Pull Request 345) ist ein Fehler des Modells, nicht der Regeln; der Pull Request ändert Beispiele, nicht die Zahlen von `sources`.

### N2 bis N4 lesen „von außen“ (Konflikt)

Die Empfehlung unter kern 7 Nr. 11 gibt den Hinweis nur für Events aus einer Quelle, die weder eine Island des Programms noch `show` noch ein `Trigger` ist. Das liest „Nachrichten von außen“ (kern 7 Nr. 11) mit W5 Regel 4, „(Protokolle, Geräte-Dialoge, Sitzungen)“, und nimmt die Trigger aus, obwohl [[61-ports]] und [[72-sources]] einen `Trigger` zu den Quellen zählen, die keine Island des Programms sind. Das ist eine Lesart, die kein entschiedener Text so sagt; die Antworten 2 und 3 unten lesen weiter, Antwort 4 enger.

### Z1 kern 4.6 Nr. 1 und [[NR-13]]

kern 4.6 Nr. 1 sagt „`Id` ist ein CPU-Typ“, [[ID-01]] „`Id` ist ein Typ der CPU“. Was geschieht, wenn ein `Id` doch in einem GPU-Körper steht, fragt [[NR-13]]: „Kein entschiedener Text sagt, ob ein `Id` in einem GPU-Körper stehen darf, als Ergebnis von `new-id` oder `id-of` dort oder eingefangen von außen.“ **Empfehlung:** Der Satz ist getragen; NR-13 fragt nach einer Folge, die der Satz nicht nennt. Fiele die Antwort von NR-13 gegen „CPU-Typ“ aus, änderte eine neue Entscheidung auch diesen Eintrag.

### Z2 Ein Hinweis ist kein Fehler

Unter N2 bis N4 bekommen `korpus/19-fehler.fuga` (Zeile 40) und die Szenarien `SZ-11` (Zeile 54) und `SZ-12` (Zeile 67) einen Hinweis; unter anderen Antworten andere Programme (Tabelle unter kern 7 Nr. 11). [[ADR-0079]] Satz 1 nennt als spürbar, dass ein Programm „einen Fehler bekommt oder nicht“; ein Hinweis ist kein Fehler, und kein Wert ändert sich. **Empfehlung:** keine Karte, nach Satz 4 als Zweifel genannt. Weil der Hinweis aber in drei Programmen der Bühne erscheint, ist das der Punkt, den du dir am ehesten als Karte holst (Satz 5).

### Z3 kern 7 Nr. 20 und [[ADR-0080]] T3

[[ADR-0080]] sagt unter T3: „kern 7 Nr. 20 zählte nur, weil der alte Wortlaut von [[EVERY-01]] zufällig darin stand, und kommt auf keine Liste.“ Dieses Paket setzt den Satz auf keine Liste (unten, „Nicht in diesem Paket“): Ihm fehlt Inhalt, die Umschreibung fürs Überbrücken hat weder Form noch Namen. Damit berührt es T3 nicht. Käme der Satz später auf eine Liste, unter `covers` oder `outside`, berührte das T3 und bräuchte eine eigene Entscheidung.

### Z4 [[ADR-0092]] Z10 sagt, 4.6 zähle schon

[[ADR-0092]] Z10: „Von `kern.md` 4.6 und 6.4 zählen danach 4.6 Nr. 1 und Nr. 2 über die Regeln von [[75-identity]] und 6.4 Nr. 1 über [[DRAW-01]], [[DRAW-04]] und [[GPU-39]]; 6.4 Nr. 2 kommt mit dem Paket „Zeichnen in 3D“.“ Gezählt hat `sources` sie nie, denn [[ADR-0092]] hat keine Liste `covers`. Für 6.4 Nr. 1 hat [[ADR-0094]] das schon richtiggestellt: „**`kern.md` 6.4 Nr. 1 zählt nicht.** […] dieser Eintrag trägt ihn nicht ganz (gesetzter Text und das Hochladen nur bei anderem Wert fehlen) und nennt ihn darum nicht.“ Für 4.6 Nr. 1 und 2 erfüllen die Einträge unten, was Z10 sagt; ADR-0106 nennt Z10 unter „schon genannt“ und ändert nichts an ihm.

### Z5 Was „derselbe Zweig“ eines `match` ist

N1 rechnet „derselbe Zweig“ als dasselbe Paar aus Muster und Ausdruck: [[MATCH-09]] „`(match wert ((Show l) ausdruck) (_ ausdruck))`: Zweige sind Paare (W10).“ Dagegen steht [[SWAP-09]]: „Die Stelle enthält den Zweig immer; der Zweig eines `match` ist sein Fall, nicht seine Position.“ Das sagt, wie die Stelle einer Zelle über einen Swap einen Zweig nennt, und für Zweige mit geschachteltem Muster, deren äußerer Fall derselbe ist, fragt [[NR-40]] eben das: „Wie die Stelle einer Zelle einen Zweig von `match` nennt, dessen Muster geschachtelt ist, sagt der Text nicht.“ Innerhalb eines Laufs sagt NR-40 selbst, dass solche Zweige getrennt sind: „Hier hat jeder der beiden ersten Zweige eine eigene Zelle `n`; der äußere Fall `(Kommando)` nennt beide. Das Modell rechnet das Programm; wie die Stelle die Zelle nennt, braucht es dafür nicht, erst ein Swap ([[SWAP-09]])“. **Empfehlung:** Im Lauf ist ein Zweig sein Paar, wie seine Zellen; über einen Swap gilt [[SWAP-09]], und wo es nicht reicht, hält das Modell weiter an [[NR-40]] an. Unter der anderen Lesart, ein Zweig sei sein äußerer Fall, ergäbe das dritte Beispiel unter kern 4.4 Nr. 2 `true, false, false, false` statt `true, true, false, false`.

## Die Sätze, die Regeln schon ganz tragen (je ein Eintrag unter `covers`)

[[ADR-0078]] führte drei dieser Sätze noch als halb getragen: „Nicht auf der Liste stehen die acht Sätze, die Regeln nur zum Teil tragen (kern 2 Nr. 8, 2 Nr. 11, 2 Nr. 13, 4.4 Nr. 2, 4.6 Nr. 1, 4.6 Nr. 2, 6.4 Nr. 1, 7 Nr. 17; Karte 2)“. Für 4.6 Nr. 1 und 2 kam der Rest danach: [[ADR-0092]] brachte die Regeln von [[75-identity]]. Für 2 Nr. 8 stand der Rest schon in [[ADR-0056]], F1 Folge 4 (unten); das Dokument von Kern-Verweise hatte den Körper nur nicht geprüft. Karte 2 A sagt für beide Fälle, dass sie kommen: „bis ihr Rest eine Regel hat“. kern 4.4 Nr. 2 bekommt seinen Rest mit N1.

### kern 2 Nr. 8

> `(defisland name :tick 120 :in [(n Typ :from quelle)] :out [(n Typ)] körper)`; `:tick 120`, `:tick 48000 :block 256`, `:tick :display`, `:tick (block 512 :of 48000)` (W10, E13, K20).

Getragen, Teil für Teil:

- der Kopf mit Name und Paaren: [[ISLAND-09]]: „Der Kopf einer Island ist ihr Name und danach Paare aus einem Schlüsselwort und seinem Wert in beliebiger Folge; jedes Schlüsselwort steht höchstens einmal, und `:tick` muss dabei sein.“
- die vier Takte: [[ISLAND-10]]: „Hinter `:tick` steht eine positive ganze Zahl, `:display` oder `(block n :of f)` mit positiven ganzen Zahlen n und f.“ und [[ISLAND-11]]: „`:block n` mit einer positiven ganzen Zahl n steht nur an einer Island, hinter deren `:tick` eine Zahl steht.“
- `:in` und `:out`: [[PORT-01]]: „Unter `:in` und `:out` steht ein Vektor von Einträgen `(name Typ angaben…)`; ein Eingang kennt die Angaben `:from`, `:init`, `:read`, `:offset` und `:on`, ein Ausgang `:init` und `:to`.“
- `körper`: [[LET-05]]: „Ein Körper ist eine Folge von Ausdrücken. Sein Wert ist der des letzten; alle davor sind Wirkungen und haben den Typ `Unit`.“ und [[LET-12]]: „Hat ein Ausdruck vor dem letzten eines Körpers nicht den Typ `Unit`, ist das ein Fehler.“

Schon genannt: [[ADR-0056]] unter „Die Folgen der Karten“, F1 Folge 4: „Der Körper ist eine Folge nach [[LET-05]]: Vor dem letzten Ausdruck steht, was den Typ `Unit` hat. | [[LET-05]] und [[LET-12]], die das Modell im Körper einer Island rechnet; die Beispiele stehen in [[ISLAND-09]]“; Folgen 1, 2 und 5 nennen [[ISLAND-10]], [[ISLAND-11]] und [[PORT-01]]. Das Paket Kern-Verweise hatte den Körper noch als nicht getragen geführt („welcher entschiedene Text sie trägt, ist vorher zu prüfen“); es ist F1 Folge 4.

Eintrag: `"kern 2 Nr. 8 [[ISLAND-09]] [[ISLAND-10]] [[ISLAND-11]] [[PORT-01]] [[LET-05]] [[LET-12]]"`

### kern 4.1 Nr. 4

> Vorwärtsverweise gibt es nur in `prev`, als bloßer Name oder Feldpfad, auf einen Namen im selben oder einem umgebenden `let` (E1, E5, F02).

Getragen in der Fassung von [[ADR-0058]] N15 (Konflikt K1): [[LET-03]]: „Vorwärtsverweise gibt es nur in `prev` und `readback`, als bloßer Name oder Feldpfad, auf einen Namen im selben oder einem umgebenden `let`.“; worauf ein Feldpfad verweist, [[LET-07]]: „Außer unter `module` und `use` verweist ein Feldpfad auf den Namen vor seinem ersten Punkt.“

Schon genannt: [[ADR-0058]] (der alte Satz in [[LET-03]]) und [[ADR-0098]] „Folgen“.

Eintrag (unter K1): `"kern 4.1 Nr. 4 [[LET-03]] [[LET-07]]"`

### kern 4.6 Nr. 1

> `Id` ist ein CPU-Typ: vergleichbar, als Schlüssel erlaubt, sonst undurchsichtig. Quellen: `(event-id e)`, `(new-id salz…)`, `(id-of teil…)`. In GPU-Sammlungen ist die Identität Platz plus Generation (E8).

Getragen:

- „CPU-Typ: vergleichbar, als Schlüssel erlaubt, sonst undurchsichtig“: [[ID-01]]: „`Id` ist ein Typ der CPU: Ids vergleichen mit `=`, ein `Id` ist ein Schlüssel, und sonst gibt es mit ihm nichts zu rechnen.“
- die drei Quellen: [[ID-02]] („`(event-id e)` gibt dem Event `e` ein `Id` aus Sitzung (dem Lauf), Absender und dem Zähler der Events dieses Absenders […]“), [[ID-03]] („`(new-id salz…)` gibt ein `Id` aus Sitzung, Island, Aufrufstelle samt Element-Schlüssel, Tick und Salz […]“), [[ID-04]] („`(id-of teil…)` gibt ein `Id` nur aus den Argumenten: gleiche Argumente, gleiches `Id`.“)
- „In GPU-Sammlungen ist die Identität Platz plus Generation“: [[ID-07]]: „In einem Pool ist die Identität eines Elements sein Platz und seine Generation.“

Schon genannt: [[ADR-0092]] Z10 (Z4). Zweifel: [[NR-13]] (Z1).

Eintrag: `"kern 4.6 Nr. 1 [[ID-01]] [[ID-02]] [[ID-03]] [[ID-04]] [[ID-07]]"`

### kern 4.6 Nr. 2

> `(random salz)` kommt aus dem Seed der Island, der Aufrufstelle, dem Tick und dem Salz, ohne Session. `(hash …)` hängt nur an den Argumenten. Im Pixel-Delegate ist die Position als Salz nötig (E8, E9). Nachtrag vom 03.12.2026 (NF Schritt 2): `random` und `new-id` lesen Tick und Kontext und sind nicht umgebungsfrei; `hash`, `id-of` und `event-id` sind es. Wer einen Wert nur aus einem Seed will, nimmt `hash`; der Name für eine Zahl zwischen 0 und 1 daraus gehört NM und soll sich von `random` deutlich unterscheiden (`31` hat beides verwechselt).

Getragen:

- der erste Satz: [[RAND-01]]: „`(random salz…)` gibt eine `Float` von 0 bis unter 1 aus dem Seed der Island, der Aufrufstelle, dem Tick und dem Salz, ohne Sitzung; […]“
- `hash` und der Name für die Zahl zwischen 0 und 1: [[RAND-05]]: „`(hash x…)` gibt ein `Int` nur aus den Argumenten, `(hash-float x…)` daraus eine `Float` von 0 bis unter 1; […]“. Dass der Name sich von `random` unterscheidet, sagt [[ADR-0092]] P16: „Die Zahl zwischen 0 und 1 aus `hash` heißt `hash-float`: Der Name sagt, woher die Zahl kommt, und teilt mit `random` keinen Wortteil (`kern.md` 4.6 Nr. 2).“
- die Lage als Salz im Pixel-Delegate: [[RAND-08]]: „Liest kein Salz eines `random` im Delegate von `generate` den ersten Parameter des Delegates, ist es `E-ZUFALL-01`.“, und für die Slots von `draw` [[DRAW-71]]: „Liest kein Salz eines `random` in `:fragment` von `draw` oder `draw-strokes` den ersten Parameter des Slots, ist es `E-ZUFALL-01`.“
- der Nachtrag, erster Satz: [[RAND-07]]: „`random` und `new-id` lesen Tick und Kontext; `hash`, `hash-float`, `id-of` und `event-id` sind umgebungsfrei; […]“
- „(`31` hat beides verwechselt)“: [[ADR-0092]] Z2 hat `31-daten` umgeschrieben („rechnet in `grow` mit `(hash-float seed)` und `(hash-float (+ seed 1))` statt mit `random`“); das ist eine Aussage über das Korpus, keine Regel, und braucht keine.

Schon genannt: [[ADR-0092]] Z10 (Z4).

Eintrag: `"kern 4.6 Nr. 2 [[RAND-01]] [[RAND-05]] [[RAND-07]] [[RAND-08]] [[DRAW-71]]"`

## Die Sätze, denen eine Regel fehlt

### kern 4.4 Nr. 2

> Derselbe Zweig eines `match` mit anderem Payload ist kein Eintritt. Im `for-each` ist ein neuer Schlüssel oder Index ein Eintritt, auf der GPU eine neue Generation des Platzes (E7).

Getragen: der zweite Satz, von [[EACH-14]] („`(entered?)` im Körper ist wahr, wenn Schlüssel oder Index neu sind, über einen Pool bei neuer Generation.“) und [[COLL-24]] („[…] die Generation steigt, der Zustand dort beginnt neu, und `(entered?)` ist wahr.“). Dass ein Zweig von `match` ein Kontext ist, sagt [[ENTER-02]]: „Kontext ist der nächste umgebende Zweig von `if` oder `match` oder der Element-Körper; […]“. Was ein Zweig ist, sagt [[MATCH-09]]: „`(match wert ((Show l) ausdruck) (_ ausdruck))`: Zweige sind Paare (W10).“

Nicht getragen: der erste Satz. Das Modell schreibt für die Zweige von `match` kein Bit und hält am Kasten `match-entry` an ([[46-entered]]): „Ein Zweig von `match` ist ein Kontext wie ein Zweig von `if` (kern 4.4 Nr. 1); derselbe Zweig mit anderem Payload ist kein Eintritt (kern 4.4 Nr. 2). Das Modell rechnet `match` ([[58-match]]), schreibt für seine Zweige aber kein Bit; wo ein `(entered?)` in einem Zweig gelesen würde, hält es an.“

**Vorschlag N1.** Eine neue Regel in [[46-entered]], im Wortlaut des Satzes, mit `source: "kern 4.4 Nr. 2 (E7)"`:

> N1. Derselbe Zweig eines `match` mit anderem Payload ist kein Eintritt.

Der Bau baut dazu den Kasten `match-entry`: Jeder Zweig von `match`, also jedes Paar (Z5), hat sein Bit wie ein Zweig von `if` ([[ENTER-04]]: „Ob ein Kontext bei der vorigen Aktivierung seines umgebenden Kontexts aktiv war, hält ein Bit im Zustand des umgebenden Kontexts.“). Dazu trägt [[58-match]] seine Zweige in `BRANCHES` ein, damit [[ENTER-09]] („In einem eigenen Zweig eines Startwerts ist `(entered?)` nicht erlaubt.“) auch für `match` gilt. `sources` zählt den Satz dann mit Regel; einen Eintrag unter `covers` braucht er nicht.

Beispiele, von Hand aus N1, [[ENTER-01]] und [[ENTER-02]] (heute halten alle am Kasten `match-entry` an):

- Derselbe Zweig mit anderem Payload: `(let [n (+ (prev n 0) 1) v (if (< n 3) (Some n) (None))] (match v ((Some x) (entered?)) ((None) false)))` ergibt `true, false, false, false`. Im ersten Tick läuft der Zweig `(Some x)` zum ersten Mal; im zweiten läuft er wieder, mit `2` statt `1`, und das ist kein Eintritt. Ohne N1, wenn ein anderer Payload ein Eintritt wäre, ergäbe es `true, true, false, false`. Mit `x` statt `(entered?)` und `0` statt `false` ergibt dasselbe Programm heute `1, 2, 0, 0`.
- Wieder hinein: `(let [n (+ (prev n 0) 1) v (if (= n 2) (None) (Some n))] (match v ((Some x) (entered?)) ((None) false)))` ergibt `true, false, true, false`, wie `(if (= n 2) false (entered?))` heute `true, false, true, false` ergibt.
- Ein anderer Zweig ist ein Eintritt, auch wenn er einen Fall mit dem ersten teilt (das Paar zählt, Z5):

  ```
  (defenum Befehl (Leeren) (Weg (id Int)))
  (defenum Eingang (Stift (x Float)) (Kommando Befehl))
  (let [n (+ (prev n 0) 1)
        e (if (< n 2) (Kommando (Leeren)) (Kommando (Weg n)))]
    (match e
      ((Kommando (Leeren)) (entered?))
      ((Kommando (Weg id)) (entered?))
      (_ false)))
  ```

  ergibt `true, true, false, false`: Tick 1 der erste Zweig, Tick 2 der zweite zum ersten Mal, Tick 3 und 4 derselbe zweite mit `3` und `4`. Mit `10` und `id` statt der beiden `(entered?)` und `0` statt `false` ergibt dasselbe Programm heute `10, 2, 3, 4`.
- Derselbe Zweig `_` mit einem anderen Fall: `(defenum Farbe (Rot) (Gruen) (Blau)) (let [n (+ (prev n 0) 1) f (if (< n 2) (Rot) (if (< n 3) (Gruen) (Blau)))] (match f ((Rot) false) (_ (entered?))))` ergibt `false, true, false, false`: Tick 2 läuft `_` zum ersten Mal, Tick 3 läuft es wieder, mit `(Blau)` statt `(Gruen)`. Mit `0` und `n` statt `false` und `(entered?)` ergibt es heute `0, 2, 3, 4`.
- Die beiden Beispiele des Kastens: `(defenum Phase (A) (B)) (let [t (+ (prev t 0) 1)] (match (if (< t 2) (A) (B)) ((A) (entered?)) ((B) (entered?))))` ergibt `true, true, false, false`; über einen Operator, der am Ort seines Aufrufs liest ([[DEFOP-17]]), `(defenum Phase (A) (B)) (defop frisch [] -> Bool (entered?)) (match (A) ((A) (frisch)) ((B) false))`, ergibt `true, false, false, false`.
- Im Startwert: `(defenum Phase (A) (B)) (let [x (prev x (match (A) ((A) (entered?)) ((B) false)))] x)` ergibt `E-REIN-05` in Zeile 2, wie `(let [x (prev x (if true (entered?) false))] x)` heute `E-REIN-05` in Zeile 1 ergibt.
- Die Sitzung des Kastens, in der ein Literal als Muster `E-MUSTER-01` gibt ([[MATCH-01]]), meldet weiter `[('E-MUSTER-01', 3)]` und hält danach an nichts mehr an: `[]` statt `['match-entry']`.

Was nicht dazugehört: Über einen Swap hängt die Stelle des Bits eines Zweigs mit geschachteltem Muster an [[NR-40]], das das Paket „Swap und Übergänge“ ([[ADR-0108]], eigener Thread) beantwortet; dort hält das Modell weiter an [[NR-40]] an. Kein Programm des Korpus oder der Szenarien liest `(entered?)` in einem Zweig von `match`; `SZ-01` liest es in einem Zweig von `xfade`, und den schreibt [[FADE-15]] schon auf ein `if` je Zweig um ([[FADE-27]]).

### kern 7 Nr. 11

> Logik mit Zustand über Nachrichten von außen steht auf oberster Ebene einer Island auf dem Raster (W5 Regeln 4 und 5).

W5 Regel 4 und 5 (`korpus/befunde.md`, entschieden): „4. Logik mit Zustand über Nachrichten (Protokolle, Geräte-Dialoge, Sitzungen) steht in einer Island nach dem Muster S1: Enum, reine Schrittfunktion, `fold` über die Events des Ports, `send` an die Deklaration. Viele gleiche laufen über `for-each … :key` (E3). Die Deklaration `Actor` mit `:handle` entfällt; `13` wird umgeschrieben.“ und „5. Solche Logik steht auf oberster Ebene einer Island auf dem Raster. In einem Zweig friert sie ein, in einer Island im Bildtakt wird sie unter Last langsamer. `check` gibt dafür einen Hinweis (Lint).“ Unter „Vorgaben“: „Für den Korpus (Schritt 5): `13` als Island; ein Fall für den Lint aus Regel 5.“

Getragen: dass Zustand in einer Island liegt, [[ISLAND-18]]: „Zustand, den ein Programm führt, liegt immer in einer Island (die eingebaute Island `show` eingeschlossen).“

Nicht getragen: der Hinweis. Entschiedener Text sagt, dass `check` einen gibt, aber nicht, woran es „Logik mit Zustand über Nachrichten“ erkennt. Das ist eine Frage ohne entschiedene Antwort; im Paket beantwortet sie dein Merge.

**Vorschlag N2 bis N4.** Drei neue Regeln in [[60-islands]], mit einem neuen Code `W-HINWEIS-20`:

> N2. Rechnet ein Ausdruck in einem Zweig von `if` oder `match` oder in einer Island im Bildtakt Zustand aus Nachrichten von außen, gibt `check` in seiner Zeile den Hinweis `W-HINWEIS-20`.
>
> N3. Ein Ausdruck rechnet Zustand aus Nachrichten von außen, wenn er Events aus einer Quelle liest, die weder eine Island des Programms noch `show` noch ein `Trigger` ist, auch über einen Aufruf, und in der Bindung eines Namens steht, dessen Zelle ein `prev` liest.
>
> N4. Der Aufruf eines Operators rechnet Zustand aus Nachrichten von außen, wenn ein Ausdruck in dessen Körper es tut.

Zu N2: „Zweig“ ist auch ein Zweig von `when` und von `xfade`, weil beide auf `if` umschreiben. Kein Zweig ist der Körper eines `for-each` („Viele gleiche laufen über `for-each … :key`“) und der eines `reset-when`, der in jedem Tick läuft; im Körper eines `every-when` ist ein Wert vom Typ `Events` schon `E-TAKT-01` ([[EVERY-11]]). Eine Island im Bildtakt ist nach [[ISLAND-20]] eine mit `:tick :display`, und `main`: „den Bildtakt (`:tick :display`, Standard für `main`; ohne Bildschirm fester Takt 60)“. Der Hinweis steht dort, wo die Events gelesen werden, nicht dort, wo der Name gebunden ist: Im Zweig ist es das Lesen, das ausfällt („In einem Zweig friert sie ein“). Der Hinweis ändert keinen Wert.

Zu N3: Events liest ein Ausdruck, an dem sie in die Rechnung kommen: `(port q n)` an einer solchen Quelle, der Name eines Eingangs mit `:from` an einer, oder ein Name, den ein `let` an einen solchen Wert bindet; ein Ausdruck um ihn herum, etwa das `fold`, zählt nicht noch einmal. „auch über einen Aufruf“ heißt wie bei [[EVERY-11]] für `E-TAKT-01`: „über einen aufgerufenen Operator (F30), über eine Funktion, die Events liest oder einfängt (F31)“. Quellen von außen sind damit Geräte und die übrigen Deklarationen wie `WebSocket`, `OscIn` oder `Tracker`; ein `Control` liefert keine Events. „Zelle“ ist hier die eines `prev`; die anderen Zellen von [[PURE-01]] („`prev`, der gehaltene Wert eines `every-when`, ein `for-each` mit Zustand im Körper, `(entered?)` in einem eigenen Zweig, nativer Zustand“) lesen keine Events oder sind kein Ort, an dem Nachrichten verloren gehen.

Zu N4: Den Körper eines Operators rechnet das Modell dort, wo er aufgerufen wird; als Definition gehört er nicht zu den Ausdrücken, die `main` bilden ([[TICK-03]]). Steht das Lesen im Körper auf oberster Ebene, bekommt darum der Aufruf den Hinweis; steht es dort in einem Zweig, bekommt es auch der Körper nach N2.

Beispiele, von Hand aus N2 bis N4. `Pen` ist das einzige Gerät, das das Modell kennt ([[SRC-03]]); was es liefert, stellt das Modell noch nicht zu ([[SRC-06]]), darum sind die Werte heute `0, 0, 0, 0`, und so bleiben sie:

- In `main`, im Bildtakt: Hinweis.

  ```
  (Pen stift)
  (let [s (+ (prev s 0) (count (port stift pen)))] s)
  ```

  ergibt `0, 0, 0, 0` (heute ebenso) und den Hinweis `W-HINWEIS-20` in Zeile 2.
- Auf oberster Ebene einer Island auf dem Raster: kein Hinweis.

  ```
  (Pen stift)
  (defisland welt :tick 120 :in [(pen (Events PenEvent) :from stift)] :out [(summe Int :init 0)]
    (let [s (+ (prev s 0) (count pen))] (send s -> summe)))
  (port welt summe)
  ```

  ergibt `0, 0, 0, 0`, ohne Befund (heute ebenso).
- In einem Zweig derselben Island: Hinweis; in den Ticks, in denen der Zweig nicht läuft, gehen die Events verloren.

  ```
  (Pen stift)
  (defisland welt :tick 120 :in [(pen (Events PenEvent) :from stift)] :out [(summe Int :init 0)]
    (let [t (+ (prev t 0) 1)
          s (if (> t 2) (+ (prev s 0) (count pen)) 0)]
      (send s -> summe)))
  (port welt summe)
  ```

  ergibt `0, 0, 0, 0` (heute ebenso) und den Hinweis `W-HINWEIS-20` in Zeile 4.
- Über einen Operator, aus `main` aufgerufen (N4): Hinweis am Aufruf.

  ```
  (Pen stift)
  (defop striche [] -> Int (let [s (+ (prev s 0) (count (port stift pen)))] s))
  (striche)
  ```

  ergibt `0, 0, 0, 0` (heute ebenso) und den Hinweis `W-HINWEIS-20` in Zeile 3, nicht in Zeile 2.
- Events ohne Zelle: kein Hinweis. `(Pen stift) (count (port stift pen))` ergibt `0, 0, 0, 0` ohne Befund: Kein `prev` liest einen Namen, in dessen Bindung das Lesen steht.
- Events einer Island des Programms: kein Hinweis.

  ```
  (defisland licht :tick 120 :out [(e (Events Int))] (send 1 -> e))
  (let [s (fold (prev s 0) (port licht e) (fn [a k] (+ a k)))] s)
  ```

  ergibt `0, 2, 4, 6` (heute ebenso), ohne Befund.
- Eine Zelle ohne Events: kein Hinweis. `(let [n (+ (prev n 0) 1)] n)` bleibt `1, 2, 3, 4`.

Im Korpus und in den Szenarien steht jedes Lesen von Events aus einem Gerät oder einer anderen Deklaration auf oberster Ebene einer Island auf dem Raster (`01-julia`, `18-klang`, `34-protokolle`, `36-bedienung`, in `korpus/neu/` dazu `SZ-02`, `SZ-07`, `SZ-16`), bis auf drei Stellen, die unter N2 bis N4 den Hinweis bekommen:

- `korpus/19-fehler.fuga` Zeile 40, in `main`: `w (fold (prev w (Wetter :temp 15.0 :wind 0.0)) (port wetter text)`, mit `(WebSocket wetter …)` in Zeile 12;
- `korpus/neu/SZ-12-garten.fuga` Zeile 67, in `main`: `(port matte tritte)` im `fold` über `(prev g (list Pflanze))`, mit `(Tracker matte :api :floor)` in Zeile 5, „(Events Vec2): wo jemand auftritt“;
- `korpus/neu/SZ-11-timeline-mit-spuren.fuga` Zeile 54, in der Island `ablauf` mit `:tick 120`: `offen (if (is alt None) false (or (any cmd (fn [c] (is c Go))) (prev offen false)))`, mit dem Eingang `(cmd (Events Cmd) :from pult)` und `(OscIn pult :port 8000)`. Hier ist das Wegfallen gewollt: Ein „Go“ zählt nur, wenn ein Sprung ansteht. Der Hinweis ist ein Hinweis; das Programm darf so bleiben.

Das Modell kennt `WebSocket`, `Tracker` und `OscIn` heute nicht und hält an ihnen an (Kästen `library` und `sources`); den Hinweis gibt es dort, sobald es sie kennt. Einen Eintrag unter `expects` bekommt keines der drei: `expects` nennt nur Fehler („`<file> <E-CODE>@<line> [[<rule>]]`“, [[ADR-0037]]), und der Treiber des Korpus vergleicht nur Fehler. Die Datei `19-fehler` ist damit der Fall des Korpus, den W5 unter „Vorgaben“ verlangt; eine neue Datei bringt der Bau nicht.

Andere Antworten, die ich verworfen habe (H: Hinweis, –: keiner):

| Antwort | was „von außen“ zählt | `19-fehler` 40, `SZ-12` 67, `SZ-11` 54 | `SZ-01` 13, `SZ-08` 40 und das Beispiel von [[SRC-20]] | `04-audio` 27 (in `neu/` 28) und das Beispiel von PREV-13 |
| --- | --- | --- | --- | --- |
| 1 (N2 bis N4, empfohlen) | Geräte und andere Deklarationen, kein `Trigger` | H | – | – |
| 2 | jede Quelle, die keine Island des Programms ist, auch ein `Trigger` ([[61-ports]]) | H | H | – |
| 3 | Events jeder Quelle, auch einer Island des Programms | H | H | H |
| 4 | nur das ganze Muster S1: Enum als Zustand, reine Schrittfunktion, `fold` über Events, `send` an eine Deklaration | – | – | – |

Dazu die Stelle: Stünde der Hinweis dort, wo die Zelle entsteht, also beim Namen ([[PREV-02]]: „Der Kontext eines Namens ist der Ort seiner Definition: `let`, wo es steht.“), statt dort, wo gelesen wird, bekämen `SZ-11` Zeile 54 und das dritte Beispiel oben keinen Hinweis, denn `offen` und `s` sind auf oberster Ebene gebunden.

Grund für 1: kern 7 Nr. 11 sagt „von außen“, und W5 Regel 4 meint „Protokolle, Geräte-Dialoge, Sitzungen“. Unter 2 bekäme das Beispiel von [[SRC-20]] (`fuga clean value=false,false,true,true,false,false`, das Programm der Karte K4 von [[ADR-0090]], ein Trigger in `main`) den Hinweis, und „clean“ hieße dort nicht mehr „der Prüfer meldet nichts“ ([[conventions]]); unter 3 dazu das Beispiel von PREV-13 (`fuga clean value=0,0,2`, seit Pull Request 319 auf `main`, ADR-0099). Beides änderte Beispiele entschiedener Regeln. Ein Trigger ist ein Knopf, kein Dialog: Was er auslöst, geht in `main` nicht verloren, es kommt im nächsten Bild an. Unter 4 schwiege der Hinweis gerade in den drei Programmen, die W5 Regel 5 meint.

Eintrag unter `covers`: `"kern 7 Nr. 11 [[ISLAND-18]] [[N2]] [[N3]] [[N4]]"`, mit den Kennungen, die N2 bis N4 beim Bau bekommen.

## Die Sätze, deren Rest außerhalb des Modells liegt (unter R1, je ein Eintrag unter `outside`)

### kern 2 Nr. 10

> Die Datei ist die Wahrheit. Ob `let`, verschachtelt oder `|>`, entscheidet, wer schreibt; Werkzeuge ändern gezielt; die kanonische Form gilt für neu Geschriebenes und als Formatierer (W2).

Getragen: Dass es die drei Schreibweisen gibt und `|>` dasselbe bedeutet wie die Verschachtelung: [[LET-01]] („Ein `let` hat die Gestalt `(let [name ausdruck …] körper)`: […]“) und [[DEFOP-31]] („`(|> a (f b))` ist `(f a b)`; […]“). Dass ein Wechsel zwischen ihnen nichts ändert, auch über einen Swap: [[ZS-26]] („Ein Swap auf dieselbe oder eine gleichbedeutende Fassung (anders formatiert, `|>` statt verschachtelt, andere Kommentare) ändert weder Zustand noch Ausgabe.“). Heute ergeben `(let [a (+ 1 2)] (* a 2))`, `(* (+ 1 2) 2)` und `(|> (+ 1 2) (* 2))` je `6`; kein Befund bevorzugt eine Schreibweise.

Außerhalb des Modells: „Die Datei ist die Wahrheit“ (W2 Regel 1: „Das Modell ist ihr geparster Stand; der Syntaxbaum bleibt verlustfrei erhalten, mit Kommentaren und Layout.“ Gemeint ist das Modell im Editor, nicht dieses), „entscheidet, wer schreibt“ (W2 Regel 2: „Kein Werkzeug baut um, was es nicht anfassen muss.“), „Werkzeuge ändern gezielt“ (W2 Regel 3) und „die kanonische Form gilt für neu Geschriebenes und als Formatierer“ (W2 Regel 4). Das sind Pflichten von Werkzeugen; das Modell liest nur Text und schreibt keinen.

Eintrag: `"kern 2 Nr. 10 [[LET-01]] [[DEFOP-31]] [[ZS-26]]"`

### kern 10.2 Nr. 8

> Stilregel für Bibliothek, Formatierer und LLM, kein Fehler: positionell ist, was durchfließt und was den Operator ausmacht, höchstens drei; was einstellt, ist benannt.

Getragen: dass es positionelle und benannte Parameter gibt und dass ihre Zahl kein Fehler ist: [[DEFOP-22]] („Im Parametervektor sind Einträge ohne Keyword positionell und Pflicht, in dieser Reihenfolge.“) und [[DEFOP-23]] („Ein Eintrag mit vorangestelltem Keyword ist benannt: `:wobble (wobble Float)`.“). Keine Regel begrenzt die Zahl. Heute ergibt `(defop summe4 [(a Int) (b Int) (c Int) (d Int)] -> Int (+ a b c d)) (summe4 1 2 3 4)` ohne Befund `10`, und `(defop hell [(x Float) :faktor (faktor Float :default 2.0)] -> Float (* x faktor)) (hell 0.25)` ohne Befund `0.5`.

Außerhalb des Modells: die Stilregel selbst. Sie ist ausdrücklich „kein Fehler“ und richtet sich an „Bibliothek, Formatierer und LLM“, nicht an `check`; ob ein Parameter „durchfließt“ oder „einstellt“, ist ein Urteil über seine Bedeutung. Nur „höchstens drei“ ließe sich zählen. Weil die Bibliothek im Vault liegt ([[73-library]]), könnte eine Prüfung sie daran halten; das wäre ein Werkzeug (`AGENTS.md` Regel 17, `area: tooling`), keine Regel von Fuga, und gehört nicht in dieses Paket.

Eintrag: `"kern 10.2 Nr. 8 [[DEFOP-22]] [[DEFOP-23]]"`

## Nicht in diesem Paket

| kern | was Regeln schon tragen | was fehlt | wohin |
| --- | --- | --- | --- |
| 2 Nr. 11 | K1 Regeln 1 bis 7: [[DEFOP-22]] bis [[DEFOP-30]], [[FN-01]], [[ENUM-05]], [[REC-07]] | K1 Regel 7, Ergänzung: „Ob ein Record führende positionelle Felder erklären darf, wie es die Deklarationen der Bibliothek tun (`(Cue 1 "Titel" …)`), entscheidet NK (X5).“; K1 Regel 8 (Stil) | NK, die Deklarationen der Show; K1 Regel 8 danach vielleicht unter `outside` |
| 2 Nr. 13 | `_` als Ausdruck und im Muster: [[TYPE-06]], [[TYPE-07]], [[TYPE-13]], [[MATCH-01]], [[READ-08]] | „folgt damit den Regeln für fehlende Werte (1.1, Nachtrag)“: Das Modell kennt Scheitern, `catch` und `try` nicht (Kästen `holes` in [[20-expressions]], `failure` in [[50-fn]], `missing-value-entry` in [[46-entered]]); das Loch im Feld einer Deklaration; der Satz über den Graphen (Editor) | ein Paket „Scheitern“ (kern 1.1, Nachtrag vom 02.12.2026: `catch`, `try`, `!`, `raise`); der Graph danach vielleicht unter `outside` |
| 3 Nr. 9 | „ein Typ oder ein Takt nein“: [[ISLAND-10]] (dessen Notiz den Satz nennt) und [[TYPE-14]]; „eine Rastergröße ja“: [[RASTER-24]], mit der Grenze aus [[RASTER-28]]; `:const`: [[SWAP-17]] | was eine Strukturstelle ist und was ein Swap mit einem Literal dort tut. [[SWAP-05]] vergleicht den unveränderten Aufruf „Wert-Literale nicht mitgezählt“; W8 Regel 4 zählt zur Struktur „Typen, Größen, Kapazitäten und Obergrenzen (`:capacity`, `:max`, Tiefe von `history`), Takte, Schrittzahlen“; das Modell lässt beim Vergleich jedes Literal weg (`masked` in [[SWAP-05]]). Ein Programm, in dem das zählt, steht unter der Tabelle | eine Frage für das Paket „Swap und Übergänge“ ([[ADR-0108]]); dem Thread gemeldet. Danach das Ableiten durch Aufrufe, das Zeigen in den Werkzeugen und das Falten |
| 4.1 Nr. 9 | dass nativer Zustand Zustand ist: [[PURE-01]], [[EACH-32]] | `delay`, die Schnittstelle des undurchsichtigen Zustands (anlegen, zurücksetzen, freigeben, Snapshot, wiederherstellen, übernehmen), die zwei Nachträge aus NE (Kasten `native-state` in [[42-reset-when]]) | ein Paket Native (NJ); kein Spike misst es, es kann vor dem Januar kommen |
| 4.4 Nr. 6 | nichts | `first?`, `age`, `rising`, `falling`, `changed?`, `became?`, `time-true`, `added`, `removed`; B1 Regel 4 | das Paket „Operatoren mit Zustand“ der Bibliothek Teil 2, abgesprochen mit dessen Thread am 22.12.2026 |
| 6.4 Nr. 1 | Kurve und Mesh als Werte ([[DRAW-01]], [[DRAW-16]]), nie lesbar in Delegates ([[GPU-39]], [[GPU-24]], [[DRAW-04]]); Hochladen für Sammlung und Bild ([[INCR-07]]) | „gesetzter Text“; das Hochladen von Geometrie nur bei anderem Wert (Kasten `uploads` in [[71-incremental]]) | ein späteres Paket des Zeichnens: [[ADR-0094]] nennt unter „Nicht in diesem Paket“ den gesetzten Text neben Zeichnen Teil 2; dann ein Eintrag unter `covers` |
| 7 Nr. 5 | die Wörter ([[ISLAND-12]]), `:replicate :exact` ([[ISLAND-13]]), `:max-dt` außerhalb von `:exact` ([[ISLAND-28]]) | „Eine Island im Bildtakt ist nie `:exact`“ mit der Ausnahme aus E13 („außer beim Rechnen ohne Echtzeit“, NI, Kasten `offline`); Rückstand, Aufholen, `:max-catchup`, Hänger, Größengrenze, „Wörter offen“ (Kasten `overrun`) | NI und ein Paket „Last“; Rückstand, Aufholen und Hänger nach dem Spike S3 |
| 7 Nr. 20 | `every-when` hält genau ([[EVERY-01]], [[EVERY-02]]); die Texte der Gesten: [[EFFECT-06]] und `when` | die Umschreibung fürs Überbrücken: „Der Name der Umschreibung gehört NM.“ (nf-abschluss.md 5 Punkt 13: „Der Name der Umschreibung (`bypass`) gehört NM.“); die Gesten selbst | NM; [[ADR-0080]] T3 (Z3) |

Zu 3 Nr. 9, das Programm: `(defrecord Teil (x Int)) (defop teile [(n Int)] -> Int (let [ps (append (prev ps (pool Teil :capacity n)) [(Teil :x 1)])] (count ps))) (- (teile 2) (teile 5))`, nach Tick 3 getauscht gegen dieselbe Fassung mit `(- (teile 5) (teile 2))`. Das Modell rechnet heute (`run --ticks 5`) `0, 0, -1, -2, -3`: Weil es `2` und `5` wegließ, unterscheidet es die Aufrufe nicht, und der erste in der neuen Fassung bekommt die Zelle des ersten in der alten. Zählen die Kapazitäten als Struktur, findet jeder Aufruf seine Zelle wieder, und Tick 4 ist `2`. Welche Lesart gilt, sagt kein entschiedener Text eindeutig („Wert-Literale“ kann jedes Literal meinen oder nur eines, das an keiner Strukturstelle steht, W8 Regel 2); nach `AGENTS.md` Regel 5 ist das eine Frage oder ein Fehler des Modells, kein Rest außerhalb des Modells. Darum steht der Satz nicht unter R1.

Zu 7 Nr. 5: Das Paket Islands hat den ersten Satz ausdrücklich an NI gegeben: „Der erste Satz von kern 7 Nr. 5 mit der Ausnahme aus E13 geht nach NI (Kasten `offline`)“ (`islands.md`, Belege). Rückstand und Hänger sind Zeit auf echter Hardware: Was ein Tick braucht, rechnet das Modell nicht („Im Lauf eines Programms rechnet jeder Tick ohne Dauer“, Kasten `overrun`).

## Zusagen

Welche Zusagen unter [[80-guarantees]] ein Vorschlag berühren kann (`AGENTS.md` Regel 13):

- **N1** berührt alles, was `(entered?)` vergleicht: [[ZS-20]] und [[ZS-21]] (`every-when true` und `reset-when false` um `p`), [[ZS-27]] („Was ein Swap nicht zuordnet, beginnt wie bei einem frischen Start (Startwert, Eintritt).“), [[ZS-26]] und [[ZS-28]] (die Stelle des Bits über einen Swap) und [[ZS-29]] (kein Eintritt nach `:resume`). Sie halten, weil ein Zweig von `match` sein Bit genau so bekommt wie ein Zweig von `if`, für den sie schon halten, und weil das Modell über einen Swap dort weiter anhält, wo [[NR-40]] offen ist. Kein Treiber baut `match` (in [[58-match]] steht kein Block `small`); dass sie halten, steht darum nur in diesem Absatz, kein Fall eines Treibers zeigt es.
- **N2 bis N4** geben einen Hinweis. Zusagen über ganze Programme vergleichen Fehler und Werte, und „Befunde, die keine Fehler sind, zählen nicht“ ([[ADR-0049]], zitiert in [[80-guarantees]]); kein Wert ändert sich. Jede Zusage hält darum, wie sie vorher hielt.
- **R1** und die Einträge unter `covers` und `outside` ändern keine Regel, kein Beispiel und kein Urteil des Modells, nur die Zahlen von `sources` und `gaps` und was `check` an einer Entscheidung prüft; wie bei [[ADR-0078]] hält jede Zusage, wie sie vorher hielt.

## Kennungen

- ADR-0106 (die Entscheidung des Pakets; mit den Threads der anderen Pakete abgesprochen: ADR-0105 „Gemälde und Animation“, ADR-0107 „Bibliothek Teil 2“, ADR-0108 „Swap und Übergänge“).
- Regeln mit der nächsten freien Nummer ihres Präfixes beim Bau: N1 in [[46-entered]] (heute wäre es ENTER-16), N2 bis N4 in [[60-islands]] (heute wären es ISLAND-37 bis ISLAND-39; ISLAND-36 ist seit Pull Request 319 auf `main`).
- Code `W-HINWEIS-20` für N2 (`W-HINWEIS-17` nimmt das Paket „Zeichnen und Raster“; beim Bau nimmt N2 die nächste freie Nummer).
- Fragen: keine; NR-130 bis NR-134 waren für dieses Paket zurückgelegt und gehen zurück, wenn der Bau keine braucht.
- Eigenschaft `outside` und die Spalte „outside the model“ (R1).

## Der Bau

Erst auf dein Wort. Der eine Pull Request bringt:

- ADR-0106 mit `status: decided`, Bereich `language`, mit `covers` (2 Nr. 8, 4.1 Nr. 4, 4.6 Nr. 1, 4.6 Nr. 2, 7 Nr. 11) und, unter R1, `outside` (2 Nr. 10, 10.2 Nr. 8); die Sätze N1 bis N4 und W1 bis W3 als Zitat; jeden Punkt ohne Karte einzeln; unter „Was an entschiedenem Text nicht mehr gilt“ die drei Stellen unter R1 und, unter K1, dass kern 4.1 Nr. 4 wieder zählt, gegen [[ADR-0098]] „Folgen“; das Siegel.
- N1 mit Code: den Kasten `match-entry` gebaut; seine beiden Beispiele und seine Sitzung bekommen die Ergebnisse von oben, der Absatz unter „Was das Modell noch nicht enthält“ in [[58-match]] und seine Funktion `match_entry` fallen weg, [[58-match]] trägt seine Zweige in `BRANCHES` ein, und die Prosa von [[ENTER-09]] („Für die Zweige eines `match` schreibt das Modell noch kein Bit“) wird berichtigt. Das ändert die Prosa einer entschiedenen Regel, nicht ihren Satz.
- N2 bis N4 mit Code in [[60-islands]], der Hinweis `W-HINWEIS-20`, mit den Beispielen von oben.
- Unter R1: `model/spec.py` (`sources`, `gaps`, `check` lesen `outside`), `model/selftest.py` (Mängel, die `check` melden muss, und Aufrufe von `sources` und `gaps` in einer Kopie, wie bei [[ADR-0078]]; `AGENTS.md` Regel 18), [[conventions]] (die Eigenschaft und der Absatz zu `sources` und `gaps`).

Die Klasse ist C (neue Entscheidung, Werte für Programme, die heute an `match-entry` anhalten, Prosa einer entschiedenen Regel), mit Teilen der Klasse B (das Werkzeug). Weil sich Code des Modells ändert, laufen `check`, `mutation.py` und `selftest.py`. N1 überschneidet sich mit dem Paket „Swap und Übergänge“ nur über [[NR-40]], das dort bleibt.

## Belege

- `python model/spec.py check --no-drivers` auf `main` bei c2fef68 und auf diesem Zweig: „Result: ok“ (4595 Beispiele; „Wording: 1028 of 1028 …“, „Seals: 94 of 94 …“). Der volle `check`, `mutation.py` und `selftest.py` liefen nicht; dieser Pull Request bringt nur dieses Dokument.
- `python model/spec.py sources` auf `main` bei c2fef68 und bei a08912d: „54 of 110 numbered sentences have a rule, 17 more through the sources they name, 23 more through a decision; 16 have none.“
- `python model/spec.py run` auf `main` bei c2fef68, für die Werte, die oben „heute“ heißen: die Programme unter kern 4.4 Nr. 2 mit `(entered?)` „not determined  match-entry: (entered?) in einem Zweig von match, Zeile …“, mit `x` und `0` „values   1, 2, 0, 0“, das Programm mit `Befehl` „values   10, 2, 3, 4“, das mit `Farbe` „values   0, 2, 3, 4“, die beiden `if` „values   true, false, false, false“ und „values   true, false, true, false“, der Startwert mit `if` „finding  E-REIN-05 line 1“; unter kern 7 Nr. 11 die vier Programme mit `Pen` je „values   0, 0, 0, 0“, das mit `licht` „values   0, 2, 4, 6“; `korpus/19-fehler.fuga` „not determined  sources: (port wetter text) in Zeile 40“; unter 3 Nr. 9 „values   gpu[0], gpu[0], gpu[-1], gpu[-2], gpu[-3]“; unter kern 2 Nr. 10 dreimal „values   6, 6, 6, 6“; unter kern 10.2 Nr. 8 „values   10, 10, 10, 10“ und „values   0.5, 0.5, 0.5, 0.5“.
- Die Zahlen unter „Ergebnis“ sind von Hand gezählt: einer mehr mit Regel (4.4 Nr. 2), fünf mehr über eine Entscheidung, zwei außerhalb des Modells. Die Durchsicht hat sie an einer Kopie mit den fünf Einträgen unter `covers` und N1 bis N3 nachgerechnet: „55 … 17 … 28 …; 10 have none“.
- Gesucht nach jedem Lesen von `(port …)` und `:from` an einer Deklaration, die kein `Trigger` und kein `Control` ist, in allen `.fuga` unter `korpus/`, `korpus/neu/` und `korpus/projekt/`, und nach `(entered?)` in allen `.fuga` dort. Wert-Ports wie `bodies` eines `Tracker` oder `touches` eines `Touch` liefern Listen, keine Events.

## Nachträge

### Nachtrag vom 22.12.2026, 13:08 UTC: kern 3 Nr. 9 hat noch keinen Ort

Der Thread des Pakets „Swap und Übergänge“ ([[ADR-0108]]) hat den Punkt zu [[SWAP-05]] und kern 3 Nr. 9 geprüft und nimmt ihn nicht in sein Paket auf; er nennt ihn dort als eigene Frage zu einem entschiedenen Satz. Die Zeile zu 3 Nr. 9 unter „Nicht in diesem Paket“ gilt darum so: Der Satz gehört zu keinem Paket, das jetzt vorbereitet wird; was fehlt, ist eine Frage (`AGENTS.md` Regel 5) oder ein Fehler des Modells, mit dem Programm unter der Tabelle. Sonst ändert sich nichts: keine Empfehlung, keine Zahl.

### Nachtrag vom 22.12.2026, 15:45 UTC: Zu kern 3 Nr. 9 ist entschieden, was strukturell ist

Unter der Tabelle „Nicht in diesem Paket“ steht zu 3 Nr. 9: „Welche Lesart gilt, sagt kein entschiedener Text eindeutig“. Das stimmt nicht; der Thread des Pull Requests 350 hat die Stelle gefunden. N23 (`nd-abschluss.md`, Block 4, „entschieden am 01.12.2026“) sagt von der „Eigenschaft eines Parameters oder einer Angabe: Ein Literal dort ist Struktur (W8 Regeln 2 und 4, K6)“: „strukturell; das Literal dort ist ein Struktur-Literal, jedes andere ein Wert-Literal“. W8 Regel 4 zählt „Kapazitäten und Obergrenzen (`:capacity`, `:max`, Tiefe von `history`)“ zur Struktur, „für Operatoren in Fuga folgt es aus dem Körper“.

Im Programm unter der Tabelle sind `2` und `5` damit Struktur-Literale. „Wert-Literale nicht mitgezählt“ ([[SWAP-05]]) lässt sie nicht weg, jeder Aufruf findet seine Zelle wieder, und das Ergebnis ist `0, 0, -1, 2, 3`. Das Modell gibt `0, 0, -1, -2, -3`; das ist ein Fehler des Modells ([Issue #369](https://github.com/fugator/fugator/issues/369)), keine offene Frage. Dort steht auch, dass erst eine Regel sagen muss, was ein Struktur-Literal und was ein Wert-Literal ist.

Damit gilt für 3 Nr. 9, gegen die Tabelle und gegen den Nachtrag von 13:08 UTC: Was fehlt, ist eine Regel zu diesen Wörtern und der Code dazu, und beides gehört zu Issue #369. Der Satz bleibt außerhalb dieses Pakets; keine Empfehlung und keine Zahl ändert sich.
