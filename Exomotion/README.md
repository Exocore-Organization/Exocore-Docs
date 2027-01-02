<p align="center"><img src="assets/logo.png" width="104" alt="ExoMotion"></p>
<h1 align="center">ExoMotion</h1>
<p align="center"><strong>Editing guide · 1.1.14</strong><br>Android　 ·　 Windows　 ·　 Linux</p>

[Download](#download)　 ·　 [Installation](install.md)　 ·　 [Your first animation](simula.md)　 ·　 [Custom effects](custom-effects.md)　 ·　 [Template packs](packs.md)　 ·　 [Voice-over](elevenlabs.md)　 ·　 [All lessons](#guide)

[<img src="images/desktop/editor.webp" width="74%" alt="Tala in the desktop editor">](images/desktop/editor.webp) [<img src="images/mobile/editor.webp" width="22%" alt="Tala in the mobile layout">](images/mobile/editor.webp)

**New to ExoMotion?** Watch a short clip, then open its ZIP in **Projects → Import ZIP**. Replace the title in Tala or add a second wave in Kaway.

| Lesson | Watch | Edit |
| --- | --- | --- |
| [Title animation and a Null](simula.md) | [Tala · 4 seconds](assets/Tala.mp4) | [Tala.zip](assets/Tala.zip) |
| [Arm poses and the motion graph](flight.md) | [Kaway · 2 seconds](assets/Kaway.mp4) | [Kaway.zip](assets/Kaway.zip) |

To read offline, open [index.html](index.html) in a browser. Keep the extracted folders together.

**[3D Studio + MCP](ai.md#animate-three-rings-in-3d)**　[Watch Gimbal](assets/Gimbal.mp4) · [Gimbal.zip](assets/Gimbal.zip) · [Gimbal.glb](assets/Gimbal.glb)

<a id="download"></a>
## Choose your download

<p id="release-status" aria-live="polite">Verified offline reference: <strong data-release-version>v1.1.14</strong>. The online page checks GitHub for the current stable release.</p>

Match your operating system and processor before selecting an installer. [Latest GitHub release](https://github.com/Exocore-Organization/ExoMotion/releases/latest) · [Full release notes](https://github.com/Exocore-Organization/ExoMotion/releases/tag/v1.1.14).

**Updating an existing installation?** v1.1.14 keeps the v1.1.13 Android signing identity for **org.exocore.exomotion**, version code 28. There are no delta files published for this version. Export and back up projects before replacing an incompatible older installation. Read [Incremental updates](delta-updates.md) and [Installation](install.md).

<div id="release-table-marker"></div>

| Device | Download | Size | Publisher signature |
| --- | --- | ---: | --- |
| Android · ARM 64-bit | [**ExoMotion-64bit-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.14/ExoMotion-64bit-release.apk) | 22.3 MiB (23,369,357 bytes) | Signed |
| Android · ARM 32-bit | [**ExoMotion-32bit-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.14/ExoMotion-32bit-release.apk) | 21.4 MiB (22,439,569 bytes) | Signed |
| Android · Intel x86_64 | [**ExoMotion-x86_64-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.14/ExoMotion-x86_64-release.apk) | 23.4 MiB (24,585,863 bytes) | Signed |
| Android · Intel x86 | [**ExoMotion-x86-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.14/ExoMotion-x86-release.apk) | 24.3 MiB (25,507,457 bytes) | Signed |
| Windows · x64 | [**ExoMotion.exe**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.14/ExoMotion.exe) | 24.7 MiB (25,908,736 bytes) | Unsigned |
| Linux · amd64 DEB | [**exomotion_1.1.14-1_amd64.deb**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.14/exomotion_1.1.14-1_amd64.deb) | 27.5 MiB (28,881,184 bytes) | Unsigned |
| Linux · i386 DEB | [**exomotion_1.1.14-1_i386.deb**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.14/exomotion_1.1.14-1_i386.deb) | 18.0 MiB (18,875,252 bytes) | Unsigned |

**Android 9 or later.** Choose the architecture supported by Android itself. A currently installed package with the same ID and signing certificate can update normally when the version code increases. Older com.exomotion or a different signer cannot update in place. Keep Play Protect enabled; a scan does not imply Play Store approval.

**Windows and Linux.** Verify the download and [system requirements](install.md). The desktop installers are unsigned. The v1.1.14 DEBs require libc6 ≥ 2.39 and libasound2t64, so Ubuntu 22.04 and Debian 12 may not satisfy the dependencies. This release does not include standalone Linux binaries.

**[SHA256SUMS](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.14/SHA256SUMS) · [APK-SHA256SUMS](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.14/APK-SHA256SUMS)**

<details id="release-checksums">
<summary><strong>Expected signing certificate and SHA-256 checksums</strong></summary>

The pinned v1.1.14 APKs all use the same authorized replacement signing identity. The digest verifies file bytes, not the signer. For later releases always verify the official certificate and current release metadata.

**Expected Android signing certificate SHA-256**<br>
`4501d4ad69269e56f6304c7d895598403d3454c3e7fd8dd415364926679e8f0e`

<div id="release-checksum-marker"></div>

**ExoMotion-64bit-release.apk**<br>
`0c79b7395906d6b4568dc07b78d89df0a5bb0c1c3751edcc02567f6de9dc1a5a`

**ExoMotion-32bit-release.apk**<br>
`0770ac4a00b7c29903d623833aa1a42811ff7697af2e82f774a40e2c96851bc7`

**ExoMotion-x86_64-release.apk**<br>
`32512d51885299883595962df544ecaef3bc71aa27615e3b56b93ebb408623b5`

**ExoMotion-x86-release.apk**<br>
`e70050c994798165604a6e5453bcdb1a8ce5f93fbc8108aa0b2b08b10f652273`

**ExoMotion.exe**<br>
`f11884243a2d730bd7b64c7a3ec49ea804d4fed5c0ce9c482f941e1622dc65e5`

**exomotion_1.1.14-1_amd64.deb**<br>
`8232333db445a58be884bf785b678617d5118e3b6e2862ac3206f5458dd2977e`

**exomotion_1.1.14-1_i386.deb**<br>
`2fc977a5db47676e324fcd6fb3a8f3f3a9336e56fc4018af0c9c4cc7130fabe0`

</details>

<a id="guide"></a>
## What would you like to do?

| Lesson | Guide | What you will learn |
| --- | --- | --- |
| New | [Workspace and themes](workspace.md) | Exocore and Classic, mobile and desktop controls |
| New | [Sprite animation and editable worlds](sprites.md) | Custom PNG-to-GIF, Sprite Animator, parallax and looping |
| New | [Image, character and sky tools](creative-tools.md) | Image Studio, portrait rigs, mask brushes and lighting |
| New | [Current features](whats-new.md) | Release overview and native capability limits |
| New | [Complete template packs](packs.md) | Download one pack, browse 2D and 3D resources offline |
| New | [ElevenLabs voice-over](elevenlabs.md) | Configure profiles, check quota/reset dates, generate speech and use MCP safely |
| Update guide | [Incremental updates](delta-updates.md) | Verify and stage smaller compatible patches for Android and desktop |
| 01 | [Installation and updates](install.md) | Choose the right installer, check the file and update safely |
| 02 | [Your first animation](simula.md) | Edit the title in Tala or start with a blank canvas |
| 03 | [Home and projects](projects.md) | Use the new Home, import a project and create elements |
| 04 | [Media and audio](media.md) | Import footage, extract audio, fade music and adjust speed |
| 05 | [Text, drawing and color](drawing.md) | Import a font, edit a path and style a layer |
| 06 | [Layers and timeline](timeline.md) | Trim, split, mark beats, align, group and mask layers |
| 07 | [Motion and keyframes](animation.md) | Animate a title and shape its speed with a curve |
| 08 | [Nulls and cameras](null.md) | Move several layers with one controller |
| 09 | [Effects and presets](effects.md) | Compare before and after, animate a setting and save a style |
| 10 | [Custom effects](custom-effects.md) | Build a WGSL shader, preview, save and share .exoplugins |
| 11 | [Effect directory](directory.md) | Find the input and starting controls for 251 built-in entries |
| 12 | [3D Studio](studio.md) | Build a model, import a world or extrude text |
| 13 | [3D animation and camera](flight.md) | Animate an arm, link parts and fly the camera |
| 14 | [Preview and performance](preview.md) | Adjust resolution and the preview memory budget |
| 15 | [Export and backup](export.md) | Save a video, GIF or editable ZIP |
| 16 | [AI editing with MCP](ai.md) | Connect a trusted client and review its work |
| 17 | [Shortcuts and troubleshooting](help.md) | Find a shortcut or fix a common problem |

[**Browse all screenshots →**](gallery.md)

New Home, Effects Browser and Effect Studio screenshots are native v1.1.3 development captures on Linux (1280 × 800 and 360 × 780). The remaining lesson screenshots show v1.0.0 in desktop and mobile-size Linux windows. Android system dialogs may look different. Select any screenshot to enlarge it.

---

**Exocore**　 /　 [ExoMotion Home](Home.md)　 ·　 [Report an issue](https://github.com/Exocore-Organization/ExoMotion/issues)

**Contribute with**　 [@hutchingd](https://github.com/hutchingd)　 ·　 [@codex](https://github.com/codex)

Tala uses [Inter · SIL Open Font License](assets/LICENSE-INTER.txt).
