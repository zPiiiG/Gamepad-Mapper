<div align="center">

<img src="assets/icon.png" alt="Gamepad Mapper" width="128">

# Gamepad Mapper

Usa il controller come tastiera e mouse: ogni tasto del pad diventa un tasto del PC, anche nei giochi e nel Blocco note.

[![Stelle](https://img.shields.io/github/stars/zPiiiG/Gamepad-Mapper?style=for-the-badge&logo=github&label=Stelle&color=0a7bbb&cacheSeconds=3600)](https://github.com/zPiiiG/Gamepad-Mapper/stargazers)
[![Download](https://img.shields.io/github/downloads/zPiiiG/Gamepad-Mapper/total?style=for-the-badge&logo=github&label=Download&color=4c1&cacheSeconds=3600)](https://github.com/zPiiiG/Gamepad-Mapper/releases)
[![Versione](https://img.shields.io/github/v/release/zPiiiG/Gamepad-Mapper?style=for-the-badge&label=Versione&color=b5562b&cacheSeconds=3600)](https://github.com/zPiiiG/Gamepad-Mapper/releases/latest)
[![Rust](https://img.shields.io/badge/Rust-2024-dea584?style=for-the-badge&logo=rust)](https://www.rust-lang.org)
[![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0078d4?style=for-the-badge&logo=windows)](#requisiti)

### [⬇️ Scarica il programma (GamepadMapper.zip)](https://github.com/zPiiiG/Gamepad-Mapper/releases/latest/download/GamepadMapper.zip)

</div>

### 📦 Download

| ⬇️ Download | #️⃣ Download totali | 🛡️ VirusTotal |
|:---:|:---:|:---:|
| [GamepadMapper.zip](https://github.com/zPiiiG/Gamepad-Mapper/releases/latest/download/GamepadMapper.zip) | [![Download](https://img.shields.io/github/downloads/zPiiiG/Gamepad-Mapper/total?label=&color=4c1&cacheSeconds=3600)](https://github.com/zPiiiG/Gamepad-Mapper/releases) | [Vedi nella release](https://github.com/zPiiiG/Gamepad-Mapper/releases/latest) |

Lo zip contiene `GamepadMapper.exe`, il README e il file `LEGGIMI.txt`. Nessun installer: si estrae e si avvia.
L'eseguibile viene compilato da GitHub Actions direttamente da questo codice sorgente.
Il link all'analisi VirusTotal e l'impronta SHA-256 del file sono nella [pagina della release](https://github.com/zPiiiG/Gamepad-Mapper/releases/latest).

Programma per Windows scritto in **Rust**, con interfaccia grafica ([egui](https://github.com/emilk/egui)),
lettura del controller con [gilrs](https://gitlab.com/gilrs-project/gilrs) e icona nella tray.

<div align="center">
<img src="docs/screenshot.png" alt="Finestra di Gamepad Mapper (tema scuro)" width="800">
</div>

## Funzioni

- **Rilevamento automatico del pad.** Il controller viene riconosciuto da solo. Se ne colleghi più di uno, scegli quale usare dal menu **Controller** in alto.
- **Immagine del controller giusto.** Riconosce il modello (Xbox 360/One/Series, PS4, PS5, Switch Pro, Joy-Con) e ne mostra l'immagine. Se sbaglia puoi sceglierla a mano in **Impostazioni**.
- **Disegno del controller in stile Xbox.** I tasti premuti si colorano (A, B, X e Y con i loro colori) e gli stick si spostano mentre li muovi.
- **Grilletti analogici nel disegno.** LT e RT si riempiono dal basso, nel punto in cui stanno sul pad, con la percentuale di pressione (0–100%) sopra.
  Il riempimento diventa verde quando superi la soglia, segnata da un trattino accanto a ogni grilletto e regolabile nelle impostazioni.
- **Mappatura dei tasti.** Per ogni tasto del pad scegli dal menu a tendina un tasto della tastiera, un pulsante del mouse o la rotella.
  In alternativa premi **Assegna…** e poi il tasto da associare (o clicca col mouse).
- **Stick.** Ognuno può funzionare come movimento del mouse, come quattro tasti direzionali o come rotella.
  Di partenza lo **stick sinistro muove il mouse** e lo **stick destro preme le frecce**.
- **Tema chiaro o scuro**, col pulsante in alto a destra. La scelta viene ricordata.
- **Chiusura con la X.** Il programma chiede se ridursi nella tray o chiudersi. Puoi spuntare "Ricorda la scelta" e cambiarla più tardi nelle Impostazioni.
- **Tray.** Doppio clic sull'icona per riaprire la finestra; tasto destro per **Apri** e **Chiudi programma**.
  Le mappature restano attive anche con il programma nella tray.
- **Pausa al volo.** Il pulsante "Mappatura attiva" mette in pausa o riattiva l'invio dei tasti.

Le impostazioni si salvano da sole in `%APPDATA%\GamepadMapper\config.json`.

## Installazione

1. Scarica **[GamepadMapper.zip](https://github.com/zPiiiG/Gamepad-Mapper/releases/latest/download/GamepadMapper.zip)** ed estrailo in una cartella qualsiasi.
2. Collega il controller.
3. Fai doppio clic su **`GamepadMapper.exe`**.
   - Se Windows SmartScreen mostra un avviso, scegli **Ulteriori informazioni → Esegui comunque**: l'exe non è firmato digitalmente.
4. Assegna i tasti che ti servono. Le modifiche si salvano da sole.

### Disinstallazione

Chiudi il programma (anche dalla tray: tasto destro → **Chiudi programma**) e cancella la cartella.
Se vuoi togliere anche le impostazioni, cancella la cartella `%APPDATA%\GamepadMapper`.

## Compilare dal codice sorgente

1. Installa Rust da <https://rustup.rs>. Su Windows servono anche i **Build Tools di Visual Studio** con "Sviluppo di applicazioni desktop con C++".
2. Nella cartella del progetto fai tasto destro su **`build.ps1`** → **Esegui con PowerShell**, oppure da terminale:

   ```powershell
   powershell -ExecutionPolicy Bypass -File .\build.ps1
   ```

   Lo script controlla che ci siano Rust e i Build Tools (se mancano propone di installarli), compila in release
   e copia il programma in `dist\GamepadMapper.exe`.
   Opzioni: `-Run` lo avvia subito, `-DebugBuild` compila la versione con la console per i messaggi, `-Clean` ricompila da zero.
3. In alternativa, a mano: `cargo build --release` → `target\release\gamepad_mapper.exe`.

Se la compilazione si ferma con `linker 'link.exe' not found`, mancano i Build Tools di Visual Studio. Puoi installarli con:

```powershell
winget install Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

Poi chiudi e riapri PowerShell e rilancia lo script.

### Pubblicare una nuova versione

Crea una release dalla pagina di GitHub (o carica un tag che inizia con `v`, per esempio `v1.0`): GitHub Actions compila l'exe su Windows, crea `GamepadMapper.zip`
e lo pubblica nella pagina delle release con la sua impronta SHA-256.
Se nei Secrets del repository c'è `VT_API_KEY` (chiave gratuita di virustotal.com), lo zip viene anche analizzato da VirusTotal.

## Note

- Su Windows il pad viene letto con **XInput**, così le mappature funzionano anche quando la finestra del programma non è in primo piano (giochi, Blocco note…).
  XInput riconosce i controller Xbox e quelli compatibili.
- Con XInput Windows chiama "Xbox" ogni pad: per capire il modello vero il programma guarda i controller USB/Bluetooth collegati
  (così un DualSense usato con DS4Windows o Steam mostra l'immagine PS5). Se un programma come HidHide nasconde il pad originale,
  compare l'immagine Xbox: in quel caso scegli l'immagine in **Impostazioni**.
- I controller **PlayStation** funzionano passando da Steam Input o DS4Windows.
- Il tasto **Guide/Home** non viene letto da XInput, quindi una sua assegnazione non ha effetto.
- I tasti vengono inviati con gli scancode (`SendInput`), quindi funzionano anche nella maggior parte dei giochi.
- Windows non permette di inviare tasti a un programma avviato **come amministratore** da uno che non lo è: in quel caso avvia come amministratore anche Gamepad Mapper.
- Mentre è aperta la finestra "Assegna…" l'invio dei tasti è sospeso, per non catturare per sbaglio tasti generati dal pad.

## Contenuto

| File / cartella | Cosa contiene |
|---|---|
| `src/main.rs` | avvio della finestra |
| `src/app.rs` | interfaccia grafica (egui), disegno del controller, finestre di dialogo, tema |
| `src/input.rs` | thread che legge il gamepad (gilrs) e applica le mappature |
| `src/inject.rs` | invio di tasti e azioni del mouse a Windows |
| `src/tray.rs` | icona e menu nella tray |
| `src/config.rs` | impostazioni, tasti disponibili, salvataggio |
| `src/icon.rs` | caricamento delle icone |
| `src/pad_model.rs` | riconoscimento del modello di controller e immagini |
| `src/hid.rs` | elenco dei controller USB/Bluetooth collegati (codici VID/PID) |
| `assets/` | icone: `icon.ico` (exe), `icon.png` (finestra), `tray.png` (tray) |
| `assets/pads/` | immagini dei controller (fonti e licenze in `CREDITS.md`) |
| `tools/pad-images/` | script Node che riscarica e prepara le immagini dei controller |
| `build.rs` | incorpora l'icona nell'exe |
| `build.ps1` | script PowerShell che controlla i requisiti e compila |
| `.github/workflows/release.yml` | compilazione e pubblicazione automatica delle release |
| `CHANGELOG.md` | storia delle modifiche |

## Requisiti

- Windows 10 o 11.
- Un controller Xbox o compatibile XInput (per i pad PlayStation: Steam Input o DS4Windows).
- Solo per compilare: Rust (edizione 2024) e i Build Tools di Visual Studio.

## Crediti

Le immagini dei controller vengono da progetti open source (licenze MIT e BSD): fonti e autori sono in [`assets/pads/CREDITS.md`](assets/pads/CREDITS.md).
Xbox, PlayStation e Nintendo Switch sono marchi dei rispettivi proprietari. Questo progetto non è collegato a loro né ai produttori dei controller.
Realizzato con l'aiuto dell'IA.
