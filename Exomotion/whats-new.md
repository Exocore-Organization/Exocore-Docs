<img src="assets/logo.png" width="38" align="left" alt="ExoMotion">

[**EXOMOTION**](README.md) · [Download](Home.md)

# Current features

ExoMotion v1.1.14 is the public stable release, published January 2, 2027. The project is publicly available under Exocore Organization.

[Download the release](Home.md) · [Official source and release notes](https://github.com/Exocore-Organization/ExoMotion/releases/tag/v1.1.14)

## Highlights

| Area | What's available | Learn |
| --- | --- | --- |
| Workspace | Original Exocore default; optional Classic; responsive native mobile/desktop views | [Workspace](workspace.md) |
| 2D animation | Native PNG-to-GIF composer, Sprite Animator, Loop/Play Once, editable world groups, camera-aware scroll | [Sprite animation](sprites.md) |
| Templates | One-click full pack or compatible multi-pack ZIP; offline browsing, update/repair, search and skill ID copy | [Packs and skills](packs.md) |
| Image Studio | Remove backgrounds, remove subjects, approximate background fill, enhance and refine masks | [Creative tools](creative-tools.md) |
| Characters | Portrait expression and pose controls, rigid .exojoint assembly, editable grouped 3D joints | [Creative tools](creative-tools.md) |
| Sky | Deep/Fast matte and lighting grade, corrective brush, 42 sky presets, 3D environment | [Sky tools](creative-tools.md) |
| Native 3D | GLB/glTF import, editable geometry, planar IK, object and camera keys | [3D Studio](studio.md) |
| Effects | Existing built-in effects, editable custom WGSL/JSON and .exoplugins packages | [Effect Studio](custom-effects.md) |
| Voice | ElevenLabs numbered API keys, explicit Paste, quota/reset, per-key Always Allow and encrypted portable key backup | [ElevenLabs](elevenlabs.md) |
| MCP | Five live colored agent pointers, adjustable timing graph, true timeline anchors, native tools and project preview/export | [AI editing](ai.md) |
| Installers | Four signed Android ABIs, two Debian packages, Windows x64 | [Downloads](Home.md) |

## Release and compatibility

Android uses package ID org.exocore.exomotion and version code 28. The original label remains ExoMotion. The four published non-debug APKs share the authorized permanent replacement certificate. A differently signed earlier installation cannot be updated in place. Back up important projects first. v1.1.14 ships seven full installers and two checksum files, with no current delta patches. Linux DEBs require libc6 2.39 or later and libasound2t64; consult [installation requirements](install.md).

All seven platform build jobs passed and the uploaded installer digests were verified. Native Classic editor QA captured 480 actual UI samples at 59.71 FPS with five sessions and 14 edits. The encrypted backup and per-key permission tests passed without consuming voice credits. Native regression and viewport tests also exercised the GIF composer and collection import. Physical Android, Linux distribution compatibility beyond the declared package dependencies, and Windows runtime testing remain separate. Earlier screenshots are labeled by version. Third-party game packs are not included.

## Technical references

- [Native feature reference](https://github.com/Exocore-Organization/ExoMotion/blob/v1.1.14/docs/features.md)
- [Current MCP tool reference](https://github.com/Exocore-Organization/ExoMotion/blob/v1.1.14/docs/mcp-tools.md)
- [Open Effects SDK](https://github.com/Exocore-Organization/ExoMotion/blob/v1.1.14/docs/effects-sdk.md)
- [Resource catalog schema](https://github.com/Exocore-Organization/ExoMotion/blob/v1.1.14/docs/template-catalog.md)

Use the published release as the authoritative installer source. Documentation is English-only, with searchable guides and an offline edition.
