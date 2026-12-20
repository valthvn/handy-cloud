# Handy Cloud

Handy Cloud est un fork léger de [Handy](https://github.com/cjpais/Handy) : la
même application de dictée déclenchée par raccourci clavier, mais **sans moteur
de transcription local**. L’audio est envoyé au fournisseur cloud que vous
choisissez, avec votre propre clé API.

## Fonctionnalités

- Dictée globale avec raccourci configurable (appui maintenu, bascule ou
  maintien/bascule).
- Copie dans le presse-papiers et collage automatique dans l’application active.
- Historique local des transcriptions et des enregistrements.
- Niveaux audio et capture microphone gérés localement, sans modèle d’IA embarqué.
- Post-traitement optionnel du texte via une API LLM compatible.
- Fournisseurs de transcription intégrés :
  - OpenAI (`gpt-4o-mini-transcribe`, `gpt-4o-transcribe`, `whisper-1`)
  - Google Gemini (`gemini-transcribe-1`, Gemini 2.5)
  - Groq (`whisper-large-v3-turbo`, `whisper-large-v3`)
  - Mistral (`voxtral-mini-transcribe-3`, `voxtral-small-transcribe-3`)
  - xAI / Grok (`grok-voice-transcribe-2.0`)
  - Deepgram (`nova-3`, `nova-2`)
  - AssemblyAI (`assemblyai-stt-3-7`, `universal-2`)
  - ElevenLabs (`scribe_v3`, `scribe_v2`)
  - Point d’accès personnalisé compatible OpenAI

## Configuration

1. Lancez Handy Cloud.
2. À l’onboarding, choisissez un fournisseur, collez votre clé API et validez le
   modèle proposé.
3. Appuyez sur le raccourci configuré, parlez, puis relâchez (ou appuyez de
   nouveau selon le mode choisi).

La clé API est enregistrée dans les réglages locaux de l’application
(`settings_store.json`) et n’est envoyée qu’au fournisseur sélectionné. Pour
modifier le fournisseur, la clé, le modèle ou l’URL d’un point d’accès
personnalisé, ouvrez la section **Cloud** des réglages.

Les clés API ne sont jamais incluses dans le dépôt. N’utilisez pas une clé
partagée sur une machine non fiable.

## Confidentialité

- Aucun modèle Whisper, Parakeet, VAD ou autre modèle d’IA n’est téléchargé ou
  exécuté localement.
- L’enregistrement audio est conservé localement dans le dossier
  `recordings/` pour l’historique, selon la durée de rétention configurée.
- Lors d’une dictée, le clip audio est envoyé au fournisseur cloud choisi pour
  être transcrit. Consultez la politique de confidentialité du fournisseur.

## Développement

Prérequis : Rust stable, Bun et les dépendances système Tauri (GTK/WebKitGTK sur
Linux).

```bash
bun install
bun run tauri dev
```

Commandes utiles :

```bash
bun run build              # build frontend
bun run lint               # ESLint
bun run check:translations # vérifie toutes les traductions
bun run tauri build        # build de production
```

## Pré-release automatique

Le workflow GitHub Actions `Build and update pre-release` compile les quatre
plateformes suivantes à chaque push sur `main` ou lancement manuel :

| Plateforme          | Runner         | Paquet                     |
| ------------------- | -------------- | -------------------------- |
| Linux x86_64        | Ubuntu 24.04   | `.deb` et `.AppImage`      |
| Windows x86_64      | Windows Server | installateur `.exe` (NSIS) |
| macOS Intel         | macOS 15 Intel | `.dmg`                     |
| macOS Apple Silicon | macOS 15 ARM64 | `.dmg`                     |

Tous les paquets sont regroupés dans une seule release GitHub marquée
**pre-release** (tag `pre-release`), remplacée à chaque nouveau build réussi.
Les pull requests compilent les quatre plateformes sans publier de release.
Les builds ne sont pas signés avec un certificat payant : Windows SmartScreen
et macOS Gatekeeper peuvent donc afficher un avertissement au premier lancement.

Transcription headless d’un WAV 16 kHz mono 16 bits :

```bash
handy --transcribe-file enregistrement.wav
handy --transcribe-file enregistrement.wav --json
```

## Architecture

- `src-tauri/src/managers/cloud_transcription.rs` — encodage WAV, découpage des
  longs fichiers et appels aux fournisseurs cloud.
- `src-tauri/src/managers/audio.rs` — capture microphone locale, sans VAD.
- `src-tauri/src/settings.rs` — fournisseurs, modèles, clés et préférences.
- `src/components/cloud/` — formulaire partagé entre l’onboarding et les
  réglages.
- `src/components/settings/cloud/` — page de configuration cloud.

## Licence et crédits

Handy Cloud est dérivé de Handy, publié sous licence MIT par cjpais. Voir
[LICENSE](LICENSE). Les noms de services et modèles appartiennent à leurs
éditeurs respectifs.
