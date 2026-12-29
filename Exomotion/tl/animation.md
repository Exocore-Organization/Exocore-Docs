[English](../animation.md) · **Tagalog**

<img src="../assets/logo.png" width="38" align="left" alt="ExoMotion">

[**EXOMOTION**](README.md)　 /　 [Mga gabay](README.md#guide)　 /　 [Mga larawan](gallery.md)

# Galaw at keyframes

## Dalawang key muna

Ang keyframe ay tanda ng isang value sa isang oras. Para gumalaw ang isang bagay, kailangan ng dalawang magkaibang value sa magkaibang oras. Sa halimbawang ito, gumamit ng bagong bilog para manatili ang dati nang galaw sa sample.


| [Desktop ↗](../images/desktop/transform.webp) | [Mobile ↗](../images/mobile/transform.webp) |
| :---: | :---: |
| [<img src="../images/desktop/transform.webp" width="640" alt="desktop · Nasa kanan ang apat na tool. Piliin ang may apat na palaso para sa posisyon">](../images/desktop/transform.webp) | [<img src="../images/mobile/transform.webp" width="188" alt="mobile layout · Nasa kanan ang apat na tool. Piliin ang may apat na palaso para sa posisyon">](../images/mobile/transform.webp) |

*Nasa kanan ang apat na tool. Piliin ang may apat na palaso para sa posisyon.*


1. Piliin ang bilog at buksan ang **Move & Transform**. Pumunta sa simula ng layer. I-swipe ang pad para ilagay ang bilog sa kaliwa.
2. I-tap ang **◇**. Nakatala na ang unang puwesto. Lumipat sa frame 15.
3. I-swipe pakanan ang pad. Kapag may key na ang property, itinatala ang pagbabago sa bagong oras. Tingnan muna kung may diamond bago pumindot ulit.
4. I-play. Kung tumalon ang bilog, i-check na nasa dalawang magkaibang frame ang key at walang naka-Hold.

Mas maliwanag ang diamond para sa kasalukuyang property. Ang mapusyaw na tanda ay puwedeng para sa ibang property ng layer. Kung position ang binago mo, doon din buksan ang graph.

## Pag-ikot, laki at pagkiling


| [Desktop ↗](../images/desktop/rotation.webp) | [Mobile ↗](../images/mobile/rotation.webp) |
| :---: | :---: |
| [<img src="../images/desktop/rotation.webp" width="640" alt="desktop · I-drag ang dial para paikutin ang artwork sa canvas">](../images/desktop/rotation.webp) | [<img src="../images/mobile/rotation.webp" width="188" alt="mobile layout · I-drag ang dial para paikutin ang artwork sa canvas">](../images/mobile/rotation.webp) |

*I-drag ang dial para paikutin ang artwork sa canvas.*


Sa **Rotation**, subukan ang 0° sa una at 30° sa susunod. I-tap ang numero para makapaglagay ng eksaktong value. Kapag gusto mong pumihit ang mukha ng text, buksan ang **3D Rotation**.


| [Desktop ↗](../images/desktop/turn.webp) | [Mobile ↗](../images/mobile/turn.webp) |
| :---: | :---: |
| [<img src="../images/desktop/turn.webp" width="640" alt="desktop · Sa 3D Rotation, piliin ang Angle at ibalik sa Front para sa isang title reveal">](../images/desktop/turn.webp) | [<img src="../images/mobile/turn.webp" width="188" alt="mobile layout · Sa 3D Rotation, piliin ang Angle at ibalik sa Front para sa isang title reveal">](../images/mobile/turn.webp) |

*Sa 3D Rotation, piliin ang Angle at ibalik sa Front para sa isang title reveal.*


- **Tilt X** ang pagtango. **Turn Y** ang paglingon. **Roll Z** ang pag-ikot sa harap mo. Sa eksaktong 90°, gilid lang ng flat na text ang makikita.
- **Lens** ang panglapit at panglayo. Sa −100%, kalahati ang lapad kumpara sa 0%.
- **Subukan.** Sa unang key, gawing −65° ang Turn Y. Makalipas ang 15 frames, ibalik sa 0°. Para isa-isang pumasok ang mga letra, gumamit ng hiwalay na text layer kada letra at iusog nang tatlong frame ang bawat kasunod.


| [Desktop ↗](../images/desktop/size.webp) | [Mobile ↗](../images/mobile/size.webp) |
| :---: | :---: |
| [<img src="../images/desktop/size.webp" width="640" alt="desktop · I-lock ang lapad at taas bago palakihin ang pamagat para hindi maunat">](../images/desktop/size.webp) | [<img src="../images/mobile/size.webp" width="188" alt="mobile layout · I-lock ang lapad at taas bago palakihin ang pamagat para hindi maunat">](../images/mobile/size.webp) |

*I-lock ang lapad at taas bago palakihin ang pamagat para hindi maunat.*


Sa **Size**, igalaw ang ruler o palitan ang numero. Para sa kaunting talbog, magsimula sa mas maliit na sukat, lumampas nang kaunti sa gustong laki, saka ibalik sa target makalipas ang apat na frame.


| [Desktop ↗](../images/desktop/skew.webp) | [Mobile ↗](../images/mobile/skew.webp) |
| :---: | :---: |
| [<img src="../images/desktop/skew.webp" width="640" alt="desktop · Sa Skew, magkahiwalay ang pahalang at patayong pagkiling">](../images/desktop/skew.webp) | [<img src="../images/mobile/skew.webp" width="188" alt="mobile layout · Sa Skew, magkahiwalay ang pahalang at patayong pagkiling">](../images/mobile/skew.webp) |

*Sa Skew, magkahiwalay ang pahalang at patayong pagkiling.*


Subukan ang maliit na skew habang umaandar ang title. Ibalik sa zero pagdating sa dulo para madaling basahin. Sa **Reset**, i-check muna kung ang kasalukuyang tool o lahat ng transform ang ibabalik.

## Kontrolin ang bilis sa graph


| [Desktop ↗](../images/desktop/curve.webp) | [Mobile ↗](../images/mobile/curve.webp) |
| :---: | :---: |
| [<img src="../images/desktop/curve.webp" width="640" alt="desktop · Sa pagitan ng dalawang key, hilahin ang puting mga hawakan para baguhin ang pagbilis at paghinto">](../images/desktop/curve.webp) | [<img src="../images/mobile/curve.webp" width="188" alt="mobile layout · Sa pagitan ng dalawang key, hilahin ang puting mga hawakan para baguhin ang pagbilis at paghinto">](../images/mobile/curve.webp) |

*Sa pagitan ng dalawang key, hilahin ang puting mga hawakan para baguhin ang pagbilis at paghinto.*


Ilagay ang playhead **sa pagitan** ng dalawang key. I-tap ang kurbadong linya. Sa **⋯ → Transform track**, piliin ang property kung kailangan. Mula kaliwa pakanan ang oras. Kapag patag ang linya, mabagal ang pagbabago. Kapag matarik, mabilis.

| Galaw | Subukan |
| --- | --- |
| Pantay ang bilis | Tuwid na linya o Linear |
| Pahinga muna bago bumilis | Patagin ang umpisa |
| Dahan-dahang paghinto | Patagin ang dulo |
| Malambot sa magkabilang dulo | S-shaped na Bézier |
| Biglang palit | Hold kung available |


| [Desktop ↗](../images/desktop/bounce.webp) | [Mobile ↗](../images/mobile/bounce.webp) |
| :---: | :---: |
| [<img src="../images/desktop/bounce.webp" width="640" alt="desktop · Sa Bounce, ang mga taluktok ang bawat talbog. I-play para masukat kung sobra ang ulit">](../images/desktop/bounce.webp) | [<img src="../images/mobile/bounce.webp" width="188" alt="mobile layout · Sa Bounce, ang mga taluktok ang bawat talbog. I-play para masukat kung sobra ang ulit">](../images/mobile/bounce.webp) |

*Sa Bounce, ang mga taluktok ang bawat talbog. I-play para masukat kung sobra ang ulit.*



| [Desktop ↗](../images/desktop/steps.webp) | [Mobile ↗](../images/mobile/steps.webp) |
| :---: | :---: |
| [<img src="../images/desktop/steps.webp" width="640" alt="desktop · Sa Steps, nananatili ang value sa patag na bahagi at tumatalon sa susunod na baitang">](../images/desktop/steps.webp) | [<img src="../images/mobile/steps.webp" width="188" alt="mobile layout · Sa Steps, nananatili ang value sa patag na bahagi at tumatalon sa susunod na baitang">](../images/mobile/steps.webp) |

*Sa Steps, nananatili ang value sa patag na bahagi at tumatalon sa susunod na baitang.*


Ang pinakakanang hanay ang nagpapalit ng uri ng curve. Ang katabi nito ang preset. Sa **Bounce**, may elastic, wave at random na galaw. I-drag ang dilaw na hawakan pahalang para sa timing at patayo para sa tindi. Sa **Steps**, pahalang ang bilang ng talon at pataas ang pagpapalambot. Ang magkasalungat na arrow ang pambaligtad sa easing.

Kapag nag-adjust muli sa parehong frame, mapapalitan ang value ng key na naroon. I-tap ang diamond ng mismong key para alisin ito. Kapag wala nang key sa property, isang value na lang ang gagamitin sa buong layer.

Sa **⋯**, gamitin ang **Copy Curve**, piliin ang ibang pagitan at **Paste Curve**. Piliin lang ang **Paste to all segments** kapag pareho dapat ang timing ng bawat paglipat. Kung blangko ang graph, tingnan kung may dalawang key ang property at gamitin ang mga arrow para balikan ang sakop nila.

## Ilipat ang maraming key


| [Desktop ↗](../images/desktop/edit-keys.webp) | [Mobile ↗](../images/mobile/edit-keys.webp) |
| :---: | :---: |
| [<img src="../images/desktop/edit-keys.webp" width="640" alt="desktop · Sa Edit Keyframes, piliin ang mga numero ng frame na isasama sa pagbabago">](../images/desktop/edit-keys.webp) | [<img src="../images/mobile/edit-keys.webp" width="188" alt="mobile layout · Sa Edit Keyframes, piliin ang mga numero ng frame na isasama sa pagbabago">](../images/mobile/edit-keys.webp) |

*Sa Edit Keyframes, piliin ang mga numero ng frame na isasama sa pagbabago.*


Sa **More → Edit Keyframes**, piliin ang property o **All**. Tapikin ang mga frame, saka gamitin ang **Drag to shift** o **−1f / +1f**. Para ulitin ang galaw, ilagay ang playhead sa bakanteng bahagi at piliin ang **Duplicate here**. Dapat magkasya ang huling key sa loob ng layer. Tapusin sa **Done**.

---

[← Layers at timeline](timeline.md)　 ·　 [Home](README.md)　 ·　 [Null at camera →](null.md)
