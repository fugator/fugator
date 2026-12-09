---
status: draft
date: 2026-12-04
---
# Aufbau: Vault, Entscheidungen, ausführbare Spezifikation, Agenten

Status: achte Fassung vom 09.12.2026. Vorgelegt, nicht entschieden, bis auf drei Dinge: keine deutschen Ordnernamen; die Skills, die für Obsidian gebraucht werden, liegen mit im Repository (Abschnitt 1); der Übergang zu Claude Code mit dem, was dafür noch in den Ordner kam (Abschnitt 13, `ADR-0009`). Der Ordner ist seit dem 04.12.2026 ein git-Repository, und der Ausgangsstand ist dort angelegt (12.5); `.claude/` und `.github/` hat Johannes aus dem Zip entpackt (13.7). Das Aufsetzen entscheidet keinen Punkt aus Abschnitt 8; `ADR-0001` und `ADR-0006` bis `ADR-0008` bleiben `proposed`. In `formal.md` ist nichts eingetragen außer einem Verweis und einer berichtigten Zählung in Abschnitt 15.

Gegenüber der ersten Fassung neu: englische Namen (4.11), der Grundsatz und `model/` (4.1 bis 4.4), die Reihenfolge in der Notiz und die drei Arten von Prüfung (4.6, 4.7), das Siegel und die Teiländerung (4.8), Abschnitt 5 über Agenten, und die Abschnitte 6 bis 8 neu gefasst.

Gegenüber der zweiten Fassung neu: Abschnitt 10 über git (Aufträge, Zweige, Klassen) mit der Recherche dazu (3.4); der Stand `proposed` für Regeln (4.5); die Muster kleiner Programme im Kapitel (4.7); der Weg einer Entscheidung ohne das Umstellen in Obsidian (4.8); der Skill `work-on-issue` (5.3); die Befehle `gaps` und `risk`; die Punkte 11 bis 18 in Abschnitt 8. Berichtigt: die Zahl der kleinen Programme (Abschnitt 6).

Gegenüber der dritten Fassung neu: Abschnitt 11 (Claude Code zuerst: was es findet, Rollen und Modelle, und ob die Kette vollständig ist) mit der Recherche dazu (3.5); zwei Skills (`plan-work`, `review-change`), zwei Rollendateien und eine Datei mit Berechtigungen (5.3, 11.4, 11.5); die Punkte 19 bis 23 in Abschnitt 8. Umgekehrt gegenüber der dritten Fassung: Die Skills liegen unter `.claude/skills/` statt unter `.agents/skills/`, und es gibt ein `CLAUDE.md` aus einer Zeile (5.5, 11.2).

Gegenüber der vierten Fassung neu: Zwei Skills von Obsidian liegen als unveränderte Kopie im Repository, mit Quelle, Stand, Lizenz und Prüfsumme je Datei (12.1); die vier Tabellen nehmen die Vorlagen aus (12.1); Abschnitt 12 über das Aufsetzen von hier aus; die Punkte 24 und 25 in Abschnitt 8.

Gegenüber der fünften Fassung neu: 12.5, der Stand nach dem Aufsetzen.

Gegenüber der sechsten Fassung neu: Abschnitt 13 über den Übergang zu Claude Code, mit dem, was nur in diesem Chat liegt (13.3), dem Stand der Formalisierung (13.5) und einer Probe am Korpus mit zwei Befunden (13.6); die Punkte 26 bis 28 in Abschnitt 8. Sonst ist nichts geändert. Am 07.12.2026 berichtigt: 13.4 Nummer 3; dazu der Stand von diesem Tag am Anfang von Abschnitt 13.

Gegenüber der siebten Fassung neu (09.12.2026): Der Übergang ist entschieden und als `ADR-0009` eingetragen; 13.7 nennt, was dafür in den Ordner kam; in Abschnitt 8 sind die Punkte 25 bis 27 als entschieden vermerkt. Sonst ist nichts geändert.

## 1 Anlass

Johannes, 04.12.2026: "weil wir gerade dabei sind ... unser Entwicklungsumgebung aufzubauen ... sollten wir auch gleich mal die docs angehen ... Fault mit Obsidian ... mit ADE PDE ... wir sollten nocheinmal genau überlegen wie unser Fault aufgebaut werden muss .... das spielt finde ich mit unseren python specs zusammen", und: "Wir sollten genau überlegen wie die docs aufgebaut sein mussen ... welche Prinzipien das der SoftwareEntwicklung wir genau übernehmen, bzw. adaptieren ... jede Regel eine Datei ... jeder ADE eine Datei ... zusammengefasste Datein mit links ... alle ADEs ... etc. wie kann das gut zusammenpassen".

Gelesen als: ein Vault in Obsidian, mit ADRs (Entscheidungen, eine je Datei) und einem PRD (Anforderungen an das Produkt), der mit der ausführbaren Spezifikation aus `formal.md` Abschnitt 14 und 15 ein Ganzes bildet.

Zur ersten Fassung, am selben Tag: "passt so weit ganz gut ... wichtig ... bitte keinen deutschen ordnernamen ... wie entscheidungen ... durchdenke das nochmal ordentlich mit den python Regeln und Modeltests ... das alles logisch klar strukturiert ist ... und alles seinen logischen Platz hat ... so das immer klar ist wo was hingehört ... denke auch gleich nochmal über Agent.md und skills nach ... inwieweit die uns helfen können ... unsere Entwicklung klar zu strukturieren ... und mit der python formalisierung ... den Entwurf der Specs ... in einem gewissen maße "beweisbar" zu machen ... wir finden die Fehler am Python Prototyp ... und arbeiten mit einer klaren obsidian getriebenen documentation".

Gelesen als:

- entschieden: keine deutschen Ordnernamen;
- "passt so weit ganz gut" bestätigt die Richtung der ersten Fassung, nicht ihre einzelnen Punkte; sie stehen in Abschnitt 8 noch einmal;
- drei Aufträge: jedem Ding seinen Ort geben, auch den Regeln in Python und den Prüfungen des Modells; `AGENTS.md` ("Agent.md") und Skills durchdenken; sagen, wie weit beides hilft, den Entwurf zu belegen.

Zur zweiten Fassung, am selben Tag: "ja wir kommen eine funktionierenden Pipeline näher ... denke haben alles so halbwegs eingeordnet ... ach ja ... wir sollten auch gleich schon mal den git workflow für später klären ... issues/branches etc. das sollte auch hier und jetzt mit bedacht werden ... so das relativ klar ist ... wie wir hier entwickeln".

Gelesen als:

- "denke haben alles so halbwegs eingeordnet" bestätigt wieder die Richtung und nennt keinen Punkt aus Abschnitt 8; die Punkte 1 bis 10 stehen weiter zur Entscheidung;
- ein Auftrag: den Ablauf mit git jetzt mitdenken (Issues, Zweige und was daran hängt), damit klar ist, wie entwickelt wird. "Für später" heißt: Aufgesetzt wird damit nichts.

Zur dritten Fassung, am selben Tag: "habe wir dann jetzt eine komplete Pipeline ... passt alles so? Durchdenke nochmal ... wir werden am Anfang ehr mit claude Code arbeiten ... die skills und die Agent.md solletn also auch von ClaudeCode gefunden werden ... haben bzw. brauchen wir skills für obsidian und unseren gitworkflow?", und: "Ziel ist es am Ende zügig und wenn Möglich entwickeln zu können ... so das wir z.B. mit Fable planen und Opus oder Sonnet als worker benutzen".

Gelesen als:

- keine Antwort auf Punkt 12 und auf keinen anderen Punkt aus Abschnitt 8; alle 18 stehen weiter zur Entscheidung;
- vier Aufträge: sagen, ob die Kette vollständig ist; dafür sorgen, dass Claude Code `AGENTS.md` und die Skills findet; sagen, ob es Skills für Obsidian und für den Ablauf mit git gibt oder braucht; Rollen und Modelle so ordnen, dass ein stärkeres Modell plant und kleinere arbeiten.

Zur vierten Fassung, am selben Tag: "die skills die ich für obsidian brauche ... hätte ich gern mit im repo ... so das alles was wir brauchen und benutzen ... im repo zentral gesamelt ist.", und: "Kannst du von hier aus das repo aufsetzen ?"

Gelesen als:

- entschieden: Die Skills, die für Obsidian gebraucht werden, liegen mit im Repository. Als Grundsatz dahinter gelesen und nicht eigens entschieden: Was gebraucht und benutzt wird, liegt im Repository;
- eine Frage, noch kein Auftrag: ob das Repository von hier aus aufgesetzt werden kann. Die Antwort steht in Abschnitt 12. Angelegt wird erst auf sein Wort; im Ordner liegt weiter nur diese Datei.

Zur fünften Fassung, am selben Tag: "so habe aus fugator ein git gemacht ... da kannst du loslegen".

Gelesen als:

- Der Ordner ist jetzt ein git-Repository. Nachgesehen: `git init` unter Windows, Zweig `master`, kein Commit, keine Gegenstelle; ein Repository bei GitHub gibt es nicht;
- der Auftrag, den Ausgangsstand im Ordner anzulegen. Das ist der Weg "der Ordner zuerst" aus 12.3;
- keine Antwort auf einen Punkt aus Abschnitt 8.

## 2 Was schon feststand

- Die Docs des Projekts sollen in Obsidian liegen, mit Brainstorming, PRD und ADRs (Johannes, früher gesagt). Aufgesetzt werden sollte der Vault bisher noch nicht.
- Sobald es Code gibt, ist das Repo Master der Spezifikation. Spezifikation und Blueprint sind deutsch; Code, Kommentare, Commits und `AGENTS.md` englisch.
- Ein Entwurf für `AGENTS.md` vom 30.11. (Entwurf 0.1, nur im Arbeitsbereich) sah vor: `spec/` auf oberster Ebene, eine Datei je Abschnitt, Regeln mit Nummern `§n.m`; jede Aufgabe nennt die Regeln, die sie umsetzt; Änderungen an der Spezifikation entscheidet nur Johannes (Klasse C); wo die Spezifikation schweigt, wählt niemand still ein Verhalten. Abläufe stehen dort in Skills unter `.agents/skills/`, `.claude/skills` ist eine Verknüpfung darauf, und ein Werkzeug schlägt fehl, wenn die Tabelle der Skills und die Ordner nicht übereinstimmen.
- Johannes will einen bewährten Skill zum Schreiben der Spezifikation einsetzen, geht mit Rollen und Risikoklassen für Agenten, und will CodeAlta in Phase 0 gegen Claude Code testen (früher gesagt).
- `abgleich.md` Abschnitt 0: fertig ist es, wenn "jede Aussage genau einen gültigen Ort hat" und es "einen Begriff pro Sache" gibt. `kern.md` 10.2: "In Spezifikation v0.3 stehen keine Arbeitskennungen mehr."
- `formal.md` Abschnitt 14 (entschieden): gebaut wird hier, auf der Platte, Sprache und Code in einem Dokument. Abschnitt 15 (vorgelegt am Vormittag): Kapitel als Dateien mit Kästen für Regeln.
- `formal.md` Abschnitt 2 und 7 (vorgelegt): "je Satzteil des Wortlauts eine Probe mit Fall und Reparatur, daneben einen Gutfall"; "Wer die Funktion schreibt, schreibt nicht ihre Proben (KR18)"; "Das Modell führt Buch über jede Antwort, die es selbst geben musste, weil der Text sie nicht gibt. Diese Liste ist der wichtigste Teil seines Berichts (KR13)"; "Jeder Vorschlag nennt, welche Zusagen er treffen kann und warum sie halten." Abschnitt 14 Punkt 1 hält fest, dass hier dieselbe Hand Funktion und Proben schreibt.

## 3 Recherche

Die Zahl in eckigen Klammern nennt die Quelle am Ende. Gelesen sind Zusammenfassungen und Auszüge.

### 3.1 Prinzipien für Docs und Spezifikation

| Prinzip | Kern | Was wir nehmen | Was wir anders machen |
| --- | --- | --- | --- |
| Entscheidungen als Akten (ADR) [1][2][3] | eine Entscheidung je Datei mit Kontext, Entscheidung, Folgen und Status; eine umgestoßene Entscheidung bleibt liegen und wird als abgelöst markiert | genau das, für jede Entscheidung über Sprache, Engine, Werkzeug und Vorgehen | unsere Form: Kontext, Entscheidung als Zitat, Gegenposition, Beleg, Folgen; solange sie nicht entschieden ist, trägt sie ausführbaren Code |
| Vorschlag und geltender Stand getrennt (EIP, PEP, RFC) [5] | ein Vorschlag durchläuft Zustände; der geltende Standard steht woanders | die Trennung: Entscheidungen erzählen das Warum, Regeln sagen, was gilt | ein Vorschlag lässt sich vor der Entscheidung gegen alle Beispiele und alle kleinen Programme rechnen |
| Anforderungen als Dateien, rückverfolgbar [6][13] | jede Anforderung einzeln, eindeutig benannt, prüfbar, mit Verweisen nach oben und unten; Doorstop legt je Anforderung eine Datei in die Versionsverwaltung | eine Regel je Datei mit Kennung; Verweis auf ihre Entscheidung; Beispiele als Beleg | die Regel trägt ihren Code selbst |
| Regeln mit Kennung, Tests nennen sie [7] | die Rust-Referenz benennt jeden Satz; Tests des Compilers tragen die Kennung; die Abdeckung steht als Zahl da | Kennungen, die die Tests der Engine später nennen | bei uns hat jede Regel von Anfang an Beispiele; die Rust-Referenz holt das nach |
| Themen statt Dokumente (DITA) [8] | geschrieben wird in Einheiten, die für sich stehen; Karten setzen daraus Dokumente zusammen | Kapitel als Karten, die Regeln einbetten | die Karte ist zugleich die Reihenfolge, in der das Modell lädt |
| Zettelkasten [9] | ein Gedanke je Notiz, Verweise, Strukturnotizen | dasselbe; die Übersichten entstehen aus Eigenschaften | Atomarität ist Richtung, kein Gesetz: Eine Regel ist ein Satz, den man einzeln ändern, belegen und verletzen kann |
| PRD [11] | Zweck, Ziele, Annahmen, Fälle der Benutzung, was nicht dazugehört | ein PRD als lebendes Dokument über dem Ganzen | woran das Produkt gemessen wird, steht als Zusage in der Spezifikation; das Modell prüft sie |
| Spezifikation als Quelle (spec-driven development) [12] | Agenten arbeiten gegen eine bleibende Spezifikation; Änderungen kommen als Deltas | der Gedanke des Deltas: eine Entscheidung im Entwurf trägt ihre Änderung selbst | unsere Spezifikation läuft; die fertigen Skills dieser Werkzeuge bringen einen eigenen Aufbau von Ordnern mit und werden nicht übernommen |
| Vier Arten von Doku (Diátaxis) [10] | Tutorial, Anleitung, Referenz, Erklärung | erst für das Handbuch; die Spezifikation ist Referenz, die Entscheidungen sind Erklärung | jetzt nichts |
| arc42 [4] | Gliederung für Architektur, Abschnitt 9 sind die Entscheidungen | erst mit Blueprint v5 zu prüfen | jetzt nichts |

### 3.2 Obsidian [14][15][16]

- Eigenschaften, Rückverweise, Einbettungen und Tabellen gibt es je Datei. Das ist der Grund, eine Regel in eine Datei zu legen.
- Bases ist seit Version 1.9 (Mai 2025) mitgeliefert: Tabellen über Notizen, gefiltert nach Eigenschaften, als `.base`-Datei oder im Text eingebettet. In einer eingebetteten Tabelle meint `this` die Notiz, in der sie steht; so zeigt eine Entscheidung die Regeln, die auf ihr ruhen.
- Im Beispiel der Hilfe stehen Eigenschaften in `order` und `groupBy` mit `note.` davor (`note.age`), in Filtern ohne. Die Tabellen der ersten Fassung schrieben die Spalten ohne `note.`; das ist korrigiert. Gezeigt hat sie weiterhin noch kein Obsidian.
- Was man in Obsidian ausschließt, wird trotzdem eingelesen; große Ordner mit fremden Dateien machen es langsam. Ordner mit Punkt am Anfang liest es nicht. Deshalb ist der Vault nicht der ganze Ordner des Repos.
- `.obsidian/workspace.json` gehört nicht in git.
- Namen mit Punkt bringen Werkzeuge rund um Obsidian aus dem Tritt, auch ein in Rust geschriebenes. Deshalb haben Kennungen keinen Punkt.

### 3.3 AGENTS.md und Skills

- `AGENTS.md` ist ein offenes Format ohne Schema: eine Markdown-Datei mit Anweisungen für Agenten, die viele Werkzeuge von selbst lesen. Liegen mehrere im Baum, gilt die nächste an der bearbeiteten Datei, und was der Mensch im Gespräch sagt, geht vor [17]. Gepflegt wird das Format von der Agentic AI Foundation unter dem Dach der Linux Foundation [18]. Wie die Werkzeuge mehrere Dateien zusammenführen, ist verschieden; eine Regel kann in einem Werkzeug binden und im anderen übergangen werden, und Dateien in Unterordnern lohnen nur, wo dort wirklich anderes gilt [24].
- Ein Skill ist ein Ordner mit einer Datei `SKILL.md`: oben `name` (höchstens 64 Zeichen, Kleinbuchstaben, Ziffern, Bindestriche, gleich dem Ordnernamen) und `description` (höchstens 1024 Zeichen: was er tut und wann er gebraucht wird), darunter die Anweisung. Geladen wird in drei Schritten: beim Start nur Name und Beschreibung aller Skills, die Anweisung erst, wenn die Aufgabe passt, weitere Dateien erst bei Bedarf. Empfohlen sind weniger als 500 Zeilen je `SKILL.md` [20].
- Claude Code liest `AGENTS.md` seit Version 2.1.277 (18.09.2026) von selbst, aber nur, wenn es im Projekt kein `CLAUDE.md` gibt; gibt es eines, wird `AGENTS.md` übergangen, solange die Einstellung "Project instructions" nicht umgestellt ist [19]. Skills findet Claude Code nur unter `.claude/skills/`, nicht unter `.agents/skills/` (gemessen am 19.09.2026; die Bitte darum ist offen) [21]. Bestätigt und genauer in 3.5, dort aus der Anleitung selbst.
- CodeAlta liest `AGENTS.md`, `CLAUDE.md` und `.github/copilot-instructions.md` und nimmt, wenn in einem Ordner mehrere liegen, die größte. Skills liest es unter `.github/skills`, `.alta/skills` und `.agents/skills`. Agenten können dort auf eine Freigabe warten, bevor sie committen [22].
- Obsidian gibt eigene Skills heraus (`obsidian-markdown`, `obsidian-bases`, `json-canvas`, `obsidian-cli` und weitere), die einem Agenten die Schreibweise von Notizen und Tabellen beibringen [23].

