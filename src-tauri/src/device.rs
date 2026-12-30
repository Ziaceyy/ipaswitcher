//! L'iPhone branché : le trouver, obtenir sa confiance, savoir ce qui y est installé.
use crate::{error::{Failure, Result}, lang::tr};
use idevice::{
    IdeviceError, IdeviceService,
    installation_proxy::InstallationProxyClient,
    lockdown::LockdownClient,
    provider::UsbmuxdProvider,
    usbmuxd::{Connection, UsbmuxdAddr, UsbmuxdConnection, UsbmuxdDevice},
};
use serde::Serialize;
use std::{collections::HashSet, time::Duration};
use tokio::time::timeout;

#[derive(Serialize)]
pub struct Device {
    udid: String,
    name: String,
    version: String,
}

fn no_driver() -> &'static str {
    if cfg!(target_os = "macos") {
        tr("The Mac can’t talk to the iPhone. Restart the Mac.", "Le Mac n’arrive pas à parler à l’iPhone. Redémarrez le Mac.")
    } else {
        tr("“Apple Devices” is missing. Install it from the Microsoft Store.", "Il manque « Appareils Apple », à installer depuis le Microsoft Store.")
    }
}

async fn usbmuxd() -> Result<UsbmuxdConnection> {
    UsbmuxdConnection::default()
        .await
        .map_err(|e| Failure::new("driver", no_driver(), e))
}

fn provider_of(device: &UsbmuxdDevice) -> Result<UsbmuxdProvider> {
    let addr = UsbmuxdAddr::from_env_var().map_err(|e| Failure::new("driver", tr("The Apple driver is misconfigured.", "Le pilote Apple est mal configuré."), e))?;
    Ok(device.to_provider(addr, "ipaswitcher"))
}

/// Un iPhone synchronisé en Wi-Fi apparaît deux fois : le câble passe en premier.
async fn connected() -> Result<Vec<UsbmuxdDevice>> {
    let mut devices = usbmuxd().await?.get_devices().await?;
    devices.sort_by_key(|d| !matches!(d.connection_type, Connection::Usb));
    let mut seen = HashSet::new();
    devices.retain(|d| seen.insert(d.udid.clone()));
    Ok(devices)
}

pub async fn list() -> Result<Vec<Device>> {
    let mut found = vec![];
    for d in connected().await? {
        let provider = provider_of(&d)?;
        let read = timeout(Duration::from_secs(3), async {
            let mut lockdown = LockdownClient::connect(&provider).await?;
            let name = lockdown.get_value(Some("DeviceName"), None).await?;
            let version = lockdown.get_value(Some("ProductVersion"), None).await?;
            Ok::<_, IdeviceError>((name, version))
        });
        // Un appareil qui ne répond pas encore sera relu au prochain passage.
        if let Ok(Ok((name, version))) = read.await {
            found.push(Device {
                udid: d.udid.clone(),
                name: name.as_string().unwrap_or("iPhone").into(),
                version: version.as_string().unwrap_or_default().into(),
            });
        }
    }
    Ok(found)
}

pub async fn provider(udid: &str) -> Result<UsbmuxdProvider> {
    let devices = connected().await?;
    provider_of(devices.iter().find(|d| d.udid == udid).ok_or(IdeviceError::DeviceNotFound)?)
}

/// Vérifie que l'iPhone fait confiance à cet ordinateur, sinon fait apparaître « Se fier à cet ordinateur ».
pub async fn trust(udid: &str, provider: &UsbmuxdProvider) -> Result<()> {
    let mut mux = usbmuxd().await?;
    if let Ok(record) = mux.get_pair_record(udid).await {
        match LockdownClient::connect(provider).await?.start_session(&record).await {
            Ok(_) => return Ok(()),
            Err(IdeviceError::InvalidHostID) => {} // confiance retirée côté iPhone
            Err(e) => return Err(e.into()),
        }
    }
    let host = uuid::Uuid::new_v4().to_string().to_uppercase();
    let buid = mux.get_buid().await?;
    let mut lockdown = LockdownClient::connect(provider).await?;
    let record = timeout(Duration::from_secs(90), lockdown.pair(host, buid, Some("IPASwitcher")))
        .await
        .map_err(|_| IdeviceError::PairingDialogResponsePending)??;
    Ok(mux.save_pair_record(udid, record.serialize()?).await?)
}

pub async fn installed(udid: &str) -> Result<HashSet<String>> {
    let provider = provider(udid).await?;
    let lookup = async { InstallationProxyClient::connect(&provider).await?.get_apps(Some("User"), None).await };
    let apps = timeout(Duration::from_secs(10), lookup).await.map_err(|_| IdeviceError::Timeout)??;
    Ok(apps.into_keys().collect())
}
