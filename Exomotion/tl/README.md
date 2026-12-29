[English](../README.md) · **Tagalog**

<p align="center">
  <img src="../assets/logo.png" width="104" alt="ExoMotion">
</p>
<h1 align="center">ExoMotion</h1>
<p align="center"><strong>Gabay sa pag-edit · 1.1.0</strong><br>Android　 ·　 Windows　 ·　 Linux</p>

<p align="center"><a href="#download">Download</a>　 ·　 <a href="install.md">Pag-install</a>　 ·　 <a href="simula.md">Unang animation</a>　 ·　 <a href="#guide">Lahat ng gabay</a></p>

[<img src="../images/desktop/editor.webp" width="74%" alt="Tala sa desktop">](../images/desktop/editor.webp) [<img src="../images/mobile/editor.webp" width="22%" alt="Tala sa mobile layout">](../images/mobile/editor.webp)

**Unang beses mo?** [Panoorin ang Tala](../assets/Tala.mp4) o [kunin ang editable na project](../assets/Tala.zip). Buksan ang ZIP sa **Templates → Project ZIP → Upload**. Pindutin ang **Play**, tapos palitan ang salitang TALA ng pangalan mo. [Sundan ang mga hakbang →](simula.md)

**Gusto mo ng 3D?** [Panoorin ang Kaway](../assets/Kaway.mp4) o [kunin ang project](../assets/Kaway.zip). Sundan ang [tatlong pose ng braso](flight.md) at gawin ang sarili mong galaw.

Kung nabuksan mo ang folder sa device, puwede mong basahin ang [offline guide](index.html) sa browser. Panatilihing magkasama ang mga folder ng images at assets.

**[3D Studio + MCP · v1.1.0](ai.md#paikutin-ang-tatlong-singsing-sa-3d)**　[Panoorin ang Gimbal](../assets/Gimbal.mp4) · [Gimbal.zip](../assets/Gimbal.zip) · [Gimbal.glb](../assets/Gimbal.glb)

<a id="download"></a>
## Piliin ang para sa device mo

Mula sa [official release ng Exocore](https://github.com/Exocore-Organization/ExoMotion/releases/tag/v1.1.0) ang mga file. Isang download lang ang kailangan mo. I-check muna ang operating system at processor ng device.

| Device | Download | Laki | Pirma ng publisher |
| --- | --- | ---: | --- |
| Android · ARM 64-bit | [**ExoMotion-64bit-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.0/ExoMotion-64bit-release.apk) | 45.0 MiB | Signed |
| Android · ARM 32-bit | [**ExoMotion-32bit-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.0/ExoMotion-32bit-release.apk) | 44.5 MiB | Signed |
| Android · Intel x86_64 | [**ExoMotion-x86_64-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.0/ExoMotion-x86_64-release.apk) | 46.1 MiB | Signed |
| Android · Intel x86 | [**ExoMotion-x86-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.0/ExoMotion-x86-release.apk) | 47.0 MiB | Signed |
| Windows · x64 | [**ExoMotion.exe**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.0/ExoMotion.exe) | 45.6 MiB | Unsigned |
| Linux · amd64 | [**exomotion_1.1.0-1_amd64.deb**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.0/exomotion_1.1.0-1_amd64.deb) | 48.5 MiB | Unsigned |
| Linux · i386 | [**exomotion_1.1.0-1_i386.deb**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.0/exomotion_1.1.0-1_i386.deb) | 39.2 MiB | Unsigned |

**Android 9 pataas.** Kung ARM phone ang gamit mo, piliin ang 64-bit kapag supported ng Android system mo ang arm64-v8a. Piliin ang 32-bit kung armeabi-v7a lang ang supported. Walang kinalaman dito ang laki ng RAM.

**Kapag may “App scan recommended”** sa Google Play Protect, piliin ang **Scan app** at hintayin ang resulta. Itigil ang pag-install kung may babala na mapanganib ang app. Sa GitHub pa lang available ang release na ito. Plano ang Play Store listing, pero wala pang petsa. Ang scan sa phone ay hiwalay sa approval ng Play Store.

**Windows at Linux.** Walang digital signature ng publisher ang EXE at DEB na ito. I-check ang pinagmulan at file bago buksan. Basahin ang [pag-install at mga kailangan ng bawat device](install.md).

<details>
<summary><strong>Tingnan ang Android signing certificate at SHA-256 ng bawat download</strong></summary>

Ang apat na APK ay may iisang signing certificate. Ang package ay **com.exomotion**, version code **14**.

**SHA-256 ng Android signing certificate**  
`fb00ee9c86255944c72dfaf08c8f66ef683ef2b081d241e46a3e7b6bfdaf10f4`

**SHA-256 ng mga file**

Ihambing ang buong resulta sa file na kinuha mo. Bawat installer ay may sariling halaga. Ang magkaparehong resulta ay patunay na pareho ang laman ng mga file. Hindi nito pinapatunayan ang pagkakakilanlan ng publisher.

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
## Ano ang gusto mong gawin?

| | Buksan | Matututunan mo |
| --- | --- | --- |
| 01 | [Pag-install](install.md) | Pumili ng installer, mag-scan at mag-update |
| 02 | [Unang animation](simula.md) | Palitan ang title sa Tala o gumawa mula sa blankong canvas |
| 03 | [Home at Projects](projects.md) | Gumamit ng template, gumawa ng kopya at mag-restore |
| 04 | [Media at tunog](media.md) | Maglagay ng video, GIF at audio, mag-fade at mag-adjust ng speed |
| 05 | [Text at drawing](drawing.md) | Mag-import ng font, gumuhit at magkulay |
| 06 | [Layers at timeline](timeline.md) | Mag-cut, trim, mark, group, align at mask |
| 07 | [Galaw at keyframes](animation.md) | Gumamit ng transform, auto-key at motion graph |
| 08 | [Null at camera](null.md) | Pagalawin ang maraming layer nang sabay |
| 09 | [Effects](effects.md) | Magkumpara ng Before at After at mag-animate ng effect |
| 10 | [Hanapan ng effects](directory.md) | Hanapin ang gamit at mga control ng 251 effect entries |
| 11 | [3D Studio](studio.md) | Mag-draw, mag-import ng model at gumawa ng 3D text |
| 12 | [3D animation at camera](flight.md) | Magpa-wave ng character, mag-group at gamitin ang Fly |
| 13 | [Preview at performance](preview.md) | Ayusin ang lag at piliin ang preview quality |
| 14 | [Export at backup](export.md) | Mag-save ng MP4, GIF o project ZIP at ilipat sa ibang device |
| 15 | [AI editing](ai.md) | Ikonekta ang MCP at i-review ang edit |
| 16 | [Quick help](help.md) | Keyboard shortcuts at karaniwang problema |

[**Buksan ang screenshot gallery →**](gallery.md)

Galing sa ExoMotion 1.0.0 sa Linux ang screenshots. Ang desktop ay 1320 × 820. Naka-resize sa 428 × 910 ang app para makita ang mobile layout. Maaaring iba ang file picker, keyboard at mga permission sa Android. I-tap ang larawan para palakihin.

---

**Exocore**　 /　 [ExoMotion Home](Home.md)　 ·　 [Mag-report ng problema](https://github.com/Exocore-Organization/ExoMotion/issues)

**Contribute with**　 [@hutchingd](https://github.com/hutchingd)　 ·　 [@codex](https://github.com/codex)

Ang practice project na Tala ay gumagamit ng [Inter · SIL Open Font License](../assets/LICENSE-INTER.txt).
