# Storia delle modifiche

## 0.1.0

Prima versione pubblicata. Riassume tutto il lavoro fatto finora.

### Programma
- Interfaccia grafica in Rust (egui) che rileva il gamepad e mostra i suoi input in tempo reale.
- Mappatura di ogni tasto del pad su un tasto della tastiera, un pulsante del mouse o la rotella,
  scegliendolo dal menu oppure con **Assegna…** premendo il tasto da associare.
- Stick configurabili come movimento del mouse, quattro tasti direzionali o rotella.
- Tema chiaro e scuro, con la scelta ricordata.
- Chiusura con la X: richiesta se ridurre nella tray o chiudere, con l'opzione "Ricorda la scelta".
- Tray: doppio clic per aprire, tasto destro con **Apri** e **Chiudi programma**. Le mappature restano attive in tray.
- Impostazioni salvate in `%APPDATA%\GamepadMapper\config.json`.

### Lettura del pad in secondo piano
- Su Windows il pad ora si legge con **XInput** invece che con Windows Gaming Input.
  Prima il programma smetteva di ricevere il controller quando la sua finestra non era in primo piano
  (per esempio scrivendo nel Blocco note), quindi non inviava nessun tasto.

### Impostazioni predefinite degli stick
- Lo **stick sinistro muove il mouse** e lo **stick destro preme le frecce direzionali**.
  Chi ha già un `config.json` salvato può tornare a questi valori con **Impostazioni → Ripristina mappature predefinite**.

### Icone
- Icona personalizzata per l'exe, la finestra e la tray (`assets/`), con sfondo trasparente
  così da vedersi bene sia sulla barra chiara sia su quella scura.

### Disegno del controller
- Nuovo disegno a linee in stile Xbox, mostrato quando il pad rilevato è un Xbox (con XInput è sempre così).
  Il disegno generico resta come riserva.
- I grilletti LT e RT si riempiono direttamente nel disegno, con la percentuale sopra;
  il riempimento diventa verde oltre la soglia, segnata da un trattino. Le barre separate sono state tolte.
- Tolta la sezione "Diagnostica" usata temporaneamente per controllare il movimento del mouse.

### Riconoscimento del modello
- Il programma riconosce il modello di controller (Xbox 360/One/Series, PS4, PS5, Switch Pro, Joy-Con) dai codici USB/Bluetooth
  e ne mostra l'immagine, anche quando XInput lo presenta come Xbox. L'immagine si può scegliere a mano nelle Impostazioni.
- Immagini prese da progetti open source (fonti in `assets/pads/CREDITS.md`), preparate con lo script `tools/pad-images/`.

### Compilazione
- Script `build.ps1`: controlla Rust e i Build Tools di Visual Studio, propone di installarli se mancano,
  compila in release e copia l'exe in `dist\GamepadMapper.exe`. Opzioni `-Run`, `-DebugBuild`, `-Clean`.
- Se mancano i Build Tools (errore `link.exe not found`) lo script ora si ferma e propone di installarli,
  invece di dare solo un avviso.
- Release automatiche con GitHub Actions: con un tag `v*` viene compilato l'exe e pubblicato `GamepadMapper.zip`.
