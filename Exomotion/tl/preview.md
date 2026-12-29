[English](../preview.md) · **Tagalog**

<img src="../assets/logo.png" width="38" align="left" alt="ExoMotion">

[**EXOMOTION**](README.md)　 /　 [Mga gabay](README.md#guide)　 /　 [Mga larawan](gallery.md)

# Preview at performance

## Kung mabagal ang galaw

Magsimula sa **Auto**. Kung putol-putol pa rin ang playback, piliin ang **¼** at i-play ulit ang parehong bahagi. Para suriin ang gilid ng text at mask, ihinto sa isang frame at piliin ang **Full**.


| [Desktop ↗](../images/desktop/rail.webp) | [Mobile ↗](../images/mobile/rail.webp) |
| :---: | :---: |
| [<img src="../images/desktop/rail.webp" width="640" alt="desktop · Sa desktop, nasa kaliwa ang preview tools. Sa phone, i-tap ang icon sa kanan ng playback controls para ilabas ang toolbar">](../images/desktop/rail.webp) | [<img src="../images/mobile/rail.webp" width="188" alt="mobile layout · Sa desktop, nasa kaliwa ang preview tools. Sa phone, i-tap ang icon sa kanan ng playback controls para ilabas ang toolbar">](../images/mobile/rail.webp) |

*Sa desktop, nasa kaliwa ang preview tools. Sa phone, i-tap ang icon sa kanan ng playback controls para ilabas ang toolbar.*


I-on ang grid para magpantay ng mga gilid. Gamitin ang **+ / −** ng preview para palakihin o paliitin ang pagtingin sa canvas. Kung naka-select ang layer, ang pag-pinch sa canvas ay puwedeng magpalaki sa mismong artwork.


| [Desktop ↗](../images/desktop/quality.webp) | [Mobile ↗](../images/mobile/quality.webp) |
| :---: | :---: |
| [<img src="../images/desktop/quality.webp" width="640" alt="desktop · Sa ilalim ng Null, i-tap ang Auto o kasalukuyang quality. Kasama sa menu ang sukat para sa project mo">](../images/desktop/quality.webp) | [<img src="../images/mobile/quality.webp" width="188" alt="mobile layout · Sa ilalim ng Null, i-tap ang Auto o kasalukuyang quality. Kasama sa menu ang sukat para sa project mo">](../images/mobile/quality.webp) |

*Sa ilalim ng Null, i-tap ang Auto o kasalukuyang quality. Kasama sa menu ang sukat para sa project mo.*


| Mode | Halimbawa sa 1920 × 1080 | Kailan gamitin |
| --- | --- | --- |
| Auto | Nagbabago habang nag-e-edit | Pangkaraniwang playback |
| Full | 1920 × 1080 | Suriin ang maliliit na detalye |
| ½ | 960 × 540 | Mag-adjust ng posisyon at kulay |
| ¼ | 480 × 270 | Maraming layer, video o blur |

Kapag ¼ ang lapad at taas, 1/16 ang pixel count para sa mga gawaing nakadepende sa resolution. Maaaring matalas pa rin ang simpleng hugis at text ng interface. Hindi nababago ang export resolution. Ang **Low Quality Preview** sa Home settings ay lumilipat sa ¼. I-off ito para bumalik sa Auto.

## Hiwalay na quality ng 3D


| [Desktop ↗](../images/desktop/quality-3d.webp) | [Mobile ↗](../images/mobile/quality-3d.webp) |
| :---: | :---: |
| [<img src="../images/desktop/quality-3d.webp" width="640" alt="desktop · Sa Studio, buksan ang 3D · Auto sa itaas. Maaari rin itong palitan sa 3D Rotation">](../images/desktop/quality-3d.webp) | [<img src="../images/mobile/quality-3d.webp" width="188" alt="mobile layout · Sa Studio, buksan ang 3D · Auto sa itaas. Maaari rin itong palitan sa 3D Rotation">](../images/mobile/quality-3d.webp) |

*Sa Studio, buksan ang 3D · Auto sa itaas. Maaari rin itong palitan sa 3D Rotation.*


Sa 720 × 720 na preview ng scene, 360 × 360 ang ½ at 180 × 180 ang ¼. Subukan ang ¼ habang nag-o-orbit sa malaking world. Ang Full sa Studio ay hanggang 720 bawat gilid at 768 sa preview ng model sa timeline. Puwede pang bumaba kapag kapos sa memory. Bumalik sa **Auto** para ang app ang mag-adjust.

## Basahin ang timeline at memory

**Berde** sa ruler ang mga frame na handa na sa preview cache. **Asul** ang hindi pa nakahanda. Kapag nagpalit ka ng view o nag-edit, maaaring mawala ang berdeng bahagi. Subukang ulitin ang ilang segundo bago magdagdag ng isa pang effect.


| [Desktop ↗](../images/desktop/dark-home.webp) | [Mobile ↗](../images/mobile/dark-home.webp) |
| :---: | :---: |
| [<img src="../images/desktop/dark-home.webp" width="640" alt="desktop · Buksan ang menu ng Home para sa Settings. Sa desktop, hanapin ito sa sidebar">](../images/desktop/dark-home.webp) | [<img src="../images/mobile/dark-home.webp" width="188" alt="mobile layout · Buksan ang menu ng Home para sa Settings. Sa desktop, hanapin ito sa sidebar">](../images/mobile/dark-home.webp) |

*Buksan ang menu ng Home para sa Settings. Sa desktop, hanapin ito sa sidebar.*



| [Desktop ↗](../images/desktop/settings.webp) | [Mobile ↗](../images/mobile/settings.webp) |
| :---: | :---: |
| [<img src="../images/desktop/settings.webp" width="640" alt="desktop · Sa Playback stats at Preview RAM budget, tingnan muna ang gamit ng memory bago magpalit">](../images/desktop/settings.webp) | [<img src="../images/mobile/settings.webp" width="188" alt="mobile layout · Sa Playback stats at Preview RAM budget, tingnan muna ang gamit ng memory bago magpalit">](../images/mobile/settings.webp) |

*Sa Playback stats at Preview RAM budget, tingnan muna ang gamit ng memory bago magpalit.*


- **Preview RAM budget** ang target na memory para sa preview at caches. Ang **Now** ang kasalukuyang gamit at ang **Peak** ang pinakamataas na naitala. Kailangan din ng memory ang media, interface at iba pang app.
- Iwan sa **Auto** kung hindi sigurado. Kung kailangan ng mas maliit na cache, piliin ang mas mababang budget o i-tap ang **Custom limit** at maglagay ng MiB sa sakop na ipinapakita ng device. I-check kung mas maayos ang parehong eksena sa playback.
- **Reduce Home motion** ang pambawas ng animation sa Home. Sa **Appearance**, piliin ang Light, Dark o System.
- **Default Layer Duration** ang panimulang haba ng bagong layer. **Audio Resampling** ang kalidad ng pagbabago ng sample rate ng tunog. Kung kapos ang device, subukan muna ang High at pakinggan ang resulta.

Kung bumabagal lang sa isang part, itago muna ang isang mabigat na layer o i-off ang isang effect. Kapag bumilis, subukan ang mas maikling clip o mas maliit na source. Ibalik ang mga kailangan bago mag-export.

---

[← 3D animation at camera](flight.md)　 ·　 [Home](README.md)　 ·　 [Export at backup →](export.md)
