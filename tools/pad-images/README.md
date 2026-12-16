# Immagini dei controller

`update.mjs` scarica da GitHub alcuni progetti open source con le grafiche dei controller, le compone (base + tasti) e salva i PNG in `assets/pads/`. Il programma le incorpora nell'exe alla compilazione.

```
cd tools/pad-images
npm install
npx playwright install chromium
node update.mjs
```

Poi ricompila con `build.ps1`.

Per aggiungere un controller: aggiungi una voce in `JOBS` dentro `update.mjs`, un valore in `PadModel` in `src/pad_model.rs` (con i codici USB VID/PID in `from_ids`) e la fonte in `assets/pads/CREDITS.md`.
