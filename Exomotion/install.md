<img src="assets/logo.png" width="38" align="left" alt="ExoMotion">

[**EXOMOTION**](README.md)　 /　 [Guide](README.md#guide)　 /　 [Screenshots](gallery.md)

# Installation and updates

[Choose your download →](README.md#download)

**Current Android identity:** org.exocore.exomotion, version code 28. The permanent replacement signer starts with v1.1.13; older com.exomotion and mismatched certificates require a fresh installation. [Signing transition details](https://github.com/Exocore-Organization/ExoMotion/blob/v1.1.13/docs/android-signing-transition-2027.md).

Before updating or uninstalling, export a **Project ZIP** of any work you want to keep. Uninstalling can erase the app’s local projects.

## Android

1. Check **Settings → About phone** for Android 9 or later. Check the supported app architectures in your device information. The amount of RAM does not tell you which APK to use.
2. Match the architecture below and download the APK from the [official release](README.md#download).
3. Open the APK from **Files → Downloads**. If Android asks for permission, check which browser or file manager is requesting it. Grant **Allow from this source** only to the trusted app you are using for this installation.
4. If you see **App scan recommended**, choose **Scan app**. Keep Play Protect enabled. Stop if the app is blocked or flagged as harmful. If the file checks out and installation is allowed, choose **Install → Open**.
5. Turn off the installation permission afterward. On some phones you can find it under **Settings → Apps → Special app access → Install unknown apps**.

| Supported architecture | Download |
| --- | --- |
| arm64-v8a | Android ARM 64-bit |
| armeabi-v7a only | Android ARM 32-bit |
| x86_64 | Android Intel x86_64 |
| x86 | Android Intel x86 |

The scan prompt varies by phone. Google may receive app details for analysis. Read Google’s guides to [Play Protect](https://support.google.com/googleplay/answer/2812853?hl=en) and [installing from other sources](https://support.google.com/android/answer/9457058?hl=en).

## Windows x64

1. Check **Settings → System → About → System type** for x64 support.
2. Save **ExoMotion.exe** in its own folder. The app is portable and has no setup wizard.
3. This EXE is unsigned. Check the [download and checksum](README.md#download) before opening it. Leave your security protections enabled if Windows blocks the file.
4. Video playback and MP4 or GIF export require [FFmpeg](https://ffmpeg.org/download.html) with the libx264 encoder. Windows must be able to find it on PATH. Reopen ExoMotion after installing FFmpeg.

## Debian and Ubuntu

Use **amd64** on 64-bit Intel or AMD systems and **i386** on 32-bit x86 systems. This release has no ARM Linux package.

1. Open the DEB in your system’s software installer. Check for the **exomotion** package and the version corresponding to the official release you downloaded.
2. Review the dependencies. Your system may need internet access to install FFmpeg, graphics and audio libraries.
3. If the installer reports unmet dependencies, check your distribution version. The v1.1.14 package requires libc6 2.39 or later and libasound2t64. Ubuntu 22.04 or Debian 12 may not satisfy these dependencies. No standalone Linux binary is attached to this release. Avoid forcing replacements for system libraries.
4. Open **ExoMotion** from the app menu.

## Verify your file

In the file properties, look for **Checksums** or **Hash** and select **SHA-256**. You can also use a trusted checksum utility. Compare the entire value with the matching [filename on Home](README.md#download). If it differs, discard the download and get a fresh copy from the official release.

## Update the app

Open **Home → Settings → Check for updates**. Choose Later to finish your work. v1.1.14 retains the v1.1.13 signing baseline, with seven full installers and no published deltas. If updating from an older signing identity or package ID, export your projects first. Android does not allow a differently signed APK to replace an installed app; do not uninstall just to check an APK. For subsequent releases the updater can select a verified compatible patch when one is published; otherwise it requires a full matching installer. See [Incremental updates](delta-updates.md).

| [Desktop ↗](images/desktop/settings.webp) | [Mobile ↗](images/mobile/settings.webp) |
| :---: | :---: |
| [<img src="images/desktop/settings.webp" width="640" alt="Desktop · Settings shows the installed version, update status, appearance and preview budget.">](images/desktop/settings.webp) | [<img src="images/mobile/settings.webp" width="188" alt="Mobile · Settings shows the installed version, update status, appearance and preview budget.">](images/mobile/settings.webp) |

*Settings shows the installed version, update status, appearance and preview budget.*

### Android in-app updates

1. Leave the current app installed and back up important projects. Choose **Update Now** in Settings.
2. Allow notifications if desired. ExoMotion uses the installed ABI, downloads over HTTPS, checks the published SHA-256 digest, verifies package name, newer version code and matching certificate, and stages the installer.
3. Allow installation from ExoMotion only when Android asks. Confirm the system installation prompt yourself. Silent installation is not supported.
4. Reopen ExoMotion after Android replaces the app. The APK staging file is cleaned up after completion. Do not uninstall just to update; if a signing or ABI mismatch is reported, stop.
5. Keep enough internal storage for twice the full APK size plus 32 MiB. Delta-aware builds also need room for the downloaded patch; see the [storage guidance](delta-updates.md#android).

The v1.1.14 seven full packages and release metadata were verified. All seven release build jobs passed, and all four signed APKs share the authorized certificate; physical handset installation, relaunch and persistent storage permission flows still require device testing. If manual installation is needed, use the same installed ABI from the [latest stable release](Home.md).

---

← [Home](README.md)　 ·　 [Your first animation](simula.md) →
