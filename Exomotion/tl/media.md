[English](../media.md) · **Tagalog**

<img src="../assets/logo.png" width="38" align="left" alt="ExoMotion">

[**EXOMOTION**](README.md)　 /　 [Mga gabay](README.md#guide)　 /　 [Mga larawan](gallery.md)

# Media at tunog

Sa **Tala**, walang tunog ang sample. Subukang magdagdag ng maikling recording ng sarili mong palakpak para matutunan ang timing. Ang **Bilang.mp3** sa mga larawan ay hiwalay na tunog na ginamit sa demo.

## Larawan, video o GIF


| [Desktop ↗](../images/desktop/add-media.webp) | [Mobile ↗](../images/mobile/add-media.webp) |
| :---: | :---: |
| [<img src="../images/desktop/add-media.webp" width="640" alt="desktop · Ilagay muna ang playhead sa frame kung saan dapat lumabas ang larawan">](../images/desktop/add-media.webp) | [<img src="../images/mobile/add-media.webp" width="188" alt="mobile layout · Ilagay muna ang playhead sa frame kung saan dapat lumabas ang larawan">](../images/mobile/add-media.webp) |

*Ilagay muna ang playhead sa frame kung saan dapat lumabas ang larawan.*


1. Piliin ang **+ Add → Media → Files**. Sa phone, **+** ang makikita mo. Piliin ang file sa device. Gamitin ang **View All** para sa mga file na available na sa session.
2. Piliin ang bagong layer. I-drag ang mga handle sa canvas para baguhin ang laki. Sa **Move & Transform**, gamitin ang pad para ilipat ito.
3. Paikliin sa timeline gamit ang mga dulo ng clip. Para sa animated GIF, pahabain ang kanang dulo lampas sa isang ikot. I-play sa may dugtungan para makita kung tuloy ang pag-ulit.

Para sa video, magandang unang subukan ang **MP4 na H.264**. Kung ayaw mag-import, subukan ang isang maikling file na mas maliit sa 20 MiB. Kapag decoded audio memory ang error, paikliin ang recording kahit maliit ang laki ng MP3.

## Music o boses


| [Desktop ↗](../images/desktop/add-audio.webp) | [Mobile ↗](../images/mobile/add-audio.webp) |
| :---: | :---: |
| [<img src="../images/desktop/add-audio.webp" width="640" alt="desktop · Sa Audio, piliin ang Files para sa sarili mong recording">](../images/desktop/add-audio.webp) | [<img src="../images/mobile/add-audio.webp" width="188" alt="mobile layout · Sa Audio, piliin ang Files para sa sarili mong recording">](../images/mobile/add-audio.webp) |

*Sa Audio, piliin ang Files para sa sarili mong recording.*


- **Hiwalay na recording.** Pumunta sa simula, piliin ang **Audio → Files**, tapos pumili ng MP3 o M4A na may AAC.
- **Tunog mula sa video.** Piliin ang video layer at buksan ang **⋯ → Extract Audio**. Kapag may compatible na AAC track, lalabas ang kasabay na audio row at magiging muted ang tunog ng video. Kung walang audio stream ang video, gumamit ng hiwalay na recording.
- **Tugma sa beat.** I-play at i-tap ang oras sa bawat palakpak. Ihinto, hanapin ang tuktok ng waveform at ilapit ang simula ng susunod na clip sa marker. [Paano mag-snap](timeline.md).

## Unti-unting palakasin o pahinain


| [Desktop ↗](../images/desktop/audio.webp) | [Mobile ↗](../images/mobile/audio.webp) |
| :---: | :---: |
| [<img src="../images/desktop/audio.webp" width="640" alt="desktop · Ang speaker ang magbubukas ng Audio Volume. Gamitin ang Mute para ikumpara ang mix">](../images/desktop/audio.webp) | [<img src="../images/mobile/audio.webp" width="188" alt="mobile layout · Ang speaker ang magbubukas ng Audio Volume. Gamitin ang Mute para ikumpara ang mix">](../images/mobile/audio.webp) |

*Ang speaker ang magbubukas ng Audio Volume. Gamitin ang Mute para ikumpara ang mix.*


1. Sa unang frame ng audio, gawing **0%** ang volume at maglagay ng diamond.
2. Lumipat ng **15 frames**. Itaas sa **80%** at tingnan kung lumitaw ang pangalawang diamond. Sa 30 fps, kalahating segundo ang fade.
3. Para sa fade out, maglagay muna ng key sa dating lakas bago matapos ang clip, saka ibaba sa 0% sa huling maririnig na frame.
4. Kapag may boses at music, pakinggan nang sabay. Kung natatakpan ang salita, hinaan ang music sa bahaging iyon gamit ang dalawang key bago at dalawa pagkaraan ng linya.

## Baguhin ang bilis


| [Desktop ↗](../images/desktop/speed.webp) | [Mobile ↗](../images/mobile/speed.webp) |
| :---: | :---: |
| [<img src="../images/desktop/speed.webp" width="640" alt="desktop · Sa Time Remapping, 1.00x ang orihinal na takbo">](../images/desktop/speed.webp) | [<img src="../images/mobile/speed.webp" width="188" alt="mobile layout · Sa Time Remapping, 1.00x ang orihinal na takbo">](../images/mobile/speed.webp) |

*Sa Time Remapping, 1.00x ang orihinal na takbo.*


Buksan ang speedometer ng clip. Subukan ang **0.50x** para sa mabagal at **2.00x** para sa mabilis. I-play mula bago magsimula ang clip hanggang sa kasunod na cut. Itapat ulit ang huling beat kung kailangan. Gamitin ang **Reset 1.00x** para ibalik ang bilis. Kung may mga speed key, buksan ang [curve](animation.md) sa pagitan ng dalawang key.

---

[← Home at Projects](projects.md)　 ·　 [Home](README.md)　 ·　 [Text, drawing at kulay →](drawing.md)