### 3.4 Git und GitHub

- Trunk: ein Hauptzweig und kurze Zweige, die schnell zurückfließen [25]. Für die Größe des Ablaufs zählt, wie viele gleichzeitig schreiben, Menschen wie Agenten.
- Worktrees: ein Arbeitsordner je Zweig über derselben Geschichte. Claude Code legt mit `claude --worktree <name>` einen unter `.claude/worktrees/<name>/` an, auf einem Zweig `worktree-<name>`, und fragt nach, bevor es einen Ordner außerhalb davon betritt; von Hand geht `git worktree add ../<ordner> -b <zweig>` [26]. CodeAlta gibt jeder Sitzung einen Worktree, zeigt Issues und Pull Requests und kann auf deren Ereignisse hin Sitzungen starten [22].
- Wer einen Pull Request geöffnet hat, kann ihn bei GitHub nicht selbst freigeben [27]. Arbeiten die Agenten unter Johannes' Konto, ist er der Autor jedes Pull Requests: mergen kann er, förmlich freigeben nicht.
- Schutzregeln für einen Zweig (nur über Pull Request, nur mit bestandenen Prüfungen, nur mit Freigabe) gibt es in einem privaten Repository mit GitHub Pro, Team oder Enterprise; im Tarif Free nur in öffentlichen [28].
- Obsidian: Die Einstellungen eines Vaults liegen in `.obsidian/`; `workspace.json` darin beschreibt die Fenster eines Rechners und muss nicht ins Repository [14].
- GitHub Actions: `actions/checkout` und `actions/setup-python` stehen bei Version 7 [29].
- Angesehen und für später vorgemerkt, nicht geprobt: Freigaberegeln von Claude Code für GitHub, eine Datei im Repository, die je Pfad Freigaben von Menschen verlangt; ein Push direkt auf den Hauptzweig wird dort nicht geprüft [30].

### 3.5 Claude Code: was die Anleitung sagt

Gelesen am 04.12.2026 in der Anleitung von Anthropic selbst [40]. Damit ist auch belegt, was 3.3 nur aus zweiter Hand hatte.

- `AGENTS.md` liest Claude Code ab Version 2.1.277 von selbst, aber nur, wenn weder im Arbeitsordner noch in einem Ordner darüber ein `CLAUDE.md`, `.claude/CLAUDE.md` oder `CLAUDE.local.md` liegt. Liegt eines dort, liest es nur das. Ein `CLAUDE.md` mit der Zeile `@AGENTS.md` bindet die Datei in jedem Fall ein und führt nie dazu, dass sie doppelt gelesen wird. Unter `.agents/` liest Claude Code nichts. Ob die Datei gelesen wurde, zeigt `/memory` [32].
- Skills sucht es im Projekt unter `.claude/skills/<name>/SKILL.md`, für die Person unter `~/.claude/skills/` und in Plugins. In einem Worktree, der kein eigenes `.claude/skills` hat, liest es die des Hauptordners (ab 2.1.277). `SKILL.md` soll unter 500 Zeilen bleiben; Beschreibungen werden in der Liste nach 1 536 Zeichen abgeschnitten. Ob die Kopfzeilen lesbar sind, prüft `claude plugin validate .claude/skills` [33].
- Rollen heißen dort Subagenten: eine Datei je Rolle unter `.claude/agents/`, oben unter anderem `model` (`sonnet`, `opus`, `haiku`, `fable` oder `inherit`), `skills` (werden beim Start ganz geladen), `isolation: worktree` (ein eigener Worktree, vom Hauptzweig der Gegenstelle aus) und `tools`. Ohne `model` läuft ein Subagent auf dem Modell der Sitzung, die ihn startet; beim Start kann die Sitzung ein anderes nennen. Ein Subagent bekommt dieselben Anweisungsdateien wie die Sitzung, auch `AGENTS.md` [34].
- Modelle: Die Kürzel `fable`, `opus`, `sonnet` und `haiku` folgen der jeweils neuesten Fassung. `opusplan` plant mit Opus und führt mit Sonnet aus; ein solches Kürzel mit Fable gibt es nicht. Fable ist in keinem Tarif die Voreinstellung und kann je nach Tarif über Guthaben statt über das Kontingent abgerechnet werden [35].
- Ein Berater (`/advisor`, als Versuch gekennzeichnet): Die Sitzung läuft auf dem kleineren Modell und fragt an Entscheidungspunkten ein stärkeres, etwa Sonnet mit Fable als Berater [36].
- Mehrere zugleich: Subagenten in einer Sitzung; eine Übersicht über Sitzungen im Hintergrund (`claude agents`, Vorschau); Gruppen von Sitzungen mit einer Leitung (Versuch, ab Werk aus); Sitzungen in der Cloud. Mehrere Sitzungen oder Subagenten zugleich vervielfachen den Verbrauch [37].
- Worktrees: `claude --worktree <name>` legt einen unter `.claude/worktrees/<name>/` an, vom Hauptzweig der Gegenstelle aus; ohne Gegenstelle vom Stand im Ordner. Einer so gestarteten Sitzung weist Claude Code Änderungen am Hauptordner ab, soweit sie über seine Dateiwerkzeuge oder über git gehen; ein Shell-Befehl, der dorthin kopiert, ist davon nicht erfasst. Liegt `.claude` selbst hinter einer Verknüpfung, legt es keinen Worktree an [26].
- Berechtigungen: `.claude/settings.json` nennt Befehle, die ohne Rückfrage laufen (`allow`), die immer nachfragen (`ask`) und die nie laufen (`deny`); `deny` geht vor. Eine Regel trifft die übliche Schreibweise eines Befehls, nicht jede (`git -C . push` entgeht `Bash(git push *)`); die Anleitung nennt das ausdrücklich keine Sicherheitsgrenze [38].
- Bei GitHub: Als GitHub Action macht Claude Code aus einem Issue einen Pull Request und tritt dabei als die GitHub-App von Claude auf, nicht unter dem Konto des Menschen. Die Skills des Repositorys stehen dort zur Verfügung, wenn sie unter `.claude/skills/` eingecheckt sind [39].
- Die Skills von Obsidian (`obsidian-markdown`, `obsidian-bases`, `json-canvas`, `obsidian-cli`, `obsidian-headless`, `defuddle`, `knap`) kommen für Claude Code als Plugin: `claude plugin marketplace add obsidianmd/obsidian-skills`, dann `claude plugin install obsidian@obsidian-skills` [23]. Im Projekt installierte Plugins gelten auch in dessen Worktrees [26].

## 4 Der Aufbau (vorgelegt)

### 4.1 Der Grundsatz

Was etwas über Fuga oder Fugator sagt, steht im Vault. Was die Spezifikation nur laufen lässt und prüft, liegt daneben und sagt nichts über Fuga. Die Probe darauf: Schriebe man alles unter `model/` neu, bliebe die Spezifikation dieselbe.

Das Modell hat damit zwei Hälften. Sein Text ist das Python in den Notizen unter `docs/spec/`; seine Maschine ist `model/`.

### 4.2 Schichten

| Schicht | Frage | Ordner | Lebt wie |
| --- | --- | --- | --- |
| Produkt | wozu | `docs/product/` | PRD als lebendes Dokument; später die Szenarien, je eine Notiz |
| Entscheidungen | warum so | `docs/decisions/` | eine Datei je Entscheidung; nach der Entscheidung versiegelt |
| Spezifikation | was gilt | `docs/spec/` | eine Datei je Regel, Frage, Zusage und Annahme, lebend; Kapitel als Karten; ausführbar |
| Maschine | läuft es, hält es | `model/` | Werkzeug, Treiber, Gegenproben; kein Satz über Fuga |
| Agenten | wie gearbeitet wird | `AGENTS.md`, `.claude/skills/`, `.claude/agents/` | englisch; vom Werkzeug mitgeprüft |
| Engine | wie gebaut | später | Tests nennen die Kennung der Regel |

Verwiesen wird in eine Richtung: Eine Regel nennt ihre Entscheidungen, eine Zusage ihre Annahmen, ein Kapitel bettet seine Notizen ein, ein Test nennt seine Regel. Die Gegenrichtung wird nicht geschrieben, sondern abgefragt.

### 4.3 Ordner

```
fugator/
  AGENTS.md                wie Agenten hier arbeiten
  README.md
  CLAUDE.md                eine Zeile, die AGENTS.md einbindet
  .claude/skills/          Abläufe, einer je Ordner: write-rule, open-question, …
  .claude/agents/          welches Modell in Claude Code welche Rolle spielt
  .claude/settings.json    was in Claude Code ohne Rückfrage läuft und was nie
  docs/                    der Vault
    index.md               Einstieg
    conventions.md         wo was hingehört, was geprüft wird
    product/               PRD.md, später die Szenarien
    decisions/             ADR-0002.md …
    spec/
      30-names.md          Kapitel: Prosa, Gerüst, Einbettungen
      30-names/            LET-01.md … CYCLE-02.md, dazu die Fragen des Kapitels
      80-guarantees/       ZS-10.md, AN-01.md, AN-02.md
    glossary/              ein Begriff je Datei
    brainstorming/         wie bisher
    research/
    _views/                Tabellen (.base)
    _templates/
  model/
    spec.py                laden, prüfen, berichten
    mutation.py            Gegenprobe der Beispiele
    selftest.py            Gegenprobe des Werkzeugs
    drivers/small.py       alle kleinen Programme
```

### 4.4 Wo gehört was hin

| Was | Wohin | Als |
| --- | --- | --- |
| ein Satz, der in Fuga gilt | `docs/spec/<chapter>/` | `rule` mit Beispielen und Code |
| ein Satz, den der Code brauchte und den keine Entscheidung sagt | `docs/spec/<chapter>/` | `rule` mit `status: interpretation` |
| etwas, das der Text nicht sagt | `docs/spec/<chapter>/` | `question`; im Code `open_question` |
| ein Teil der Sprache, den das Modell noch nicht enthält | im Kapitel | Kasten `[!missing]`; im Code `not_modelled` |
| ein Satz über alle Programme oder alle Abläufe | `docs/spec/80-guarantees/` | `guarantee` mit einer Funktion |
| ein Satz über die Welt außerhalb der Regeln | `docs/spec/80-guarantees/` | `assumption` |
| ein Vorschlag oder eine Entscheidung | `docs/decisions/` | `decision` |
| Zweck, Nutzer, Ziele, Nicht-Ziele, Szenarien | `docs/product/` | `page` |
| ein Wort und sein Name im Code | `docs/glossary/` | `term` |
| ein Beispiel für eine Regel | in ihrer Notiz | Block `fuga` oder `pycon` |
| Code, der den Regeln zuträgt | im Kapitel | Block `python` (Gerüst) |
| eine Prüfung über viele Programme oder Abläufe | `model/drivers/` | Python |
| laden, prüfen, berichten | `model/` | Python |
| Gedanken, die noch kein Vorschlag sind | `docs/brainstorming/` | frei; dort steht nie eine Entscheidung |
| wie Agenten arbeiten | `AGENTS.md`, `.claude/skills/` | englisch |
| welches Modell welche Rolle spielt | `.claude/agents/` | englisch; nie in einem Skill, einem Auftrag oder einer Notiz |

Noch ohne Ordner: der Korpus, Blueprint v5 und das Handbuch. Für den Korpus liegt ein Gedanke vor, der nicht geprobt ist: ein Programm je Notiz unter `docs/corpus/`, mit seiner Erwartung an der Kopfzeile wie bei den Beispielen; dann liest Johannes die Programme in Obsidian, und dasselbe Werkzeug lässt sie laufen. Gehört eine Frage zu einem Teil der Sprache, der noch kein Kapitel hat, entsteht das Kapitel als Karte mit einem Kasten für das, was fehlt.

### 4.5 Notizen

Die Art einer Notiz steht in der Eigenschaft `type`, ihr Stand in `status`, der Dateiname ist die Kennung.

| `type` | Name | `status` | Pflicht |
| --- | --- | --- | --- |
| `rule` | `LET-02` | `proposed`, `decided`, `interpretation`, `dropped` | Wortlaut als Zitat; `source` oder `decisions`; Beispiele; Code oder `implementation` |
| `question` | `NR-14` | `open`, `answered` | die Frage; das Modell bleibt dort stehen |
| `guarantee` | `ZS-10` | `proposed`, `decided` | `assumptions`, `grade`, eine Funktion, und ein Treiber, der ihr Fälle vorlegt |
| `assumption` | `AN-02` | `proposed`, `decided` | der Satz |
| `chapter` | `30-names` | `draft`, `accepted` | `needs`; bettet jede seiner Notizen genau einmal ein |
| `decision` | `ADR-0002` | `draft`, `proposed`, `decided`, `rejected`, `superseded` | `date`, `area`; Kontext, die Sätze als Zitat, Gegenposition, Folgen; entschieden: `seal` |
| `term` | das Wort | | `in_code` |
| `page` | | | Einstieg, PRD, Vereinbarungen |

Eine Auslegung ist eine Regel mit `status: interpretation`: Der Code brauchte sie, in einer Entscheidung steht sie nicht. Mit der Entscheidung wechselt nur die Eigenschaft.

Neu in der dritten Fassung: Eine Regel ist `proposed`, wenn ihr Wortlaut in entschiedenem Text steht, Johannes die Notiz aber noch nicht gesehen hat, also den Zuschnitt des Satzes und die Beispiele. `decided` wird sie erst mit seinem Wort. Der Grund steht in Punkt 3 von Abschnitt 8: Entschieden werden der Satz und seine Beispiele, und die Beispiele eines umgezogenen Satzes hat bisher nur gesehen, wer sie schrieb. In der Probe trugen diese Regeln bis zur zweiten Fassung `decided`; jetzt tragen alle 16 Regeln, die keine Auslegung sind, und die Zusage `ZS-10` den Stand `proposed`. Was daraus für die Arbeit folgt, steht in 10.6.

Auf eine Entscheidung wartet alles, dessen `status` `proposed`, `interpretation` oder `open` ist. Das ist eine Regel für alle Arten von Notiz; die Tabelle in Obsidian und der Befehl `queue` zeigen dieselbe Liste.

### 4.6 Kapitel, Gerüst, Regel

Ein Kapitel ist eine Karte: Prosa, der Code des Gerüsts und, in Lesereihenfolge, `![[LET-02]]`. Das Werkzeug lädt ein Kapitel, indem es seinen Code und den Code der eingebetteten Notizen in dieser Reihenfolge ausführt, jede Datei unter ihrem Namen und mit ihren Zeilennummern.

Code steht an zwei Orten. In der Notiz einer Regel steht, was diese Regel tut. Im Kapitel steht Gerüst: Code, der den Regeln zuträgt (lesen, sammeln, eintragen). Was das Gerüst tut, muss eine Regel sagen: Jede seiner Zeilen wird vom Beispiel einer Notiz erreicht, und jede Änderung an ihm bemerkt ein Beispiel. In der Probe standen die sechs Operatoren, mit denen die Beispiele rechnen, in der Notiz der Frage `NR-15`; sie sind Gerüst und stehen jetzt im Kapitel.

In einer Notiz steht erst der Satz, dann stehen die Beispiele, zuletzt unter "Modell" der Code. So liest Johannes, was er entscheidet, ohne durch den Code zu müssen, und die Reihenfolge ist auch die der Arbeit (Abschnitt 5.4).

### 4.7 Drei Arten von Prüfung

| Art | Wo | Was sie zeigt |
| --- | --- | --- |
| Beispiel | im Block der Notiz | Diese Regel hält an diesem Fall. Das Beispiel wird mit dem Satz entschieden |
| Treiber | `model/drivers/` | Prüfer, Modell und Zusagen halten an allen kleinen Programmen oder Abläufen (Grad 2) |
| Gegenprobe | `model/mutation.py`, `model/selftest.py` | Die Beispiele sind scharf genug, und das Werkzeug meldet, was es melden soll |

Damit hat jede Prüfung ihren Ort: Was eine Regel festhält, steht bei der Regel. Was über viele Fälle geht, ist ein Treiber. Was die Prüfungen prüft, ist eine Gegenprobe. Der Automat für die Zustellung zwischen zwei Islands (`formal.md` 12) wird danach ein Kapitel mit seinen Regeln und ein Treiber, der die Abläufe durchgeht.

Neu in der dritten Fassung: Welche kleinen Programme es gibt, sagt nicht mehr der Treiber, sondern das Kapitel. Es trägt einen Block `small` mit Mustern, eines je Zeile, `{}` für einen Ausdruck, etwa `(if {} {} {})`. Der Treiber baut aus den Mustern aller Kapitel jedes Programm bis 6 Knoten. Eine neue Form braucht so keine Änderung unter `model/`; damit gilt der Grundsatz aus 4.1 auch für die Menge der geprüften Programme. Nach dem Umbau sind es dieselben Programme und dieselben Urteile.

