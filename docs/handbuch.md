# TFTN – Handbuch

*English version: [manual.md](manual.md)*

TFTN („Typst for the Noobs“) ist ein Schreibprogramm für [Typst](https://typst.app) auf macOS und
Windows; unter Linux baut man es selbst (Kapitel 1). Links schreiben Sie, rechts steht sofort die
fertige Seite. TFTN arbeitet ganz ohne Netz; nur wenn Sie ausdrücklich etwas holen (ein Paket, einen
Literatureintrag, die Update-Abfrage), geht eine Anfrage an eine feste Adresse hinaus.

Ihr Text bleibt gewöhnliches Typst. Jedes Dokument lässt sich auch ohne TFTN mit der typst-CLI
übersetzen und ergibt dasselbe PDF.

TFTN ist frei und bleibt es. Wenn es Ihnen die Arbeit erleichtert, können Sie die Entwicklung auf
[Ko-fi](https://ko-fi.com/docatprompt) unterstützen – das nächste Ziel ist eine signierte Mac-App;
mehr dazu am Ende.

## Inhalt

1. [Erste Schritte](#1-erste-schritte)
2. [Die Oberfläche](#2-die-oberfläche)
3. [Schreiben](#3-schreiben)
4. [Werte ändern ohne Code](#4-werte-ändern-ohne-code)
5. [Seite, Titelei und Literatur](#5-seite-titelei-und-literatur)
6. [Pakete aus Typst Universe](#6-pakete-aus-typst-universe)
7. [Importieren und Exportieren](#7-importieren-und-exportieren)
8. [Sichern und Fassungen](#8-sichern-und-fassungen)
9. [Rechtschreibung, Zählen, Fehlermeldungen](#9-rechtschreibung-zählen-fehlermeldungen)
10. [Einstellungen und Tastenkürzel](#10-einstellungen-und-tastenkürzel)
11. [Netz, Updates, Datenschutz](#11-netz-updates-datenschutz)
12. [Kommandozeile](#12-kommandozeile)
13. [KI-Assistenten (MCP)](#13-ki-assistenten-mcp)
14. [TFTN unterstützen](#14-tftn-unterstützen)

## 1. Erste Schritte

**Installieren (macOS):** `TFTN.app` aus der Release-Seite nach `/Programme` ziehen. Die App ist
nicht notarisiert: Beim ersten Start Rechtsklick → „Öffnen“. Die passende typst-CLI liegt bei.

**Windows:** `TFTN-<version>-windows-x64-setup.exe` von der Release-Seite ausführen; er installiert
für den aktuellen Benutzer, ohne Administratorrechte. Der Installer ist nicht signiert: Warnt
SmartScreen, „Weitere Informationen“ → „Trotzdem ausführen“.

**Linux:** Einen fertigen Download gibt es noch nicht; TFTN baut man selbst, in vier Befehlen
(Anleitung in der README unter „Building on Linux“): Systempakete für WebKitGTK, Rust und Node.js
installieren, dann im Quellordner `npm ci`, `cargo xtask typst-holen --nur-host` und
`npx tauri build --bundles deb --config src-tauri/tauri.buendel.json`. Heraus kommt ein `.deb` mit
typst-CLI und Hilfsprogramm, das man mit `sudo apt install ./target/release/bundle/deb/TFTN_*.deb`
installiert (oder mit `--bundles appimage` ein AppImage). Der erste Bau dauert 15 bis 30 Minuten. Wie
unter Windows gelten die Strg-Kürzel. Die Linux-Fassung ist neu und erst wenig von Hand ausprobiert.

**Ausprobieren:** Mit „Öffnen“ → „Dokument öffnen …“ den Ordner `demo/` aus dem Quelltext wählen. Der Beispielartikel
zeigt Formeln, eine Abbildung, eine Tabelle, Fußnoten, Querverweise und Zitate. Ändern ist
ausdrücklich erwünscht.

**Ein neues Dokument anlegen** (anderswo „neues Projekt“): alles über den Knopf **„Neu“** oben rechts.
- „Aus Vorlage …“: Dokumenttyp wählen (Brief, Rechnung, Befund …), Namen vergeben – TFTN legt den
  Dokumentordner an und öffnet ihn. Der übliche Weg.
- „Leeres Dokument“ (Cmd/Strg+N): einfach losschreiben; beim ersten Cmd/Strg+S fragt TFTN nach dem
  Namen und legt den Ordner im Ordner „Dokumente“ an. Auch beim Start ist schon ein solcher leerer
  Entwurf offen.
- „Importieren …“: macht aus einer Word-, Markdown-, LaTeX- oder anderen Datei ein neues Dokument
  (Kapitel 7).

Wieder öffnen über „Öffnen“: die zuletzt geöffneten Dokumente oder „Dokument öffnen …“.

**Dokumenttypen:** Mitgeliefert sind: leeres Dokument, Brief, Rechnung, Befund/Arztbrief, Bericht,
Fachartikel, Fachbuch, Plakat und Lebenslauf, jeweils auf Deutsch und Englisch. Beim Anlegen aus
einer Vorlage und beim ersten Speichern mit Cmd/Strg+S gibt es das Häkchen „Schriften einbinden“: Damit
bringt das Dokument die benutzten Schriften in `fonts/` mit (meist 1 bis 3 MB) und sieht auf jedem
Rechner gleich aus, empfohlen zum Weitergeben und Archivieren. Ohne Häkchen nutzt es die Schriften von
TFTN; einbinden lässt es sich später im Fach „Seite“.

**Sprache eines neuen Dokuments:** Neue Dokumente und der leere Entwurf folgen der Sprache der
Oberfläche – mit englischer Oberfläche entsteht eine englische Vorlage (Silbentrennung,
Rechtschreibung und Beschriftungen wie „Abstract“, „Keywords“ und „References“). Bei jedem
Dokumenttyp mit Formular lässt sich das später umstellen: Fach „Dokument“ → „Sprache“.

**Befunde** enthalten Gesundheitsdaten. Solche Dokumente gehören in keinen Git-Ordner; liegt der
Dokumentordner in einem, warnt das Fach „Dokument“. Alles bleibt auf dem eigenen Rechner – TFTN
schickt nie Text irgendwohin.

**Rechnungen** rechnen Posten, Umsatzsteuer und Gesamtbetrag selbst (je Zeile auf Cent gerundet).
Die Rechnungsnummer vergibst du selbst, fortlaufend und ohne Lücken; TFTN zählt nicht mit, auch
nicht über mehrere Rechner. Ob die Rechnung alle Angaben enthält, die für dich vorgeschrieben sind,
prüfst du selbst. Unter „Steuerbefreiung“ im Fach „Dokument“ lässt sich „Heilbehandlung (§ 6 Abs. 1
Z 19 UStG)“ für ärztliche Leistungen oder „Kleinunternehmer (§ 6 Abs. 1 Z 27 UStG)“ wählen: Dann gibt
es keine Umsatzsteuer, und der passende Hinweis steht unter der Summe (ein eigener Steuerhinweis geht
vor). Das ist keine Steuerberatung.

**Logo und Unterschrift:** Brief, Befund und Rechnung setzen ein Logo in den Kopf (beim Brief und bei
der Rechnung rechts oben über dem Absender, beim Befund links neben dem Namen der Ordination), Brief und
Befund auf Wunsch das Bild der Unterschrift über dem Namen. Im Fach „Dokument“ (Gruppe „Absender“ bzw.
„Ordination“) holt „Bild wählen …“ die Datei ins Dokument – liegt sie noch nicht darin, landet eine
Kopie unter `bilder/` – und trägt den Pfad ein; „Höhe des Logos in cm“ (Standard 1,5) bestimmt die
Größe. Für die Unterschrift eignet sich ein Scan mit durchsichtigem Hintergrund (PNG). Ohne Bild bleibt
wie bisher Platz zum Unterschreiben von Hand. Die Bilder erreicht der Dokumenttyp über die Zeile
`pfad: p => path(p)` in `main.typ` (neue Dokumente haben sie). Ein Dokument, das noch eine ältere
Version des Typs benutzt, setzt unverändert weiter; nach dem Aktualisieren (Fach „Dokument“, siehe
Kapitel 5) zeigt es statt des Bilds einen roten Hinweis, bis die Zeile ergänzt ist, etwa
`#show: brief.with(daten: daten, pfad: p => path(p))`.

**Was ist ein Dokument?** Bei TFTN ist jedes Dokument ein eigener Ordner, der Dokumentordner (andere
Programme nennen so etwas ein Projekt; auf der Kommandozeile und in technischen Texten heißt er
auch so). Darin liegen `tftn.toml`, die Hauptdatei (meist `main.typ`), bei Vorlagen dazu `dokument.toml` (Titelei),
Kapiteldateien, Bilder, die Literaturdatei, die Schriften (`fonts/`) und die benutzten Pakete
(`packages/`). Alles, was das Dokument braucht, liegt im Ordner – er lässt sich kopieren,
synchronisieren und auf einem anderen Rechner ohne Netz weiterbearbeiten.

## 2. Die Oberfläche

- **Kopf:** links das Dokument (der volle Pfad erscheint beim Darüberfahren), rechts „Neu“ (leeres
  Dokument, aus Vorlage, Importieren), „Öffnen“, „Fassungen“, „Export“, das Zahnrad
  (Einstellungen) und „?“ (Über TFTN, F1). In einem schmalen Fenster bleiben nur die Symbole.
- **Über TFTN** („?“, F1 oder am Mac ⌘?) zeigt Version und typst-Version, die Rundgänge (unten), die Links zu
  Projektseite, Handbuch und „Fehler melden“, alle geltenden Tastenkürzel zum Nachschlagen („Kürzel ändern …“ führt in die
  Einstellungen) und die Lizenzen samt mitgelieferten Beilagen; „Lizenztexte zeigen“ öffnet ihren
  Ordner. Ein Link öffnet die Seite nur auf Klick im Standardbrowser (Abschnitt 11).
- **Öffnen** ist ein Menü: „Dokument öffnen …“ wählt einen Ordner mit `tftn.toml` (Cmd/Strg+O geht
  gleich dorthin), darunter stehen die zuletzt geöffneten Dokumente, bis zu zehn, das neueste oben. Der
  volle Pfad erscheint beim Darüberfahren; heißen zwei Dokumente gleich, steht der Ordner darüber leise
  dahinter. Ein Dokument, das gerade nicht erreichbar ist (etwa ein nicht eingebundener Tresor), fehlt
  im Menü, bleibt aber gemerkt. „Liste leeren“ vergisst die Liste; die Dokumente selbst bleiben. Die
  Liste gilt je Rechner.
- **Hinweise** erscheinen in einem Band unter dem Kopf. Kurze Meldungen verschwinden von selbst;
  Fehler und Fragen bleiben, bis man sie mit × schließt oder beantwortet.
- **Fenster wie Export, Neu oder Fassungen** schließen mit ×, Esc oder einem Klick daneben. Hat man
  in einem Dialog schon etwas eingetippt (etwa einen Namen), schließt ihn nur × oder Esc.
- **Editor** (links): Typst-Quelltext mit Hervorhebung. Darüber die Knöpfe „Baustein“, „Zitat“,
  „Gliederung“, „Seite“ und als Symbole „Im ganzen Dokument suchen“ (Lupe), Seitenleiste und Schreibansicht.
- **Reiter** über dem Editor: die Hauptdatei und weitere Kapiteldateien (`.typ`, etwa mit
  `#include "kapitel/eins.typ"` eingebunden). „+“ öffnet eine Kapiteldatei des Dokuments; ein Klick in
  der Vorschau auf Text aus einem Kapitel öffnet dessen Reiter von selbst und springt an die Stelle.
  Schreibt man `#include "kapitel/neu.typ"` für eine Datei, die es noch nicht gibt, legt TFTN sie kurz
  nach dem letzten Tastendruck an, mit einer Überschrift aus ihrem Namen (fehlende Ordner entstehen
  mit); „Öffnen“ im Hinweis oder „+“ bringt sie als Reiter. Zwischenstände beim Tippen eines Pfads
  (etwa `metho.typ` auf dem Weg zu `methode.typ`) räumt TFTN wieder weg, solange niemand hineingeschrieben
  hat. Ein Kapitel sieht die Importe der Hauptdatei nicht; braucht es etwas aus der
  Vorlage, holt es sich das mit einer eigenen `#import`-Zeile.
  Jeder Reiter hat sein eigenes Rückgängig; ein Punkt zeigt, dass er noch nicht gespeichert ist, ×
  schließt ihn (die Datei bleibt im Dokument, die Hauptdatei bleibt immer offen). Die Vorschau zeigt
  stets das ganze Dokument, auch mit ungespeicherten Kapiteln. Gespeichert werden alle Reiter
  zusammen (Cmd/Strg+S oder von selbst nach einer Sekunde). Gliederung, Fach „Hier“, Rechtschreibung
  und Zählen gelten für den aktiven Reiter; Seite, Fassungen, Dokumenttyp und KI-Assistenten (MCP)
  für die Hauptdatei – wer dort etwas ändert, landet dafür in ihrem Reiter.
- **Vorschau** (rechts): die fertigen Seiten. Ein Klick in die Vorschau springt an die Stelle im Text;
  die Vorschau folgt der Schreibmarke. Ein Klick auf eine leere Stelle (Rand, Lücke in einer Tabelle) oder
  ins Literaturverzeichnis tut nichts. Rechtsklick öffnet ein Menü mit „Ändern …“ und „Im Code zeigen“.
  Rechts in der Statuszeile: „Breite“ (Seiten so breit wie die Spalte), „Ganze Seite“, − und + sowie
  die Prozentzahl (ein Klick darauf zeigt die echte Größe). Cmd/Strg + Mausrad oder zwei Finger auf
  dem Trackpad zoomen um den Mauszeiger; ist die Seite breiter als die Spalte, gibt es eine waagrechte
  Laufleiste.
- **Trenner** zwischen Text und Vorschau: Ziehen verteilt die Breite (beide Seiten behalten etwas
  Platz), Doppelklick stellt halb und halb wieder her. Mit der Tab-Taste erreicht, verschieben ihn die
  Pfeiltasten. Die Aufteilung gilt je Rechner.
- **Seitenleiste** (Cmd/Strg+Umschalt+P): Fächer „Hier“, „Einfügen“, „Formel“, „Seite“, „Dokument“,
  „Pakete“. Die Reiter oben sind Symbole; der Name steht nur beim offenen Fach (in einer schmalen
  Leiste auch dort nicht), die anderen nennen ihn samt Zweck beim Darüberfahren.
  „Einfügen“ ist die Bausteinliste mit Suche: ein Klick fügt den Baustein an der Schreibmarke ein. Ihre Breite lässt sich ziehen.
- **Gliederung** (Knopf „Gliederung“): die Überschriften neben dem Text, im zweiten Reiter die
  Kommentare.
- **Statuszeile:** Wörter und Zeichen, Dokumentsprache, Speicherstand („gespeichert“ oder
  „ungespeichert“), nach einem Netzzugriff dessen Zahl (Kapitel 11), „MCP an“, solange MCP eingeschaltet
  ist (Kapitel 13), und wie lange Typst für den letzten Lauf gebraucht hat („Vorschau: 87 ms“, ab einer
  Sekunde etwa „Vorschau: 1,2 s“).

### Rundgänge

Rundgänge erklären die Oberfläche in Untertiteln: ein Band unten in der Mitte des Fensters, dazu wird
meist das erklärte Element hervorgehoben (der Rest des Fensters ist leicht abgedunkelt). Sie stehen in
„Über TFTN“ („?“ oder F1) unter „Rundgänge“, je mit zwei Knöpfen – derselbe Rundgang, einmal zum
Selbst-Durchgehen, einmal zum Zuschauen:

- **Schritt für Schritt:** wartet bei jedem Schritt, bis du „Weiter“ klickst; „Zurück“ im Band (oder → und ←); Esc oder
  „Beenden“ hört auf.
- **Abspielen:** läuft von selbst ab und führt die Handgriffe selbst aus – tippt, öffnet Menüs, setzt
  Bausteine ein, klickt in die Vorschau. Im Bild sind dabei keine Knöpfe, nur die Untertitel; Tasten
  erscheinen groß über dem Untertitel. Ein Mausklick oder die Leertaste hält an und setzt fort, Esc
  bricht jederzeit ab. Andere Tasten und Klicks wirken beim Abspielen nicht, damit nichts
  durcheinandergerät.

Ein Rundgang, der schreibt (etwa „Schreiben und Vorschau“), läuft nie im eigenen Dokument: TFTN
speichert das offene Dokument, legt eine frische Kopie eines Beispieldokuments mit erfundenen Daten im
Temp-Ordner an, öffnet sie und öffnet danach wieder das vorige Dokument. Die Kopie erscheint nicht unter
„Zuletzt geöffnet“; beim nächsten Rundgang räumt TFTN sie weg. Braucht ein Rundgang mittendrin einen
anderen Dokumenttyp (etwa erst ein leeres Blatt, dann eine Rechnung), wechselt er in eine weitere Kopie;
das Fenster lädt dabei kurz neu.

Die Rundgänge:

| Rundgang | Was er zeigt | Kopie | etwa |
|---|---|---|---|
| TFTN in wenigen Minuten | Die Vorführung an einem Fachartikel: tippen, Vorschau in beide Richtungen, Tabelle über „/“, Fach „Hier“, Formel mit Fach „Formel“; ein Zitat aus der .bib-Datei; ein Paket aus Typst Universe holen und verwenden; ein Kapitel mit `#include`; Export mit Probe-PDF und Archivpaket (PDF/A); Fassungen; Netzprotokoll, „Ganz offline“, MCP; gewöhnliches Typst, Schriften, F1 | Fachartikel | 5 min |
| Überblick | Wo was ist | – | 1 min |
| Schreiben und Vorschau | Tippen, fett, Fußnote über „/“, Klick in die Vorschau | Fachartikel | 1 min |
| Bausteine und Textbausteine | Tabelle und Formel über „/“, Fach „Hier“ und „Formel“, Marken, Baustein-Liste, eigene Textbausteine (nur erklärt) | Fachartikel | 1½ min |
| Vorlagen und Formulare | Brief: Betreff im Fach „Dokument“; Rechnung: Menge, Summe, Logo-Feld | Brief, Rechnung | 1½ min |
| Literatur und Zitate | Zitat-Dialog mit Seite, Literaturverzeichnis, DOI (nur gezeigt, nicht nachgeschlagen), Literaturverwaltung, Zitierstil | Fachartikel | 1 min |
| Pakete aus Typst Universe | `showybox` suchen, hinzufügen (ein Netzzugriff), verwenden; Netzprotokoll; „Im Dokument“ mit Prüfsumme | Fachartikel | 1½ min |
| Lange Dokumente | Kapitel als Reiter, Gliederung, neues Kapitel mit `#include`, im ganzen Dokument suchen | Fachbuch | 1 min |
| Export und Serie | Export-Menü, Probe als PDF mit Gegenprobe, Abnehmen, Drucken, Archivpaket, Word/Webseite/E-Book, Serie-Dialog (ohne Dateiwahl), Fassungen | Rechnung | 1½ min |
| Datenschutz | Netzprotokoll, Blatt für den Datenschutz (nur gezeigt), „Ganz offline“, MCP, „Inkognito für KI“, „Was die KI sieht“ | Befund | 1 min |
| Aussehen und Einstellungen | Skins, Größe der Oberfläche, Editorschrift, Schreibansicht, Tastenkürzel, F1; danach wie vorher | Fachartikel | 1 min |

Einstellungen ändern die Rundgänge nur für ihre Dauer (Skin, Größe, Editorschrift, Gliederung) oder
zeigen sie bloß („Ganz offline“, MCP). Der Paket-Rundgang und die große Vorführung holen auf ihren Klick
wirklich ein Paket aus dem Netz; ist „Ganz offline“ an oder geht das Holen nicht, sagt der Untertitel
es, und der Rundgang geht ohne Paket weiter. Liegt das Paket schon im Zwischenspeicher, kommt es von
dort, ohne Netz.

**Ein Video aufnehmen:** am Mac mit Cmd+Umschalt+5 „Gesamten Bildschirm aufnehmen“ oder „Ausgewählten
Bereich aufnehmen“ wählen und starten, dann in „Über TFTN“ bei einem Rundgang „Abspielen“ klicken.
Am Ende die Aufnahme in der Menüleiste beenden. Unter Windows nimmt das Snipping-Tool (Modus
„Aufnehmen“) den Bildschirm auf. Vorher:

- **Probelauf:** den Rundgang einmal ohne Aufnahme durchlaufen lassen; beim ersten Mal setzt die
  Vorschau langsamer, und man sieht, ob alles da ist.
- **Sprache:** Mit englischer Oberfläche (Einstellungen → Sprache) sind Untertitel, getippter Text
  und die Beispieldokumente englisch.
- **„Ganz offline“ aus**, wenn das Video zeigen soll, wie ein Paket geholt wird. Soll der Zugriff
  wirklich im Bild sein, das Paket nach dem Probelauf aus dem Zwischenspeicher nehmen (am Mac
  `~/Library/Caches/org.tftn.editor/universe/preview/showybox` löschen); sonst kommt es ohne Netz
  von dort.
- **Fenstergröße fest:** das Fenster vor der Aufnahme auf die gewünschte Größe ziehen (oder den
  ausgewählten Bereich genau ums Fenster legen) und während der Aufnahme nicht ändern.
- **Nicht stören** einschalten (Kontrollzentrum → Fokus), damit keine Mitteilungen ins Bild kommen.

Beim allerersten Start bietet TFTN den Überblick einmal im Hinweisband an („Neu hier?“); das gilt je
Rechner.

## 3. Schreiben

**Bausteine:** In einer leeren Zeile „/“ tippen öffnet die Bausteinliste (weitertippen filtert,
Enter fügt ein, Esc schließt). Cmd/Strg+Umschalt+B oder „Baustein“ öffnen sie mit Suchfeld; markierter
Text wandert in den Baustein. Danach springt Tab von Feld zu Feld, Umschalt+Tab zurück, Esc oder ein Mausklick beendet. Hellblau
markiert sind die Felder, die noch zu füllen sind; wer in einem Feld tippt, schreibt ohne Markierung weiter.
Cmd/Strg+Z nimmt den ganzen Baustein in einem Schritt zurück.

**Eigene Textbausteine:** Standardsätze und -absätze (Procedere, Therapieempfehlung, Befundsätze,
Grußformel …) stehen in `textbausteine.toml` im Ordner für eigene Anpassungen (Kapitel 10) und
erscheinen in jedem Dokumenttyp ganz oben im Menü nach „/“, in der Palette und im Fach „Einfügen“,
unter „Eigene Textbausteine“. Anlegen: Text markieren, Rechtsklick → „Als Textbaustein speichern …“,
Titel und (optional) Gruppe eingeben. Der Baustein kommt ans Ende der Datei; was dort schon steht,
bleibt, wie es ist. Bearbeiten: Einstellungen → „Textbausteine bearbeiten …“ öffnet die Datei im
Texteditor (fehlt sie, entsteht sie mit einem kommentierten Beispiel). Je Baustein ein Block:

```toml
[[baustein]]
titel = "Procedere Kontrolle"
gruppe = "Procedere"
kuerzel = "Mod-Alt-1"          # optional
einfuegen = '''
Kontrolle in ${feld:Wochen:6} Wochen, bei Beschwerden früher.
${cursor}'''
```

`${feld:Name}` bzw. `${feld:Name:Vorgabe}` sind Lücken zum Ausfüllen (Tab springt weiter), `${cursor}`
setzt die Schreibmarke, `${auswahl}` nimmt markierten Text auf. Nach dem Sichern wirken Änderungen
sofort. Ist die Datei fehlerhaft, nennen Hinweis und Einstellungen Zeile und Grund; ein einzelner
fehlerhafter Eintrag wird übersprungen, die übrigen bleiben. Kürzel lassen sich auch in den
Einstellungen vergeben, wie bei anderen Bausteinen. Die Bausteine gelten im Text, nicht in Code oder
Formeln (dafür `modus = ["code"]` bzw. `["mathe"]` angeben).

**Vervollständigen:** Strg+Leertaste (am Mac auch ⌥`) schlägt Funktionen, Parameter, Marken und
Zitat-Schlüssel vor. Beim bloßen Tippen erscheint nichts.

**Auszeichnen:** Cmd/Strg+B fett, Cmd/Strg+I kursiv, Cmd/Strg+K Link. Cmd/Strg+Umschalt+. bzw. +,
setzt eine Überschrift eine Ebene tiefer bzw. höher. Fußnote, Abbildung und Formel:
Cmd/Strg+Umschalt+F, +A, +E.

**Formeln:** Das Fach „Formel“ (Cmd/Strg+Umschalt+X) hat ein Eingabefeld mit Vorschau und eine
Palette (Bruch, Wurzel, Summe, Matrix, Fälle, griechische Buchstaben, Symbole). Tab springt zum
nächsten Platzhalter. Steht die Schreibmarke in einer Formel, ändert „Übernehmen“ (Cmd/Strg+Eingabe)
sie in einem Schritt; sonst fügt „Einfügen“ eine neue ein.

**Bilder:** Ein Bild aus Finder bzw. Explorer in den Text ziehen oder aus der Zwischenablage einfügen
(etwa ein Bildschirmfoto). TFTN legt es unter `bilder/` ab und setzt eine Abbildung mit 80 % Breite
ein; die Schreibmarke steht in der Unterschrift. Formate: png, jpg, gif, svg, webp, pdf (bis 50 MB).

**Zitieren:** Cmd/Strg+Umschalt+L oder „Zitat“ durchsucht die Literaturdatei. Ein
vorhandenes Zitat ändern: Schreibmarke ins Zitat und die Seitenleiste öffnen (oder Rechtsklick in der
Vorschau → „Ändern …“). Dort lassen sich Seitenangabe und Quelle wechseln.

**Literatur aus einer DOI:** Im Zitat-Dialog eine DOI eingeben (`10.1038/nature14539`, `doi:…` oder
`https://doi.org/…`). „DOI nachschlagen und zitieren“ holt den Eintrag bei Crossref bzw. DataCite,
schreibt ihn mit lesbarem Schlüssel (`lecun2015`) in die Literaturdatei und fügt das Zitat ein. Fehlt
noch ein Literaturverzeichnis, kommt es ans Ende. Übertragen wird nur die DOI.

**Literatur verwalten:** „Literatur verwalten …“ im Zitat-Dialog oder im Fach „Dokument“ zeigt die
Einträge der Literaturdatei: links die Liste mit Suche (nicht zitierte Einträge sind vermerkt), rechts
das Formular mit den üblichen Feldern je Art (Zeitschriftenartikel, Buch, Sammelband, …). Personen
stehen eine je Zeile („Nachname, Vorname“). Bei einem neuen Eintrag schlägt TFTN den Schlüssel aus
erster Person und Jahr vor. „Speichern“ (Cmd/Strg+S) schreibt nur diesen Eintrag in die `.bib`; der
Rest der Datei bleibt, wie er ist. „Zitieren“ fügt `@schlüssel` an der Schreibmarke ein. Werte ohne
Klammern wie `2015` oder Abkürzungen aus `@string` stehen in Schreibmaschinenschrift und werden
unverändert geschrieben. YAML-Literatur (Hayagriva) lässt sich hier nicht bearbeiten.

**Gliederung:** Links stehen die Überschriften; ein Klick springt hin. Ziehen verschiebt einen
Abschnitt samt Unterabschnitten, ebenso Alt+↑/↓ auf einem Eintrag. Jede Verschiebung ist ein
Rückgängig-Schritt.

**Kommentare:** Was nach `//` steht (oder zwischen `/*` und `*/`), ist eine Notiz, die nicht gedruckt
wird. Der Reiter „Kommentare“ in der Gliederung listet sie nach Abschnitten; ein Klick springt hin.
Mehrere `//`-Zeilen untereinander gelten als ein Kommentar.

**Suchen und Ersetzen:** Cmd/Strg+F öffnet die Suchleiste unter dem Editor; sie sucht und ersetzt im
aktiven Reiter (mit „Groß/klein beachten“, „ganzes Wort“ und „regulärer Ausdruck“).

**Im ganzen Dokument suchen** (Lupe über dem Editor oder Cmd/Strg+Umschalt+H) durchsucht alle `.typ`-Dateien
des Dokuments: die Hauptdatei und alle Kapitel, auch die, die gerade nicht als Reiter offen sind (nicht
in versteckten Ordnern, `packages/`, `export/`, `_lokal/` und `_renders/`). Für offene Reiter gilt der
Stand im Editor, auch ungespeichert. Eine markierte Stelle im Text steht beim Öffnen schon im Suchfeld.
Dieselben Schalter wie in der Suchleiste: „Groß/klein“, „ganzes Wort“, „regulärer Ausdruck“ (wie in
JavaScript; ein fehlerhafter Ausdruck wird unter dem Feld erklärt). Die Treffer stehen nach Datei
geordnet mit Zeilennummer und Ausschnitt; ein Klick öffnet die Datei als Reiter und markiert den
Treffer. Gezeigt werden höchstens 1.000 Treffer; gezählt wird weiter, die Zeile über der Liste sagt es.
„Ersetzen“ (erscheint beim Darüberfahren über einem Treffer) ersetzt diesen einen, „Alle ersetzen …“
nennt zuerst die Zahl der Treffer und Dateien, ein zweiter Klick ersetzt. Im Ersatz steht `\n` für
einen Zeilenumbruch, bei regulären Ausdrücken `$1`, `$2` … für die Gruppen und `$&` für den ganzen
Treffer. Ersetzt wird im Editor, nicht direkt in den Dateien: Dateien, die noch nicht offen sind, gehen
dafür als Reiter auf; Cmd/Strg+Z macht das Ersetzen je Reiter rückgängig, gespeichert wird wie gewohnt.
Die Liste ist ein Schnappschuss: Wer danach weiterschreibt, sucht mit Enter im Suchfeld neu; ein
Treffer, der sich inzwischen verschoben hat, wird nicht blind ersetzt.

**Schreibansicht ohne Ablenkung** (Knopf „Schreibansicht“ oder Cmd/Strg+Umschalt+Eingabe): nur der
Text, mittig und etwas größer. Alles andere tritt zurück; die Vorschau rechnet im Hintergrund weiter.
Esc, dasselbe Kürzel oder der blasse Knopf oben rechts beenden sie. Für den ganzen Bildschirm die
Vollbildfunktion des Systems nutzen.

## 4. Werte ändern ohne Code

Was im Text als Wert steht – eine Breite, eine Farbe, ein Datum, eine Ausrichtung –, lässt sich ohne
Typst-Kenntnisse ändern. Jede Änderung ist geprüft und ein Rückgängig-Schritt.

- **Marken:** ⌥ bzw. Alt allein eine halbe Sekunde halten (oder Cmd/Strg+Umschalt+M). Hinter jedem
  einstellbaren Wert erscheint eine kleine Marke, „+ …“ dort, wo ein Wert fehlt. Ein Klick öffnet den
  passenden Editor (Farbwähler, Zahl mit Einheit, Auswahl …).
- **Seitenleiste, Fach „Hier“:** zeigt, worin die Schreibmarke steht, mit allen Werten als Formular,
  Knöpfen für Überschrift, Liste und Formel und – in einer Tabelle – dem **Tabellenraster**: Zeilen und
  Spalten einfügen, löschen, verschieben, Zellen verbinden und trennen; Doppelklick ändert den Text.
- **Rechtsklick in der Vorschau:** „Ändern …“, die Werte direkt, „Im Code zeigen“.

## 5. Seite, Titelei und Literatur

**Seite** (Knopf „Seite“): Format, Querformat, doppelseitig, Spalten, Ränder, Schrift, Größe,
Zeilenabstand, Blocksatz, nummerierte Überschriften, Sprache, Seitenzahl, Kopf- und Fußzeile (mit
`{seite}` und `{kapitel}`). Jede Einstellung steht als `#set`-Zeile oben im Text. Vorlagen wie der
Fachartikel legen das selbst fest. Mit „Schriften einbinden“ kommen die benutzten Schriften ins Dokument.

**Weitere Schriften:** „Weitere Schrift …“ unter der Schriftwahl zeigt die auf dem Rechner
installierten Schriften, jede mit einer Probezeile, der Zahl der Schnitte und der Größe. Mit
„Schriftdatei …“ kommt eine `.otf`- oder `.ttf`-Datei dazu; Fett und
Kursiv aus demselben Ordner gehen mit. Fehlen der Schrift Zeichen der Dokumentsprache, etwa ß, Umlaute,
„ “ oder €, steht das gleich dabei („Es fehlen: ß €“); solche Schriften sind zunächst ausgeblendet.
„Schrift übernehmen“ kopiert die ganze Familie nach `fonts/` und setzt sie als Schrift des Dokuments.
Systemschriften kommen nie direkt in den Satz: Vorschau, Export und die Gegenprobe-Zeile sehen dieselben
Dateien in `fonts/`, auch auf einem Rechner, auf dem die Schrift nicht installiert ist. Verbietet die
Lizenz einer Schrift das Einbetten in PDFs, lehnt TFTN sie ab. Schriften, die mit dem System kamen (etwa
von Apple oder Microsoft), nur für eigene Dokumente verwenden und `fonts/` nicht weitergeben.

**Schriften entfernen:** Unter „Schriften“ im Fach „Seite“ stehen die Schriften aus `fonts/` mit ihrer
Größe. Das × daneben legt eine Schrift in den Papierkorb (zweimal klicken); Familien, die sich eine
Datei teilen, gehen zusammen. „Ungenutzte entfernen“ legt alle Schriften in den Papierkorb, die im
Dokument gerade nicht vorkommen. „Gerade“ heißt: im jetzigen Text. Braucht das Dokument eine davon
später, etwa für Code, kommt sie über „Weitere Schrift …“ wieder dazu. Die Grundschriften des
Dokumenttyps (mit „Dokumenttyp“ markiert) bleiben immer.

**Fehlende Zeichen:** Hat eine Schrift ein Zeichen nicht, nimmt Typst es still aus einer anderen
Schrift oder zeichnet ein leeres Kästchen. TFTN meldet beides als Warnung mit Sprung an die Stelle:
„Der Schrift „…“ fehlt das Zeichen „ß“; es kommt aus „…““ bzw. „… erscheint als leeres Kästchen“.

**Titelei** (Fach „Dokument“, Cmd/Strg+Umschalt+O): ein Formular aus dem Dokumenttyp – Titel,
Autorinnen und Autoren, Datum (`31.12.2026`), Zusammenfassung, Schlagwörter, Literaturdateien und
Zitierstil (eingebauter Name wie `ieee` oder eine `.csl`-Datei im Dokument). Jeder Wert wird geprüft und
erst dann in `dokument.toml` geschrieben; der Text in `main.typ` bleibt unberührt. Ein Klick auf die
Titelei in der Vorschau öffnet das Fach am passenden Feld. „Als Text bearbeiten“ zeigt
`dokument.toml` als Text, etwa für Felder, die das Formular nicht kennt, oder um eine fehlerhafte Datei
zu reparieren: „Übernehmen“ (Cmd/Strg+Eingabe) schreibt nur gültiges TOML, „Rückgängig“ nimmt es
zurück.

**Dokumenttyp aktualisieren:** Gibt es eine neuere Version des Dokumenttyps, zeigt sie das Fach
„Dokument“. „Vergleichen …“ zeigt die geänderten Seiten vorher und nachher, „Übernehmen“ stellt um.

**Eigene Dokumenttypen** liegen im Ordner `typen/` des Einstellungsordners und haben Vorrang vor den
mitgelieferten. Ein Dokumenttyp ist ein Typst-Paket mit einem Abschnitt `[tool.tftn]` in `typst.toml`.

**Eigenen Dokumenttyp anlegen**, etwa einen Brief mit dem eigenen Absender: Einstellungen → „Eigener
Dokumenttyp aus“ einen vorhandenen Typ wählen, einen Namen eingeben, „Anlegen“. TFTN kopiert ihn nach
`typen/<name>/` und zeigt den Ordner. Darin stehen die Vorgaben jedes neuen Dokuments in
`vorlage/dokument.toml` (englische Vorlage: `vorlage-en/`) und das Layout in `lib.typ`. Der neue Typ
erscheint unter „Neu“ → „Aus Vorlage …“; Dokumente, die schon bestehen, bleiben, wie sie sind. Die
Kopie bringt ihre Schriften mit und lässt sich mit dem Einstellungsordner auf andere Rechner
mitnehmen.

## 6. Pakete aus Typst Universe

Das Fach „Pakete“ (Cmd/Strg+Umschalt+Y) sucht im Paketindex nach Name, Beschreibung und Schlagwort.
„Hinzufügen“ holt das Paket samt seinen Abhängigkeiten, legt es unter `packages/preview/` ins Dokument,
hält seine Prüfsumme in `tftn.toml` fest und setzt auf Wunsch den `#import`. Danach baut das Dokument
ohne Netz, auch auf einem anderen Rechner. „Fehlt im Dokument“ listet Pakete, die ein abgetippter Import
verlangt. „Entfernen“ und „Neuere Version …“ (mit Vergleich) stehen am Paket.

**Pakete mit Helfern:** Für cetz (Zeichnungen), fletcher (Ablaufdiagramme) und cetz-plot (Diagramme
aus Daten) bringt TFTN eigene Bausteine mit; ihre Punkte, Farben und Datenreihen lassen sich über
Marken ändern. Eigene Paketbeschreibungen (TOML) im Ordner `beschreibungen/` des Einstellungsordners
wirken sofort.

## 7. Importieren und Exportieren

**Importieren** („Neu“ → „Importieren …“, braucht [Pandoc](https://pandoc.org) ab 3.1.2): Word (.docx),
OpenDocument (.odt), Markdown, HTML, EPUB, LaTeX und RTF werden zu einem neuen Dokument. Überschriften,
Listen, Tabellen, Fußnoten, Formeln und Bilder kommen mit; Layout, Kommentare und Änderungsverfolgung
nicht. Das Original bleibt unberührt. Pandoc läuft abgeschottet und holt nichts aus dem Netz.
Installieren: Mac `brew install pandoc`, Windows `winget install --id JohnMacFarlane.Pandoc`, Linux
über die Paketverwaltung (Ubuntu 24.04: `sudo apt install pandoc`; ältere Systeme haben oft eine zu alte
Fassung, dann das Paket von pandoc.org).

**Einfügen mit Umwandlung** (braucht ebenfalls Pandoc): Fügt man mit Cmd/Strg+V Markdown ein (etwa
`# Titel`, `**fett**`, `[Link](…)`, Tabellen) oder formatierten Text aus dem Browser oder aus Word,
steht er zuerst unverändert da, und das Hinweisband bietet „In Typst umwandeln“ an. Ein Klick ersetzt
das Eingefügte durch Typst; ein Rückgängig holt den eingefügten Text zurück. Tippt man weiter, gilt
das Angebot nicht mehr; schließt man das Band, zeigt die Vorschau die Fehler im eingefügten Text.
Später geht es auch so: Markdown im Editor markieren, Rechtsklick in die Auswahl, „In Typst
umwandeln“. Bilder aus dem Netz werden nicht geholt.

**PDF** („Export“): Die Profile kommen vom Dokumenttyp; die mitgelieferten haben „PDF“ und
„Archiv-PDF (Langzeit, PDF/A-2b)“ (im Manifest `vorschau` und `archiv`). Das Archiv-PDF ist nur die
Datei; was es braucht, um neu gesetzt zu werden, steckt im Archivpaket (unten). Das PDF entsteht mit der beigelegten typst-CLI und ist reproduzierbar. Je Profil
gibt es zwei Knöpfe:

- **Probe** legt das PDF unter `_renders/` ab. Dieser Ordner wird nicht synchronisiert; zum
  Anschauen und Ausdrucken zwischendurch.
- **Abnehmen …** (ein zweiter Klick bestätigt) ist die Endfassung: Der Zeitstempel in `tftn.toml`
  springt auf jetzt (er bestimmt das Datum im PDF), das PDF kommt nach `export/`, und daneben liegt
  `<name>.gegenprobe.txt` mit der typst-Zeile und der SHA-256 des PDFs.

**Drucken** („Export“ → „Drucken …“ oder Cmd/Strg+P): speichert, setzt das gewöhnliche PDF wie
„Probe“ nach `_renders/` und öffnet es im PDF-Betrachter des Systems; dort druckt man mit Cmd/Strg+P.

**Archivpaket** („Export“ → „Archivpaket (Zip)“ → „Archivieren“): ein Zip für die Ablage, etwa für Befunde mit
Aufbewahrungspflicht. Es liegt als `export/<Dokumentordner>-archiv-<Datum>.zip` im Dokumentordner
(ein zweites am selben Tag ersetzt das erste) und enthält:

- das PDF als PDF/A (Standard des Profils „archiv“, sonst PDF/A-2b),
- den Quelltext mit Daten, Bildern und Literatur,
- alle benutzten Schriften in `fonts/` und die Pakete in `packages/`,
- `LIESMICH.txt` mit der typst-Version, der Befehlszeile für macOS/Linux und Windows und der SHA-256
  des PDFs.

Nicht hinein kommen `_lokal/`, `_renders/`, frühere Exporte in `export/` und versteckte Ordner wie
`.fassungen/`. Das PDF entsteht in einer Kopie des Dokuments und nur aus dem, was im Zip liegt, ohne
die Schriften von TFTN. Fehlt etwas, fällt es also gleich auf und nicht erst in zehn Jahren. Mit
derselben typst-Version entsteht aus dem ausgepackten Ordner dasselbe PDF, Byte für Byte; die SHA-256
weist es nach. Das Dokument selbst bleibt unverändert.

**Word (.docx) zum Gegenlesen** („Export“, braucht Pandoc): Titel, Überschriften, Listen, Tabellen,
Abbildungen, echte Fußnoten, Formeln, Zitate und Literaturverzeichnis kommen mit, das Seitenlayout
nicht. Die Datei liegt als `<Dokumentname>.docx` im Dokumentordner und wird beim nächsten Export
überschrieben.

**Webseite (HTML)** („Export“ → „Webseite (HTML)“ → „Exportieren“, ohne Pandoc): typst setzt das
Dokument als HTML; Überschriften, Listen, Tabellen, Abbildungen, Fußnoten, Formeln (als MathML), Zitate
und Literaturverzeichnis kommen mit, das Seitenlayout (Ränder, Kopfzeilen, Seitenzahlen) nicht. TFTN
legt ein schlichtes Stilblatt zum Lesen dazu. Es entsteht eine einzige Datei, `<Dokumentname>.html` im
Dokumentordner: Bilder stecken darin, Schriften kommen vom Browser, und sie lädt nichts aus dem Netz – zum
Weitergeben, Hochladen oder Lesen auf dem Telefon. „Im Browser öffnen“ zeigt sie gleich; was typst im
HTML weglässt, nennt der Dialog („Auf der Webseite fehlt: …“). Der HTML-Export von typst ist noch neu;
Vorlagen mit aufwendigem Layout sehen im Web schlichter aus als auf Papier.

**E-Book (EPUB)** („Export“ → „E-Book (EPUB)“ → „Exportieren“, braucht Pandoc): Derselbe Weg wie bei
Word – typst setzt das Dokument als HTML, Pandoc macht daraus ein EPUB 3 für E-Book-Reader, Apple Books
oder Calibre. Es hat eine Titelseite, ein Inhaltsverzeichnis über zwei Ebenen und je Kapitel (Überschrift
erster Ebene) einen eigenen Abschnitt; Fußnoten, Tabellen, Bilder, Formeln (als MathML), Zitate und
Literaturverzeichnis kommen mit, das Seitenlayout nicht – Schrift und Größe wählt der Leser. Titel,
Autorinnen und Autoren und die Sprache kommen aus dem Dokument, das Datum aus dem Datumsfeld im Fach
„Dokument“ (sonst der Zeitstempel des Dokuments). TFTN legt ein schlichtes Stilblatt dazu (Abbildungen
höchstens so breit wie die Seite). Die Datei liegt als `<Dokumentname>.epub` im Dokumentordner und wird
beim nächsten Export überschrieben; was typst im HTML weglässt, nennt der Dialog („Im E-Book fehlt: …“).
Pandoc läuft abgeschottet und lädt nichts aus dem Netz. Ein Titelbild gibt es nicht.

**Serie** („Export“ → „Serie …“): ein PDF je Datensatz, etwa für Serienbriefe und Rechnungen. Die
Datensätze liegen entweder als Ordner mit `.toml`-Dateien vor (je Datei ein Dokument, das PDF heißt
wie die Datei) oder als eine `.toml` mit Abschnitten `[[serie]]`. Ein Datensatz enthält nur, was sich
ändert; alles andere – Absender, Bank, Grußformel – kommt aus dem Fach „Dokument“. Gruppen
wie `[absender]` werden zusammengeführt, alle anderen Werte ersetzt. Das Feld `datei` gibt dem PDF
seinen Namen; ohne es wird nummeriert (`rechnungen-001.pdf`).

```toml
[[serie]]
datei = "2026-014 Müller"
nummer = "2026-014"
empfaenger = ["Herrn", "Dr. Hans Müller", "Hauptstraße 5", "8010 Graz"]
anrede = "Sehr geehrter Herr Dr. Müller,"
posten = [{ text = "Beratung", menge = 3, einheit = "Std.", preis = 120 }]
```

Brief und Rechnung haben dafür das Feld „Anrede“. Wer mehr im Text austauschen will, schreibt dort
`#daten.feldname` (neue Briefe und Rechnungen haben dafür oben `#let daten = …`). Die PDFs landen im Ordner der Daten und ersetzen gleichnamige. Jedes entsteht wie
beim Export mit der typst-CLI, die Gegenprobe-Zeilen stehen im Dialog. Dafür liest die Hauptdatei
ihre Daten über `toml(sys.inputs.at("daten", default: "dokument.toml"))`; bei älteren Dokumenten
passt „Hauptdatei anpassen“ diese eine Stelle an. Ein fehlerhafter Datensatz hält die anderen nicht
auf und wird am Ende gemeldet.

**Alles in einem PDF:** Unter „Ausgabe“ stehen „je Datensatz ein PDF“, „alle in einem PDF (ein
Drucklauf)“ und „beides“. Das Sammel-PDF heißt wie die Daten mit `-alle` (`november-alle.pdf`) und
liegt ebenfalls bei den Daten. Mit „beidseitig drucken“ folgt nach einem Dokument mit ungerader
Seitenzahl eine Leerseite, damit beim Duplexdruck jeder Brief auf einer Vorderseite beginnt. Auch das
Sammel-PDF entsteht mit der typst-CLI: `_lokal/serie/alle.typ` bindet die fertigen PDFs Seite für Seite
ein, der Text bleibt dabei Text. Bei „nur gesamt“ liegen die Einzelnen in `_lokal/serie/pdf/`.
Fehlerhafte Datensätze fehlen im Sammel-PDF und werden gemeldet.

**Aus einer CSV** (Adresslisten aus Excel oder der Ordinationssoftware): Statt einer `.toml` lässt
sich eine `.csv` wählen; jede Zeile wird ein Dokument, die erste Zeile nennt die Spalten. TFTN erkennt
das Trennzeichen (Semikolon wie im deutschen Excel, Komma, Tabulator) und die Kodierung: UTF-8 (auch
„CSV UTF-8“ aus Excel), sonst Windows-1252 wie bei „CSV (Trennzeichen-getrennt)“ aus älterem Excel –
die Umlaute kommen so richtig an. Zellen mit Semikolon oder Zeilenumbruch in Anführungszeichen sind in
Ordnung, leere Zeilen am Ende auch.

```
Datei;Rechnungsnummer;Empfänger 1;Empfänger 2;Empfänger 3;Empfänger 4;Anrede;Rechnungsdatum
2026-014 Müller;2026-014;Herrn;Dr. Hans Müller;Hauptstraße 5;8010 Graz;Sehr geehrter Herr Dr. Müller,;31.01.2026
```

- **Spalten und Felder:** Eine Spalte gehört zu einem Feld, wenn sie heißt wie das Feld im Fach
  „Dokument“ („Rechnungsnummer“, „Anrede“) oder wie sein Name in `dokument.toml` (`nummer`); Groß- und
  Kleinschreibung, Leerzeichen, Bindestriche und „ae“ statt „ä“ spielen keine Rolle. Felder in Gruppen
  gehen mit Punkt oder mit dem Titel der Gruppe davor: `absender.telefon` oder „Absender Telefon“. Eine
  Anschrift (eine Liste von Zeilen wie „Empfänger“) kommt aus mehreren Spalten `Empfänger 1`,
  `Empfänger 2` … oder aus einer Zelle mit Zeilenumbrüchen. Die Spalte „Datei“ (oder „Dateiname“) gibt
  dem PDF seinen Namen. Posten einer Rechnung kommen nicht aus der CSV, sondern aus dem Fach „Dokument“.
- **Werte:** Zahlen deutsch oder englisch (`1.234,50`, `1234.50`; ein einzelner Punkt gilt als
  Dezimalpunkt), Datumsangaben als `31.01.2026` oder `2026-01-31` (Jahr vierstellig), Ja/Nein-Felder
  als ja/nein, x oder 1/0; bei einer Auswahl zählt der Wert oder seine Beschriftung („Englisch“). Eine
  leere Zelle lässt das Feld weg, dann gilt der Wert aus dem Fach „Dokument“.
- **Im Dialog** stehen nach dem Wählen die Zahl der Datensätze, die Zuordnung jeder Spalte (nicht
  zugeordnete sind hervorgehoben, darüber steht eine Warnung), die Werte des ersten Datensatzes, wie sie
  ins Dokument gehen, und die Fehler mit Zeile und Spalte (Zeilennummer wie in Excel, die Kopfzeile ist
  Zeile 1). Eine Zeile mit Fehler ergibt kein PDF; die anderen entstehen, und sie wird am Ende gemeldet.
- **Eigene Zuordnung:** In der Auswahl neben jeder Spalte lässt sich ein anderes Feld oder „nicht
  verwenden“ wählen. TFTN merkt sich das im Dokument, in `tftn.toml` unter `[serie-csv."<Dateiname>.csv"]`
  – nur Spaltennamen und Feldnamen, keine Werte. Eine neue Ausfuhr mit demselben Dateinamen findet die
  Zuordnung wieder, auch an anderem Ort. Im Dokumentordner reist die Zuordnung mit dem Dokumenttyp, dessen
  Felder sie nennt, und wird mit ihm gesichert; neben einer frisch exportierten CSV (oft im
  Download-Ordner) ginge sie leicht verloren.

Intern wird jede Zeile derselbe Datensatz wie ein Abschnitt `[[serie]]`; Sammel-PDF, beidseitiger
Druck, Gegenprobe (`_lokal/serie/<name>.toml`) und Inkognito gelten also genauso. Liegt die CSV im
Dokumentordner, kennt Inkognito ihre Werte, auch aus Spalten mit mehrdeutigem Namen wie „Name“; eine
Spalte, die zu keinem Feld passt (etwa „Telefon“ bei einem Brief), kennt es nicht. Adresslisten liegen
deshalb am besten außerhalb des Dokuments; dort sieht sie ein Assistent gar nicht.

Auf der Kommandozeile: `tftn serie <ordner> --daten <ordner, .toml oder .csv> [--ausgabe einzeln|gesamt|beides] [--beidseitig]`.

## 8. Sichern und Fassungen

Jedes Dokument sichert sich eine Sekunde nach der letzten Änderung von selbst, auch beim Schließen und
Beenden. Cmd/Strg+S braucht man nur, um einem neuen Dokument einen Namen zu geben.

**Fassungen** zeigt frühere Stände: Höchstens alle zehn Minuten hält TFTN eine Fassung in
`.fassungen/` im Dokumentordner fest (vom letzten Tag alle, davor eine je Tag, 60 Tage lang).
Zurückholen ersetzt den Text in einem Schritt; Cmd/Strg+Z bringt den vorigen zurück.

## 9. Rechtschreibung, Zählen, Fehlermeldungen

**Rechtschreibung** nach Dokumentsprache: Unbekannte Wörter im Fließtext sind rot unterwellt, Befehle,
Formeln, Code und Verweise nie. Rechtsklick: Vorschläge, „Ins Wörterbuch aufnehmen“ (in `woerter.txt`
im Einstellungsordner) oder „Ignorieren“. Wörterbücher: Deutsch (Deutschland, Österreich, Schweiz),
Englisch (USA, Großbritannien), Französisch, Italienisch, Spanisch.

**Silbentrennung:** Typst trennt am Zeilenende selbst, nach den Regeln der Dokumentsprache. Trennt es
ein Wort falsch (Fachbegriffe, Namen, „Urin-stinkt“), trägt man es in `trennungen.txt` im
Dokumentordner ein – Fachartikel, Fachbuch und Bericht haben diese Datei. Ein Wort je Zeile, die
erlaubten Trennstellen mit `-` markiert; ein Wort ohne `-` wird nie getrennt. Zeilen mit `#` sind
Kommentare.

```
Ur-instinkt
Sozial-versicherungs-träger
Typst
```

Das Wort wird auch in längeren Wörtern gefunden (Zusammensetzungen, Beugungsformen);
Groß- und Kleinschreibung zählt. Die Änderung wirkt sofort in der Vorschau.

**Zählen:** Die Statuszeile zeigt Wörter und Zeichen, für eine Auswahl „Auswahl: … von …“, die
Gliederung je Abschnitt. Gezählt wird der geschriebene Text samt Unterschriften und Fußnoten.

**Fehlermeldungen** stehen am Fehler im Text und oben in der Vorschau, mit einem Tipp zur Behebung.
Solange ein Fehler besteht, zeigt die Vorschau den letzten fehlerfreien Stand, blass und mit roten
Schrägstreifen hinterlegt.

## 10. Einstellungen und Tastenkürzel

Das Zahnrad (Einstellungen, Cmd/Strg+,) zeigt alle Aktionen mit ihren Kürzeln: Zeile anklicken, neues Kürzel
drücken; Entf heißt „keine Belegung“, „Standard“ setzt zurück. Konflikte mit System- und
Programmkürzeln werden für Mac **und** Windows angezeigt.

| Aktion | Standard (Mod = Cmd bzw. Strg) |
|---|---|
| Baustein einfügen | Mod+Umschalt+B, in einer Leerzeile auch „/“ |
| Zitat einfügen | Mod+Umschalt+L |
| Vervollständigen | Strg+Leertaste, am Mac auch ⌥` |
| Einstellungen | Mod+, |
| Über TFTN und Tastenkürzel | F1; am Mac ⌘? (F1 dort nur mit fn, außer die Funktionstasten sind als Standardtasten eingestellt) |
| Suchen und Ersetzen im aktiven Reiter (Editor) | Mod+F |
| Im ganzen Dokument suchen und ersetzen | Mod+Umschalt+H |
| Editorschrift größer / kleiner / wie im Skin | Mod++ (auch Mod+=) / Mod+− / Mod+0 |
| Werte an dieser Stelle (Marken) | Mod+Umschalt+M oder ⌥ bzw. Alt halten |
| Auswahl als Textbaustein speichern … | keins (belegbar); Rechtsklick in die Markierung |
| Seitenleiste | Mod+Umschalt+P |
| Seitenleiste: Dokument / Pakete / Formel | Mod+Umschalt+O / +Y / +X |
| Schreibansicht ohne Ablenkung | Mod+Umschalt+Eingabe |
| Speichern, Neu, Öffnen | Mod+S, Mod+N, Mod+O |
| Drucken … | Mod+P |
| Fett, Kursiv, Link | Mod+B, Mod+I, Mod+K |
| Überschrift tiefer / höher | Mod+Umschalt+. / Mod+Umschalt+, |
| Fußnote, Abbildung, Formel | Mod+Umschalt+F, +A, +E |

**Ordner für eigene Anpassungen:** Kürzel (`tasten.toml`), eigene Textbausteine
(`textbausteine.toml`, Kapitel 3), eigenes Wörterbuch, eigene Dokumenttypen
(`typen/`), Skins (`skins/`), Sprachdateien (`sprachen/`) und Paketbeschreibungen liegen in einem
Ordner, unten in den Einstellungen; „Im Ordner zeigen“ öffnet ihn. Ohne Wahl ist es ein Ordner dieses
Rechners. Wer mehrere Rechner nutzt, kann einen anderen Ordner wählen, etwa in einem Sync-Ordner;
dann haben alle Rechner dieselben Anpassungen. Änderungen von außen wirken sofort.

**Sprache der Oberfläche:** Deutsch und Englisch sind dabei; „Wie das System“ ist der Standard.
„Weitere Sprache …“ legt eine Vorlage zum Übersetzen an: links Deutsch, rechts die Übersetzung, als
`<kennung>.toml` (etwa `fr.toml`) im Ordner `sprachen/` speichern – ohne neues Programm.

**Aussehen (Skins):** Dabei sind Hell, Dunkel, Papier und Hoher Kontrast; „Wie das System“ wechselt
mit dem System zwischen hell und dunkel. Ein Skin legt die Farben der Oberfläche, die Farben der
Syntaxhervorhebung und Schrift, Größe und Zeilenabstand des Editors fest; die Vorschau bleibt weiß wie
das gedruckte Dokument. „Eigener Skin …“ legt im Ordner `skins/` eine Vorlage an; nach dem Ändern
wählt man sie unter „Aussehen“. Werte, die nicht passen, nennt der Dialog und überspringt sie. Die
Wahl gilt je Rechner.

**Größe der Oberfläche:** Klein, Normal, Groß oder Sehr groß vergrößert Leisten, Knöpfe und Dialoge
sofort. Editor und Vorschau bleiben, wie sie sind: Die Editorschrift legt der Skin fest, die
Vorschau passt sich ihrer Breite an. Die Wahl gilt je Rechner.

**Editorschrift:** Cmd/Strg++ und Cmd/Strg+− machen die Schrift im Editor in Stufen größer oder
kleiner (60 bis 250 %), Cmd/Strg+0 stellt die Größe des Skins wieder her. Das gilt nur für den Editor
und je Rechner; die Vorschau zoomt man mit Cmd/Strg + Mausrad.

## 11. Netz, Updates, Datenschutz

TFTN liest und schreibt nur Ihre Dateien. Ins Netz geht nur das beigelegte Hilfsprogramm
`tftn-holer`, nur auf Klick und nur zu festen Adressen:

| Wofür | Adresse |
|---|---|
| Pakete | `packages.typst.org` |
| Literatur aus DOI | `api.crossref.org`, `api.datacite.org` (nur die DOI) |
| Nach Updates suchen | `api.github.com` (neueste Version von TFTN und typst) |

Solange eine Anfrage läuft, steht sie in der Statuszeile. **„Ganz offline“** in den Einstellungen
sperrt jeden Netzzugriff, auch die Links.

**Links in „Über TFTN“** (Projektseite, Handbuch, Fehler melden auf `github.com`) öffnen die Seite auf
Klick im Standardbrowser. Ins Netz geht dann der Browser, nicht TFTN; TFTN gibt ihm nur die feste
Adresse und überträgt nichts. Jeder Klick steht im Netzprotokoll. Die Seite zum Unterstützen
von TFTN (Ko-fi, `ko-fi.com`) steht still als letzter Link dabei; ein Schalter in den Einstellungen
blendet ihn aus. Bei „Ganz offline“ öffnen sich die Links nicht, die Adressen
stehen zum Abschreiben da. TFTN installiert nie etwas von selbst: Eine neue Version laden Sie von der
Release-Seite.

Mit **MCP** (Abschnitt 13) liest ein KI-Assistent das offene Dokument. TFTN selbst geht dabei nicht ins
Netz. Wohin das Gelesene geht, hängt am Assistenten: Ein lokales Modell (etwa in LM Studio) behält alles
auf dem Rechner, ein Cloud-Assistent schickt es an seinen Anbieter. MCP bleibt aus, bis Sie es
einschalten. Mit **Inkognito** (Abschnitt 13) gehen Personendaten aus dem Formular dabei nur als
Ersatztext hinaus, etwa „[Patientin]“ statt des Namens.

**Netzprotokoll – nachweisbar offline.** TFTN führt Buch über jeden Netzzugriff seit dem Start. Im
Normalfall gibt es keinen. Hat TFTN auf einen Klick hin doch ins Netz gegriffen, steht unten in der
Statuszeile die Zahl („1 Netzzugriff“); ein Klick darauf oder **Einstellungen → Netzprotokoll …**
öffnet das Fenster:

- oben in einer Zeile, ob und wie oft TFTN seit dem Start im Netz war;
- je Zugriff Uhrzeit, Zweck (etwa „Paket @preview/cetz:0.3.4 samt Abhängigkeiten holen“),
  Gegenstelle, Auslöser (welcher Klick) und Ergebnis, darunter jede einzelne Verbindung mit Adresse,
  Antwort und Datenmenge, wie sie der Holer selbst meldet;
- Klicks auf einen Link in „Über TFTN“, mit Adresse und Auslöser „Klick: Link in ‚Über TFTN‘“;
- ob „Ganz offline“ an ist, und wie oft KI-Programme über MCP zugegriffen haben (je Werkzeug gezählt,
  dazu abgewiesene Versuche). MCP ist kein Netzzugriff von TFTN – die Verbindung bleibt auf dem Rechner
  (`127.0.0.1`) –, gibt aber Text an ein anderes Programm weiter; deshalb steht es dabei. War
  Inkognito an, steht dabei, wie viele Zugriffe pseudonymisiert waren und welche Felder ersetzt wurden
  (nur die Feldnamen, nie die Werte); so steht es auch auf dem Blatt für den Datenschutz.

Das Protokoll lebt nur im Speicher und endet mit dem Programm; es wird nirgends gespeichert.

**Blatt für den Datenschutz.** „Blatt für den Datenschutz (PDF) …“ im Netzprotokoll setzt eine Seite
PDF für das Verarbeitungsverzeichnis oder die Datenschutzbeauftragte: was TFTN auf dem Rechner macht,
welche Netzzugriffe es überhaupt geben kann (Zweck, Gegenstelle, Auslöser, was übertragen wird) und
welche in dieser Sitzung stattfanden – im Normalfall „Keine Netzzugriffe seit dem Start“. Das Blatt
öffnet sich im PDF-Betrachter des Systems; von dort drucken oder sichern. Gesetzt wird es mit der
mitgelieferten typst-CLI, ohne Netz.

## 12. Kommandozeile

Das Programm `tftn` (aus dem Quelltext gebaut) arbeitet ohne Oberfläche:

| Befehl | Wirkung |
|---|---|
| `tftn neu --typ tftn-fachartikel <ordner> [--sprache en]` | Dokument aus einem Dokumenttyp anlegen (`--sprache en`: englische Vorlage) |
| `tftn check <ordner>` | prüfen, Fehler und fehlende Pakete melden |
| `tftn build <ordner> [-o ziel]` | PDF über die typst-CLI (nach `_renders/`) |
| `tftn build <ordner> --png [--ppi 144]` | Seitenbilder statt PDF |
| `tftn export <ordner> [--profil archiv] [--abnehmen]` | Export-Profil des Dokumenttyps |
| `tftn archiv <ordner>` | Archivpaket nach `export/` (PDF/A, Quelltext, Schriften, Pakete, Anleitung) |
| `tftn gegenprobe <ordner>` | die gleichwertige `typst compile`-Zeile ausgeben |
| `tftn serie <ordner> --daten <quelle> [--ausgabe einzeln\|gesamt\|beides] [--beidseitig] [--anpassen]` | ein PDF je Datensatz oder alle in einem (Serie) |
| `tftn katalog <ordner>` | Bausteine des Dokuments auflisten |
| `tftn typ-pruefen <ordner>` | alle Bausteine eines Dokumenttyps prüfen |

`tftn gegenprobe` zeigt, wie dasselbe PDF ohne TFTN entsteht – Ihr Dokument hängt nie an TFTN.

## 13. KI-Assistenten (MCP)

Über MCP (Model Context Protocol) kann ein KI-Assistent im offenen Dokument arbeiten – ein lokales Modell ebenso wie ein
Cloud-Dienst wie Claude: den
Quelltext lesen, Stellen ändern, das Formular im Fach „Dokument“ ausfüllen, Seiten der Vorschau ansehen, ein neues Dokument aus einem Typ anlegen
oder ein anderes öffnen. Jede Änderung erscheint sofort im Editor und in der Vorschau und lässt sich
mit Rückgängig zurücknehmen.

**Einschalten:** In den Einstellungen „MCP: KI-Assistenten … dürfen im offenen Dokument lesen und
schreiben“ anhaken. Solange MCP an ist, steht „MCP an“ in der Statusleiste; ein Klick darauf schaltet
es aus. Greift ein Assistent zu, pulsiert der Punkt davor, und für ein paar Sekunden steht da, was er
tut (etwa „MCP: Text geändert“); der Tooltip nennt den letzten Zugriff mit Uhrzeit. Auch in der
Schreibansicht bleibt der Hinweis sichtbar. Die Wahl gilt je Rechner und bleibt über einen Neustart erhalten.

**Im Assistenten eintragen:** Darunter steht die Zeile für Claude Code
(`claude mcp add tftn -- "<Pfad zu TFTN>" --mcp`); „Kopieren“ und im Terminal ausführen. Andere
Assistenten, auch solche mit lokalem Modell, tragen als Befehl das TFTN-Programm mit dem Argument
`--mcp` ein; die übliche `mcpServers`-Angabe (Claude Desktop, LM Studio u. a.) lautet etwa:

```json
{ "mcpServers": { "tftn": { "command": "/Applications/TFTN.app/Contents/MacOS/tftn-app", "args": ["--mcp"] } } }
```

Der Assistent spricht mit der laufenden App über eine Verbindung, die nur auf diesem Rechner besteht
und einen Zufallsschlüssel braucht. Ist TFTN geschlossen oder MCP aus, bekommt er eine Meldung.

**Beim Dokumentwechsel ausschalten:** Wer möchte, dass MCP nur für ein Dokument gilt, hakt „MCP
ausschalten, wenn ein anderes Dokument geöffnet wird“ an. Öffnen Sie dann selbst ein anderes Dokument,
geht MCP aus. Öffnet oder legt der Assistent eines an, pausiert MCP und TFTN fragt, ob es aktiv
bleiben soll („Aktiv lassen“ oder „MCP ausschalten“); bis dahin lehnt TFTN seine Aufrufe ab.

| Werkzeug | Wirkung |
|---|---|
| `status` | Dokument, Revision, gespeichert?, Ergebnis des letzten Typst-Laufs |
| `quelltext_lesen` | Quelltext der Hauptdatei, wie er im Editor steht |
| `text_ersetzen` | eine Stelle wörtlich ersetzen (oder jedes Vorkommen) |
| `quelltext_setzen` | den ganzen Quelltext ersetzen |
| `auswahl_lesen` | was du markiert hast und wo die Schreibmarke steht |
| `gliederung_lesen` | Überschriften und Kommentare, auch der eingebundenen Kapiteldateien |
| `dateien_auflisten` | Dateien im Dokumentordner |
| `datei_lesen` | eine Textdatei des Dokuments (Kapitel, `.bib`, `trennungen.txt` …) |
| `datei_ersetzen` | eine Stelle in einer solchen Datei ersetzen |
| `datei_schreiben` | eine solche Datei ganz schreiben oder neu anlegen |
| `literatur_lesen` | Einträge der Literaturdateien, zitiert oder nicht |
| `literatur_eintrag_speichern` | einen Eintrag in der `.bib` anlegen oder ändern (nur diesen) |
| `fassung_sichern` | den jetzigen Stand als Fassung festhalten |
| `rechtschreibung_pruefen` | unbekannte Wörter mit Zeile und Vorschlägen |
| `seite_ansehen` | eine Seite der Vorschau als Bild |
| `formular_lesen` | Felder und Werte des Formulars (Titel, Autoren, Datum …) |
| `formular_setzen` | mehrere Felder auf einmal setzen, geprüft wie im Fach; ein Rückgängig-Schritt |
| `typen_auflisten` | Dokumenttypen für ein neues Dokument |
| `dokument_anlegen` | neues Dokument aus einem Typ anlegen und öffnen |
| `dokument_oeffnen` | ein anderes Dokument öffnen (das offene wird vorher gespeichert) |

**Grenzen:** Der Assistent erreicht nur Dateien im Dokumentordner, nicht versteckte Ordner, `_lokal/`
oder `packages/`. Schreiben darf er nur Textdateien; die Hauptdatei ändert er über den Editor (mit
Rückgängig), die Formulardaten über das Formular. Ändert er eine andere Datei, etwa ein Kapitel, greift
Rückgängig im Editor nicht – TFTN legt den alten Inhalt deshalb vorher unter `.fassungen/dateien/` ab (auch bei Literatur).
Löschen kann der Assistent weder Dateien noch Literatureinträge.

### Inkognito: Personendaten nur als Ersatztext

Soll ein Assistent etwa einen Befund prüfen, mit Studien untermauern oder Fehler suchen, braucht er den
Namen der Patientin nicht. Mit **Inkognito** ersetzt TFTN Personendaten aus dem Formular durch
Ersatztexte, bevor irgendetwas an den Assistenten geht, und setzt die echten Werte wieder ein, wenn
er zurückschreibt.

- **Welche Felder:** Felder, die der Dokumenttyp als Personendaten kennzeichnet, sind von Haus aus
  inkognito – beim Befund Name, Geburtsdatum und Sozialversicherungsnummer. Im Fach „Dokument“ steht
  unter jedem Feld das Kreuz **„Inkognito für KI“**: Ankreuzen nimmt ein Feld dazu (etwa die
  Empfängerin eines Briefs), das Kreuz wegnehmen nimmt es heraus. Das gilt für dieses Dokument und
  steht in `tftn.toml` – dort nur der Feldname und gegebenenfalls Ihr Ersatztext, nie ein Wert.
- **Ersatztexte:** Die Vorlage schlägt sie vor, beim Befund „[Patientin]“, „[Patient]“ oder
  „[Patient/in]“ je nach dem Feld **Geschlecht** und „[geb. 1970]“ für das Geburtsdatum: Geschlecht
  und Geburtsjahr braucht eine medizinische Kontrolle, und beide gehen deshalb mit. Neben dem Kreuz
  können Sie für jedes Feld einen eigenen Ersatztext eintragen (ohne Klammern; leer: der Vorschlag der
  Vorlage). Gibt es mehrere Personen (eine Serie im Dokument), heißen sie „[Patientin]“, „[Patientin 2]“
  usw.
- **Was ersetzt wird:** die Werte aus der Datendatei (`dokument.toml`) und aus Datensätzen einer Serie,
  die im Dokumentordner liegen (TOML oder CSV) – überall, wo der Assistent sie zu sehen bekäme: im Quelltext, in
  Kapiteln und anderen Dateien, im Formular, in Dateinamen und im Pfad des Dokuments, in Meldungen.
  Erkannt werden der ganze Wert, die Teile eines Namens („Frau Musterfrau“ allein, auch
  „Musterfraus“), Datumswerte in den üblichen Schreibweisen (1970-02-01, 01.02.1970, 1. Februar 1970 …)
  und Nummern mit oder ohne Leerzeichen; Groß- und Kleinschreibung spielt keine Rolle. Jede
  Schreibweise bekommt ihren eigenen Ersatztext (etwa „[Patientin, Teil 2]“), damit TFTN beim
  Zurückschreiben genau das wieder einsetzt, was dastand.
- **Zurückschreiben:** Der Assistent lässt die Ersatztexte stehen oder verwendet sie im neuen Text;
  TFTN setzt die echten Werte ein, bevor etwas geschrieben wird. Einen Ersatztext, den TFTN nicht
  vergeben hat (etwa „[Patientin 7]“), lehnt es ab – er landet nie im Dokument.
- **Seitenbild und Meldungen:** Für `seite_ansehen` setzt TFTN die Seite eigens aus den Ersatztexten;
  der Assistent sieht also auch im Bild keinen Namen. Gelingt das nicht, bekommt er kein Bild. Bilder
  anderer Herkunft gibt TFTN bei Inkognito nicht heraus. Auch die Typst-Meldungen, die der Assistent
  bekommt, stammen aus einem solchen Lauf, nicht aus dem echten.
- **Über Dokumente hinweg:** Werte, die TFTN seit dem Start in einem Dokument ersetzt hat, ersetzt es
  bis zum Beenden auch in jedem anderen (etwa in einem Ordnernamen); ein Ersatztext behält so lange
  seine Bedeutung.
- **Sichtbar:** In der Statusleiste steht dann „MCP an · inkognito“, der Tooltip nennt die Felder.
  **„Was die KI sieht …“** im Fach „Dokument“ zeigt die Tabelle Ersatztext → echter Wert; sie bleibt auf
  dem Rechner.
- **Gesperrt statt halb:** Lässt sich die Datendatei oder ein Datensatz nicht lesen, kennt TFTN die
  Werte nicht sicher und gibt über MCP gar nichts heraus, bis der Fehler behoben ist („MCP an ·
  inkognito – gesperrt“).

**Grenzen von Inkognito:** Ersetzt wird nur, was TFTN als Wert eines Felds kennt. Ein Name, der nur im
Fließtext steht, eine andere Beugung als das Genitiv-s, ein Spitzname, ein Tippfehler oder ein Name,
der ohne Zwischenraum an einem anderen Wort klebt, wird nicht erkannt. Eingebundene Bilder und PDFs
(Scans, Unterschrift) kann TFTN nicht prüfen; die Antwort zum Seitenbild nennt sie. Lesen Sie deshalb
bei heiklen Dokumenten unter „Was die KI sieht …“ und im Quelltext nach, bevor Sie einen Cloud-Dienst
arbeiten lassen.

## 14. TFTN unterstützen

TFTN kostet nichts: kein Abo, keine Werbung, keine Daten. Wer es regelmäßig nutzt und etwas zurückgeben möchte, kann
auf [Ko-fi](https://ko-fi.com/docatprompt) einen Kaffee spendieren. Er fließt in konkrete Ziele: ein
Apple-Entwicklerkonto für eine signierte, notarisierte Mac-App (ohne Sicherheitswarnung beim ersten
Öffnen), eine eigene Website für TFTN und ein signierter Installer für Windows. Genauso willkommen
sind Fehlermeldungen und Wünsche auf der [Projektseite](https://github.com/DocAtPrompt/tftn/issues).

Der Link steht auch in „Über TFTN“ (F1); er öffnet die Seite nur auf Klick im Browser, und die
Einstellungen blenden ihn aus.
