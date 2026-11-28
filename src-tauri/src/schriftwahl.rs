//! Weitere Schriften fürs Dokument: eine installierte Schrift oder eine Schriftdatei, als ganze
//! Familie nach `fonts/` kopiert (`tftn_core::schriften::familie_einbinden`). Systemschriften
//! kommen nie direkt in den Schriftpfad; so sehen Vorschau, typst-CLI und Gegenprobe-Zeile dieselben
//! Dateien, auch auf einem anderen Rechner.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Mutex;

use serde::Serialize;
use tauri::State;
use tftn_core::schriften::{self, Familie};
use tftn_sprachen::tr;
use typst::World as _;

use crate::Zustand;

/// Die Systemschriften, einmal je Lauf der App gesucht (das Lesen dauert einen Moment).
static SYSTEM: Mutex<Option<Vec<Familie>>> = Mutex::new(None);

#[derive(Serialize)]
pub struct FamilieJs {
    name: String,
    schnitte: usize,
    /// Byte
    groesse: u64,
    /// Zeichen, die das Dokument in seiner Sprache braucht und die der Schrift fehlen.
    fehlend: String,
    /// Das Dokument kennt die Familie schon (eingebunden oder aus dem Vorrat).
    vorhanden: bool,
    /// Schriftdatei, aus der die Familie kommt; `None`: installiert.
    datei: Option<String>,
}

/// Sprache des Dokuments und die Familien, die es schon kennt.
fn dokument(zustand: &Zustand) -> Result<(String, BTreeSet<String>), String> {
    let sprache = zustand
        .sitzung
        .lock()
        .unwrap()
        .as_ref()
        .map(|s| crate::reiter::haupt_spiegel(s).quelle().clone())
        .ok_or_else(|| tr!("kein Dokument geöffnet"))?;
    let sprache = tftn_edit::seite_lesen(&sprache)
        .sprache
        .unwrap_or_else(|| "en".into());
    let vorhanden = zustand
        .vorschau
        .lock()
        .unwrap()
        .clone()
        .map(|v| {
            v.lock()
                .unwrap()
                .world()
                .book()
                .families()
                .map(|(n, _)| n.to_string())
                .collect()
        })
        .unwrap_or_default();
    Ok((sprache, vorhanden))
}

fn js(f: &Familie, sprache: &str, vorhanden: &BTreeSet<String>, datei: Option<&str>) -> FamilieJs {
    FamilieJs {
        name: f.name.clone(),
        schnitte: f.schnitte,
        groesse: f.groesse(),
        fehlend: schriften::fehlende_zeichen(&f.info, sprache)
            .into_iter()
            .collect(),
        vorhanden: vorhanden.contains(&f.name),
        datei: datei.map(String::from),
    }
}

/// Die auf diesem Rechner installierten Schriftfamilien; `neu` sucht noch einmal.
#[tauri::command(async)]
pub fn schriften_suchen(
    neu: Option<bool>,
    zustand: State<'_, Zustand>,
) -> Result<Vec<FamilieJs>, String> {
    let (sprache, vorhanden) = dokument(&zustand)?;
    let mut gemerkt = SYSTEM.lock().unwrap();
    if neu == Some(true) {
        *gemerkt = None;
    }
    let liste = gemerkt.get_or_insert_with(schriften::systemfamilien);
    Ok(liste
        .iter()
        .map(|f| js(f, &sprache, &vorhanden, None))
        .collect())
}

/// Die Familien in einer Schriftdatei (samt Schnitten aus demselben Ordner).
#[tauri::command(async)]
pub fn schriftdatei_lesen(
    pfad: String,
    zustand: State<'_, Zustand>,
) -> Result<Vec<FamilieJs>, String> {
    let (sprache, vorhanden) = dokument(&zustand)?;
    let familien = schriften::dateifamilien(Path::new(&pfad));
    if familien.is_empty() {
        return Err(tr!(
            "{datei} ist keine lesbare Schriftdatei (.otf, .ttf, .otc, .ttc).",
            datei = pfad
        ));
    }
    Ok(familien
        .iter()
        .map(|f| js(f, &sprache, &vorhanden, Some(&pfad)))
        .collect())
}

#[derive(Serialize)]
pub struct EingebundenJs {
    /// Neu nach `fonts/` kopierte Dateien.
    dateien: Vec<String>,
    /// Byte
    groesse: u64,
}

