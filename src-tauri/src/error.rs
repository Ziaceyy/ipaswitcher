//! Une erreur que l’interface sait montrer : une phrase claire, et le détail technique à part.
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
const KNOWN: &[(&str, &str, &str)] = &[
    ("No 2FA", "cancel", "Connexion annulée."),
    ("Auth error -20209", "login", "Apple a verrouillé ce compte. Débloquez-le sur iforgot.apple.com."),
    ("Auth error -20101", "login", "Adresse ou mot de passe incorrect."),
    ("Auth error -22406", "login", "Adresse ou mot de passe incorrect."),
    ("Auth error", "login", "Apple a refusé la connexion."),
    ("Additional authentication required", "login", "Apple demande une vérification de plus. Connectez-vous une fois sur account.apple.com."),
    ("anisette", "apple", "Le service de connexion ne répond pas. Réessayez dans quelques minutes."),
    ("Developer error 1102", "apple", "Apple refuse les comptes de moins de 18 ans pour installer des apps."),
    ("Developer error 7460", "cancel", "Aucun certificat retiré."),
    ("Not enough available app IDs", "apple", "Apple limite les nouvelles apps à 10 par semaine. Réessayez dans quelques jours."),
    ("maximum number of installed apps", "device", "Déjà 3 apps installées de cette façon. Supprimez-en une de l’iPhone."),
    ("DeviceOSVersionTooLow", "device", "Cette app demande une version d’iOS plus récente."),
    ("Application verification failed", "device", "L’iPhone a refusé la signature de cette app."),
    ("trust dialog pending", "device", "Touchez « Se fier » sur l’iPhone, puis réessayez."),
    ("user denied pairing", "device", "L’iPhone a refusé cet ordinateur. Rebranchez-le et touchez « Se fier »."),
    ("device is locked", "device", "Déverrouillez l’iPhone, puis réessayez."),
    ("device locked", "device", "Déverrouillez l’iPhone, puis réessayez."),
    ("device not found", "device", "L’iPhone n’est plus branché."),
    ("device socket io failed", "device", "La liaison avec l’iPhone s’est coupée. Rebranchez-le et réessayez."),
    ("Invalid bundle", "ipa", "Cette IPA est abîmée ou incomplète."),
    ("error sending request", "apple", "Pas de réponse d’Apple. Vérifiez votre connexion Internet."),
];

pub fn explain(detail: String) -> Failure {
    tracing::error!("{detail}");
    let (kind, message) = KNOWN
        .iter()
        .find(|(text, ..)| detail.contains(text))
        .map_or(("other", "Quelque chose n’a pas marché."), |(_, kind, message)| (*kind, *message));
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
        Failure::new("other", "Le coffre de mots de passe de l’ordinateur ne répond pas.", e)
    }
}
impl From<std::io::Error> for Failure {
    fn from(e: std::io::Error) -> Self {
        Failure::new("file", "Impossible de lire ou d’écrire un fichier.", e)
    }
}
impl From<serde_json::Error> for Failure {
    fn from(e: serde_json::Error) -> Self {
        Failure::new("file", "La liste des apps est illisible.", e)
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
        assert!(kind(SideloadError::AuthWithMessage(-20101, "x".into())).message.contains("mot de passe"));
        assert!(kind(SideloadError::AuthWithMessage(-20209, "x".into())).message.contains("verrouillé"));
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
