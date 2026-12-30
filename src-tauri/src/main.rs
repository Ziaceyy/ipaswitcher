#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod device;
mod error;
mod ipa;
mod lang;

use error::{Failure, Result};
use ipa::{App, IpaInfo, Library};
use lang::tr;
use isideload::{
    anisette::remote_v3::RemoteV3AnisetteProvider,
    auth::apple_account::{AppleAccount, TwoFactorCallbackParams, TwoFactorCallbackResponse},
    dev::{certificates::DevelopmentCertificate, developer_session::DeveloperSession},
    sideload::{
        SideloaderBuilder,
        builder::{ExtensionsBehavior, ExtensionsBehaviorSelection, MaxCertsBehavior},
        install::install_app,
        sideloader::Sideloader,
    },
    util::{
        callbacks::{ExtensionsBehaviorCallbackBox, MaxCertsCallbackBox},
        device::IdeviceInfo,
        keyring_storage::KeyringStorage,
    },
};
use isideload::dev::devices::DevicesApi;
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::sync::{Mutex, oneshot};

const SERVICE: &str = "IPASwitcher";

type Session = Sideloader<MaxCertsCallbackBox, ExtensionsBehaviorCallbackBox>;

#[derive(Default)]
struct Engine {
    /// Verrouillé pendant toute une installation : une seule à la fois.
    session: Mutex<Option<Session>>,
    reply: std::sync::Mutex<Option<oneshot::Sender<Value>>>,
}

/// Pose une question à l'utilisateur et attend sa réponse ; `null` veut dire « annuler ».
async fn ask(app: &AppHandle, kind: &str, data: impl Serialize) -> Value {
    let (tx, rx) = oneshot::channel();
    *app.state::<Engine>().reply.lock().unwrap() = Some(tx);
    let _ = app.emit("ask", json!({ "kind": kind, "data": data }));
    let answer = tokio::time::timeout(Duration::from_secs(600), rx).await;
    answer.ok().and_then(|a| a.ok()).unwrap_or(Value::Null)
}

#[tauri::command]
fn answer(engine: State<Engine>, value: Value) {
    if let Some(tx) = engine.reply.lock().unwrap().take() {
        let _ = tx.send(value);
    }
}

fn storage() -> Box<KeyringStorage> {
    Box::new(KeyringStorage::new(SERVICE.into()))
}

