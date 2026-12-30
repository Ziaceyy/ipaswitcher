const { core: { invoke }, event: { listen }, dialog, updater, webview } = window.__TAURI__;
const $ = id => document.getElementById(id);

// L’anglais est dans la page, le français à côté. window.FRENCH vient de l’app, selon la langue de l’ordinateur.
const t = (en, fr) => window.FRENCH ? fr : en;
document.documentElement.lang = t("en", "fr");
if (window.FRENCH) for (const el of document.querySelectorAll("[data-fr]")) el.textContent = el.dataset.fr;

let device = null, ipa = null, busy = false, email = null;

function make(tag, props, ...children) {
  const el = Object.assign(document.createElement(tag), props);
  el.append(...children);
  return el;
}

function say(text = "", error = null) {
  $("status").textContent = text;
  $("status").classList.toggle("error", !!error);
  $("more").hidden = !error?.detail;
  $("more").open = false;
  $("detail").textContent = error?.detail ?? "";
}
const fail = e => say(e?.message ?? String(e), e?.message ? e : { detail: "" });

function render() {
  document.body.classList.toggle("connected", !!device);
  $("device").textContent = device?.name ?? t("Plug in your iPhone", "Branchez votre iPhone");
  $("system").textContent = device ? `iOS ${device.version}` : "";
  $("account").textContent = email ? t("Sign out", "Se déconnecter") : t("Sign in", "Se connecter");
  $("account").title = email ?? "";
  $("pick").textContent = ipa ? t("Change", "Changer") : t("Choose an IPA", "Choisir une IPA");
  $("install").hidden = !ipa;
  $("install").disabled = busy || !device;
  $("pick").disabled = $("account").disabled = $("devices").disabled = busy;
  for (const b of document.querySelectorAll("#apps button")) b.disabled = busy;
}

function progress(value) {
  $("phone").style.setProperty("--done", value ?? 0);
  $("phone").classList.toggle("working", value != null);
  $("percent").textContent = value == null ? "" : `${Math.round(value * 100)}${t("%", " %")}`;
}

const done = yes => $("phone").classList.toggle("done", yes);

// --- Dialogues ---------------------------------------------------------------

/** Ouvre un dialogue ; rend le formulaire validé, ou null si on annule. */
function open(id, error = "") {
  const box = $(id), form = box.querySelector("form");
  const slot = box.querySelector(".error");
  if (slot) slot.textContent = error;
  return new Promise(resolve => {
    let result = null;
    form.onsubmit = () => { result = new FormData(form); };
    box.querySelector("[data-cancel]").onclick = () => box.close();
    box.onclose = () => { form.onsubmit = null; resolve(result); };
    box.showModal();
  });
}

async function login(error = "") {
  for (;;) {
    const form = await open("login", error);
    const box = $("login").querySelector("form");
    const password = form?.get("password");
    box.password.value = "";
    if (!form) return false;
    say(t("Connecting to Apple", "Connexion à Apple"));
    try {
      await invoke("login", { email: form.get("email"), password });
      email = await invoke("account");
      say();
      return true;
    } catch (e) {
      say();
      if (e.kind === "cancel") return false;
      error = e.message;
    }
  }
}

