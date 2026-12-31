<p align="center"><img src="assets/logo.png" width="84" alt="ExoMotion"></p>

# ExoMotion 1.1.7

[Full guide](README.md#guide)　 /　 [Screenshots](gallery.md)　 /　 [Installation](install.md)

## Download

<p id="release-status" aria-live="polite">Verified offline reference: <strong data-release-version>v1.1.7</strong>. The online page checks GitHub for the current stable release.</p>

Match your operating system and processor before selecting an installer. For the latest published release, see [GitHub releases](https://github.com/Exocore-Organization/ExoMotion/releases/latest).

**Updating an existing installation?** Read [Incremental updates](delta-updates.md) for exact-base requirements, smaller patch downloads and full-download confirmation. The eighteen published v1.1.7 delta files support exact official v1.1.5 and v1.1.6 base packages (nine platforms for each). Other or nonmatching bases need the full installer after your approval. The table below lists complete installers, not delta patches.

<div id="release-table-marker"></div>

| Device | Download | Size | Publisher signature |
| --- | --- | ---: | --- |
| Android · ARM 64-bit | [**ExoMotion-64bit-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/ExoMotion-64bit-release.apk) | 46.0 MiB (48,273,321 bytes) | Signed |
| Android · ARM 32-bit | [**ExoMotion-32bit-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/ExoMotion-32bit-release.apk) | 45.2 MiB (47,380,397 bytes) | Signed |
| Android · Intel x86_64 | [**ExoMotion-x86_64-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/ExoMotion-x86_64-release.apk) | 47.2 MiB (49,465,251 bytes) | Signed |
| Android · Intel x86 | [**ExoMotion-x86-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/ExoMotion-x86-release.apk) | 48.0 MiB (50,354,077 bytes) | Signed |
| Windows · x64 | [**ExoMotion.exe**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/ExoMotion.exe) | 47.9 MiB (50,251,294 bytes) | Unsigned |
| Linux · amd64 DEB | [**exomotion_1.1.7-1_amd64.deb**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/exomotion_1.1.7-1_amd64.deb) | 49.5 MiB (51,856,952 bytes) | Unsigned |
| Linux · i386 DEB | [**exomotion_1.1.7-1_i386.deb**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/exomotion_1.1.7-1_i386.deb) | 39.9 MiB (41,812,852 bytes) | Unsigned |
| Linux · amd64 standalone | [**exomotion-linux-amd64**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/exomotion-linux-amd64) | 53.6 MiB (56,161,110 bytes) | Unsigned |
| Linux · i386 standalone | [**exomotion-linux-i386**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/exomotion-linux-i386) | 54.5 MiB (57,129,250 bytes) | Unsigned |

**Android 9 or later.** Use the ABI your installed Android system supports, not just the processor's advertised bitness. On v1.1.2 or later, [Update Now](install.md#update-the-app) preserves your installed ABI and checks the file hash and signing identity. Android requires installation confirmation.

**Keep Android Play Protect enabled.** Stop if the app is blocked or flagged as harmful. ExoMotion is distributed through its official GitHub repository; a device scan does not mean Play Store approval.

**Windows and Linux.** Verify the download and [system requirements](install.md). The published desktop packages have no publisher signature. The DEBs contain the Linux tunnel helper and desktop launcher; standalone binaries require system libraries and FFmpeg.

<details id="release-checksums">
<summary><strong>Expected signing certificate and SHA-256 checksums</strong></summary>

The pinned v1.1.7 APKs use package **com.exomotion**, version code **21**, and the existing ExoMotion signing identity. For any later release, the GitHub digest verifies file bytes, not the signer; verify the APK certificate if installing manually.

**Expected Android signing certificate SHA-256**<br>
`fb00ee9c86255944c72dfaf08c8f66ef683ef2b081d241e46a3e7b6bfdaf10f4`

<div id="release-checksum-marker"></div>

**ExoMotion-64bit-release.apk**<br>
`a5b29d45736ef06872e52ad330ec62aa238d6d1573c05804a26fbbe911976f0b`

**ExoMotion-32bit-release.apk**<br>
`212e93ed05afb671d38445f5955da90294985c5c2b8b963893ad8bf08d3350fc`

**ExoMotion-x86_64-release.apk**<br>
`28249cea350eb6f3a8323e569422f088816ebcbafb1007e1ef1d3b2d956aa563`

**ExoMotion-x86-release.apk**<br>
`e4d2a16dfdb7deedc6cc398629a1f5af476cbe58cd0a606762ecb776b4f1c153`

**ExoMotion.exe**<br>
`2967be00062600c1bf8a98e26cf016135d892fce840541ed7740fc805af9bc27`

**exomotion_1.1.7-1_amd64.deb**<br>
`7a11c5b75016c979deef85846585033a5d5a8ec82c3182f5a3833c50a9622ff7`

**exomotion_1.1.7-1_i386.deb**<br>
`08309d854c7c23280d365a6d5a7f96572625f899cf6efefdb84b24400edad506`

**exomotion-linux-amd64**<br>
`b41e23f9e93c0125a8bfb4a58b6d511680aa5623e2d15e93834f6c35084b3af3`

**exomotion-linux-i386**<br>
`119d7159c75c9ee18d3f498c73680aa5ff3cda72a9d5b7f9bec96571387407ac`

</details>

## Practice projects

| Lesson | Watch | Edit |
| --- | --- | --- |
| [Title animation and a Null](simula.md) | [Tala · 4 seconds](assets/Tala.mp4) | [Tala.zip](assets/Tala.zip) |
| [Arm poses and the motion graph](flight.md) | [Kaway · 2 seconds](assets/Kaway.mp4) | [Kaway.zip](assets/Kaway.zip) |

Open the ZIP in **Projects → Import ZIP**. Keep the archive intact. See the [lesson list](README.md#guide) for more tools.

**Contribute with**　 [@hutchingd](https://github.com/hutchingd)　 ·　 [@codex](https://github.com/codex)
