[English](../install.md) · **Tagalog**

<img src="../assets/logo.png" width="38" align="left" alt="ExoMotion">

[**EXOMOTION**](README.md)　 /　 [Mga gabay](README.md#guide)　 /　 [Mga larawan](gallery.md)

# Pag-install at pag-update

[**Piliin ang installer sa Home →**](README.md#download)

Kung mag-a-update ka, gumawa muna ng **Project ZIP** ng mahalagang edits. Kapag in-uninstall ang app, puwedeng mawala ang mga project na nasa local storage nito.

## Android

1. Kailangan ang **Android 9 o mas bago**. Tingnan ang **Settings → About phone**. Para sa architecture, tingnan ang supported apps o ABI sa device information ng manufacturer. Puwedeng 64-bit ang chip pero 32-bit ang Android na naka-install.
2. Itugma ang nakasulat sa device sa talahanayan. Huwag mag-base sa dami ng RAM.
3. I-download ang APK mula sa [official release](README.md#download). Sa **Files → Downloads**, i-tap ang APK. Kung humingi ng pahintulot ang Android, tingnan kung anong app ang nagbubukas ng file. Ibigay lang ang **Allow from this source** sa pinagkakatiwalaan mong file manager o browser para sa pag-install na ito.
4. Kapag may **App scan recommended**, piliin ang **Scan app** at hintayin ang resulta. Kung may babalang harmful o blocked, huminto. Panatilihing naka-on ang Play Protect. Kung pinapayagan ang pag-install at tama ang file, piliin ang **Install → Open**.
5. Ibalik sa off ang pahintulot sa pag-install mula sa source na iyon kapag tapos na. Sa ilang phone, nasa **Settings → Apps → Special app access → Install unknown apps** ito.

| Nakalagay sa device | Piliin |
| --- | --- |
| arm64-v8a | Android ARM 64-bit |
| armeabi-v7a lang | Android ARM 32-bit |
| x86_64 | Android Intel x86_64 |
| x86 | Android Intel x86 |

Hindi lahat ng phone ay magpapakita ng scan prompt. Maaaring magpadala ang Google ng detalye ng app para masuri ito. Basahin ang [gabay ng Google sa Play Protect](https://support.google.com/googleplay/answer/2812853?hl=en) at [pag-install mula sa ibang source](https://support.google.com/android/answer/9457058?hl=en). Sa GitHub galing ang v1.1.0. Wala pang petsa ang planong Play Store release.

## Windows x64

1. Sa **Settings → System → About**, tingnan ang **System type**. Para sa x64 ang EXE.
2. Ilagay ang **ExoMotion.exe** sa sariling folder. Portable ito. Walang setup wizard.
3. Walang publisher signature ang EXE. I-check ang mismong download at [file hash](README.md#download) bago buksan. Kung hinaharang ng security settings, huwag i-disable ang proteksiyon.
4. Para sa playback ng video at pag-export ng MP4 o GIF, kailangan ng [FFmpeg](https://ffmpeg.org/download.html) na may H.264 encoding gamit ang libx264. Kailangang mahanap ito ng Windows sa PATH. Kapag naka-install na, isara at buksan muli ang ExoMotion.

## Debian at Ubuntu

Piliin ang **amd64** para sa x86-64 na Intel o AMD at **i386** para sa 32-bit x86. Walang ARM Linux package sa release na ito.

1. Buksan ang DEB sa software installer ng system. Tingnan ang package name na **exomotion** at version **1.1.0-1**.
2. Basahin ang listahan ng kailangan ng system bago mag-install. Kasama rito ang FFmpeg, audio at graphics libraries. Kailangan ng internet kung may kukunin pang dependencies.
3. Kapag may **unmet dependencies**, i-check ang bersiyon ng distro. Kailangan ng package ang libc6 2.39 o mas bago at libasound2t64. Huwag piliting palitan ang system libraries para lang makapag-install.
4. Buksan ang **ExoMotion** sa app menu. Ang mga DEB na ito ay walang sariling publisher signature.

## Siguraduhing tama ang kopya

Habang nasa file manager, kung may **Checksums** o **Hash** sa properties, piliin ang **SHA-256**. Puwede ring gumamit ng pinagkakatiwalaang checksum app. Ihambing ang 64 na character sa eksaktong filename sa [Home](README.md#download). Kapag hindi tugma, huwag buksan. I-download muli mula sa official release.

## Pag-update

Sa Home, buksan ang **Settings → Check for updates**. Makikita ang kasalukuyang bersiyon sa ilalim ng logo. Piliin ang **Later** kung may ginagawa ka pa. Ang **Update now** ay magdadala sa release para mapili mo ang tamang file.


| [Desktop ↗](../images/desktop/settings.webp) | [Mobile ↗](../images/mobile/settings.webp) |
| :---: | :---: |
| [<img src="../images/desktop/settings.webp" width="640" alt="Sa Settings makikita ang version, update status, theme at preview budget. sa desktop">](../images/desktop/settings.webp) | [<img src="../images/mobile/settings.webp" width="188" alt="Sa Settings makikita ang version, update status, theme at preview budget. sa mobile layout">](../images/mobile/settings.webp) |

*Sa Settings makikita ang version, update status, theme at preview budget.*


Sa Android, i-install ang bagong signed APK sa ibabaw ng dating app. Kung may **App not installed**, i-check ang architecture, free space at signing identity. Huwag burahin ang lumang app bago mo ma-backup ang projects.

---

[← Home](README.md)　 ·　 [Home](README.md)　 ·　 [Unang animation →](simula.md)
