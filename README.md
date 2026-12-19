# SSR + réseau — randomizer de Skyward Sword avec serveur de lecture pour l'auto-tracking sur Wii

*(English summary below)*

Version du randomizer [ssrando](https://github.com/ssrando/ssrando) (licence MIT) qui ajoute au jeu un petit
**serveur UDP en lecture seule**. Un tracker sur PC (par exemple WillxTracker) peut ainsi lire l'état du jeu
sur une **vraie Wii** par Wi-Fi ou Ethernet, sans passer par Archipelago.

- Le serveur écoute sur le port **UDP 43673**. Il ne sait **rien écrire** dans le jeu : seulement lire la mémoire
  (zones de mémoire de la Wii uniquement, 500 octets au plus par demande).
- Il s'applique à **toutes** les seeds : pas d'option à cocher.
- L'adresse IP de la Wii s'affiche en haut de l'écran du jeu (« Tracker: IP de la Wii … »).

## Ce qui est fourni — et ce qui ne l'est pas

Ce dépôt ne contient **aucune donnée du jeu**. Au premier lancement, le programme demande **ton** iso propre
de *The Legend of Zelda: Skyward Sword* (NTSC-U 1.00, MD5 `e7c39bb46cf938a5a030a01a677ef7d1`), vérifie sa version
et en extrait les données dans `actual-extract/` (comme le fait ssrando). Ne publie jamais ces dossiers ni d'iso.

## Désactiver le serveur / tester (fichiers à créer à côté de `ssrando-reseau.exe`)

Avant de générer, crée un fichier texte vide (le nom compte) :

| Fichier | Effet sur la seed générée |
|---|---|
| *(aucun)* | serveur réseau **complet** (comportement normal) |
| `sans-reseau.txt` | **rien** du réseau : le randomizer 2.3.0 seul |
| `accroche-seule.txt` | l'accroche et le serveur sont dans le jeu, mais **jamais appelés** |

Supprime le fichier pour revenir au normal. Utile pour savoir si un plantage vient du serveur, de l'accroche ou du randomizer /
du chargeur (par exemple : comparer le même iso généré avec les trois réglages).

## Protocole (UDP, port 43673)

Requête : `seq (2 octets) · type (1) · données`. Réponse : `seq (2) · données`. Entiers en grand-boutiste.

| type | requête | réponse |
|---|---|---|
| `0x00` | IP du PC (4) + port UDP du PC (2) | `0x00` |
| `0x01` | adresse (4) + longueur (2, ≤ 500) | les octets lus, ou `0xFF` si adresse/longueur refusées |
| `0x05` | — | `0x05` (fin de session) |

Zones lisibles : `0x80000000–0x817FFFFF` (MEM1) et `0x90000000–0x93FFFFFF` (MEM2).

## Fichiers modifiés par rapport à ssrando

- `asm/custom-functions/src/rando/networking.rs` : serveur UDP (basé sur le code réseau de la branche
  `console-net-rework` de [YourAverageLink/ssrando](https://github.com/YourAverageLink/ssrando), MIT), sans la partie
  Archipelago, avec la commande de lecture `0x01` réécrite.
- `asm/custom-functions/src/lib.rs`, `rvl_mem.rs`, `rvl_os.rs`, `system/{alarm,mutex,time,ios}.rs` : outils réseau de la Wii.
- `asm/patches/wii_network.asm` et le relais `net_hook_tramp` dans `asm/patches/custom_funcs.asm` : accroche le serveur
  à la boucle du jeu (appel à `0x80062E60`), en rappelant la fonction d'origine (`0x802EE0D0`).
- `gamepatches.py` : applique le correctif à chaque seed.
- `asm/patch_diffs/*`, `asm/custom_symbols.txt` : code déjà compilé.

## Lancer / construire

```
python -m venv venv
venv\Scripts\pip install nlzss11 PyYAML PySide6 lark toml pyclip opencv-python numpy "disc-riider-py==0.3.1" pyqtdarktheme-fork
venv\Scripts\python randoscript.py            # interface graphique
venv\Scripts\pip install pyinstaller
venv\Scripts\pyinstaller ssrando.spec         # fabrique dist/ssrando-reseau.exe
```

Python 3.10 à 3.14. Pour recompiler le code du jeu (inutile pour simplement utiliser le programme) : devkitPPC
(`C:\devkitPro\devkitPPC`), Rust `nightly-2024-07-28` avec `rust-src` et `rustfmt`, puis `python assemble.py` dans `asm/`.
Sans Visual Studio, utiliser la variante GNU : `RUSTUP_TOOLCHAIN=nightly-2024-07-28-x86_64-pc-windows-gnu`.

## État

- **Dolphin** : OK (un tracker lit le jeu par le réseau).
- **Vraie Wii avec USB Loader GX** : OK — le jeu démarre, l'IP s'affiche et le tracker lit la partie.
- **Vraie Wii avec WiiFlow** : le jeu **plante** au démarrage (exception DSI dans le code des objets du jeu). Cause non identifiée
  (probablement liée à la façon dont WiiFlow lance le jeu) ; utilise USB Loader GX en attendant.

Le correctif touche le code du jeu : si quelque chose plante, ouvre un ticket avec la seed, la version et le chargeur utilisé.

## English summary

Fork of the Skyward Sword randomizer ([ssrando](https://github.com/ssrando/ssrando), MIT) that patches a **read-only
UDP memory server** (port 43673) into every seed, so a PC tracker can read a **real Wii** over the network, without
Archipelago. No game data is included: on first run the program asks for your own clean NTSC-U 1.00 ISO and extracts it
locally. Tested in Dolphin and on a real Wii with USB Loader GX (works); WiiFlow currently crashes at boot.

## Crédits / Credits

- Randomizer : l'équipe [ssrando](https://github.com/ssrando/ssrando) — *Skyward Sword Rando Team*, MIT (voir `LICENSE.txt`).
- Code réseau d'origine : [YourAverageLink](https://github.com/YourAverageLink/ssrando) (branche `console-net-rework`), MIT.
- Cette adaptation : lecture mémoire en lecture seule pour l'auto-tracking.
