---
status: Entwurf
date: 2026-11-30
---
# Vorbilder für Fuga: woran wir uns orientieren können

Recherche vom 30.11.2026. Geordnet nach den Gruppen, die noch offen sind. Zu jedem Vorbild steht, was es ist, was wir übernehmen könnten und wo es nicht passt. Lustre, Lucid Synchrone und Futhark als Ganzes standen schon fest und fehlen hier.

## Identität und Hot-Swap (Gruppe ND)

### Jetpack Compose und React
- Compose nennt sein Prinzip "positional memoization": Gemerkt wird nach den Argumenten und zusätzlich danach, wo im Aufrufbaum der Aufruf steht. Das ist genau unsere Identität der Aufrufstelle. Quelle: [How Compose works](https://android.googlesource.com/platform/frameworks/support/+/2435c8283887ff3b5fe818c44d03f7fc079e2c87/compose/runtime/design/how-compose-works.md)
- Für Elemente in Schleifen gibt es `key`: Zustand und Identität hängen dann an den Daten und nicht an der Position. Das ist unser `:key`. Quelle: [Lifecycle of composables](https://developer.android.com/develop/ui/compose/lifecycle?hl=en)
- React Fast Refresh behält beim Ändern des Codes den lokalen Zustand, kennt eine Anweisung im Quelltext, die das Neuaufsetzen erzwingt (`// @refresh reset`), und behält den Zustand nach einem Laufzeitfehler nur, wenn der Fehler nicht beim Rendern auftrat. Quellen: [Next.js Fast Refresh](https://nextjs.org/docs/architecture/fast-refresh), [React Native Fast Refresh](https://reactnative.dev/docs/next/fast-refresh)
- **Für uns:** Beide leben seit Jahren mit "Position plus Schlüssel" und ohne IDs im Text. Übernehmen: eine Markierung im Quelltext für "hier immer neu beginnen"; feste Regeln, wann Zustand nach einem Fehler bleibt.
- **Passt nicht:** Dort ist Zustand billig und Verlust harmlos. Bei uns ist es Julias Leinwand.

### Unison
- Jede Definition wird über den Hash ihres Syntaxbaums identifiziert; Namen sind nur Beiwerk zu diesem Hash, und Umbenennen bricht nichts. Quellen: [The big idea](https://unison-lang.org/docs/the-big-idea), [The Register 2019](https://www.theregister.co.uk/2019/09/26/unison_programming_language?ref=refind), [GitHub](https://github.com/unisonweb/unison)
- **Für uns:** Die Regel "umbenannt ist, was nach dem Umbenennen denselben Ausdruck hat" lässt sich als Hash-Vergleich bauen. Operatoren und Zellen könnten neben dem Namen einen Inhalts-Hash tragen.
- **Passt nicht:** Unison gibt die Textdatei als Wahrheit auf. Das wollen wir nicht.

### Erlang/OTP
- Zwei Fassungen eines Moduls können zugleich geladen sein, und für den Zustand gibt es die Rückruffunktion `code_change`, die den alten Zustand in den neuen überführt. Quellen: [Hot Code Reloading in Elixir](https://dev.to/appsignal/hot-code-reloading-in-elixir-6ei), [Hot Code Loading & Upgrades](https://www.coddykit.com/courses/erlang_otp/hot-code-loading-upgrades-2219144.md)
- **Für uns:** Vorbild für ND-2 (Migrationsfunktion pro Typ) und ND-3 (alte Fassung bleibt geladen, Rückfall möglich).

## Rechnen nur bei Änderung (Gruppe NF)

### Salsa
- Rust-Bibliothek für inkrementelles Rechnen: Eine Funktion läuft nur neu, wenn ihr Ergebnis gebraucht wird und sich etwas geändert hat, wovon sie abhängt. Liefert die neue Rechnung dasselbe Ergebnis wie vorher, werden die Abhängigen nicht neu gerechnet. Quellen: [Salsa overview](https://salsa-rs.github.io/salsa/overview.html), [rustc: incremental compilation](https://rust.googlesource.com/rustc-guide/+show/refs/heads/master/src/queries/incremental-compilation.md)
- **Für uns:** Das Verfahren für "der Baum hängt nur an zwei Controls". Der frühe Abbruch bei gleichem Ergebnis ist der wichtige Teil. Auch für den Compiler selbst brauchbar.

### Use.GPU und Live
- Steven Wittens' deklarative, reaktive Bibliothek für WebGPU. Darunter liegt "Live", ein Nachbau des React-Kerns als Laufzeit, die nur das Nötige neu rechnet. Quellen: [usegpu.live](https://usegpu.live), [The GPU Banana Stand](https://acko.net/blog/the-gpu-banana-stand/), [@use-gpu/live](https://www.npmjs.com/package/@use-gpu/live)
- **Für uns:** Das nächste Geschwister im Geist: funktional, inkrementell, GPU. Lesenswert vor allem, wie dort Passes und Shader-Bausteine aus einem reaktiven Baum entstehen.
- **Passt nicht:** Kein Zeitmodell, kein Replay, JavaScript.

## Takte, Verteilung, Cluster (Gruppen NB, NL)

### Rhine
- Haskell-Bibliothek für reaktive Programme mit Takten im Typ. Sie trennt drei Dinge: Takt, Ablaufplanung und Umtasten zwischen Takten. Für das Umtasten gibt es fertige Puffer: letzten Wert halten, alle sammeln, Schlange, Interpolation. Quellen: [Rhine, Haskell Symposium 2018](https://users.cs.northwestern.edu/~robby/icfp2018/icfpws18haskell/icfpws18haskellmain-id27-p.pdf), [Modulliste](https://hackage-origin.haskell.org/package/rhine)
- **Für uns:** Bestätigt E15 fast wörtlich (`:latest`, `:all`, `:interpolated`). Rhine zeigt außerdem, dass eine Ereignisquelle selbst ein Takt sein kann. Das ist die allgemeine Form von `every-when`.
- **Passt nicht:** Takte im Typ sind bei uns bewusst versteckt.

### Lingua Franca
- Koordinationssprache aus Berkeley für "Reactors": deterministische Akteure mit Ports und logischer Zeit. Jedes Ereignis trägt eine Marke aus Zeitstempel und Mikroschritt und wird in dieser Ordnung verarbeitet. Verbindungen können eine Verzögerung tragen. Eine "physical action" ist die Grenze zwischen unvorhersehbarer Gerätezeit und der logischen Zeit. Verteilte Teile laufen als eigene Prozesse mit abgeglichener logischer Zeit. Quellen: [Xronos](https://arxiv.org/pdf/2207.09555), [GNSS-Pipeline mit LF](https://arxiv.org/pdf/2606.31415), [Dissertation Lohstroh](https://www2.eecs.berkeley.edu/Pubs/TechRpts/2020/EECS-2020-235.pdf)
- **Für uns:** Unsere Islands sind im Grunde Reactors. Übernehmen könnten wir den Mikroschritt für die Ordnung bei gleicher Zeit und die Fristen (Deadlines) als Sprachmittel. Die Arbeiten zur verteilten Ausführung sind die beste Vorlage für L5.
- **Passt nicht:** Die Logik in den Reactors ist dort fremder Code (C, Rust), keine eigene Sprache.

### Croquet (TeaTime)
- Islands werden gleich gehalten, indem die Rechnung repliziert wird und nicht der Zustand: Dieselben Nachrichten laufen überall in derselben Reihenfolge. Ein Verteiler stempelt die Nachrichten mit Zeit und gibt den Takt vor. Quellen: [Archipelago (HPI)](https://hpi.de/hirschfeld/publications/media/SecklerHirschfeld_2014_ArchipelagoAResearchPlatformForComponentInteractionInDistributedApplications_AuthorsVersion.pdf), [Patent US11909517](https://patents.google.com/patent/US11909517)
- **Für uns:** Herkunft unseres Island-Begriffs und der Server-Sequenz. Zwanzig Jahre Erfahrung mit Nachzüglern und Snapshots.

## Zeit, Springen, Abläufe (Gruppe NI, NK)

### TidalCycles
- Ein Muster ist eine Funktion von einer Zeitspanne auf die Ereignisse darin. Auch stetige Verläufe sind Funktionen der Zeit. Quellen: [What is a pattern?](https://userbase.tidalcycles.org/What_is_a_pattern%3F.html), [Sound.Tidal.Core](https://hackage.haskell.org/package/tidal-1.7.1/candidate/src/src/Sound/Tidal/Core.hs)
- **Für uns:** Was als Funktion der Zeit geschrieben ist, springt von selbst richtig (N29). Spuren, Modulatoren und Sequenzen sollten diese Gestalt haben: "gib mir die Ereignisse zwischen t1 und t2". Dann brauchen nur echte Simulationen Vorspulen.

### ossia score
- Formalismus der "interactive scores": zeitliche Objekte mit festen und beweglichen Beziehungen, verschachtelt, mit Stellen, an denen der Ausführende eingreift, und bedingten Verzweigungen. Er verbindet die feste Zeitachse mit der Cue-Liste. Quellen: [Extension of Interactive Scores](https://arxiv.org/pdf/1510.03090), [OSSIA, TENOR 2015](https://hal.archives-ouvertes.fr/hal-01245957)
- **Für uns:** Wir haben Timeline und Cues als zwei Kerne. Hier ist ein Modell, das beide als eines fasst. Vor der Entscheidung in NK ansehen.

### Zélus
- Erweitert eine Sprache wie Lustre um Differentialgleichungen. Ein Typsystem und die Kausalitätsprüfung sorgen dafür, dass Sprünge nur an Nulldurchgängen geschehen. Quellen: [Zélus, HSCC 2013](https://www.di.ens.fr/~pouzet/bib/hscc13.pdf), [HAL](https://hal.archives-ouvertes.fr/hal-00909029)
- **Für uns:** Später, falls Physik mit stetiger Zeit (Federn, Pendel) eine eigene Form bekommen soll. Zeigt, dass es ohne Bruch mit dem Kern geht.

## GPU und Kosten (Gruppe NC, erledigt, aber mit offener Sorge "kluger Compiler")

### Halide
- Trennt den Algorithmus vom "Schedule": Was gerechnet wird, steht getrennt davon, in welcher Reihenfolge und mit welchem Zwischenspeicher. Zum Schedule gehören Kacheln, Verschmelzen, Neurechnen gegen Speichern, Vektorisieren, Parallelität. Den Schedule zu ändern verlangt keine Änderung am Algorithmus. Quellen: [CACM 2018](https://cacm.acm.org/?p=93590), [PLDI 2012](https://people.csail.mit.edu/jrk/halide12/halide12.pdf), [Wikipedia](https://en.wikipedia.org/wiki/Halide_(programming_language))
- **Für uns:** Die Antwort auf das Risiko, uns auf einen klugen Compiler zu verlassen. Statt zu hoffen, dass er richtig verschmilzt, kann der Autor es getrennt vom Programm ansagen: hier Zwischenergebnis halten, hier verschmelzen, dies in halber Auflösung. `explain` zeigt, was gewählt wurde, der Schedule überschreibt es.

### Futhark, Uniqueness Types
- Ein `*` am Parameter sagt, dass die Funktion das Array verbraucht; der Aufrufer darf es danach nicht mehr benutzen. So ist Ändern an Ort und Stelle statisch sicher. Die Autoren nennen das Zusammenspiel mit anderen Sprachmitteln selbst problematisch. Quellen: [In-place updates](https://futhark-lang.org/examples/inplace.html), [Blog 2022](https://futhark-lang.org/blog/2022-06-13-uniqueness-types.html)
- **Für uns:** Die statische Alternative zu E8 (Referenzzähler zur Laufzeit). Die Erfahrung dort stützt unsere Wahl.

### Faust
- Funktionale Sprache für Signalverarbeitung mit Blockdiagramm-Algebra: Signale sind Funktionen der Zeit, Prozessoren Funktionen darauf. Der Text ist dem Sinn nach ein Blockdiagramm. Der Compiler übersetzt nicht das Diagramm, sondern das, was es rechnet. Quellen: [Wikipedia](https://www.wikipedia.com/wiki/FAUST), [Faust Syntax](https://faustdoc.grame.fr/manual/syntax/), [Block-diagram algebra](https://allstar.jhuapl.edu/repo/p1/i386/faust/doc/faust-soft-computing.pdf.gz)
- **Für uns:** Vorbild für den Sample-Takt (E13) und Beleg, dass "Text gleich Graph" mit wenigen Verknüpfungsoperatoren geht. Faust kann nach Rust übersetzen; ein Faust-Operator wäre ein möglicher Ausweg (Gruppe NJ).

## Die fünf, die ich zuerst lesen würde

1. Compose und React Fast Refresh, vor ND.
2. Halide, wegen des Schedule als Antwort auf das Compiler-Risiko.
3. Rhine, als Gegenprobe zu E13 bis E15.
4. Lingua Franca, als Vorlage für Cluster und Fristen.
5. TidalCycles und ossia score, vor NI und NK.

## Nicht recherchiert

Extempore, Cmajor, Céu, Scade 6, Koka (Perceus), Adapton, Niagara, Slang. Sie standen auf meiner Liste; ich habe sie in diesem Durchgang nicht nachgeschlagen.

## Nachtrag: Algorithmen für den Abgleich zweier Programmfassungen (für ND-1)

| Algorithmus | Kern | Für uns |
| --- | --- | --- |
| GumTree (2014) | Drei Phasen: von oben die größten gleichen Teilbäume zuordnen; von unten Eltern zuordnen, deren Nachkommen schon zugeordnet sind; danach in zugeordneten Paaren weitersuchen. Erkennt Verschiebungen. [Folien ICSE 2024](https://www.labri.fr/perso/falleri/img/slides/icse24.pdf), [TU Delft](https://pure.tudelft.nl/admin/files/247336739/Scalable_Structural_Code_Diffs_final.pdf) | Die Phase von unten fehlte uns: Sie erkennt "umbenannt und geändert". |
| truediff (PLDI 2021) | Behandelt Teilbäume als Ressourcen, die genau einmal verwendet werden; lineare Laufzeit; typsicher. [Paper](https://www.pl.informatik.uni-mainz.de/files/2021/03/truediff.pdf) | Grundsatz: Jede alte Stelle wird höchstens einmal vergeben. |
| React, Abgleich | O(n) mit zwei Annahmen: anderer Typ heißt anderer Baum; Schlüssel kennzeichnen stabile Kinder. [Doku](https://legacy.reactjs.org/docs/reconciliation.html) | Bestätigt "anderer Operator ist neu". |
| git, Umbenennungen | Erst exakter Inhalt, dann Ähnlichkeit ab 50 % nur unter dem Rest; nichts wird gespeichert. [JGit](https://gerrit.googlesource.com/jgit/+/978535b09080edcc01302e80b37b9e1263c21db3), [Erklärung](https://halyph.github.io/blog/2026/2026-01-31-git-content-similarity) | Bestätigt die Reihenfolge exakt vor ähnlich. |
| Kitsune (DSU für C) | Ganzes Programm wird an ausdrücklichen Update-Punkten getauscht; Zustand über geschriebene Umwandlungen. [TOPLAS 2014](https://www.cs.umd.edu/~mwh/papers/kitsune-journal.pdf) | Vorbild für ND-2 und ND-3. |
| Compose `movableContentOf` | Ausdrückliches Mittel, damit Zustand an eine neue Stelle mitwandert. [Design-Notiz](https://android.googlesource.com/platform/frameworks/support/+/HEAD/compose/runtime/design/movable-content.md) | Entspricht unserer `:id`. Compose musste es nachrüsten. |
