[English](../flight.md) · **Tagalog**

<img src="../assets/logo.png" width="38" align="left" alt="ExoMotion">

[**EXOMOTION**](README.md)　 /　 [Mga gabay](README.md#guide)　 /　 [Mga larawan](gallery.md)

# 3D animation at camera

[**Panoorin ang Kaway · MP4**](../assets/Kaway.mp4)　 /　 [**Kunin ang Kaway · editable ZIP**](../assets/Kaway.zip)

Dalawang segundo ang Kaway. Sa unang segundo, itataas ng figure ang braso at ibababa ulit. Sa ikalawa, nakahinto ito para may puwang kang magdagdag ng sariling galaw. Nasa frame 12 ang playhead ng sample. Bumalik sa simula bago mag-play.

## Unang galaw

1. Sa bagong project, piliin ang **+ → 3D → 3D Character**. Sa sample, piliin ang **Character 1 → Edit 3D scene**. Nasa Rotation din ang button na ito.
2. Piliin ang **Arm L** at buksan ang **Rotate**. Sa frame 0, gawing 0° ang Z. I-tap ang diamond kung wala pang key.
3. Sa frame 12, piliin ang Z, pindutin ang **Type**, ilagay ang **90** at **Apply**. Sa frame 24, gawing **0**. Pagkatapos ng unang key, gumagawa ng key ang pagbabago ng transform sa ibang frame.
4. I-play. Dapat braso lang ang tumaas. Kapag buong katawan ang umikot, pindutin ang Undo at tingnan kung Body ang nakapili.


| [Desktop ↗](../images/desktop/numeric.webp) | [Mobile ↗](../images/mobile/numeric.webp) |
| :---: | :---: |
| [<img src="../images/desktop/numeric.webp" width="640" alt="desktop · I-tap ulit ang naka-highlight na numero o piliin ang Type para sa eksaktong anggulo">](../images/desktop/numeric.webp) | [<img src="../images/mobile/numeric.webp" width="188" alt="mobile layout · I-tap ulit ang naka-highlight na numero o piliin ang Type para sa eksaktong anggulo">](../images/mobile/numeric.webp) |

*I-tap ulit ang naka-highlight na numero o piliin ang Type para sa eksaktong anggulo.*



| [Desktop ↗](../images/desktop/pose.webp) | [Mobile ↗](../images/mobile/pose.webp) |
| :---: | :---: |
| [<img src="../images/desktop/pose.webp" width="640" alt="desktop · Sa frame 12, pahalang ang Arm L. Tatlong diamond ang hinahanap sa row nito">](../images/desktop/pose.webp) | [<img src="../images/mobile/pose.webp" width="188" alt="mobile layout · Sa frame 12, pahalang ang Arm L. Tatlong diamond ang hinahanap sa row nito">](../images/mobile/pose.webp) |

*Sa frame 12, pahalang ang Arm L. Tatlong diamond ang hinahanap sa row nito.*


Para sa maliliit na pagbabago, gamitin ang **− / +** katabi ng swipe pad. Isang pindot ang 1° sa Rotate, 0.001 sa Move at 0.01 sa Scale. Sa Move, piliin ang **XY** para dalawang direksiyon ang pad. Tapikin ang X, Y o Z kung gusto mong isang axis lang.

## Timing, beat at motion graph

Sa 3D timeline, zero ang simula ng clip. I-tap ang pangalan para pumili nang hindi lumilipat ng oras. I-drag ang ruler para maghanap ng pose o ang timecode para paisa-isang frame. Ang **− / +** sa ruler ang nagpapaluwag ng oras. I-pinch ang timeline para mag-zoom.

- I-tap ang oras o bookmark para maglagay o mag-alis ng marka. Kapag may beat, tatalon ang mga arrow sa susunod o nakaraang beat. Kapag wala, paisa-isang frame ang hakbang.
- I-swipe pataas o pababa ang mga row para sa ibang part. Sa **All**, piliin ang **Animated tracks**, **Selected track** o **Expand timeline**. Gamitin ang **Restore timeline** para bumalik.
- I-drag pahalang ang diamond papunta sa libreng frame. Sa imported animation, ang asul na guhit ay pagbabago ng pose at lila ang sa camera. Ang mga diamond ang puwede mong ilipat.


| [Desktop ↗](../images/desktop/studio-graph.webp) | [Mobile ↗](../images/mobile/studio-graph.webp) |
| :---: | :---: |
| [<img src="../images/desktop/studio-graph.webp" width="640" alt="desktop · Sa Graph ng Arm L, ang S curve ang nagpapalambot sa simula at dulo ng pagtaas">](../images/desktop/studio-graph.webp) | [<img src="../images/mobile/studio-graph.webp" width="188" alt="mobile layout · Sa Graph ng Arm L, ang S curve ang nagpapalambot sa simula at dulo ng pagtaas">](../images/mobile/studio-graph.webp) |

*Sa Graph ng Arm L, ang S curve ang nagpapalambot sa simula at dulo ng pagtaas.*


Piliin ang unang diamond at buksan ang **Graph** o icon ng curve. Baguhin ang dalawang puting hawakan o piliin ang S na preset. Mula sa napiling key hanggang sa susunod ang apektado. Sa **⋯ → Hold**, biglang lilipat sa susunod na pose. Bumalik sa **Tracks** para baguhin naman ang pagbaba.

## Group para sa magkakasabay na part


| [Desktop ↗](../images/desktop/group-parts.webp) | [Mobile ↗](../images/mobile/group-parts.webp) |
| :---: | :---: |
| [<img src="../images/desktop/group-parts.webp" width="640" alt="desktop · I-hold ang Arm L nang kalahating segundo at piliin din ang Arm R">](../images/desktop/group-parts.webp) | [<img src="../images/mobile/group-parts.webp" width="188" alt="mobile layout · I-hold ang Arm L nang kalahating segundo at piliin din ang Arm R">](../images/mobile/group-parts.webp) |

*I-hold ang Arm L nang kalahating segundo at piliin din ang Arm R.*


Maaari ring gamitin ang **Tools → Select parts**. Dapat pareho ang parent ng dalawang part. Piliin ang **Group**. Mananatiling hiwalay ang camera.


| [Desktop ↗](../images/desktop/group-3d.webp) | [Mobile ↗](../images/mobile/group-3d.webp) |
| :---: | :---: |
| [<img src="../images/desktop/group-3d.webp" width="640" alt="desktop · Kapag napili ang bagong group, nasa tabi ng Delete ang Edit Group">](../images/desktop/group-3d.webp) | [<img src="../images/mobile/group-3d.webp" width="188" alt="mobile layout · Kapag napili ang bagong group, nasa tabi ng Delete ang Edit Group">](../images/mobile/group-3d.webp) |

*Kapag napili ang bagong group, nasa tabi ng Delete ang Edit Group.*



| [Desktop ↗](../images/desktop/edit-group.webp) | [Mobile ↗](../images/mobile/edit-group.webp) |
| :---: | :---: |
| [<img src="../images/desktop/edit-group.webp" width="640" alt="desktop · Sa loob ng Edit Group, ang dalawang braso lang ang nakikita at nae-edit">](../images/desktop/edit-group.webp) | [<img src="../images/mobile/edit-group.webp" width="188" alt="mobile layout · Sa loob ng Edit Group, ang dalawang braso lang ang nakikita at nae-edit">](../images/mobile/edit-group.webp) |

*Sa loob ng Edit Group, ang dalawang braso lang ang nakikita at nae-edit.*


Pindutin ang **Back** para makita ulit ang buong figure. Sa **Tools → Group settings**, palitan ang pangalan, itakda ang sentro ng ikot o mag-save ng kopya. Ang **Ungroup** ay nag-aalis ng group track at galaw nito. Puwedeng i-Undo.

## Pivot at joints para sa magkakabit na part


| [Desktop ↗](../images/desktop/link-parts.webp) | [Mobile ↗](../images/mobile/link-parts.webp) |
| :---: | :---: |
| [<img src="../images/desktop/link-parts.webp" width="640" alt="desktop · Sa Link parts ng Body, ang may check ang mga direktang anak nito">](../images/desktop/link-parts.webp) | [<img src="../images/mobile/link-parts.webp" width="188" alt="mobile layout · Sa Link parts ng Body, ang may check ang mga direktang anak nito">](../images/mobile/link-parts.webp) |

*Sa Link parts ng Body, ang may check ang mga direktang anak nito.*


Piliin ang parent at buksan ang **Tools → Link parts**. I-check ang part na dapat sumunod. Halimbawa, ikabit ang visor sa ulo at ang ulo sa Body. Pag-ikot ng ulo, dapat sumama ang visor. Gawin muna ang mga link bago magpose.


| [Desktop ↗](../images/desktop/pivot.webp) | [Mobile ↗](../images/mobile/pivot.webp) |
| :---: | :---: |
| [<img src="../images/desktop/pivot.webp" width="640" alt="desktop · Sa Pivot at joints, ilagay ang sentro ng ikot sa dugtungan ng braso at balikat">](../images/desktop/pivot.webp) | [<img src="../images/mobile/pivot.webp" width="188" alt="mobile layout · Sa Pivot at joints, ilagay ang sentro ng ikot sa dugtungan ng braso at balikat">](../images/mobile/pivot.webp) |

*Sa Pivot at joints, ilagay ang sentro ng ikot sa dugtungan ng braso at balikat.*


Kung umiikot sa gitna ng braso, i-adjust ang **Rotation pivot** sa More sa phone o **Rotate → Pivot** sa desktop.


| [Desktop ↗](../images/desktop/joints.webp) | [Mobile ↗](../images/mobile/joints.webp) |
| :---: | :---: |
| [<img src="../images/desktop/joints.webp" width="640" alt="desktop · Kapag naka-on ang Yellow joints, i-drag ang dilaw na tuldok pakaliwa o pakanan">](../images/desktop/joints.webp) | [<img src="../images/mobile/joints.webp" width="188" alt="mobile layout · Kapag naka-on ang Yellow joints, i-drag ang dilaw na tuldok pakaliwa o pakanan">](../images/mobile/joints.webp) |

*Kapag naka-on ang Yellow joints, i-drag ang dilaw na tuldok pakaliwa o pakanan.*


Ang dilaw na hawakan ay umiikot sa sariling Z ng part. Para sa X at Y, gamitin ang Rotate. Kung gusto mong igalaw nang buo ang figure, maglagay ng dalawang position key sa **Body**. Kasama pa rin ang hiwalay na galaw ng bawat braso.

## Isang camera, dalawang view


| [Desktop ↗](../images/desktop/camera.webp) | [Mobile ↗](../images/mobile/camera.webp) |
| :---: | :---: |
| [<img src="../images/desktop/camera.webp" width="640" alt="desktop · Sa Camera View, ang nakikita sa frame ang kuha ng camera">](../images/desktop/camera.webp) | [<img src="../images/mobile/camera.webp" width="188" alt="mobile layout · Sa Camera View, ang nakikita sa frame ang kuha ng camera">](../images/mobile/camera.webp) |

*Sa Camera View, ang nakikita sa frame ang kuha ng camera.*


Piliin ang **Camera** sa timeline. Sa **Move**, i-drag ang pad o gamitin ang mga pindutan. Subukan ang isang key sa frame 0. Sa frame 24, pindutin ang **Right** nang apat na beses. Habang pakanan ang camera, mapapansing pakaliwa ang subject.


| [Desktop ↗](../images/desktop/main-view.webp) | [Mobile ↗](../images/mobile/main-view.webp) |
| :---: | :---: |
| [<img src="../images/desktop/main-view.webp" width="640" alt="desktop · Sa Main View, ang luntiang linya ang sakop ng camera. Nasa maliit na frame ang aktuwal na kuha">](../images/desktop/main-view.webp) | [<img src="../images/mobile/main-view.webp" width="188" alt="mobile layout · Sa Main View, ang luntiang linya ang sakop ng camera. Nasa maliit na frame ang aktuwal na kuha">](../images/mobile/main-view.webp) |

*Sa Main View, ang luntiang linya ang sakop ng camera. Nasa maliit na frame ang aktuwal na kuha.*


I-drag ang overview para tingnan ang eksena mula sa ibang anggulo. Hindi nito binabago ang shot. **Objects** ang daan pabalik sa pag-edit ng mga part.


| [Desktop ↗](../images/desktop/aim.webp) | [Mobile ↗](../images/mobile/aim.webp) |
| :---: | :---: |
| [<img src="../images/desktop/aim.webp" width="640" alt="desktop · Sa Aim, piliin ang Tilt X para tumingin pataas o pababa at Turn Y para lumingon">](../images/desktop/aim.webp) | [<img src="../images/mobile/aim.webp" width="188" alt="mobile layout · Sa Aim, piliin ang Tilt X para tumingin pataas o pababa at Turn Y para lumingon">](../images/mobile/aim.webp) |

*Sa Aim, piliin ang Tilt X para tumingin pataas o pababa at Turn Y para lumingon.*


**Roll Z** ang pagtagilid. Sa **Lens**, gumamit ng negative value para lumawak ang kuha. Ang **Reset camera** ay nagbabalik ng sentro, anggulo at lens sa kasalukuyang oras.


| [Desktop ↗](../images/desktop/ratio.webp) | [Mobile ↗](../images/mobile/ratio.webp) |
| :---: | :---: |
| [<img src="../images/desktop/ratio.webp" width="640" alt="desktop · Sa tabi ng Fly, buksan ang aspect ratio para makita ang sukat ng project">](../images/desktop/ratio.webp) | [<img src="../images/mobile/ratio.webp" width="188" alt="mobile layout · Sa tabi ng Fly, buksan ang aspect ratio para makita ang sukat ng project">](../images/mobile/ratio.webp) |

*Sa tabi ng Fly, buksan ang aspect ratio para makita ang sukat ng project.*


Gamitin ang **Current project** para sundin ang kasalukuyang sukat. May 16:9, 9:16, 4:5, 1:1 at 4:3. Para sa custom, gumamit ng even na lapad at taas mula 64 hanggang 4096 at pindutin ang **Apply**. **Mag-ingat bago mag-Done.** Kapag pinalitan ang resolution dito, buong project ang magbabago. Para bumilis lang ang preview, gamitin ang [3D quality](preview.md).

## Lumipad at pumili ng kuha


| [Desktop ↗](../images/desktop/fly.webp) | [Mobile ↗](../images/mobile/fly.webp) |
| :---: | :---: |
| [<img src="../images/desktop/fly.webp" width="640" alt="desktop · Sa Fly, pansamantalang nakahinto ang playback. Subukan muna ang puwesto bago mag-Set camera">](../images/desktop/fly.webp) | [<img src="../images/mobile/fly.webp" width="188" alt="mobile layout · Sa Fly, pansamantalang nakahinto ang playback. Subukan muna ang puwesto bago mag-Set camera">](../images/mobile/fly.webp) |

*Sa Fly, pansamantalang nakahinto ang playback. Subukan muna ang puwesto bago mag-Set camera.*


| Galaw | Desktop | Phone |
| --- | --- | --- |
| Sumulong, umatras at kumilos sa gilid | W, S, A, D | Hawakan ang katumbas na button |
| Tumaas o bumaba nang hindi tumitingala | Space o Shift | Up o Down |
| Lumingon | I-drag ang mouse o i-right-click para kunin ang pointer. Escape para bitawan. | I-swipe ang bakanteng bahagi ng view gamit ang kabilang daliri |
| Tumingin nang diretso sa ibaba | Top sa loob ng Fly | Top sa loob ng Fly |


| [Desktop ↗](../images/desktop/fly-controls.webp) | [Mobile ↗](../images/mobile/fly-controls.webp) |
| :---: | :---: |
| [<img src="../images/desktop/fly-controls.webp" width="640" alt="desktop · Bawasan ang sensitivity kapag sobra ang paglingon. Fly speed ang galawin kung masyadong mabilis ang paglipad">](../images/desktop/fly-controls.webp) | [<img src="../images/mobile/fly-controls.webp" width="188" alt="mobile layout · Bawasan ang sensitivity kapag sobra ang paglingon. Fly speed ang galawin kung masyadong mabilis ang paglipad">](../images/mobile/fly-controls.webp) |

*Bawasan ang sensitivity kapag sobra ang paglingon. Fly speed ang galawin kung masyadong mabilis ang paglipad.*


Sa **Controls**, subukan ang **Fine** para sa maliit na galaw, **Smooth** para sa karaniwang ikot at **Fast** para sa mabilis na paglingon. Puwede ring i-adjust ang laki ng button, kaliwa o kanang kamay at inverted vertical look.

Pindutin ang **Set camera** sa unang posisyon. Maglagay ng camera key, lumipat ng oras, saka mag-Fly at Set camera ulit. I-play mula sa una. Tapusin sa **Done** para maisama ang scene at beat markers sa pangunahing timeline.

---

[← 3D Studio](studio.md)　 ·　 [Home](README.md)　 ·　 [Preview at performance →](preview.md)
