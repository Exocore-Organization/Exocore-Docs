<p align="center"><img src="assets/logo.png" width="104" alt="ExoMotion"></p>
<h1 align="center">ExoMotion</h1>
<p align="center"><strong>Editing guide · 1.1.4</strong><br>Android　 ·　 Windows　 ·　 Linux</p>

[Download](#download)　 ·　 [Installation](install.md)　 ·　 [Your first animation](simula.md)　 ·　 [Custom effects](custom-effects.md)　 ·　 [All lessons](#guide)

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

<p id="release-status" aria-live="polite">Verified offline reference: <strong data-release-version>v1.1.4</strong>. The online page checks GitHub for the current stable release.</p>

Match your operating system and processor before selecting an installer. For the latest published release, see [GitHub releases](https://github.com/Exocore-Organization/ExoMotion/releases/latest).

**Updating an existing installation?** Read [Incremental updates](delta-updates.md) for exact-base requirements, smaller patch downloads and full-download confirmation. If upgrading from v1.1.3 or earlier, download the full matching v1.1.4 installer: the older updater cannot apply a delta automatically. The table below lists complete installers, not delta patches.

<div id="release-table-marker"></div>

| Device | Download | Size | Publisher signature |
| --- | --- | ---: | --- |
| Android · ARM 64-bit | [**ExoMotion-64bit-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.4/ExoMotion-64bit-release.apk) | 44.7 MiB (46,852,009 bytes) | Signed |
| Android · ARM 32-bit | [**ExoMotion-32bit-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.4/ExoMotion-32bit-release.apk) | 44.2 MiB (46,294,957 bytes) | Signed |
| Android · Intel x86_64 | [**ExoMotion-x86_64-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.4/ExoMotion-x86_64-release.apk) | 45.8 MiB (47,994,787 bytes) | Signed |
| Android · Intel x86 | [**ExoMotion-x86-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.4/ExoMotion-x86-release.apk) | 46.7 MiB (48,973,725 bytes) | Signed |
| Windows · x64 | [**ExoMotion.exe**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.4/ExoMotion.exe) | 45.2 MiB (47,416,862 bytes) | Unsigned |
| Linux · amd64 DEB | [**exomotion_1.1.4-1_amd64.deb**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.4/exomotion_1.1.4-1_amd64.deb) | 48.2 MiB (50,522,240 bytes) | Unsigned |
| Linux · i386 DEB | [**exomotion_1.1.4-1_i386.deb**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.4/exomotion_1.1.4-1_i386.deb) | 39.0 MiB (40,866,756 bytes) | Unsigned |
| Linux · amd64 standalone | [**exomotion-linux-amd64**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.4/exomotion-linux-amd64) | 50.2 MiB (52,645,174 bytes) | Unsigned |
| Linux · i386 standalone | [**exomotion-linux-i386**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.4/exomotion-linux-i386) | 51.2 MiB (53,700,674 bytes) | Unsigned |

**Android 9 or later.** Use the ABI your installed Android system supports, not just the processor's advertised bitness. On v1.1.2 or later, [Update Now](install.md#update-the-app) preserves your installed ABI and checks the file hash and signing identity. Android requires installation confirmation.

**Keep Android Play Protect enabled.** Stop if the app is blocked or flagged as harmful. ExoMotion is distributed through its official GitHub repository; a device scan does not mean Play Store approval.

**Windows and Linux.** Verify the download and [system requirements](install.md). The published desktop packages have no publisher signature. The DEBs contain the Linux tunnel helper and desktop launcher; standalone binaries require system libraries and FFmpeg.

<details id="release-checksums">
<summary><strong>Expected signing certificate and SHA-256 checksums</strong></summary>

The pinned v1.1.4 APKs use package **com.exomotion**, version code **18**, and the existing ExoMotion signing identity. For any later release, the GitHub digest verifies file bytes, not the signer; verify the APK certificate if installing manually.

**Expected Android signing certificate SHA-256**<br>
`fb00ee9c86255944c72dfaf08c8f66ef683ef2b081d241e46a3e7b6bfdaf10f4`

<div id="release-checksum-marker"></div>

**ExoMotion-64bit-release.apk**<br>
`e5bf91dedd145666b7583041c6eb9f4000be82b4608f5afff7bbb7df51423d04`

**ExoMotion-32bit-release.apk**<br>
`5a3e256fa0eb3c62371c0137cff04ca0a0992daf3821bcc33407a088759b33dc`

**ExoMotion-x86_64-release.apk**<br>
`41e93d63159dc5544656eb756f1a4ab0a0be03ac445972d01e15ad3d0c370d12`

**ExoMotion-x86-release.apk**<br>
`86b14f0a39e27e51ec459abbf47e4e95d591e3bf0054d1a0e88d0f7471ef10d5`

**ExoMotion.exe**<br>
`d68367385ff8f841f69da99466a11832bfb8c5acea9754137f9fe2a6d6267aea`

**exomotion_1.1.4-1_amd64.deb**<br>
`6b0cb442d3a44c0e1f1c3e805dcf1e8318c9c1771c6dd4cb235a8eee189370d6`

**exomotion_1.1.4-1_i386.deb**<br>
`ccb83a46d4a98a3d358dbc943b110487dd7f649b0926699e7ad6ea5fc74e24cd`

**exomotion-linux-amd64**<br>
`8c0146d365f3264a27bb3b93866a332655b6c597090180cf1258878c7a046f47`

**exomotion-linux-i386**<br>
`04f5cc48cd5a548283aeca413c40ce4fec7fed9894371098717032fb70ad98fc`

</details>

<a id="guide"></a>
## What would you like to do?

| Lesson | Guide | What you will learn |
| --- | --- | --- |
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
