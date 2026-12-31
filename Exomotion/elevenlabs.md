<img src="assets/logo.png" width="38" align="left" alt="ExoMotion">

[**EXOMOTION**](README.md) · [Media and audio](media.md) · [AI editing](ai.md)

# ElevenLabs voice-over

This guide describes the official 1.1.6 interface, not a future development build.

ExoMotion can create online speech with your own ElevenLabs API key, then insert the returned MP3 as a normal editable audio layer. Existing offline editing, imports, and exports work without an ElevenLabs account.

## Configure an account profile

1. Open **Home → Settings → ElevenLabs** (or **Add → Audio → ElevenLabs Voice-over** inside a project).
2. Choose **Add API key**, give it a recognizable label, and paste your key into the masked field.
3. Optionally enable **Allow MCP voice requests**. A newly added profile is disabled for MCP unless you explicitly enable it.
4. **Save profile**, then **Test / refresh quota**. This calls the official read-only subscription, voice and model endpoints without generating speech.
5. Choose another saved profile from the profile selector when needed. Each profile is selected individually; ExoMotion does not rotate keys or retry on a different account automatically.
6. **Refresh all account quotas** shows each profile’s usage, total, remaining, exact local reset date and distinct verified workspace totals. Keys for a shared workspace count once; unverified workspace identities are excluded from the aggregate. Consolidated billing may share quota across separate workspaces, so the overview is informational, not a pooled credit balance.
7. Remove a saved profile using the local confirmation control. Removing a local profile does not revoke the key at ElevenLabs.

A restricted key needs permission to read the subscription, voices and models, and to generate text-to-speech. Keys are not required for existing audio editing. There is a bounded maximum of 32 saved profiles; each synthesis request is limited to 2,000 characters.

| Settings → ElevenLabs | Editor → Add → Audio |
| --- | --- |
| [<img src="images/mobile/elevenlabs-settings-v116.webp" width="270" alt="Version 1.1.6 Settings showing the empty, masked profile fields and MCP opt-in">](images/mobile/elevenlabs-settings-v116.webp) | [<img src="images/mobile/elevenlabs-editor-v116.webp" width="270" alt="Version 1.1.6 native editor displaying the ElevenLabs Voice-over panel under Audio">](images/mobile/elevenlabs-editor-v116.webp) |

*Native Linux captures at a mobile-size viewport; no credentials are displayed. Android system dialogs may differ.*

## Generate from the editor

Open **Add → Audio → ElevenLabs Voice-over**, select a saved profile, and refresh its quota. Choose an accessible voice, supported model, language (**Filipino**, **English**, or automatic), and enter your dialogue. **Generate & add at playhead** explicitly requests the online generation. ExoMotion checks that the chosen profile has sufficient included credits, receives real MP3 audio, validates the codec, saves the original in Media, then inserts it using the ordinary audio-layer path. Extend the timeline only if you select that option; otherwise a longer take remains available in Media for later placement.

The render thread never waits for an API network request. The provider may still consume credits when a network request times out or a generated take cannot be inserted; check quota before retrying. After a successful generation, reuse the saved asset instead of generating the same text again.

## Use with MCP

The HTTP, WS/WSS, and stdio MCP server exposes six tools:

| Tool | Purpose |
|---|---|
| `elevenlabs_profiles_list` | Safe local profile labels, identifiers, selection and MCP opt-in. |
| `elevenlabs_quota_overview` | Per-profile included credits and reset dates, deduplicated totals for verified workspaces. |
| `elevenlabs_quota_get` | Included credit balance and next reset Unix timestamp, read-only. |
| `elevenlabs_voices_list` | Accessible provider voices and language information, paginated. |
| `elevenlabs_models_list` | Supported available speech models and languages. |
| `elevenlabs_tts_generate` | Generate speech and add an editable audio asset at a specific frame of the exact active project. |

The agent must read [the MCP ElevenLabs skill](https://github.com/Exocore-Organization/ExoMotion/blob/v1.1.6/mcp/skills/elevenlabs.md), use the specific enabled profile, obtain user authorization, and pass `confirmed:true` with the existing project ID and frame. It must never request the API key from the user or transmit it as a tool argument. Use response alignment, where supplied, for word-timed captions and approximate mouth cues, not as phoneme data.

## Credential protection and account limits

- **Android**: encrypted at rest using AES-GCM with an Android Keystore key; the vault lives in the app-owned no-backup directory and is shared safely by the editor and its MCP service.
- **Windows**: current-user DPAPI protects the local vault at rest.
- **Unix desktop**: private configuration directory and owner-only file permissions (0700/0600); this fallback is not encrypted at rest. It does not depend on a secret-service daemon.
- The application does not export credentials in project ZIP/XML, settings metadata, or the MCP responses. Credentials are stored separately from user projects. Use a dedicated endpoint-scoped, credit-limited key and keep your device secure.
- The native Rust client uses verified TLS to the fixed official API origin, sensitive headers, no redirects, bounded responses, and timeouts. A cross-process lock permits one synthesis request at a time. No silent retry, key failover, or automatic usage-based billing.
- Quota and availability are provider-reported and can change. Check your plan’s current license before publication. Free account output is noncommercial and public sharing requires provider-required attribution. See [ElevenLabs pricing](https://elevenlabs.io/pricing) and [API authentication](https://elevenlabs.io/docs/api-reference/authentication).

ExoMotion is not affiliated with ElevenLabs. Only the requested text is sent to the synthesis API. Offline editing remains available without the integration.

Generation refuses accounts unless the subscription response confirms that usage-based overages are disabled or unavailable. Disable usage-based billing in ElevenLabs before generating. External usage may still change included quota between requests.

Desktop deployments may explicitly configure a trusted CA bundle through the standard process environment variable `SSL_CERT_FILE`. Without it the client uses the packaged Mozilla roots. Certificate and hostname verification remain enabled. Android uses packaged roots.
