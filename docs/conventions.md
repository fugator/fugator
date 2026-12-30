---
type: page
title: "Vereinbarungen"
---
# Vereinbarungen

Stand: [[ADR-0001]], [[ADR-0006]], [[ADR-0007]], [[ADR-0008]] und [[ADR-0015]] sind am 09.12.2026 entschieden, [[ADR-0034]] am 10.12.2026, [[ADR-0043]], [[ADR-0044]] und [[ADR-0047]] am 11.12.2026, [[ADR-0059]] am 13.12.2026, [[ADR-0079]] am 15.12.2026, [[ADR-0084]] am 16.12.2026, [[ADR-0116]] am 22.12.2026. Wo diese Seite mehr sagt als die Sätze dieser Entscheidungen, ändert sie sich als Regel der Arbeit (Klasse B). Die Notizen der Spezifikation sind ein erster Ausschnitt an `let`, `if` und `prev`; ihr Inhalt ist nicht abgenommen.

## Der Grundsatz

Was etwas über Fuga oder Fugator sagt, steht im Vault. Was die Spezifikation nur laufen lässt und prüft, liegt daneben und sagt nichts über Fuga. Die Probe darauf: Schriebe man alles unter `model/` neu, bliebe die Spezifikation dieselbe.

Namen sind englisch, Sätze deutsch. Englisch ist, was ein Werkzeug oder ein Agent als Namen benutzt: Ordner, Dateien der Struktur, Eigenschaften und ihre Werte, Angaben an Blöcken, Code und die Meldungen des Werkzeugs. Deutsch ist, was über Fuga spricht: Titel, Wortlaut, Erläuterung und Begriffe.

## Der Ordner

```
AGENTS.md              wie Agenten hier arbeiten (englisch)
CLAUDE.md              eine Zeile, die AGENTS.md einbindet
.claude/skills/        Abläufe für Agenten, einer je Ordner (englisch)
.claude/agents/        welches Modell in Claude Code welche Rolle spielt
THIRD-PARTY.md         was von anderen stammt: Quelle, Stand, Lizenz
.github/               Formulare für Aufträge, Vorlage für Pull Requests, die Prüfungen bei jedem Pull Request
docs/                  der Vault: Obsidian öffnet diesen Ordner
  index.md             Einstieg
  conventions.md       diese Seite
  product/             wozu: PRD, später die Szenarien
  decisions/           warum so: eine Entscheidung je Datei
  spec/                was gilt: Kapitel und, je Kapitel ein Ordner, seine Notizen
  glossary/            ein Begriff je Datei
  texts/               was Fugator zu einem Befund oder einem Knoten der Bibliothek erklärt
  brainstorming/       die Arbeitsdateien bis hierher; Quelle des Wortlauts, solange der Übergang läuft
    packages/          die Dokumente der Themenpakete; keine Quelle des Wortlauts
  research/            was wir über andere herausgefunden haben
  _views/              Tabellen, die sich aus den Eigenschaften füllen
  _templates/          Vorlagen je Art von Notiz
model/                 lässt die Spezifikation laufen
  spec.py              laden, prüfen, berichten
  mutation.py          Gegenprobe: Sind die Beispiele scharf genug?
  selftest.py          Gegenprobe: Meldet das Werkzeug, was es melden soll?
  mcp_server.py        das Modell über MCP fragen: prüfen, rechnen, eine Notiz lesen
  drivers/             Prüfungen über viele Programme oder Abläufe
engine/                die Engine: Code in Rust, ihre Tests und ihr Vergleich mit dem Modell; sagt nichts über Fuga oder Fugator
  README.md            was hier liegt
spikes/                die Spikes S1 bis S3: Programme in Rust, die an echter Hardware messen; nicht die Engine, nicht am Modell gemessen; noch ohne Code
```

Einstellungen in Obsidian: Wikilinks an, neue Verweise mit kürzestem Pfad, Verweise beim Umbenennen nachziehen, Vorlagen aus `_templates`. Gebraucht werden nur mitgelieferte Funktionen (Eigenschaften, Einbetten, Rückverweise, Bases, Vorlagen), keine Plugins aus der Community.

## Wo gehört was hin

| Was | Wohin | Als |
| --- | --- | --- |
| ein Satz, der in Fuga gilt | `spec/<chapter>/` | `rule` mit Beispielen und Code |
| ein Satz, den der Code brauchte und den keine Entscheidung sagt | `spec/<chapter>/` | `rule` mit `status: interpretation` |
| etwas, das der Text nicht sagt | `spec/<chapter>/` | `question`; im Code `open_question` |
| ein Teil der Sprache, den das Modell noch nicht enthält | im Kapitel | Kasten `[!missing]`; im Code `not_modelled` |
| ein Satz über alle Programme oder alle Abläufe | `spec/80-guarantees/` | `guarantee` mit einer Funktion |
| ein Satz über die Welt außerhalb der Regeln | `spec/80-guarantees/` | `assumption` |
| ein Vorschlag oder eine Entscheidung | `decisions/` | `decision` |
| Zweck, Nutzer, Ziele, Nicht-Ziele, Szenarien | `product/` | `page` |
| ein Wort und sein Name im Code | `glossary/` | `term` |
| ein Satz, der einen Befund oder einen Knoten der Bibliothek erklärt | `texts/` | `page`: `findings.md` und `nodes.md`, je Code und je Knoten eine Überschrift; er ist keine Regel ([[ADR-0191]]) |
| ein Beispiel für eine Regel | in ihrer Notiz | Block `fuga` oder `pycon` |
| Code, der den Regeln zuträgt | im Kapitel | Block `python` (Gerüst) |
| eine Prüfung über viele Programme oder Abläufe | `model/drivers/` | Python |
| laden, prüfen, berichten | `model/` | Python |
| Code der Engine, ihre Tests und ihr Vergleich mit dem Modell | `engine/` | Rust, englisch; nie ein Satz über Fuga oder Fugator ([[ADR-0055]]) |
| ein Spike, der an echter Hardware misst | `spikes/<spike>/` | Rust, englisch; nie ein Satz über Fuga oder Fugator; was er gemessen hat, steht in einem Bericht unter `research/` ([[ADR-0084]]) |
| Gedanken, die noch kein Vorschlag sind | `brainstorming/` | frei; dort steht nie eine Entscheidung |
| was ein Themenpaket vorschlägt | `brainstorming/packages/` | ein Dokument je Paket; nach der ersten Karte kommt nur an seinem Ende etwas dazu ([[ADR-0043]]) |
| wie Agenten arbeiten | `AGENTS.md`, `.claude/skills/` | englisch |
| welches Modell welche Rolle spielt | `.claude/agents/` | englisch; nie in einem Skill, einem Auftrag oder einer Notiz |
| ein Auftrag an einen Agenten | Issue bei GitHub | englisch; nie entschiedener Text |

