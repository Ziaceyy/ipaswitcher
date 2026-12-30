//! Une erreur que l’interface sait montrer : une phrase claire, et le détail technique à part.
use crate::lang::tr;
use serde::Serialize;

pub type Result<T> = std::result::Result<T, Failure>;

#[derive(Debug, Clone, Serialize)]
pub struct Failure {
    pub kind: &'static str,
    pub message: String,
    pub detail: String,
}

impl Failure {
    pub fn new(kind: &'static str, message: impl Into<String>, detail: impl ToString) -> Self {
        Self { kind, message: message.into(), detail: detail.to_string() }
    }
}

// Les textes viennent d’isideload 1.0.2 et d’idevice 0.1.69 ; le premier trouvé gagne.
const KNOWN: &[(&str, &str, &str, &str)] = &[
    ("No 2FA", "cancel", "Sign-in canceled.", "Connexion annulée."),
    ("Auth error -20209", "login", "Apple has locked this account. Unlock it at iforgot.apple.com.", "Apple a verrouillé ce compte. Débloquez-le sur iforgot.apple.com."),
    ("Auth error -20101", "login", "Wrong email or password.", "Adresse ou mot de passe incorrect."),
    ("Auth error -22406", "login", "Wrong email or password.", "Adresse ou mot de passe incorrect."),
    ("Auth error", "login", "Apple refused the sign-in.", "Apple a refusé la connexion."),
    ("Additional authentication required", "login", "Apple wants one more check. Sign in once at account.apple.com.", "Apple demande une vérification de plus. Connectez-vous une fois sur account.apple.com."),
    ("anisette", "apple", "The sign-in service isn’t responding. Try again in a few minutes.", "Le service de connexion ne répond pas. Réessayez dans quelques minutes."),
    ("Developer error 1102", "apple", "Apple doesn’t let accounts under 18 install apps this way.", "Apple refuse les comptes de moins de 18 ans pour installer des apps."),
    ("Developer error 7460", "cancel", "No certificate removed.", "Aucun certificat retiré."),
    ("Not enough available app IDs", "apple", "Apple allows 10 new apps per week. Try again in a few days.", "Apple limite les nouvelles apps à 10 par semaine. Réessayez dans quelques jours."),
    ("maximum number of installed apps", "device", "3 apps are already installed this way. Delete one from the iPhone.", "Déjà 3 apps installées de cette façon. Supprimez-en une de l’iPhone."),
    ("DeviceOSVersionTooLow", "device", "This app needs a newer version of iOS.", "Cette app demande une version d’iOS plus récente."),
    ("Application verification failed", "device", "The iPhone rejected this app’s signature.", "L’iPhone a refusé la signature de cette app."),
    ("trust dialog pending", "device", "Tap “Trust” on the iPhone, then try again.", "Touchez « Se fier » sur l’iPhone, puis réessayez."),
    ("user denied pairing", "device", "The iPhone refused this computer. Plug it in again and tap “Trust”.", "L’iPhone a refusé cet ordinateur. Rebranchez-le et touchez « Se fier »."),
    ("device is locked", "device", "Unlock the iPhone, then try again.", "Déverrouillez l’iPhone, puis réessayez."),
    ("device locked", "device", "Unlock the iPhone, then try again.", "Déverrouillez l’iPhone, puis réessayez."),
    ("device not found", "device", "The iPhone is no longer connected.", "L’iPhone n’est plus branché."),
    ("device socket io failed", "device", "The connection to the iPhone was lost. Plug it in again and retry.", "La liaison avec l’iPhone s’est coupée. Rebranchez-le et réessayez."),
    ("Invalid bundle", "ipa", "This IPA is damaged or incomplete.", "Cette IPA est abîmée ou incomplète."),
    ("error sending request", "apple", "No response from Apple. Check your internet connection.", "Pas de réponse d’Apple. Vérifiez votre connexion Internet."),
];

pub fn explain(detail: String) -> Failure {
    tracing::error!("{detail}");
    let (kind, message) = KNOWN
        .iter()
        .find(|(text, ..)| detail.contains(text))
        .map_or(("other", tr("Something went wrong.", "Quelque chose n’a pas marché.")), |(_, kind, en, fr)| (*kind, tr(en, fr)));
    Failure::new(kind, message, detail)
}

impl From<rootcause::Report> for Failure {
    fn from(e: rootcause::Report) -> Self {
        explain(e.to_string())
    }
}
impl From<idevice::IdeviceError> for Failure {
    fn from(e: idevice::IdeviceError) -> Self {
        explain(e.to_string())
    }
}
impl From<keyring::Error> for Failure {
    fn from(e: keyring::Error) -> Self {
        Failure::new("other", tr("The computer’s password vault isn’t responding.", "Le coffre de mots de passe de l’ordinateur ne répond pas."), e)
    }
}
impl From<std::io::Error> for Failure {
    fn from(e: std::io::Error) -> Self {
        Failure::new("file", tr("A file couldn’t be read or written.", "Impossible de lire ou d’écrire un fichier."), e)
    }
}
impl From<serde_json::Error> for Failure {
    fn from(e: serde_json::Error) -> Self {
        Failure::new("file", tr("The app list can’t be read.", "La liste des apps est illisible."), e)
    }
}
impl From<tauri::Error> for Failure {
    fn from(e: tauri::Error) -> Self {
        explain(e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use isideload::SideloadError;

    // Passe par les vraies erreurs du moteur : si leur texte change, ce test le dit.
    #[test]
    fn explains_engine_errors() {
        let kind = |e: SideloadError| Failure::from(<rootcause::Report>::from(e));
        assert!(kind(SideloadError::AuthWithMessage(-20101, "x".into())).message.contains(tr("password", "mot de passe")));
        assert!(kind(SideloadError::AuthWithMessage(-20209, "x".into())).message.contains(tr("locked", "verrouillé")));
        assert_eq!(kind(SideloadError::DeveloperError(1102, "x".into())).kind, "apple");
        assert_eq!(kind(SideloadError::InvalidBundle("x".into())).kind, "ipa");
        use idevice::IdeviceError as I;
        let max = I::ApplicationVerificationFailed("has reached the maximum number of installed apps".into());
        assert!(kind(max.into()).message.contains("3 apps"));
        for e in [I::PairingDialogResponsePending, I::UserDeniedPairing, I::PasswordProtected, I::DeviceLocked, I::DeviceNotFound,
            I::Socket(std::io::ErrorKind::ConnectionReset.into())] {
            assert_eq!(Failure::from(e).kind, "device");
        }
        assert_eq!(explain("inconnu".into()).kind, "other");
    }
}
