<p align="center"><img src="docs/images/icon.svg" width="128" alt=""></p>
<h1 align="center">IPASwitcher</h1>
<p align="center"><b>Installer une IPA sur iPhone, depuis Windows ou Mac.</b><br>Gratuit, code source ouvert, sans jailbreak ni compte développeur payant.</p>
<p align="center">
  <a href="https://github.com/Ziaceyy/ipaswitcher/releases/latest/download/IPASwitcher-setup.exe"><b>Télécharger pour Windows</b></a> ·
  <a href="https://github.com/Ziaceyy/ipaswitcher/releases/latest/download/IPASwitcher.dmg"><b>Télécharger pour Mac</b></a> ·
  <a href="https://github.com/Ziaceyy/ipaswitcher/releases/latest">Nouveautés</a> ·
  <a href="README.md">English</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/home-fr-dark.webp">
  <img src="docs/images/home-fr-light.webp" alt="Une app prête à installer, en cours d’envoi, puis installée sur l’iPhone">
</picture>

## Trois gestes

1. **Branchez** l’iPhone, déverrouillez-le et touchez « Se fier ».
2. **Déposez** l’IPA dans la fenêtre.
3. **Cliquez** sur « Installer ».

La première fois, IPASwitcher demande un Apple ID, puis le code envoyé par Apple. Un compte gratuit suffit, et ce n’est pas forcément celui de l’iPhone.

## Ce qu’il fait pour vous

- **Il surveille les dates.** Une app installée avec un compte gratuit dure 7 jours. La liste indique ce qu’il reste, et « Renouveler » repart pour 7 jours sans effacer les données de l’app.
- **Il se met à jour.** Quand une version sort, IPASwitcher la propose de lui-même. Un clic, et il redémarre à jour.
- **Il explique ce qui bloque.** iPhone verrouillé, mot de passe refusé, limite d’Apple atteinte : une phrase claire, avec le détail technique en dessous.
- **Il suit votre ordinateur**, en clair comme en sombre. Il est en français si l’ordinateur l’est, en anglais sinon.

## Votre Apple ID

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/sign-in-fr-dark.webp">
  <img src="docs/images/sign-in-fr-light.webp" alt="La connexion à l’Apple ID, puis le code de vérification">
</picture>

- La connexion se fait avec Apple. Votre mot de passe est gardé dans le coffre de votre système : le Gestionnaire d’identification de Windows, ou le trousseau du Mac.
- Il n’y a pas de serveur IPASwitcher, ni de statistiques, ni de publicité. L’app contacte Apple, `ani.iloader.app` (ci-dessous) et GitHub, pour ses mises à jour.
- Pour se connecter, il faut se présenter à Apple comme un Mac. Un service extérieur, `ani.iloader.app`, s’en charge. Il ne reçoit ni votre adresse, ni votre mot de passe. S’il est en panne, la connexion attend son retour.
- Vous préférez séparer ? Un second Apple ID, réservé à cet usage, marche aussi. Gardez toujours le même pour une app : avec un autre, elle s’installe en double.

## Installer IPASwitcher

### Windows

1. Installez **Appareils Apple** depuis le Microsoft Store, si ce n’est pas déjà fait.
2. Ouvrez [IPASwitcher-setup.exe](https://github.com/Ziaceyy/ipaswitcher/releases/latest/download/IPASwitcher-setup.exe).
3. Si « Windows a protégé votre ordinateur » s’affiche, cliquez sur **Informations complémentaires**, puis **Exécuter quand même**.

### Mac

1. Ouvrez [IPASwitcher.dmg](https://github.com/Ziaceyy/ipaswitcher/releases/latest/download/IPASwitcher.dmg) et glissez IPASwitcher dans **Applications**. Lancée depuis le DMG, l’app ne peut pas se mettre à jour.
2. Ouvrez-la une première fois : macOS la bloque.
3. Allez dans **Réglages Système > Confidentialité et sécurité**, descendez, et cliquez sur **Ouvrir quand même**.

Il faut macOS 13 ou plus récent, sur Apple Silicon ou Intel. Après une mise à jour, macOS peut redemander l’accès au trousseau.

Ces avertissements viennent du fait qu’IPASwitcher n’a pas de certificat payant, ni chez Microsoft, ni chez Apple.

## Si l’app ne s’ouvre pas sur l’iPhone

1. **Réglages > Général > VPN et gestion de l’appareil** : touchez votre Apple ID, puis faites-lui confiance.
2. **Réglages > Confidentialité et sécurité > Mode développeur** : activez-le, l’iPhone redémarre.

## Les limites d’Apple

| Avec un Apple ID gratuit | |
|---|---|
| Durée d’une app | 7 jours, à renouveler |
| Apps en même temps | 3 par iPhone |
| Nouvelles apps | 10 par semaine |

Il faut une IPA déchiffrée : celles de l’App Store ne s’installent pas ainsi.

## Le code source

Tauri, une interface sans framework, et le moteur [isideload](https://github.com/nab138/isideload). Il faut [Node.js](https://nodejs.org) et [Rust](https://rustup.rs).

```
npm install
npm run app        # lancer
npm test           # tests
npm run installer -- --config "{\"bundle\":{\"createUpdaterArtifacts\":false}}"   # construire
```

Un problème, une idée ? [Ouvrez un ticket](https://github.com/Ziaceyy/ipaswitcher/issues), sans y mettre votre adresse Apple ni l’identifiant de l’iPhone. Pour une faille de sécurité, suivez [SECURITY.md](SECURITY.md).

## Mentions légales

- **Projet indépendant.** IPASwitcher n’est ni affilié à Apple, ni approuvé, ni soutenu par Apple. Apple, iPhone, iOS, Mac, macOS, App Store et Xcode sont des marques d’Apple Inc. Windows et Microsoft Store sont des marques de Microsoft. Ces noms servent uniquement à décrire la compatibilité.
- **Votre responsabilité.** N’installez que des apps que vous avez le droit d’utiliser. IPASwitcher ne fournit aucune app et ne contourne aucune protection contre la copie. Il se sert de votre compte Apple par des moyens qu’Apple ne documente pas : les conditions d’Apple s’appliquent à vous, et Apple peut limiter un compte.
- **Sans garantie.** Le logiciel est fourni tel quel, sous [licence MIT](LICENSE).
- **Composants tiers.** Leurs licences sont dans [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt). Merci à [isideload](https://github.com/nab138/isideload), [idevice](https://github.com/jkcoxson/idevice), [Tauri](https://tauri.app) et [Inter](https://rsms.me/inter/).

<sub>Les captures montrent des données d’exemple.</sub>
