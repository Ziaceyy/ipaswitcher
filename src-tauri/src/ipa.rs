//! Lecture des IPA et bibliothèque des apps installées (apps.json + une copie de chaque IPA pour la renouveler).
use crate::error::{Failure, Result};
use crate::lang::tr;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{Cursor, Read},
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

#[derive(Serialize)]
pub struct IpaInfo {
    pub name: String,
    pub version: String,
    pub bundle_id: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct App {
    pub udid: String,
    /// Identifiant sur l'iPhone, donc avec l'équipe Apple à la fin.
    pub bundle_id: String,
    pub name: String,
    pub version: String,
    pub file: String,
    /// Fin de validité, en millisecondes Unix.
    pub expires: u64,
}

fn invalid(detail: impl ToString) -> Failure {
    Failure::new("ipa", tr("This file isn’t a valid IPA.", "Ce fichier n’est pas une IPA valide."), detail)
}

pub fn read_ipa(path: &Path) -> Result<IpaInfo> {
    let mut zip = zip::ZipArchive::new(fs::File::open(path)?).map_err(invalid)?;
    let plist_name = zip
        .file_names()
        .filter_map(std::result::Result::ok)
        .find(|n| {
            let mut parts = n.split('/');
            parts.next() == Some("Payload")
                && parts.next().is_some_and(|p| p.ends_with(".app"))
                && parts.next() == Some("Info.plist")
                && parts.next().is_none()
        })
        .map(|n| n.into_owned())
        .ok_or_else(|| invalid("Payload/*.app/Info.plist introuvable"))?;
    let mut bytes = Vec::new();
    // Un Info.plist pèse quelques Ko : la limite évite qu'une archive piégée remplisse la mémoire.
    zip.by_name(&plist_name).map_err(invalid)?.take(16 << 20).read_to_end(&mut bytes)?;
    info_from_plist(&bytes)
}

pub fn info_from_plist(bytes: &[u8]) -> Result<IpaInfo> {
    let plist = plist::Value::from_reader(Cursor::new(bytes)).map_err(invalid)?;
    let get = |key: &str| {
        plist.as_dictionary()?.get(key)?.as_string().filter(|s| !s.is_empty()).map(str::to_string)
    };
    let bundle_id = get("CFBundleIdentifier").ok_or_else(|| invalid("CFBundleIdentifier absent"))?;
    Ok(IpaInfo {
        name: get("CFBundleDisplayName").or_else(|| get("CFBundleName")).unwrap_or_else(|| bundle_id.clone()),
        version: get("CFBundleShortVersionString").or_else(|| get("CFBundleVersion")).unwrap_or_default(),
        bundle_id,
    })
}

/// Le profil est un message signé (CMS) qui contient un plist XML en clair.
pub fn profile_expiry(profile: &[u8]) -> Option<u64> {
    let find = |needle: &[u8]| profile.windows(needle.len()).position(|w| w == needle);
    let (start, end) = (find(b"<?xml")?, find(b"</plist>")? + b"</plist>".len());
    let plist = plist::Value::from_reader_xml(profile.get(start..end)?).ok()?;
    let date = plist.as_dictionary()?.get("ExpirationDate")?.as_date()?;
    let since = std::time::SystemTime::from(date).duration_since(UNIX_EPOCH).ok()?;
    Some(since.as_millis() as u64)
}

pub struct Library(pub PathBuf);

impl Library {
    pub fn load(&self) -> Result<Vec<App>> {
        match fs::read(self.0.join("apps.json")) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(vec![]),
            Err(e) => Err(e.into()),
        }
    }

    // Écriture à côté puis renommage : une coupure ne laisse jamais une liste à moitié écrite.
    fn save(&self, apps: &[App]) -> Result<()> {
        let tmp = self.0.join("apps.json.tmp");
        fs::write(&tmp, serde_json::to_vec_pretty(apps)?)?;
        Ok(fs::rename(tmp, self.0.join("apps.json"))?)
    }

    pub fn path(&self, app: &App) -> PathBuf {
        self.0.join(&app.file)
    }

    /// Copie l'IPA avant l'installation : le renouvellement ne dépend plus du fichier d'origine.
    pub fn stage(&self, ipa: &Path) -> Result<PathBuf> {
        fs::create_dir_all(&self.0)?;
        let staged = self.0.join("en-cours.ipa");
        fs::copy(ipa, &staged)?;
        Ok(staged)
    }