/// Kopiert die Familie `name` (installiert oder aus `datei`) nach `fonts/`, liest die Schriften der
/// Vorschau neu und übersetzt noch einmal. Die Schrift setzt danach die Oberfläche (Fach „Seite“).
#[tauri::command(async)]
pub fn schrift_hinzufuegen(
    name: String,
    datei: Option<String>,
    zustand: State<'_, Zustand>,
) -> Result<EingebundenJs, String> {
    let familie = match &datei {
        Some(d) => schriften::dateifamilien(Path::new(d))
            .into_iter()
            .find(|f| f.name == name),
        None => SYSTEM
            .lock()
            .unwrap()
            .get_or_insert_with(schriften::systemfamilien)
            .iter()
            .find(|f| f.name == name)
            .cloned(),
    }
    .ok_or_else(|| {
        tr!(
            "Die Schrift „{name}“ ist nicht mehr zu finden.",
            name = name
        )
    })?;

    let sitzung = zustand.sitzung.lock().unwrap();
    let s = sitzung
        .as_ref()
        .ok_or_else(|| tr!("kein Dokument geöffnet"))?;
    let erstmals = !s.projekt.schriften().is_dir();
    let dateien = schriften::familie_einbinden(&s.projekt, &familie).map_err(|e| e.to_string())?;
    let vorschau = zustand.vorschau.lock().unwrap().clone();
    if let Some(v) = &vorschau {
        let mut v = v.lock().unwrap();
        // Ab jetzt hat das Dokument `fonts/`, und die Gegenprobe-Zeile nennt nur noch diesen Ordner:
        // Was es bisher aus dem Vorrat benutzt, kommt gleich mit.
        if erstmals
            && let Some(gut) = v.gut()
            && let Err(e) = schriften::einbinden(&s.projekt, &gut.dokument)
        {
            eprintln!("Bisherige Schriften nicht eingebunden: {e}");
        }
        v.schriften_neu_lesen(&s.projekt);
    }
    tftn_manifest::anlegen::readme_schriften_abgleichen(&s.projekt.wurzel)
        .map_err(|e| e.to_string())?;
    crate::kompilieren_lassen(&zustand, s);
    Ok(EingebundenJs {
        dateien,
        groesse: familie.groesse(),
    })
}

// --- Schriften des Dokuments entfernen --------------------------------------------------------

#[derive(Serialize)]
pub struct EigeneSchriftJs {
    familien: Vec<String>,
    /// Pfade relativ zu `fonts/`
    dateien: Vec<String>,
    /// Byte
    groesse: u64,
    /// Kommt im zuletzt gesetzten Stand vor oder ist die eingestellte Schrift (ohne gesetzten
    /// Stand: immer, damit „Ungenutzte entfernen“ nichts Benutztes erwischt).
    benutzt: bool,
    /// Grundschrift des Dokumenttyps (`[tool.tftn] schriften`); bleibt immer.
    geschuetzt: bool,
}

