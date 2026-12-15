# Kern-Verweise: Sätze, die entschiedene Regeln mit anderen Worten tragen

Paket Kern-Verweise, [Issue #217](https://github.com/fugator/fugator/issues/217). Stand vor der ersten Karte: 15.12.2026, geprüft an `main` bei 208e4a1 und am Zweig von Pull Request 191 (Typen, Records und `match`) bei 7ed9da4. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Worum es geht

**Umfang.** Der Koordinator schlug Johannes am 15.12.2026 um 11:24:59 UTC im Projekt-Chat vor, als ersten Schritt die Sätze von `kern.md` nachzutragen, deren Inhalt schon entschieden ist: „Nachträge zu Islands und Schreibweise (etwa 10): `defisland`, `send`, `_` als Loch, zwei Arten von Uhren, Controls als Ports von `show`. Das ist meist schon entschieden, es fehlt nur der Verweis auf den Kern-Satz. Der billigste Gewinn.“ und „Sammlungen-Nachtrag (5)“. Um 11:27:07 UTC fragte er: „Soll ich die Verweise jetzt schon vorbereiten lassen, also nur das Doc ohne Modell?“ Johannes antwortete um 11:27:45 UTC: „ja“. Dieses Dokument ist das Doc; es enthält keinen Code, und kein Modell-Code ist geplant.

**Ergebnis.** Ich habe jeden nummerierten Satz von `kern.md`, der nach Pull Request 191 noch ohne Regel ist, Teil für Teil gegen die Regeln gehalten. Bei 18 Sätzen tragen Regeln mit dem Status `decided` oder `proposed` den Inhalt, nur mit anderen Worten. Zwölf davon standen auf der Liste des Koordinators; sechs habe ich dazu gefunden: kern 6.1 Nr. 2 bis 4 und 6.3 Nr. 2 (was er als Paket „GPU-Platzierung“ führte) und kern 6.4 Nr. 3 und 4 (aus „Zeichnen“). Zwei Sätze seiner Liste sind keine Verweise, denn dort fehlt Inhalt: kern 7 Nr. 5 und 7 Nr. 11 (Abschnitt „Nicht in diesem Paket“).

| Stand | Sätze mit Regel | ohne |
| --- | --- | --- |
| `main` bei 208e4a1 | 54 von 110 (42 mit „kern X Nr. N“, 12 über ihre Quellen) | 56 |
| mit Pull Request 191 | 66 (48 und 18) | 44 |
| dazu die Liste dieses Pakets (Antwort A der Karte) | 84 | 26 |
| dazu Übergänge, Speichern und Laden, Module (nach ihren Dokumenten) | etwa 94 | etwa 16 |

**Was „nur der Verweis fehlt“ heißt.** `python model/spec.py sources` kennt drei Wege, auf denen ein Satz eine Regel hat. Keiner trifft diese 18 Sätze, und keiner lässt sich ohne Entscheidung öffnen:

1. Der `source` einer Regel lautet „kern X Nr. N“. Dann verlangt `check`, dass der Wortlaut der Regel Wort für Wort in diesem Satz steht ([[conventions]], „Was geprüft wird“, Punkt 5). Bei diesen Regeln steht er dort nicht; stünde er, zählte der Satz schon über den dritten Weg. Den `source` einer entschiedenen Regel zu ändern, gibt `risk` außerdem die Klasse C („source of a decided note changed“).
2. Der Satz nennt in seinen Klammern eine Quelle mit Nummer, etwa „E9 Regel 11“, und eine Regel nennt dieselbe ([[ADR-0072]] Satz 1). Diese Sätze nennen nur „(E3)“, „(E13)“, „(W7)“ oder „(E10)“ ohne Nummer, und ADR-0072 hat bewusst entschieden, dass so ein Verweis nichts zählt: „Die Zahl stiege, ohne zu sagen, welcher Satz eine Regel hat.“ (Gegenposition 2).
3. Der Wortlaut einer Regel steht wörtlich im Satz (ADR-0072 Satz 1). Mehrere Pakete haben aber gerade den Wortlaut der Befunde gewählt, wo kern anders lautet: [[ADR-0056]] unter Z1: „Wo kern anders lautet als E13, E14 oder E15, wird deren Wortlaut die Regel.“; [[ADR-0052]] unter Z15: „kern 4.5 Nr. 1 bis 5, wo kern anders lautet mit dem Wortlaut von E3.“ So will es auch die Vorrede von `kern.md`: „Der Wortlaut der Entscheidungen bleibt in `korpus/befunde.md`; bei Abweichung gilt er.“

Ein Eintrag unter `errata` ([[ADR-0044]]) hilft nicht: Er berichtigt einen Tippfehler oder einen falschen Verweis im Text einer versiegelten Entscheidung, und in [[ADR-0052]], [[ADR-0056]] und [[ADR-0058]] ist nichts falsch; Regeln haben kein Siegel. `kern.md` selbst steht unter `brainstorming/` und wird nicht geändert (`AGENTS.md` Regel 7). Wie solche Sätze zählen, ist darum eine Wahl, und sie trägt alle 18 Einträge: eine Wurzel, die Karte unten.

**Zusagen.** Keine Antwort ändert eine Regel, ein Beispiel, eine Zusage oder ein Urteil des Modells. Anders werden nur die Zahlen von `sources` und `gaps`, unter Antwort B dazu neue Notizen. Antwort A ändert keine Notiz unter `docs/spec/`.

**So liest du es.** Eine Karte: wie ein solcher Satz zählt. Die Liste der 18 Sätze bekommt keine Karte; jeder Eintrag steht unten mit dem Satz, den Regeln, die ihn tragen, dem, was sie nicht tragen, und wo entschiedener Text die Zuordnung schon nennt. Dein Merge des Pull Requests entscheidet die Liste, Eintrag für Eintrag (ADR-0047 Satz 4).

## Einteilung: welche Punkte eine Karte bekommen

| Karte | Punkt | Art | entschiedener Text, den er berührt |
| --- | --- | --- | --- |
| 1 | Wie zählt ein kern-Satz, dessen Inhalt entschiedene Regeln mit anderen Worten tragen? | Wurzel: Die Antwort trägt alle 18 Einträge und sagt, ob es Notizen, eine Änderung am Werkzeug oder nichts gibt | [[ADR-0072]] Satz 1 und 2 (wird um einen Weg erweitert, nicht geändert); [[ADR-0056]] Z1 und [[ADR-0052]] Z15 (Antwort B stellte neben ihre Regeln Regeln im Wortlaut von kern) |

Ohne Karte bleiben:

| Punkt | Vorschlag | warum ohne Karte |
| --- | --- | --- |
| die 18 Einträge der Liste | wie unten, je Satz | Bei acht nennt entschiedener Text die Zuordnung schon (Gruppe a); bei zehn tragen entschiedene Regeln den Inhalt, und die Notizen oder Entscheidungen dieser Regeln zitieren den Satz meist als ihren Anlass (Gruppe b). Keine Zuordnung ändert, was eine Regel sagt |
| zwei Sätze, die nur zum Teil getragen sind (kern 2 Nr. 13, 4.4 Nr. 2) | auf die Liste, mit dem fehlenden Teil und dem Ort, an dem er Regel wird | So zählt `sources` heute schon: [[ISLAND-34]] hat den `source` „kern 7 Nr. 12, erster Satz“, und kern 7 Nr. 12 zählt als Satz mit Regel. Willst du nur ganz getragene Sätze, fallen die zwei weg (82 statt 84) |
| kern 2 Nr. 11 | auf die Liste, erst wenn Pull Request 191 auf `main` ist | Die Regeln von K1 bringt Pull Request 191 |

Vor der ersten Karte hält ein Review mit frischem Kontext jeden Punkt gegen den entschiedenen Text (ADR-0047 Satz 3); was es findet und wie es eingearbeitet ist, steht im Pull Request.

## Karte 1: Wie zählt ein kern-Satz, den entschiedene Regeln mit anderen Worten tragen?

**Warum es offen ist.** [[conventions]] sagt über `sources`: „welche nummerierten Sätze von `brainstorming/kern.md` schon eine Regel haben, mit „kern X Nr. N“ als Quelle; in einer eigenen Spalte auch, welche weiteren eine über ihre Quellen haben“, und unter „Übergang“: „`kern.md` wird abschnittsweise abgelöst, wenn alle Sätze eines Abschnitts als Regel stehen.“ [[ADR-0072]] hat die zwei Wege über die Quellen entschieden und dabei eine dritte Möglichkeit verworfen, „Die Regeln nennen kern statt der Texte, aus denen sie kommen“: „für die Sätze, deren Wortlaut nicht in kern steht, hülfe es nicht“ (Gegenposition 3). [[ADR-0052]] nennt die Lücke unter „Folgen“ selbst: „`python model/spec.py sources` zählt kern 4.5 Nr. 1 und Nr. 4 und 5.3 Nr. 2 weiter als Sätze ohne Regel: Ihre Regeln [[EACH-12]], [[EACH-30]] und [[COLL-31]] tragen den Wortlaut der Befunde E3 und E2, wo kern anders lautet, und `sources` zählt nur Quellen der Form „kern X Nr. Y“.“ Kein Text sagt, wie ein solcher Satz zählt.

### A: Die Entscheidung nennt die Sätze und ihre Regeln (empfohlen)

Eine Entscheidung trägt eine Liste: je Eintrag ein kern-Satz und die Regeln, die ihn tragen. `sources` liest die Listen entschiedener Entscheidungen und zählt diese Sätze in einer eigenen Spalte. Die erste Liste ist die dieses Pakets, in ADR-0078. Vorgeschlagene Sätze (Bereich `tooling`, wie [[ADR-0072]]):

> 1. Eine entschiedene Entscheidung kann unter der Eigenschaft `covers` nummerierte Sätze von `kern.md` nennen, jeden mit den Regeln, die ihn tragen.
> 2. `python model/spec.py sources` zählt einen Satz auch, den ein solcher Eintrag nennt, in einer eigenen Spalte, und `gaps` zählt ihn dann nicht als Satz ohne Regel.
> 3. `check` meldet einen Eintrag, dessen Satz es in `kern.md` nicht gibt oder der eine Notiz nennt, die keine Regel, Zusage oder Annahme mit dem Status `decided` oder `proposed` ist.

Zu Satz 1: Ein Eintrag hat die Form `"kern X Nr. N [[REGEL]] [[REGEL]] …"`, ein Eintrag je Zeile, wie unter `expects` ([[ADR-0037]]). Er zählt nur an einer Entscheidung mit dem Status `decided`; an einer anderen zählt er nicht, wie bei `expects`. Die Eigenschaft liegt außerhalb des Siegels, wie `errata`; eine Änderung an ihr gibt `risk` die Klasse C („the properties of a decided decision changed“), so dass nur Johannes' Merge eine Liste ändert. Zu Satz 2: Ein Satz, der schon über „kern X Nr. N“ oder über seine Quellen zählt, zählt nur dort, nicht ein zweites Mal (wie bei ADR-0072). Die Spalte heißt „through a decision“, die letzte Zeile nennt alle drei Zahlen. Zu Satz 3: Gemeldet wird auch ein Eintrag ohne die Form oder ohne Regel; eine Lesart (`interpretation`), eine Frage und ein Kasten tragen keinen Satz, wie bei ADR-0072. Was `check` nicht prüfen kann: ob die Regeln den Satz wirklich tragen. Das steht in der Entscheidung, Eintrag für Eintrag, und entscheidet dein Merge.

Beispiele, von Hand aus den Sätzen und den Zahlen des Zweigs von Pull Request 191 ausgerechnet:

```yaml
covers:
  - "kern 4.5 Nr. 1 [[EACH-12]]"
  - "kern 6.1 Nr. 3 [[GPU-11]]"
  - "kern 7 Nr. 1 [[ISLAND-18]] [[PORT-24]]"
```

| Fall | Ergebnis |
| --- | --- |
| ADR-0078 mit seinen 18 Einträgen, entschieden | `sources`: Zeile `\| 6.1 \| 4 \| 0 \| 1 \| 3 \|  \|`, letzte Zeile „48 of 110 numbered sentences have a rule, 18 more through the sources they name, 18 more through a decision; 26 have none.“; `gaps`: „26 of 110 numbered sentences of kern.md have no rule yet“ |
| dieselbe Liste an einer Entscheidung mit `status: proposed` | zählt nichts; die Spalte bleibt 0 |
| Eintrag `"kern 7 Nr. 21 [[ISLAND-18]]"` (kern 7 hat 20 Sätze) | `check` meldet den Eintrag |
| Eintrag `"kern 7 Nr. 11 [[NR-75]]"` | `check` meldet ihn: [[NR-75]] ist eine Frage |
| Eintrag `"kern 2 Nr. 9 [[EFFECT-19]]"` | `check` meldet ihn: [[EFFECT-19]] ist eine Lesart |
| Eintrag `"kern 6.2 Nr. 6 [[RASTER-57]]"` (zählt schon über „E9 Regel 11“) | zählt nur in der Spalte „through its sources“ |

Was der Bau dann bringt, steht im Abschnitt „Der Bau“.

### B: Je Satz eine Regel im Wortlaut von kern

Wie die Schreibweisen in kern 2 Nr. 2 bis 6 ([[DEFOP-01]], [[REC-05]], [[REC-06]], [[ENUM-03]], [[MATCH-09]], [[IFACE-06]]): Zu jedem Satz kommt eine Regel, deren Wortlaut ein Satz aus ihm ist, Wort für Wort, mit `source: "kern X Nr. N"`, unter `implementation` die Regeln, die ihn tragen, und mit eigenen Beispielen. Am Werkzeug ändert sich nichts.

Beispiel, kern 6.3 Nr. 2: Neben [[GPU-45]] „Schleifen nach Ebene: `iterate`, `iterate-until`, `fold` werden im Delegate zur Schleife im Shader, auf oberster Ebene über Raster zu einer Folge von Passes.“ stünde eine neue Regel „`iterate`, `iterate-until` und `fold` werden im Delegate zur Schleife im Shader, auf oberster Ebene über Raster zu einer Folge von Passes.“ mit denselben Beispielen. Zwei Notizen für eine Sache (`AGENTS.md` Regel 8). Bei kern 4.5 Nr. 1 und 4, 5.3 Nr. 2 und 7 Nr. 1, 2 und 8 stellte B neben die Regeln im Wortlaut der Befunde wieder Regeln im Wortlaut von kern, den [[ADR-0052]] Z15 und [[ADR-0056]] Z1 gerade beiseitegelegt haben; das verengt keine Entscheidung, läuft ihr aber zuwider. Bei kern 2 Nr. 11 („Parameter und Argumente: siehe K1.“) und 6.4 Nr. 4 („Offen: der Koordinatenraum für 2D (E12).“) gibt der Wortlaut keine Regel her.

Ergebnis: 16 neue Regeln mit Beispielen in sieben Kapiteln, darunter [[48-for-each]], [[61-ports]] und [[64-collections]], in denen die Pakete Restfragen und Module bauen. `sources`: „64 of 110 numbered sentences have a rule, 18 more through the sources they name; 28 have none.“

### C: Nicht zählen

Die 18 Sätze bleiben in `sources` ohne Regel. ADR-0078 hält die Liste nur als Text fest; kein Werkzeug und keine Notiz ändert sich. `sources`: „48 of 110 numbered sentences have a rule, 18 more through the sources they name; 44 have none.“ Ein Abschnitt von `kern.md` wie 6.1 oder 4.5 zählt dann nie als abgelöst, obwohl jeder seiner Sätze getragen ist, und die Marke von etwa 100 von 110 für den Einstieg der Engine bliebe um diese 18 zurück.

### Empfehlung: A

Bei acht der 18 Sätze nennt entschiedener Text die Zuordnung schon ([[ADR-0052]] Z15 und „Folgen“, [[ADR-0056]] Z1, [[ADR-0058]] Karten F5 und F6); A schreibt sie dorthin, wo das Werkzeug sie liest, ohne eine Regel oder eine versiegelte Entscheidung anzufassen. Es zählt nur ein Paar, das eine Entscheidung ausdrücklich nennt; ein bloßes „W7“ zählt weiter nichts, wie ADR-0072 es will. Die Liste steht an einer Stelle, du liest sie einmal, und ein späteres Paket kann seiner Entscheidung eine eigene Liste geben, statt Regeln im alten Wortlaut zu schreiben. B verdoppelt Notizen und läuft zwei Entscheidungen zuwider; C lässt die Zahl um 18 zu niedrig.

**Gegenposition.** A legt eine Eigenschaft, einen Check und einen Fall im Selbsttest dazu, und das Werkzeug glaubt der Liste, ohne den Inhalt zu prüfen. Wer eine Regel liest, sieht den kern-Satz nur über den Rückverweis von ADR-0078. Dagegen: Auch der Wortlaut-Weg von ADR-0072 prüft keinen Inhalt, nur Zeichen; die Liste dagegen ist entschiedener Text mit einem Grund je Eintrag.

## Die Liste: 18 Sätze und die Regeln, die sie tragen (ohne Karte)

Gruppe a: Entschiedener Text nennt die Zuordnung schon. Gruppe b: Entschiedene Regeln tragen den Inhalt; die Zuordnung ist neu. „`proposed`“ steht bei Regeln, die noch nicht entschieden sind; sie zählen wie bei ADR-0072. Die Zeile unter `covers` ist der Eintrag, den ADR-0078 unter Antwort A bekommt.

| kern | Gruppe | Regeln | nicht getragen |
| --- | --- | --- | --- |
| 2 Nr. 8 | b | [[ISLAND-09]], [[ISLAND-10]], [[ISLAND-11]], [[PORT-01]] | nichts |
| 2 Nr. 9 | b | [[PORT-13]], [[PORT-17]], [[EFFECT-01]] | nichts |
| 2 Nr. 11 | b | [[DEFOP-22]], [[DEFOP-23]], [[DEFOP-24]], [[DEFOP-25]], [[DEFOP-26]], [[DEFOP-27]], [[DEFOP-28]], [[DEFOP-29]], [[DEFOP-30]], [[FN-01]], [[ENUM-05]], [[REC-07]] | nichts |
| 2 Nr. 13 | b | [[TYPE-06]], [[TYPE-07]], [[TYPE-13]], [[MATCH-01]], [[READ-08]] | zum Teil, siehe unten |
| 4.2 Nr. 2 | b | [[COLL-14]], [[PURE-12]] | nichts |
| 4.4 Nr. 2 | b | [[EACH-14]], [[COLL-24]] | zum Teil, siehe unten |
| 4.5 Nr. 1 | a | [[EACH-12]] | nichts |
| 4.5 Nr. 4 | a | [[EACH-30]], [[EACH-32]] | nichts |
| 5.3 Nr. 2 | a | [[COLL-31]], [[COLL-32]] | nichts |
| 6.1 Nr. 2 | b | [[GPU-09]], [[GPU-10]] | nichts |
| 6.1 Nr. 3 | b | [[GPU-11]] | nichts |
| 6.1 Nr. 4 | b | [[GPU-12]], [[GPU-13]] | nichts |
| 6.3 Nr. 2 | b | [[GPU-45]], [[GPU-46]], [[GPU-47]] | nichts |
| 6.4 Nr. 3 | a | [[RASTER-53]] | nichts |
| 6.4 Nr. 4 | a | [[RASTER-12]], [[RASTER-13]] | nichts |
| 7 Nr. 1 | a | [[ISLAND-18]], [[PORT-24]] | nichts |
| 7 Nr. 2 | a | [[ISLAND-20]], [[ISLAND-21]], [[ISLAND-22]], [[ISLAND-23]] | nichts |
| 7 Nr. 8 | a | [[PORT-24]], [[PORT-25]], [[PORT-26]], [[PORT-27]], [[PORT-28]] | nichts |

### kern 2 Nr. 8 (Gruppe b)

> `(defisland name :tick 120 :in [(n Typ :from quelle)] :out [(n Typ)] körper)`; `:tick 120`, `:tick 48000 :block 256`, `:tick :display`, `:tick (block 512 :of 48000)` (W10, E13, K20).

Getragen: Den Kopf mit Name und Paaren trägt [[ISLAND-09]], die Werte hinter `:tick` [[ISLAND-10]], `:block` [[ISLAND-11]], die Einträge unter `:in` und `:out` mit `:from` [[PORT-01]]. Dass `defisland` nur auf oberster Ebene steht, sagt [[ISLAND-17]]; der Satz verlangt es nicht.

- [[ISLAND-09]]: „Der Kopf einer Island ist ihr Name und danach Paare aus einem Schlüsselwort und seinem Wert in beliebiger Folge; jedes Schlüsselwort steht höchstens einmal, und `:tick` muss dabei sein.“
- [[ISLAND-10]]: „Hinter `:tick` steht eine positive ganze Zahl, `:display` oder `(block n :of f)` mit positiven ganzen Zahlen n und f.“
- [[ISLAND-11]]: „`:block n` mit einer positiven ganzen Zahl n steht nur an einer Island, hinter deren `:tick` eine Zahl steht.“
- [[PORT-01]]: „Unter `:in` und `:out` steht ein Vektor von Einträgen `(name Typ angaben…)`; ein Eingang kennt die Angaben `:from`, `:init`, `:read`, `:offset` und `:on`, ein Ausgang `:init` und `:to`.“

Nicht getragen: nichts.

Zuordnung: [[ADR-0056]] stellt F1 aus diesem Satz: „`kern.md` 2 Nr. 8 zeigt eine Island an einem Beispiel: […] Welche Schreibweisen ein Kopf hat, sagte kein Kapitel.“ Die Antwort auf F1 (11.12.2026, 14:37:59 UTC, „A: beliebige Folge, mit :replicate“) sind N1 bis N7: [[ISLAND-09]] bis [[ISLAND-14]] und [[PORT-01]].

`covers`: `"kern 2 Nr. 8 [[ISLAND-09]] [[ISLAND-10]] [[ISLAND-11]] [[PORT-01]]"`

### kern 2 Nr. 9 (Gruppe b)

> `(send wert -> port)` (W10).

Getragen: Was hinter `->` steht, sagt [[PORT-13]], welchen Typ der Wert hat, [[PORT-17]], dass `send` eine Wirkung ist, [[EFFECT-01]] (`proposed`).

- [[PORT-13]]: „Hinter `->` steht der Name eines Ziels: im Körper einer Island ein eigener Ausgang, eine Deklaration, die Nachrichten annimmt, `show` oder `system`.“
- [[PORT-17]]: „Ein gesendeter Wert hat den Typ des Ports; gelesen wird der Typ des Ports, mit `:all` Events dieses Typs.“
- [[EFFECT-01]] (`proposed`): „Wirkungen sind `send`, `output`, `emit` und `Save`, dazu der Aufruf eines Operators, der eine davon enthält, und eines nativen Operators, an dem "sendet" angegeben ist.“

Nicht getragen: nichts; dass `send` den Typ `Unit` hat, sagt nur die Lesart [[EFFECT-19]], die nicht zählt (wie bei ADR-0072).

Zuordnung: [[ADR-0056]] stellt F7 („Was steht hinter `->`?“) aus diesem Satz; die Antwort A sind N16 bis N18, [[PORT-13]] bis [[PORT-15]]. Z10 ([[PORT-17]]) nennt im Dokument des Pakets Islands „kern 2 Nr. 8 und 9, E15“.

`covers`: `"kern 2 Nr. 9 [[PORT-13]] [[PORT-17]] [[EFFECT-01]]"`

### kern 2 Nr. 11 (Gruppe b)

> Parameter und Argumente: siehe K1.

Getragen: Der Satz verweist nur auf K1. K1 steht in kern 10.2 Nr. 1 bis 8; mit Pull Request 191 tragen Nr. 1 bis 6 die Regeln [[DEFOP-22]] bis [[DEFOP-30]] (Quelle „K1 Regel 1“ bis „K1 Regel 6“), Nr. 7 [[FN-01]], [[ENUM-05]] und [[REC-07]].

- [[DEFOP-22]]: „Im Parametervektor sind Einträge ohne Keyword positionell und Pflicht, in dieser Reihenfolge.“
- [[DEFOP-23]]: „Ein Eintrag mit vorangestelltem Keyword ist benannt: `:wobble (wobble Float)`.“
- [[DEFOP-24]]: „Beim Aufruf stehen zuerst die positionellen Argumente, vollständig, danach die benannten als Paare in beliebiger Reihenfolge.“
- [[DEFOP-25]]: „Was ein Paar ist, sagt die Signatur: Nach den positionellen Argumenten ist jedes Keyword ein Parametername; davor ist es ein Wert (`(= l.betrieb :closed)`, `(tonemap pic :aces)`).“
- [[DEFOP-26]]: „Ein Operator hat entweder eine feste Zahl positioneller Parameter oder am Ende beliebig viele (`+`, `and`, `list`, `format`, `vec3`); dann hat er keine benannten.“
- [[DEFOP-27]]: „Es gibt keine Überladung nach der Anzahl der Argumente.“
- [[DEFOP-28]]: „Ein Name hat eine Signatur; Überladung nach Typ geht nur über Interfaces.“
- [[DEFOP-29]]: „`|>` setzt in den ersten positionellen Parameter ein.“
- [[DEFOP-30]]: „Ein benannter Parameter ist Pflicht, außer er trägt einen Vorgabewert: `:wobble (wobble Float :default 0.0)` (N11).“
- [[FN-01]] (`proposed`): „`fn` hat nur positionelle Parameter, ohne Typ.“
- [[ENUM-05]]: „Der Payload eines Enum-Falls ist positionell, im Muster ebenso (W10).“
- [[REC-07]]: „Records werden nach Feldnamen gebaut, vollständig (E17).“

Nicht getragen: nichts, was eine Regel der Sprache wäre: K1 Regel 8 (kern 10.2 Nr. 8) ist eine Stilregel („kein Fehler“) ohne Regel und gehört zum Punkt „Werkzeuge und Stil“ eines späteren Pakets.

Zuordnung: neu: Die Regeln von K1 nennen ihre Quellen in K1, nicht in kern 2 Nr. 11. Nur mit Pull Request 191 auf `main`.

`covers`: `"kern 2 Nr. 11 [[DEFOP-22]] [[DEFOP-23]] [[DEFOP-24]] [[DEFOP-25]] [[DEFOP-26]] [[DEFOP-27]] [[DEFOP-28]] [[DEFOP-29]] [[DEFOP-30]] [[FN-01]] [[ENUM-05]] [[REC-07]]"`

### kern 2 Nr. 13 (Gruppe b)

> `_` ist ein Loch, wo ein Ausdruck oder das Feld einer Deklaration stehen müsste: "fehlt noch". In einem Muster heißt `_` "egal" (Nummer 5). Ein Loch hat nie einen Wert und folgt damit den Regeln für fehlende Werte (1.1, Nachtrag); es ist keine Kernform und kein Fehler. Ein offener Eingang im Graph ist ein Loch, ein Node ohne Verbraucher eine unbenutzte Bindung; so hat jeder Stand des Graphen einen Text (NE Schritt 2, 02.12.2026, `ne-abschluss.md` 6.1a; Zeichen und Wort vorläufig).

Getragen: Ein Loch an der Stelle eines Ausdrucks, gültig und ohne Wert: [[TYPE-06]]; was davon abhängt: [[TYPE-07]]; kein Fehler, auch nicht `E-TYP-01`: [[TYPE-13]]; `_` im Muster: [[MATCH-01]]; `_` ist kein Name: [[READ-08]] (`proposed`).

- [[TYPE-06]]: „Ein Loch passt an jede Stelle, auch über einen Namen, der an ein Loch gebunden ist: `(rgb _ 0 0)` und `(let [x _] (+ x 0.5))` sind gültig und haben keinen Wert.“
- [[TYPE-07]]: „Wo kein Typ erwartet wird, prüft das Modell nicht weiter, was vom Loch abhängt.“
- [[TYPE-13]]: „Legt nichts fest, welchen Typ ein Wert hat, ist das `E-TYP-01`, außer bei einem Loch und bei einem `fn`, den niemand benutzt.“
- [[MATCH-01]]: „Ein Muster ist ein Fall mit je einem Muster für jedes Feld seines Payloads, ein Name oder `_`.“
- [[READ-08]] (`proposed`): „`_` ist kein Name, und ein anderes Blatt, das mit einer Ziffer oder mit einem Minus und einer Ziffer beginnt, auch nicht.“

Nicht getragen: zwei Teile: das Loch „wo […] das Feld einer Deklaration stehen müsste“ (Deklarationen hält das Modell noch nicht, NG) und der Satz über den Graphen (der Editor, kein Teil des Modells). Beide bleiben ohne Regel und werden mit ihren Paketen Regeln.

Zuordnung: neu; die Notizen von [[TYPE-06]] und [[MATCH-01]] zitieren den Satz als ihren Grund („kern 2 Nr. 13 sagt vom Loch: „es ist keine Kernform und kein Fehler““, „`_` heißt im Muster „egal“ (kern 2 Nr. 13)“).

`covers`: `"kern 2 Nr. 13 [[TYPE-06]] [[TYPE-07]] [[TYPE-13]] [[MATCH-01]] [[READ-08]]"`

### kern 4.2 Nr. 2 (Gruppe b)

> Der Startwert pro Platz einer Sammlung (`:init (fn [i] …)`) gehört zum Konstruktor der Sammlung (E6, E11).

Getragen: Den Startwert pro Platz trägt [[COLL-14]] („mit `:init` ist jeder Platz belegt, Platz i mit dem Wert des Delegates für i“), dass er ein `fn` ist und welche Codes er bekommt, [[PURE-12]] (`proposed`).

- [[COLL-14]]: „Ohne `:init` ist ein Pool leer; mit `:init` ist jeder Platz belegt, Platz i mit dem Wert des Delegates für i.“
- [[PURE-12]] (`proposed`): „`:init` einer Sammlung teilt die Zeile mit dem Startwert und ist als `fn` geschrieben (kern 4.2 Nr. 2); er bekommt beide Codes, wie ein `fn` im Startwert.“

Nicht getragen: nichts.

Zuordnung: neu; [[PURE-12]] nennt den Satz in seinem Wortlaut. Das Dokument des Pakets Speichern und Laden (Pull Request 211) sagt dazu: „schon in [[COLL-14]] und [[PURE-12]] | Nur `sources` zählt den Satz nicht, weil keine Regel ihn als Quelle nennt; das ist ein kleiner Nachtrag zu diesen Regeln“.

`covers`: `"kern 4.2 Nr. 2 [[COLL-14]] [[PURE-12]]"`

### kern 4.4 Nr. 2 (Gruppe b)

> Derselbe Zweig eines `match` mit anderem Payload ist kein Eintritt. Im `for-each` ist ein neuer Schlüssel oder Index ein Eintritt, auf der GPU eine neue Generation des Platzes (E7).

Getragen: Den zweiten Satz tragen [[EACH-14]] (neuer Schlüssel oder Index, über einen Pool neue Generation) und [[COLL-24]] (`append` in einen freien Platz: `(entered?)` ist wahr).

- [[EACH-14]]: „`(entered?)` im Körper ist wahr, wenn Schlüssel oder Index neu sind, über einen Pool bei neuer Generation.“
- [[COLL-24]]: „`append` füllt die niedrigsten freien Plätze in der Reihenfolge der neuen Elemente; die Generation steigt, der Zustand dort beginnt neu, und `(entered?)` ist wahr.“

Nicht getragen: der erste Satz, „Derselbe Zweig eines `match` mit anderem Payload ist kein Eintritt.“: Das Modell schreibt für die Zweige eines `match` kein Bit und hält am Kasten `match-entry` ([[46-entered]]) an. Er wird eine Regel, wenn der Kasten gebaut wird.

Zuordnung: neu; die Notiz von [[EACH-14]] nennt ihn: „Der zweite Satz von Z6 ([[ADR-0052]]), aus kern 4.4 Nr. 2“.

`covers`: `"kern 4.4 Nr. 2 [[EACH-14]] [[COLL-24]]"`

### kern 4.5 Nr. 1 (Gruppe a)

> Zwei Formen: die Liste im `prev`, und Zustand im Element-Körper (`prev` oder ein Operator mit Zustand im `for-each`) (E3).

Getragen: [[EACH-12]]: die zwei Formen.

- [[EACH-12]]: „Zwei Formen: Liste im `prev` (überall) und Zustand im Element-Körper (`prev` oder Operator mit Zustand im `for-each`).“

Nicht getragen: nichts.

Zuordnung: [[ADR-0052]], Z15: „kern 4.5 Nr. 1 bis 5, wo kern anders lautet mit dem Wortlaut von E3.“, darunter [[EACH-12]]; unter „Folgen“: „`python model/spec.py sources` zählt kern 4.5 Nr. 1 und Nr. 4 und 5.3 Nr. 2 weiter als Sätze ohne Regel: Ihre Regeln [[EACH-12]], [[EACH-30]] und [[COLL-31]] tragen den Wortlaut der Befunde E3 und E2, wo kern anders lautet, und `sources` zählt nur Quellen der Form „kern X Nr. Y“.“

`covers`: `"kern 4.5 Nr. 1 [[EACH-12]]"`

### kern 4.5 Nr. 4 (Gruppe a)

> Zustand im Körper eines `for-each` über Events ist ein Fehler (E3, F08).

Getragen: [[EACH-30]] (`prev` über Events), [[EACH-32]] (jeder andere Zustand ebenso).

- [[EACH-30]]: „`prev` im `for-each` über `(Events T)` ist ein Fehler.“
- [[EACH-32]]: „Ebenso jeder andere Zustand: `every-when`, ein `for-each` mit Zustand, `(entered?)` in einem eigenen Zweig, nativer Zustand.“

Nicht getragen: nichts.

Zuordnung: [[ADR-0052]], Z15 und „Folgen“ wie bei 4.5 Nr. 1.

`covers`: `"kern 4.5 Nr. 4 [[EACH-30]] [[EACH-32]]"`

### kern 5.3 Nr. 2 (Gruppe a)

> Grundoperatoren der Bedeutung sind `fold` und `iterate-until`; `filter` und `iterate` sind darüber definiert (E2).

Getragen: [[COLL-31]] im Wortlaut von E2, [[COLL-32]] für das Modell.

- [[COLL-31]]: „Semantische Grundoperatoren sind `fold` und `iterate-until`; `filter` und `iterate` sind im Referenz-Interpreter als `fold` definiert.“
- [[COLL-32]]: „`fold` und `iterate-until` sind die Grundoperatoren.“

Nicht getragen: nichts.

Zuordnung: [[ADR-0052]], „Folgen“ wie bei 4.5 Nr. 1.

`covers`: `"kern 5.3 Nr. 2 [[COLL-31]] [[COLL-32]]"`

### kern 6.1 Nr. 2 (Gruppe b)

> Der Compiler verlegt nie etwas auf die CPU, weil es auf der GPU nicht geht, und fügt nie einen `readback` ein. Stattdessen steht ein Fehler an der Stelle, die es verlangt, mit dem Ausweg (W7). Die Liste steht in Abschnitt 9.2.

Getragen: [[GPU-09]] (nichts wandert von selbst auf die CPU), [[GPU-10]] (ein Fehler an der Stelle, mit dem Ausweg). Die Liste aus 9.2 tragen die Regeln von [[66-gpu]].

- [[GPU-09]]: „Der Compiler verlegt nie etwas auf die CPU, weil es auf der GPU nicht geht, und fügt nie von selbst einen `readback` ein.“
- [[GPU-10]]: „Stattdessen gibt es einen Fehler an der Stelle, die es verlangt, mit dem Ausweg in der Meldung.“

Nicht getragen: nichts.

Zuordnung: neu; [[ADR-0058]] führt beide unter Z1.6 und Z1.7 mit „(W7 Regel 2)“. Der Satz nennt nur „(W7)“, und ADR-0072 zählt ein „W7“ ohne Nummer nicht; sein Beispiel nennt genau diesen Satz.

`covers`: `"kern 6.1 Nr. 2 [[GPU-09]] [[GPU-10]]"`

### kern 6.1 Nr. 3 (Gruppe b)

> Übergänge sind sichtbar: zur GPU durch Benutzung eines CPU-Werts in einem GPU-Körper (Uniform oder Upload), zurück nur über `readback` (W7, E10).

Getragen: [[GPU-11]].

- [[GPU-11]]: „Übergänge sind immer sichtbar: zur GPU, indem ein CPU-Wert in einem GPU-Körper benutzt wird (Uniform oder Upload), zurück nur über `readback` (E10).“

Nicht getragen: nichts.

Zuordnung: neu; [[ADR-0058]] Z1.12 mit „(W7 Regel 5)“.

`covers`: `"kern 6.1 Nr. 3 [[GPU-11]]"`

### kern 6.1 Nr. 4 (Gruppe b)

> Optimierungen verschieben nur, was keinen Zustand trägt (W7).

Getragen: [[GPU-12]] (was verschoben werden darf), [[GPU-13]] (Zustand wechselt nie den Ort).

- [[GPU-12]]: „Optimierungen dürfen verschieben, was keinen Zustand trägt und das Ergebnis im zugesagten Rahmen nicht ändert (Uniform-Hoisting, Fusion, Verschmelzen von Passes).“
- [[GPU-13]]: „Zustand wechselt nie durch eine Optimierung den Ort.“

Nicht getragen: nichts.

Zuordnung: neu; [[ADR-0058]] Z1.13 und Z1.14 mit „(W7 Regel 6)“.

`covers`: `"kern 6.1 Nr. 4 [[GPU-12]] [[GPU-13]]"`

### kern 6.3 Nr. 2 (Gruppe b)

> `iterate`, `iterate-until` und `fold` werden im Delegate zur Schleife im Shader, auf oberster Ebene über Raster zu einer Folge von Passes. Ist die Schrittzahl kein Literal, ist `:max` Pflicht. Abbruch nach GPU-Daten auf oberster Ebene ist ein Fehler (E10, F16).

Getragen: [[GPU-45]] (Schleifen nach Ebene), [[GPU-46]] (`:max` Pflicht), [[GPU-47]] (Abbruch nach GPU-Daten).

- [[GPU-45]]: „Schleifen nach Ebene: `iterate`, `iterate-until`, `fold` werden im Delegate zur Schleife im Shader, auf oberster Ebene über Raster zu einer Folge von Passes.“
- [[GPU-46]]: „Schrittzahl darf ein CPU-Wert sein; ist sie kein Literal, ist `:max` Pflicht.“
- [[GPU-47]]: „Abbruch nach GPU-Daten auf oberster Ebene ist ein Fehler (Muster: Schrittzahl im `prev`, nachregeln über Readback).“

Nicht getragen: nichts.

Zuordnung: neu; [[ADR-0058]] Z1.45 bis Z1.47 mit „(E10, Schleifen)“.

`covers`: `"kern 6.3 Nr. 2 [[GPU-45]] [[GPU-46]] [[GPU-47]]"`

### kern 6.4 Nr. 3 (Gruppe a)

> `Color` ist linear und vormultipliziert (E12).

Getragen: [[RASTER-53]].

- [[RASTER-53]]: „`Color` ist linear und vormultipliziert; `(rgba r g b a)` multipliziert selbst.“

Nicht getragen: nichts.

Zuordnung: [[ADR-0058]], Karte F6 („A: Später, mit den Kurven“): „Hier bleiben die GPU-Slots als Ort, E-GPU-03, der Raum, Color und W03.“

`covers`: `"kern 6.4 Nr. 3 [[RASTER-53]]"`

### kern 6.4 Nr. 4 (Gruppe a)

> Offen: der Koordinatenraum für 2D (E12).

Getragen: Der Satz sagt, dass der Raum offen ist. [[ADR-0058]] hat ihn entschieden: [[RASTER-12]] (0 bis 1, auch für `draw`), [[RASTER-13]] (die erste Zeile oben).

- [[RASTER-12]]: „In 2D geht der Raum von `generate`, `sample` und `draw` in beiden Richtungen von 0 bis 1; `(0, 0)` ist die äußere Ecke des Texels, dessen `p.px` (0, 0) ist, und `x` und `y` wachsen mit `p.px.x` und `p.px.y`.“
- [[RASTER-13]]: „Die Zeile eines Rasters mit `p.px.y` gleich 0 liegt an einem Ausgang oben.“

Nicht getragen: nichts; der Satz zählt dann als beantwortet.

Zuordnung: [[ADR-0058]], Karte F5, 14.12.2026, 11:54:46 UTC, „Wie sieht der Koordinatenraum in 2D aus?“, „A: 0 bis 1, erste Zeile oben“; dazu F6 wie bei 6.4 Nr. 3.

`covers`: `"kern 6.4 Nr. 4 [[RASTER-12]] [[RASTER-13]]"`

### kern 7 Nr. 1 (Gruppe a)

> Zustand, den ein Programm führt, liegt immer in einer Island, die eingebaute Island `show` eingeschlossen (W5, E15).

Getragen: [[ISLAND-18]] im Wortlaut von W5 Regel 2; die Island `show`: [[PORT-24]].

- [[ISLAND-18]]: „Zustand, den ein Programm führt, liegt immer in einer Island (die eingebaute Island `show` eingeschlossen).“
- [[PORT-24]]: „Die Show-Engine rechnet Controls als eingebaute Island `show` mit festem Takt (Standard 120 Hz).“

Nicht getragen: nichts.

Zuordnung: [[ADR-0056]], Z1: „Wo kern anders lautet als E13, E14 oder E15, wird deren Wortlaut die Regel.“, darunter der Satz von [[ISLAND-18]] mit „W5 Regel 2 (kern 7 Nr. 1).“

`covers`: `"kern 7 Nr. 1 [[ISLAND-18]] [[PORT-24]]"`

### kern 7 Nr. 2 (Gruppe a)

> Zwei Arten Takt, eine Quelle pro Island: das Raster der Show-Zeit (`:tick 120`, Klang mit `:tick 48000 :block 256`) und der Bildtakt (`:tick :display`). Die Island im Block-Takt bleibt als eigene Art (E13).

Getragen: [[ISLAND-20]] im Wortlaut von E13; der Block-Takt als eigene Art: [[ISLAND-21]]; der Sample-Takt mit `:block`: [[ISLAND-22]]; der Bildtakt: [[ISLAND-23]].

- [[ISLAND-20]]: „Zwei Arten Takt, eine Quelle pro Island: Raster der Show-Zeit (`:tick 120`, auch Klang mit `:tick 48000 :block 256`) und Bildtakt (`:tick :display`, Standard für `main`; ohne Bildschirm fester Takt 60).“
- [[ISLAND-21]]: „Eine Island mit `:tick (block n :of f)` hat ihren Tick k bei ⌊k·n·254.016.000.000/f⌋, und ein Tick ist ein Block.“
- [[ISLAND-22]]: „In einer Island mit `:tick f :block n` ist jedes Sample ein Tick; die n Ticks eines Blocks beginnen zusammen, wenn der Block beginnt, und was ein Tick sendet, geht ab, wenn er fertig ist.“
- [[ISLAND-23]]: „Eine Island im Bildtakt rechnet ohne Bildschirm mit festem Takt 60 auf dem Raster: Tick k bei ⌊k·254.016.000.000/60⌋.“

Nicht getragen: nichts.

Zuordnung: [[ADR-0056]], Z1, der Satz von [[ISLAND-20]] mit „E13 (kern 7 Nr. 2).“

`covers`: `"kern 7 Nr. 2 [[ISLAND-20]] [[ISLAND-21]] [[ISLAND-22]] [[ISLAND-23]]"`

### kern 7 Nr. 8 (Gruppe a)

> Ein Control zu lesen ist Port-Lesen aus der Island `show` (Standard 120 Hz). Es wird nicht von selbst geglättet (E15).

Getragen: [[PORT-25]] (Port-Lesen), [[PORT-26]] (aus `show`), [[PORT-24]] und [[PORT-27]] (120 Hz), [[PORT-28]] (keine Glättung).

- [[PORT-24]]: „Die Show-Engine rechnet Controls als eingebaute Island `show` mit festem Takt (Standard 120 Hz).“
- [[PORT-25]]: „Ein Control zu lesen ist Port-Lesen (`:latest`, mindestens ein eigener Tick später; `:interpolated` für Zahlen).“
- [[PORT-26]]: „`(control c)` liest wie `(port show c)`, mit `:latest`.“
- [[PORT-27]]: „`show` rechnet auf dem Raster mit 120 Hz, und ihre Nachrichten tragen die Zeit ihres Ticks.“
- [[PORT-28]]: „Keine automatische Glättung“

Nicht getragen: nichts.

Zuordnung: [[ADR-0056]], Z1, die Sätze von [[PORT-24]], [[PORT-25]] und [[PORT-28]] mit „E15 (kern 7 Nr. 8), zwei Sätze.“ und „E15 (kern 7 Nr. 8).“

`covers`: `"kern 7 Nr. 8 [[PORT-24]] [[PORT-25]] [[PORT-26]] [[PORT-27]] [[PORT-28]]"`

## Nicht in diesem Paket

**kern 7 Nr. 5:** Hier fehlt Inhalt, nicht der Verweis. Der erste Satz, „Eine Island im Bildtakt ist nie `:exact`.“, steht im Modell als Kasten `offline` ([[60-islands]]: „Was beim Rechnen ohne Echtzeit gilt, sagt die Gruppe NI.“), der Rest als Kasten `overrun`: „Rückstand und Überlast (kern 7 Nr. 5, `brainstorming/ne-abschluss.md` 6.6): `:on-overrun`, `:max-catchup`, ausgelassene Ticks und Hänger.“ [[ISLAND-12]] nennt nur die Wörter: „was sie bewirken, sagen andere Pakete.“ Das gehört in ein Paket über Last und das Rechnen ohne Echtzeit.

**kern 7 Nr. 11:** „Logik mit Zustand über Nachrichten von außen steht auf oberster Ebene einer Island auf dem Raster (W5 Regeln 4 und 5).“ W5 Regel 5 sagt dazu: „`check` gibt dafür einen Hinweis (Lint).“ Keine Regel nennt W5 Regel 4 oder 5, und das Modell kennt den Hinweis nicht. Bevor er Regel wird, ist zu fragen, woran der Prüfer solche Logik erkennt; W5 Regel 4 beschreibt sie als Muster S1: „Enum, reine Schrittfunktion, `fold` über die Events des Ports, `send` an die Deklaration“. Das ist eine Frage für ein späteres Paket, keine stille Ergänzung hier.

**Was danach noch ohne Regel ist** (26 Sätze, mit Pull Request 191 und Antwort A gezählt):

| kern | wohin |
| --- | --- |
| 2 Nr. 7 | Paket Module (Pull Request 212) |
| 4.2 Nr. 3, 4, 5; 7 Nr. 19 | Paket Speichern und Laden (Pull Request 211), nach seinem Dokument |
| 8 Nr. 1 bis 5 | Paket Übergänge (Pull Request 199) |
| 7 Nr. 14 bis 18 | Inkrementelles Rechnen |
| 7 Nr. 5, 7 Nr. 11 | Last und Rechnen ohne Echtzeit; Hinweis nach W5 (oben) |
| 3 Nr. 9 | strukturelle Parameter: keine Regel nennt sie |
| 4.1 Nr. 9; 4.4 Nr. 6 | native Operatoren (`delay`); Kanten-Bibliothek auf `prev` |
| 4.6 Nr. 1, 2 | `Id` und Zufall |
| 6.4 Nr. 1, 2 | Geometrie und `draw`: [[ADR-0058]] Karte F6, „A: Später, mit den Kurven“ |
| 2 Nr. 10; 10.2 Nr. 8 | Werkzeuge und Stil, keine Norm |

## Der Bau

Erst nach Pull Request 191, denn kern 2 Nr. 11 braucht dessen Regeln von K1. Der Bau ändert keine Notiz unter `docs/spec/` und keinen Satz einer versiegelten Entscheidung; die Pakete Übergänge, Restfragen, Speichern und Laden und Module bauen in denselben Kapiteln, ohne dass sich etwas überschneidet.

Unter Antwort A bringt der eine Pull Request:

- ADR-0078 mit `status: decided`, Bereich `tooling`: deine Wahl mit Datum und Uhrzeit, die drei Sätze, die 18 Einträge mit ihrem Grund, wie sie oben stehen, unter `covers`, und das Siegel.
- `model/spec.py`: `sources` und `gaps` lesen die Einträge entschiedener Entscheidungen; die neue Spalte; `check` prüft die Einträge (Satz 3).
- `model/selftest.py`: ein Mangel, den `check` melden muss (ein Eintrag mit einem Satz, den es nicht gibt, und einer mit einer Frage), und ein Fall, der `sources` in einer Kopie mit eigener `kern.md` aufruft, wie bei [[ADR-0072]] (`AGENTS.md` Regel 18).
- [[conventions]]: die Eigenschaft `covers` in der Tabelle der Eigenschaften, die Zeile zu `sources` und ein Punkt unter „Was geprüft wird“.

Der Code des Modells ändert sich nicht, also läuft `mutation.py` nicht; es laufen `check` und `selftest.py`. Die Klasse ist C (eine neue, schon entschiedene Entscheidung) mit Teilen der Klasse B (das Werkzeug). `model/spec.py` ändern auch die Werkzeug-Karten der Pakete Module ([[ADR-0075]]) und Speichern und Laden ([[ADR-0076]]), an anderen Stellen; wer später kommt, nimmt den Stand des anderen auf.

Unter Antwort B bringt er ADR-0078 und 16 Regeln mit Beispielen; unter Antwort C nur ADR-0078 mit der Liste als Text.

## Belege

- Gezählt mit `python model/spec.py sources` auf `main` bei 208e4a1 (54 von 110) und auf dem Zweig von Pull Request 191 bei 7ed9da4 (66 von 110). Die Zahlen unter den drei Antworten sind auf diesem Zweig gerechnet: die drei Wege von [[ADR-0072]] wie im Werkzeug und die 18 Sätze dieser Liste dazu; kein Satz der Liste zählt dort schon auf einem anderen Weg.
- Jeder Satz von `kern.md`, der dort ohne Regel ist (44), ist gegen die Regeln aller Kapitel gehalten, nach Wörtern und Formen gesucht und, wo eine Regel passte, gegen ihren Wortlaut und die Entscheidung gelesen, die sie trägt.
- Die Regeln der Liste ändert keiner der Zweige der Pakete Übergänge, Restfragen, Speichern und Laden und Module; Pull Request 191 ändert bei [[PORT-17]], [[TYPE-06]], [[TYPE-07]], [[MATCH-01]], [[COLL-14]], [[PURE-12]], [[COLL-24]] und [[GPU-11]] Beispiele oder Code. Die Wortlaute oben sind die von 7ed9da4.