Die Gegenprobe des Werkzeugs war bisher ein Skript für einen Tag. Sie ist jetzt ein Teil der Maschine: `selftest.py` baut in eine Kopie des Ordners je einen Mangel ein und sieht nach, ob `check` ihn meldet. Die Mängel sucht es sich aus dem, was der Vault gerade enthält (die erste Regel mit Meldung, die erste versiegelte Entscheidung), damit es mit der Spezifikation mitwächst.

### 4.8 Der Weg einer Entscheidung

1. Eine Frage (`NR-11`, `open`): Das Modell bleibt dort stehen.
2. Ein Entwurf (`ADR-0005`, `draft`): Kontext mit dem Wortlaut der bisherigen Dateien, die vorgeschlagenen Sätze als Zitat, die Beispiele, die Gegenposition, die Zusagen, die er treffen kann, und der geänderte Code. `check --with ADR-0005` zeigt, was er ändert; `run … --with ADR-0005` zeigt es an einem einzelnen Programm.
3. Vorgelegt (`proposed`): Er steht in der Liste dessen, was wartet.
4. Entschieden: Johannes sagt es im Gespräch; seine Worte stehen mit Datum in der Notiz. Der Code zieht in die Regeln, die Regeln nennen die Entscheidung, die Frage wird `answered`. Zuletzt bekommt die Entscheidung ihr Siegel. Mit git ist sein Merge dieser Änderung die Entscheidung (10.7). Geändert gegenüber der zweiten Fassung: Dass er den Stand in Obsidian selbst umstellt, entfällt. Dabei blieben Code, Verweise und Siegel zurück, und die Änderung liefe an der Einstufung vorbei.
5. Später anders: Ändert eine neue Entscheidung nur einen Teil einer früheren, bleibt die frühere `decided`; welche ihrer Sätze noch gelten, zeigen die Regeln, die sie nennen. Erst wenn keine Regel sie mehr nennt, wird sie `superseded`. So war es bisher schon: E5 fasst Regel 1 von E1 neu und löst E1 nicht als Ganzes ab.

Das Siegel ist eine Prüfsumme über den Text der Entscheidung, abgelegt in der Eigenschaft `seal`. Jeder Lauf rechnet nach und meldet, wenn der Text einer entschiedenen Entscheidung geändert wurde. Damit ist "nach der Entscheidung unverändert" kein Vorsatz mehr, sondern geprüft, auch ohne git. Es schützt vor dem Versehen, nicht vor Absicht: Wer den Text ändert und neu versiegelt, hat es sichtbar getan.

### 4.9 Übersichten

Tabellen aus Eigenschaften: alle Entscheidungen, alle Regeln, die Zusagen, und was auf Johannes wartet. Von Hand geführt werden nur Karten mit Reihenfolge: Kapitel, PRD, Einstieg. Außerhalb von Obsidian gibt das Werkzeug dieselben Listen aus (`register`, `queue`).

### 4.10 Übergang

`brainstorming/` bleibt, wie es ist, auch mit seinen deutschen Namen. Ein Satz zieht aus `kern.md` in eine Regel; seine alte Entscheidung (E, W, K, B, die Schritte der Gruppen) bekommt dabei ihre Datei mit dem Wortlaut von damals und der früheren Kennung unter `formerly`. Neue Entscheidungen entstehen gleich als Datei. `kern.md` wird abschnittsweise abgelöst.

### 4.11 Namen englisch, Sätze deutsch

Entschieden ist: keine deutschen Ordnernamen. Vorgelegt ist die Verallgemeinerung: Englisch ist, was ein Werkzeug oder ein Agent als Namen benutzt, also Ordner, Dateien der Struktur (`index.md`, `30-names.md`, `queue.base`), Eigenschaften und ihre Werte (`status: proposed`), Angaben an Blöcken (`finding=`, `value=`, `clean`), Code und die Meldungen des Werkzeugs. Deutsch ist, was über Fuga spricht: Titel, Wortlaut, Erläuterung und die Begriffe im Glossar (die Datei eines Begriffs heißt wie der Begriff: `Befund.md`).

Der Grund für die Verallgemeinerung: Eigenschaften und Werte stehen im Werkzeug, in den Tabellen und in den Skills als Namen. Zwei Sprachen für Namen im selben Ordner sind eine Quelle von Fehlern, und für `proposed`, `superseded` und `rejected` gibt es die Übung der ADRs.

Offen dabei:

- Die Kennungen `ZS`, `AN`, `NR` und die Codes der Meldungen aus den alten Dateien (`E-KAUSAL-01`, `E-ZUSTAND-02`, `E-REIN-05`, `W-HINWEIS-02`) sind in der Probe geblieben. Die Codes stehen später im Code der Engine und in jeder Meldung. Was die Probe selbst neu benannt hat, ist englisch: die Regeln `READ-01` bis `READ-03` und `CYCLE-01`, `CYCLE-02` (in der ersten Fassung `LESEN`, `KREIS`) und die Meldung `E-READ-01`.
- Die Texte der Befunde im Modell sind deutsch ("Name 'a' wird im selben let zweimal gebunden"). In welcher Sprache Fugator meldet, ist nicht entschieden.
- Im Code heißt die Zusage `guarantee`, nicht mehr `promise`: `promise` heißt in der Programmierung schon etwas anderes (ein Wert, der später kommt), und Fuga hat Zustellung zwischen Islands.

## 5 Agenten: AGENTS.md und Skills (vorgelegt)

### 5.1 Wozu

Die Arbeitsweise dieser Sitzung steht bisher im Gedächtnis eines Chats und verstreut in den Arbeitsdateien: einzeln vorlegen, erst nach Bestätigung eintragen, wörtlich zitieren, nicht raten, Beispiele zu jedem Satzteil. Zieht die Arbeit in den Ordner und zu Claude Code oder CodeAlta, muss der Ordner sie selbst tragen. Dafür gibt es zwei Orte: `AGENTS.md` wird bei jeder Sitzung geladen und muss deshalb kurz sein; ein Skill wird geladen, wenn sein Ablauf ansteht.

### 5.2 Wer hält was

Der Grundsatz: Was sich prüfen lässt, prüft das Werkzeug. In `AGENTS.md` steht, was sich nicht prüfen lässt, und wie man das Werkzeug liest. Eine Anweisung kann übergangen werden, eine Prüfung nicht.

| Was | Gehalten von |
| --- | --- |
| jede Regel hat Wortlaut, Herkunft, Beispiele, Code; zu jeder Meldung ein Beispiel, das sie auslöst, und eines ohne Befund | Prüfung (`check`) |
| entschiedener Wortlaut steht wörtlich in seiner Quelle | Prüfung |
| der Text einer entschiedenen Entscheidung ändert sich nicht | Prüfung (Siegel) |
| kein "nicht bestimmt" ohne Frage oder Kasten | Prüfung |
| jede Zeile des Modells wird erreicht; jede Änderung daran bemerkt ein Beispiel | Prüfung (`check`, `mutation.py`) |
| jeder Skill steht in `AGENTS.md`; jeder dort genannte Pfad und Befehl existiert; jeder Ordner steht in der Karte | Prüfung |
| `CLAUDE.md` mit eigenem Text oder ohne die Zeile, die `AGENTS.md` einbindet; eine Rollendatei mit unbekanntem Modell oder mit einem Skill, den es nicht gibt; eine zweite, abweichende Kopie der Skills | Prüfung |
| Johannes entscheidet; kein Agent setzt `decided` ohne sein Wort | `AGENTS.md`; mit git dazu Prüfung: `risk` stuft jede Änderung, die einen solchen Stand vergibt, als Klasse C ein (10.5) |
| Wortlaut oder Beispiel einer entschiedenen Regel wird geändert | mit git Prüfung (`risk`, Klasse C) |
| eine Notiz, eine Kennung oder eine Arbeitsdatei verschwindet | mit git Prüfung (`risk` hält die Änderung an) |
| kein Agent merged Klasse B oder C | `AGENTS.md`; eine Prüfung erst mit Schutzregeln bei GitHub (10.8) |
| vage Zustimmung entscheidet keinen einzelnen Punkt | `AGENTS.md` |
| schweigt der Text, wird nicht gewählt, sondern gefragt | `AGENTS.md`, Skill `open-question` |
| erst Satz und Beispiele, dann Code; kein Beispiel wird geändert, nur damit eine Prüfung hält | `AGENTS.md`, Skill `write-rule` |
| Entscheidungen einzeln vorlegen; Verfeinerungen ausdrücklich nennen | `AGENTS.md`, Skills |
| das Werkzeug wird nicht geändert, damit eine Prüfung hält; jede neue Prüfung bringt einen Mangel für die Gegenprobe mit | `AGENTS.md`; fehlt eine Prüfung, meldet `selftest.py` den Mangel als übersehen |

Die Karte in `AGENTS.md` (wo gehört was hin) ist dieselbe wie in 4.4. Das Werkzeug schlägt fehl, wenn im Ordner oder im Vault ein Ordner entsteht, den sie nicht nennt.

### 5.3 Die Skills der Probe

| Skill | Wann |
| --- | --- |
| `check-model` | am Anfang einer Sitzung, vor jedem "fertig", bei jeder Zeile, die nicht `ok` ist; sagt zu jeder Art von Meldung, was zu tun ist |
| `write-rule` | eine Regel schreiben oder ändern: Satz, Beispiele, Code, in dieser Reihenfolge |
| `open-question` | der Text schweigt: Frage als Notiz, das Modell bleibt dort stehen, zwei Beispiele halten die Grenze fest |
| `propose-decision` | eine Entscheidung vorbereiten: Wortlaut der bisherigen Dateien, Sätze, Beispiele, Gegenposition, Zusagen, Lauf mit `--with`, Durchspielen am Korpus |
| `challenge` | "durchdenke das nochmal": erst vorhersagen, was der Satz verlangt, dann laufen lassen; Widersprüche zu entschiedenem Text; am besten von einem Agenten, der den Vorschlag nicht geschrieben hat |
| `record-decision` | nach Johannes' Entscheidung: seine Worte, Umzug in die Regeln, Verweise, Siegel, Bericht mit den Verfeinerungen |
| `extend-model` | eine neue Form oder ein neues Kapitel: Gerüst, Verzeichnisse, Kästen, Zusagen, Muster für die kleinen Programme, Treiber |
| `work-on-issue` | jede Arbeit, die das Repository ändert: Auftrag nehmen, Worktree, Zweig, Prüfungen, Klasse, Pull Request, den Stand von `main` holen (Abschnitt 10) |
| `plan-work` | neu: planen. Aus `gaps`, `queue` und den offenen Issues Aufträge schneiden, Kennungen und Gewicht vergeben, nach Johannes' Bestätigung anlegen und verteilen (11.3) |
| `review-change` | neu: prüfen. Die Prüfungen selbst laufen lassen, je Satz erst vorhersagen und dann lesen, Einwände melden, nie freigeben (11.3) |

Nicht selbst geschrieben: die Skills von Obsidian für die Schreibweise von Notizen und Tabellen [23]. Seit der fünften Fassung liegen `obsidian-markdown` und `obsidian-bases` als unveränderte Kopie mit im Repository (Johannes, 04.12.2026; 12.1); bis zur vierten Fassung sollten sie als Plugin installiert werden. Einen eigenen Skill für Obsidian gibt es nicht, und es braucht keinen (11.3).

Die Skills schreiben fest, was `formal.md` vorschlägt: je Satzteil ein Fall und seine Reparatur und ein Gutfall (`write-rule`); die Liste der Antworten, die das Modell selbst geben musste, als wichtigster Teil des Berichts (`check-model`, Befehl `queue`); jeder Vorschlag nennt die Zusagen, die er treffen kann (`propose-decision`).

### 5.4 Was das zum Belegen beiträgt, und was nicht

Belegt wird durch das Modell, nicht durch Agenten. Die Kette, an der ein Satz hängt:

| Glied | Was es hält |
| --- | --- |
| Johannes' Satz in der Entscheidung | das Siegel: seit der Entscheidung unverändert |
| der Wortlaut der Regel | steht wörtlich in der Entscheidung oder, im Übergang, in der alten Datei |
| die Beispiele der Regel | jedes hält |
| der Code der Regel und das Gerüst | jede Zeile wird erreicht; jede einzelne Änderung bemerkt ein Beispiel |
| die Zusagen | jede an allen kleinen Programmen, mit ihren Annahmen (Grad 2) |
| das Werkzeug selbst | meldet jeden eingebauten Mangel |

Was die Kette nicht hält:

1. Ob Beispiele und Code den Satz richtig lesen. Schreibt dieselbe Hand beides, kann sie sich in beidem gleich irren (in dieser Sitzung waren zwei Erwartungen in eigenen Beispielen falsch; der Lauf hat sie gezeigt, weil der Code es anders las). Dagegen stehen: die Beispiele entstehen aus dem Satz, bevor es Code gibt; Johannes entscheidet die Beispiele mit; `challenge` lässt eine zweite Hand vorhersagen und dann laufen. Getrennte Hände im Sinn von KR18 sind das nicht ganz: Satz, Beispiele und Code stehen in einer Notiz, und wer die Beispiele schreibt, kann den Code sehen, sobald es ihn gibt.
2. Dass ein entschiedenes Beispiel später nicht still geändert wird. Ohne git prüft das nichts. Mit git stuft `risk` ein geändertes oder entferntes Beispiel einer entschiedenen Regel als Klasse C ein (10.5).
3. Klein gegen alle (AN8) und Modell gegen Engine (Konformität), wie in `formal.md` Abschnitt 2.

Was Agenten und Skills dazu tun: Sie machen aus der Methode eine Routine, die auch eine Sitzung ohne Gedächtnis einhält; sie schaffen Menge (Beispiele, die 110 Sätze aus `kern.md`, kleine Programme); sie stellen eine zweite Hand; und sie übergeben sauber, weil alles, was wartet, in einer Liste steht. Was sie nicht tun: Sie beweisen nichts, und eine Anweisung, die sich nicht prüfen lässt, bleibt eine Bitte.

### 5.5 Die Werkzeuge

- Geändert in der vierten Fassung: Claude Code kommt zuerst, also liegen die Dateien dort, wo es sucht. `CLAUDE.md` ist eine Zeile, die `AGENTS.md` einbindet; die Skills liegen unter `.claude/skills/`. Beide bleiben in offenen Formaten und ohne Inhalt für nur ein Werkzeug (11.2).
- Bis zur dritten Fassung stand hier das Umgekehrte: kein `CLAUDE.md`, die Skills unter `.agents/skills/` und `.claude/skills` als Verknüpfung je Rechner. Das trägt nicht: `AGENTS.md` allein wird übergangen, sobald irgendwo über dem Ordner ein `CLAUDE.md` liegt, und die Verknüpfung fehlt in jeder frischen Kopie.
- Ein Werkzeug, das die Skills woanders sucht (CodeAlta unter `.agents/skills`), bekommt die Verknüpfung, unter Windows als Junction: `mklink /J .agents\skills .claude\skills`. Nicht geprobt.
- Der Vergleich von CodeAlta mit Claude Code in Phase 0 bekommt damit eine Aufgabe mit hartem Urteil: dieselbe Aufgabe in beiden (eine Regel nach `write-rule`), und es urteilen `check` und `mutation.py`.
- Der Entwurf 0.1 von `AGENTS.md` bleibt für die Zeit mit Code: Klassen A und B, Tests, Pull Requests, Lizenzen. Die Fassung der Probe (Entwurf 0.2) ist der Teil davon, der jetzt schon gilt, und zitiert statt `§n.m` die Kennungen der Regeln. Seit der dritten Fassung hat sie einen Abschnitt Git mit sechs Regeln (19 bis 24).

## 6 Die Probe

Der Ausschnitt vom Vormittag (`let`, `if`, `prev`, ganze Zahlen; `formal.md` 15.5), umgebaut auf diesen Aufbau: 8 Kapitel, 22 Regeln (davon 6 Auslegungen), 3 Fragen, 1 Zusage, 2 Annahmen, 8 Entscheidungen (3 entschieden und versiegelt, 4 vorgelegt, 1 Entwurf als Beispiel), 1 Begriff, 3 Seiten, zusammen 48 Notizen; dazu 4 Tabellen, 3 Vorlagen, `AGENTS.md`, `CLAUDE.md`, unter `.claude/` 12 Skills (10 eigene, 2 von Obsidian), 2 Rollendateien und die Berechtigungen, unter `model/` das Werkzeug, die beiden Gegenproben und ein Treiber, und unter `.github/` die Prüfungen, sechs Formulare für Issues und die Vorlage für Pull Requests. Das Modell ist dasselbe: 484 Zeilen Python, 94 Beispiele.