/// Adresse et mot de passe, ensemble dans le coffre du système (Windows ou trousseau du Mac).
fn credentials() -> Result<Option<(String, String)>> {
    match keyring::Entry::new(SERVICE, "compte")?.get_password() {
        Ok(saved) => Ok(serde_json::from_str(&saved).ok()),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

async fn connect(app: &AppHandle, email: &str, password: &str) -> Result<Session> {
    let handle = app.clone();
    let two_factor = move |params: TwoFactorCallbackParams| {
        let app = handle.clone();
        async move {
            let reply = ask(&app, "code", params).await;
            Ok(serde_json::from_value(reply).unwrap_or(TwoFactorCallbackResponse::Abort))
        }
    };
    let mut account = AppleAccount::builder(email)
        .anisette_provider(RemoteV3AnisetteProvider::default_provider()?.set_storage(storage()))
        .login(password, two_factor)
        .await?;
    let developer = DeveloperSession::from_account(&mut account).await?;

    // Révoquer un certificat peut couper des apps signées ailleurs (Xcode) : jamais sans demander.
    let handle = app.clone();
    let choose_certs: MaxCertsCallbackBox = Box::new(move |certs: Vec<DevelopmentCertificate>| {
        let app = handle.clone();
        Box::pin(async move {
            let list: Vec<_> = certs
                .iter()
                .map(|c| json!({ "serial": c.serial_number, "name": c.name, "machine": c.machine_name }))
                .collect();
            Ok(serde_json::from_value(ask(&app, "certs", list).await).unwrap_or(None))
        })
    });
    Ok(SideloaderBuilder::new(developer, email.to_string())
        .machine_name(SERVICE.into())
        .storage(storage())
        .extensions_behavior(ExtensionsBehaviorSelection::Fixed(ExtensionsBehavior::ReuseMain))
        .max_certs_behavior(MaxCertsBehavior::Prompt(choose_certs))
        .build())
}

#[tauri::command]
fn account() -> Result<Option<String>> {
    Ok(credentials()?.map(|(email, _)| email))
}

#[tauri::command]
async fn login(app: AppHandle, engine: State<'_, Engine>, email: String, password: String) -> Result<()> {
    let email = email.trim().to_lowercase();
    let mut session = engine.session.lock().await;
    *session = Some(connect(&app, &email, &password).await?);
    keyring::Entry::new(SERVICE, "compte")?.set_password(&serde_json::to_string(&(email, password))?)?;
    Ok(())
}

#[tauri::command]
async fn logout(engine: State<'_, Engine>) -> Result<()> {
    *engine.session.lock().await = None;
    match keyring::Entry::new(SERVICE, "compte")?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(e.into()),
    }
}

#[tauri::command]
async fn devices() -> Result<Vec<device::Device>> {
    device::list().await
}

#[tauri::command]
async fn inspect(path: PathBuf) -> Result<IpaInfo> {
    ipa::read_ipa(&path)
}

fn library(app: &AppHandle) -> Result<Library> {
    Ok(Library(app.path().app_local_data_dir()?.join("apps")))
}

#[derive(Serialize)]
struct Listed {
    #[serde(flatten)]
    app: App,
    /// `null` quand l'iPhone n'a pas pu répondre.
    present: Option<bool>,
}

#[tauri::command]
async fn apps(app: AppHandle, udid: String) -> Result<Vec<Listed>> {
    let mut mine = library(&app)?.load()?;
    mine.retain(|a| a.udid == udid);
    if mine.is_empty() {
        return Ok(vec![]);
    }
    mine.sort_by_key(|a| a.expires);
    let installed = device::installed(&udid).await.ok();
    Ok(mine
        .into_iter()
        .map(|app| Listed { present: installed.as_ref().map(|i| i.contains(&app.bundle_id)), app })
        .collect())
}

#[tauri::command]
fn forget(app: AppHandle, udid: String, bundle_id: String) -> Result<()> {
    library(&app)?.forget(&udid, &bundle_id)
}

#[tauri::command]
async fn install(app: AppHandle, engine: State<'_, Engine>, udid: String, path: PathBuf) -> Result<()> {
    let mut session = engine.session.lock().await;
    ipa::read_ipa(&path)?;
    let staged = library(&app)?.stage(&path)?;
    let done = run(&app, &mut session, &udid, &staged).await;
    if done.is_err() {
        let _ = std::fs::remove_file(&staged);
    }
    done
}

#[tauri::command]
async fn renew(app: AppHandle, engine: State<'_, Engine>, udid: String, bundle_id: String) -> Result<()> {
    let mut session = engine.session.lock().await;
    let library = library(&app)?;
    let path = library.path(&library.find(&udid, &bundle_id)?);
    run(&app, &mut session, &udid, &path).await
}

async fn run(app: &AppHandle, session: &mut Option<Session>, udid: &str, ipa: &Path) -> Result<()> {
    let result = sign_and_install(app, session, udid, ipa).await;
    // Le moteur décompresse l'IPA ici et n'enlève pas tout.
    if let Some(name) = ipa.file_name() {
        let _ = std::fs::remove_dir_all(std::env::temp_dir().join(format!("{}_extracted", name.to_string_lossy())));
    }
    // Une session Apple finit par expirer : on repart d'une neuve, sauf si le souci vient de l'iPhone.
    if result.as_ref().is_err_and(|e| e.kind != "device") {
        *session = None;
    }
    result
}

async fn sign_and_install(app: &AppHandle, session: &mut Option<Session>, udid: &str, ipa: &Path) -> Result<()> {
    let progress = |step: &str, value: f64| {
        let _ = app.emit("progress", json!({ "step": step, "value": value }));
    };
    progress(tr("Connecting to the iPhone", "Connexion à l’iPhone"), 0.0);
    let provider = device::provider(udid).await?;
    device::trust(udid, &provider).await?;

    progress(tr("Connecting to Apple", "Connexion à Apple"), 0.03);
    if session.is_none() {
        let (email, password) = credentials()?.ok_or_else(|| Failure::new("login", tr("Sign in with your Apple ID.", "Connectez votre Apple ID."), ""))?;
        *session = Some(connect(app, &email, &password).await?);
    }
    let engine = session.as_mut().expect("session ouverte juste au-dessus");
    let team = engine.get_team().await?;
    let info = IdeviceInfo::from_device(&provider).await?;
    engine.get_dev_session().ensure_device_registered(&team, &info.name, &info.udid, None).await?;

    let signing = async |value: f32| progress(tr("Signing", "Signature"), 0.05 + value as f64 * 0.7);
    let (signed, _) = engine.sign_app(ipa.to_path_buf(), Some(team), Some(signing), None, Some(udid)).await?;
    let info = ipa::info_from_plist(&std::fs::read(signed.join("Info.plist"))?)?;
    let expires = ipa::profile_expiry(&std::fs::read(signed.join("embedded.mobileprovision"))?)
        .ok_or_else(|| Failure::new("apple", tr("The profile Apple sent can’t be read.", "Le profil envoyé par Apple est illisible."), "ExpirationDate absente"))?;

    install_app(&provider, &signed, |percent| {
        let step = if percent < 70 { tr("Sending to the iPhone", "Envoi sur l’iPhone") } else { tr("Installing", "Installation") };
        progress(step, 0.4 + percent as f64 * 0.006);
    })
    .await?;

    library(app)?.record(
        ipa,
        App {
            udid: udid.into(),
            bundle_id: info.bundle_id,
            name: info.name,
            version: info.version,
            file: String::new(),
            expires,
        },
    )
}

#[tauri::command]
fn restart(app: AppHandle) {
    app.request_restart();
}

fn main() {
    #[allow(deprecated)] // le moteur impose ring
    let _ = rustls::crypto::ring::default_provider().install_default();
    isideload::init().expect("initialisation du moteur");
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        // L’interface connaît la langue avant de s’afficher.
        .plugin(tauri::plugin::Builder::<tauri::Wry>::new("lang").js_init_script(format!("window.FRENCH = {}", *lang::FRENCH)).build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        // Affichée une fois prête : sinon, un éclair blanc en mode sombre.
        .on_page_load(|webview, page| {
            if page.event() == tauri::webview::PageLoadEvent::Finished {
                let _ = webview.window().show();
            }
        })
        .manage(Engine::default())
        .setup(|app| {
            let journal = tracing_appender::rolling::Builder::new()
                .rotation(tracing_appender::rolling::Rotation::DAILY)
                .filename_prefix("ipaswitcher")
                .filename_suffix("log")
                .max_log_files(5)
                .build(app.path().app_log_dir()?)?;
            tracing_subscriber::fmt()
                .with_max_level(tracing::Level::INFO)
                .with_ansi(false)
                .with_writer(std::sync::Mutex::new(journal))
                .init();
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            answer, account, login, logout, devices, inspect, apps, forget, install, renew, restart
        ])
        .run(tauri::generate_context!())
        .expect("lancement d'IPASwitcher");
}
