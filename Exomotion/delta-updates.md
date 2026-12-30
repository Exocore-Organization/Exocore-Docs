<img src="assets/logo.png" width="38" align="left" alt="ExoMotion">

[**EXOMOTION**](README.md)　 /　 [Downloads](Home.md)　 /　 [Installation](install.md)

# Incremental (delta) updates

A delta contains the changed bytes between two exact releases. Instead of downloading the entire new app, a compatible ExoMotion updater can download a smaller patch and reconstruct the **complete official target file** locally. It checks the downloaded patch and reconstructed file before handing the result to your normal installer. This is not a hot-reload system, runtime recompilation or an in-place modification of the running editor.

The delta-aware updater is included in the [official ExoMotion v1.1.4 release](https://github.com/Exocore-Organization/ExoMotion/releases/tag/v1.1.4). If you have v1.1.3 or earlier, the first upgrade to v1.1.4 still requires a full installer: the older app cannot auto-apply these patches. A later delta-aware app can use a patch only when the release includes a useful match for its exact source version, file SHA-256 and platform.

## Published v1.1.4 patch sizes

The release contains nine official patches from v1.1.3 to v1.1.4. These measurements compare exact uploaded file sizes from the published GitHub release. They show real savings for the matching artifacts, not a promise of the same savings for later updates.

| Platform | Full v1.1.4 file | Delta file | Download reduction |
| --- | ---: | ---: | ---: |
| Android · ARM 64-bit | 44.7 MiB | 10.8 MiB | 75.9% |
| Android · ARM 32-bit | 44.2 MiB | 9.9 MiB | 77.6% |
| Android · Intel x86_64 | 45.8 MiB | 11.0 MiB | 76.0% |
| Android · Intel x86 | 46.7 MiB | 11.8 MiB | 74.7% |
| Windows · x64 | 45.2 MiB | 12.5 MiB | 72.3% |
| Linux · amd64 DEB | 48.2 MiB | 43.1 MiB | 10.6% |
| Linux · i386 DEB | 39.0 MiB | 37.0 MiB | 5.1% |
| Linux · amd64 standalone | 50.2 MiB | 16.3 MiB | 67.4% |
| Linux · i386 standalone | 51.2 MiB | 18.1 MiB | 64.6% |

**Important:** v1.1.3 itself cannot use the new automatic delta flow. Download the full matching v1.1.4 installer from [Downloads](Home.md). The published v1.1.3 → v1.1.4 patch assets are available for release verification and compatible tooling; they are not APKs, DEBs or executables to open directly. Read the [official release assets](https://github.com/Exocore-Organization/ExoMotion/releases/tag/v1.1.4) for the matching manifests and exact metadata. Future incremental updates require a matching exact source/target patch.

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
    exomotion update-desktop deb-amd64 /path/to/old.deb /new/folder/exomotion_1.1.5-1_amd64.deb

Supported desktop kinds: windows-x64, linux-amd64, linux-i386, deb-amd64 and deb-i386. Choose the installed build's platform. A command with no exact useful base reports the full-download size instead of downloading it. Rerun with the optional --full argument only after reviewing that size.

The version 1.1.5 above is a filename example, not a release announcement.

## What does the updater verify?

The updater trusts the official ExoMotion GitHub release metadata for the exact asset name, uploaded length and SHA-256. It requires an exact base file and a valid patch header, then streams bounded COPY and LITERAL operations into a temporary output. Invalid offsets, lengths, unknown commands, unexpected trailing bytes or checksum failures are rejected. A successfully staged artifact has the official target byte length and SHA-256. Android additionally checks the package and signing identity and uses the system installer.

SHA-256 verifies integrity against the publisher's release metadata. It does not by itself establish publisher identity, replace operating-system security checks or guarantee that an unsigned desktop binary is safe. Only use [official downloads](Home.md).

## Developer scripts: build and verify deltas

### Generate every supported platform together

After collecting the exact old official release assets and the final new verified assets (including the signed APKs), run the wrapper from the ExoMotion repository root:

    bash scripts/generate-release-deltas.sh v1.1.3 v1.1.4 /verified/old /verified/new

The wrapper builds the Rust generator, generates both Android and desktop patches, and verifies them in the new directory. It does not upload or publish. Use EXOMOTION_DELTA_GENERATOR or EXOMOTION_ANDROID_BUILD_TOOLS only when specifying already installed local release tools. The two release directories must be different.

### Individual generators

The following commands are for release maintainers working in the ExoMotion source repository, not for installing updates. First collect exact checksum-verified old official assets. Build and verify the final target artifacts; for APKs use the original appropriate signing identity. For Linux standalone releases use the actual binaries extracted from the matching verified DEBs. Do not synthesize a base or repack an already published installer.

Build the existing Rust release-side generator:

    cargo build --release -p exomotion-tools --bin exodelta

For Android, run the existing generator against the signed APK directories. This example uses source v1.1.3 and target v1.1.4; replace them with the actual release pair.

    python3 scripts/generate-apk-deltas.py --from-tag v1.1.3 --to-tag v1.1.4 --old-dir /verified/old-apks --new-dir /verified/new-apks --output-dir target/dist
    python3 scripts/check-apk-deltas.py v1.1.4 target/dist

The generator checks ABI, package version, certificate and exact SHA-256; reconstructs the official target independently; and verifies its signing identity again. It uses aapt2 and apksigner from Android SDK build-tools. The optional --variant debug flag is only for source and target debug APKs sharing the same debug signing certificate; debug and release APKs are never interchangeable. The output consists of matching .exodelta files and an APK-DELTAS manifest.

For Windows x64, Linux standalone and DEB packages:

    python3 scripts/desktop-deltas.py generate --old v1.1.3 --new v1.1.4 --old-dir /verified/old --new-dir /verified/new --output target/dist
    python3 scripts/desktop-deltas.py verify --new v1.1.4 --directory target/dist

The desktop generator reconstructs the official target and verifies its SHA-256, architecture, and DEB metadata where applicable. Use repeated --kind options to generate only available pairs. It produces Desktop-*.exodelta assets and DESKTOP-DELTAS manifests. Confirm that standalone binaries came from the correct tagged source release; platform headers alone do not prove version provenance.

The Android generator omits a patch unless it is at least 10% smaller than the official full APK. The desktop generator uses a 1% minimum saving; compressed DEB archives often save less than standalone executables. The manifest records source/target version, size and SHA-256, patch size and SHA-256. The manifest is a release verification aid, not a substitute for published GitHub asset metadata.

For an authorized release, set EXOMOTION_INCLUDE_DELTAS=1 for APK patches and EXOMOTION_INCLUDE_DESKTOP_DELTAS=1 for desktop patches when running scripts/release.sh. Desktop Windows patches require the same verified current EXE in the release, including EXOMOTION_WINDOWS_SHA256. The release script validates patch framing, checksums and corresponding target files before selecting assets. Keep every full installer available. The generators themselves do not sign or publish releases. Use a dry run and review assets before any authorized publication.

Read the [ExoMotion source repository](https://github.com/Exocore-Organization/ExoMotion) for the current implementation and release instructions.

---

← [Installation and updates](install.md)　 ·　 [Choose a full installer](Home.md) →