- `check` ist in Ordnung: alle 94 Beispiele halten, jede Zeile des Modells wird erreicht, 19 von 19 Sätzen, die eine Quelle nennen, stehen dort wörtlich, 3 von 3 Siegeln stimmen, jeder Verweis hat ein Ziel, `AGENTS.md`, `CLAUDE.md`, die 12 Skills und die 2 Rollendateien stimmen mit dem Ordner überein, und jede Datei der beiden übernommenen Skills hat die Prüfsumme, die für sie vermerkt ist. Dauer rund 6 Sekunden mit dem Treiber.
- Der Treiber: 72 032 verschiedene Programme bis 6 Knoten, je 4 Ticks; 15 700 mit Fehler, 3 036 bestimmt, 53 296 nicht bestimmt (Bibliothek 46 413, Signaturen 3 819, `NR-15` 2 248, `NR-11` 816). `ZS-10` hält in allen 12 144 Fällen.
- Berichtigung: Die zweite Fassung und `formal.md` nannten 79 024 Programme (16 588 mit Fehler, 3 242 bestimmt, 59 194 nicht bestimmt; `ZS-10` in 12 968 Fällen). Darin waren 6 992 Programme doppelt gezählt, weil `(prev x e)` aus zwei Mustern entsteht. Aufgefallen ist es, als `risk` die Urteile je Programm verglich. Kein Urteil war falsch, nur die Zählung; `formal.md` ist berichtigt.
- Mutationsprobe: 311 Änderungen in 25 Notizen, 0 unbemerkt.
- Gegenprobe des Werkzeugs (`selftest.py`): 53 absichtliche Mängel, alle gemeldet, und die unveränderte Kopie bleibt ohne Meldung. Dazu 22 Änderungen, deren Klasse `risk` berechnen muss, alle richtig eingestuft (10.5). Dauer rund 30 Sekunden.
- Was auf Johannes wartet (`queue`): 32 Einträge. 16 Regeln und 1 Zusage mit `proposed`, 6 Auslegungen, 3 offene Fragen, 2 Annahmen, 4 vorgelegte Entscheidungen.
- Was fehlt (`gaps`): 97 von 110 nummerierten Sätzen aus `kern.md` haben noch keine Regel; 6 Teile der Sprache lässt das Modell aus (Bibliothek, Signaturen, Werte, Funktionen, Effekte, Rewrites); 12 von 16 Regeln ruhen auf einer alten Datei statt auf einer Entscheidung im Vault; 8 von 8 Kapiteln sind nicht abgenommen.
- Ein Entwurf als Notiz (`ADR-0005`, nur zur Probe, nicht vorgelegt): Mit ihm kippen 2 Beispiele, und von den 72 032 kleinen Programmen sind 3 412 statt 3 036 bestimmt.
- `python model/spec.py run "(let [n (+ (prev n 0) 1)] n)" --ticks 5` gibt `values 1, 2, 3, 4, 5`; so fragt man Prüfer und Modell nach einem einzelnen Programm.
- Der Ablauf mit git ist in einem Wegwerf-Repository im Arbeitsbereich des Chats durchgespielt, nicht in Johannes' Ordner (10.10).
- Claude Code selbst (Version 2.1.336, im Arbeitsbereich des Chats): `claude plugin validate .claude` nimmt die Skills an, auch die beiden von Obsidian. Die Gegenprobe zeigt, wie weit das trägt: Eine unlesbare Kopfzeile in einem Skill meldet der Befehl; Unsinn in einer Rollendatei (ein Modell, das es nicht gibt, unbekannte Werte) meldet er nicht. In einer Sitzung von Claude Code ist nichts geprobt.
- Gelaufen unter Python 3.11, 3.12 und 3.13; die Syntax ist gegen 3.10 geprüft. Auf Johannes' Rechner ist nichts gelaufen.
- Nicht geprüft: wie Obsidian die Notizen, die Einbettungen und die Tabellen zeigt. Nicht erprobt: die Skills. Erprobt ist ein Skill, wenn ein Agent ohne Vorwissen mit ihm eine Aufgabe löst und `check` danach in Ordnung ist; im Chat ließ sich das nicht tun. Nie gelaufen: alles, was GitHub braucht (10.10).

Beim Schreiben der ersten Entscheidung aufgefallen (schon in der ersten Fassung): E5 schreibt in `befunde.md` `(prev e init)`, `kern.md` 4.1 Nummer 1 `(prev e start)`. `kern.md` sagt über sich, bei Abweichung gelte `befunde.md`. Die Regel der Probe zitiert `kern.md`.

## 7 Grenzen

- Mehr Dateien: 48 Notizen für den Ausschnitt; für den ganzen Kern grob einige hundert Regeln und einige Dutzend Entscheidungen.
- Eine Regel ist für sich nicht lauffähig; sie braucht ihr Kapitel.
- Das Paket läuft nur, wenn `docs/brainstorming/` daneben liegt: Die Prüfung des Wortlauts liest dort, und `AGENTS.md` nennt Pfade darin.
- Die alten Entscheidungen in Dateien zu bringen ist Arbeit. Sie fällt an, wenn die Regeln umziehen, nicht vorher.
- Solange `kern.md` Quelle des Wortlauts ist, steht ein Satz an zwei Orten; die Prüfung des Wortlauts hält sie zusammen.
- Die Tabellen gibt es nur in Obsidian ab Version 1.9.
- Der Name `model/` für die Maschine kann irreführen, weil der Text des Modells in den Notizen steht. `AGENTS.md` sagt es im zweiten Absatz der Karte. Gegenvorschlag wäre `tools/`; das sagt weniger, und dort sammelt sich später alles.
- Die Formate der Notizen stehen an zwei Orten: in `conventions.md` für Menschen und im Werkzeug. Geprüft wird nur, dass die Seite jede Art, jeden Stand und jede verlangte Eigenschaft nennt.
- Das Glossar hat erst einen Begriff. Die Wortregeln dieser Sitzung stehen verstreut in den Arbeitsdateien; ein Agent, der deutschen Text schreibt, kennt sie erst, wenn sie als Begriffe im Glossar stehen.

Neu in der dritten Fassung, zum Ablauf mit git:

- Die Prüfungen bei GitHub, die Formulare für Issues und das Etikett am Pull Request sind geschrieben und nie gelaufen.
- `risk` vergleicht Urteile an den kleinen Programmen (bis 6 Knoten, 4 Ticks) und an den Beispielen. Eine Änderung am Code, die erst größere Programme anders beurteilt, bleibt Klasse A. Das ist dieselbe Grenze wie klein gegen alle (AN8).
- Die Menge der kleinen Programme wächst schnell: Ein weiteres Blatt (`2`) macht aus 72 032 Programmen 138 950. Mit jeder neuen Form muss die Größe sinken oder die Auswahl enger werden, sonst dauern `check` und `risk` zu lang.
- Zwei Änderungen, die einzeln halten, können zusammen brechen. Das zeigt erst der Lauf auf `main`; ohne Schutzregeln verlangt nichts, dass ein Zweig vor dem Merge auf dem Stand von `main` ist.
- Dass kein Agent Klasse B oder C merged und niemand eine Änderung teilt, damit ihre Klasse sinkt, sind Anweisungen und keine Prüfungen.
- Issues liegen bei GitHub und nicht im Repository. Deshalb trägt ein Issue nichts, was bleiben muss (10.3).
- Die Liste dessen, was auf Johannes wartet, wird lang, solange Sätze umziehen (10.6).

Neu in der vierten Fassung:

- In einer Sitzung von Claude Code ist nichts gelaufen: nicht, ob es `AGENTS.md`, die Skills und die Rollen findet, und nicht, ob ein Arbeiter mit einem Skill eine Regel schreibt, die hält.
- Die Berechtigungen halten die übliche Schreibweise eines Befehls auf, nicht jede. Eine Grenze sind erst Schutzregeln bei GitHub.
- Welches Modell für welche Art von Auftrag reicht, ist eine Annahme. Messen lässt es sich: derselbe Auftrag mit zwei Modellen, und es urteilen `check`, `mutation.py` und `risk`.
- Was die Werte in den Rollendateien bewirken (`isolation`, `permissionMode`), steht nur in der Anleitung; nichts hier prüft sie.
- Fable kann je nach Tarif über Guthaben abgerechnet werden, und mehrere Arbeiter zugleich vervielfachen den Verbrauch [35][37].
- Leere Ordner trägt git nicht. `AGENTS.md` nennt `docs/research/` und ein Skill den Korpus; in einer Kopie ohne diese Ordner schlägt `check` fehl. Aufgefallen ist es beim Nachstellen des Trockenlaufs in einem Worktree. In Johannes' Ordner ist keiner der beiden leer; das Paket trägt an ihrer Stelle Platzhalter.

## 8 Zu entscheiden

Aus der ersten Fassung, zum ausdrücklichen Bestätigen ("passt so weit ganz gut" nennt keinen Punkt):

1. Eine Notiz je Sache, Kapitel als Karten.
2. Der Vault ist `docs/`, und die Spezifikation liegt darin. Sie wird die Spezifikation v0.3 und entsteht mit dem Modell, nicht mehr als Claude Doc. Das ändert Schritt 5 des Vorgehens (`abgleich.md` Abschnitt 0) und die Abmachung, dass die Spezifikation bis zum ersten Code in Claude Docs lebt.
3. Entschieden werden der Satz und seine Beispiele; der Code ist die Lesart, die laufen muss.
4. Entscheidungen: eine Reihe `ADR-nnnn` für Sprache, Engine, Werkzeug und Vorgehen. Alte Entscheidungen bekommen ihre Datei, wenn ihre Regeln umziehen.
5. Das PRD: ein lebendes Dokument. Geändert: Zusagen und Annahmen liegen in der Spezifikation (Kapitel `80-guarantees`), weil sie Code tragen und zur Kette gehören; das PRD zeigt sie als Tabelle.

Neu in dieser Fassung:

6. Der Grundsatz aus 4.1 mit dem Ordner `model/`: Aussage im Vault, Maschine daneben; drei Arten von Prüfung, jede mit ihrem Ort.
7. Namen englisch, Sätze deutsch (4.11), als Verallgemeinerung von "keine deutschen Ordnernamen". Dazu die offene Frage, ob die alten Kennungen und die Codes der Meldungen englisch werden.
8. Agenten (`ADR-0006` der Probe): `AGENTS.md` kurz, Abläufe als Skills; prüfen statt anweisen; ein Agent legt vor, Johannes entscheidet; erst Satz und Beispiele, dann Code; neutrale Namen als Quelle; das Werkzeug ist der Richter und wird nicht geändert, damit eine Prüfung hält.
9. Das Siegel für entschiedene Entscheidungen.
10. Ob der Ordner jetzt so angelegt wird: Vault mit dem Ausschnitt der Probe, `model/`, `AGENTS.md`, Skills.

Neu in der dritten Fassung, zum Ablauf mit git (Abschnitt 10; in der Probe `ADR-0007`):

11. Zwei Listen: Was auf Johannes wartet, ist eine Notiz; was auf Agenten wartet, ist ein Issue. Ein Issue ist ein Auftrag und trägt nichts, was bleiben muss (10.3). Gegenposition: Aufträge als Notizen im Vault. Dann läge alles in Obsidian, aber zwei Agenten könnten denselben Auftrag nehmen, ohne es zu merken, und was Claude Code und CodeAlta aus einem Issue machen (Sitzung, Worktree, Pull Request), ginge verloren.
12. Klassen nach Stand statt nach Pfad (10.5): A ist Wachstum, B sind der Richter, die Regeln der Arbeit und jedes geänderte Urteil, C ist Entschiedenes; angehalten wird, was nie geschieht. Das ändert Blueprint v4 Abschnitt 16, wo die Spezifikation als Ganzes Klasse C ist. Gegenposition: Es bleibt dabei. Das ist einfacher zu sagen und braucht kein Werkzeug, aber dann wartet jede Frage, jedes Beispiel und jeder umgezogene Satz auf Johannes' Merge.
13. Der Stand `proposed` für Regeln, deren Wortlaut entschieden ist, deren Notiz Johannes aber noch nicht gesehen hat; abgenommen wird kapitelweise (4.5, 10.6). Gegenposition: Ein umgezogener Satz ist sofort `decided`. Dann gelten Beispiele als entschieden, die er nie gesehen hat, oder jeder Umzug wartet auf ihn.
14. Ein Vorschlag liegt als Notiz mit `proposed` auf `main`, nicht als offener Pull Request (10.7). Gegenposition: offene Pull Requests. Dann stünde nichts Unentschiedenes auf `main`, aber Johannes läse Diffs bei GitHub statt Notizen in Obsidian, und die Liste dessen, was wartet, zerfiele auf so viele Zweige, wie es Vorschläge gibt.
15. Die Entscheidung ist Johannes' Merge der Änderung, die sie einträgt; sein Wort im Gespräch veranlasst sie. Dass er den Stand in Obsidian selbst umstellt, entfällt (4.8).
16. Trunk (10.4): `main` hält immer; ein Issue, ein Zweig, ein Pull Request, ein Commit; jeder Agent im eigenen Worktree; der Ordner, den Obsidian geöffnet hat, bleibt auf `main`. Bis auf den letzten Teil steht das schon im Blueprint.
17. Stufen (10.8): Zuerst merged Johannes alles. Klasse A merged sich selbst erst, wenn er es freischaltet; dafür braucht es dann GitHub Pro für den Schutz von `main` und eine eigene Identität der Agenten bei GitHub.
18. Wann der Ordner ein Repository wird. Nichts im Aufbau braucht git. Vorgeschlagen ist: lokal, sobald der Ordner angelegt ist (Punkt 10), damit es von Anfang an eine Geschichte gibt; bei GitHub mit Issues, sobald ein zweiter Schreiber neben diesem Chat arbeitet. Mit dem ersten Commit endet die Regel, dass nur dieser Chat im Ordner schreibt (10.9).

Neu in der vierten Fassung (Abschnitt 11; in der Probe `ADR-0008`):

19. Claude Code zuerst: Die Skills liegen unter `.claude/skills/`, und `CLAUDE.md` ist eine Zeile, die `AGENTS.md` einbindet. Das kehrt 5.5 der dritten Fassung und einen Satz aus Blueprint v4 Abschnitt 16 um. Gegenposition: Es bleibt bei `.agents/skills/` als Quelle. Dann braucht Claude Code auf jedem Rechner und in jeder frischen Kopie eine Verknüpfung, und fehlt sie, fehlen die Skills, ohne dass es jemand merkt.
20. Drei Rollen neben Johannes (planen, arbeiten, prüfen) und der Auftrag als Schnittstelle zwischen ihnen. Welches Modell welche Rolle spielt, steht nur in `.claude/agents/` (11.4).
21. Die Zuordnung zum Anfang: Fable plant in der Sitzung, mit der Johannes spricht; Arbeiter laufen auf Sonnet, bei schwerem Auftrag auf Opus; es prüft Opus. Das ist eine Annahme, die der erste Lauf prüft (11.7).
22. Wer plant, vergibt Kennungen und Gewicht; zum Anfang arbeiten höchstens drei zugleich.
23. Ein Trockenlauf auf Johannes' Rechner in einem Wegwerf-Ordner, bevor irgendetwas im Ordner angelegt wird (11.7).

Neu in der fünften Fassung (Abschnitt 12):

24. Der Weg des Aufsetzens: GitHub zuerst, mit einem ersten Pull Request, den Johannes merged, danach der Ordner (12.3). Gegenposition: der Ordner zuerst.
25. Blueprint v4 und die Sprachspezifikation v0.2 kommen als Dateien unter `docs/brainstorming/` ins Repository, mit dem Stand vom Tag des Aufsetzens. Die Regeln zitieren beide, und sonst läge nicht alles, was gebraucht wird, dort.

Neu in der siebten Fassung (Abschnitt 13):

26. Der Übergang (13.2): Mit dem ersten Commit wird im Repository gebaut und nicht mehr im Chat "Fugator"; der Chat schreibt dann nicht mehr in den Ordner. Das löst Satz 1 aus `ADR-0004` ab. Gegenpositionen: erst hier fertig entwerfen; oder hier entscheiden und dort bauen.
27. Was nur in diesem Chat liegt, kommt vor dem ersten Commit in den Ordner (13.3): die zwei Docs (das ist Punkt 25), der Entwurf 0.1 von `AGENTS.md`, zehn Berichte und die Machbarkeitsprobe. Dazu ein Abschnitt "Stand" in `docs/index.md` (13.4).
28. Unter einer Form, die das Modell nicht kennt, urteilt es nicht; der Korpus läuft als Treiber bei jedem `check` mit (13.6, Befund 1).

Entschieden am 09.12.2026 (13.7): die Punkte 26 und 27, und mit 27 auch Punkt 25. Punkt 28 wartet.

Das Kleinere:

| Punkt | Vorschlag |
| --- | --- |
| Kennungen | ohne Punkt, mit führender Null: `LET-02`, `NR-14`, `ZS-10`, `AN-02`, `ADR-0002` |
| Dateiname | nur die Kennung. Gegenposition: Kennung und Titel; dann zeigt Obsidian den Titel in der Dateiliste, aber jeder neue Titel ändert alle Verweise. Möglich wäre der Titel zusätzlich unter `aliases`; dann findet ihn die Schnellsuche |
| Reihenfolge in der Notiz | Satz, Beispiele, dann unter "Modell" der Code |
| Stand der Annahmen | `AN-01` und `AN-02` tragen `proposed`: Ihr Wortlaut kommt aus `formal.md` Abschnitt 3, und der ist ein Entwurf |
| Wort für "entschieden" | `decided`, bei Entscheidung und Regel dasselbe Wort; in der Übung der ADRs hieße es `accepted` |
| Skills | unter `.claude/skills/` (seit der vierten Fassung, Punkt 19); die Skills von Obsidian als Kopie im Repository (entschieden am 04.12.2026) |
| Befehl `run` | Prüfer und Modell zu einem einzelnen Programm; später der Eingang für den Vergleich mit der Engine |
| Obsidian | nur mitgelieferte Funktionen; `.obsidian/` legt Obsidian selbst an |
| Korpus, Blueprint v5, Handbuch | bekommen ihren Ordner, wenn sie anstehen (`corpus/`, `architecture/`, `handbook/`) |

Das Kleinere zum Ablauf mit git:

| Punkt | Vorschlag |
| --- | --- |
| Arten von Issues | `rule`, `model`, `proposal`, `record`, `tool`, `bug`; die Art nennt den Skill |
| Name des Zweigs | `<kind>/<issue>-<slug>`; benennt ein Werkzeug den Zweig selbst, wird er vor dem ersten Push umbenannt |
| Titel des Pull Requests | `<kind>: <was, mit Kennungen> (#<issue>)`; er wird der Commit auf `main` |
| Sprache von Issues und Pull Requests | englisch wie Commits; Johannes' Worte wörtlich. Was er entscheiden soll, steht in der Notiz und damit deutsch |
| Zeilenenden | `.gitattributes` hält Text auf LF, damit Siegel und Prüfungen unter Windows und Linux dasselbe sehen |
| Nicht im Repository | `docs/.obsidian/workspace*.json`, `docs/.obsidian/cache`, `docs/.trash/`, `.claude/`, `.alta/`, `.cursor/`, `__pycache__/` |
| Prüfungen bei GitHub | `check` und `selftest.py` unter Windows und Linux mit Python 3.10 und 3.13; `mutation.py`; `risk` mit dem Etikett `class:A`, `class:B` oder `class:C` |
| Lückenliste | für die Spezifikation `gaps` statt `docs/gaps.md`; für den Code bleibt die Datei aus dem Blueprint |
| Fassungen der Spezifikation | ein Tag auf `main`; welcher Stand v0.3 ist, sagt Johannes |
| `changes/<issue>.md` aus dem Blueprint | bleibt für den Code; im Vault sind die Entscheidungen das Protokoll der Änderungen |
| `xtask risk` aus dem Blueprint | bleibt für den Code und ruft für den Vault `spec.py risk`; es gilt die höhere Klasse. Nicht gebaut |

