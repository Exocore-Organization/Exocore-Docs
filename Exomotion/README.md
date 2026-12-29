**English** · [Tagalog](tl/README.md)

<p align="center"><img src="assets/logo.png" width="104" alt="ExoMotion"></p>
<h1 align="center">ExoMotion</h1>
<p align="center"><strong>Editing guide · 1.1.0</strong><br>Android　 ·　 Windows　 ·　 Linux</p>

[Download](#download)　 ·　 [Installation](install.md)　 ·　 [Your first animation](simula.md)　 ·　 [All lessons](#guide)

[<img src="images/desktop/editor.webp" width="74%" alt="Tala in the desktop editor">](images/desktop/editor.webp) [<img src="images/mobile/editor.webp" width="22%" alt="Tala in the mobile layout">](images/mobile/editor.webp)

**New to ExoMotion?** Watch a short clip, then open its ZIP in **Projects → Import ZIP**. Replace the title in Tala or add a second wave in Kaway.

| Lesson | Watch | Edit |
| --- | --- | --- |
| [Title animation and a Null](simula.md) | [Tala · 4 seconds](assets/Tala.mp4) | [Tala.zip](assets/Tala.zip) |
| [Arm poses and the motion graph](flight.md) | [Kaway · 2 seconds](assets/Kaway.mp4) | [Kaway.zip](assets/Kaway.zip) |

To read offline, open [index.html](index.html) in a browser. Keep the extracted folders together.

**[3D Studio + MCP · v1.1.0](ai.md#animate-three-rings-in-3d)**　[Watch Gimbal](assets/Gimbal.mp4) · [Gimbal.zip](assets/Gimbal.zip) · [Gimbal.glb](assets/Gimbal.glb)

<a id="download"></a>
## Choose your download

Download one file from the [official Exocore release](https://github.com/Exocore-Organization/ExoMotion/releases/tag/v1.1.0). Match your operating system and processor before you install.

| Device | Download | Size | Publisher signature |
| --- | --- | ---: | --- |
| Android · ARM 64-bit | [**ExoMotion-64bit-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.0/ExoMotion-64bit-release.apk) | 45.0 MiB | Signed |
| Android · ARM 32-bit | [**ExoMotion-32bit-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.0/ExoMotion-32bit-release.apk) | 44.5 MiB | Signed |
| Android · Intel x86_64 | [**ExoMotion-x86_64-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.0/ExoMotion-x86_64-release.apk) | 46.1 MiB | Signed |
| Android · Intel x86 | [**ExoMotion-x86-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.0/ExoMotion-x86-release.apk) | 47.0 MiB | Signed |
| Windows · x64 | [**ExoMotion.exe**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.0/ExoMotion.exe) | 45.6 MiB | Unsigned |
| Linux · amd64 | [**exomotion_1.1.0-1_amd64.deb**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.0/exomotion_1.1.0-1_amd64.deb) | 48.5 MiB | Unsigned |
| Linux · i386 | [**exomotion_1.1.0-1_i386.deb**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.0/exomotion_1.1.0-1_i386.deb) | 39.2 MiB | Unsigned |

**Android 9 or later.** Pick ARM 64-bit for an Android system that supports arm64-v8a. Use ARM 32-bit if it only supports armeabi-v7a. A phone with a 64-bit chip can run a 32-bit system.

**If Google Play Protect recommends a scan**, choose **Scan app** and wait for the result. Stop if you see a harmful app warning or a block. This version is distributed through GitHub. A scan on your phone does not grant Play Store approval. A Play Store release is planned, with no date set.

**Windows and Linux.** These EXE and DEB files have no publisher signature. Verify the source and check the file before opening it. See [installation and system requirements](install.md).

<details>
<summary><strong>Android signing certificate and SHA-256 checksums</strong></summary>

All four APKs use the same signing certificate. The package name is **com.exomotion**, version code **14**.

**Android signing certificate SHA-256**  
`fb00ee9c86255944c72dfaf08c8f66ef683ef2b081d241e46a3e7b6bfdaf10f4`

**File checksums**

Compare all 64 characters against the entry for your exact filename. A match confirms that the file has the same contents as the published download. A checksum alone cannot establish who published it.

**ExoMotion-64bit-release.apk**  
`fac83c861c0edce500fd92aab8dbb52843c5af8c1f219a50c390a8a92bd0449a`

**ExoMotion-32bit-release.apk**  
`c3f9f348ac9f7f9fc196a367df603bc397b67e12ee6abfa236bffdff88a56bf9`

**ExoMotion-x86_64-release.apk**  
`d545577535959f73eebf9c1e6379f9581ab12c7700ecabd596125429c6782f67`

**ExoMotion-x86-release.apk**  
`ec52da730597fd480dc05b0925717b3834a4fa30ca6f5696c9de59bb27837315`

**ExoMotion.exe**  
`aed1f683c4624a6b0da39fc298413bb20a33cbb964c9310b3f4e0ab874f8b310`

**exomotion_1.1.0-1_amd64.deb**  
`dfd52529df4aa6e02316c995f222bfaee1dc6ec4c851ddc99f66bb312467c344`

**exomotion_1.1.0-1_i386.deb**  
`398af9c64d8b0d9e07d077d2b2acc84d65c406e5e74c71c91c8734c13beb9722`

</details>

<a id="guide"></a>
## What would you like to do?

| Lesson | Guide | What you will learn |
| --- | --- | --- |
| 01 | [Installation and updates](install.md) | Choose the right installer, check the file and update safely |
| 02 | [Your first animation](simula.md) | Edit the title in Tala or start with a blank canvas |
| 03 | [Home and projects](projects.md) | Open templates, create elements and recover a deleted project |
| 04 | [Media and audio](media.md) | Import footage, extract audio, fade music and adjust speed |
| 05 | [Text, drawing and color](drawing.md) | Import a font, edit a path and style a layer |
| 06 | [Layers and timeline](timeline.md) | Trim, split, mark beats, align, group and mask layers |
| 07 | [Motion and keyframes](animation.md) | Animate a title and shape its speed with a curve |
| 08 | [Nulls and cameras](null.md) | Move several layers with one controller |
| 09 | [Effects and presets](effects.md) | Compare before and after, animate a setting and save a style |
| 10 | [Effect directory](directory.md) | Find the input and starting controls for 251 entries |
| 11 | [3D Studio](studio.md) | Build a model, import a world or extrude text |
| 12 | [3D animation and camera](flight.md) | Animate an arm, link parts and fly the camera |
| 13 | [Preview and performance](preview.md) | Adjust resolution and the preview memory budget |
| 14 | [Export and backup](export.md) | Save a video, GIF or editable ZIP |
| 15 | [AI editing with MCP](ai.md) | Connect a trusted client and review its work |
| 16 | [Shortcuts and troubleshooting](help.md) | Find a shortcut or fix a common problem |

[**Browse all screenshots →**](gallery.md)

The screenshots show ExoMotion 1.0.0 on Linux. The desktop window measures 1320 × 820. We resized it to 428 × 910 for the mobile layout. Android keyboards, file pickers and permission dialogs may look different. Select any screenshot to enlarge it.

---

**Exocore**　 /　 [ExoMotion Home](Home.md)　 ·　 [Report an issue](https://github.com/Exocore-Organization/ExoMotion/issues)

**Contribute with**　 [@hutchingd](https://github.com/hutchingd)　 ·　 [@codex](https://github.com/codex)

Tala uses [Inter · SIL Open Font License](assets/LICENSE-INTER.txt).
