<p align="center"><img src="assets/logo.png" width="84" alt="ExoMotion"></p>

# ExoMotion 1.1.14

[Full guide](README.md#guide)　 /　 [Screenshots](gallery.md)　 /　 [Installation](install.md)

## Download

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

## Practice projects

| Lesson | Watch | Edit |
| --- | --- | --- |
| [Title animation and a Null](simula.md) | [Tala · 4 seconds](assets/Tala.mp4) | [Tala.zip](assets/Tala.zip) |
| [Arm poses and the motion graph](flight.md) | [Kaway · 2 seconds](assets/Kaway.mp4) | [Kaway.zip](assets/Kaway.zip) |

Open the ZIP in **Projects → Import ZIP**. Keep the archive intact. See the [lesson list](README.md#guide) for more tools.

**Contribute with**　 [@hutchingd](https://github.com/hutchingd)　 ·　 [@codex](https://github.com/codex)