Das Kleinere zu Claude Code:

| Punkt | Vorschlag |
| --- | --- |
| Skills von Obsidian | entschieden (Johannes, 04.12.2026): mit im Repository. Übernommen sind `obsidian-markdown` und `obsidian-bases`, unverändert; `obsidian-cli` und die übrigen nicht (12.1) |
| Berechtigungen | `.claude/settings.json`: Die Prüfungen und die üblichen git-Befehle laufen ohne Rückfrage; ein Force-Push fragt nach; ein Push auf `main` und ein Merge laufen nie |
| Stand von `main` holen | durch einen Merge in den Zweig statt eines Rebase, damit kein Force-Push nötig ist |
| Nicht im Repository | `.claude/worktrees/`, `.claude/settings.local.json`, `CLAUDE.local.md`, `.agents/`; nicht mehr `.claude/` als Ganzes |
| Berater und `opusplan` | nicht eingerichtet; möglich, wenn Fable als Planer zu teuer wird |
| Arbeiter bei GitHub | später: Claude Code als GitHub Action macht aus einem Issue einen Pull Request und hat eine eigene Identität (10.8) |

## 9 Was sich an `formal.md` Abschnitt 15 ändert

15.1 (Ordner) und 15.2 (Kästen im Kapitel) sind durch Abschnitt 4 hier ersetzt, wenn die Punkte 1, 2 und 6 entschieden werden; `tools/` und `tests/` von dort heißen hier `model/` und `model/drivers/`. 15.3 (was geprüft wird) gilt weiter und ist um die Prüfungen des Vaults, der Siegel und der Anweisungen für Agenten gewachsen. 15.5 bis 15.7 (Ergebnis, Funde am Text, Grenzen) gelten weiter; die Kennungen dort (`LET.6`, `KREIS.2`, `LESEN.1`, `NR14`, `E-LESEN-01`) heißen in der Probe `LET-06`, `CYCLE-02`, `READ-01`, `NR-14`, `E-READ-01`. 15.8 Punkt 1 steht hier als Punkt 3, Punkt 2 und 3 als Punkt 2 und 4.10, Punkt 4 als Punkt 10. Der Vorschlag aus `formal.md` Abschnitt 7, Funktion und Proben in getrennte Hände zu geben (KR18), ist hier durch die Reihenfolge und `challenge` ersetzt, soweit es geht (5.4).

## 10 Git: Aufträge, Zweige, Klassen (vorgelegt)

Gemeint ist das Repository, in dem Fugator entsteht. Git im Produkt (das Repository einer Show mit Live-Zweig und selbsttätigen Commits, Blueprint v4 Abschnitt 11) ist eine andere Schicht und hier nicht berührt.

### 10.1 Was schon feststand

Blueprint v4 Abschnitt 16 "Entwicklungsprozess" [31], am 30.11. so besprochen:

- "Alles, was den Prozess trägt, liegt im Repository und ist vom Werkzeug unabhängig."
- Das Repository liegt "privat auf GitHub".
- Rollen: Der Operator (Johannes) hat "Aufgaben setzen, Spezifikation entscheiden, Klasse B und C freigeben, Reihenfolge der Lückenliste wöchentlich bestätigen". Agenten, die umsetzen, arbeiten "ein Issue pro PR im eigenen Worktree". Ein Review-Agent "prüft jeden PR mit frischem Kontext gegen Spezifikation, AGENTS.md und Tests". Ein Planungs-Agent "schlägt Issues und Reihenfolge der Lückenliste vor".
- Drei Klassen. A (Code innerhalb der Crates, Tests, Docs) merged "automatisch bei grüner CI und Zustimmung des Review-Agenten". B braucht die "Freigabe durch den Operator". C ist die "Spezifikation": "nur der Operator, eigener PR".
- "Die Klasse berechnet `xtask risk` aus den geänderten Pfaden. In den ersten Wochen merged der Operator alles; das automatische Mergen für Klasse A schaltet er frei, wenn Prüfungen und Review-Agent sich bewährt haben."
- "Die Arbeit kommt aus `docs/gaps.md`", und "Ein PR soll sich in etwa 15 Minuten prüfen lassen".
- "Eine Lücke oder ein Widerspruch wird ein PR der Klasse C, keine stille eigene Regel."
- "Bis zum ersten Code wird die Spezifikation im Doc entworfen. Ab dann ist das Repository Master: Markdown pro Abschnitt, Regeln mit stabilen Nummern (`§7.3`), Änderungen als PR."

Damit sind Issues, Worktrees, Pull Requests, Klassen und die beiden Stufen des Mergens schon vereinbart. Offen war, wie die Spezifikation darin liegt, seit sie aus Notizen mit Stand besteht und läuft.

### 10.2 Was daran nicht mehr passt

| Blueprint v4 | Seit dem Aufbau aus Abschnitt 4 |
| --- | --- |
| Klasse C ist die "Spezifikation" | Dann dürfte kein Agent eine Frage, ein Beispiel, eine Auslegung oder einen umgezogenen Satz eintragen, ohne dass Johannes merged. Das Modell wüchse nur so schnell, wie er merged |
| "Eine Lücke oder ein Widerspruch wird ein PR der Klasse C" | Eine Lücke wird eine Frage: eine Notiz mit `open`, an der das Modell stehen bleibt. Das ist Wachstum. Erst die Antwort ist eine Entscheidung |
| die Klasse "aus den geänderten Pfaden" | Im Vault sagt der Pfad nichts: Eine vorgelegte und eine entschiedene Regel liegen im selben Ordner. Es zählt der Stand |
| "Die Arbeit kommt aus `docs/gaps.md`" | Für die Spezifikation rechnet das Werkzeug aus, was fehlt |
| "Regeln mit stabilen Nummern (`§7.3`)" | die Kennungen der Notizen (`LET-02`) |
| "Bis zum ersten Code wird die Spezifikation im Doc entworfen" | Punkt 2 in Abschnitt 8 schlägt vor, dass sie im Vault entsteht |

Alles andere aus Abschnitt 16 bleibt.

### 10.3 Zwei Listen

Was auf Johannes wartet, ist eine Notiz im Vault mit dem Stand `proposed`, `interpretation` oder `open`; er sieht es in Obsidian und in `queue`. Was auf Agenten wartet, ist ein Issue.

Ein Issue ist ein Auftrag: Es sagt, was zu tun ist und wann es getan ist. Es trägt nie entschiedenen Text, keine Frage an die Spezifikation und keinen Vorschlag. Das sind Notizen, und das Issue verweist darauf. Der Grund: Issues liegen bei GitHub, nicht im Repository. Was bleiben muss, steht deshalb im Repository; ginge die Liste der Issues verloren, ließe sie sich aus `gaps` und `queue` neu schneiden. So hält der Satz aus dem Blueprint, dass alles, was den Prozess trägt, im Repository liegt.

Was der Spezifikation fehlt, führt niemand von Hand. `python model/spec.py gaps` rechnet es aus: Sätze aus `kern.md` ohne Regel, Teile der Sprache, die das Modell auslässt, Regeln, die noch auf einer alten Datei ruhen, Kapitel, die nicht abgenommen sind. Daraus schneidet der Planungs-Agent die Issues, und Johannes bestätigt die Reihenfolge.

### 10.4 Auftrag, Zweig, Änderung

Die Art eines Issues nennt den Skill, mit dem es bearbeitet wird:

| Art | Skill | Übliche Klasse |
| --- | --- | --- |
| `rule` | `write-rule` | A |
| `model` | `extend-model` | A |
| `proposal` | `propose-decision`, dann `challenge` | A |
| `record` | `record-decision` | C |
| `tool` | keiner; `AGENTS.md` Regel 18 | B |
| `bug` | `check-model` | folgt aus dem, was die Behebung berührt |

Der Lauf:

1. `main` besteht immer die Prüfungen. Weitere langlebige Zweige gibt es nicht.
2. Ein Issue, ein Zweig (`<kind>/<issue>-<slug>`, etwa `rule/12-prev-kern-4-1`), ein Pull Request, ein Commit auf `main` (beim Merge zusammengefasst). Der Titel des Pull Requests wird der Commit: `<kind>: <was, mit Kennungen> (#<issue>)`.
3. Jeder Agent arbeitet in einem eigenen Worktree. Der Ordner, den Obsidian geöffnet hat, bleibt auf `main`: Dort wechselt niemand den Zweig, und dort liegen keine halben Änderungen. Johannes holt `main`, bevor er liest.
4. Vor dem Pull Request laufen `check`, bei geändertem Code des Modells `mutation.py`, bei Änderungen unter `model/` `selftest.py`, und `risk --base origin/main`. Bei GitHub laufen dieselben Prüfungen unter Windows und Linux mit Python 3.10 und 3.13, und die Klasse steht als Etikett am Pull Request.
5. Kennungen vergibt, wer plant, schon im Auftrag (11.3). Nimmt doch einmal ein zweiter Agent dieselbe Kennung, stoßen die beiden Dateien zusammen, sobald er `main` in seinen Zweig holt, weil der Dateiname die Kennung ist. Wer später kommt, nimmt die nächste freie. Geändert in der vierten Fassung: `main` wird durch einen Merge geholt, nicht durch einen Rebase; ein Rebase eines gepushten Zweigs braucht einen Force-Push, und der Pull Request wird beim Merge ohnehin zusammengefasst.

Das trägt der Skill `work-on-issue`; in `AGENTS.md` stehen dazu sechs Regeln (19 bis 24). Neu im Ordner sind `.github/` (Prüfungen, Formulare für Issues, Vorlage für Pull Requests), `.gitattributes` und `.gitignore`; die Karte in `AGENTS.md` und in `conventions.md` nennt sie.

### 10.5 Klassen: nach Stand, nicht nach Pfad

`python model/spec.py risk --base origin/main` vergleicht den Zweig mit `main` und nennt die Klasse mit ihren Gründen.

| Klasse | Was sie berührt | Wer merged |
| --- | --- | --- |
| A | Wachstum: neue Notizen, die warten (`proposed`, `interpretation`, `open`, `draft`); Änderungen an Notizen, die nicht entschieden sind; Code, Erläuterung und weitere Beispiele entschiedener Regeln; neue Arbeitsdateien. Kein Urteil, das das Modell schon gab, ändert sich | zuerst Johannes; später von selbst (10.8) |
| B | der Richter und die Regeln der Arbeit: `model/`, `AGENTS.md`, Skills, `.github/`, `conventions.md`, Vorlagen, Tabellen; eine geänderte Arbeitsdatei; jede Änderung, nach der das Modell zu einem Programm etwas anderes sagt als vorher | Johannes gibt frei |
| C | Entschiedenes: Wortlaut oder Beispiel einer entschiedenen Regel; ein Stand, den nur Johannes vergibt (`decided`, `rejected`, `superseded`, `answered`, `accepted`, `dropped`); PRD und Glossar; jedes Programm, das an einer offenen Frage stehen blieb und jetzt ein Urteil bekommt | nur Johannes; sein Merge ist die Entscheidung |

Angehalten wird, was nie geschieht: Eine Notiz mit Kennung oder eine Arbeitsdatei verschwindet, die Kennung einer Notiz ändert sich, der Text oder das Siegel einer entschiedenen Entscheidung ändert sich. Zieht eine Notiz in einen anderen Ordner, bleibt ihre Kennung, und sie gilt als umgezogen.

Der Vergleich der Urteile unterscheidet die Einstufung von einer Liste von Pfaden. Das Werkzeug lässt das Modell von `main` und das Modell des Zweigs über alle kleinen Programme laufen und vergleicht je Programm, was der Prüfer meldet und was herauskommt. Neue Urteile sind Wachstum. Ein geändertes oder zurückgenommenes Urteil hebt die Klasse auf B, auch wenn nur eine vorgelegte Regel angefasst wurde.

Dabei fand sich ein Loch, das jetzt geschlossen ist: Wer im Code den Halt an einer offenen Frage entfernt, beantwortet die Frage, ohne dass sich ein Stand ändert. Das war Klasse A. Jetzt ist es C: An `NR-11` bekommen dann 376 Programme ein Urteil, die vorher stehen blieben, und das Werkzeug nennt die Frage. Eine Frage beantwortet eine Entscheidung, nicht der Code.

Die Klasse wird berechnet. `AGENTS.md` verbietet, eine Änderung zu teilen oder umzuformen, damit ihre Klasse sinkt; prüfen lässt sich das nicht.

### 10.6 Der Stand `proposed` für Regeln

97 Sätze aus `kern.md` müssen noch in Regeln ziehen. Trüge eine solche Regel sofort `decided`, wäre jeder Umzug Klasse C und wartete auf Johannes' Merge, und ihre Beispiele gälten als entschieden, obwohl er sie nie gesehen hat. Deshalb trägt sie `proposed`, bis er die Notiz gesehen hat (4.5). Der Umzug ist dann Wachstum.

Die Kehrseite: Die Liste dessen, was auf Johannes wartet, wächst mit jedem umgezogenen Satz. In der Probe sind es 17 Einträge mehr, die 16 Regeln und die Zusage `ZS-10`. Vorgeschlagen ist deshalb, kapitelweise abzunehmen: Johannes liest ein Kapitel in Obsidian, und eine Änderung der Klasse C setzt das Kapitel auf `accepted` und seine Regeln auf `decided`. Das Werkzeug prüft diesen Zusammenhang noch nicht.

### 10.7 Der Weg einer Entscheidung mit git

Am Material der Probe, so, wie es mit git liefe, an der offenen Frage `NR-11` (`prev` auf einen äußeren Namen im Startwert):

1. Ein Agent zieht einen Satz aus `kern.md` in eine Regel und merkt, dass der Text an einer Stelle schweigt. Er schreibt die Frage als Notiz (`NR-11`, `open`), das Modell bleibt dort stehen, zwei Beispiele halten die Grenze fest. Klasse A. Die Frage steht danach in Johannes' Liste.
2. Johannes will einen Vorschlag: ein Issue der Art `proposal`. Der Agent schreibt die Entscheidung als Notiz (`ADR-0005`, `proposed`): die bisherigen Sätze im Wortlaut, die vorgeschlagenen Sätze, Beispiele, Gegenposition, Zusagen und den geänderten Code. Der Code läuft nur mit `--with ADR-0005`; auf `main` ändert sich kein Urteil. Klasse A. Ein zweiter Agent prüft den Vorschlag mit `challenge`.
3. Johannes liest die Notiz in Obsidian, auf `main`. `check --with ADR-0005` zeigt, was sie ändert: 2 Beispiele kippen, 376 Programme mehr sind bestimmt.
4. Er entscheidet im Gespräch. Daraus wird ein Issue der Art `record`: Seine Worte kommen mit Datum in die Notiz, der Code zieht in die Regeln, die Regeln nennen die Entscheidung, `NR-11` wird `answered`, die Entscheidung bekommt ihr Siegel. `risk` nennt Klasse C und die Gründe: die vergebenen Stände, die geänderten Beispiele, die Programme, die an `NR-11` standen. Der Pull Request nennt jede Verfeinerung, die Johannes nicht einzeln genannt hat.
5. Johannes merged. Das ist die Entscheidung. Ist etwas anders eingetragen, als er es meinte, merged er nicht und sagt, was nicht stimmt.

Ein Vorschlag liegt also als Notiz auf `main` und nicht als offener Pull Request. So liest Johannes ihn in Obsidian statt als Diff bei GitHub, die Liste dessen, was wartet, bleibt an einem Ort, und der Vorschlag ändert nichts, was gilt.

### 10.8 Stufen, und was GitHub dafür braucht

Stufe 1: Johannes merged alles, wie im Blueprint. Dafür braucht es bei GitHub nichts außer dem Repository: Die Prüfungen laufen, die Klasse steht am Pull Request, er merged.

Stufe 2: Klasse A merged sich selbst, sobald er es freischaltet. Dafür braucht es zweierlei:

- Schutz für `main`: nur über Pull Request, nur mit bestandenen Prüfungen. In einem privaten Repository gibt es Schutzregeln erst mit GitHub Pro [28].
- Eine eigene Identität der Agenten bei GitHub. Wer einen Pull Request geöffnet hat, kann ihn nicht selbst freigeben [27]. Arbeiten die Agenten unter Johannes' Konto, kann er ihre Pull Requests mergen, aber nicht förmlich freigeben, und eine Regel "B und C nur mit Freigabe von Johannes" ließe sich nicht stellen. Seit der vierten Fassung: Diese Identität gibt es fertig, wenn ein Arbeiter als GitHub Action von Claude Code läuft; er tritt dann als die GitHub-App von Claude auf [39].

Bis dahin ist "kein Agent merged Klasse B oder C" eine Anweisung in `AGENTS.md` und keine Prüfung. In Stufe 1 schadet das nicht, weil dort kein Agent etwas merged.

Der Review-Agent aus dem Blueprint bleibt; für die Spezifikation ist er der Skill `challenge` mit frischem Kontext. Er gibt eine Meinung ab. Klasse und Urteil kommen vom Werkzeug.

### 10.9 Was schon ohne git gilt, und der Übergang

Ohne git gelten schon: das Siegel, `check`, `queue`, `gaps` und die Reihenfolge Satz, Beispiele, Code. `risk` läuft auch gegen einen zweiten Ordner statt gegen einen Zweig, und in einem Repository ohne Zweige gegen den letzten Commit (`risk --base HEAD`): Dann zeigt es, was seit dem letzten Commit im Ordner geschrieben wurde und welche Klasse das hat. Mit git kommen dazu: die Geschichte, die Klassen als Schwelle vor `main` und mehrere Schreiber zugleich.