Noch ohne Ordner: ganze Programme (der Korpus), Blueprint v5 mit der Architektur der Engine über das Rückgrat hinaus, das [[ADR-0053]] Satz 5 festlegt, und das Handbuch. Gehört eine Frage zu einem Teil der Sprache, der noch kein Kapitel hat, entsteht das Kapitel als Karte mit einem Kasten `[!missing]`.

## Eine Notiz je Sache

| `type` | Was | Ordner | Name | `status` |
| --- | --- | --- | --- | --- |
| `rule` | ein Satz der Sprache mit Beispielen und Code | `spec/<chapter>/` | `LET-02` | `proposed`, `decided`, `interpretation`, `dropped` |
| `question` | was der Text nicht beantwortet | `spec/<chapter>/` | `NR-14` | `open`, `answered` |
| `guarantee` | eine Zusage: ein Satz über alle Programme oder Abläufe | `spec/80-guarantees/` | `ZS-10` | `proposed`, `decided` |
| `assumption` | eine Annahme: was nur für die Außenwelt gilt | `spec/80-guarantees/` | `AN-02` | `proposed`, `decided` |
| `chapter` | Karte: Prosa, Gerüst und die Notizen in Lesereihenfolge | `spec/` | `30-names` | `draft`, `accepted` |
| `decision` | eine Entscheidung mit Kontext, Gegenposition und Folgen | `decisions/` | `ADR-0002` | `draft`, `proposed`, `decided`, `rejected`, `superseded` |
| `term` | ein Wort und sein Name im Code | `glossary/` | das Wort | |
| `page` | alles Übrige: Einstieg, PRD, diese Seite | | | |

Eine Regel ist ein Satz, den man einzeln ändern, belegen und verletzen kann. Sie hat drei Stände vor dem Wegfall:

- `proposed`: Ihr Wortlaut steht in entschiedenem Text, aber Johannes hat die Notiz mit ihrem Zuschnitt und ihren Beispielen noch nicht gesehen. So kommt jeder Satz aus den alten Dateien an.
- `decided`: Johannes hat die Notiz gesehen und ihr zugestimmt. Bringt sie der Pull Request eines Themenpakets, dessen Entscheidung sie zitiert, ist sie es mit seinem Merge dieses Pull Requests ([[ADR-0043]]). Ab dann ändern sich ihr Wortlaut und ihre Beispiele nur durch eine Entscheidung; weitere Beispiele dürfen dazukommen.
- `interpretation`: eine Auslegung. Der Code brauchte sie, und in keiner Entscheidung steht sie; sie gilt im Modell, bis über sie entschieden ist.

Auf eine Entscheidung wartet alles, dessen `status` `proposed`, `interpretation` oder `open` ist. Diese Liste zeigt `_views/queue.base` und druckt `python model/spec.py queue`.

## Namen und Verweise

- Der Dateiname ist die Kennung: Großbuchstaben, Bindestrich, Zahl mit führender Null, zwei Ziffern bei Regeln, Fragen, Zusagen und Annahmen, vier bei Entscheidungen. Nach NR-99 zählen die Fragen mit drei Ziffern weiter, ab NR-100 und ohne führende Null ([[ADR-0095]]). Kein Punkt, kein Leerzeichen, keines der Zeichen `# ^ [ ] |`.
- Jeden Namen gibt es im Vault einmal. Verwiesen wird mit `[[LET-02]]`, eingebettet mit `![[LET-02]]`.
- Eine Kennung wird nie neu vergeben. Fällt eine Regel weg, bleibt ihre Datei mit `status: dropped`.
- In Eigenschaften stehen Verweise in Anführungszeichen: `decisions: ["[[ADR-0002]]"]`.
- Verwiesen wird in eine Richtung: die Regel auf ihre Entscheidungen, die Zusage auf ihre Annahmen, das Kapitel auf seine Notizen. Die Gegenrichtung zeigen Rückverweise und Tabellen.

## Eigenschaften

Alle Notizen: `type`. Dazu je Art:

