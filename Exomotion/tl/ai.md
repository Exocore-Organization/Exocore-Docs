[English](../ai.md) · **Tagalog**

<img src="../assets/logo.png" width="38" align="left" alt="ExoMotion">

[**EXOMOTION**](README.md)　 /　 [Mga gabay](README.md#guide)　 /　 [Mga larawan](gallery.md)

# AI editing sa MCP

Magagamit mo ang **MCP** para makapagbasa at makapag-edit ng project ang isang compatible na AI client. Kailangan ng client na kayang kumonekta sa MCP. Maghanda muna ng [ZIP backup](export.md).


| [Desktop ↗](../images/desktop/connect.webp) | [Mobile ↗](../images/mobile/connect.webp) |
| :---: | :---: |
| [<img src="../images/desktop/connect.webp" width="640" alt="desktop · Sa MCP connections, gamitin ang URL sa sarili mong app. Puwedeng iba ang numero sa halimbawa">](../images/desktop/connect.webp) | [<img src="../images/mobile/connect.webp" width="188" alt="mobile layout · Sa MCP connections, gamitin ang URL sa sarili mong app. Puwedeng iba ang numero sa halimbawa">](../images/mobile/connect.webp) |

*Sa MCP connections, gamitin ang URL sa sarili mong app. Puwedeng iba ang numero sa halimbawa.*



| [Desktop ↗](../images/desktop/privacy.webp) | [Mobile ↗](../images/mobile/privacy.webp) |
| :---: | :---: |
| [<img src="../images/desktop/privacy.webp" width="640" alt="desktop · Basahin ang Privacy Settings sa Home bago bigyan ng access ang ibang client">](../images/desktop/privacy.webp) | [<img src="../images/mobile/privacy.webp" width="188" alt="mobile layout · Basahin ang Privacy Settings sa Home bago bigyan ng access ang ibang client">](../images/mobile/privacy.webp) |

*Basahin ang Privacy Settings sa Home bago bigyan ng access ang ibang client.*


I-check ang **Settings → Privacy Settings** para sa impormasyon sa local storage at access. Sa Settings din makikita ang **About**, **Open Source Libraries** at **Get Support**.

## Kapag nasa parehong device

1. Mula sa Home o editor, piliin ang **MCP → Test MCP**. Hintayin ang resulta.
2. Pindutin ang **Copy URL**. Sa AI client, hanapin ang pagdagdag ng MCP connection o connector. I-paste ang URL, saka kumonekta. Magkakaiba ang pangalan ng menu sa bawat client.
3. Piliin ang **Copy docs** sa ExoMotion at ibigay ang gabay sa client. Tanungin muna kung anong project ang nakabukas at anong mga layer ang naroon. Kapag iba ang pangalan, itigil muna ang edit.

## Kapag ibang device o web service ang client

Ang address na pang-device lang ay hindi maaabot ng remote service. Para sa pinagkakatiwalaang client, piliin ang **Start temporary tunnel**. Dumadaan sa Cloudflare ang koneksiyon. Kopyahin ang buong private link at ilagay sa connector.

**Ituring na susi ang link.** Maaaring mabasa o mabago ng may hawak nito ang projects at media mo. Huwag isama sa public post, screenshot o group chat. Iwanang off ang pahintulot sa permanent deletion. Kung may bagong tunnel, palitan ang lumang URL sa client. I-off ang automatic start kung minsan mo lang kailangan.

## Paikutin ang tatlong singsing sa 3D

Sa Gimbal, magkakaiba ang ikot ng tatlong singsing. Gumagalaw din ang camera. Buksan ang Gimbal.zip sa Projects → Import ZIP. Sa 3D Studio, piliin ang bawat ring at ikumpara ang keyframes sa frame 0 at 47.

[Panoorin ang Gimbal](../assets/Gimbal.mp4) · [Gimbal.zip](../assets/Gimbal.zip) · [Gimbal.glb](../assets/Gimbal.glb)

Para magsimula sa model, i-attach ang GLB sa nakakonektang AI client at subukan ito.

> Gumawa ng bagong square project na 24 fps at dalawang segundo. Suriin muna ang Gimbal.glb, saka i-import bilang isang 3D scene. Panatilihing hiwalay ang tatlong ring. Paikutin ang bawat isa sa ibang axis mula frame 0 hanggang 47. Gumamit ng easing, bahagyang ikiling ang camera at maglagay ng marker sa frame 24. Ipakita ang anim na preview sa iisang larawan bago i-export ang MP4 at editable ZIP.

Tingnan kung magkahiwalay pa rin ang tatlong track. Sa gitna, dapat nakikita ang pagitan ng mga singsing. Kung masyadong mabilis ang ikot, bawasan ang rotation sa huling key. Para sa tunog, magdagdag ng audio sa pangunahing timeline.

## Subukan muna sa Tala

> Buksan ang Tala at gumawa ng kopyang “Tala • LUNA”. Sa kopya lang mag-edit. Palitan ang Pamagat ng LUNA. Panatilihing editable ang text at huwag galawin ang Sistema at mga anak nito. Lagyan ng banayad na Motion Blur habang pumapasok ang title. Magpakita ng preview sa frames 0, 8, 15 at 96. Sabihin kung may hakbang na hindi nagawa.

Sa app, piliin ang **Pamagat → Effects** at tingnan kung naroon ang effect. I-play para marinig ang sync kung may audio. Para sa galaw, humingi ng maikling video preview. Ang isang still frame ay para sa puwesto at kulay. Puwede ring humingi ng editable ZIP ng kopya.

**Kapag sabay kayong nag-edit**, tapusin muna ang pag-drag o pag-type at hintayin ang update sa itaas ng app. Kung may conflict, **Open my edits as a copy** ang pipiliin para maitago ang lokal na gawa. Ang **Discard and reload** ay mag-aalis ng lokal na draft at kukunin ang shared version. Maaaring mawala ang dating Undo history kapag napalitan ang buong project.

Kapag tapos na, piliin ang **Stop tunnel**. Para sa final file sa sarili mong device, gamitin ang [Export & Share](export.md).

---

[← Export at backup](export.md)　 ·　 [Home](README.md)　 ·　 [Quick help →](help.md)
