<img src="assets/logo.png" width="38" align="left" alt="ExoMotion">

[**EXOMOTION**](README.md)　 /　 [Downloads](Home.md)　 /　 [Installation](install.md)

# Incremental (delta) updates

A delta contains the changed bytes between two exact releases. Instead of downloading the entire new app, a compatible ExoMotion updater can download a smaller patch and reconstruct the **complete official target file** locally. It checks the downloaded patch and reconstructed file before handing the result to your normal installer. This is not a hot-reload system, runtime recompilation or an in-place modification of the running editor.

The delta-aware updater was introduced in v1.1.4. Historical examples below refer to [official ExoMotion v1.1.7](https://github.com/Exocore-Organization/ExoMotion/releases/tag/v1.1.7). The published release includes two exact base sets: v1.1.5 → v1.1.7 (direct update) and v1.1.6 → v1.1.7. You do not need to install v1.1.6 first when a matching v1.1.5 patch applies. Any other or modified/missing base requires your explicit approval of the full matching installer.

## Current release: v1.1.14

ExoMotion v1.1.14 is a full-install release with the same signing identity as v1.1.13. No .exodelta assets or delta manifests are published for this tag. Use the [full verified installer](Home.md). Do not patch across Android package or signing identity changes. Future compatible patches require a published matching manifest, exact source bytes and target hash; when there is no match, use the complete installer. The historical patch tables below describe v1.1.7 only, not an update path to v1.1.14.

## Historical v1.1.7 patch sizes

All eighteen patches are verified against official uploaded metadata and matching release manifests. Figures use MiB (1 MiB = 1,048,576 bytes); percentages use exact file sizes. They do not guarantee savings in later releases.

### v1.1.6 → v1.1.7

| Platform | Full v1.1.7 file | Delta file | Download reduction |
| --- | ---: | ---: | ---: |
| Android · ARM 64-bit | 46.0 MiB | [12.1 MiB](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/ExoMotion-64bit-release-v1.1.6-to-v1.1.7-7888c529fca61deddaa63e60ac874109de09f3c19cdc1cfc6776182fd41b0b20.exodelta) | 73.7% |
| Android · ARM 32-bit | 45.2 MiB | [11.1 MiB](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/ExoMotion-32bit-release-v1.1.6-to-v1.1.7-09770523b18446d813542ef864769f090beb576d42bfbaac1faf5106a8c73f23.exodelta) | 75.3% |
| Android · Intel x86_64 | 47.2 MiB | [12.4 MiB](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/ExoMotion-x86_64-release-v1.1.6-to-v1.1.7-d9e3a09f2884492b0eb65e9049067aad8498b1ff40807a5ae91087ba3f06ffe9.exodelta) | 73.8% |
| Android · Intel x86 | 48.0 MiB | [13.0 MiB](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/ExoMotion-x86-release-v1.1.6-to-v1.1.7-87f4e6035e9acd64e4cab84a0791bcc2f14dffda9f893356594a2536142ec584.exodelta) | 72.9% |
| Windows · x64 | 47.9 MiB | [14.8 MiB](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/Desktop-windows-x64-v1.1.6-to-v1.1.7-fda690537513520881411d16a7ea06f9136006f89476992dcef5f15fb9c675cb.exodelta) | 69.0% |
| Linux · amd64 DEB | 49.5 MiB | [44.0 MiB](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/Desktop-deb-amd64-v1.1.6-to-v1.1.7-9542a1577bba96451660755abddc8821efa061b0b6f342de82d3b9c3ad4cb9f0.exodelta) | 11.0% |
| Linux · i386 DEB | 39.9 MiB | [37.8 MiB](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/Desktop-deb-i386-v1.1.6-to-v1.1.7-1f705dc366b7811668ba9e55dd330aeece92465076f8cc8f1457794d526bb3e6.exodelta) | 5.1% |
| Linux · amd64 standalone | 53.6 MiB | [19.1 MiB](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/Desktop-linux-amd64-v1.1.6-to-v1.1.7-1d2dff06062b8f069a9082b523027eb4d46506b1db31420dd64765dea647367e.exodelta) | 64.3% |
| Linux · i386 standalone | 54.5 MiB | [21.0 MiB](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/Desktop-linux-i386-v1.1.6-to-v1.1.7-f1afb89f7f26643bd25d511efbef0ea0739d375b4039ffcfaf78b5642d8ec08c.exodelta) | 61.5% |

<details>
<summary><strong>Exact delta bytes and SHA-256 checksums</strong></summary>

**Android · ARM 64-bit** · 12,714,689 bytes<br>
`9f8970cc3e41c1c49e31159e1400c787ea9f52229f926f86d338dcc98c2bcda6`

**Android · ARM 32-bit** · 11,682,940 bytes<br>
`7e3057b88a7fae9d69ca0a2649ce4f0a4c7c1389b18494354aebe840209d1b21`

**Android · Intel x86_64** · 12,964,704 bytes<br>
`d80ca13bae17e129632823bab6f438673b3404ee2bf2e71bdc595b90013ffcbe`

**Android · Intel x86** · 13,631,924 bytes<br>
`0b1bd64c1c7507369a086b6e9cff5d7c75a0c84ea2349262ae6bc17a01663668`

**Windows · x64** · 15,559,118 bytes<br>
`125f382496ec906b9d636898192325f7c9c9379e901cff6bb1535069c3167470`

**Linux · amd64 DEB** · 46,153,891 bytes<br>
`ac227b801b36d8d920a03fdda6d82201b995fef5c0a4e4417770c29ea32cf99a`

**Linux · i386 DEB** · 39,672,099 bytes<br>
`54ebd0f6cd0065b1c4f34c398aff826f78743f96dd0dff910f2ad7b3350d4cf0`

**Linux · amd64 standalone** · 20,046,668 bytes<br>
`e09ddcb4702fd260e440213251c5c0a91cc0de0bcbce751bdb8400abea6fc9fa`

**Linux · i386 standalone** · 22,022,787 bytes<br>
`08c7aad88e3591c821f6d545f5f9bf51fe366cfb9853f94ab696b0a3c39f650e`

</details>

Official metadata for this base: [Android delta manifest](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/APK-DELTAS-v1.1.6-to-v1.1.7-release.json) · [Desktop delta manifest](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/DESKTOP-DELTAS-v1.1.6-to-v1.1.7.json).

### v1.1.5 → v1.1.7

| Platform | Full v1.1.7 file | Delta file | Download reduction |
| --- | ---: | ---: | ---: |
| Android · ARM 64-bit | 46.0 MiB | [12.3 MiB](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/ExoMotion-64bit-release-v1.1.5-to-v1.1.7-98223fc67dfe8d7bd46369cbd1f3692d2771ddbd96d7a4ce203ad3e5064062d0.exodelta) | 73.3% |
| Android · ARM 32-bit | 45.2 MiB | [11.2 MiB](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/ExoMotion-32bit-release-v1.1.5-to-v1.1.7-a7a2e34b79a89da9e84e2e84aff07c4fea99da2c81d4d09d6fbd4bda80786c9c.exodelta) | 75.3% |
| Android · Intel x86_64 | 47.2 MiB | [12.6 MiB](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/ExoMotion-x86_64-release-v1.1.5-to-v1.1.7-d5d4de644469ea28d9c838c220fe6e2b22116fbc23b04cf52680e33464ded312.exodelta) | 73.2% |
| Android · Intel x86 | 48.0 MiB | [13.3 MiB](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/ExoMotion-x86-release-v1.1.5-to-v1.1.7-185bc6a872e0ae245efdee6d99d559a0e52454b0a2481bcebefcff101e55b530.exodelta) | 72.4% |
| Windows · x64 | 47.9 MiB | [14.9 MiB](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/Desktop-windows-x64-v1.1.5-to-v1.1.7-b79745690e4eade4d5b8b77d7e0724803afe14eb1dc311ae4c20be9e27e7b30a.exodelta) | 68.8% |
| Linux · amd64 DEB | 49.5 MiB | [43.9 MiB](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/Desktop-deb-amd64-v1.1.5-to-v1.1.7-32dbb349b7cd77084114513fdf0ddd5c81f3ffee84fef1155353bd25fd10be29.exodelta) | 11.2% |
| Linux · i386 DEB | 39.9 MiB | [37.8 MiB](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/Desktop-deb-i386-v1.1.5-to-v1.1.7-22797be2fe0890a320eded91f864239de3250fbded4065940a89ec3fa0f0fc82.exodelta) | 5.2% |
| Linux · amd64 standalone | 53.6 MiB | [19.6 MiB](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/Desktop-linux-amd64-v1.1.5-to-v1.1.7-5ca2dbac103b4b7b433be40b6fa91585f0faa347aaaca4fcdf88e98cb9ec6daa.exodelta) | 63.4% |
| Linux · i386 standalone | 54.5 MiB | [21.3 MiB](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/Desktop-linux-i386-v1.1.5-to-v1.1.7-d2118a84943ce4214ec6b2f9a513b19ac45582dc058a62215b481a27e8e8ca55.exodelta) | 60.9% |

<details>
<summary><strong>Exact delta bytes and SHA-256 checksums</strong></summary>

**Android · ARM 64-bit** · 12,883,861 bytes<br>
`4fcf929d8c052ac2876306d83e2fb43929145193f4f47764a6d25bd5b8ce925a`

**Android · ARM 32-bit** · 11,725,602 bytes<br>
`4b82f82d7fa53c5f86671fbeabb57469ecbfc253482fc8ecbcaafe90328ac513`

**Android · Intel x86_64** · 13,245,058 bytes<br>
`d19faa9e6b3dffae2cbd871890be9a52cf998506392963b69659fe121c4c7597`

**Android · Intel x86** · 13,899,818 bytes<br>
`b5e9aaf4cda407c18d01c2bb179d916109d7de66c07c6f69ead4cfc168155e84`

**Windows · x64** · 15,667,430 bytes<br>
`82f19da11343ff2c1abee407be06b76211d50148b5e8f57eccf64408c4b68fd3`

**Linux · amd64 DEB** · 46,059,810 bytes<br>
`bf094fed2d609e7c1fc73feda8db9b0b5eec4685cb5aee55137deb486986a7a9`

**Linux · i386 DEB** · 39,632,024 bytes<br>
`b43c339dc26d3e73a560913da12783ada5e5ead1fd1ae6758b09caee86b9c795`

**Linux · amd64 standalone** · 20,569,595 bytes<br>
`bd6f0f950c59123f1e1c36fbf67a8b818ccb1588e7162e1542efecb5af8340c1`

**Linux · i386 standalone** · 22,331,335 bytes<br>
`1c79d59ed4f392f559b9c065030c35c2e078152437bb1f22dd7c3cf7c8bb1122`

</details>

Official metadata for this base: [Android delta manifest](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/APK-DELTAS-v1.1.5-to-v1.1.7-release.json) · [Desktop delta manifest](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/DESKTOP-DELTAS-v1.1.5-to-v1.1.7.json).

**Important:** .exodelta files are patches, not APKs, DEBs or executables. Use the native updater or matching release tooling. Never install a patch directly. [Full SHA256SUMS](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.7/SHA256SUMS) and complete packages are in [Downloads](Home.md).

## Before you update

- Export important projects as Project ZIPs and keep backups. Close your editor when preparing to replace a desktop executable.
- Keep downloaded official installers in a separate folder, particularly DEBs. Do not modify those files.
- Use the same operating system, architecture and package identity. No delta converts between Android and desktop, release and debug, or 32-bit and 64-bit packages.
- A smaller **network download** does not mean smaller **installation storage**. You still need space to reconstruct the whole official target, and temporary data may exist during the upgrade.
- A release may have no usable patch. For v1.1.7, both source sets require exact original official bytes; a developer debug build, locally rebuilt portable app, or installed DEB binary cannot substitute for the official base. There is no guaranteed reduction percentage. Changing compressed resources can reduce savings, and DEB archives are already compressed, so they may produce only modest savings. The first upgrade or a skipped version may require the full file.

## Android

1. In a delta-aware version, go to **Home → Settings → Check for updates**, then choose **Update now**.
2. ExoMotion selects its installed ABI (ARMv7, ARM64, x86 or x86_64) and package identity. It uses the SHA-256 of your installed APK to find an exact matching delta. Your phone's preferred ABI is not necessarily the installed ABI.
3. When a smaller compatible patch is available, the progress view shows bytes downloaded, total patch size and the difference from the full APK. The installer is rebuilt locally and checked against the official release digest, package name, version and signing certificate.
4. If the base is unknown, the installation is split, a patch is missing or not useful, or downloading/verifying it fails, the updater shows the **full APK size** and bytes already spent on a failed delta. Choose the full download only if you agree, wait for Wi-Fi, or cancel. No full APK download starts automatically.
5. When verification succeeds, allow installation from ExoMotion if Android requests it and confirm the regular Android installation prompt. Reopen the app afterward. Keep Play Protect enabled. An APK with the wrong package, ABI or signing identity is not an update you should install.

Reserve internal storage for the reconstructed APK, its staging copy and 32 MiB of headroom, plus room for any downloaded patch. As a practical conservative margin use two full APK sizes plus the patch size and 32 MiB. The updater checks available space, and cleans up temporary files after failure, cancellation or completion. Do not uninstall to force an update.

**Android remains in control of installation.** Delta staging is not silent installation or a way to bypass security prompts. Physical handset installation, relaunch and storage-permission behavior can differ by device.

## Windows and Linux

Desktop ExoMotion uses the same verified raw patch format, but stages the complete output into a new folder selected by you. It does not replace the running application or install a package automatically. The current desktop release checks use curl; it must be available on PATH.

| Installation type | Exact base used for a delta | After verification |
| --- | --- | --- |
| Windows x64 portable EXE | Your current official ExoMotion.exe | Close the old app; run or replace it with the staged EXE according to your normal portable-app workflow |
| Linux amd64/i386 standalone | Your current official standalone executable | Close the old app; use the verified new executable in your chosen folder |
| Debian/Ubuntu amd64/i386 DEB at /usr/bin/exomotion | The exact previously downloaded official DEB archive | Install the staged DEB with your normal package manager |

In the desktop update modal, select a download folder where the new official filename does not already exist. For a DEB install, select the old original archive if you still have it, such as in Downloads or your package cache. **An installed binary is not the original downloaded DEB.** apt/dpkg generally does not keep a byte-for-byte archive after installation. If the archive is missing or doesn't match, review and approve the separately offered full DEB download. Do not replace /usr/bin/exomotion by hand or bypass package-manager permissions.

The updater reports actual download bytes and stages only a hash-verified output. If the appropriate delta is absent or verification fails, it offers a separately approved full download with its size. There is no automatic full download fallback. The verified output stays in your selected folder. Use **Open download folder** to locate it, close the editor and perform the normal update. The installed app and project files are not overwritten by staging. Windows and Linux published executables are not claimed to have a publisher signature; keep OS security controls enabled.

### Command-line staging

From a delta-aware build, you can also stage with the native command line. Substitute the real latest release output filename and a new directory. The command does not execute or install the resulting file.

    ExoMotion.exe update-desktop windows-x64 C:/old/ExoMotion.exe C:/new/ExoMotion.exe
    exomotion update-desktop linux-amd64 /path/to/old/exomotion /new/folder/exomotion-linux-amd64
    exomotion update-desktop deb-amd64 /path/to/old.deb /new/folder/exomotion_1.1.7-1_amd64.deb

Supported desktop kinds: windows-x64, linux-amd64, linux-i386, deb-amd64 and deb-i386. Choose the installed build's platform. A command with no exact useful base reports the full-download size instead of downloading it. Rerun with the optional --full argument only after reviewing that size.

The example targets official v1.1.7. For future updates, use the exact current release filename.

## What does the updater verify?

The updater trusts the official ExoMotion GitHub release metadata for the exact asset name, uploaded length and SHA-256. It requires an exact base file and a valid patch header, then streams bounded COPY and LITERAL operations into a temporary output. Invalid offsets, lengths, unknown commands, unexpected trailing bytes or checksum failures are rejected. A successfully staged artifact has the official target byte length and SHA-256. Android additionally checks the package and signing identity and uses the system installer.

SHA-256 verifies integrity against the publisher's release metadata. It does not by itself establish publisher identity, replace operating-system security checks or guarantee that an unsigned desktop binary is safe. Only use [official downloads](Home.md).

## Developer scripts: build and verify deltas

### Generate every supported platform together

After collecting the exact old official release assets and the final new verified assets (including the signed APKs), run the wrapper from the ExoMotion repository root:

    bash scripts/generate-release-deltas.sh v1.1.6 v1.1.7 /verified/old /verified/new

The wrapper builds the Rust generator, generates both Android and desktop patches, and verifies them in the new directory. It does not upload or publish. Use EXOMOTION_DELTA_GENERATOR or EXOMOTION_ANDROID_BUILD_TOOLS only when specifying already installed local release tools. The two release directories must be different.

### Individual generators

The following commands are for release maintainers working in the ExoMotion source repository, not for installing updates. First collect exact checksum-verified old official assets. Build and verify the final target artifacts; for APKs use the original appropriate signing identity. For Linux standalone releases use the actual binaries extracted from the matching verified DEBs. Do not synthesize a base or repack an already published installer.

Build the existing Rust release-side generator:

    cargo build --release -p exomotion-tools --bin exodelta

For Android, run the existing generator against the signed APK directories. This example uses source v1.1.6 and target v1.1.7; replace them with the actual release pair.

    python3 scripts/generate-apk-deltas.py --from-tag v1.1.6 --to-tag v1.1.7 --old-dir /verified/old-apks --new-dir /verified/new-apks --output-dir target/dist
    python3 scripts/check-apk-deltas.py v1.1.7 target/dist

The generator checks ABI, package version, certificate and exact SHA-256; reconstructs the official target independently; and verifies its signing identity again. It uses aapt2 and apksigner from Android SDK build-tools. The optional --variant debug flag is only for source and target debug APKs sharing the same debug signing certificate; debug and release APKs are never interchangeable. The output consists of matching .exodelta files and an APK-DELTAS manifest.

For Windows x64, Linux standalone and DEB packages:

    python3 scripts/desktop-deltas.py generate --old v1.1.6 --new v1.1.7 --old-dir /verified/old --new-dir /verified/new --output target/dist
    python3 scripts/desktop-deltas.py verify --new v1.1.7 --directory target/dist

The desktop generator reconstructs the official target and verifies its SHA-256, architecture, and DEB metadata where applicable. Use repeated --kind options to generate only available pairs. It produces Desktop-*.exodelta assets and DESKTOP-DELTAS manifests. Confirm that standalone binaries came from the correct tagged source release; platform headers alone do not prove version provenance.

The Android generator omits a patch unless it is at least 10% smaller than the official full APK. The desktop generator uses a 1% minimum saving; compressed DEB archives often save less than standalone executables. The manifest records source/target version, size and SHA-256, patch size and SHA-256. The manifest is a release verification aid, not a substitute for published GitHub asset metadata.

For an authorized release, set EXOMOTION_INCLUDE_DELTAS=1 for APK patches and EXOMOTION_INCLUDE_DESKTOP_DELTAS=1 for desktop patches when running scripts/release.sh. Desktop Windows patches require the same verified current EXE in the release, including EXOMOTION_WINDOWS_SHA256. The release script validates patch framing, checksums and corresponding target files before selecting assets. Keep every full installer available. The generators themselves do not sign or publish releases. Use a dry run and review assets before any authorized publication.

Read the [ExoMotion source repository](https://github.com/Exocore-Organization/ExoMotion) for the current implementation and release instructions.

---

← [Installation and updates](install.md)　 ·　 [Choose a full installer](Home.md) →