| Eigenschaft | Bedeutung | bei |
| --- | --- | --- |
| `id`, `title`, `status` | wie oben | Regel, Frage, Zusage, Annahme, Entscheidung |
| `decisions` | Verweise auf die Entscheidungen, auf denen der Satz ruht | Regel, Zusage, Annahme |
| `source` | wo der Wortlaut in den alten Dateien steht (`kern 4.1 Nr. 2`); entfällt mit dem Übergang | Regel, Zusage, Annahme |
| `diagnostic` | der Code, den der Prüfer bei einem Verstoß meldet | Regel |
| `implementation` | wo der Code steht, wenn nicht in der Notiz, oder woraus die Regel folgt | Regel |
| `assumptions`, `grade` | worauf die Zusage ruht und wie weit sie belegt ist | Zusage |
| `date`, `area` | Tag der Entscheidung; `language`, `engine`, `tooling` oder `process` | Entscheidung |
| `changes`, `answers` | jede Notiz der Spezifikation, die sie anlegt oder ändert, Kapitel eingeschlossen, auch eine, deren Satz nicht auf ihr ruht; die Fragen, die sie beantwortet (nur unter `answers`) | Entscheidung |
| `supersedes`, `superseded_by` | die Entscheidung davor und die danach | Entscheidung |
| `seal` | Prüfsumme über den Text einer entschiedenen Entscheidung | Entscheidung |
| `errata` | Berichtigungen eines Tippfehlers oder eines falschen Verweises im Text einer versiegelten Entscheidung, ein Eintrag je Zeile: `"<Datum>, <Abschnitt>: statt „<steht>“ lies „<richtig>“"` ([[ADR-0044]]) | Entscheidung |
| `expects` | an einer entschiedenen Entscheidung: dass eine Regel, deren `decisions` sie nennen, in einer Datei des Korpus einen Fehler mit Code und Zeile verlangt, `<Datei> <Code>@<Zeile> [[<Regel>]]`, oder dort keinen, `<Datei> none [[<Regel>]]`; an einer anderen Entscheidung zählen die Einträge nicht ([[ADR-0037]]) | Entscheidung |
| `covers` | an einer entschiedenen Entscheidung: nummerierte Sätze von `brainstorming/kern.md`, die Regeln mit anderen Worten ganz tragen, je mit diesen Regeln, ein Eintrag je Zeile: `kern <X> Nr. <N> [[<Regel>]] …`; an einer anderen Entscheidung zählen die Einträge nicht ([[ADR-0078]]) | Entscheidung |
| `outside` | an einer entschiedenen Entscheidung: nummerierte Sätze von `brainstorming/kern.md`, deren Teile Regeln tragen, bis auf Teile, die nur Werkzeuge, den Formatierer oder eine Stilregel betreffen, die kein Fehler ist, je mit den Regeln, die sie tragen, ein Eintrag je Zeile wie unter `covers`; an einer anderen Entscheidung zählen die Einträge nicht ([[ADR-0106]]) | Entscheidung |
| `formerly` | frühere Arbeitskennungen (`E5`, `K4`) | Entscheidung |
| `needs` | die Kapitel, deren Namen dieses benutzt | Kapitel |
| `in_code` | der englische Name im Modell | Begriff |

## Was entschieden ist, steht als Zitat

In einer Regel ist das erste Zitat (`> …`) ihr Wortlaut. In einer Entscheidung stehen die entschiedenen Sätze als Zitat unter "Entscheidung". Alles andere ist Erläuterung. Der Wortlaut einer entschiedenen Regel steht wörtlich in ihrer Quelle; was dort nicht steht, ist eine Auslegung.

Eine entschiedene Entscheidung trägt ein Siegel: `python model/spec.py seal ADR-0004` druckt die Prüfsumme über ihren Text, und sie steht in der Eigenschaft `seal`. Jeder Lauf rechnet nach. Wer den Text später ändert, bekommt eine Meldung; geändert wird eine Entscheidung nur durch eine neue, die sie ablöst. Einen Tippfehler oder einen falschen Verweis in ihrem Text berichtigt ein Eintrag unter `errata`, außerhalb des Siegels; was sie festlegt, ändert er nicht, und Johannes entscheidet ihn mit dem Merge seines Pull Requests ([[ADR-0044]]).

## Kapitel, Gerüst und Regel

Ein Kapitel ist eine Karte. Es enthält Prosa, den Code des Gerüsts und, in Lesereihenfolge, die Einbettungen seiner Notizen. Diese Reihenfolge ist zugleich die Reihenfolge, in der das Modell geladen wird. Jede Regel, Frage, Zusage und Annahme ist in genau einem Kapitel eingebettet und liegt in dessen Ordner.

Code steht an zwei Orten. In der Notiz einer Regel steht, was diese Regel tut. Im Kapitel steht Gerüst: Code, der den Regeln zuträgt (lesen, sammeln, eintragen). Was das Gerüst tut, muss eine Regel sagen: Jede seiner Zeilen wird vom Beispiel einer Notiz erreicht, und jede Änderung an ihm bemerkt ein Beispiel.

In einer Notiz steht erst der Satz, dann stehen die Beispiele, zuletzt unter "Modell" der Code. Johannes entscheidet Satz und Beispiele; der Code ist die Lesart, die laufen muss.

Ein Kasten `> [!missing] word` im Kapitel nennt einen Teil der Sprache, den das Modell noch nicht enthält. Was auf ihn folgt, gehört ihm, bis zur nächsten Einbettung, zum nächsten Kasten oder zur nächsten Überschrift.

## Blöcke