const questions = {
  async code({ lastError, unknown, sms, numbers, selectedNumberId }) {
    const box = $("code"), input = box.querySelector("input");
    let other = null;
    const option = (text, value) => make("button", { type: "button", textContent: text, onclick: () => { other = value; box.close(); } });
    const number = numbers.find(n => n.id === selectedNumberId)?.numberWithDialCode;
    $("code-hint").textContent = unknown ? t("Where should Apple send the code?", "Où recevoir le code ?") : sms ? `${t("Sent by text to", "Envoyé par SMS au")} ${number ?? t("your number", "numéro choisi")}.` : t("Shown on your iPhone, Mac or iPad.", "Affiché sur votre iPhone, votre Mac ou votre iPad.");
    $("code-field").hidden = $("code-ok").hidden = unknown;
    input.disabled = unknown;
    input.value = "";
    $("code-other").replaceChildren(
      ...(unknown ? [] : [option(t("Resend", "Renvoyer"), "ResendCode")]),
      ...(unknown || sms ? [option(t("On my devices", "Sur mes appareils"), "SendToDevices")] : []),
      ...numbers.filter(n => unknown || !sms || n.id !== selectedNumberId).map(n => option(`${t("Text", "SMS au")} ${n.numberWithDialCode}`, { SendSms: n.id })),
    );
    const form = await open("code", lastError ?? "");
    return other ?? (form ? { SubmitCode: form.get("code").trim() } : null);
  },
  async certs(list) {
    $("certs-list").replaceChildren(...list.filter(c => c.serial).map(c =>
      make("label", {}, make("input", { type: "checkbox", name: "serial", value: c.serial }), `${c.machine ?? t("Unknown device", "Appareil inconnu")} (${c.name ?? t("unnamed", "sans nom")})`)));
    const picked = (await open("certs"))?.getAll("serial") ?? [];
    return picked.length ? picked : null;
  },
};
listen("ask", async ({ payload: { kind, data } }) => invoke("answer", { value: await questions[kind](data) }));

// --- iPhone et apps ----------------------------------------------------------

async function watch() {
  if (!busy) {
    try {
      const found = await invoke("devices");
      const next = found.find(d => d.udid === device?.udid) ?? found[0] ?? null;
      const changed = next?.udid !== device?.udid;
      const list = $("devices");
      list.hidden = found.length < 2;
      if ([...list.options].map(o => o.value).join() !== found.map(d => d.udid).join())
        list.replaceChildren(...found.map(d => new Option(d.name, d.udid)));
      if (next) list.value = next.udid;
      if ($("status").dataset.driver) { delete $("status").dataset.driver; say(); }
      device = next;
      render();
      if (changed) { done(false); await showApps(); }
    } catch (e) {
      device = null;
      render();
      if (!busy && e.kind === "driver") { fail(e); $("status").dataset.driver = 1; }
    }
  }
  setTimeout(watch, 2000);
}
$("devices").onchange = async e => {
  const udid = e.target.value;
  device = (await invoke("devices")).find(d => d.udid === udid) ?? device;
  render();
  showApps();
};

function remaining(app) {
  if (app.present === false) return [t("Deleted from the iPhone", "Supprimée de l’iPhone"), true];
  const hours = (app.expires - Date.now()) / 36e5;
  if (hours <= 0) return [t("Expired", "Expirée"), true];
  if (hours < 24) return [t("Expires in less than a day", "Expire dans moins d’un jour"), true];
  const days = Math.floor(hours / 24);
  return [t(`${days} day${days > 1 ? "s" : ""} left`, `Encore ${days} jour${days > 1 ? "s" : ""}`), days < 2];
}

async function showApps() {
  const udid = device?.udid;
  let list = [];
  try { if (udid) list = await invoke("apps", { udid }); } catch (e) { fail(e); }
  if (udid !== device?.udid) return;
  $("library").hidden = !list.length;
  $("apps").replaceChildren(...list.map(app => {
    const [text, late] = remaining(app);
    return make("li", {},
      make("div", {}, make("strong", { textContent: app.name }), make("span", { textContent: text, className: late ? "late" : "" })),
      make("button", { className: "quiet", textContent: t("Forget", "Oublier"), title: t("Removes the app from this list, not from the iPhone", "Retire l’app de cette liste, pas de l’iPhone"), onclick: () => forget(app) }),
      make("button", { textContent: app.present === false ? t("Reinstall", "Réinstaller") : t("Renew", "Renouveler"), onclick: () => work("renew", { udid, bundleId: app.bundle_id }, app.name) }));
  }));
  render();
}

async function forget(app) {
  try { await invoke("forget", { udid: app.udid, bundleId: app.bundle_id }); } catch (e) { return fail(e); }
  showApps();
}

