# Kern-Rest: die 16 Sätze von `kern.md`, die noch keine Regel zählt

Paket Kern-Rest, [Issue #338](https://github.com/fugator/fugator/issues/338). Stand vor der ersten Karte: 22.12.2026, geprüft an `main` bei c2fef68. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Worum es geht

**Anlass.** Johannes schrieb am 22.12.2026 um 11:52:54 UTC: „Btw. Haben Grade nahezu unbegrenzte Tokens ... Bis 25.12“. Sein Ziel seit dem 17.12.: das Modell in Python dieses Jahr fertig, die Engine ab Januar. Der Koordinator gab diesem Thread daraufhin die 16 nummerierten Sätze von `kern.md`, die `python model/spec.py sources` auf `main` bei c2fef68 ohne Regel zählt: „For each one, find out what it needs: a rule and code in the model, only a reference to rules that already carry it, or a reason why the model leaves it out.“ Dazu: „Preparing only: no cards and no building until he says so.“ und „Leave out whatever can only be decided after the GPU spikes in January, and say which sentences those are.“ Dieses Dokument ist die Vorbereitung; es enthält keinen Code, und kein Ergebnis unten hat das Modell gerechnet, wo nicht „heute“ dabeisteht. Die Ergebnisse unter den neuen Sätzen sind von Hand aus ihrem Wortlaut gerechnet.

**Ergebnis.** Jeder der 16 Sätze ist unten Teil für Teil gegen die Regeln gehalten. Es ergeben sich vier Gruppen:

| Gruppe | Sätze | was der Bau bringt |
| --- | --- | --- |
| Regeln tragen sie schon ganz, nur zählt es kein Weg | kern 2 Nr. 8, 4.1 Nr. 4, 4.6 Nr. 1, 4.6 Nr. 2 | je einen Eintrag unter `covers` von ADR-0106 |
| Es fehlt eine Regel mit Code | kern 4.4 Nr. 2, 7 Nr. 11 | eine Regel für den Eintritt in einen Zweig von `match` (N1); einen Hinweis für Logik mit Zustand über Nachrichten an der falschen Stelle (N2, N3), mit `covers` |
| Was fehlt, ist kein Inhalt des Modells, sondern Werkzeug, Stil oder Compiler | kern 2 Nr. 10, 3 Nr. 9, 10.2 Nr. 8 | eine neue Eigenschaft `outside` (Wurzel R1), mit je einem Eintrag |
| Nicht in diesem Paket | kern 2 Nr. 11, 2 Nr. 13, 4.1 Nr. 9, 4.4 Nr. 6, 6.4 Nr. 1, 7 Nr. 5, 7 Nr. 20 | nichts; unten steht je, wohin der Satz gehört |

| Stand | mit Regel | über Quellen | über eine Entscheidung | außerhalb des Modells | ohne |
| --- | --- | --- | --- | --- | --- |
| `main` bei c2fef68 | 54 | 17 | 23 | — | 16 |
| mit diesem Paket (Empfehlung) | 55 | 17 | 28 | 3 | 7 |
| ohne R1 | 55 | 17 | 28 | — | 10 |

Mit dem Paket „Bibliothek Teil 2“ ([[ADR-0107]], eigener Thread) kommt kern 4.4 Nr. 6 dazu; dann bleiben sechs.

**Nur nach den Spikes im Januar.** Nach den Spikes S1 bis S3 ([[ADR-0084]]) und mit der Engine entscheidbar sind kern 7 Nr. 5 (Rückstand, Aufholen, Hänger: S3 misst Frame Pacing und mehrere Bildraten an einer GPU) und kern 4.1 Nr. 9 (native Operatoren und ihr undurchsichtiger Zustand, NJ). Ein Zweifel zu kern 4.6 Nr. 1 hängt an [[NR-13]] (ein `Id` in einem GPU-Körper), das ebenfalls auf die Spikes wartet; den Satz trägt er nicht (Z1).

**Zusagen.** Keine Antwort ändert ein Urteil des Modells über ein Programm, das heute einen Wert oder einen Fehler bekommt, mit zwei Ausnahmen, die unten stehen: N1 gibt Programmen einen Wert, die heute am Kasten `match-entry` anhalten, und N2 gibt einen Hinweis, wo heute keiner steht. `kern.md` bleibt, wie es ist ([[conventions]], „Übergang“).

**So liest du es.** Keine Karte (Abschnitt „Einteilung“). Zuerst die Wurzel und die Zweifel, dann die Sätze, je mit dem kern-Satz, den Regeln, die ihn tragen, dem, was sie nicht tragen, und dem Vorschlag. Dein Merge des Pull Requests entscheidet jeden Punkt so, wie er hier steht ([[ADR-0047]] Satz 4).

## Einteilung: welche Punkte eine Karte bekommen

Keiner. Nach [[ADR-0079]] Satz 1 bekommt ein Punkt eine Karte „nur, wenn man seine Antwort beim Schreiben oder auf der Bühne spürt: wenn ein Programm eines Szenarios oder des Korpus unter den Antworten einen Fehler bekommt oder nicht, oder anders aussieht, klingt oder abläuft.“ Je Punkt:

| Punkt | Art | spürbar? | Karte |
| --- | --- | --- | --- |
| R1 Eigenschaft `outside` | Wurzel; berührt den Grund von [[ADR-0078]] Karte 2 | nein: ändert nur Zahlen von `sources` und `gaps` | nein (Satz 4) |
| N1 Eintritt in einen Zweig von `match` | Satz aus entschiedenem Text (E7), keine Wahl | kein Programm des Korpus oder der Szenarien liest `(entered?)` in einem Zweig von `match` mit Payload; `SZ-01` liest es in einem Zweig von `xfade`, den [[FADE-15]] schon auf ein `if` umschreibt | nein |
| N2, N3 Hinweis nach W5 Regel 5 | Frage ohne entschiedene Antwort (das Kriterium) | `19-fehler` bekommt unter N2 einen Hinweis, unter Antwort 2 keinen; ein Hinweis ist kein Fehler (Z2) | nein (Satz 4, Zweifel genannt) |
| die `covers`-Einträge | Zuordnung | nein | nein |
| K1 kern 4.1 Nr. 4 nach [[ADR-0058]] N15 | Zweifel | nein | nein |
| Z1 bis Z4 | Zweifel | nein | nein |

Verlangst du für einen Punkt eine Karte, bekommt er eine ([[ADR-0079]] Satz 5).

## Wurzel und Zweifel (ohne Karte)

### R1 Sätze, deren Rest kein Inhalt des Modells ist

**Die Lage.** Drei Sätze sagen fast nur etwas über Werkzeuge, den Formatierer, den Stil der Bibliothek oder den Compiler: kern 2 Nr. 10 („Werkzeuge ändern gezielt; die kanonische Form gilt für neu Geschriebenes und als Formatierer“), 3 Nr. 9 („Der Compiler leitet es durch Aufrufe hindurch ab; die Werkzeuge zeigen es, bevor jemand den Wert ändert. […] Live faltet der Compiler nur über Strukturstellen“) und 10.2 Nr. 8 („Stilregel für Bibliothek, Formatierer und LLM, kein Fehler“). Was sie über Fuga selbst sagen, tragen schon Regeln. Der Rest wird nie eine Regel des Modells: Das Modell hat keine Werkzeuge, keinen Formatierer und keinen Plan eines Swaps, und kein Urteil, das es über ein Programm fällt, hängt an diesem Rest. Unter [[ADR-0078]] Karte 2 A kommen solche Sätze auf keine Liste: „14 Einträge; die acht halb getragenen bleiben in gaps, bis ihr Rest eine Regel hat.“ Ihr Rest bekommt aber nie eine Regel, und `gaps`, aus dem Issues geschnitten werden, nennt sie dann für immer.

**Vorschlag (empfohlen): eine eigene Liste `outside`.** Nach dem Vorbild von [[ADR-0078]], mit drei Sätzen:

> W1. Eine entschiedene Entscheidung kann unter der Eigenschaft `outside` nummerierte Sätze von `kern.md` nennen, deren Teile Regeln tragen, bis auf Teile, die nur Werkzeuge, den Formatierer, den Stil oder den Compiler betreffen, jeden mit den Regeln, die ihn tragen.
>
> W2. `python model/spec.py sources` zählt einen solchen Satz in einer eigenen Spalte, und `gaps` zählt ihn dann nicht als Satz ohne Regel.
>
> W3. `check` meldet einen Eintrag, dessen Satz es in `kern.md` nicht gibt, der eine Notiz nennt, die keine Regel, Zusage oder Annahme mit dem Status `decided` oder `proposed` ist, oder dessen Satz auch ein Eintrag unter `covers` nennt.

Zu W1: Ein Eintrag hat die Form von `covers`, `"kern X Nr. N [[REGEL]] …"`, ein Eintrag je Zeile; anders als dort darf er keine Regel nennen, wenn kein Teil des Satzes etwas über Fuga sagt. Die Entscheidung nennt je Eintrag, welche Teile außerhalb des Modells liegen und warum. Die Eigenschaft liegt außerhalb des Siegels, wie `covers` und `errata`; eine Änderung an ihr gibt `risk` die Klasse C, wie bei `covers` („the properties of a decided decision changed“).

Zu W2: Die Spalte heißt „outside the model“ und steht zwischen „through a decision“ und „without a rule“; die letzte Zeile nennt alle vier Zahlen und den Rest, etwa: „55 of 110 numbered sentences have a rule, 17 more through the sources they name, 28 more through a decision, 3 more outside the model; 7 have none.“ Ein Satz, der schon auf einem anderen Weg zählt, zählt nur dort. Für den „Übergang“ steht ein so gezählter Satz nicht als Regel, aber als erledigt: Ein Abschnitt von `kern.md` gilt als abgelöst, wenn jeder seiner Sätze als Regel oder über `outside` zählt.

Zu W3: Gemeldet werden auch ein Eintrag ohne diese Form und derselbe Satz zweimal. Die Meldungen nach dem Muster von [[ADR-0078]]: `outside "…", which is not "kern <X> Nr. <N> [[<rule>]] …"`, `outside kern X Nr. N, which is no numbered sentence of kern.md`, `outside kern X Nr. N a second time`, `outside kern X Nr. N with …, which is …, not a rule, guarantee or assumption that is decided or proposed` und neu `outside kern X Nr. N, which covers names too`.

Beispiele, von Hand: Mit den drei Einträgen unten zeigt `sources` in Abschnitt 2 Nr. 10, in Abschnitt 3 Nr. 9 und in Abschnitt 10.2 Nr. 8 nicht mehr unter „without a rule“; `gaps` nennt die drei nicht mehr. Ein Eintrag `"kern 2 Nr. 99"` meldet `outside kern 2 Nr. 99, which is no numbered sentence of kern.md`; ein Eintrag `"kern 2 Nr. 8 [[ISLAND-09]]"` neben dem Eintrag zu 2 Nr. 8 unter `covers` meldet `outside kern 2 Nr. 8, which covers names too`; ein Eintrag, der [[NR-13]] nennt, meldet `… with [[NR-13]], which is a question, not a rule, guarantee or assumption that is decided or proposed`.

**Gegenposition 1: nicht zählen.** Die drei Sätze bleiben in `gaps`, und ADR-0106 nennt ihren Grund nur als Text, wie Antwort D von Karte 1 in [[ADR-0078]]. Kein Werkzeug ändert sich. Dagegen: Jedes spätere Paket, das `gaps` liest, prüft sie wieder, wie es dieses Paket tun musste; und Abschnitt 2, 3 und 10.2 gelten nie als abgelöst.

**Gegenposition 2: unter `covers`, mit erweitertem Begriff „getragen“.** Ein Teil, der nur Werkzeuge betrifft, gälte als getragen, wenn die Entscheidung ihn nennt. Dagegen: Dann zählte „through a decision“ Sätze, deren Rest nie eine Regel wird, und die Zahl sagte nicht mehr, was du mit Karte 2 wolltest: „Die Zahl soll sagen, welcher Satz als Regel steht“. Und kern 10.2 Nr. 8 hat kaum einen Teil, den eine Regel trägt; [[ADR-0078]] Satz 3 meldet einen Eintrag ohne Regel.

**Was R1 berührt.** [[ADR-0078]] Karte 2 A bleibt, wie sie ist: `covers` nennt weiter nur ganz getragene Sätze. R1 macht keine Ausnahme davon, sondern eine eigene Spalte für Sätze, deren Rest kein Inhalt des Modells ist; die Zahl „through a decision“ behält ihre Bedeutung. Ob das eine Ausnahme zum Grund deiner Wahl auf Karte 2 ist, ist der Zweifel dieses Punkts; ich meine nein, weil „bis ihr Rest eine Regel hat“ bei diesen Sätzen nie eintritt. Später brauchen R1 voraussichtlich auch kern 2 Nr. 11 (K1 Regel 8), der Satz über den Graphen in 2 Nr. 13 und die Gesten in 7 Nr. 20.

**Ohne R1** zählen die drei Sätze nicht, und alles andere dieses Pakets gilt unverändert.

### K1 kern 4.1 Nr. 4 hat [[ADR-0058]] geändert

kern 4.1 Nr. 4: „Vorwärtsverweise gibt es nur in `prev`, als bloßer Name oder Feldpfad, auf einen Namen im selben oder einem umgebenden `let` (E1, E5, F02).“ [[ADR-0058]] hat diesen Satz mit Karte 8 erweitert: „[[LET-03]] bekommt den Wortlaut N15, „Vorwärtsverweise gibt es nur in `prev` und `readback`, als bloßer Name oder Feldpfad, auf einen Namen im selben oder einem umgebenden `let`.“ […] `kern.md` bleibt, wie es ist; LET-03 nennt statt der Quelle diese Entscheidung, und seine Prosa zitiert den alten Satz.“ Seither zählt der Satz nur noch über den `source` von [[LET-07]], und den hat [[ADR-0098]] entfernt: „Mit dem `source` von [[LET-07]] fällt der Weg, auf dem `python model/spec.py sources` kern 4.1 Nr. 4 zählte: Diesen Satz hat [[ADR-0058]] (N15, Karte 8) in [[LET-03]] geändert, und keine Regel trägt ihn mehr in seinem Wortlaut.“

**Zweifel:** Trägt eine Regel einen Satz, den eine spätere Entscheidung erweitert hat? **Empfehlung: ja.** Jeder Teil des alten Satzes steht in [[LET-03]], nur mit `readback` daneben; das „nur“ des alten Satzes hat eine entschiedene Entscheidung geändert, und bei Abweichung gilt die Entscheidung. Vorbild: [[ADR-0078]] unter „Neue Wortlaute“ ließ Einträge stehen, deren Regeln [[ADR-0080]] neu gefasst hatte: „Jede trägt ihren Teil des Satzes weiter; die Einträge bleiben, wie das Dokument sie nannte.“ Der Fehler des Modells bei `prev` über einem Feldpfad ([Issue #312](https://github.com/fugator/fugator/issues/312)) ist ein Fehler des Modells, nicht der Regeln, und hat einen eigenen Thread.

### Z1 kern 4.6 Nr. 1 und [[NR-13]]

kern 4.6 Nr. 1 sagt „`Id` ist ein CPU-Typ“, [[ID-01]] „`Id` ist ein Typ der CPU“. Was geschieht, wenn ein `Id` doch in einem GPU-Körper steht, fragt [[NR-13]]: „Kein entschiedener Text sagt, ob ein `Id` in einem GPU-Körper stehen darf, als Ergebnis von `new-id` oder `id-of` dort oder eingefangen von außen.“ **Empfehlung:** Der Satz ist getragen; NR-13 fragt nach einer Folge, die der Satz nicht nennt, und wartet auf die Spikes. Fiele die Antwort von NR-13 gegen „CPU-Typ“ aus, änderte eine neue Entscheidung auch diesen Eintrag.

### Z2 Ein Hinweis ist kein Fehler

Unter N2 bekommt `korpus/19-fehler.fuga` in Zeile 40 einen Hinweis, unter Antwort 2 nicht (unten unter kern 7 Nr. 11). [[ADR-0079]] Satz 1 nennt als spürbar, dass ein Programm „einen Fehler bekommt oder nicht“; ein Hinweis ist kein Fehler, und der Wert des Programms bleibt derselbe. **Empfehlung:** keine Karte, nach Satz 4 als Zweifel genannt. Willst du das Kriterium selbst wählen, sag es; dann bekommt es eine Karte (Satz 5).

### Z3 kern 7 Nr. 20 und [[ADR-0080]] T3

[[ADR-0080]] sagt unter T3: „kern 7 Nr. 20 zählte nur, weil der alte Wortlaut von [[EVERY-01]] zufällig darin stand, und kommt auf keine Liste.“ Dieses Paket setzt den Satz auf keine Liste (unten, „Nicht in diesem Paket“): Ihm fehlt Inhalt, die Umschreibung fürs Überbrücken hat weder Form noch Namen. Damit berührt es T3 nicht.

### Z4 [[ADR-0092]] Z10 sagt, 4.6 zähle schon

[[ADR-0092]] Z10: „Von `kern.md` 4.6 und 6.4 zählen danach 4.6 Nr. 1 und Nr. 2 über die Regeln von [[75-identity]] und 6.4 Nr. 1 über [[DRAW-01]], [[DRAW-04]] und [[GPU-39]]; 6.4 Nr. 2 kommt mit dem Paket „Zeichnen in 3D“.“ Gezählt hat `sources` sie nie, denn [[ADR-0092]] hat keine Liste `covers`. Für 6.4 Nr. 1 hat [[ADR-0094]] das schon richtiggestellt: „**`kern.md` 6.4 Nr. 1 zählt nicht.** […] dieser Eintrag trägt ihn nicht ganz (gesetzter Text und das Hochladen nur bei anderem Wert fehlen) und nennt ihn darum nicht.“ Für 4.6 Nr. 1 und 2 erfüllen die Einträge unten, was Z10 sagt; ADR-0106 nennt Z10 unter „schon genannt“ und ändert nichts an ihm.

## Die Sätze, die Regeln schon ganz tragen (je ein Eintrag unter `covers`)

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

Getragen: [[LET-03]]: „Vorwärtsverweise gibt es nur in `prev` und `readback`, als bloßer Name oder Feldpfad, auf einen Namen im selben oder einem umgebenden `let`.“ (in der Fassung von [[ADR-0058]] N15, Zweifel K1); worauf ein Feldpfad verweist, [[LET-07]]: „Außer unter `module` und `use` verweist ein Feldpfad auf den Namen vor seinem ersten Punkt.“

Schon genannt: [[ADR-0058]] (der alte Satz in [[LET-03]]) und [[ADR-0098]] „Folgen“.

Eintrag: `"kern 4.1 Nr. 4 [[LET-03]] [[LET-07]]"`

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

Der Bau baut dazu den Kasten `match-entry`: Jeder Zweig von `match`, also jedes Paar, hat sein Bit wie ein Zweig von `if` ([[ENTER-04]]), und der Kasten fällt weg, auch die Prüfung in [[58-match]], die dort anhält. `sources` zählt den Satz dann mit Regel; einen Eintrag unter `covers` braucht er nicht.

Beispiele, von Hand aus N1, [[ENTER-01]] und [[ENTER-02]] (heute halten alle am Kasten `match-entry` an):

- Derselbe Zweig mit anderem Payload: `(let [n (+ (prev n 0) 1) v (if (< n 3) (Some n) (None))] (match v ((Some x) (entered?)) ((None) false)))` ergibt `true, false, false, false`. Im ersten Tick läuft der Zweig `(Some x)` zum ersten Mal; im zweiten läuft er wieder, mit `2` statt `1`, und das ist kein Eintritt. Ohne N1, wenn ein anderer Payload ein Eintritt wäre, ergäbe es `true, true, false, false`.
- Wieder hinein: `(let [n (+ (prev n 0) 1) v (if (= n 2) (None) (Some n))] (match v ((Some x) (entered?)) ((None) false)))` ergibt `true, false, true, false`, wie `(if (= n 2) false (entered?))` heute `true, false, true, false` ergibt.
- Ein anderer Zweig ist ein Eintritt, auch wenn er einen Fall mit dem ersten teilt (das Paar zählt, [[MATCH-09]]):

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

  ergibt `true, true, false, false`: Tick 1 der erste Zweig, Tick 2 der zweite zum ersten Mal, Tick 3 und 4 derselbe zweite mit `3` und `4`. Mit `10` und `id` statt der beiden `(entered?)` ergibt dasselbe Programm heute `10, 2, 3, 4`.
- Das Beispiel des Kastens: `(defenum Phase (A) (B)) (let [t (+ (prev t 0) 1)] (match (if (< t 2) (A) (B)) ((A) (entered?)) ((B) (entered?))))` ergibt `true, true, false, false`.

Was nicht dazugehört: Über einen Swap hängt die Stelle des Bits eines Zweigs mit geschachteltem Muster an [[NR-40]], das das Paket „Swap und Übergänge“ ([[ADR-0108]], eigener Thread) beantwortet; dort hält das Modell weiter an [[NR-40]] an. Kein Programm des Korpus oder der Szenarien liest `(entered?)` in einem Zweig von `match`; `SZ-01` liest es in einem Zweig von `xfade`, und den schreibt [[FADE-15]] schon auf ein `if` je Zweig um ([[FADE-27]]).

### kern 7 Nr. 11

> Logik mit Zustand über Nachrichten von außen steht auf oberster Ebene einer Island auf dem Raster (W5 Regeln 4 und 5).

W5 Regel 4 und 5 (`korpus/befunde.md`, entschieden): „4. Logik mit Zustand über Nachrichten (Protokolle, Geräte-Dialoge, Sitzungen) steht in einer Island nach dem Muster S1: Enum, reine Schrittfunktion, `fold` über die Events des Ports, `send` an die Deklaration. Viele gleiche laufen über `for-each … :key` (E3). Die Deklaration `Actor` mit `:handle` entfällt; `13` wird umgeschrieben.“ und „5. Solche Logik steht auf oberster Ebene einer Island auf dem Raster. In einem Zweig friert sie ein, in einer Island im Bildtakt wird sie unter Last langsamer. `check` gibt dafür einen Hinweis (Lint).“ Unter „Vorgaben“: „Für den Korpus (Schritt 5): `13` als Island; ein Fall für den Lint aus Regel 5.“

Getragen: dass Zustand in einer Island liegt, [[ISLAND-18]]: „Zustand, den ein Programm führt, liegt immer in einer Island (die eingebaute Island `show` eingeschlossen).“

Nicht getragen: der Hinweis. Entschiedener Text sagt, dass `check` einen gibt, aber nicht, woran es „Logik mit Zustand über Nachrichten“ erkennt. Das ist eine Frage ohne entschiedene Antwort; im Paket beantwortet sie dein Merge.

**Vorschlag N2 und N3.** Zwei neue Regeln in [[60-islands]], mit einem neuen Code `W-HINWEIS-20`:

> N2. Steht eine Zelle, deren Wert aus Events gerechnet wird, in einem Zweig von `if` oder `match` oder in einer Island im Bildtakt, gibt `check` den Hinweis `W-HINWEIS-20`.
>
> N3. Aus Events gerechnet wird der Wert einer Zelle, wenn der Ausdruck ihrer Bindung einen Wert vom Typ `Events` liest, auch über einen Aufruf.

Zu N2: „Zelle“ ist ein `prev` ([[PURE-01]]); der Hinweis steht in der Zeile dieses `prev`. „Zweig“ ist auch ein Zweig von `when` und von `xfade`, weil beide auf `if` umschreiben. Kein Zweig ist der Körper eines `for-each` („Viele gleiche laufen über `for-each … :key`“) und der eines `reset-when`, der in jedem Tick läuft; im Körper eines `every-when` ist ein Wert vom Typ `Events` schon `E-TAKT-01` ([[EVERY-11]]). Eine Island im Bildtakt ist eine mit `:tick :display` und `main` ([[ISLAND-20]]). Der Hinweis ändert keinen Wert.

Zu N3: Events liest ein Ausdruck über einen Event-Port, einen Port mit `:read :all` ([[PORT-04]]) oder einen anderen Wert vom Typ `Events`; „über einen Aufruf“ heißt auch durch einen Operator hindurch, wie [[EVERY-11]] es für `E-TAKT-01` sagt: „über einen aufgerufenen Operator (F30), über eine Funktion, die Events liest oder einfängt (F31)“.

Beispiele, von Hand aus N2 und N3; die Werte rechnet das Modell schon heute so:

- In `main`, im Bildtakt: Hinweis.

  ```
  (defisland licht :tick 120 :out [(e (Events Int))] (send 1 -> e))
  (let [s (fold (prev s 0) (port licht e) (fn [a k] (+ a k)))] s)
  ```

  ergibt `0, 2, 4` (heute ebenso) und den Hinweis `W-HINWEIS-20` in Zeile 2.
- Auf oberster Ebene einer Island auf dem Raster: kein Hinweis.

  ```
  (defisland licht :tick 120 :out [(e (Events Int))] (send 1 -> e))
  (defisland zaehler :tick 120 :in [(e (Events Int) :from licht)] :out [(summe Int :init 0)]
    (let [s (fold (prev s 0) e (fn [a x] (+ a x)))] (send s -> summe)))
  (port zaehler summe)
  ```

  ergibt `0, 1, 3, 5`, ohne Befund (heute ebenso).
- In einem Zweig derselben Island: Hinweis; in den Ticks, in denen der Zweig nicht läuft, gehen die Events verloren, „In einem Zweig friert sie ein“.

  ```
  (defisland licht :tick 120 :out [(e (Events Int))] (send 1 -> e))
  (defisland zaehler :tick 120 :in [(e (Events Int) :from licht)] :out [(summe Int :init 0)]
    (let [t (+ (prev t 0) 1)
          s (if (> t 2) (fold (prev s 0) e (fn [a x] (+ a x))) 0)]
      (send s -> summe)))
  (port zaehler summe)
  ```

  ergibt `0, 0, 2, 4` (heute ebenso) und den Hinweis `W-HINWEIS-20` in Zeile 4.
- Events ohne Zelle: kein Hinweis. Das entschiedene Beispiel von [[PORT-05]], `(defisland licht :tick 120 :out [(e (Events Int))] (let [k (+ (prev k -1) 1)] (send k -> e))) (count (port licht e))`, ergibt weiter `0, 2, 2` ohne Befund: `main` liest Events, aber keine Zelle rechnet aus ihnen, und die Zelle `k` liest keine.
- Eine Zelle ohne Events: kein Hinweis. `(let [n (+ (prev n 0) 1)] n)` bleibt `1, 2, 3, 4`.

Im Korpus: `korpus/19-fehler.fuga` rechnet in `main` `w (fold (prev w (Wetter :temp 15.0 :wind 0.0)) (port wetter text) …)` (Zeile 40). Unter N2 stünde dort der Hinweis; heute hält das Modell in dieser Zeile am Kasten `sources` an („not determined  sources: (port wetter text) in Zeile 40“), weil es die Deklaration `wetter` nicht kennt, und dort stünde der Hinweis daneben, sobald `check` die Zeile prüft. Jedes andere `(fold (prev …) …)` des Korpus und der Szenarien steht auf oberster Ebene einer Island auf dem Raster: `01-julia`, `15-strich-leben`, `16-abend`, `18-klang`, `34-protokolle`, `36-bedienung`, `38-ausfall` und in `korpus/neu/` dazu `SZ-02`, `SZ-07`, `SZ-11`, `SZ-16`, `abend-welt` und `projekt/welt`; dort ändert sich nichts.

Andere Antworten, die ich verworfen habe:

| Antwort | was sie zählt | `19-fehler` Zeile 40 | Beispiel 1 und 3 oben |
| --- | --- | --- | --- |
| 1 (N2, N3, empfohlen) | eine Zelle, die aus Events rechnet | Hinweis | Hinweis |
| 2 | nur das ganze Muster S1: Enum als Zustand, reine Schrittfunktion, `fold` über Events, `send` an eine Deklaration | kein Hinweis (kein Enum, kein `send`) | kein Hinweis |
| 3 | jede Zelle, die einen Port liest, auch einen Wert-Port mit `:latest` | Hinweis | Hinweis, dazu jede Zelle in `main`, die einen Wert von einer Island liest |

Grund für 1: W5 Regel 5 nennt als Folgen, was jede Zelle über Events trifft (im Zweig gehen Events verloren, im Bildtakt kommen sie unter Last später); das ganze Muster S1 ist eine Schreibweise, kein Kriterium, und unter 2 schwiege der Hinweis gerade in `19-fehler`. Unter 3 hätte ein Wert-Port mit `:latest` den Hinweis, obwohl ihm im Zweig nichts verloren geht: Er liest, „was es zuletzt gelesen hat“ ([[PORT-04]]).

Eintrag unter `covers`: `"kern 7 Nr. 11 [[ISLAND-18]] [[N2]] [[N3]]"`, mit den Kennungen, die N2 und N3 beim Bau bekommen.

## Die Sätze, deren Rest außerhalb des Modells liegt (unter R1, je ein Eintrag unter `outside`)

### kern 2 Nr. 10

> Die Datei ist die Wahrheit. Ob `let`, verschachtelt oder `|>`, entscheidet, wer schreibt; Werkzeuge ändern gezielt; die kanonische Form gilt für neu Geschriebenes und als Formatierer (W2).

Getragen: Dass es die drei Schreibweisen gibt und `|>` dasselbe bedeutet wie die Verschachtelung: [[LET-01]] („Ein `let` hat die Gestalt `(let [name ausdruck …] körper)`: […]“) und [[DEFOP-31]] („`(|> a (f b))` ist `(f a b)`; […]“). Heute ergeben `(let [a (+ 1 2)] (* a 2))`, `(* (+ 1 2) 2)` und `(|> (+ 1 2) (* 2))` je `6`; kein Befund bevorzugt eine Schreibweise.

Außerhalb des Modells: „Die Datei ist die Wahrheit“ (W2 Regel 1: „Das Modell ist ihr geparster Stand; der Syntaxbaum bleibt verlustfrei erhalten, mit Kommentaren und Layout.“ Gemeint ist das Modell im Editor, nicht dieses), „entscheidet, wer schreibt“ (W2 Regel 2: „Kein Werkzeug baut um, was es nicht anfassen muss.“), „Werkzeuge ändern gezielt“ (W2 Regel 3) und „die kanonische Form gilt für neu Geschriebenes und als Formatierer“ (W2 Regel 4). Das sind Pflichten von Werkzeugen; das Modell liest nur Text und schreibt keinen.

Eintrag: `"kern 2 Nr. 10 [[LET-01]] [[DEFOP-31]]"`

### kern 3 Nr. 9

> Ein Parameter ist strukturell, wenn ein Literal an ihm eine Strukturstelle ist (W8 Regel 4): wenn sein Wert im Körper oder in einem aufgerufenen Operator Menge, Zuordnung oder Gestalt von Zellen und Ressourcen bestimmt oder neuen Code verlangt. Funktionsparameter sind es immer. Der Compiler leitet es durch Aufrufe hindurch ab; die Werkzeuge zeigen es, bevor jemand den Wert ändert. Ob dort ein laufender Wert stehen darf, sagt der Ort, an den er fließt (eine Rastergröße ja, ein Typ oder ein Takt nein). Live faltet der Compiler nur über Strukturstellen (NF Schritt 2, 03.12.2026; `:const`: NF Schritt 3).

Getragen: der vierte Satz, Ort für Ort. „ein Takt nein“: [[ISLAND-10]] (hinter `:tick` steht ein Literal), dessen Notiz den Satz nennt: „Hinter `:tick` steht kein Ausdruck, denn kern 3 Nr. 9 sagt von dem, was beim Übersetzen feststeht: "eine Rastergröße ja, ein Typ oder ein Takt nein".“ „eine Rastergröße ja“: [[RASTER-24]] („Sind zwei Größen erst zur Laufzeit verschieden, scheitert der Ausdruck in diesem Tick.“), mit der Grenze aus [[RASTER-28]] („Ein Wert auf der GPU als Größe ist `E-GPU-02`.“). „ein Typ nein“: [[TYPE-14]] („Eine Größe steht nur im Typ der Bibliothek, der eine braucht, als ganze Zahl im Text, und zwei Größen sind zwei Typen.“). Der fünfte Satz, soweit er Fuga betrifft: [[SWAP-17]] („`:const` gibt es nicht; gebacken wird beim Export.“).

Außerhalb des Modells: der Begriff „strukturell“ selbst, „Funktionsparameter sind es immer“, das Ableiten durch Aufrufe, das Zeigen in den Werkzeugen und das Falten. Sie sagen, was der Compiler übersetzt und was ein Swap neu übersetzt (W8 Regel 5: „der Planer ordnet sie ein“). Das Modell ordnet einen Swap nicht ein: Es findet jede Zelle an ihrer Stelle wieder ([[SWAP-08]]), ob sich ein Wert oder die Struktur geändert hat, und gibt in beiden Fällen dieselben Werte, wie [[SWAP-02]] es für die reine Wertänderung zeigt („kein eigener Code: `moved` ([[69-swap]]) findet jede Zelle an ihrer Stelle wieder ([[SWAP-08]]), und `swap` gibt ihr den Wert, den sie hielt“). Ein Programm, das unter „strukturell“ und „nicht strukturell“ verschieden liefe, gibt es im Modell nicht.

Nebenbefund: [[SWAP-02]] sagt „Eine reine Wertänderung ändert keine Zelle.“, und keine Regel sagt, was eine Wertänderung ist; das steht nur in W8 Regel 2: „Eine Wertänderung liegt vor, wenn der Baum derselbe bleibt und nur Literale gleichen Typs andere Werte haben, von denen keines an einer Strukturstelle steht.“ Ich schlage dafür zwei Begriffe unter `docs/glossary/` vor, „Wertänderung“ und „Strukturstelle“, je mit dem Wortlaut von W8 Regel 2 und 4, ohne Regel und ohne Code. Ein Begriff zählt in `sources` nichts.

Eintrag: `"kern 3 Nr. 9 [[ISLAND-10]] [[RASTER-24]] [[RASTER-28]] [[TYPE-14]] [[SWAP-17]]"`

### kern 10.2 Nr. 8

> Stilregel für Bibliothek, Formatierer und LLM, kein Fehler: positionell ist, was durchfließt und was den Operator ausmacht, höchstens drei; was einstellt, ist benannt.

Getragen: dass es positionelle und benannte Parameter gibt und dass ihre Zahl kein Fehler ist: [[DEFOP-22]] („Im Parametervektor sind Einträge ohne Keyword positionell und Pflicht, in dieser Reihenfolge.“) und [[DEFOP-23]] („Ein Eintrag mit vorangestelltem Keyword ist benannt: `:wobble (wobble Float)`.“). Keine Regel begrenzt die Zahl. Heute ergibt `(defop summe4 [(a Int) (b Int) (c Int) (d Int)] -> Int (+ a b c d)) (summe4 1 2 3 4)` ohne Befund `10`, und `(defop hell [(x Float) :faktor (faktor Float :default 2.0)] -> Float (* x faktor)) (hell 0.25)` ohne Befund `0.5`.

Vorschlag: [[DEFOP-22]] bekommt das erste dieser Programme als Beispiel, `clean value=10`, mit dem Satz „Vier positionelle Parameter sind kein Fehler; die Stilregel aus K1 Regel 8 prüft `check` nicht.“ Das ändert die Notiz einer entschiedenen Regel um ein Beispiel; ADR-0106 nennt es.

Außerhalb des Modells: die Stilregel selbst, für die Bibliothek, den Formatierer und das LLM. Sie ist ausdrücklich „kein Fehler“ und richtet sich an „Bibliothek, Formatierer und LLM“, nicht an `check`.

Eintrag: `"kern 10.2 Nr. 8 [[DEFOP-22]] [[DEFOP-23]]"`

## Nicht in diesem Paket

| kern | was Regeln schon tragen | was fehlt | wohin |
| --- | --- | --- | --- |
| 2 Nr. 11 | K1 Regeln 1 bis 7: [[DEFOP-22]] bis [[DEFOP-30]], [[FN-01]], [[ENUM-05]], [[REC-07]] | K1 Regel 7, Ergänzung: „Ob ein Record führende positionelle Felder erklären darf, wie es die Deklarationen der Bibliothek tun (`(Cue 1 "Titel" …)`), entscheidet NK (X5).“; K1 Regel 8 (Stil, unter R1 außerhalb) | NK, die Deklarationen der Show; dann unter `outside` |
| 2 Nr. 13 | `_` als Ausdruck und im Muster: [[TYPE-06]], [[TYPE-07]], [[TYPE-13]], [[MATCH-01]], [[READ-08]] | „folgt damit den Regeln für fehlende Werte (1.1, Nachtrag)“: Das Modell kennt Scheitern, `catch` und `try` nicht (Kästen `holes` in [[20-expressions]], `failure` in [[50-fn]], `missing-value-entry` in [[46-entered]]); das Loch im Feld einer Deklaration; der Satz über den Graphen (Editor) | ein Paket „Scheitern“ (kern 1.1, Nachtrag vom 02.12.2026: `catch`, `try`, `!`, `raise`); den Graphen später unter `outside` |
| 4.1 Nr. 9 | dass nativer Zustand Zustand ist: [[PURE-01]], [[EACH-32]] | `delay`, die Schnittstelle des undurchsichtigen Zustands (anlegen, zurücksetzen, freigeben, Snapshot, wiederherstellen, übernehmen), die zwei Nachträge aus NE (Kasten `native-state` in [[42-reset-when]]) | NJ, mit der Engine; nach den Spikes |
| 4.4 Nr. 6 | nichts | `first?`, `age`, `rising`, `falling`, `changed?`, `became?`, `time-true`, `added`, `removed`; B1 Regel 4 | Paket „Bibliothek Teil 2“ ([[ADR-0107]]), abgesprochen mit seinem Thread am 22.12.2026 |
| 6.4 Nr. 1 | Kurve und Mesh als Werte ([[DRAW-01]], [[DRAW-16]]), nie lesbar in Delegates ([[GPU-39]], [[GPU-24]], [[DRAW-04]]); Hochladen für Sammlung und Bild ([[INCR-07]]) | „gesetzter Text“; das Hochladen von Geometrie nur bei anderem Wert (Kasten `uploads` in [[71-incremental]]) | Zeichnen Teil 2, das nach [[ADR-0094]] den gesetzten Text bringt; dann ein Eintrag unter `covers` |
| 7 Nr. 5 | die Wörter ([[ISLAND-12]]), `:replicate :exact` ([[ISLAND-13]]), `:max-dt` außerhalb von `:exact` ([[ISLAND-28]]) | „Eine Island im Bildtakt ist nie `:exact`“ mit der Ausnahme aus E13 („außer beim Rechnen ohne Echtzeit“, NI, Kasten `offline`); Rückstand, Aufholen, `:max-catchup`, Hänger, Größengrenze, „Wörter offen“ (Kasten `overrun`) | NI und ein Paket „Last“, nach den Spikes (S3) |
| 7 Nr. 20 | `every-when` hält genau ([[EVERY-01]], [[EVERY-02]]); die Texte der Gesten: [[EFFECT-06]] und `when` | die Umschreibung fürs Überbrücken: „Der Name der Umschreibung gehört NM.“ (nf-abschluss.md 5 Punkt 13: „Der Name der Umschreibung (`bypass`) gehört NM.“); die Gesten selbst | NM; die Gesten später unter `outside`; [[ADR-0080]] T3 (Z3) |

Zu 7 Nr. 5: Das Paket Islands hat den ersten Satz ausdrücklich an NI gegeben: „Der erste Satz von kern 7 Nr. 5 mit der Ausnahme aus E13 geht nach NI (Kasten `offline`)“ (`islands.md`, Belege). Rückstand und Hänger sind Zeit auf echter Hardware: Was ein Tick braucht, rechnet das Modell nicht („Im Lauf eines Programms rechnet jeder Tick ohne Dauer“, Kasten `overrun`).

## Kennungen

- ADR-0106 (die Entscheidung des Pakets; in `planning.md` vergeben, ADR-0105 hat der Thread „Gemälde und Animation“, ADR-0107 „Bibliothek Teil 2“, ADR-0108 „Swap und Übergänge“).
- Regeln mit der nächsten freien Nummer ihres Präfixes beim Bau: N1 in [[46-entered]] (heute wäre es ENTER-16), N2 und N3 in [[60-islands]] (heute wären es ISLAND-37 und ISLAND-38, nach ISLAND-36 aus Pull Request 319).
- Code `W-HINWEIS-20` für N2 (`W-HINWEIS-17` nimmt das Paket „Zeichnen und Raster“, 18 und 19 bleiben den Paketen frei, die gleichzeitig vorbereitet werden).
- Fragen: keine geplant; NR-130 bis NR-134 sind für dieses Paket vergeben und gehen zurück, wenn der Bau keine braucht.
- Eigenschaft `outside` und die Spalte „outside the model“ (R1).
- Begriffe „Wertänderung“ und „Strukturstelle“ unter `docs/glossary/` (Nebenbefund zu 3 Nr. 9).

## Der Bau

Erst auf dein Wort. Der eine Pull Request bringt:

- ADR-0106 mit `status: decided`, Bereich `language`, mit `covers` (2 Nr. 8, 4.1 Nr. 4, 4.6 Nr. 1, 4.6 Nr. 2, 7 Nr. 11) und, unter R1, `outside` (2 Nr. 10, 3 Nr. 9, 10.2 Nr. 8); die Sätze N1 bis N3 und W1 bis W3 als Zitat; jeden Punkt ohne Karte einzeln; was an entschiedenem Text nicht mehr gilt (unter R1: [[ADR-0078]] „Zu Satz 2“: „die letzte Zeile nennt alle drei Zahlen und den Rest“; sie nennt dann vier); das Siegel.
- N1 mit Code: den Kasten `match-entry` gebaut, sein Beispiel und die Prüfung in [[58-match]] weg; N2 und N3 mit Code in [[60-islands]], der Hinweis `W-HINWEIS-20`; das Beispiel in [[DEFOP-22]].
- Unter R1: `model/spec.py` (`sources`, `gaps`, `check` lesen `outside`), `model/selftest.py` (Mängel, die `check` melden muss, und Aufrufe von `sources` und `gaps` in einer Kopie, wie bei [[ADR-0078]]; `AGENTS.md` Regel 18), [[conventions]] (die Eigenschaft und die Zeile zu `sources`).
- die zwei Begriffe unter `docs/glossary/`.

Die Klasse ist C (neue Entscheidung, Beispiel an einer entschiedenen Regel, Werte für Programme, die heute an `match-entry` anhalten), mit Teilen der Klasse B (das Werkzeug). Weil sich Code des Modells ändert, laufen `check`, `mutation.py` und `selftest.py`. Vor dem Bau: die Fehlerbehebung zu Issue #312 und Pull Request 319 auf `main`, damit die Kennungen stehen; N1 überschneidet sich mit dem Paket „Swap und Übergänge“ nur über [[NR-40]], das dort bleibt.

## Belege

- `python model/spec.py check --no-drivers` auf `main` bei c2fef68: „Result: ok“ (4595 Beispiele, „wording 1028/1028“, „seals 94/94“).
- `python model/spec.py sources` auf `main` bei c2fef68: „54 of 110 numbered sentences have a rule, 17 more through the sources they name, 23 more through a decision; 16 have none.“
- `python model/spec.py run` auf `main` bei c2fef68, für die Werte, die oben „heute“ heißen: die Programme unter kern 4.4 Nr. 2 mit `(entered?)` „not determined  match-entry: (entered?) in einem Zweig von match, Zeile 1“, mit `x` statt `(entered?)` „values   1, 2, 0, 0“, das Programm mit `Befehl` „values   10, 2, 3, 4“, die beiden `if` „values   true, false, false, false“ und „values   true, false, true, false“; unter kern 7 Nr. 11 „values   0, 2, 4“, „values   0, 1, 3, 5“ und „values   0, 0, 2, 4“; `korpus/19-fehler.fuga` „not determined  sources: (port wetter text) in Zeile 40“; unter kern 2 Nr. 10 dreimal „values   6, 6, 6, 6“; unter kern 10.2 Nr. 8 „values   10, 10, 10, 10“ und „values   0.5, 0.5, 0.5, 0.5“.
- Die Zahlen unter „Ergebnis“ sind von Hand gezählt: unter Empfehlung N1 einer mehr mit Regel (4.4 Nr. 2), fünf mehr über eine Entscheidung, drei außerhalb des Modells.
- Gesucht nach `(fold (prev` in `korpus/`, `korpus/neu/` und `korpus/projekt/`, und nach `(entered?)` in allen `.fuga` dort.

## Nachträge