| Block | Inhalt |
| --- | --- |
| ` ```python ` | das Modell. Jeder Block ist für sich gültiges Python. Erlaubt sind nur `dataclasses`, `typing`, `math`, `struct`, `itertools`, `functools`: kein Lesen und Schreiben, keine Zeit, kein Zufall |
| ` ```pycon ` | eine Python-Sitzung; sie wird ausgeführt und mit dem verglichen, was dasteht |
| ` ```fuga ` | ein Programm. Die Kopfzeile sagt, was erwartet wird; ohne Erwartung ist es nur Anschauung. Ein Programm aus mehreren Modulen steht in einem Block: Eine Zeile `;; ---` trennt die Module, das erste ist das Wurzelmodul, jedes weitere beginnt mit `(module …)`, und die Zeilen zählen durch den ganzen Block ([[ADR-0075]]) |
| ` ```small ` | Muster kleiner Programme, die ein Kapitel dem Treiber beisteuert, eines je Zeile; `{}` steht für einen Ausdruck. Eine neue Form braucht so keine Änderung am Treiber |
| ` ```small top ` | in der ersten Zeile eine Definition, die der Treiber auf oberster Ebene vor den Ausdruck stellt; die Zeilen danach sind Muster, die nur dieser Ausdruck benutzt, mindestens eines davon |
| ` ```small 5 `, ` ```small top 5 ` | wie ohne Zahl, aber der Treiber setzt die Muster des Blocks nur in Programme bis zu so vielen Knoten ([[ADR-0061]]); eine neue Form bekommt ihre Muster in einem solchen Block. Ein anderes Wort nach `small` meldet `check`, ebenso ein Muster, das mehr Knoten braucht, als sein Block erlaubt, und einen Block, dessen erstes Wort nach den Backticks, groß oder klein geschrieben, mit `small` beginnt, den `spec.py` aber nicht als Block der Sprache `small` liest, etwa ` ```small5 ` oder ` ``` small 5 ` ([[ADR-0066]]) |

| Angabe am `fuga`-Block | Bedeutung |
| --- | --- |
| `clean` | der Prüfer meldet nichts |
| `finding=E-NAME-02@2` | genau diese Befunde, mit `@` auch die Zeile; mehrere mit Komma |
| `value=1,2,3` | der Wert in jedem der ersten Ticks, `_` in einem Tick ohne Wert ([[ADR-0126]]) |
| `unfinished=2,5` | die Zeilen, in denen `check` etwas Unfertiges aufführt, ein Loch oder einen fehlenden Fall, jede so oft, wie es dort eines gibt; hat das Programm eines und nennt das Beispiel es nicht, ist es falsch, auch neben `clean` und `finding=` ([[ADR-0126]]) |
| `effects=1->p;2->q,-` | die Wirkungen in jedem der ersten Ticks, in ihrer Folge: Wert und Ziel, durch `;` getrennt, `-` für einen Tick ohne Wirkung ([[ADR-0057]]) |
| `open=NR-15` | das Modell sagt "nicht bestimmt" und nennt diese Frage oder diesen fehlenden Teil; steht daneben ein Fehler unter `finding=`, hat das Programm genau diese Befunde, und der Prüfer hält zugleich dort an ([[ADR-0110]]) |
| `ticks=3` | wie lange gerechnet wird, wenn weder `value` noch `effects` es sagt |
| `size=4x2` | die Bezugsgröße von `main`, Breite mal Höhe: die Größe des Geräts, auf das `main` schreibt; ohne die Angabe hat `main` keine ([[ADR-0062]]) |

Ein Beispiel mit Neustart oder Swap steht in einem Block ([[ADR-0076]]). Eine Zeile `;; === restart k` heißt: Nach dem Tick k von `main` startet der Host neu; darunter steht das Programm des nächsten Laufs oder nichts, dann startet dasselbe Programm neu. Eine Zeile `;; === swap k` heißt: Nach dem Tick k geschieht der Swap auf die Fassung darunter. Ein `confirm` am Ende der Zeile bestätigt jeden Verlust dieses Swaps oder Starts. `value=` und `effects=` nennen die Ticks aller Läufe und Fassungen der Reihe nach, und die Zeilen zählen durch den ganzen Block. Ein anderes Wort nach `;; ===` oder ein k, das nicht nach dem vorigen liegt, meldet `check` als `CRASH`.

Was außerhalb der Islands geschieht, schreibt ein Beispiel als Drehbuch in Zeilen `;; @ k` ([[ADR-0091]]); `k` zählt die Ticks von `show`, 120 je Sekunde ab 0, und wächst von Zeile zu Zeile oder bleibt gleich. `;; @ k g n v` heißt: Das Gerät `g` liefert `v` an seinem Ausgang `n`; `;; @ k i p v`: `show` schickt `v` an den Eingang `p` der Island `i`, der kein `:from` hat; `;; @ k c v`: Der Fader des Controls `c` steht ab Tick `k` auf `v`; `;; @ k t`: Der Trigger `t` löst in Tick `k` aus; `;; @ k (Go l)`, `;; @ k (Go l :cue c)` und `;; @ k (Panic)`: Jemand löst diese Aktion aus, `;; @ k b (key :space)` und `;; @ k b (midi-cc 1) v`: An der Belegung `b` drückt jemand diese Taste, oder dieser Regler geht auf `v` ([[ADR-0170]]); `;; @ k g :gone` und `;; @ k g :back`: Das Gerät `g` verschwindet oder kommt wieder ([[ADR-0124]]); `;; @ k q v`: In der Datei der Quelle `q` steht ab jetzt `v`, `;; @ k q :gone` und `;; @ k q :unreadable`: Sie ist weg oder nicht zu lesen; `;; @ k q :late n :shows m`: Bild `n` des Films `q` ist in Tick `k` noch nicht da, und es steht noch Bild `m`, ohne `:shows` keines; `;; @ k q :late "a.jpg"`: Dieses Bild des Ordners `q` ist noch nicht da ([[ADR-0165]]); `;; @ k wall-clock z`: Die Wanduhr steht in Tick `k` auf `z` ([[ADR-0133]]), und hinter Kommas folgen die Umstellungen ihrer Zone ([[74-time]]); `;; @ k :stands s` und `;; @ k i :stands s`: Ab Tick `k` rechnet `s` Sekunden lang nichts, oder die Island `i` nicht; `;; @ k i :takes s`: Der Tick der Island `i`, der ab Tick `k` als nächster beginnt, rechnet `s` Sekunden lang ([[ADR-0192]]); `;; @ k g :shows r`: Ab Tick `k` zeigt der Bildschirm des `Output` `g` `r` Bilder in der Sekunde ([[ADR-0181]]); `;; @ 0 x :stored v`: Als der Lauf begann, lag unter dem Namen `x` für ein `Stored` der Wert `v` ([[ADR-0183]]). An einem Ausgang vom Typ `(Events Unit)` steht kein Wert, `;; @ k g n`. `v` ist ein umgebungsfreier Ausdruck wie ein `:init` ([[PURE-38]]), mit den Definitionen des Programms ([[72-sources]]). Eine Zeile, die anders geschrieben ist oder ein Wort nennt, das das Programm nicht hat, ein Wert, der liest, Zustand hat oder wirkt oder einen Befund hat, und ein Drehbuch in einem Block mit Trennzeilen `;; ===`, das mehr sagt als `:stands`, `:takes`, `:shows` und `:stored`, meldet `check` als `CRASH`.

Der Prüfer und das Modell sagen zu jedem Programm eines von dreien: Befund, kein Befund, nicht bestimmt. Raten ist verboten.

## Drei Arten von Prüfung

| Art | Wo | Was sie zeigt |
| --- | --- | --- |
| Beispiel | im Block der Notiz | Diese Regel hält an diesem Fall. Das Beispiel wird mit dem Satz entschieden |
| Treiber | `model/drivers/` | Prüfer, Modell und Zusagen halten an allen kleinen Programmen, am Korpus oder an Abläufen |
| Gegenprobe | `model/mutation.py`, `model/selftest.py` | Die Beispiele sind scharf genug, und das Werkzeug meldet, was es melden soll |

Jede Prüfung hat damit ihren Ort: Was eine Regel festhält, steht bei der Regel. Was über viele Fälle geht, ist ein Treiber. Was die Prüfungen prüft, ist eine Gegenprobe.

## Der Weg einer Entscheidung

1. Eine Frage oder ein Wunsch. Die Frage ist eine Notiz (`status: open`); das Modell bleibt dort stehen.
2. Ein Entwurf: eine Notiz unter `decisions/` mit `status: draft`. Sie trägt den Kontext mit dem Wortlaut der bisherigen Dateien, die vorgeschlagenen Sätze als Zitat, die Beispiele, die Gegenposition und, wo sie das Modell ändert, den geänderten Code. `python model/spec.py check --with ADR-0005` zeigt, welche Beispiele kippen und wie sich die Urteile über alle kleinen Programme verschieben.
3. Vorgelegt (`status: proposed`): Sie erscheint in der Liste dessen, was wartet.
4. Entschieden: Johannes sagt es, und ein Agent trägt es ein: seine Worte mit Datum in der Notiz, `status: decided`, der Code zieht in die Regeln, die Regeln, deren Satz auf ihr ruht, nennen die Entscheidung, die Frage wird `answered` und steht unter `answers`, jede andere Notiz, die sie anlegt oder ändert, unter `changes`. Zuletzt bekommt die Entscheidung ihr Siegel. Sobald es git gibt, ist das ein Pull Request der Klasse C, und Johannes' Merge ist die Entscheidung, auch wenn ein Agent ihn auf sein Verlangen ausführt ([[ADR-0015]], [[ADR-0034]], [[ADR-0116]]).
5. Später anders entschieden: Ändert eine neue Entscheidung nur einen Teil einer früheren, bleibt die frühere `decided`; welche ihrer Sätze noch gelten, zeigen die Regeln, die sie nennen. Erst wenn keine Regel sie mehr nennt, bekommt sie `status: superseded` und `superseded_by`, und die neue nennt sie unter `supersedes`. Ihr Text bleibt in jedem Fall.

Ein Themenpaket geht anders ([[ADR-0043]], [[ADR-0047]], [[ADR-0079]]): Fragen zu einem Teil der Sprache, die Johannes zusammen entscheidet. Eine Karte heißt dabei eine Frage mit Antworten, die Johannes im Chat wählt, nicht die Karte eines Kapitels. Das Dokument des Pakets liegt unter `brainstorming/packages/` im Zweig seines Pull Requests, bevor die erste Karte kommt, und zeigt jeden Satz, den es vorschlägt, mit Beispielen. Eine Karte bekommt ein Punkt nur, wenn man seine Antwort beim Schreiben oder auf der Bühne spürt, an einem Programm eines Szenarios oder des Korpus ([[ADR-0079]] Satz 1), oder wenn Johannes eine verlangt; jeden anderen Punkt nennt das Dokument mit Empfehlung und Grund, die Wurzelfragen und Konflikte unter ihnen in einem eigenen Abschnitt. Nach den Karten bringt der eine Pull Request die Entscheidung, die Regeln mit ihren Beispielen und den Code; mit Johannes' Merge ist das Paket entschieden, und die Regeln, die seine Entscheidung zitiert, sind `decided`. Wie, sagt der Skill `run-package`.

Eine Gruppe ist geschlossen, wenn ihre Regeln im Kapitel stehen und die Prüfungen in Ordnung sind.

## Git: Auftrag, Zweig, Änderung

Gilt, sobald der Ordner ein Repository ist. Gemeint ist das Repository, in dem Fugator entsteht, nicht das einer Show.

Zwei Listen, eine je Seite. Was auf Johannes wartet, steht als Notiz im Vault und in `python model/spec.py queue`. Was auf Agenten wartet, steht als Issue; geschnitten werden die Issues aus `python model/spec.py gaps`. Ein Issue ist ein Auftrag: Es sagt, was zu tun ist und wann es getan ist. Entschiedenen Text, eine Frage an die Spezifikation oder einen Vorschlag trägt es nie; das sind Notizen, und das Issue verweist darauf.

| Art des Issues | Skill | Übliche Klasse |
| --- | --- | --- |
| `rule` | `write-rule` | A; B, wenn sich ein Urteil des Modells von vorher über ein Programm eines Beispiels, auch eines neuen, ändert oder wegfällt |
| `model` | `extend-model` | A; B, wenn sich ein Urteil des Modells von vorher über ein Programm eines Beispiels, auch eines neuen, ändert oder wegfällt |
| `proposal` | `propose-decision`, dann `challenge` | A |
| `record` | `record-decision` | C |
| `package` | `run-package` | C |
| `engine` | keiner; `AGENTS.md` Regeln 26 bis 30 | A für Code in Rust und eine `README.md`; B für den Vergleich mit dem Modell, seinen Commit, einen neuen Grund zum Halten ([[ADR-0055]] Satz 5) und was `risk` dort sonst B gibt |
| `spike` | keiner; [[ADR-0084]] | A für Code in Rust und eine `README.md`; B für alles andere, etwa das, woraus ein Spike gebaut wird ([[ADR-0084]] Satz 5, [[ADR-0087]]) |
| `tool` | keiner; `AGENTS.md` Regel 18 | B |
| `bug` | `check-model` | folgt aus dem, was die Behebung berührt |

`main` besteht immer die Prüfungen. Ein Issue, ein Zweig (`<kind>/<issue>-<slug>`), ein Pull Request, ein Commit auf `main`; weitere langlebige Zweige gibt es nicht. Jeder Agent arbeitet in einem eigenen Worktree. Der Ordner, den Obsidian geöffnet hat, bleibt auf `main`.

Ein Vorschlag liegt als Notiz mit `status: proposed` auf `main`. Dort liest Johannes ihn in Obsidian, und er ändert nichts, was gilt: Sein Code läuft nur mit `--with`. Ein Themenpaket ist die Ausnahme: Sein Dokument wartet im Zweig seines Pull Requests ([[ADR-0043]]). Ein Issue der Art `record` kann statt einer Entscheidung Einträge unter `errata` bringen; sein Pull Request ändert dann nichts anderes ([[ADR-0044]]).

Die Klasse einer Änderung berechnet `python model/spec.py risk --base origin/main`:

| Klasse | Was sie berührt | Wer merged |
| --- | --- | --- |
| A | Wachstum: neue Notizen, die warten (`proposed`, `interpretation`, `open`, `draft`); Änderungen an Notizen, die nicht entschieden sind; Code, Erläuterung und weitere Beispiele entschiedener Regeln; unter `engine/` Code in Rust in einem Ordner `src`, `tests`, `benches` oder `examples` und jede `README.md`, außerhalb von `engine/conformance/`, und eine Änderung der Liste der Gründe zum Halten, nach der in ihr nur Zeilen fehlen ([[ADR-0060]]); unter `spikes/` ebenso Code in Rust in einem solchen Ordner und jede `README.md` ([[ADR-0087]]). Kein Urteil, das das Modell schon gab, ändert sich | zuerst Johannes, selbst oder durch einen Agenten auf sein Verlangen; später von selbst, wenn die Prüfungen halten |
| B | das Werkzeug und die Regeln der Arbeit (`model/`, `AGENTS.md`, Skills, `.github/`, diese Seite, Vorlagen, Tabellen); unter `engine/` alles andere, etwa der Vergleich mit dem Modell, der Commit, an dem die Engine gemessen wird, ein neuer oder geänderter Grund in der Liste, Anweisungen für Agenten und `Cargo.toml` ([[ADR-0060]]); unter `spikes/` alles andere, etwa `Cargo.toml`, `Cargo.lock` und `deny.toml` ([[ADR-0087]]); jede Änderung, nach der das Modell zu einem Programm etwas anderes sagt als vorher | Johannes gibt frei und merged selbst oder durch einen Agenten auf sein Verlangen |
| C | Entschiedenes: Wortlaut oder Beispiel einer entschiedenen Regel; ein Stand, den nur Johannes vergibt (`decided`, `rejected`, `superseded`, `answered`, `accepted`, `dropped`); PRD und Glossar; jedes Programm, das an einer offenen Frage stehen blieb und jetzt ein Urteil bekommt; jede Eingabe einer Sitzung `pycon`, die an einer offenen Frage anhielt und jetzt ein Ergebnis gibt oder einen Fehler des Programms meldet | nur Johannes, selbst oder durch einen Agenten auf sein Verlangen; dieser Merge ist die Entscheidung |

Welche Programme zählen, sagt [[ADR-0033]]: neben den Fällen der Treiber, die jede Seite mit ihrem eigenen Modell beurteilt, jedes Programm, das vor oder nach der Änderung in einem Block `fuga` einer Notiz der Spezifikation steht, beurteilt mit dem Modell von vorher und mit dem Modell von nachher. Hält eine Eingabe eines Blocks `pycon` einer solchen Notiz mit dem Modell von vorher an einer offenen Frage an, und gibt ihr das Modell von nachher ein Ergebnis oder meldet es einen Fehler des Programms, ist die Änderung C.

Wann und wie ein Agent auf Johannes' Verlangen merged, auf "merge PR n" für einen Pull Request oder auf „merge all“ für eine Merge-Liste, sagen [[ADR-0015]], [[ADR-0034]] und der Skill `merge-change`; wie mehrere fertige Pull Requests gemeinsam mit einem Lauf der Prüfungen auf `main` kommen, sagt [[ADR-0116]], und wann dieser Lauf schon vorher bestanden ist, [[ADR-0189]].

Angehalten wird, was nie geschieht: Eine Notiz mit Kennung oder eine Datei unter `brainstorming/` und `research/` verschwindet, die Art oder die Kennung einer Notiz ändert sich, der Text oder das Siegel einer entschiedenen Entscheidung ändert sich, auch wenn sich im selben Zug ihr Stand ändert, ein Dokument unter `brainstorming/packages/` ändert sich anders, als dass an seinem Ende Text dazukommt ([[ADR-0043]]), die Liste `errata` ändert sich anders, als dass an ihrem Ende Einträge dazukommen ([[ADR-0044]]). Zieht eine Notiz in einen anderen Ordner, bleibt ihre Kennung, und sie gilt als umgezogen; was ohne Umzug angehalten wird, wird es auch beim Umzug.

## Übersichten

Tabellen unter `_views/` füllen sich aus den Eigenschaften: alle Entscheidungen, alle Regeln, die Zusagen, und was auf Johannes wartet. Sie werden nicht von Hand geführt. Von Hand geführt werden nur die Karten, die eine Reihenfolge tragen: Kapitel, PRD, Einstieg.

Außerhalb von Obsidian gibt `python model/spec.py register` dieselbe Liste aus.

## Was geprüft wird

`python model/spec.py check` (Minuten, fast alle für die kleinen Programme):

1. Jede Notiz hat ihre Eigenschaften; die Kennung ist der Dateiname; jeder Verweis hat ein Ziel.
2. Jede Regel, Frage, Zusage und Annahme ist in genau einem Kapitel eingebettet und liegt in dessen Ordner; jedes Kapitel lädt und benutzt nur, was es unter `needs` nennt.
3. Jedes Beispiel hält.
4. Jede Regel hat Wortlaut, Quelle oder Entscheidung, Code oder `implementation` und Beispiele; zu einer Meldung ein Beispiel, das sie auslöst, und eines ohne Befund.
5. Der Wortlaut jedes entschiedenen Satzes steht wörtlich in seiner Quelle; die Dokumente unter `brainstorming/packages/` sind keine Quelle ([[ADR-0043]]).
6. Jede entschiedene Entscheidung ist versiegelt, und ihr Text ist unverändert. Jeder Eintrag unter `errata` hat die Form, die [[ADR-0044]] Satz 2 nennt, seine Überschrift steht genau einmal in der Entscheidung, und was er berichtigt, steht von ihr bis zur nächsten Überschrift genau einmal. Jeder Eintrag unter `covers`, an jeder Entscheidung, hat die Form, nennt einen nummerierten Satz von `kern.md`, den die Entscheidung nicht schon einmal nennt, und nur Regeln, Zusagen oder Annahmen mit dem Stand `decided` oder `proposed` ([[ADR-0078]]). Ebenso jeder Eintrag unter `outside`, dessen Satz dazu kein Eintrag unter `covers` nennt ([[ADR-0106]]).
7. Jede Zeile des Modells wird von einem Beispiel erreicht; gezählt wird das ab Python 3.12 ([[ADR-0187]]).
8. Zu jedem "nicht bestimmt" im Code gibt es eine Frage oder einen Kasten.
9. Die Treiber unter `model/drivers/` laufen: alle kleinen Programme durch Prüfer und Modell, jede Zusage an jedem Fall. Eine Zusage, der kein Treiber einen Fall vorlegt, ist ein Fehler. Der Korpus unter `brainstorming/` läuft mit: Ein Programm bekommt keinen Fehler, ein Fehlerfall bekommt seinen Code oder "nicht bestimmt" ([[ADR-0010]]). Eine Datei, zu der Einträge entschiedener Entscheidungen unter `expects` stehen, die kein Mangel sind, bekommt als Fehler genau die Paare aus Code und Zeile, die diese Einträge nennen, und keinen, wenn alle `none` sagen; das gilt auch für einen Fehlerfall, und der Bericht nennt jeden dieser Einträge. Ein Eintrag ohne die Form, ohne seine Datei, mit einer Regel, die die Entscheidung nicht nennt, oder mit einem anderen Code als ihrem `diagnostic` ist ein Mangel, ebenso beide von zwei Einträgen zu derselben Datei und Regel, von denen einer `none` sagt und der andere einen Code nennt ([[ADR-0037]]).
10. Diese Seite nennt jede Art, jeden Stand und jede verlangte Eigenschaft, die das Werkzeug kennt.
11. `AGENTS.md` und die Skills: Jeder Skill ist dort genannt, jeder genannte Pfad und Befehl existiert, und jeder Ordner hat seine Zeile in der Karte.
12. Was nur ein Werkzeug liest, trägt keine eigenen Regeln: `CLAUDE.md` besteht aus der einen Zeile, die `AGENTS.md` einbindet; jede Datei unter `.claude/agents/` nennt ein bekanntes Modell und nur Skills, die es gibt, und steht in `AGENTS.md`; eine zweite Kopie der Skills weicht nicht ab.
13. Was von anderen stammt, ist unverändert: Jede Datei eines übernommenen Skills hat die Prüfsumme, die `.claude/skills/vendored.json` nennt, keine fehlt und keine ist dazugekommen, und `THIRD-PARTY.md` nennt Quelle, Stand und Lizenz.

Was die Treiber auf die Kerne verteilen, also die kleinen Programme, lässt sich auch auf mehrere Rechner verteilen: `python model/spec.py share K/N` rechnet den K-ten von N Teilen und schreibt ihn auf die Standardausgabe, und `check` nimmt die N Dateien mit je einem `--share` und meldet dasselbe wie allein. So rechnet GitHub ([[ADR-0142]]). Ein Programm davon, das nach 120 Sekunden nicht zu Ende ist, beendet den Treiber, und die Meldung nennt es ([[ADR-0188]]).

`python model/mutation.py` (Minuten): ändert am Modell jeweils eine Kleinigkeit und sieht nach, ob ein Beispiel es bemerkt.

`check --no-drivers --examples-in NOTIZ`, einmal für jede Notiz, rechnet nur die Beispiele dieser Notizen, in Sekunden statt Minuten, und zählt nicht, welche Zeilen sie erreichen; das genügt während der Arbeit und zeigt nicht, dass eine Änderung fertig ist ([[ADR-0185]]).

`python model/selftest.py` (Minuten, denn eine Kopie rechnet nur, was ihr Mangel berührt, und die kleinen Programme nur bis zu der Zahl von Knoten, die er nennt; [[ADR-0185]]): baut in eine Kopie des Ordners je einen Mangel ein und sieht nach, ob `check` ihn meldet und dieselbe Kopie ohne ihn besteht, und macht je eine Änderung und sieht nach, ob `risk` ihr die richtige Klasse gibt. Zuletzt ruft der Selbsttest `spec.py` auf: mit Befehlszeilen, die das Werkzeug einmal falsch gelesen hat, und für Berichte, für die er vorher etwas in eine Kopie legt; er sieht nach, ob jede Antwort die Zeile enthält, die sie enthalten muss, oder die Zeilen, die in ihr aufeinander folgen müssen. Ebenso fragt er `mcp_server.py` mit den Zeilen, die ein Client schreibt.

`python model/spec.py risk --base origin/main`: die Klasse einer Änderung und ihre Gründe, dazu, wie viele Urteile über die kleinen Programme, den Korpus und die Programme der Beispiele neu gegeben, geändert oder zurückgenommen sind ([[ADR-0033]]). Endet das Modell auf einer Seite nicht in 30 Sekunden an einem Programm eines Beispiels oder an einer Eingabe einer Sitzung, hat es dort kein Urteil, wie an einem Kasten, und `risk` nennt es.

`python model/spec.py gaps`: was der Spezifikation noch fehlt.

`python model/mcp_server.py`: ein Server für das Model Context Protocol über die Standardeingabe, damit ein Programm, das MCP spricht, etwa eine Chat-Anwendung, das Modell fragen kann. `check` und `run` geben als Daten, was `python model/spec.py run` druckt, `rule` gibt eine Notiz oder die Notizen, die ein Wort nennen. Wie man ihn einträgt, steht am Anfang der Datei.

`python model/spec.py sources`: welche nummerierten Sätze von `brainstorming/kern.md` schon eine Regel haben, mit „kern X Nr. N“ als Quelle; in einer eigenen Spalte auch, welche weiteren eine über ihre Quellen haben: wo eine Regel eine Quelle mit Nummer nennt, die der Satz in seinen Klammern nennt, etwa „E9 Regel 11“, oder ihr Wortlaut wörtlich im Satz steht ([[ADR-0072]]). In einer dritten Spalte steht, welche weiteren ein Eintrag unter `covers` einer entschiedenen Entscheidung nennt ([[ADR-0078]]), in einer vierten, „outside the model“, welche weiteren einer unter `outside` ([[ADR-0106]]). Ein Satz zählt nur auf dem ersten dieser Wege, der ihn zählt. `gaps` zählt einen Satz nur dann als ohne Regel, wenn er auf keinem dieser Wege eine hat.

## Sprache

Welches Wort im Code wie heißt, steht im Glossar, zum Beispiel [[Befund]]. Die Texte der Befunde, die das Modell zu einem Programm ausgibt, sind noch deutsch; in welcher Sprache Fugator meldet, ist nicht entschieden.

## Übergang

Die Dateien unter `brainstorming/` bleiben, wie sie sind. Ein entschiedener Satz zieht aus `kern.md` in eine Regel; seine alte Entscheidung (E, W, K, die Schritte der Gruppen) bekommt dabei ihre Datei unter `decisions/`, mit dem Wortlaut von damals und der früheren Kennung unter `formerly`. `kern.md` wird abschnittsweise abgelöst, wenn alle Sätze eines Abschnitts als Regel stehen.
