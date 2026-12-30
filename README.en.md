<p align="center"><img src="docs/images/icone.svg" width="128" alt=""></p>
<h1 align="center">IPASwitcher</h1>
<p align="center"><b>Install an IPA on your iPhone from Windows or Mac.</b><br>Free, open source, no jailbreak and no paid developer account.</p>
<p align="center">
  <a href="https://github.com/Ziaceyy/ipaswitcher/releases/latest/download/IPASwitcher-setup.exe"><b>Download for Windows</b></a> ·
  <a href="https://github.com/Ziaceyy/ipaswitcher/releases/latest/download/IPASwitcher.dmg"><b>Download for Mac</b></a> ·
  <a href="https://github.com/Ziaceyy/ipaswitcher/releases/latest">Release notes</a> ·
  <a href="README.md">Français</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/accueil-sombre.webp">
  <img src="docs/images/accueil-clair.webp" alt="An app ready to install, being sent, then installed on the iPhone">
</picture>

The app itself is in French for now.

## How it works

1. **Plug in** your iPhone, unlock it and tap “Trust”.
2. **Drop** the IPA into the window.
3. **Click** “Installer”.

The first time, IPASwitcher asks for an Apple ID and the code Apple sends you. A free account is enough, and it doesn’t have to be the one on the iPhone.

- **Expiry dates at a glance.** Apps sideloaded with a free account last 7 days. The list shows how long is left, and “Renouveler” gives them 7 more without erasing their data.
- **Automatic updates.** IPASwitcher offers new versions by itself.
- **Clear errors**, with the technical detail underneath.

## Install

**Windows:** install **Apple Devices** from the Microsoft Store, then open [IPASwitcher-setup.exe](https://github.com/Ziaceyy/ipaswitcher/releases/latest/download/IPASwitcher-setup.exe). If SmartScreen appears, click **More info**, then **Run anyway**.

**Mac (macOS 13 or later, Apple Silicon or Intel):** open [IPASwitcher.dmg](https://github.com/Ziaceyy/ipaswitcher/releases/latest/download/IPASwitcher.dmg) and drag the app to **Applications**. Open it once, then go to **System Settings > Privacy & Security** and click **Open Anyway**.

These warnings appear because IPASwitcher has no paid certificate from Microsoft or Apple.

**If the app won’t open on the iPhone:** trust your Apple ID in **Settings > General > VPN & Device Management**, then turn on **Settings > Privacy & Security > Developer Mode**.

## Apple’s limits for free accounts

7 days per app, 3 apps at a time per iPhone, 10 new apps per week. The IPA must be decrypted: App Store files can’t be installed this way.

## Privacy

Your password is stored in your system’s vault (Windows Credential Manager or the Mac keychain). There is no IPASwitcher server and no tracking. The app contacts Apple, GitHub for updates, and `ani.iloader.app`, a third-party service needed to sign in, which receives neither your email address nor your password.

## Legal

- **Independent project.** IPASwitcher is not affiliated with, endorsed by or supported by Apple. Apple, iPhone, iOS, Mac, macOS, App Store and Xcode are trademarks of Apple Inc. Windows and Microsoft Store are trademarks of Microsoft. These names are used only to describe compatibility.
- **Your responsibility.** Only install apps you have the right to use. IPASwitcher provides no apps and bypasses no copy protection. It uses your Apple account in ways Apple does not document: Apple’s terms apply to you, and Apple may restrict an account.
- **No warranty.** Provided as is, under the [MIT license](LICENSE). Third-party licenses: [LICENCES-TIERCES.txt](LICENCES-TIERCES.txt).