/// Dateinamen der Grundschriften des Dokumenttyps (leer ohne Typ).
fn typschriften(projekt: &tftn_core::Projekt) -> BTreeSet<String> {
    let Ok(paket) = tftn_manifest::Typpaket::vom_projekt(projekt) else {
        return BTreeSet::new();
    };
    let Ok(manifest) = paket.manifest() else {
        return BTreeSet::new();
    };
    manifest
        .schriften
        .iter()
        .filter_map(|s| Path::new(s).file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .collect()
}

fn ist_typschrift(datei: &str, typ: &BTreeSet<String>) -> bool {
    !datei.contains('/') && typ.contains(datei)
}

/// Die Schriften in `fonts/` fürs Fach „Seite“. `doc` ist der zuletzt gesetzte Stand, `gesetzt`
/// die eingestellte Schrift (`#set text(font: …)`).
pub fn eigene(
    projekt: &tftn_core::Projekt,
    doc: Option<&tftn_core::PagedDocument>,
    gesetzt: Option<&str>,
) -> Vec<EigeneSchriftJs> {
    let typ = typschriften(projekt);
    let benutzt: Option<BTreeSet<String>> = doc.map(|d| {
        schriften::benutzt(d)
            .into_iter()
            .map(|(f, _)| f.to_lowercase())
            .chain(gesetzt.map(str::to_lowercase))
            .collect()
    });
    schriften::eigene_schriften(projekt)
        .into_iter()
        .map(|s| EigeneSchriftJs {
            benutzt: benutzt
                .as_ref()
                .is_none_or(|b| s.familien.iter().any(|f| b.contains(&f.to_lowercase()))),
            geschuetzt: s.dateien.iter().any(|d| ist_typschrift(d, &typ)),
            familien: s.familien,
            dateien: s.dateien,
            groesse: s.groesse,
        })
        .collect()
}

#[derive(Serialize)]
pub struct EntferntJs {
    familien: Vec<String>,
    /// Byte
    groesse: u64,
}

/// Legt Schriften aus `fonts/` in den Papierkorb (nur ganze Familien, nie Grundschriften des
/// Dokumenttyps), liest die Schriften der Vorschau neu und übersetzt noch einmal.
#[tauri::command(async)]
pub fn schriften_entfernen(
    dateien: Vec<String>,
    zustand: State<'_, Zustand>,
) -> Result<EntferntJs, String> {
    let sitzung = zustand.sitzung.lock().unwrap();
    let s = sitzung
        .as_ref()
        .ok_or_else(|| tr!("kein Dokument geöffnet"))?;
    let typ = typschriften(&s.projekt);
    if let Some(d) = dateien.iter().find(|d| ist_typschrift(d, &typ)) {
        return Err(tr!(
            "„{datei}“ gehört zum Dokumenttyp und bleibt im Dokument.",
            datei = d
        ));
    }
    let weg = schriften::schriften_entfernen(&s.projekt, &dateien, papierkorb)?;
    if let Some(v) = zustand.vorschau.lock().unwrap().clone() {
        v.lock().unwrap().schriften_neu_lesen(&s.projekt);
    }
    crate::kompilieren_lassen(&zustand, s);
    Ok(EntferntJs {
        familien: weg.iter().flat_map(|g| g.familien.clone()).collect(),
        groesse: weg.iter().map(|g| g.groesse).sum(),
    })
}

fn papierkorb(pfade: &[std::path::PathBuf]) -> Result<(), String> {
    #[allow(unused_mut)]
    let mut korb = trash::TrashContext::default();
    // Ohne Finder: keine Rückfrage nach der Erlaubnis, den Finder zu steuern.
    #[cfg(target_os = "macos")]
    {
        use trash::macos::{DeleteMethod, TrashContextExtMacos};
        korb.set_delete_method(DeleteMethod::NsFileManager);
    }
    korb.delete_all(pfade).map_err(|e| {
        tr!(
            "Konnte die Schrift nicht in den Papierkorb legen: {fehler}",
            fehler = e
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typschrift(datei: &str) -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../types/tftn-fachartikel/schriften")
            .join(datei)
    }

    #[test]
    fn verwendet_und_dokumenttyp_im_fach() {
        let o = std::env::temp_dir().join(format!("tftn-app-eigene-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&o);
        std::fs::create_dir_all(&o).unwrap();
        std::fs::write(
            o.join("tftn.toml"),
            "tftn = 1\ntypst = \"0.15.1\"\nhaupt = \"main.typ\"\nzeitstempel = 2026-10-31T00:00:00Z\n",
        )
        .unwrap();
        std::fs::write(
            o.join("main.typ"),
            "#set text(font: \"Libertinus Serif\")\nHallo\n",
        )
        .unwrap();
        let p = tftn_core::Projekt::oeffnen(&o).unwrap();
        for d in ["LibertinusSerif-Regular.otf", "DejaVuSansMono.ttf"] {
            let f = &schriften::dateifamilien(&typschrift(d))[0];
            schriften::familie_einbinden(&p, f).unwrap();
        }

        // Ohne gesetzten Stand gilt alles als verwendet; ohne Typ ist nichts geschützt.
        let ohne = eigene(&p, None, None);
        assert!(ohne.iter().all(|s| s.benutzt && !s.geschuetzt));

        let doc = tftn_core::kompilieren(&tftn_core::ProjektWorld::neu(&p).unwrap())
            .dokument
            .unwrap();
        let mit = eigene(&p, Some(&doc), None);
        let benutzt: Vec<(&str, bool)> = mit
            .iter()
            .map(|s| (s.familien[0].as_str(), s.benutzt))
            .collect();
        assert_eq!(
            benutzt,
            [("DejaVu Sans Mono", false), ("Libertinus Serif", true)]
        );
        // Die eingestellte Schrift zählt auch, wenn sie (noch) nicht im Satz vorkommt.
        assert!(
            eigene(&p, Some(&doc), Some("dejavu sans mono"))
                .iter()
                .all(|s| s.benutzt)
        );

        assert!(ist_typschrift(
            "DejaVuSansMono.ttf",
            &BTreeSet::from(["DejaVuSansMono.ttf".into()])
        ));
        assert!(!ist_typschrift(
            "unter/DejaVuSansMono.ttf",
            &BTreeSet::from(["DejaVuSansMono.ttf".into()])
        ));
        let _ = std::fs::remove_dir_all(&o);
    }
}
