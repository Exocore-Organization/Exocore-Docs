<p align="center"><img src="assets/logo.png" width="84" alt="ExoMotion"></p>

# ExoMotion 1.1.6

[Full guide](README.md#guide)　 /　 [Screenshots](gallery.md)　 /　 [Installation](install.md)

## Download

<p id="release-status" aria-live="polite">Verified offline reference: <strong data-release-version>v1.1.6</strong>. The online page checks GitHub for the current stable release.</p>

Match your operating system and processor before selecting an installer. For the latest published release, see [GitHub releases](https://github.com/Exocore-Organization/ExoMotion/releases/latest).

**Updating an existing installation?** Read [Incremental updates](delta-updates.md) for exact-base requirements, smaller patch downloads and full-download confirmation. The nine published deltas for v1.1.6 require the exact official v1.1.5 base. From another version or a nonmatching base, review and approve the full matching installer instead. The table below lists complete installers, not delta patches.

<div id="release-table-marker"></div>

| Device | Download | Size | Publisher signature |
| --- | --- | ---: | --- |
| Android · ARM 64-bit | [**ExoMotion-64bit-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.6/ExoMotion-64bit-release.apk) | 46.0 MiB (48,252,841 bytes) | Signed |
| Android · ARM 32-bit | [**ExoMotion-32bit-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.6/ExoMotion-32bit-release.apk) | 45.2 MiB (47,355,821 bytes) | Signed |
| Android · Intel x86_64 | [**ExoMotion-x86_64-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.6/ExoMotion-x86_64-release.apk) | 47.2 MiB (49,440,675 bytes) | Signed |
| Android · Intel x86 | [**ExoMotion-x86-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.6/ExoMotion-x86-release.apk) | 48.0 MiB (50,321,309 bytes) | Signed |
| Windows · x64 | [**ExoMotion.exe**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.6/ExoMotion.exe) | 47.9 MiB (50,195,998 bytes) | Unsigned |
| Linux · amd64 DEB | [**exomotion_1.1.6-1_amd64.deb**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.6/exomotion_1.1.6-1_amd64.deb) | 49.4 MiB (51,834,908 bytes) | Unsigned |
| Linux · i386 DEB | [**exomotion_1.1.6-1_i386.deb**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.6/exomotion_1.1.6-1_i386.deb) | 39.9 MiB (41,788,712 bytes) | Unsigned |
| Linux · amd64 standalone | [**exomotion-linux-amd64**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.6/exomotion-linux-amd64) | 53.5 MiB (56,093,366 bytes) | Unsigned |
| Linux · i386 standalone | [**exomotion-linux-i386**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.6/exomotion-linux-i386) | 54.4 MiB (57,051,426 bytes) | Unsigned |

**Android 9 or later.** Use the ABI your installed Android system supports, not just the processor's advertised bitness. On v1.1.2 or later, [Update Now](install.md#update-the-app) preserves your installed ABI and checks the file hash and signing identity. Android requires installation confirmation.

**Keep Android Play Protect enabled.** Stop if the app is blocked or flagged as harmful. ExoMotion is distributed through its official GitHub repository; a device scan does not mean Play Store approval.

**Windows and Linux.** Verify the download and [system requirements](install.md). The published desktop packages have no publisher signature. The DEBs contain the Linux tunnel helper and desktop launcher; standalone binaries require system libraries and FFmpeg.

<details id="release-checksums">
<summary><strong>Expected signing certificate and SHA-256 checksums</strong></summary>

The pinned v1.1.6 APKs use package **com.exomotion**, version code **20**, and the existing ExoMotion signing identity. For any later release, the GitHub digest verifies file bytes, not the signer; verify the APK certificate if installing manually.

**Expected Android signing certificate SHA-256**<br>
`fb00ee9c86255944c72dfaf08c8f66ef683ef2b081d241e46a3e7b6bfdaf10f4`

<div id="release-checksum-marker"></div>

**ExoMotion-64bit-release.apk**<br>
`7888c529fca61deddaa63e60ac874109de09f3c19cdc1cfc6776182fd41b0b20`

**ExoMotion-32bit-release.apk**<br>
`09770523b18446d813542ef864769f090beb576d42bfbaac1faf5106a8c73f23`

**ExoMotion-x86_64-release.apk**<br>
`d9e3a09f2884492b0eb65e9049067aad8498b1ff40807a5ae91087ba3f06ffe9`

**ExoMotion-x86-release.apk**<br>
`87f4e6035e9acd64e4cab84a0791bcc2f14dffda9f893356594a2536142ec584`

**ExoMotion.exe**<br>
`fda690537513520881411d16a7ea06f9136006f89476992dcef5f15fb9c675cb`

**exomotion_1.1.6-1_amd64.deb**<br>
`9542a1577bba96451660755abddc8821efa061b0b6f342de82d3b9c3ad4cb9f0`

**exomotion_1.1.6-1_i386.deb**<br>
`1f705dc366b7811668ba9e55dd330aeece92465076f8cc8f1457794d526bb3e6`

**exomotion-linux-amd64**<br>
`1d2dff06062b8f069a9082b523027eb4d46506b1db31420dd64765dea647367e`

**exomotion-linux-i386**<br>
`f1afb89f7f26643bd25d511efbef0ea0739d375b4039ffcfaf78b5642d8ec08c`

</details>

## Practice projects

| Lesson | Watch | Edit |
| --- | --- | --- |
| [Title animation and a Null](simula.md) | [Tala · 4 seconds](assets/Tala.mp4) | [Tala.zip](assets/Tala.zip) |
| [Arm poses and the motion graph](flight.md) | [Kaway · 2 seconds](assets/Kaway.mp4) | [Kaway.zip](assets/Kaway.zip) |

Open the ZIP in **Projects → Import ZIP**. Keep the archive intact. See the [lesson list](README.md#guide) for more tools.

**Contribute with**　 [@hutchingd](https://github.com/hutchingd)　 ·　 [@codex](https://github.com/codex)