Die Arbeitsregel "Schreiben darf im Ordner nur der Chat Fugator" endet mit dem ersten Commit. An ihre Stelle tritt: `main` ändert sich nur durch Merge und durch Johannes' eigene Commits. Seine eigenen Commits laufen an `risk` vorbei; die Prüfungen auf `main` zeigen danach, wenn etwa ein versiegelter Text geändert wurde.

Git richtet Johannes ein, nicht dieser Chat; im Ordner kann der Chat git ohne das Recht zu löschen ohnehin nicht benutzen. Offen ist, wie dieser Chat danach schreibt: weiter in den Ordner, und Johannes committet; oder über ein angebundenes Repository mit eigenem Zweig und Pull Request wie jeder andere Agent. Das zweite ist nicht geprobt.

### 10.10 Die Probe mit git

In einem Wegwerf-Repository im Arbeitsbereich des Chats (git 2.43), mit dem Stand der Probe und einer Kopie von `brainstorming/` als erstem Commit (179 Dateien):

| Änderung auf einem Zweig | `risk --base main` |
| --- | --- |
| eine neue offene Frage, im eigenen Worktree | A |
| ein neues Muster für die kleinen Programme (`2`) | A; 17 816 Urteile neu, keines geändert |
| eine vorgelegte Regel zieht in ein anderes Kapitel | A |
| `LET-02` wird `decided` | C |
| der Halt an `NR-11` wird entfernt | C; 376 Programme |
| eine Zeile mehr in `model/spec.py` | B |
| ein Satz mehr in der versiegelten `ADR-0002` | angehalten |
| `abgleich.md` gelöscht | angehalten |

Dazu: Bewegt sich `main` weiter, sieht `risk` am Zweig weiter nur dessen eigene Änderung, weil mit dem gemeinsamen Vorfahren verglichen wird. Mit Windows-Zeilenenden im Arbeitsordner bleiben Siegel, Wortlautprüfung und Klasse dieselben; `.gitattributes` hält die Dateien ohnehin auf LF, auch bei `core.autocrlf=true`.

Nicht gelaufen: alles, was GitHub braucht. Die Datei für die Prüfungen, die Formulare für Issues, das Etikett am Pull Request und das Mergen sind geschrieben, aber nie ausgeführt.

## 11 Claude Code zuerst: Finden, Rollen, Modelle (vorgelegt)

### 11.1 Was schon feststand

- 5.5 in der dritten Fassung: "Die neutralen Namen sind die Quelle: `AGENTS.md` und `.agents/skills/`. Was ein einzelnes Werkzeug braucht, zeigt darauf und trägt keinen eigenen Inhalt." Dazu: "Es gibt kein `CLAUDE.md`.", und `.claude/skills` als Verknüpfung: "Das ist der eine Handgriff je Rechner. Nicht geprobt."
- Blueprint v4 Abschnitt 16 nennt dieselbe Ordnung der Skills und vier Rollen: Operator, Implementierungs-Agenten, Review-Agent, Planungs-Agent (10.1).
- 5.3: Die Skills von Obsidian werden installiert, nicht kopiert.
- Früher gesagt: CodeAlta wird in Phase 0 gegen Claude Code getestet. Neu ist, dass Claude Code zuerst kommt.

### 11.2 Was Claude Code findet, und was dafür umzustellen war

| Was | Dritte Fassung | Was die Anleitung sagt (3.5) | Vierte Fassung |
| --- | --- | --- | --- |
| `AGENTS.md` | allein, ohne `CLAUDE.md` | wird übergangen, sobald im Ordner oder irgendwo darüber ein `CLAUDE.md` oder `CLAUDE.local.md` liegt; braucht Version 2.1.277 | `CLAUDE.md` aus der einen Zeile `@AGENTS.md`; das Werkzeug prüft, dass nichts anderes darin steht |
| Skills | `.agents/skills/`, dazu eine Verknüpfung je Rechner | gesucht wird nur unter `.claude/skills/` | `.claude/skills/` ist die Quelle |
| Rollen | keine Dateien | eine Datei je Rolle unter `.claude/agents/` | zwei Dateien, ohne Ablauf darin |
| `.claude/` in `.gitignore` | ganz ausgenommen | geteilt werden Skills, Rollen und Einstellungen; nicht geteilt die Worktrees und die eigenen Einstellungen | nur `worktrees/` und `settings.local.json` ausgenommen |

Für Worktrees auf demselben Rechner hätte die Verknüpfung gereicht, denn dort liest Claude Code die Skills des Hauptordners. Sie fehlt aber in jeder frischen Kopie, etwa bei GitHub oder in der Cloud, und fehlt sie, merkt es niemand: Der Agent arbeitet dann ohne die Abläufe weiter. "Kein `CLAUDE.md`" hält nur, solange nirgends über dem Ordner eines liegt, auch nicht in `D:\_KOFA_DEV`.

Was bleibt: Der Inhalt steht einmal, in offenen Formaten, und `AGENTS.md` nennt jeden Skill beim Namen, sodass ihn auch ein Werkzeug öffnen kann, das den Ordner nicht von selbst durchsucht. Was sich umkehrt, ist nur, welches Werkzeug die Verknüpfung braucht: nicht mehr das erste, sondern das zweite.

### 11.3 Skills für Obsidian und für git

Für Obsidian gibt es keinen eigenen Skill, und es braucht keinen:

- Was eine Notiz hier ist (Arten, Eigenschaften, Stände, Blöcke, ihr Ort), steht in `conventions.md`, und `check` prüft es. Die Abläufe je Art tragen die eigenen Skills (`write-rule`, `open-question`, `propose-decision`, `record-decision`, `extend-model`).
- Die allgemeine Schreibweise von Obsidian bringen dessen eigene Skills mit. Seit der fünften Fassung liegen zwei davon als unveränderte Kopie im Repository (12.1). Gebraucht wird vor allem `obsidian-bases`: Die Schreibweise der Tabellen ist neu und leicht falsch (in der ersten Fassung fehlte den Tabellen hier ein Präfix, in der vierten nahmen sie die Vorlagen nicht aus), und das Werkzeug kann sie nicht prüfen. `obsidian-markdown` schadet nicht. `obsidian-cli` wäre ein Weg, die Darstellung in Obsidian selbst nachzusehen; es führt dort aber auch JavaScript aus und ist nicht übernommen.
- Was fehlt, ist kein Skill, sondern das Glossar: Die Wortregeln für den deutschen Text stehen noch verstreut (Abschnitt 7).

Für den Ablauf mit git gab es einen Skill, `work-on-issue`, und der trägt nur die Seite dessen, der arbeitet. Für die beiden anderen Rollen aus dem Blueprint fehlte der Ablauf. In der Probe sind es jetzt drei:

| Skill | Rolle | Was er festlegt |
| --- | --- | --- |
| `plan-work` | planen | aus `gaps`, `queue` und den offenen Issues Aufträge schneiden: einer je Pull Request, lesbar in etwa 15 Minuten; die Quelle nach Datei und Nummer, nie der entschiedene Text; Kennungen und Gewicht vergeben; Reihenfolge nach Abhängigkeit; erst nach Johannes' Bestätigung Issues anlegen und verteilen |
| `work-on-issue` | arbeiten | wie in 10.4; neu: Die Kennungen kommen aus dem Auftrag, und `main` wird durch einen Merge geholt |
| `review-change` | prüfen | die Prüfungen selbst laufen lassen; je Regel erst aus dem Satz vorhersagen, was er verlangt, dann Beispiele und Code lesen; Einwände mit Datei und Zeile; nie freigeben |

### 11.4 Rollen und Modelle

Der Auftrag ist die Schnittstelle zwischen den Rollen: Wer ihn nimmt, braucht nichts aus dem Gespräch, das ihn geschnitten hat. Das folgt aus den zwei Listen (10.3). Deshalb können Planen und Arbeiten verschiedene Sitzungen, verschiedene Modelle und verschiedene Werkzeuge sein, ohne dass sich der Ablauf ändert.

| Rolle | Skill | In Claude Code | Modell zum Anfang |
| --- | --- | --- | --- |
| planen | `plan-work` | die Sitzung, mit der Johannes spricht (`claude --model fable`) | Fable |
| arbeiten | `work-on-issue`, dann der Skill der Art | Subagent `worker` (`.claude/agents/worker.md`), im eigenen Worktree | Sonnet; Opus bei schwerem Auftrag |
| prüfen | `review-change` | Subagent `reviewer` (`.claude/agents/reviewer.md`), ohne die Werkzeuge zum Ändern von Dateien | Opus |
| entscheiden | | Johannes | |

- Welches Modell welche Rolle spielt, steht nur in `.claude/agents/`, nie in einem Skill, einem Auftrag oder einer Notiz. Ein neues Modell ändert eine Zeile.
- Das Gewicht eines Auftrags (`light`, `heavy`) vergibt, wer plant. Schwer sind zum Anfang `model`, `proposal`, `record` und `tool`; `rule` ist leicht, solange der Satz in seinem Kapitel bleibt.
- Derselbe Ablauf ohne Subagenten: je Auftrag eine eigene Sitzung, `claude --worktree <name> --model sonnet`, die mit `work-on-issue` beginnt.
- Nicht eingerichtet, aber möglich: `opusplan` (Opus plant, Sonnet führt aus) und der Berater (Sonnet arbeitet, Fable wird an Entscheidungspunkten gefragt; als Versuch gekennzeichnet) (3.5).

Warum der Arbeiter klein sein darf: Über seine Arbeit urteilt das Werkzeug, nicht er selbst. Wortlaut, Abdeckung, Mutationen und Klasse sind Prüfungen. Was sie nicht halten, nämlich ob die Beispiele den Satz richtig lesen (5.4), fängt die zweite Hand auf einem anderen Modell und zuletzt Johannes.

### 11.5 Was Claude Code selbst hält

Drei Anweisungen aus `AGENTS.md` werden in Claude Code zu etwas Festerem:

| Anweisung | Was sie in Claude Code hält |
| --- | --- |
| Im Ordner, den Obsidian geöffnet hat, wechselt niemand den Zweig und ändert nichts (Regel 21) | Einer Sitzung im eigenen Worktree weist Claude Code Änderungen am Hauptordner ab, soweit sie über seine Dateiwerkzeuge oder über git gehen |
| kein Push auf `main`, kein Merge (Regeln 19 und 24) | `deny` in `.claude/settings.json`, für die übliche Schreibweise der Befehle |
| Die Prüfungen laufen vor jedem Pull Request | `allow` für `python model/spec.py …` und die üblichen git-Befehle, damit ein Arbeiter im Hintergrund nicht an Rückfragen hängen bleibt |

Eine Sicherheitsgrenze ist das nicht (3.5). Sie kommt erst mit Schutzregeln bei GitHub (10.8).

### 11.6 Ist die Kette vollständig?

Von der Lücke bis zur entschiedenen Regel ist sie jetzt geschlossen. Gelaufen ist davon der Teil, den das Werkzeug trägt. Nicht gelaufen ist alles, woran ein Agent, Obsidian oder GitHub beteiligt ist.

| Station | Was sie trägt | Stand |
| --- | --- | --- |
| was fehlt | `gaps`, `queue` | läuft |
| Aufträge schneiden | Skill `plan-work`, Formulare für Issues | geschrieben, nie benutzt |
| Auftrag ausführen | `work-on-issue` und der Skill der Art, Rollendatei `worker` | geschrieben, nie benutzt |
| prüfen am Rechner | `check`, `mutation.py`, `selftest.py`, `risk` | läuft, mit Gegenprobe; nicht auf Johannes' Rechner |
| zweite Hand | `review-change`, `challenge`, Rollendatei `reviewer` | geschrieben, nie benutzt |
| prüfen bei GitHub | `.github/workflows/spec.yml`, Etikett der Klasse | geschrieben, nie gelaufen |
| mergen | Stufe 1: Johannes | braucht nichts |
| lesen und entscheiden | Tabellen in Obsidian; `queue` | Tabellen nie in Obsidian geöffnet; `queue` läuft |
| Entscheidung eintragen | `record-decision`, Siegel | Siegel läuft; Skill nie benutzt |
| Claude Code findet alles | `CLAUDE.md`, `.claude/skills/`, `.claude/agents/` | nach der Anleitung gebaut; die Form der Skills nimmt Claude Code an; in keiner Sitzung geprobt |

Was fehlt und nicht nur ungeprobt ist:

1. Der Übergang der laufenden Arbeit. Offen ist, wo NF Schritt 3, NG, NH und NI weitergehen: wie bisher im Chat mit Arbeitsdateien, oder schon als Fragen und Entscheidungen im Vault. Punkt 2 in Abschnitt 8 hängt daran.
2. Das Glossar (Abschnitt 7).
3. Die Seite der Engine: Klassen für Code, Tests, die die Kennung einer Regel nennen, und der Vergleich von Modell und Engine. Das kommt mit dem ersten Code.
4. Schutzregeln bei GitHub und das Mergen von selbst (10.8). Mit Absicht später.

Was das Tempo begrenzt, ist nach diesem Aufbau nicht das Schreiben, sondern Johannes' Liste: Klasse A wächst ohne ihn, aber jede entschiedene Regel geht durch seine Hand. Dagegen stehen die Abnahme je Kapitel (10.6), ein Planer, der die Liste kurz hält, und die zweite Hand vor ihm.

### 11.7 Der Trockenlauf

Ob es passt, zeigt nur ein Lauf mit Claude Code auf Johannes' Rechner. Er braucht den Ordner nicht: Das Paket `fugator-probe.zip` läuft für sich und wird irgendwo ausgepackt, nur nicht in `D:\_KOFA_DEV\fugator`. Die Schritte stehen im Paket in `TROCKENLAUF.md`.

| Schritt | Was er zeigt |
| --- | --- |
| `python model/spec.py check` | ob das Werkzeug unter Windows mit dem Python dort läuft; erwartet ist `Result: ok` |
| `docs/` in Obsidian als Vault öffnen | ob Einbettungen, Eigenschaften und die vier Tabellen so aussehen wie gedacht; die Tabelle `queue` muss dieselben 32 Einträge zeigen wie `python model/spec.py queue` |
| `claude` im Ordner starten, dann `/memory` und `/` | ob `AGENTS.md` geladen ist und die zwölf Skills angeboten werden |
| `git init`, ein Commit, dann den Subagenten `worker` auf einen Auftrag ansetzen | ob er im eigenen Worktree arbeitet, die Skills lädt und mit `Result: ok` endet |
| denselben Auftrag einmal mit Sonnet, einmal mit Opus | ob das kleinere Modell für eine Regel reicht; es urteilen `check`, `mutation.py` und `risk` |

Als erster Auftrag ist die Regel `PREV-04` vorbereitet (`kern.md` 4.1 Nummer 3: eine Zelle pro Name, mit einem Hinweis bei verschiedenen Startwerten). In der Kopie wird ihre Notiz gelöscht; `check` meldet dann genau drei Fehler, alle an dieser Stelle, und der Arbeiter schreibt sie aus dem Satz neu. Die Fassung der Probe liegt zum Vergleich daneben, und `risk` gegen den Stand vor dem Löschen sagt, ob sich die neue Regel an allen kleinen Programmen so verhält wie sie. Nachgestellt ist das mit der Regel der Probe selbst: drei Fehler nach dem Löschen, danach `Result: ok`, Klasse A und kein geändertes Urteil. GitHub braucht der Trockenlauf nicht; den Auftrag bekommt der Arbeiter als Text.

## 12 Aufsetzen von hier aus (vorgelegt)

### 12.1 Entschieden: die Skills von Obsidian im Repository

Johannes, 04.12.2026: "die skills die ich für obsidian brauche ... hätte ich gern mit im repo ... so das alles was wir brauchen und benutzen ... im repo zentral gesamelt ist."

In der Probe umgesetzt:

- Übernommen sind `obsidian-markdown` (mit drei Dateien unter `references/`) und `obsidian-bases` (mit einer), Byte für Byte aus `obsidianmd/obsidian-skills`, Stand `9c9560a` vom 26.11.2026, Version 1.2.3 des Plugins, Lizenz MIT [41]. Sie liegen unter `.claude/skills/` neben den eigenen, und `AGENTS.md` nennt sie.
- `.claude/skills/vendored.json` nennt Quelle, Stand, Lizenz und je Datei eine Prüfsumme. `THIRD-PARTY.md` sagt dasselbe für Menschen und trägt den Text der Lizenz. `check` meldet eine geänderte, fehlende oder dazugekommene Datei und einen Vermerk, der Quelle, Stand oder Lizenz nicht nennt; drei Mängel dafür stehen in der Gegenprobe.
- Einen neueren Stand übernimmt man, indem man die Ordner neu kopiert und `python model/spec.py vendor` die Prüfsummen neu schreiben lässt. Das ist Klasse B.
- Nicht übernommen: `obsidian-cli` (bedient ein laufendes Obsidian, macht dort Bildschirmfotos und führt JavaScript aus), `json-canvas`, `obsidian-headless`, `defuddle`, `knap`. Gebraucht wird davon bisher keiner. `obsidian-cli` wäre der Weg, einen Agenten die Darstellung nachsehen zu lassen.
- Beide übernommenen Skills sind gelesen: Sie beschreiben Schreibweise und enthalten keine Anweisung, die über Notizen und Tabellen hinausgeht. Wo sie und `conventions.md` über eine Notiz dieses Vaults Verschiedenes sagen, gilt `conventions.md`; so steht es in `AGENTS.md`.
- Ein Fund beim Lesen: Die vier Tabellen der Probe hätten auch die Vorlagen unter `_templates/` gezeigt, weil die dieselben Eigenschaften tragen; `queue` hätte 34 statt 32 Zeilen gehabt. Die Tabellen nehmen den Ordner jetzt aus. In Obsidian geöffnet hat sie weiter niemand.

