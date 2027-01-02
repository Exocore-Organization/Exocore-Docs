<img src="assets/logo.png" width="38" align="left" alt="ExoMotion">

[**EXOMOTION**](README.md) · [Media and audio](media.md) · [AI editing](ai.md)

# ElevenLabs voice-over

The current editor opens a dedicated full-screen Voice-over workspace. Switch between Accounts and Voice-over in the editor; Home Settings opens the account workspace directly. The masked API profile form is separate and uses touch-friendly controls. Existing projects and saved profiles remain yours.

ExoMotion can create online speech with your own ElevenLabs API key, then insert the returned MP3 as a normal editable audio layer. Existing offline editing, imports, and exports work without an ElevenLabs account.

## Configure an account profile

1. Open **Home → Settings → ElevenLabs** (or **Add → Audio → ElevenLabs Voice-over** inside a project).
2. Choose **Add API key**, tap **Paste** (mobile or desktop), or type into the masked field. Keys are numbered automatically as API Key 1, API Key 2, and so on; no custom name is required.
3. Optionally enable **Allow MCP voice requests**. A newly added profile is disabled for MCP unless you explicitly enable it. On an enabled key, **Always allow MCP voice requests** grants standing consent for requested dialogue using included credits; disable it at any time.
4. **Save API key**, then **Get info** to retrieve the provider-reported balance, usage percentage and reset date without generating speech. Voice and model lists load separately.
5. Choose another saved profile from the profile selector when needed. Each profile is selected individually. In the full-screen Voice-over workspace you may explicitly select up to four approved paid backup profiles for that session. ExoMotion checks the primary paid workspace’s included balance and can route before a generation only to a distinct verified paid workspace with enough included credits and access to the same voice/model. Free plans, shared workspace keys, per-key limits, unknown identities, overage-enabled profiles, API errors, and completed or ambiguous submissions never trigger automatic routing.
6. **Refresh all account quotas** shows each profile’s usage, total, remaining, exact local reset date and distinct verified workspace totals. Keys for a shared workspace count once; unverified workspace identities are excluded from the aggregate. Consolidated billing may share quota across separate workspaces, so the overview is informational, not a pooled credit balance.
7. Remove a saved profile using the local confirmation control. Removing a local profile does not revoke the key at ElevenLabs.

A restricted key needs permission to read the subscription, voices and models, and to generate text-to-speech. Keys are not required for existing audio editing. There is a bounded maximum of 32 saved profiles; each synthesis request is limited to 2,000 characters.

| Accounts → Add API profile | Voice-over workspace |
| --- | --- |
| [<img src="images/mobile/elevenlabs-settings-v117.webp" width="270" alt="Actual version 1.1.7 full-screen account form with masked key field and MCP opt-in">](images/mobile/elevenlabs-settings-v117.webp) | [<img src="images/mobile/elevenlabs-editor-v117.webp" width="270" alt="Actual version 1.1.7 dedicated voice workspace with Accounts and Voice-over tabs">](images/mobile/elevenlabs-editor-v117.webp) |

*Native Linux captures at a mobile-size viewport with no key or profile data shown. Android system dialogs may differ.*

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

The agent must read [the MCP ElevenLabs skill](https://github.com/Exocore-Organization/ExoMotion/blob/v1.1.14/mcp/skills/elevenlabs.md), use the specific enabled profile, obtain user authorization, and pass `confirmed:true` with the existing project ID and frame. If the selected MCP-enabled profile reports `mcp_always_allow:true`, the owner enabled standing permission locally; omit `confirmed` for requested dialogue. Explicit false refuses; optional backup workspace routing still requires explicit confirmation. It must never request the API key from the user or transmit it as a tool argument. Optional `backup_profile_ids` must contain up to four separate paid workspace profile IDs explicitly authorized for the request. The returned `profile_id_used` and `backup_used` identify the chosen account. Use response alignment, where supplied, for word-timed captions and approximate mouth cues, not as phoneme data.

## Credential protection and account limits

- **Android**: encrypted at rest using AES-GCM with an Android Keystore key; the vault lives in the app-owned no-backup directory and is shared safely by the editor and its MCP service.
- **Windows**: current-user DPAPI protects the local vault at rest.
- **Unix desktop**: private configuration directory and owner-only file permissions (0700/0600); this fallback is not encrypted at rest. It does not depend on a secret-service daemon.
- The application does not export credentials in project ZIP/XML, settings metadata, or the MCP responses. Credentials are stored separately from user projects. Use a dedicated endpoint-scoped, credit-limited key and keep your device secure.
- The native Rust client uses verified TLS to the fixed official API origin, sensitive headers, no redirects, bounded responses, and timeouts. A cross-process lock permits one synthesis request at a time. No silent retry, free-account cycling, per-key-limit bypass or automatic usage-based billing. Optional explicitly authorized paid-workspace backup preflight is bounded to four profiles; only one generation POST is sent.
- Quota and availability are provider-reported and can change. Check your plan’s current license before publication; free account output is noncommercial and public sharing requires provider-required attribution. See [ElevenLabs pricing](https://elevenlabs.io/pricing) and [API authentication](https://elevenlabs.io/docs/api-reference/authentication).

ExoMotion is not affiliated with ElevenLabs. Only the requested text is sent to the synthesis API. Offline editing remains available without the integration.

Generation refuses accounts unless the subscription response confirms that usage-based overages are disabled or unavailable. Disable usage-based billing in ElevenLabs before generating. External usage may still change included quota between requests.

Desktop deployments may explicitly configure a trusted CA bundle through the standard process environment variable `SSL_CERT_FILE`. Without it the client uses the packaged Mozilla roots. Certificate and hostname verification remain enabled. Android uses packaged roots.

## Encrypted backup and restore

The Accounts page now includes **Export** and **Import**. Choose a strong backup password (12–128 bytes). The portable .exovoice archive encrypts credentials with authenticated ChaCha20-Poly1305 and PBKDF2-HMAC-SHA256 (600,000 iterations). Export uses the native file chooser. Import merges new keys, skips duplicates, rejects wrong passwords or modified files without changes, and keeps imported keys MCP-disabled until locally enabled. No password or key is exposed through MCP. Keep backups private.

[<img src="images/mobile/elevenlabs-backup-v1114.webp" width="270" alt="Native ElevenLabs encrypted key backup card with simulated QA credits">](images/mobile/elevenlabs-backup-v1114.webp)

*Native mobile-size QA screenshot; quota values are simulated, not a real account balance.*
