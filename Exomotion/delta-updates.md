<img src="assets/logo.png" width="38" align="left" alt="ExoMotion">

[**EXOMOTION**](README.md)　 /　 [Downloads](Home.md)　 /　 [Installation](install.md)

# Incremental (delta) updates

A delta contains the changed bytes between two exact releases. Instead of downloading the entire new app, a compatible ExoMotion updater can download a smaller patch and reconstruct the **complete official target file** locally. It checks the downloaded patch and reconstructed file before handing the result to your normal installer. This is not a hot-reload system, runtime recompilation or an in-place modification of the running editor.

The delta-aware updater was introduced in v1.1.4 and continues in [official ExoMotion v1.1.6](https://github.com/Exocore-Organization/ExoMotion/releases/tag/v1.1.6). A matching v1.1.5 installed APK, portable executable or original DEB can use its exact published delta. If you have another version or a modified/missing base, choose the full v1.1.6 installer after reviewing the offered size.

## Published v1.1.6 patch sizes

The nine published deltas from v1.1.5 to v1.1.6 are verified against official uploaded asset metadata and the matching release manifests. Figures use MiB (1 MiB = 1,048,576 bytes); percentages use exact file sizes. They do not guarantee savings in later releases.

| Platform | Full v1.1.6 file | Delta file | Download reduction |
| --- | ---: | ---: | ---: |
| Android · ARM 64-bit | 46.0 MiB | [12.3 MiB](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.6/ExoMotion-64bit-release-v1.1.5-to-v1.1.6-98223fc67dfe8d7bd46369cbd1f3692d2771ddbd96d7a4ce203ad3e5064062d0.exodelta) | 73.3% |
| Android · ARM 32-bit | 45.2 MiB | [11.2 MiB](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.6/ExoMotion-32bit-release-v1.1.5-to-v1.1.6-a7a2e34b79a89da9e84e2e84aff07c4fea99da2c81d4d09d6fbd4bda80786c9c.exodelta) | 75.3% |
| Android · Intel x86_64 | 47.2 MiB | [12.5 MiB](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.6/ExoMotion-x86_64-release-v1.1.5-to-v1.1.6-d5d4de644469ea28d9c838c220fe6e2b22116fbc23b04cf52680e33464ded312.exodelta) | 73.5% |
| Android · Intel x86 | 48.0 MiB | [13.2 MiB](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.6/ExoMotion-x86-release-v1.1.5-to-v1.1.6-185bc6a872e0ae245efdee6d99d559a0e52454b0a2481bcebefcff101e55b530.exodelta) | 72.4% |
| Windows · x64 | 47.9 MiB | [14.9 MiB](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.6/Desktop-windows-x64-v1.1.5-to-v1.1.6-b79745690e4eade4d5b8b77d7e0724803afe14eb1dc311ae4c20be9e27e7b30a.exodelta) | 68.9% |
| Linux · amd64 DEB | 49.4 MiB | [44.6 MiB](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.6/Desktop-deb-amd64-v1.1.5-to-v1.1.6-32dbb349b7cd77084114513fdf0ddd5c81f3ffee84fef1155353bd25fd10be29.exodelta) | 9.8% |
| Linux · i386 DEB | 39.9 MiB | [37.2 MiB](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.6/Desktop-deb-i386-v1.1.5-to-v1.1.6-22797be2fe0890a320eded91f864239de3250fbded4065940a89ec3fa0f0fc82.exodelta) | 6.7% |
| Linux · amd64 standalone | 53.5 MiB | [19.5 MiB](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.6/Desktop-linux-amd64-v1.1.5-to-v1.1.6-5ca2dbac103b4b7b433be40b6fa91585f0faa347aaaca4fcdf88e98cb9ec6daa.exodelta) | 63.5% |
| Linux · i386 standalone | 54.4 MiB | [21.2 MiB](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.6/Desktop-linux-i386-v1.1.5-to-v1.1.6-d2118a84943ce4214ec6b2f9a513b19ac45582dc058a62215b481a27e8e8ca55.exodelta) | 61.0% |

**Important:** .exodelta files are patches, not APKs, DEBs or runnable executables. Use the verified native updater or matching release tooling. Never install a patch directly. Full packages are listed in [Downloads](Home.md).

<details>
<summary><strong>Exact delta bytes and SHA-256 checksums</strong></summary>

**Android · ARM 64-bit** · 12,869,001 bytes<br>
`4ce172c1060ee5fe1dc11b22f4f52698c14c701fe256ab12e084fe62c41929fd`

**Android · ARM 32-bit** · 11,708,429 bytes<br>
`4f45325be8ae64585e6a685d5da60b0e67902f00bf93ae6b33cccdb86775455b`

**Android · Intel x86_64** · 13,120,622 bytes<br>
`eb98ce478b0b21aac5bb991c8b4e3370a016fa053b0a6cfdc4d76ae0c7b00ce7`

**Android · Intel x86** · 13,867,049 bytes<br>
`ba217d7ceb90aea4cd43a929f36fb513733005844908150b871c3aa5a27471a0`

**Windows · x64** · 15,612,034 bytes<br>
`5bc3589a4f214dadf5731e6d3718a97fb0d83d2149fe2ec62bec52d7d19e420a`

**Linux · amd64 DEB** · 46,742,974 bytes<br>
`e7b633ed73d2228f30dd62f3a5e3148c15755cee7f89e66bf935fd13b682f3b5`

**Linux · i386 DEB** · 38,994,840 bytes<br>
`19a5ada7d0ce247cd2ff546559971cc3a9036d980b0cfa011d70996158e09315`

**Linux · amd64 standalone** · 20,495,514 bytes<br>
`abc58849bc9f1e0129913bcef8e4dd5c69c6a0ab5648dc636b1fadfc9856fbfe`

**Linux · i386 standalone** · 22,259,832 bytes<br>
`7f6f69d3cbfb3b1e042bbdade1bf7aee0db389cba1c850a372a64ff21cc70363`

</details>

Official metadata: [Android delta manifest](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.6/APK-DELTAS-v1.1.5-to-v1.1.6-release.json) · [Desktop delta manifest](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.6/DESKTOP-DELTAS-v1.1.5-to-v1.1.6.json) · [Full SHA256SUMS](https://github.com/Exocore-Organization/ExoMotion/releases/download/v1.1.6/SHA256SUMS).

## Before you update

- Export important projects as Project ZIPs and keep backups. Close your editor when preparing to replace a desktop executable.
- Keep downloaded official installers in a separate folder, particularly DEBs. Do not modify those files.
- Use the same operating system, architecture and package identity. No delta converts between Android and desktop, release and debug, or 32-bit and 64-bit packages.
- A smaller **network download** does not mean smaller **installation storage**. You still need space to reconstruct the whole official target, and temporary data may exist during the upgrade.
- A release may have no usable patch. There is no guaranteed reduction percentage. Changing compressed resources can reduce savings, and DEB archives are already compressed, so they may produce only modest savings. The first upgrade or a skipped version may require the full file.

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
    exomotion update-desktop deb-amd64 /path/to/old.deb /new/folder/exomotion_1.1.6-1_amd64.deb

Supported desktop kinds: windows-x64, linux-amd64, linux-i386, deb-amd64 and deb-i386. Choose the installed build's platform. A command with no exact useful base reports the full-download size instead of downloading it. Rerun with the optional --full argument only after reviewing that size.

The example targets official v1.1.6. For future updates, use the exact current release filename.

## What does the updater verify?

The updater trusts the official ExoMotion GitHub release metadata for the exact asset name, uploaded length and SHA-256. It requires an exact base file and a valid patch header, then streams bounded COPY and LITERAL operations into a temporary output. Invalid offsets, lengths, unknown commands, unexpected trailing bytes or checksum failures are rejected. A successfully staged artifact has the official target byte length and SHA-256. Android additionally checks the package and signing identity and uses the system installer.

SHA-256 verifies integrity against the publisher's release metadata. It does not by itself establish publisher identity, replace operating-system security checks or guarantee that an unsigned desktop binary is safe. Only use [official downloads](Home.md).

## Developer scripts: build and verify deltas

### Generate every supported platform together

After collecting the exact old official release assets and the final new verified assets (including the signed APKs), run the wrapper from the ExoMotion repository root:

    bash scripts/generate-release-deltas.sh v1.1.5 v1.1.6 /verified/old /verified/new

The wrapper builds the Rust generator, generates both Android and desktop patches, and verifies them in the new directory. It does not upload or publish. Use EXOMOTION_DELTA_GENERATOR or EXOMOTION_ANDROID_BUILD_TOOLS only when specifying already installed local release tools. The two release directories must be different.

### Individual generators

The following commands are for release maintainers working in the ExoMotion source repository, not for installing updates. First collect exact checksum-verified old official assets. Build and verify the final target artifacts; for APKs use the original appropriate signing identity. For Linux standalone releases use the actual binaries extracted from the matching verified DEBs. Do not synthesize a base or repack an already published installer.

Build the existing Rust release-side generator:

    cargo build --release -p exomotion-tools --bin exodelta

For Android, run the existing generator against the signed APK directories. This example uses source v1.1.5 and target v1.1.6; replace them with the actual release pair.

    python3 scripts/generate-apk-deltas.py --from-tag v1.1.5 --to-tag v1.1.6 --old-dir /verified/old-apks --new-dir /verified/new-apks --output-dir target/dist
    python3 scripts/check-apk-deltas.py v1.1.6 target/dist

The generator checks ABI, package version, certificate and exact SHA-256; reconstructs the official target independently; and verifies its signing identity again. It uses aapt2 and apksigner from Android SDK build-tools. The optional --variant debug flag is only for source and target debug APKs sharing the same debug signing certificate; debug and release APKs are never interchangeable. The output consists of matching .exodelta files and an APK-DELTAS manifest.

For Windows x64, Linux standalone and DEB packages:

    python3 scripts/desktop-deltas.py generate --old v1.1.5 --new v1.1.6 --old-dir /verified/old --new-dir /verified/new --output target/dist
    python3 scripts/desktop-deltas.py verify --new v1.1.6 --directory target/dist

The desktop generator reconstructs the official target and verifies its SHA-256, architecture, and DEB metadata where applicable. Use repeated --kind options to generate only available pairs. It produces Desktop-*.exodelta assets and DESKTOP-DELTAS manifests. Confirm that standalone binaries came from the correct tagged source release; platform headers alone do not prove version provenance.

The Android generator omits a patch unless it is at least 10% smaller than the official full APK. The desktop generator uses a 1% minimum saving; compressed DEB archives often save less than standalone executables. The manifest records source/target version, size and SHA-256, patch size and SHA-256. The manifest is a release verification aid, not a substitute for published GitHub asset metadata.

For an authorized release, set EXOMOTION_INCLUDE_DELTAS=1 for APK patches and EXOMOTION_INCLUDE_DESKTOP_DELTAS=1 for desktop patches when running scripts/release.sh. Desktop Windows patches require the same verified current EXE in the release, including EXOMOTION_WINDOWS_SHA256. The release script validates patch framing, checksums and corresponding target files before selecting assets. Keep every full installer available. The generators themselves do not sign or publish releases. Use a dry run and review assets before any authorized publication.

Read the [ExoMotion source repository](https://github.com/Exocore-Organization/ExoMotion) for the current implementation and release instructions.

---

← [Installation and updates](install.md)　 ·　 [Choose a full installer](Home.md) →