"Alles, was wir brauchen und benutzen" liegt damit noch nicht ganz im Repository: Blueprint v4 und die Sprachspezifikation v0.2 gibt es nur als Claude Docs, und die Regeln zitieren beide (Punkt 25).

### 12.2 Was von hier aus geht, und was nicht

Nachgesehen am 04.12.2026:

| Schritt | Von hier aus | Anmerkung |
| --- | --- | --- |
| den Inhalt bauen und prüfen | ja | im Arbeitsbereich des Chats; so ist die Probe entstanden |
| Dateien in `D:\_KOFA_DEV\fugator` anlegen | ja | über die Verbindung zum Ordner; nur anlegen, nichts löschen |
| dort `check`, `mutation.py` und `selftest.py` laufen lassen | ja | in der Linux-Umgebung der Desktop-App mit Python 3.10.12; das ist nicht Windows |
| im Ordner `git init` und committen | nur mit dem Recht zu löschen | git legt Sperrdateien an und löscht sie wieder; ohne das Recht bleibt das Repository nach dem ersten Befehl hängen. Dazu kommen Dateirechte, die unter Linux anders aussehen als unter Windows. Nicht empfohlen |
| ein Repository bei GitHub anlegen | nein | Dafür gibt es hier kein Werkzeug, und das Kommandozeilenprogramm von GitHub hat hier keinen gültigen Zugang |
| in ein bestehendes Repository von Johannes pushen, Zweige und Pull Requests anlegen | ja, nach dem, was die Sitzung anzeigt | Sie sieht seine Repositories und darf dort schreiben; ein `fugator` gibt es noch nicht. Geprobt ist das Pushen nicht |
| öffentliche Repositories lesen | ja | so sind die Skills von Obsidian geholt |

### 12.3 Vorschlag: GitHub zuerst, der Ordner danach

1. Johannes legt bei GitHub ein leeres, privates Repository an, ohne README, ohne Lizenz und ohne `.gitignore`, und nennt dem Chat den Namen. Falls die GitHub-App von Claude nicht ohnehin alle seine Repositories sieht, gibt er ihr Zugriff darauf.
2. Der Chat bindet es an und legt `main` mit einem ersten Commit an, der nur `README.md`, `.gitattributes` und `.gitignore` enthält. Das ist der eine Push auf `main`, den es von einem Agenten gibt.
3. Alles Übrige kommt als erster Pull Request: der Stand der Probe, die Arbeitsdateien aus `docs/brainstorming/` und `docs/research/` Byte für Byte aus dem Ordner, und Blueprint v4 und Sprachspezifikation v0.2 als Dateien (Punkt 25).
4. Dabei laufen die Prüfungen bei GitHub zum ersten Mal, unter Windows und Linux. `risk` wird Klasse C nennen: Drei alte Entscheidungen (`ADR-0002` bis `ADR-0004`) kommen schon als entschieden und versiegelt an, und ihre Notizen hat Johannes noch nie gelesen. Das ist, was er im Pull Request zuerst liest.
5. Johannes merged. Das nimmt den Stand als Ausgangspunkt an und entscheidet sonst nichts: `ADR-0001`, `ADR-0006`, `ADR-0007` und `ADR-0008` bleiben `proposed` und sind die ersten Einträge seiner Liste im Repository. Die Punkte aus Abschnitt 8 werden dort entschieden, nicht durch das Aufsetzen.
6. Der Ordner wird zum Arbeitsordner des Repositorys: Der Chat legt dort die Dateien des gemergten Stands an, ohne etwas zu überschreiben, und Johannes gibt vier Befehle ein: `git init -b main`, `git remote add origin <Adresse>`, `git fetch origin`, `git reset origin/main`. Danach muss `git status` leer sein. Keiner der vier Befehle schreibt eine Arbeitsdatei.
7. Ab dann arbeitet auch dieser Chat nur noch über Zweig und Pull Request, und die Regel, dass nur er im Ordner schreibt, endet (10.9).

Der Trockenlauf aus 11.7 fällt damit nicht weg, er findet im Repository statt: Python unter Windows zeigen die Prüfungen bei GitHub; Obsidian und Claude Code probiert Johannes am Ordner.

Gegenposition, der Ordner zuerst: Der Chat legt alles gleich im Ordner an, Johannes committet und pusht selbst. Das geht heute und ohne GitHub. Aber der Stand käme ohne Prüfung und ohne Einstufung auf `main`, und die drei versiegelten Entscheidungen wären angenommen, ohne dass sie jemand vorgelegt hat.

### 12.4 Was dabei offen bleibt

- Ob das Pushen von hier aus geht, zeigt erst der Versuch. Geht es nicht, bleibt der Weg über den Ordner.
- Die Prüfungen bei GitHub sind nie gelaufen. Der erste Lauf wird Fehler in der Datei selbst zeigen, etwa Etiketten, die es im Repository noch nicht gibt.
- Prüfungen in einem privaten Repository verbrauchen Minuten aus dem Kontingent des Kontos [39]. Wie viel ein Lauf braucht, zeigt der erste.
- Der erste Commit und der Pull Request trügen als Autor den Namen der Sitzung, nicht den von Johannes.
- Unter `korpus/` liegen 18 Bilder in `_vorschau/` und ein Ordner `__pycache__/`. Vorgeschlagen: Die Bilder kommen mit, `__pycache__/` nicht.
- Die Probe nennt sich an einigen Stellen noch Probe (in sieben Entscheidungen und in `conventions.md`). Beim Aufsetzen wird das berichtigt; die drei versiegelten Entscheidungen bekommen danach ihr Siegel neu, bevor es das Repository gibt.

### 12.5 Aufgesetzt am 04.12.2026

Johannes hat den Ordner mit `git init` zum Repository gemacht und gesagt: "da kannst du loslegen". Angelegt ist der Ausgangsstand auf dem Weg "der Ordner zuerst".

Was im Ordner liegt:

- 65 Dateien, Byte für Byte der Stand aus dem Arbeitsbereich: `AGENTS.md`, `CLAUDE.md`, `README.md`, `THIRD-PARTY.md`, `.gitattributes`, `.gitignore`, die 4 Dateien unter `model/` und der Vault unter `docs/` mit 55 Dateien (Einstieg, Vereinbarungen, PRD, Glossar, 4 Tabellen, 3 Vorlagen, 8 Entscheidungen, 8 Kapitel und 28 Notizen der Spezifikation).
- `docs/brainstorming/` und `docs/research/` sind unberührt; überschrieben oder gelöscht ist nichts.
- Vor dem Anlegen berichtigt: Die Entscheidungen nennen ihre Nummern nicht mehr Nummern der Probe. `ADR-0002` bis `ADR-0004` sind danach neu versiegelt (`sha256-7ead926608658c2c`, `sha256-d1df89ad4e67db86`, `sha256-27575dd671fda42f`). `ADR-0006` verweist auf Abschnitt 5 statt 9.

Was fehlt, und warum:

- 29 Dateien unter `.claude/` (20: Skills, Rollen, Berechtigungen) und `.github/` (9: Prüfungen, Formulare, Vorlage). Die Verbindung zum Ordner lässt den Chat dort nicht schreiben ("Writing to .claude is not permitted via remote tools"; für `.github/`: "is a protected file"). Das ist eine Schutzregel, und sie ist nicht umgangen: Diese Dateien geben einem Claude Code auf dem Rechner Anweisungen und Rechte und legen fest, was bei GitHub läuft. Johannes bekommt sie als `fugator-claude-github.zip` und packt sie selbst in den Ordner. Die leeren Ordner dafür hatte der Chat vorher angelegt.
- Der erste Commit. Den macht Johannes; danach benennt er den Zweig in `main` um, weil alle Dateien `main` sagen.
- Blueprint v4 und Sprachspezifikation v0.2 als Dateien (Punkt 25).
- Ein Repository bei GitHub.

Was gelaufen ist, im Ordner selbst, mit Python 3.10.12 in der Linux-Umgebung der Desktop-App:

- `check`: Alle 94 Beispiele halten, 19 von 19 Wortlauten stehen in ihrer Quelle, 3 von 3 Siegeln stimmen, jede Zeile des Modells wird erreicht, 72 032 kleine Programme, `ZS-10` in 12 144 Fällen, in 10 Sekunden. Das ist der erste Lauf unter Python 3.10. Als Ganzes meldet `check` noch 28 Fehler, alle über die fehlenden Dateien unter `.claude/`.
- `mutation.py`: nur an zwei Regeln (`PREV-04`: 7 von 7 Änderungen bemerkt, `LET-03`: 22 von 22). Der ganze Lauf braucht dort länger als die drei Minuten, die ein Befehl haben darf.
- `selftest.py`: nicht gelaufen; es braucht die Dateien unter `.claude/`.
- Unter Windows, in Obsidian und in Claude Code: weiter nichts.

Die Regel, dass im Ordner nur dieser Chat schreibt, endet nach 10.9 mit dem ersten Commit.

## 13 Übergang zu Claude Code (vorgelegt am 04.12.2026, entschieden am 09.12.2026)

Anlass: Johannes, 04.12.2026: "D.h. wir sollten jetzt auf Claude Code wechseln? Wie viel haben wir jetzt schon formalisiert?"

Stand im Ordner an diesem Abend: unverändert seit 12.5. `.claude/` und `.github/` sind leer, es gibt keinen Commit, und der Zweig heißt `master`. `check` meldet 28 Fehler, alle über die fehlenden Dateien unter `.claude/`. Claude Code fände `CLAUDE.md` und `AGENTS.md`, aber keinen Skill und keine Rolle.

Stand am 07.12.2026, vormittags: unverändert, bis auf diese Datei. Im Arbeitsbereich nachgestellt: `fugator-claude-github.zip`, auf den Stand des Ordners entpackt, ergibt bei `check` `Result: ok` mit zwölf Skills, und `selftest.py` meldet 54 von 54 Mängeln und 22 von 22 Klassen.

### 13.1 Was schon feststand

- `ADR-0004` (entschieden am 04.12.2026, versiegelt). Satz 1 lautet: Gebaut wird im Chat "Fugator". Johannes dazu: "wir bauen hier ... und zwar auf den Platte". "Hier" stand gegen einen anderen Chat, in dem die Machbarkeitsprobe entstanden war. Die Sätze 2 bis 4 sagen: auf der Platte im Ordner; Sprache und Code in einem Dokument; formalisiert wird, während an der Spezifikation gearbeitet wird.
- Die Arbeitsregel vom 02.12.2026: Schreiben darf im Ordner nur der Chat "Fugator". 10.9 legt vor, dass sie mit dem ersten Commit endet, und lässt offen, wie dieser Chat danach schreibt.
- `abgleich.md` Abschnitt 0 (bestätigt am 01.12.2026), Schritte 4 bis 6: Gruppen schließen, Spezifikation v0.3 und Blueprint v5 schreiben, Schlussprüfung. Davon steht aus: NF Schritt 3, zweiter Teil (`nf-abschluss.md` Abschnitt 6: vorgelegt, nicht entschieden), NG, NH und NI (`kern.md` 10.3), v0.3, v5 und die Schlussprüfung.
- `formal.md` Abschnitt 12 (entschieden am 04.12.2026), der Einstieg: ein Automat für die Zustellung zwischen zwei Islands, Schritt 1 des Interpreters, danach zählen. Gebaut ist Schritt 1 des Interpreters. Der Automat ist nicht gebaut.
- Abschnitt 8: Die 25 Punkte warten. Entschieden sind nur die zwei Dinge, die die Statuszeile nennt.

### 13.2 Vorschlag

> Mit dem ersten Commit wird im Repository gebaut und nicht mehr im Chat "Fugator". Wer das Repository ändert, arbeitet nach `AGENTS.md`, zum Anfang in Claude Code. Der Chat "Fugator" schreibt von da an nicht mehr in den Ordner.

Entschieden am 09.12.2026 und als `ADR-0009` eingetragen (13.7).

Was daraus folgt:

- Der Satz löst Satz 1 aus `ADR-0004` ab; die Sätze 2 bis 4 bleiben. Nach `conventions.md` bleibt `ADR-0004` dabei `decided`, und die neue Entscheidung nennt, was sie ändert. Sie bekäme die Kennung `ADR-0009`.
- Die Arbeitsregel vom 02.12. endet mit dem ersten Commit, wie 10.9 es vorlegt. Die dort offene Frage ist damit beantwortet: Dieser Chat schreibt danach nicht mehr in den Ordner. Er liest weiter, und was er noch beiträgt, geht als Datei an Johannes.
- Das Vorgehen aus `abgleich.md` Abschnitt 0 zieht mit um und ist nicht fertig. Der Wechsel entscheidet keine Gruppe und keinen Punkt: NF Schritt 3, zweiter Teil, NG, NH, NI, Abschnitt 8 dieser Datei, `formal.md` Abschnitt 11, KR22 bis KR29 und NR1 bis NR15 bleiben, wie sie sind.
- `ADR-0001`, `ADR-0006`, `ADR-0007` und `ADR-0008` bleiben `proposed`. Gearbeitet wird zur Probe nach ihnen. Vorgeschlagen ist, sie nach dem ersten Lauf zu entscheiden, weil erst er zeigt, ob sie tragen (11.7, Punkt 21).

Gründe:

1. Nach dem ersten Commit kann dieser Chat das Repository nicht mehr ordentlich ändern. Im Ordner kann er git nicht benutzen (10.9), unter `.claude/` und `.github/` darf er nicht schreiben (12.5), und ein Befehl hat dort drei Minuten. Jede Änderung liefe am Ablauf aus Abschnitt 10 vorbei.
2. Was fehlt, ist die Arbeit, für die der Ablauf gebaut ist: 97 von 110 Sätzen ohne Regel (13.5), also viele kleine Aufträge.
3. Dieser Chat ist so lang, dass er seinen Stand selbst nur noch aus den Dateien hat. Eine Sitzung in Claude Code, die dieselben Dateien liest, weiß dasselbe, sobald 13.3 erledigt ist.
4. Fehler in der Kette zeigt nur ihr Gebrauch, und sie sind am billigsten, solange der Vault 48 Notizen hat.

Gegenpositionen:

- Erst hier fertig entwerfen (NF bis NI, v0.3, v5, Schlussprüfung), dann wechseln. Dafür: Es war das Ziel dieser Sitzung, und nichts hinge an Technik, die nie gelaufen ist. Dagegen: `ADR-0004` Satz 4 will Entwurf und Formalisieren zusammen, und durch die Verbindung zum Ordner geht das nur langsam; nach Punkt 2 entstünde v0.3 ohnehin im Vault.
- Beides nebeneinander: hier entscheiden, dort bauen. Dagegen: zwei Orte für einen Stand, und jede Entscheidung bräuchte einen Boten.

Was gegen den Wechsel spricht und bleibt: Die Kette ist auf Johannes' Rechner nie gelaufen (12.5). Die erste Sitzung dort ist deshalb eine Probe und noch keine Arbeit (13.4). Fable kann je nach Tarif über Guthaben abgerechnet werden (Abschnitt 7).

### 13.3 Was nur in diesem Chat liegt

Gefunden bei der Durchsicht des Arbeitsbereichs am 04.12.2026. Der Arbeitsbereich bleibt nicht, wenn der Chat endet.

| Was | Wo es jetzt liegt | Wer im Ordner darauf verweist | Vorschlag |
| --- | --- | --- | --- |
| Architektur-Blueprint v4 | Claude Doc. Die Kopie im Arbeitsbereich ist vom 24.11. und älter als das Doc: Ihr Abschnitt 16 heißt "Offene Punkte"; zitiert wird Abschnitt 16 "Entwicklungsprozess" mit dem Stand vom 30.11. [31] | `ADR-0007`, `ADR-0008`, `PRD`, `conventions.md`, diese Datei | aus dem Doc holen: `docs/brainstorming/blueprint-v4.md` (Punkt 25) |
| Sprachspezifikation v0.2 | Claude Doc. Die Kopie im Arbeitsbereich ist vom 24.11. und mit dem Doc nicht verglichen | Quelle von `READ-01` bis `READ-03`, `NR-14` und `NR-15`; `PRD` | aus dem Doc holen: `docs/brainstorming/spec-v0.2.md` (Punkt 25) |
| `AGENTS.md`, Entwurf 0.1 für die Zeit mit Code (158 Zeilen) | Arbeitsbereich | `AGENTS.md`: "Draft 0.1 (code, tests, pull requests, licences) comes back then." | `docs/brainstorming/agents-draft-0.1.md` |
| zehn Berichte vom 23. bis 25.11.2026, zusammen 515 KB: Recherchen zu Lichtpult, Show-Control, Videomischern, Croquet, Storytold und Tangency; Reviews zu Architektur, Crates für Grafik und Crates für das System; die Rust-Landschaft | Arbeitsbereich | niemand | `docs/research/`, unverändert |
| die Machbarkeitsprobe in Fassung 1 und 2: Prüfer, Gegenprobe, Berichte | Arbeitsbereich; Fassung 2 ist als Zip verschickt | `formal.md` Abschnitte 0a, 9 und 15.6 stützen sich auf den Prüfer der Fassung 2 | `docs/brainstorming/probe/` |

Nicht vorgeschlagen: frühere Fassungen dieser Datei und von `formal.md`, die früheren Proben des Aufbaus (ihr Inhalt steht im Ordner), Blueprint v3 und die Kopien fremder Repositories.

### 13.4 Reihenfolge