    pub fn find(&self, udid: &str, bundle_id: &str) -> Result<App> {
        self.load()?
            .into_iter()
            .find(|a| a.udid == udid && a.bundle_id == bundle_id)
            .ok_or_else(|| Failure::new("ipa", tr("This app is no longer in the list.", "Cette app n’est plus dans la liste."), bundle_id))
    }

    /// Range l'IPA qui vient d'être installée et met sa fiche à jour.
    pub fn record(&self, ipa: &Path, mut app: App) -> Result<()> {
        // L'identifiant vient de l'IPA : on n'en garde que des caractères sûrs pour un nom de fichier.
        app.file = format!("{}_{}.ipa", app.udid, app.bundle_id)
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || ".-_".contains(c) { c } else { '_' })
            .collect();
        let mut apps = self.load()?;
        let dest = self.path(&app);
        if ipa != dest {
            fs::rename(ipa, &dest)?;
        }
        apps.retain(|a| !(a.udid == app.udid && a.bundle_id == app.bundle_id));
        apps.push(app);
        self.save(&apps)
    }

    pub fn forget(&self, udid: &str, bundle_id: &str) -> Result<()> {
        let app = self.find(udid, bundle_id)?;
        let mut apps = self.load()?;
        apps.retain(|a| !(a.udid == udid && a.bundle_id == bundle_id));
        self.save(&apps)?;
        match fs::remove_file(self.path(&app)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    const INFO: &str = r#"<?xml version="1.0"?><plist version="1.0"><dict><key>CFBundleIdentifier</key><string>app.test</string><key>CFBundleName</key><string>Test</string><key>CFBundleShortVersionString</key><string>1.2</string></dict></plist>"#;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ipaswitcher-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn ipa(path: &Path, entries: &[&str]) {
        let mut z = zip::ZipWriter::new(fs::File::create(path).unwrap());
        for e in entries {
            z.start_file(*e, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(INFO.as_bytes()).unwrap();
        }
        z.finish().unwrap();
    }

    #[test]
    fn reads_main_app_and_rejects_the_rest() {
        let d = dir("lecture");
        ipa(&d.join("ok.ipa"), &["Payload/A.app/PlugIns/B.appex/Info.plist", "Payload/A.app/Info.plist"]);
        let info = read_ipa(&d.join("ok.ipa")).unwrap();
        assert_eq!((info.name.as_str(), info.version.as_str(), info.bundle_id.as_str()), ("Test", "1.2", "app.test"));
        ipa(&d.join("vide.ipa"), &["Payload/A.app/PlugIns/B.appex/Info.plist"]);
        assert!(read_ipa(&d.join("vide.ipa")).is_err());
        fs::write(d.join("faux.ipa"), b"pas un zip").unwrap();
        assert!(read_ipa(&d.join("faux.ipa")).is_err());
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn reads_expiry_inside_signed_profile() {
        let xml = r#"<?xml version="1.0"?><plist version="1.0"><dict><key>ExpirationDate</key><date>2027-01-06T00:00:00Z</date></dict></plist>"#;
        let blob = [b"\x30\x82\xff\x00".as_slice(), xml.as_bytes(), b"\x00\xfe signature"].concat();
        assert_eq!(profile_expiry(&blob), Some(1_799_193_600_000));
        assert_eq!(profile_expiry(b"</plist> <?xml"), None);
    }

    #[test]
    fn library_replaces_renews_and_forgets() {
        let lib = Library(dir("liste"));
        let app = |version: &str| App {
            udid: "U1".into(), bundle_id: "../app.test".into(), name: "Test".into(),
            version: version.into(), file: String::new(), expires: 1,
        };
        let source = lib.0.join("source.ipa");
        fs::write(&source, b"ipa").unwrap();
        for v in ["1", "2"] {
            let staged = lib.stage(&source).unwrap();
            lib.record(&staged, app(v)).unwrap();
        }
        let saved = lib.find("U1", "../app.test").unwrap();
        assert_eq!((lib.load().unwrap().len(), saved.version.as_str()), (1, "2"));
        assert!(source.exists() && !saved.file.contains('/'));
        // Renouveler part de la copie déjà rangée : elle doit survivre.
        lib.record(&lib.path(&saved), saved.clone()).unwrap();
        assert!(lib.path(&saved).exists());
        lib.forget("U1", "../app.test").unwrap();
        assert!(lib.load().unwrap().is_empty() && !lib.path(&saved).exists());
        fs::write(lib.0.join("apps.json"), b"{abime").unwrap();
        assert!(lib.load().is_err());
        fs::remove_dir_all(&lib.0).unwrap();
    }
}
