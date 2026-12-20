# VoiceHispano

Modulador de voz en tiempo real, **Texto a Voz (TTS) IA en español**, **Soundboard** y ranura para modelos neuronales **ONNX/RVC** construido en **Rust + Tauri v2 + React**, pensado para **Zoom, Discord, Google Meet y OBS**.

## Características principales

- **Motor WASAPI nativo de baja latencia (`cpal 0.18` + `ringbuf` lock-free):**
  - Captura de micrófono físico, salida hacia cable virtual (`VB-Audio Virtual Cable` / driver virtual) y monitor de auriculares (`Escucharme`) con resampling independiente y respaldo automático en modo Monitor directo para laptop.
- **Anulación de Ruido IA (RNNoise) + Anti-Eco + Compresor Vocal:**
  - Elimina ventiladores, teclado, tráfico y bulla de fondo en tiempo real a 48 kHz (`nnnoiseless`, 100% local en Rust, atajo `Ctrl+Shift+N`), protege contra acople/eco de altavoces y nivela tu voz automáticamente para llamadas.
- **44 Voces y Presets DSP en tiempo real + VoiceLab Pro (19 parámetros + Voces Personalizadas):**
  - 7 categorías (*Estudio*, *Musical*, *Personajes*, *Terror*, *Sci-Fi*, *Dispositivos* y *Retro & Memes*) impulsadas por una cadena DSP *clean-room* sin allocaciones: **Auto-Tune cuantizador (C Mayor / La Menor)**, **Formante / Resonancia Vocal**, **Trémolo / Ventilador / Lag**, Doble Pitch / Sub-Octava, Chorus / Vibrato LFO, Eco / Delay, Bitcrusher 8-Bit, Filtro Subacuático, Radio, Ring Modulator, Overdrive y Reverb de Schroeder.
- **Superposición nativa (Overlay HUD), Atajos globales y Rueda rápida:**
  - Ventana flotante transparente siempre encima (posicionable en las 4 esquinas y *click-through*), **10 atajos globales** (`Ctrl+Shift+M/B/H/O/R/S` y `1..4` para favoritas) y selector radial rápido sobre Zoom, Discord, Meet o juegos.
- **Texto a Voz (TTS) IA: 25 Voces Edge Neural Gratis + ElevenLabs IA Oficial:**
  - 25 voces neuronales hispanas e internacionales instantáneas sin clave API (Perú, México, España, Argentina, Colombia, Chile, Venezuela, Ecuador, Bolivia, Uruguay, Caribe, EE.UU. Latino y Multilingüe) + fallback offline Windows SAPI + **integración oficial con ElevenLabs API** (`eleven_flash_v2_5` ultrarrápido y `eleven_multilingual_v2`, con tu propia `xi-api-key` guardada solo en memoria RAM), efectos DSP encima y guardado en 1 clic al Soundboard.
- **Grabadora de Voz lock-free (`.wav` PCM 16-bit):**
  - Graba tu voz modificada + Soundboard + TTS con 0 cortes (`Ctrl+Shift+G`), guarda en `Documentos\VoiceHispano\Grabaciones`, reproduce directo a llamadas o envía en 1 clic al Soundboard.
- **Soundboard Instantáneo:**
  - Decodifica `.mp3`, `.wav`, `.ogg` y `.flac` fuera del hilo de audio con `symphonia` y los mezcla sin bloqueos hacia llamadas y monitor.
- **Soporte para Modelos de Voz IA locales (`models/*.onnx`):**
  - Escanea modelos locales `.onnx` compatibles y deja preparado el feature opcional `--features ai-onnx` (`ort` + DirectML). *(No incluye pesos clonados con derechos de autor).*
- **Actualizaciones automáticas firmadas (`tauri-plugin-updater`):**
  - Verifica nuevas versiones desde GitHub Releases (`latest.json`) y actualiza la app en 1 clic.

## Requisitos de desarrollo (Windows)

- Node.js 20+
- Rust (`rustup`, toolchain `stable-x86_64-pc-windows-msvc`)
- Visual Studio 2022 C++ Build Tools (con Windows SDK)

## Ejecutar en desarrollo

```powershell
npm install
npm run tauri dev
```

## Pruebas unitarias (Rust)

```powershell
cd src-tauri
cargo test
```

## Cómo conectar con Discord, Zoom y Google Meet

1. Instala un cable virtual gratuito como **VB-Audio Virtual Cable**.
2. En **VoiceHispano → Ajustes → Audio**, elige tu micrófono físico en **Entrada**, `CABLE Input` en **Salida Virtual** y tus auriculares en **Monitor**.
3. Pulsa **Iniciar Audio**.
4. En **Discord / Zoom / Google Meet**, selecciona `CABLE Output` como tu micrófono de entrada.

## Publicar una nueva versión con auto-actualización

1. Actualiza la versión en `package.json`, `src-tauri/Cargo.toml` y `src-tauri/tauri.conf.json`.
2. Crea y sube un tag `vX.Y.Z`:
   ```powershell
   git tag v0.2.0
   git push origin main --tags
   ```
3. GitHub Actions compila el instalador Windows, lo firma con `TAURI_SIGNING_PRIVATE_KEY` y publica `latest.json` en Releases automáticamente.