1. Dieser Chat, vor dem ersten Commit: legt in den Ordner, was 13.3 nennt; trägt in `docs/index.md` einen Abschnitt "Stand" ein, der sagt, wo das Vorgehen steht und wo die offenen Punkte liegen, die noch keine Notizen sind und deshalb in `queue` fehlen (`kern.md` 10.3, `nf-abschluss.md` Abschnitt 6, `formal.md` Abschnitte 9 und 11, Abschnitt 8 dieser Datei); trägt die Entscheidung über 13.2 als `ADR-0009` ein, wenn Johannes sie trifft.
2. Johannes: entpackt `fugator-claude-github.zip` in den Ordner, lässt `python model/spec.py check` laufen, bis es mit `Result: ok` endet, macht den ersten Commit und nennt den Zweig `main` (12.5).
3. Die erste Sitzung in Claude Code prüft die Kette und ändert nichts: `check`, `selftest.py` und `mutation.py` unter Windows; `/memory` nennt `AGENTS.md`; `/` bietet die zwölf Skills; nach `@` stehen die zwei Rollen als `worker (agent)` und `reviewer (agent)` in der Auswahl [34]; Obsidian zeigt unter `index` die vier Tabellen. Berichtigt am 07.12.2026: Hier stand `/agents` für die zwei Rollen. Der Befehl listet seit Claude Code 2.1.198 nichts mehr auf und nennt nur noch den Ordner [34].
4. Der erste Auftrag von Anfang bis Ende braucht das Repository bei GitHub und `gh`: Issue, Zweig, Pull Request, `risk`, Prüfer, Merge durch Johannes. Als erste Aufträge bieten sich die zwei Befunde aus 13.6 an: Sie sind klein und echt, und der erste bringt den Korpus als ständige Prüfung.
5. Danach die Entscheidung über `ADR-0001` und `ADR-0006` bis `ADR-0008`. Dann läuft die Arbeit auf zwei Gleisen: Arbeiter ziehen den entschiedenen Bestand kapitelweise in Regeln um, und mit Johannes werden die offenen Gruppen entschieden.

### 13.5 Stand der Formalisierung am 04.12.2026

Aus `check`, `gaps` und `sources`; im Arbeitsbereich und im Ordner derselbe Stand.

- Im Vault stehen 48 Notizen, darunter 22 Regeln (16 mit einem Wortlaut aus Entschiedenem, alle `proposed`; 6 Auslegungen), 3 offene Fragen, 1 Zusage und 2 Annahmen in 8 Kapiteln. Abgenommen ist kein Kapitel, und keine Regel ist `decided`.
- Von den 110 nummerierten Sätzen in `kern.md` haben 13 eine Regel:

| Abschnitt von `kern.md` | Sätze | mit Regel |
| --- | --- | --- |
| 2 Schreibweise | 13 | 2 |
| 3 Definitionen und Typen | 9 | 0 |
| 4 Zustand (4.1 `prev`: 8 von 9; 4.2: 1 von 5; 4.4 bis 4.6: 0 von 13) | 27 | 9 |
| 5 Sammlungen und Schleifen | 9 | 0 |
| 6 Raster und GPU | 19 | 0 |
| 7 Takte und Islands | 20 | 2 |
| 8 Übergänge im Programm | 5 | 0 |
| 10.2 Kleine Entscheidungen | 8 | 0 |

- Die 110 sind zu niedrig gegriffen. Nicht gezählt ist, was `kern.md` in Tabellen sagt (Abschnitte 1, 5.1 und 9), und nicht gezählt sind die Sätze der Abschlussdateien, die `kern.md` nur nennt: `nd-abschluss.md`, `ne-abschluss.md` und `nf-abschluss.md` haben zusammen 673 KB, `kern.md` hat 73 KB.
- Das Modell kennt 3 der 17 Kernformen (`let`, `if`, `prev`; `kern.md` 1.1 mit `catch`), sechs Operatoren als Gerüst (`+`, `-`, `*`, `<`, `=`, `not`), ganze Zahlen und Wahrheitswerte. `(let [n (+ (prev n 0) 1)] n)` ergibt 1, 2, 3, 4.
- Von 18 Zusagen (`formal.md` Abschnitt 5) steht eine im Vault und wird geprüft: `ZS-10`, an 12 144 Fällen. Von 8 Annahmen (`formal.md` Abschnitt 3) stehen 2 im Vault.
- Das Modell sind 469 Zeilen Python in den Notizen mit 94 Beispielen. Das Werkzeug unter `model/` hat 2 212 Zeilen. Gebaut ist bisher vor allem die Maschine.
- Von 72 032 kleinen Programmen haben 15 700 einen Fehler, 3 036 sind ganz bestimmt, und bei 53 296 bleibt das Modell stehen, weil etwas fehlt (ein Name der Bibliothek, eine Signatur, `NR-15`, `NR-11`).
- Vom Einstieg aus `formal.md` Abschnitt 12 ist Schritt 1 des Interpreters gebaut. Gefunden hat er, was `formal.md` 15.6 nennt: zwei neue Fragen (`NR-14`, `NR-15`) neben `NR-11`, sechs Auslegungen, vier Stellen, an denen Prüfer und Modell verschieden lesen, und einen Mangel am Modell. Der Automat für die Zustellung zwischen zwei Islands ist nicht gebaut.

### 13.6 Probe am Korpus am 04.12.2026: zwei Befunde, nicht behoben

Gelaufen ist `python model/spec.py run DATEI` für alle 82 `.fuga` unter `korpus/`: 41 Programme, 15 Dateien des Projekts und 26 Fehlerfälle. Im Arbeitsbereich, mit Python 3.13.

- Gelesen werden alle 82, ohne Meldung der Zeichenebene (`READ-01` bis `READ-03`).
- Ausgerechnet wird keine. 70 enden mit `not determined  library: Operator module`.
- In 7 der 41 Programme meldet das Modell einen Kreis ohne `prev` (`E-KAUSAL-01`), zusammen neunmal und jedes Mal zu Unrecht. Achtmal steht dort `(let [strokes (port world strokes)] …)` oder dasselbe mit einem anderen Namen (`01`, `04`, `15`, `17`, `33`, `36` zweimal, `38`): Das zweite `strokes` nennt einen Port und keinen Namen des `let`. Einmal ist es `(fn [p i] …)` im Wert von `p` (`17`): Den Parameter kennt das Modell nicht. Bei `01` steht die Meldung allein, ohne ein "nicht bestimmt".
- Von den 26 Fehlerfällen bekommen 4 ihren Code (`F01`, `F02`, `F13`, `W04`), `F12` bekommt einen anderen (`E-KAUSAL-01` statt `E-KAUSAL-02`), und 21 bekommen keine Meldung.

Befund 1, am Modell: Es urteilt über Namen auch unter Formen, die es nicht kennt, und liest dort jede Stelle als Ausdruck. Das widerspricht dem Grundsatz, dass das Modell stehen bleibt, wo es nichts weiß (`AGENTS.md` Regel 5). Die kleinen Programme trifft es nicht, weil sie nur aus `let`, `if`, `prev`, den Operatoren und Namen bestehen; die Zahlen aus 13.5 bleiben. Vorschlag, nicht umgesetzt: Unter einer Form, die das Modell nicht kennt, urteilt es nicht. Dazu ein Treiber, der den Korpus bei jedem `check` mitlaufen lässt: Ein Programm bekommt keinen Fehler, ein Fehlerfall bekommt seinen Code oder "nicht bestimmt".

Befund 2, am Werkzeug: `run` stürzt ab, wenn statt eines Pfads der Text eines Programms übergeben wird und der Text länger ist als ein Dateiname. `Path(given).is_file()` wirft dann `OSError` ("File name too long"; Linux, Python 3.13). Mit dem Pfad der Datei läuft es.

Beide sind nicht behoben. Das Werkzeug ist der Richter (`AGENTS.md` Regel 18), und eine Änderung an Urteilen, die das Modell schon gibt, ist nach 10.5 Klasse B.

### 13.7 Entschieden und erledigt am 09.12.2026

Johannes, 09.12.2026, zu den drei Sätzen aus 13.2 und zu dem, was vor dem ersten Commit noch in den Ordner kommt: "das ist doch irgendwie klar ... ab jetzt arbeite ich nur noch in code ... ist ja egal wo wir gestartet sind". Er hat beides zusammen zitiert und bestätigt. Einzeln genannt hat er das Arbeiten in Claude Code und dass der Anfang im Chat nicht zählt; "nach `AGENTS.md`" in Satz 2 hat er nicht einzeln genannt. Die Namen und Orte der Dateien unten hat dieser Chat gesetzt.

Stand im Ordner vor dem Schreiben: Johannes hat `fugator-claude-github.zip` entpackt (20 Dateien unter `.claude/`, 9 unter `.github/`), `check` endet mit `Result: ok`, einen Commit gibt es nicht, und der Zweig heißt `master`.

| Was | Wo es jetzt liegt | Anmerkung |
| --- | --- | --- |
| die Entscheidung | `docs/decisions/ADR-0009.md` | entschieden, versiegelt (`sha256-84ed6b9128f13873`) |
| Architektur-Blueprint v4 | `docs/brainstorming/blueprint-v4.md` | aus dem Doc, Revision 64, 75 224 Bytes |
| die Zeichnung aus Abschnitt 2 des Blueprints | `docs/brainstorming/blueprint-v4-architecture.svg` | aus dem Code der Zeichnung im Doc, mit festen Farben |
| Sprachspezifikation v0.2 | `docs/brainstorming/spec-v0.2.md` | aus dem Doc, Revision 68, 64 269 Bytes, unverändert |
| `AGENTS.md`, Entwurf 0.1 | `docs/brainstorming/agents-draft-0.1.md` | unverändert |
| zehn Berichte vom 23. bis 25.11.2026 | `docs/research/` | unverändert |
| Machbarkeitsprobe, Fassung 1 | `docs/brainstorming/probe/v1/` | 3 Dateien |
| Machbarkeitsprobe, Fassung 2 | `docs/brainstorming/probe/v2/` | 86 Dateien, wie im verschickten Zip; darunter 79 Programme unter `neu/`, die es sonst nirgends gibt |
| Stand | `docs/index.md`, Abschnitt "Stand" | nennt, was wartet und noch keine Notiz ist |

Was dabei anders ist, als 13.3 es ankündigt:

- Der Export des Blueprints nahm vier Dinge nicht mit: An drei Stellen (Abschnitte 1, 9 und 17) stand für den Verweis auf die Sprachspezifikation das Wort "Doc", und die Zeichnung in Abschnitt 2 war ein Platzhalter. Die drei Verweise zeigen jetzt auf `spec-v0.2.md`, und die Zeichnung ist eingebunden. Sonst ist der Text der des Docs.
- Die drei Dateien aus dem Chat tragen oben Eigenschaften mit Herkunft und Datum; bei `agents-draft-0.1.md` steht dort, dass er nicht gilt.
- Die Zeichnung trägt eine Herkunftsangabe (C2PA), die beim Übertragen angehängt wurde: ein Element `<metadata>` am Ende der Datei, 7,7 KB. Das Bild ist dasselbe.
- Die Kopien vom 24.11. im Arbeitsbereich weichen von den Docs ab (`diff`: 352 Zeilen beim Blueprint, 87 bei der Spezifikation) und sind nicht übernommen.

Geprüft: im Arbeitsbereich vor dem Schreiben `check` mit `Result: ok` und 4 von 4 Siegeln, `selftest.py` mit 54 von 54 Mängeln und 22 von 22 Klassen. Im Ordner nach dem Schreiben: 105 Dateien mit denselben Prüfsummen wie die abgeschickten, `check` mit `Result: ok` und 4 von 4 Siegeln, `queue` mit 32 Einträgen, `sources` weiter 13 von 110, und `selftest.py` zum ersten Mal dort (Python 3.10.12) mit 54 von 54 und 22 von 22.

Offen bleibt für Johannes: `python model/spec.py check` unter Windows, der erste Commit, der Zweig `main` (13.4 Nummer 2), dann die erste Sitzung in Claude Code (13.4 Nummer 3). Mit dem ersten Commit schreibt dieser Chat nicht mehr in den Ordner.

## Quellen

1. Michael Nygard: [Documenting Architecture Decisions](https://cognitect.com/blog/2011/11/15/documenting-architecture-decisions) (2011)
2. Martin Fowler: [Architecture Decision Record](https://www.martinfowler.com/bliki/ArchitectureDecisionRecord.html)
3. [MADR](https://adr.github.io/madr), Vorlage für Entscheidungen in Markdown; [Eigenschaften im Kopf der Datei](https://adr.github.io/madr/decisions/0013-use-yaml-front-matter-for-meta-data.html)
4. arc42: [Abschnitt 9, Architekturentscheidungen](https://docs.arc42.org/section-9/)
5. [EIP-1](https://eips.ethereum.org/EIPS/eip-1): Zweck und Ablauf der Ethereum Improvement Proposals
6. Doorstop: [Anforderungen als Dateien in der Versionsverwaltung](https://github.com/jacebrowning/doorstop/blob/develop/docs/reference/item.md)
7. Rust Reference, Leitfaden: [Regeln](https://rust-lang.github.io/reference/dev-guide/rules/index.html), [Kennungen in Tests](https://rust-lang.github.io/reference/dev-guide/rules/test-annotations.html), [Stand der Abdeckung](https://doc.rust-lang.org/reference/test-summary.html)
8. DITA: [Topic-based authoring](https://www.oxygenxml.com/dita/styleguide/Authoring_Concepts/c_Topic_Based_Authoring.html)
9. zettelkasten.de: [The Principle of Atomicity](https://zettelkasten.de/atomicity/)
10. [Diátaxis](https://diataxis.fr/)
11. Atlassian: [Product requirements document](https://www.atlassian.com/agile/product-management/requirements)
12. GitHub: [Spec-driven development with AI](https://github.blog/ai-and-ml/generative-ai/spec-driven-development-with-ai-get-started-with-a-new-open-source-toolkit/); Thoughtworks Technology Radar: [OpenSpec](https://www.thoughtworks.com/radar/tools/openspec)
13. [UOOR: Seamless and Traceable Requirements](https://arxiv.org/pdf/2502.18617) (arXiv 2502.18617; dort die Merkmale guter Anforderungen nach ISO/IEC/IEEE 29148)
14. Obsidian, Hilfe: [Bases](https://obsidian.md/help/bases), [Syntax der Bases](https://obsidian.md/help/bases/syntax), [Eigenschaften](https://obsidian.md/help/properties), [Einbetten](https://obsidian.md/help/embeds), [wie Obsidian Daten ablegt](https://obsidian.md/help/Files+and+folders/How+Obsidian+stores+data)
15. Obsidian-Forum: [Ordner ganz vom Einlesen ausnehmen](https://forum.obsidian.md/t/ignore-exclude-completely-files-or-a-folder-from-all-obsidian-indexers-and-parsers/52025?page=4)
16. Fehlerberichte zu Namen mit Punkt: [Graphify 3904](https://github.com/Graphify-Labs/graphify/issues/3904), [basalt 817](https://github.com/erikjuhani/basalt/pull/817)
17. [agents.md](https://agents.md/): das Format und seine Fragen und Antworten
18. Augment Code: [AGENTS.md vs CLAUDE.md](https://www.augmentcode.com/guides/agents-md-vs-claude-md) (08.09.2026; dort auch, wer das Format pflegt)
19. Zur Unterstützung in Claude Code ab 2.1.277, mit dem Wortlaut des Änderungsprotokolls: [eesel](https://www.eesel.ai/blog/claude-code-agents-md), [dev.to](https://dev.to/clogmeter/does-claude-code-read-agentsmd-1hci). Die Seite von Anthropic selbst ist seit der vierten Fassung gelesen [32]
20. [Agent Skills, Spezifikation](https://agentskills.io/specification.md)
21. Claude Code und `.agents/skills/`: [Bitte 31005](https://github.com/anthropics/claude-code/issues/31005), [Messung vom 19.09.2026](https://prepublish.ai/guides/install-agent-skills-claude-cursor-codex)
22. CodeAlta: [Handbuch](https://codealta.io/docs/), [welche Dateien eines Projekts es liest](https://codealta.io/docs/copilot-layout)
23. Obsidian: [Skills für Agenten](https://raw.githubusercontent.com/kepano/obsidian-skills/HEAD/README.md)
24. Arize: [What Is AGENTS.md?](https://arize.com/glossary/agents-md/)
25. [Trunk Based Development](https://trunkbaseddevelopment.com/)
26. Claude Code: [parallele Sitzungen in Worktrees](https://code.claude.com/docs/en/worktrees)
27. GitHub: [Approving a pull request with required reviews](https://docs.github.com/en/pull-requests/how-tos/review-pull-requests/approving-a-pull-request-with-required-reviews)
28. GitHub: [About protected branches](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches), [Regeln für Rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/available-rules-for-rulesets)
29. GitHub Actions: [actions/checkout](https://github.com/actions/checkout), [actions/setup-python](https://github.com/actions/setup-python)
30. Claude Code: [Freigaberegeln für GitHub](https://code.claude.com/docs/en/approvals-github-rules)
31. Blueprint v4, Abschnitt 16 "Entwicklungsprozess" und Abschnitt 11 (Claude Doc, Stand 30.11.2026)
32. Claude Code: [CLAUDE.md und AGENTS.md](https://code.claude.com/docs/en/memory.md)
33. Claude Code: [Skills](https://code.claude.com/docs/en/skills.md)
34. Claude Code: [Subagenten](https://code.claude.com/docs/en/sub-agents.md)
35. Claude Code: [Modelle einstellen](https://code.claude.com/docs/en/model-config.md)
36. Claude Code: [Berater](https://code.claude.com/docs/en/advisor.md)
37. Claude Code: [mehrere Agenten zugleich](https://code.claude.com/docs/en/agents.md)
38. Claude Code: [Berechtigungen](https://code.claude.com/docs/en/permissions.md)
39. Claude Code: [GitHub Actions](https://code.claude.com/docs/en/github-actions.md)
40. Claude Code: [Verzeichnis der Anleitung](https://code.claude.com/docs/llms.txt)
41. Obsidian: [Skills für Agenten, Repository](https://github.com/obsidianmd/obsidian-skills), Stand `9c9560a870fd490b0e1a847f2c8401a50e2d931d` vom 26.11.2026, Lizenz MIT (dort `LICENSE`)
