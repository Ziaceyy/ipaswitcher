"""Écrit LICENCES-TIERCES.txt : les licences de tout ce que l'app embarque. À relancer si Cargo.lock change."""
import collections, json, pathlib, re, subprocess

root = pathlib.Path(__file__).resolve().parent.parent
packages = {}
for target in ("x86_64-pc-windows-msvc", "aarch64-apple-darwin", "x86_64-apple-darwin"):
    meta = json.loads(subprocess.check_output(["cargo", "metadata", "--manifest-path", str(root / "src-tauri/Cargo.toml"),
        "--format-version", "1", "--locked", "--filter-platform", target], stderr=subprocess.DEVNULL))
    by_id = {p["id"]: p for p in meta["packages"]}
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    todo, seen = [meta["resolve"]["root"]], set()
    while todo:
        i = todo.pop()
        if i in seen:
            continue
        seen.add(i)
        todo += [d["pkg"] for d in nodes[i]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
    packages |= {i: by_id[i] for i in seen if i != meta["resolve"]["root"]}

mit = (root / "LICENSE").read_text("utf-8").split("Permission is", 1)[1]
texts, credits, mpl = collections.defaultdict(list), [], None
clean = lambda s: re.sub(r"<[^>]*@[^>]*>", "", s).strip()
for p in sorted(packages.values(), key=lambda p: (p["name"], p["version"])):
    name = f'{p["name"]} {p["version"]}'
    credits.append(f'{name} — {p["license"]} — https://crates.io/crates/{p["name"]}')
    files = [f for f in pathlib.Path(p["manifest_path"]).parent.iterdir()
             if f.is_file() and f.name.upper().startswith(("LICEN", "COPYING", "NOTICE", "UNLICENSE"))]
    for f in files:
        text = f.read_text("utf-8", "replace").replace("\r\n", "\n").strip()
        texts[text].append(name)
        if "Mozilla Public License Version 2.0" in text:
            mpl = text
    if not files and "MIT" in p["license"]:
        texts[f'Copyright (c) {", ".join(map(clean, p["authors"])) or "the " + p["name"] + " authors"}\n\nPermission is{mit}'.strip()].append(name)
    elif not files and "MPL" in p["license"]:
        texts["MPL"].append(name)
    elif not files:
        texts[f'{p["license"]} : texte sur {p["repository"]}'].append(name)
if "MPL" in texts:
    assert mpl, "texte de la MPL introuvable"
    texts[mpl] += texts.pop("MPL")

inter = "Police Inter\n\n" + (root / "ui/inter-OFL.txt").read_text("utf-8").strip()
bar = "\n\n" + "=" * 78 + "\n"
(root / "LICENCES-TIERCES.txt").write_text(
    "IPASwitcher est sous licence MIT. Il embarque les composants suivants, sans modification.\n"
    "Leur code source est disponible aux adresses indiquées.\n\n" + inter + "\n\n" + "\n".join(credits)
    + "".join(f"{bar}{', '.join(n)}\n\n{t}" for t, n in texts.items()) + "\n", "utf-8", newline="\n")
print(len(packages), "composants,", len(texts), "textes")