async function choose(path) {
  if (busy || !path) return;
  done(false);
  try {
    const info = await invoke("inspect", { path });
    ipa = { path, ...info };
    $("title").textContent = info.name;
    say(info.version && `Version ${info.version}`);
  } catch (e) {
    ipa = null;
    $("title").textContent = t("Drop an IPA here", "Déposez une IPA ici");
    fail(e);
  }
  render();
}

async function work(command, args, name) {
  if (busy) return;
  busy = true;
  done(false);
  $("title").textContent = name;
  say(t("Connecting to the iPhone", "Connexion à l’iPhone"));
  progress(0);
  render();
  try {
    if (!email && !(await login())) return say();
    for (;;) {
      try { await invoke(command, args); break; }
      catch (e) {
        if (e.kind !== "login") throw e;
        if (!(await login(e.message))) return say();
      }
    }
    ipa = null;
    done(true);
    $("title").textContent = `${name} ${t("is on your iPhone", "est sur l’iPhone")}`;
    say(t("If it won’t open: Settings, General, VPN & Device Management, then trust your Apple ID. iOS may also ask for Developer Mode, in Privacy & Security.", "Si elle ne s’ouvre pas : Réglages, Général, VPN et gestion de l’appareil, puis faites confiance à votre Apple ID. iOS peut aussi demander le mode développeur, dans Confidentialité et sécurité."));
  } catch (e) {
    if (e.kind === "cancel") say(); else fail(e);
  } finally {
    busy = false;
    progress(null);
    render();
    showApps();
  }
}

listen("progress", ({ payload: { step, value } }) => { if (busy) { say(step); progress(value); } });
$("install").onclick = () => work("install", { udid: device.udid, path: ipa.path }, ipa.name);
$("pick").onclick = async () => choose(await dialog.open({ filters: [{ name: t("iPhone app", "App iPhone"), extensions: ["ipa"] }] }));
$("account").onclick = async () => {
  if (busy) return;
  busy = true;
  render();
  try {
    if (email) { await invoke("logout"); email = null; } else await login();
  } catch (e) { fail(e); }
  busy = false;
  render();
};
webview.getCurrentWebview().onDragDropEvent(({ payload }) => {
  document.body.classList.toggle("over", !busy && (payload.type === "enter" || payload.type === "over"));
  if (payload.type === "drop" && !document.querySelector("dialog[open]")) choose(payload.paths[0]);
});

// --- Mise à jour de l’app ----------------------------------------------------

let declined;
async function checkUpdate() {
  let update;
  try { update = await updater.check(); } catch (e) { return console.warn("Update check failed:", e); }
  if (!update || update.version === declined) return;
  // L’installateur ferme l’app : jamais pendant une installation sur l’iPhone.
  while (busy || document.querySelector("dialog[open]")) await new Promise(r => setTimeout(r, 1000));
  $("update-title").textContent = `Version ${update.version}`;
  $("update-notes").textContent = (update.body ?? "").split("\n---\n").at(t(0, -1)).trim();
  if (!(await open("update"))) { declined = update.version; return; }
  busy = true;
  render();
  $("title").textContent = t("Update", "Mise à jour");
  let total = 0, got = 0;
  try {
    await update.downloadAndInstall(({ event, data }) => {
      if (event === "Started") total = data.contentLength ?? 0;
      if (event === "Progress") { got += data.chunkLength; if (total) progress(got / total); }
    });
    await invoke("restart"); // sur Mac ; sous Windows, l’installateur a déjà pris la main
  } catch (e) {
    $("title").textContent = t("Drop an IPA here", "Déposez une IPA ici");
    say(t("The update didn’t work. It will be offered again next time you open the app.", "La mise à jour n’a pas marché. Elle sera reproposée au prochain lancement."), { detail: String(e) });
  }
  busy = false;
  progress(null);
  render();
}

(async () => {
  try { email = await invoke("account"); } catch (e) { fail(e); }
  render();
  watch();
  for (;;) {
    await checkUpdate();
    await new Promise(r => setTimeout(r, 36e5)); // l’app peut rester ouverte des jours
  }
})();
