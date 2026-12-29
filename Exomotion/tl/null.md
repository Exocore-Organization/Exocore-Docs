[English](../null.md) · **Tagalog**

<img src="../assets/logo.png" width="38" align="left" alt="ExoMotion">

[**EXOMOTION**](README.md)　 /　 [Mga gabay](README.md#guide)　 /　 [Mga larawan](gallery.md)

# Null at camera

**Null** ang gamitin kung gusto mong sabay gumalaw ang ilang layer habang may sarili pa ring timing ang bawat isa. **Camera** ang gamitin para baguhin ang nakikita sa eksena. Para sa isang row na puwedeng buksan at isara, piliin ang [Group](timeline.md).


| [Desktop ↗](../images/desktop/add-object.webp) | [Mobile ↗](../images/mobile/add-object.webp) |
| :---: | :---: |
| [<img src="../images/desktop/add-object.webp" width="640" alt="desktop · Sa Object makikita ang mga controller at Empty Group">](../images/desktop/add-object.webp) | [<img src="../images/mobile/add-object.webp" width="188" alt="mobile layout · Sa Object makikita ang mga controller at Empty Group">](../images/mobile/add-object.webp) |

*Sa Object makikita ang mga controller at Empty Group.*


## Ikabit ang mga layer

1. Sa bagong project, gumawa ng dalawang hugis. I-multi-select ang mga ito. Pindutin ang **magkadugtong na bilog → + New Null parent**.
2. Kung may Null ka na, piliin ito at buksan ang **Link layers**. I-check ang bawat susunod dito. Sa isang anak, tingnan ang **Parent layer** para malaman ang kinabitan. **None** ang pang-alis ng link.
3. Piliin ang Null at maglagay ng unang key sa posisyon. Lumipat ng 20 frames at ilipat ito sa kanan. Sa **Z**, i-swipe pataas para lumayo at pababa para lumapit. Bumalik sa X o Y para sa paglipat sa canvas.


| [Desktop ↗](../images/desktop/null.webp) | [Mobile ↗](../images/mobile/null.webp) |
| :---: | :---: |
| [<img src="../images/desktop/null.webp" width="640" alt="desktop · Sa Sistema, tatlong layer ang sumusunod. Nananatili sa sariling puwesto ang pamagat">](../images/desktop/null.webp) | [<img src="../images/mobile/null.webp" width="188" alt="mobile layout · Sa Sistema, tatlong layer ang sumusunod. Nananatili sa sariling puwesto ang pamagat">](../images/mobile/null.webp) |

*Sa Sistema, tatlong layer ang sumusunod. Nananatili sa sariling puwesto ang pamagat.*


## Tingnan kung tama ang koneksiyon

Sa Tala, piliin ang **Sistema** o isa sa tatlong anak. I-tap ang **Null ▶** sa preview tools. **Select linked layers** ang mabilis na paraan para makita ang mga anak.


| [Desktop ↗](../images/desktop/solo.webp) | [Mobile ↗](../images/mobile/solo.webp) |
| :---: | :---: |
| [<img src="../images/desktop/solo.webp" width="640" alt="desktop · Sa Solo, dapat Buwan, Orbit at Tala lang ang makita. Mawawala muna ang pamagat at Gabi">](../images/desktop/solo.webp) | [<img src="../images/mobile/solo.webp" width="188" alt="mobile layout · Sa Solo, dapat Buwan, Orbit at Tala lang ang makita. Mawawala muna ang pamagat at Gabi">](../images/mobile/solo.webp) |

*Sa Solo, dapat Buwan, Orbit at Tala lang ang makita. Mawawala muna ang pamagat at Gabi.*


Pindutin nang matagal ang **Before** sa frame na may galaw para ikumpara sa walang galaw ng Null. Bitawan at pindutin ang **Replay**. Kapag may dalawang magkaibang key time ang Null, magsisimula ito sa unang transform key. Lumabas gamit ang **Null ▶**, Escape o Back. Pang-check lang ang Solo. Kasama pa rin sa export ang ibang visible na layer.

## Mag-track gamit ang camera


| [Desktop ↗](../images/desktop/object-camera.webp) | [Mobile ↗](../images/mobile/object-camera.webp) |
| :---: | :---: |
| [<img src="../images/desktop/object-camera.webp" width="640" alt="desktop · Sa Camera Options, tingnan ang framing bago magdagdag ng susunod na key">](../images/desktop/object-camera.webp) | [<img src="../images/mobile/object-camera.webp" width="188" alt="mobile layout · Sa Camera Options, tingnan ang framing bago magdagdag ng susunod na key">](../images/mobile/object-camera.webp) |

*Sa Camera Options, tingnan ang framing bago magdagdag ng susunod na key.*


Piliin ang **+ → Object → Camera**. Buksan ang **Active Camera View** sa preview tools. Sa unang frame, magtakda ng key sa Move & Transform ng camera. Sa susunod na frame na gusto mo, itutok sa kabilang bahagi ng komposisyon. I-play nang naka-on ang camera view.

Para sa mas malapit na framing, subukan ang mas maliit na **FOV**. Kapag gumagamit ng focus blur, ilapit ang focus distance sa layo ng subject. Puwedeng ikabit ang camera sa sarili nitong Null para magkahiwalay ang tracking at pag-ikot. Para sa paglipad sa loob ng 3D scene, gamitin ang [Fly](flight.md).

---

[← Galaw at keyframes](animation.md)　 ·　 [Home](README.md)　 ·　 [Effects at presets →](effects.md)
