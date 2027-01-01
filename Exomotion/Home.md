<p align="center"><img src="assets/logo.png" width="84" alt="ExoMotion"></p>

# ExoMotion 1.1.13

[Full guide](README.md#guide)　 /　 [Screenshots](gallery.md)　 /　 [Installation](install.md)

## Download

<p id="release-status" aria-live="polite">Verified offline reference: <strong data-release-version>v1.1.13</strong>. The online page checks GitHub for the current stable release.</p>

Match your operating system and processor before selecting an installer. [Latest GitHub release](https://github.com/Exocore-Organization/ExoMotion/releases/latest) · [Full release notes](https://github.com/Exocore-Organization/ExoMotion/releases/tag/v1.1.13).

**Updating an existing installation?** v1.1.13 establishes a new Android signing baseline for **org.exocore.exomotion**, version code 27. There are no delta files published for this version. Export and back up projects before replacing an incompatible older installation. Read [Incremental updates](delta-updates.md) and [Installation](install.md).

<div id="release-table-marker"></div>

| Device | Download | Size | Publisher signature |
| --- | --- | ---: | --- |
| Android · ARM 64-bit | [**ExoMotion-64bit-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.13/ExoMotion-64bit-release.apk) | 22.2 MiB (23,328,397 bytes) | Signed |
| Android · ARM 32-bit | [**ExoMotion-32bit-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.13/ExoMotion-32bit-release.apk) | 21.4 MiB (22,398,609 bytes) | Signed |
| Android · Intel x86_64 | [**ExoMotion-x86_64-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.13/ExoMotion-x86_64-release.apk) | 23.4 MiB (24,544,903 bytes) | Signed |
| Android · Intel x86 | [**ExoMotion-x86-release.apk**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.13/ExoMotion-x86-release.apk) | 24.3 MiB (25,458,305 bytes) | Signed |
| Windows · x64 | [**ExoMotion.exe**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.13/ExoMotion.exe) | 24.6 MiB (25,818,624 bytes) | Unsigned |
| Linux · amd64 DEB | [**exomotion_1.1.13-1_amd64.deb**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.13/exomotion_1.1.13-1_amd64.deb) | 27.5 MiB (28,849,148 bytes) | Unsigned |
| Linux · i386 DEB | [**exomotion_1.1.13-1_i386.deb**](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.13/exomotion_1.1.13-1_i386.deb) | 18.0 MiB (18,838,408 bytes) | Unsigned |

**Android 9 or later.** Choose the architecture supported by Android itself. A currently installed package with the same ID and signing certificate can update normally when the version code increases. Older com.exomotion or a different signer cannot update in place. Keep Play Protect enabled; a scan does not imply Play Store approval.

**Windows and Linux.** Verify the download and [system requirements](install.md). The desktop installers are unsigned. The v1.1.13 DEBs require libc6 ≥ 2.39 and libasound2t64, so Ubuntu 22.04 and Debian 12 may not satisfy the dependencies. This release does not include standalone Linux binaries.

**[SHA256SUMS](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.13/SHA256SUMS) · [APK-SHA256SUMS](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.13/APK-SHA256SUMS)**

<details id="release-checksums">
<summary><strong>Expected signing certificate and SHA-256 checksums</strong></summary>

The pinned v1.1.13 APKs all use the same authorized replacement signing identity. The digest verifies file bytes, not the signer. For later releases always verify the official certificate and current release metadata.

**Expected Android signing certificate SHA-256**<br>
`4501d4ad69269e56f6304c7d895598403d3454c3e7fd8dd415364926679e8f0e`

<div id="release-checksum-marker"></div>

**ExoMotion-64bit-release.apk**<br>
`07cc27c28216f248d8b4bf137b01386e19284312416e2816bbb6bf93fe6fab54`

**ExoMotion-32bit-release.apk**<br>
`22175d8fd4998e460a72a305136f86674ee82b9ce2c2b058daa54f080c4c47e6`

**ExoMotion-x86_64-release.apk**<br>
`fa6106d81bf9291c285c2ac4b7c322023a153adf14e107a2ae4b7f1bfc0d10a8`

**ExoMotion-x86-release.apk**<br>
`5c7f30dd94af26a894ef5c9df66c99841fb66bb578177645f6ed964e1562d729`

**ExoMotion.exe**<br>
`2aa755dd9553047a0a5a288d0709908486958bf4586976d4d8063b2e926bdfc1`

**exomotion_1.1.13-1_amd64.deb**<br>
`634f8ab6a85d9be336d9b2c5363bae2cef3670a712cf5d594e0637c639988a29`

**exomotion_1.1.13-1_i386.deb**<br>
`a32f4f5200dc3ebff14be0b6bc2754d5d2eda5e4e1c37412c624da3cb15f709b`

</details>

## Practice projects

| Lesson | Watch | Edit |
| --- | --- | --- |
| [Title animation and a Null](simula.md) | [Tala · 4 seconds](assets/Tala.mp4) | [Tala.zip](assets/Tala.zip) |
| [Arm poses and the motion graph](flight.md) | [Kaway · 2 seconds](assets/Kaway.mp4) | [Kaway.zip](assets/Kaway.zip) |

Open the ZIP in **Projects → Import ZIP**. Keep the archive intact. See the [lesson list](README.md#guide) for more tools.

**Contribute with**　 [@hutchingd](https://github.com/hutchingd)　 ·　 [@codex](https://github.com/codex)
